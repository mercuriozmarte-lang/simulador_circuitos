
// ==========================================
// Fichero: src/formato_chp.rs
// Bloque 1:
// ==========================================
use std::fs;
use std::path::{Path, PathBuf};

/// Representa un nodo interno compilable dentro de un chip encapsulado.
#[derive(Clone, Debug)]
pub struct NodoInternoChip {
    pub cod_tipo: String,
    pub sub_chip: Option<Box<DatosChip>>,
}

/// Definición estática de un chip cargado desde disco (`.chp` o `.beh`).
#[derive(Clone, Debug, Default)]
pub struct DatosChip {
    pub nombre: String,
    pub nodos: Vec<NodoInternoChip>,
    pub cables: Vec<(usize, usize, usize, usize)>,
    pub cables_bus: Vec<(usize, usize)>,
    pub pines_entrada: Vec<usize>,
    pub nombres_entrada: Vec<String>,
    pub pines_salida: Vec<usize>,
    pub nombres_salida: Vec<String>,
    pub codigo_beh: Option<String>,
}

/// Estado interno persistente de una instancia de chip (soporta circuitos secuenciales).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EstadoRedChip {
    pub salidas_nodos: Vec<Vec<bool>>,
    pub sub_redes: Vec<Option<Box<EstadoRedChip>>>,
}


// Bloque 2:
// ==========================================
impl EstadoRedChip {
    /// Inicializa las salidas y sub-redes recursivamente a `false`.
    pub fn nuevo_desde_datos(datos: &DatosChip) -> Self {
        let mut salidas_nodos = Vec::with_capacity(
            datos.nodos.len(),
        );
        let mut sub_redes = Vec::with_capacity(
            datos.nodos.len(),
        );

        for n in datos.nodos.iter() {
            if let Some(sub) = &n.sub_chip {
                let n_out = sub.pines_salida.len().max(1);
                salidas_nodos.push(vec![false; n_out]);
                sub_redes.push(Some(Box::new(
                    Self::nuevo_desde_datos(sub),
                )));
            } else if n.cod_tipo.starts_with("BUS:") {
                let n_hilos = ancho_bus(&n.cod_tipo);
                salidas_nodos.push(vec![
                    false;
                    n_hilos.max(1)
                ]);
                sub_redes.push(None);
            } else {
                salidas_nodos.push(vec![false; 1]);
                sub_redes.push(None);
            }
        }

        Self {
            salidas_nodos,
            sub_redes,
        }
    }
}

/// Nodo crudo leído de un archivo `.chp`.
#[derive(Clone, Debug)]
pub struct NodoChp {
    pub cod_tipo: String,
    pub x: f32,
    pub y: f32,
    pub rol: String,
    pub etiqueta: String,
}

/// Cable punto a punto leído de un archivo `.chp`.
#[derive(Clone, Copy, Debug)]
pub struct CableChp {
    pub orig: usize,
    pub dest: usize,
    pub pin_in: usize,
    pub pin_out: usize,
}

/// Conexión de bus multipunto leída de un archivo `.chp`.
#[derive(Clone, Copy, Debug)]
pub struct CableBusChp {
    pub a: usize,
    pub b: usize,
    pub ancho: usize,
}

/// Representación plana y ordenada de un archivo `.chp` recién parseado.
#[derive(Clone, Debug)]
pub struct CircuitoChp {
    pub nodos: Vec<NodoChp>,
    pub cables: Vec<CableChp>,
    pub cables_bus: Vec<CableBusChp>,
    pub pines_in: Vec<usize>,
    pub pines_out: Vec<usize>,
}

// Bloque 3:
// ==========================================
// Extrae el ancho en hilos de un código `BUS:<hilos>:<rot>:<modo>`.
pub fn ancho_bus(cod_tipo: &str) -> usize {
    cod_tipo
        .strip_prefix("BUS:")
        .and_then(|r| r.split(':').next())
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(8)
        .max(1)
}

/// Busca `<nombre>.chp` en `carpeta` sin distinguir mayúsculas/minúsculas.
pub fn buscar_fichero_chip(
    carpeta: &Path,
    nombre: &str,
) -> Result<PathBuf, String> {
    let objetivo = format!("{}.chp", nombre);
    let entradas = fs::read_dir(carpeta).map_err(|e| {
        format!("Error leyendo {:?}: {}", carpeta, e)
    })?;

    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let nom = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if nom.eq_ignore_ascii_case(&objetivo) {
            return Ok(ruta);
        }
    }

    Err(format!(
        "No se encontro el sub-chip {} en {:?}",
        objetivo, carpeta
    ))
}

