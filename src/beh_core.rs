// =========================================================================
// BLOQUE 1: Importaciones y estructuras de datos base
// =========================================================================

use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Representa un chip en modo conductual asociado a un .chp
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