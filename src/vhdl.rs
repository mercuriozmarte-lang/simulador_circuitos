// ==========================================
// Fichero: src/vhdl.rs
// ==========================================

// --- Bloque 1: Importaciones ---
use std::fs;
use std::path::Path;
use bevy::prelude::*;

// --- Bloque 2: Estructuras Auxiliares de Lectura ---
struct NodoChp {
    cod_tipo: String,
    y: f32,
    rol: String,
    etiqueta: String,
}

struct CableChp {
    orig: usize,
    dest: usize,
    pin_in: usize,
    pin_out: usize,
}

// --- Bloque 3: Sanitización de Nombres VHDL ---
pub fn sanitizar_entidad_vhdl(nombre: &str) -> String {
    let mut limpio = String::from("chip_");
    for c in nombre.chars() {
        if c.is_ascii_alphanumeric() {
            limpio.push(c.to_ascii_lowercase());
        } else {
            limpio.push('_');
        }
    }
    limpio
}

// --- Bloque 4: Conversión de un Fichero .chp a Código VHDL ---
pub fn exportar_chip_a_vhdl(ruta_chp: &Path) -> Result<String, String> {
    let contenido = fs::read_to_string(ruta_chp)
        .map_err(|e| format!("Error leyendo {:?}: {}", ruta_chp, e))?;

    let nombre_base = ruta_chp
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("desconocido");

    let nombre_entidad = sanitizar_entidad_vhdl(nombre_base);

    let mut nodos: Vec<NodoChp> = Vec::new();
    let mut cables: Vec<CableChp> = Vec::new();

    for linea in contenido.lines() {
        let partes: Vec<&str> = linea.split('|').collect();
        if partes.is_empty() {
            continue;
        }

        if partes[0] == "NODO" && partes.len() >= 8 {
            let y: f32 = partes[3].parse().unwrap_or(0.0);
            nodos.push(NodoChp {
                cod_tipo: partes[1].to_string(),
                y,
                rol: partes[6].to_string(),
                etiqueta: partes[7].to_string(),
            });
        } else if partes[0] == "CABLE" && partes.len() >= 6 {
            let orig: usize = partes[1].parse().unwrap_or(0);
            let dest: usize = partes[2].parse().unwrap_or(0);
            let pin_in: usize = partes[3].parse().unwrap_or(0);
            let pin_out: usize = partes[5].parse().unwrap_or(0);
            cables.push(CableChp {
                orig,
                dest,
                pin_in,
                pin_out,
            });
        }
    }

    // Ordenar pines de entrada y salida de arriba a abajo (Y descendente)
    let mut pines_in: Vec<usize> = Vec::new();
    let mut pines_out: Vec<usize> = Vec::new();

    for (idx, nodo) in nodos.iter().enumerate() {
        if nodo.rol == "PIN_IN" {
            pines_in.push(idx);
        } else if nodo.rol == "PIN_OUT" {
            pines_out.push(idx);
        }
    }

    pines_in.sort_by(|&a, &b| {
        nodos[b]
            .y
            .partial_cmp(&nodos[a].y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    pines_out.sort_by(|&a, &b| {
        nodos[b]
            .y
            .partial_cmp(&nodos[a].y)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    if pines_in.is_empty() || pines_out.is_empty() {
        return Err(format!(
            "El chip {} no tiene PIN_IN o PIN_OUT",
            nombre_base
        ));
    }

    let n_in = pines_in.len();
    let n_out = pines_out.len();

    let mut vhdl = String::new();
    vhdl.push_str("-- Generado automaticamente desde el simulador Rust\n");
    vhdl.push_str("library IEEE;\n");
    vhdl.push_str("use IEEE.STD_LOGIC_1164.ALL;\n\n");

    // Comentario con el mapeo de pines
    for (bit, &idx) in pines_in.iter().enumerate() {
        vhdl.push_str(&format!(
            "-- entradas({}) => {}\n",
            bit, nodos[idx].etiqueta
        ));
    }
    for (bit, &idx) in pines_out.iter().enumerate() {
        vhdl.push_str(&format!(
            "-- salidas({})  => {}\n",
            bit, nodos[idx].etiqueta
        ));
    }
    vhdl.push_str("\n");

    // Declaración de la entidad
    vhdl.push_str(&format!("entity {} is\n", nombre_entidad));
    vhdl.push_str("    Port (\n");
    vhdl.push_str(&format!(
        "        entradas : in  STD_LOGIC_VECTOR({} downto 0);\n",
        n_in - 1
    ));
    vhdl.push_str(&format!(
        "        salidas  : out STD_LOGIC_VECTOR({} downto 0)\n",
        n_out - 1
    ));
    vhdl.push_str("    );\n");
    vhdl.push_str(&format!("end {};\n\n", nombre_entidad));

    // Arquitectura estructural
    vhdl.push_str(&format!(
        "architecture Behavioral of {} is\n",
        nombre_entidad
    ));

    // Señal interna por cada nodo
    for idx in 0..nodos.len() {
        vhdl.push_str(&format!(
            "    signal n_{} : STD_LOGIC := '0';\n",
            idx
        ));
    }

    vhdl.push_str("begin\n\n");

    // Asignar entradas externas a sus nodos PIN_IN
    for (bit, &idx) in pines_in.iter().enumerate() {
        vhdl.push_str(&format!(
            "    n_{} <= entradas({});\n",
            idx, bit
        ));
    }
    vhdl.push_str("\n");

    // Función auxiliar para obtener la expresión VHDL de un pin de entrada de un nodo
    let expr_entrada = |dest_idx: usize, pin: usize| -> String {
        let mut fuentes: Vec<String> = Vec::new();
        for c in cables.iter() {
            if c.dest == dest_idx && c.pin_in == pin {
                let _ = c.pin_out;
                fuentes.push(format!("n_{}", c.orig));
            }
        }
        if fuentes.is_empty() {
            "'0'".to_string()
        } else if fuentes.len() == 1 {
            fuentes[0].clone()
        } else {
            format!("({})", fuentes.join(" or "))
        }
    };

    // Ecuaciones lógicas de puertas y LEDs
    for (idx, nodo) in nodos.iter().enumerate() {
        if nodo.rol == "PIN_IN" {
            continue;
        }

        let in0 = expr_entrada(idx, 0);
        let in1 = expr_entrada(idx, 1);

        let ecuacion = match nodo.cod_tipo.as_str() {
            "AND" => format!("{} and {}", in0, in1),
            "OR" => format!("{} or {}", in0, in1),
            "NOT" => format!("not {}", in0),
            "NAND" => format!("not ({} and {})", in0, in1),
            "NOR" => format!("not ({} or {})", in0, in1),
            "XOR" => format!("{} xor {}", in0, in1),
            "XNOR" => format!("not ({} xor {})", in0, in1),
            "TRI" => format!("{} and {}", in0, in1),
            "LED" => in0,
            _ => "'0'".to_string(),
        };

        vhdl.push_str(&format!("    n_{} <= {};\n", idx, ecuacion));
    }

    vhdl.push_str("\n");

    // Asignar nodos PIN_OUT a salidas externas
    for (bit, &idx) in pines_out.iter().enumerate() {
        vhdl.push_str(&format!(
            "    salidas({}) <= n_{};\n",
            bit, idx
        ));
    }

    vhdl.push_str("\nend Behavioral;\n");

    fs::create_dir_all("vhdl")
        .map_err(|e| format!("Error creando carpeta vhdl/: {}", e))?;

    let ruta_salida = format!("vhdl/{}.vhd", nombre_entidad);
    fs::write(&ruta_salida, vhdl)
        .map_err(|e| format!("Error guardando {}: {}", ruta_salida, e))?;

    Ok(ruta_salida)
}

// --- Bloque 5: Sistema Bevy para Exportar con F8 (o Ctrl+V) ---
pub fn gestionar_exportacion_vhdl(
    keys: Res<ButtonInput<KeyCode>>,
) {
    let ctrl = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight);
    let disparar = keys.just_pressed(KeyCode::F8)
        || (ctrl && keys.just_pressed(KeyCode::KeyV));

    if !disparar {
        return;
    }

    println!("Exportacion VHDL solicitada...");

    let Ok(entradas_dir) = fs::read_dir("chips") else {
        println!("Error: no se pudo leer la carpeta chips/");
        return;
    };

    let mut encontrado = false;
    for entrada in entradas_dir.flatten() {
        let ruta = entrada.path();
        let nombre = ruta
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if nombre.eq_ignore_ascii_case("and3.chp") {
            encontrado = true;
            match exportar_chip_a_vhdl(&ruta) {
                Ok(fichero) => {
                    println!(
                        "VHDL generado correctamente: {}",
                        fichero
                    );
                }
                Err(err) => {
                    println!("Error exportando VHDL: {}", err);
                }
            }
        }
    }

    if !encontrado {
        println!("No se encontro and3.chp en chips/");
    }
}