// Fichero: src/formato_chp.rs
// Bloque 4
// Parsea el contenido textual de un `.chp` en listas de nodos, cables, buses y pines ordenados.
pub fn parsear_chp_desde_str(
    contenido: &str,
) -> Result<CircuitoChp, String> {
    let mut nodos = Vec::new();
    let mut cables = Vec::new();
    let mut cables_bus = Vec::new();

    for (num_linea, linea) in contenido.lines().enumerate() {
        let partes: Vec<&str> = linea.split('|').collect();
        match partes.first().copied() {
            Some("NODO") => {
                if partes.len() < 6 {
                    return Err(format!(
                        "NODO malformado en linea {}",
                        num_linea + 1,
                    ));
                }
                let x: f32 = partes[2].trim().parse().map_err(|_| {
                    format!("Coordenada x invalida en linea {}", num_linea + 1)
                })?;
                let y: f32 = partes[3].trim().parse().map_err(|_| {
                    format!("Coordenada y invalida en linea {}", num_linea + 1)
                })?;
                if !x.is_finite() || !y.is_finite() {
                    return Err(format!(
                        "Coordenadas no finitas en linea {}",
                        num_linea + 1,
                    ));
                }
                let rol = if partes.len() >= 7 {
                    partes[6].trim().to_string()
                } else {
                    String::new()
                };
                let etiqueta = if partes.len() >= 8 {
                    partes[7].trim().to_string()
                } else {
                    String::new()
                };
                nodos.push(NodoChp {
                    cod_tipo: partes[1].to_string(),
                    x,
                    y,
                    rol,
                    etiqueta,
                });
            }
            Some("CABLE") => {
                if partes.len() < 4 {
                    return Err(format!(
                        "CABLE malformado en linea {}",
                        num_linea + 1,
                    ));
                }
                let parsear_indice = |indice: usize, campo: &str| {
                    partes[indice].trim().parse::<usize>().map_err(|_| {
                        format!(
                            "{} invalido en CABLE, linea {}",
                            campo,
                            num_linea + 1,
                        )
                    })
                };
                let orig = parsear_indice(1, "origen")?;
                let dest = parsear_indice(2, "destino")?;
                let pin_in = parsear_indice(3, "pin de entrada")?;
                let pin_out = if partes.len() >= 6
                    && !partes[5].trim().is_empty()
                {
                    parsear_indice(5, "pin de salida")?
                } else {
                    0
                };
                cables.push(CableChp {
                    orig,
                    dest,
                    pin_in,
                    pin_out,
                });
            }
            Some("CABLE_BUS") => {
                if partes.len() < 3 {
                    return Err(format!(
                        "CABLE_BUS malformado en linea {}",
                        num_linea + 1,
                    ));
                }
                let parsear_indice = |indice: usize, campo: &str| {
                    partes[indice].trim().parse::<usize>().map_err(|_| {
                        format!(
                            "{} invalido en CABLE_BUS, linea {}",
                            campo,
                            num_linea + 1,
                        )
                    })
                };
                let a = parsear_indice(1, "extremo A")?;
                let b = parsear_indice(2, "extremo B")?;
                let ancho = if partes.len() >= 5 {
                    parsear_indice(4, "ancho")?
                } else {
                    8
                };
                if ancho == 0 {
                    return Err(format!(
                        "Ancho cero en CABLE_BUS, linea {}",
                        num_linea + 1,
                    ));
                }
                cables_bus.push(CableBusChp { a, b, ancho });
            }
            _ => {}
        }
    }

    for (indice, cable) in cables.iter().enumerate() {
        if cable.orig >= nodos.len() || cable.dest >= nodos.len() {
            return Err(format!(
                "CABLE {} referencia un nodo fuera de rango (hay {} nodos)",
                indice,
                nodos.len(),
            ));
        }
    }
    for (indice, cable) in cables_bus.iter().enumerate() {
        if cable.a >= nodos.len() || cable.b >= nodos.len() {
            return Err(format!(
                "CABLE_BUS {} referencia un nodo fuera de rango (hay {} nodos)",
                indice,
                nodos.len(),
            ));
        }
    }

    let mut pines_in = Vec::new();
    let mut pines_out = Vec::new();

    // Ordena por `y` descendente (arriba -> abajo) para
    // igualar el orden de las barras; los cables del `.chp`
    // usan índices de `NODO`, no índices de pin.
    for (idx, n) in nodos.iter().enumerate() {
        let es_pin_in = n.rol == "PIN_IN"
            || (n.cod_tipo == "INT"
            && n.rol != "PIN_OUT"
            && (n.x - (-500.0)).abs() < 25.0);
        let es_pin_out = n.rol == "PIN_OUT"
            || (n.cod_tipo == "LED"
            && n.rol != "PIN_IN"
            && (n.x - 500.0).abs() < 25.0);

        if es_pin_in {
            pines_in.push(idx);
        } else if es_pin_out {
            pines_out.push(idx);
        }
    }

    pines_in.sort_by(|&a, &b| {
        nodos[b]
            .y
            .partial_cmp(&nodos[a].y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(&b))
    });
    pines_out.sort_by(|&a, &b| {
        nodos[b]
            .y
            .partial_cmp(&nodos[a].y)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.cmp(&b))
    });

    Ok(CircuitoChp {
        nodos,
        cables,
        cables_bus,
        pines_in,
        pines_out,
    })
}


