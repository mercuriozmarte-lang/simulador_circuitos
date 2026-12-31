// ==========================================
// Fichero: src/formato_chp.rs
// Bloque 1: Importaciones
// ==========================================
use std::collections::HashMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

// ==========================================
// Bloque 2: Tipos de Chip y Memoria .beh
// ==========================================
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
    pub memoria_beh: Vec<u8>,
    pub prev_clk_beh: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TipoMemoriaBeh {
    Ram,
    Rom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigMemoriaBeh {
    pub tipo: TipoMemoriaBeh,
    pub direcciones: Vec<String>,
    pub datos: Vec<String>,
    pub salidas: Vec<String>,
    pub escritura: Option<String>,
    pub reloj: Option<String>,
    pub inicial: Vec<u8>,
}

// ==========================================
// Bloque 3: Inicialización de EstadoRedChip
// ==========================================
impl EstadoRedChip {
    /// Inicializa las salidas, sub-redes y estado `.beh` recursivamente.
    pub fn nuevo_desde_datos(
        datos: &DatosChip,
    ) -> Self {
        let mut salidas_nodos = Vec::with_capacity(
            datos.nodos.len(),
        );
        let mut sub_redes = Vec::with_capacity(
            datos.nodos.len(),
        );

        for n in datos.nodos.iter() {
            if let Some(sub) = &n.sub_chip {
                let n_out = sub
                    .pines_salida
                    .len()
                    .max(1);
                salidas_nodos.push(vec![
                    false;
                    n_out
                ]);
                sub_redes.push(Some(Box::new(
                    Self::nuevo_desde_datos(sub),
                )));
            } else if n
                .cod_tipo
                .starts_with("BUS:")
            {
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
            memoria_beh: datos
                .codigo_beh
                .as_ref()
                .and_then(|codigo| {
                    parsear_memoria_beh(
                        codigo,
                        &datos.nombres_entrada,
                        &datos.nombres_salida,
                    )
                        .ok()
                        .flatten()
                })
                .map(|config| config.inicial)
                .unwrap_or_default(),
            prev_clk_beh: None,
        }
    }
}

// ==========================================
// Bloque 4: Estructuras del Parser .chp
// ==========================================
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

// ==========================================
// Bloque 5: Búsqueda de Chips y Puertos .beh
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

fn buscar_en_carpeta(
    carpeta: &Path,
    obj_chp: &str,
    obj_beh: &str,
) -> Option<(PathBuf, bool)> {
    let entradas = fs::read_dir(carpeta).ok()?;
    let mut beh_hallado = None;

    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let nom = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if nom.eq_ignore_ascii_case(obj_chp) {
            return Some((ruta, false));
        }
        if nom.eq_ignore_ascii_case(obj_beh) {
            beh_hallado = Some((ruta, true));
        }
    }
    beh_hallado
}

/// Busca `<nombre>.chp` o `<nombre>.beh` en `carpeta` y en `beh/` como respaldo.
pub fn buscar_chip_con_formato(
    carpeta: &Path,
    nombre: &str,
) -> Result<(PathBuf, bool), String> {
    let obj_chp = format!("{}.chp", nombre);
    let obj_beh = format!("{}.beh", nombre);

    if let Some(hallado) = buscar_en_carpeta(
        carpeta,
        &obj_chp,
        &obj_beh,
    ) {
        return Ok(hallado);
    }

    let carpeta_beh = Path::new("beh");
    if carpeta_beh != carpeta {
        if let Some(hallado) = buscar_en_carpeta(
            carpeta_beh,
            &obj_chp,
            &obj_beh,
        ) {
            return Ok(hallado);
        }
    }

    Err(format!(
        "No se encontro el sub-chip {} en {:?}",
        obj_chp,
        carpeta,
    ))
}

/// Busca `<nombre>.chp` (o fallback `.beh`) sin distinguir mayúsculas/minúsculas.
pub fn buscar_fichero_chip(
    carpeta: &Path,
    nombre: &str,
) -> Result<PathBuf, String> {
    let (ruta, _) = buscar_chip_con_formato(
        carpeta,
        nombre,
    )?;
    Ok(ruta)
}

fn es_ruta_beh(ruta: &Path) -> bool {
    ruta.extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("beh"))
        .unwrap_or(false)
}

