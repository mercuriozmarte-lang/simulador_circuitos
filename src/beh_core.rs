// =========================================================================
// BLOQUE 1: Importaciones y estructuras de datos base
// =========================================================================

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Representa un chip en modo conductual asociado a un .chp o .beh
#[derive(Clone, Debug)]
pub struct ChipBeh {
    pub nombre: String,
    pub entradas: Vec<String>,
    pub salidas: Vec<String>,
    pub codigo: String,
}

// =========================================================================
// BLOQUE 2: Resolución de rutas de ficheros .beh
// =========================================================================

/// Devuelve la ruta al fichero .beh dentro de la carpeta indicada
pub fn ruta_beh(
    carpeta: &Path,
    nombre: &str,
) -> PathBuf {
    let mut nombre_limpio = nombre.to_string();
    nombre_limpio = nombre_limpio.to_lowercase();
    let nombre_archivo = format!(
        "{}.beh",
        nombre_limpio
    );
    carpeta.join(nombre_archivo)
}

/// Comprueba si existe un fichero .beh para el chip indicado
pub fn existe_beh(
    carpeta: &Path,
    nombre: &str,
) -> bool {
    let ruta = ruta_beh(carpeta, nombre);
    ruta.exists()
}

// =========================================================================
// BLOQUE 3: Generación de plantilla inicial desde las barras PIN_IN/PIN_OUT
// =========================================================================

/// Crea un ChipBeh con una plantilla de código lista para editar
pub fn crear_plantilla(
    nombre: &str,
    entradas: &[String],
    salidas: &[String],
) -> ChipBeh {
    let mut lineas: Vec<String> = Vec::new();
    lineas.push(
        "// Entradas disponibles:".to_string()
    );
    for e in entradas {
        let linea = format!("//   in  {}", e);
        lineas.push(linea);
    }
    lineas.push(
        "// Salidas disponibles:".to_string()
    );
    for s in salidas {
        let linea = format!("//   out {}", s);
        lineas.push(linea);
    }
    lineas.push("".to_string());
    lineas.push("comb {".to_string());
    for s in salidas {
        let asignacion = format!(
            "    {} = 0;",
            s
        );
        lineas.push(asignacion);
    }
    lineas.push("}".to_string());

    let codigo = lineas.join("\n");

    ChipBeh {
        nombre: nombre.to_string(),
        entradas: entradas.to_vec(),
        salidas: salidas.to_vec(),
        codigo,
    }
}

// =========================================================================
// BLOQUE 4: Guardado y carga de ficheros .beh
// =========================================================================

/// Guarda el código conductual en un fichero .beh en disco
pub fn guardar_beh(
    carpeta: &Path,
    chip: &ChipBeh,
) -> Result<(), String> {
    if let Err(e) = fs::create_dir_all(carpeta) {
        let msg = format!(
            "Error creando carpeta {:?}: {}",
            carpeta,
            e
        );
        return Err(msg);
    }
    let ruta = ruta_beh(
        carpeta,
        &chip.nombre,
    );
    let resultado = fs::write(
        &ruta,
        &chip.codigo,
    );
    match resultado {
        Ok(()) => Ok(()),
        Err(e) => {
            let msg = format!(
                "Error guardando {:?}: {}",
                ruta,
                e
            );
            Err(msg)
        }
    }
}

/// Carga el código conductual desde un fichero .beh en disco
pub fn cargar_beh(
    carpeta: &Path,
    nombre: &str,
    entradas: &[String],
    salidas: &[String],
) -> Result<ChipBeh, String> {
    let ruta = ruta_beh(carpeta, nombre);
    let resultado = fs::read_to_string(&ruta);
    match resultado {
        Ok(codigo) => {
            let chip = ChipBeh {
                nombre: nombre.to_string(),
                entradas: entradas.to_vec(),
                salidas: salidas.to_vec(),
                codigo,
            };
            Ok(chip)
        }
        Err(e) => {
            let msg = format!(
                "Error leyendo {:?}: {}",
                ruta,
                e
            );
            Err(msg)
        }
    }
}