// Bloque 5:
// ==========================================
pub fn buscar_indice_pin_entrada(
    datos: &DatosChip,
    etiqueta: &str,
) -> Option<usize> {
    let objetivo = etiqueta.trim();
    if objetivo.is_empty() {
        return None;
    }
    datos
        .nombres_entrada
        .iter()
        .position(|n| n.trim().eq_ignore_ascii_case(objetivo))
}

pub fn buscar_indice_pin_salida(
    datos: &DatosChip,
    etiqueta: &str,
) -> Option<usize> {
    let objetivo = etiqueta.trim();
    if objetivo.is_empty() {
        return None;
    }
    datos
        .nombres_salida
        .iter()
        .position(|n| n.trim().eq_ignore_ascii_case(objetivo))
}

pub fn resolver_pin_entrada_o_indice(
    datos: &DatosChip,
    etiqueta_opt: Option<&str>,
    indice_fallback: usize,
) -> usize {
    if let Some(etq) = etiqueta_opt {
        if let Some(idx) = buscar_indice_pin_entrada(datos, etq) {
            return idx;
        }
    }
    indice_fallback
}

pub fn resolver_pin_salida_o_indice(
    datos: &DatosChip,
    etiqueta_opt: Option<&str>,
    indice_fallback: usize,
) -> usize {
    if let Some(etq) = etiqueta_opt {
        if let Some(idx) = buscar_indice_pin_salida(datos, etq) {
            return idx;
        }
    }
    indice_fallback
}

// Construye un `DatosChip` recursivo desde texto `.chp`.
// Si `estricto` es `true`, falla si falta algún sub-chip referenciado.
pub fn cargar_datos_chip_desde_str(
    nombre_limpio: &str,
    contenido: &str,
    carpeta: &Path,
    estricto: bool,
) -> Result<DatosChip, String> {
    let mut rutas_activas = Vec::new();
    if let Ok(ruta_raiz) = buscar_fichero_chip(carpeta, nombre_limpio) {
        rutas_activas.push(identidad_ruta(&ruta_raiz));
    }
    cargar_datos_chip_desde_str_interno(
        nombre_limpio,
        contenido,
        carpeta,
        estricto,
        &mut rutas_activas,
    )
}

fn identidad_ruta(ruta: &Path) -> PathBuf {
    fs::canonicalize(ruta).unwrap_or_else(|_| ruta.to_path_buf())
}

fn cargar_datos_chip_desde_str_interno(
    nombre_limpio: &str,
    contenido: &str,
    carpeta: &Path,
    estricto: bool,
    rutas_activas: &mut Vec<PathBuf>,
) -> Result<DatosChip, String> {
    let chp = parsear_chp_desde_str(contenido)?;

    let mut nodos = Vec::with_capacity(chp.nodos.len());
    for n in &chp.nodos {
        let sub_chip = if let Some(nom_sub) =
            n.cod_tipo.strip_prefix("CHIP:")
        {
            match buscar_fichero_chip(carpeta, nom_sub) {
                Ok(ruta_sub) => {
                    let identidad = identidad_ruta(&ruta_sub);
                    if let Some(inicio_ciclo) = rutas_activas
                        .iter()
                        .position(|ruta| ruta == &identidad)
                    {
                        let mut ciclo: Vec<String> = rutas_activas
                            [inicio_ciclo..]
                            .iter()
                            .map(|ruta| ruta.display().to_string())
                            .collect();
                        ciclo.push(identidad.display().to_string());
                        return Err(format!(
                            "Ciclo de sub-chips detectado: {}",
                            ciclo.join(" -> "),
                        ));
                    }
                    let contenido_sub = fs::read_to_string(&ruta_sub)
                        .map_err(|e| {
                            format!("Error leyendo {:?}: {}", ruta_sub, e)
                        })?;
                    let nombre_sub = ruta_sub
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(nom_sub);
                    rutas_activas.push(identidad);
                    let resultado_sub = cargar_datos_chip_desde_str_interno(
                        nombre_sub,
                        &contenido_sub,
                        carpeta,
                        estricto,
                        rutas_activas,
                    );
                    rutas_activas.pop();
                    let sub = resultado_sub?;
                    Some(Box::new(sub))
                }
                Err(err) => {
                    if estricto {
                        return Err(err);
                    }
                    None
                }
            }
        } else {
            None
        };

        nodos.push(NodoInternoChip {
            cod_tipo: n.cod_tipo.clone(),
            sub_chip,
        });
    }

    let cables = chp
        .cables
        .iter()
        .map(|c| (c.orig, c.pin_out, c.dest, c.pin_in))
        .collect();
    let cables_bus = chp
        .cables_bus
        .iter()
        .map(|cb| (cb.a, cb.b))
        .collect();

    let nombres_entrada = chp
        .pines_in
        .iter()
        .map(|&i| chp.nodos[i].etiqueta.clone())
        .collect();
    let nombres_salida = chp
        .pines_out
        .iter()
        .map(|&i| chp.nodos[i].etiqueta.clone())
        .collect();

    Ok(DatosChip {
        nombre: nombre_limpio.to_uppercase(),
        nodos,
        cables,
        cables_bus,
        pines_entrada: chp.pines_in,
        nombres_entrada,
        pines_salida: chp.pines_out,
        nombres_salida,
        codigo_beh: None,
    })
}

