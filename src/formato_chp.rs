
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
pub fn parsear_chp_desde_str(contenido: &str) -> CircuitoChp {
    let mut nodos = Vec::new();
    let mut cables = Vec::new();
    let mut cables_bus = Vec::new();

    for linea in contenido.lines() {
        let partes: Vec<&str> = linea.split('|').collect();
        if partes.is_empty() {
            continue;
        }

        if partes[0] == "NODO" && partes.len() >= 6 {
            let cod_tipo = partes[1].to_string();
            let x: f32 = partes[2].parse().unwrap_or(0.0);
            let y: f32 = partes[3].parse().unwrap_or(0.0);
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
                cod_tipo,
                x,
                y,
                rol,
                etiqueta,
            });
        } else if partes[0] == "CABLE" && partes.len() >= 4 {
            let orig: usize = partes[1].parse().unwrap_or(0);
            let dest: usize = partes[2].parse().unwrap_or(0);
            let pin_in: usize = partes[3].parse().unwrap_or(0);
            let pin_out: usize = if partes.len() >= 6 {
                partes[5].trim().parse().unwrap_or(0)
            } else {
                0
            };
            cables.push(CableChp {
                orig,
                dest,
                pin_in,
                pin_out,
            });
        } else if partes[0] == "CABLE_BUS" && partes.len() >= 3 {
            let a: usize = partes[1].parse().unwrap_or(0);
            let b: usize = partes[2].parse().unwrap_or(0);
            let ancho: usize = if partes.len() >= 5 {
                partes[4].trim().parse().unwrap_or(8)
            } else {
                8
            };
            cables_bus.push(CableBusChp { a, b, ancho });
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

    CircuitoChp {
        nodos,
        cables,
        cables_bus,
        pines_in,
        pines_out,
    }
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
    let chp = parsear_chp_desde_str(contenido);

    let mut nodos = Vec::with_capacity(chp.nodos.len());
    for n in &chp.nodos {
        let sub_chip = if let Some(nom_sub) =
            n.cod_tipo.strip_prefix("CHIP:")
        {
            match buscar_fichero_chip(carpeta, nom_sub) {
                Ok(ruta_sub) => {
                    let sub = cargar_datos_chip(
                        &ruta_sub,
                        estricto,
                    )?;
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
    cargar_datos_chip_desde_str(
        nombre_limpio,
        &contenido,
        carpeta,
        estricto,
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