/// Extrae listas `in` y `out` de un .beh simple (lineas `in A, B` / `out Y`)
fn parsear_puertos_beh(
    codigo: &str,
) -> (Vec<String>, Vec<String>) {
    let mut entradas = Vec::new();
    let mut salidas = Vec::new();

    for linea_raw in codigo.lines() {
        let linea = linea_raw.trim();
        if linea.is_empty() || linea.starts_with('#') || linea.starts_with("//") {
            continue;
        }
        if let Some(resto) = linea.strip_prefix("in ") {
            for p in resto.split(',') {
                let nom = p.trim();
                if !nom.is_empty() {
                    entradas.push(nom.to_string());
                }
            }
        } else if let Some(resto) = linea.strip_prefix("out ") {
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

/// Carga un .beh deduciendo entradas/salidas de su cabecera (con fallback)
pub fn cargar_beh_auto(
    carpeta: &Path,
    nombre: &str,
    entradas_fallback: &[String],
    salidas_fallback: &[String],
) -> Result<ChipBeh, String> {
    let ruta = ruta_beh(carpeta, nombre);
    cargar_beh_auto_desde_ruta(
        &ruta,
        nombre,
        entradas_fallback,
        salidas_fallback,
    )
}

/// Carga un `.beh` desde una ruta exacta y deduce sus puertos de la cabecera.
pub fn cargar_beh_auto_desde_ruta(
    ruta: &Path,
    nombre: &str,
    entradas_fallback: &[String],
    salidas_fallback: &[String],
) -> Result<ChipBeh, String> {
    let codigo = fs::read_to_string(ruta).map_err(|e| {
        format!("Error leyendo {:?}: {}", ruta, e)
    })?;

    let (mut entradas, mut salidas) = parsear_puertos_beh(&codigo);
    if entradas.is_empty() {
        entradas = entradas_fallback.to_vec();
    }
    if salidas.is_empty() {
        salidas = salidas_fallback.to_vec();
    }

    Ok(ChipBeh {
        nombre: nombre.to_string(),
        entradas,
        salidas,
        codigo,
    })
}

/// Evalua un `ChipBeh` a partir de un slice de bits de entrada en orden
pub fn evaluar_chip_beh_bits(
    chip: &ChipBeh,
    bits_entrada: &[bool],
) -> crate::beh_eval::ResultadoEval {
    let mut mapa: HashMap<String, u8> = HashMap::new();
    for (i, nom) in chip.entradas.iter().enumerate() {
        let v = if bits_entrada.get(i).copied().unwrap_or(false) {
            1
        } else {
            0
        };
        mapa.insert(nom.clone(), v);
    }
    crate::beh_eval::evaluar_comb(
        &chip.codigo,
        &mapa,
        &chip.salidas,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargar_beh_auto_desde_ruta_usa_el_archivo_indicado() {
        let marca = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema valido")
            .as_nanos();
        let carpeta = std::env::temp_dir().join(format!(
            "simulador_beh_ruta_{}_{}",
            std::process::id(),
            marca,
        ));
        fs::create_dir(&carpeta)
            .expect("crear carpeta temporal de prueba");
        let ruta = carpeta.join("ChipEspecial.beh");
        fs::write(&ruta, "in A\nout Y\nY = A;\n")
            .expect("escribir archivo BEH de prueba");

        let chip = cargar_beh_auto_desde_ruta(
            &ruta,
            "ChipEspecial",
            &[],
            &[],
        )
        .expect("cargar archivo BEH desde la ruta exacta");

        assert_eq!(chip.entradas, vec!["A"]);
        assert_eq!(chip.salidas, vec!["Y"]);
        assert_eq!(chip.codigo, "in A\nout Y\nY = A;\n");
        let _ = fs::remove_dir_all(&carpeta);
    }
}