fn parsear_puertos_beh_texto(
    codigo: &str,
) -> (Vec<String>, Vec<String>) {
    let mut entradas = Vec::new();
    let mut salidas = Vec::new();

    for linea_raw in codigo.lines() {
        let linea = linea_raw.trim();
        if linea.is_empty()
            || linea.starts_with('#')
            || linea.starts_with("//")
        {
            continue;
        }
        if let Some(resto) =
            linea.strip_prefix("in ")
        {
            for p in resto.split(',') {
                let nom = p.trim();
                if !nom.is_empty() {
                    entradas.push(nom.to_string());
                }
            }
        } else if let Some(resto) =
            linea.strip_prefix("out ")
        {
            for p in resto.split(',') {
                let nom = p.trim();
                if !nom.is_empty() {
                    salidas.push(nom.to_string());
                }
            }
        }
    }

    (entradas, salidas)
}

// ==========================================
// Bloque 6: Parser de Ficheros .chp
// ==========================================
// Parsea el contenido textual de un `.chp` en listas de nodos, cables, buses y pines ordenados.
pub fn parsear_chp_desde_str(
    contenido: &str,
) -> Result<CircuitoChp, String> {
    let mut nodos = Vec::new();
    let mut cables = Vec::new();
    let mut cables_bus = Vec::new();

    for (num_linea, linea) in contenido
        .lines()
        .enumerate()
    {
        let partes: Vec<&str> =
            linea.split('|').collect();
        match partes.first().copied() {
            Some("NODO") => {
                if partes.len() < 6 {
                    return Err(format!(
                        "NODO malformado en linea {}",
                        num_linea + 1,
                    ));
                }
                let x: f32 = partes[2]
                    .trim()
                    .parse()
                    .map_err(|_| {
                        format!(
                            "Coordenada x invalida en linea {}",
                            num_linea + 1,
                        )
                    })?;
                let y: f32 = partes[3]
                    .trim()
                    .parse()
                    .map_err(|_| {
                        format!(
                            "Coordenada y invalida en linea {}",
                            num_linea + 1,
                        )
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
                let parsear_indice = |indice: usize,
                                      campo: &str| {
                    partes[indice]
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| {
                            format!(
                                "{} invalido en CABLE, linea {}",
                                campo,
                                num_linea + 1,
                            )
                        })
                };
                let orig =
                    parsear_indice(1, "origen")?;
                let dest =
                    parsear_indice(2, "destino")?;
                let pin_in = parsear_indice(
                    3,
                    "pin de entrada",
                )?;
                let pin_out = if partes.len() >= 6
                    && !partes[5].trim().is_empty()
                {
                    parsear_indice(
                        5,
                        "pin de salida",
                    )?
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
                let parsear_indice = |indice: usize,
                                      campo: &str| {
                    partes[indice]
                        .trim()
                        .parse::<usize>()
                        .map_err(|_| {
                            format!(
                                "{} invalido en CABLE_BUS, linea {}",
                                campo,
                                num_linea + 1,
                            )
                        })
                };
                let a = parsear_indice(
                    1,
                    "extremo A",
                )?;
                let b = parsear_indice(
                    2,
                    "extremo B",
                )?;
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
                cables_bus.push(CableBusChp {
                    a,
                    b,
                    ancho,
                });
            }
            _ => {}
        }
    }

    for (indice, cable) in
        cables.iter().enumerate()
    {
        if cable.orig >= nodos.len()
            || cable.dest >= nodos.len()
        {
            return Err(format!(
                "CABLE {} referencia un nodo fuera de rango (hay {} nodos)",
                indice,
                nodos.len(),
            ));
        }
    }
    for (indice, cable) in
        cables_bus.iter().enumerate()
    {
        if cable.a >= nodos.len()
            || cable.b >= nodos.len()
        {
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

// ==========================================
// Bloque 7: Resolución de Pines por Etiqueta
// ==========================================
pub fn buscar_indice_pin_entrada(
    datos: &DatosChip,
    etiqueta: &str,
) -> Option<usize> {
    let objetivo = etiqueta.trim();
    if objetivo.is_empty() {
        return None;
    }
    datos.nombres_entrada.iter().position(|n| {
        n.trim().eq_ignore_ascii_case(objetivo)
    })
}

pub fn buscar_indice_pin_salida(
    datos: &DatosChip,
    etiqueta: &str,
) -> Option<usize> {
    let objetivo = etiqueta.trim();
    if objetivo.is_empty() {
        return None;
    }
    datos.nombres_salida.iter().position(|n| {
        n.trim().eq_ignore_ascii_case(objetivo)
    })
}

pub fn resolver_pin_entrada_o_indice(
    datos: &DatosChip,
    etiqueta_opt: Option<&str>,
    indice_fallback: usize,
) -> usize {
    if let Some(etq) = etiqueta_opt {
        if let Some(idx) =
            buscar_indice_pin_entrada(datos, etq)
        {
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
        if let Some(idx) =
            buscar_indice_pin_salida(datos, etq)
        {
            return idx;
        }
    }
    indice_fallback
}

// ==========================================
// Bloque 8: Carga Recursiva y Helpers .beh
// ==========================================
// Construye un `DatosChip` recursivo desde texto `.chp`.
// Si `estricto` es `true`, falla si falta algún sub-chip referenciado.
pub fn cargar_datos_chip_desde_str(
    nombre_limpio: &str,
    contenido: &str,
    carpeta: &Path,
    estricto: bool,
) -> Result<DatosChip, String> {
    let mut rutas_activas = Vec::new();
    if let Ok((ruta_raiz, _)) =
        buscar_chip_con_formato(
            carpeta,
            nombre_limpio,
        )
    {
        rutas_activas
            .push(identidad_ruta(&ruta_raiz));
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
    fs::canonicalize(ruta)
        .unwrap_or_else(|_| ruta.to_path_buf())
}

fn cargar_datos_chip_desde_str_interno(
    nombre_limpio: &str,
    contenido: &str,
    carpeta: &Path,
    estricto: bool,
    rutas_activas: &mut Vec<PathBuf>,
) -> Result<DatosChip, String> {
    let chp = parsear_chp_desde_str(contenido)?;

    let mut nodos =
        Vec::with_capacity(chp.nodos.len());
    for n in &chp.nodos {
        let sub_chip = if let Some(nom_sub) =
            n.cod_tipo.strip_prefix("CHIP:")
        {
            match buscar_chip_con_formato(
                carpeta,
                nom_sub,
            ) {
                Ok((ruta_sub, es_beh)) => {
                    let identidad =
                        identidad_ruta(&ruta_sub);
                    if let Some(inicio_ciclo) =
                        rutas_activas
                            .iter()
                            .position(|ruta| {
                                ruta == &identidad
                            })
                    {
                        let mut ciclo: Vec<String> =
                            rutas_activas
                                [inicio_ciclo..]
                                .iter()
                                .map(|ruta| {
                                    ruta.display()
                                        .to_string()
                                })
                                .collect();
                        ciclo.push(
                            identidad
                                .display()
                                .to_string(),
                        );
                        return Err(format!(
                            "Ciclo de sub-chips detectado: {}",
                            ciclo.join(" -> "),
                        ));
                    }
                    let contenido_sub =
                        fs::read_to_string(
                            &ruta_sub,
                        )
                            .map_err(|e| {
                                format!(
                                    "Error leyendo {:?}: {}",
                                    ruta_sub,
                                    e,
                                )
                            })?;
                    let nombre_sub = ruta_sub
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or(nom_sub);
                    rutas_activas.push(identidad);
                    let resultado_sub = if es_beh {
                        cargar_datos_beh_desde_str(
                            nombre_sub,
                            &contenido_sub,
                        )
                    } else {
                        cargar_datos_chip_desde_str_interno(
                            nombre_sub,
                            &contenido_sub,
                            carpeta,
                            estricto,
                            rutas_activas,
                        )
                    };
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
        .map(|c| {
            (c.orig, c.pin_out, c.dest, c.pin_in)
        })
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

fn cargar_datos_beh_desde_str(
    nombre_limpio: &str,
    contenido: &str,
) -> Result<DatosChip, String> {
    let (entradas, salidas) =
        parsear_puertos_beh_texto(contenido);
    parsear_memoria_beh(contenido, &entradas, &salidas)?;
    Ok(datos_chip_desde_beh(
        nombre_limpio,
        &entradas,
        &salidas,
        contenido,
    ))
}

fn lista_memoria_beh(
    campos: &HashMap<String, String>,
    nombre: &str,
) -> Result<Vec<String>, String> {
    let valor = campos.get(nombre).ok_or_else(|| {
        format!("Falta el campo '{}' en memory", nombre)
    })?;
    let lista: Vec<String> = valor
        .split(',')
        .map(|item| item.trim().to_string())
        .collect();
    if lista.iter().any(String::is_empty) {
        return Err(format!(
            "La lista '{}' de memory contiene un pin vacío",
            nombre,
        ));
    }
    Ok(lista)
}

fn valor_inicial_memoria_beh(valor: &str) -> Result<u8, String> {
    let valor = valor.trim();
    let resultado = if let Some(hex) = valor.strip_prefix("0x") {
        u8::from_str_radix(hex, 16)
    } else if let Some(hex) = valor.strip_prefix("0X") {
        u8::from_str_radix(hex, 16)
    } else if let Some(bin) = valor.strip_prefix("0b") {
        u8::from_str_radix(bin, 2)
    } else if let Some(bin) = valor.strip_prefix("0B") {
        u8::from_str_radix(bin, 2)
    } else {
        valor.parse::<u8>()
    };
    resultado.map_err(|_| {
        format!("Valor inicial de memoria inválido: '{}'", valor)
    })
}

// ==========================================
// Bloque 9: Parser de Memoria en .beh
// ==========================================
// Lee una declaración opcional `memory ram/rom` y valida sus puertos.
// Las listas están ordenadas desde el bit menos significativo.
pub fn parsear_memoria_beh(
    codigo: &str,
    entradas: &[String],
    salidas: &[String],
) -> Result<Option<ConfigMemoriaBeh>, String> {
    let lineas: Vec<&str> = codigo.lines().collect();
    let encabezados: Vec<usize> = lineas
        .iter()
        .enumerate()
        .filter_map(|(i, linea)| {
            let limpio = linea
                .split("//")
                .next()
                .unwrap_or("")
                .trim();
            limpio
                .to_ascii_lowercase()
                .starts_with("memory ")
                .then_some(i)
        })
        .collect();
    if encabezados.is_empty() {
        return Ok(None);
    }
    if encabezados.len() > 1 {
        return Err("Solo se permite una declaración memory por chip".to_string());
    }

    let indice = encabezados[0];
    let encabezado = lineas[indice]
        .split("//")
        .next()
        .unwrap_or("")
        .trim();
    let (modo, resto) = encabezado
        .split_once('{')
        .ok_or_else(|| "La declaración memory debe abrir con '{'".to_string())?;
    if !resto.trim().is_empty() {
        return Err("No se admite texto después de '{' en memory".to_string());
    }
    let partes: Vec<&str> = modo.split_whitespace().collect();
    if partes.len() != 2 || !partes[0].eq_ignore_ascii_case("memory") {
        return Err("Usa 'memory ram {' o 'memory rom {'".to_string());
    }
    let tipo = match partes[1].to_ascii_lowercase().as_str() {
        "ram" => TipoMemoriaBeh::Ram,
        "rom" => TipoMemoriaBeh::Rom,
        otro => return Err(format!("Tipo de memoria desconocido: '{}'", otro)),
    };

    let mut campos = HashMap::new();
    let mut cerrado = false;
    for linea in lineas.iter().skip(indice + 1) {
        let limpio = linea
            .split("//")
            .next()
            .unwrap_or("")
            .trim();
        if limpio.is_empty() || limpio.starts_with('#') {
            continue;
        }
        if limpio == "}" {
            cerrado = true;
            break;
        }
        let (nombre, valor) = limpio
            .split_once(':')
            .ok_or_else(|| format!("Campo memory inválido: '{}'", limpio))?;
        let nombre = nombre.trim().to_ascii_lowercase();
        let valor = valor.trim().trim_end_matches(';').trim();
        if valor.is_empty() {
            return Err(format!("El campo '{}' de memory está vacío", nombre));
        }
        if campos.insert(nombre.clone(), valor.to_string()).is_some() {
            return Err(format!("Campo '{}' repetido en memory", nombre));
        }
    }
    if !cerrado {
        return Err("Falta '}' al cerrar la declaración memory".to_string());
    }

    let claves_validas: &[&str] = match tipo {
        TipoMemoriaBeh::Ram => &[
            "address", "data", "output", "write", "clock", "init",
        ],
        TipoMemoriaBeh::Rom => &["address", "output", "init"],
    };
    if let Some(clave) = campos
        .keys()
        .find(|clave| !claves_validas.contains(&clave.as_str()))
    {
        return Err(format!(
            "El campo '{}' no es válido para esta memoria",
            clave,
        ));
    }

    let direcciones = lista_memoria_beh(&campos, "address")?;
    if direcciones.is_empty() || direcciones.len() > 8 {
        return Err("memory admite entre 1 y 8 bits de dirección".to_string());
    }
    let salidas_memoria = lista_memoria_beh(&campos, "output")?;
    if salidas_memoria.is_empty() || salidas_memoria.len() > 8 {
        return Err("memory admite entre 1 y 8 bits de salida".to_string());
    }
    let datos = if tipo == TipoMemoriaBeh::Ram {
        lista_memoria_beh(&campos, "data")?
    } else {
        Vec::new()
    };
    let ancho = if tipo == TipoMemoriaBeh::Ram {
        datos.len()
    } else {
        salidas_memoria.len()
    };
    if ancho == 0 || ancho > 8 || salidas_memoria.len() != ancho {
        return Err("Los puertos data y output deben tener el mismo ancho (1..=8)".to_string());
    }

    let escritura = if tipo == TipoMemoriaBeh::Ram {
        Some(campos.get("write").ok_or_else(|| {
            "Falta el campo 'write' en memory".to_string()
        })?.clone())
    } else {
        None
    };
    let reloj = if tipo == TipoMemoriaBeh::Ram {
        Some(campos.get("clock").ok_or_else(|| {
            "Falta el campo 'clock' en memory".to_string()
        })?.clone())
    } else {
        None
    };

    for pin in direcciones
        .iter()
        .chain(datos.iter())
        .chain(escritura.iter())
        .chain(reloj.iter())
    {
        if !entradas.iter().any(|entrada| entrada == pin) {
            return Err(format!(
                "El pin '{}' de memory no está declarado como entrada",
                pin,
            ));
        }
    }
    for pin in &salidas_memoria {
        if !salidas.iter().any(|salida| salida == pin) {
            return Err(format!(
                "El pin '{}' de memory no está declarado como salida",
                pin,
            ));
        }
    }
    for lista in [&direcciones, &datos, &salidas_memoria] {
        for (i, pin) in lista.iter().enumerate() {
            if lista[..i].contains(pin) {
                return Err(format!("Pin '{}' repetido en memory", pin));
            }
        }
    }

    let profundidad = 1usize << direcciones.len();
    let valores = if let Some(valor) = campos.get("init") {
        let valores = valor
            .split(',')
            .map(valor_inicial_memoria_beh)
            .collect::<Result<Vec<_>, _>>()?;
        if valores.len() > profundidad
            || (tipo == TipoMemoriaBeh::Rom && valores.len() != profundidad)
        {
            return Err(format!(
                "La inicialización requiere {} valores para ROM y como máximo {} para RAM",
                profundidad, profundidad,
            ));
        }
        let maximo = if ancho == 8 {
            u8::MAX
        } else {
            ((1u16 << ancho) - 1) as u8
        };
        if valores.iter().any(|valor| *valor > maximo) {
            return Err(format!("Los valores iniciales no caben en {} bits", ancho));
        }
        valores
    } else if tipo == TipoMemoriaBeh::Rom {
        return Err("La declaración ROM requiere el campo 'init'".to_string());
    } else {
        Vec::new()
    };
    let mut inicial = vec![0; profundidad];
    for (indice, valor) in valores.into_iter().enumerate() {
        inicial[indice] = valor;
    }

    Ok(Some(ConfigMemoriaBeh {
        tipo,
        direcciones,
        datos,
        salidas: salidas_memoria,
        escritura,
        reloj,
        inicial,
    }))
}

// ==========================================
// Bloque 10: Carga de Chips desde Disco
// ==========================================
// Carga un archivo `.chp` o `.beh` desde disco de forma recursiva en `DatosChip`.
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
    let contenido = fs::read_to_string(ruta)
        .map_err(|e| {
            format!(
                "Error leyendo {:?}: {}",
                ruta, e,
            )
        })?;

    if es_ruta_beh(ruta) {
        return cargar_datos_beh_desde_str(
            nombre_limpio,
            &contenido,
        );
    }

    let mut rutas_activas =
        vec![identidad_ruta(ruta)];
    cargar_datos_chip_desde_str_interno(
        nombre_limpio,
        &contenido,
        carpeta,
        estricto,
        &mut rutas_activas,
    )
}

// ==========================================
// Bloque 11: Constructor de Chip Conductual
// ==========================================
// Construye un `DatosChip` conductual a partir de un `ChipBeh`.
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
        pines_entrada: (0..entradas.len())
            .collect(),
        nombres_entrada: entradas.to_vec(),
        pines_salida: (0..salidas.len()).collect(),
        nombres_salida: salidas.to_vec(),
        codigo_beh: Some(codigo.to_string()),
    }
}