// Bloque 6:
// ==========================================
// Carga un archivo `.chp` desde disco de forma recursiva en `DatosChip`.
pub fn cargar_datos_chip(
    ruta: &Path,
    estricto: bool,
) -> Result<DatosChip, String> {
    let carpeta = ruta
        .parent()
        .unwrap_or_else(|| Path::new("chips"));
    let nombre_limpio = ruta
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("CHIP");
    let contenido = fs::read_to_string(ruta).map_err(|e| {
        format!("Error leyendo {:?}: {}", ruta, e)
    })?;
    let mut rutas_activas = vec![identidad_ruta(ruta)];
    cargar_datos_chip_desde_str_interno(
        nombre_limpio,
        &contenido,
        carpeta,
        estricto,
        &mut rutas_activas,
    )
}

/// Construye un `DatosChip` conductual a partir de un `ChipBeh`.
pub fn datos_chip_desde_beh(
    nombre: &str,
    entradas: &[String],
    salidas: &[String],
    codigo: &str,
) -> DatosChip {
    DatosChip {
        nombre: nombre.to_uppercase(),
        nodos: Vec::new(),
        cables: Vec::new(),
        cables_bus: Vec::new(),
        pines_entrada: (0..entradas.len()).collect(),
        nombres_entrada: entradas.to_vec(),
        pines_salida: (0..salidas.len()).collect(),
        nombres_salida: salidas.to_vec(),
        codigo_beh: Some(codigo.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn carpeta_temporal() -> PathBuf {
        let marca = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema valido")
            .as_nanos();
        let carpeta = std::env::temp_dir().join(format!(
            "simulador_chp_ciclo_{}_{}",
            std::process::id(),
            marca,
        ));
        fs::create_dir(&carpeta)
            .expect("crear carpeta temporal de prueba");
        carpeta
    }

    #[test]
    fn rechaza_indices_fuera_de_rango_en_cable_bus() {
        let contenido = concat!(
            "NODO|BUS:8:0:0|0|0|0|1|LIBRE|\n",
            "NODO|BUS:8:0:0|0|0|0|1|LIBRE|\n",
            "CABLE_BUS|0|2||8\n",
        );

        let resultado = cargar_datos_chip_desde_str(
            "prueba",
            contenido,
            Path::new("chips"),
            true,
        );

        assert!(resultado.is_err());
    }

    #[test]
    fn rechaza_indices_malformados_en_cable() {
        let contenido = concat!(
            "NODO|INT|0|0|0|1|PIN_IN|A\n",
            "NODO|LED|0|0|0|1|PIN_OUT|Y\n",
            "CABLE|no-es-un-indice|1|0||0\n",
        );

        let resultado = cargar_datos_chip_desde_str(
            "prueba",
            contenido,
            Path::new("chips"),
            true,
        );

        assert!(resultado.is_err());
    }

    #[test]
    fn rechaza_ciclo_entre_subchips() {
        let carpeta = carpeta_temporal();
        let ruta_a = carpeta.join("a.chp");
        fs::write(&ruta_a, "NODO|CHIP:b|0|0|0|1|LIBRE|\n")
            .expect("escribir chip A de prueba");
        fs::write(
            carpeta.join("b.chp"),
            "NODO|CHIP:a|0|0|0|1|LIBRE|\n",
        )
        .expect("escribir chip B de prueba");

        let resultado = cargar_datos_chip(&ruta_a, true);
        let _ = fs::remove_dir_all(&carpeta);

        assert!(matches!(resultado, Err(ref error) if error.contains("Ciclo de sub-chips")));
    }
}
