  // ==========================================
// Fichero: src/vhdl.rs
// ==========================================

// ==========================================
// Fichero: src/vhdl.rs
// Bloque 1: Importaciones
// ==========================================
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use bevy::prelude::*;

// ==========================================
// Bloque 2: Estructuras Auxiliares de Lectura
// ==========================================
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

struct CableBusChp {
    a: usize,
    b: usize,
    ancho: usize,
}

struct InfoChipVhdl {
    entidad: String,
    n_in: usize,
    n_out: usize,
}

// ==========================================
// Bloque 3: Utilidades de Nombres, Busqueda y Buses
// ==========================================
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

fn buscar_subchip(
    carpeta: &Path,
    nombre: &str,
) -> Result<PathBuf, String> {
    let objetivo = format!("{}.chp", nombre);
    let entradas = fs::read_dir(carpeta).map_err(|e| {
        format!("Error leyendo {:?}: {}", carpeta, e)
    })?;

    for ent in entradas.flatten() {
        let ruta = ent.path();
        let nom = ruta
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        if nom.eq_ignore_ascii_case(&objetivo) {
            return Ok(ruta);
        }
    }
    Err(format!("Sub-chip no encontrado: {}", objetivo))
}

fn ancho_bus(cod_tipo: &str) -> usize {
    cod_tipo
        .strip_prefix("BUS:")
        .and_then(|r| r.split(':').next())
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(8)
        .max(1)
}

fn find_raiz(padre: &mut [usize], mut x: usize) -> usize {
    while padre[x] != x {
        padre[x] = padre[padre[x]];
        x = padre[x];
    }
    x
}

fn unir_nodos(
    padre: &mut [usize],
    a: usize,
    b: usize,
) {
    let ra = find_raiz(padre, a);
    let rb = find_raiz(padre, b);
    if ra != rb {
        padre[rb] = ra;
    }
}

// ==========================================
// Bloque 4: Generacion Recursiva de Entidades VHDL
// ==========================================
fn generar_vhdl_recursivo(
    ruta_chp: &Path,
    generados: &mut HashSet<String>,
    infos: &mut HashMap<String, InfoChipVhdl>,
    salida: &mut String,
) -> Result<InfoChipVhdl, String> {
    let carpeta = ruta_chp
        .parent()
        .unwrap_or_else(|| Path::new("chips"));

    let nombre_base = ruta_chp
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("desconocido");

    let contenido = fs::read_to_string(ruta_chp)
        .map_err(|e| {
            format!("Error leyendo {:?}: {}", ruta_chp, e)
        })?;

    generar_vhdl_desde_contenido(
        nombre_base,
        carpeta,
        &contenido,
        generados,
        infos,
        salida,
    )
}

fn generar_vhdl_desde_contenido(
    nombre_base: &str,
    carpeta: &Path,
    contenido: &str,
    generados: &mut HashSet<String>,
    infos: &mut HashMap<String, InfoChipVhdl>,
    salida: &mut String,
) -> Result<InfoChipVhdl, String> {
    let nombre_entidad =
        sanitizar_entidad_vhdl(nombre_base);

    if let Some(info) = infos.get(&nombre_entidad) {
        return Ok(InfoChipVhdl {
            entidad: info.entidad.clone(),
            n_in: info.n_in,
            n_out: info.n_out,
        });
    }

    let mut nodos: Vec<NodoChp> = Vec::new();
    let mut cables: Vec<CableChp> = Vec::new();
    let mut cables_bus: Vec<CableBusChp> = Vec::new();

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
        } else if partes[0] == "CABLE" && partes.len() >= 6
        {
            let orig: usize =
                partes[1].parse().unwrap_or(0);
            let dest: usize =
                partes[2].parse().unwrap_or(0);
            let pin_in: usize =
                partes[3].parse().unwrap_or(0);
            let pin_out: usize =
                partes[5].parse().unwrap_or(0);
            cables.push(CableChp {
                orig,
                dest,
                pin_in,
                pin_out,
            });
        } else if partes[0] == "CABLE_BUS"
            && partes.len() >= 5
        {
            let a: usize = partes[1].parse().unwrap_or(0);
            let b: usize = partes[2].parse().unwrap_or(0);
            let ancho: usize =
                partes[4].parse().unwrap_or(8);
            cables_bus.push(CableBusChp { a, b, ancho });
        }
    }

    // 1. Generar primero todos los sub-chips anidados
    let mut info_subchips: HashMap<usize, InfoChipVhdl> =
        HashMap::new();
    for (idx, nodo) in nodos.iter().enumerate() {
        if let Some(nom_sub) =
            nodo.cod_tipo.strip_prefix("CHIP:")
        {
            let ruta_sub =
                buscar_subchip(carpeta, nom_sub)?;
            let info_sub = generar_vhdl_recursivo(
                &ruta_sub,
                generados,
                infos,
                salida,
            )?;
            info_subchips.insert(idx, info_sub);
        }
    }

    // 2. Agrupar nodos BUS conectados por CABLE_BUS
    let mut padre: Vec<usize> =
        (0..nodos.len()).collect();
    for cb in &cables_bus {
        if cb.a < nodos.len() && cb.b < nodos.len() {
            unir_nodos(&mut padre, cb.a, cb.b);
        }
    }

    let mut anchos_red_bus: HashMap<usize, usize> =
        HashMap::new();
    for (idx, nodo) in nodos.iter().enumerate() {
        if nodo.cod_tipo.starts_with("BUS:") {
            let raiz = find_raiz(&mut padre, idx);
            let w = ancho_bus(&nodo.cod_tipo);
            let ent =
                anchos_red_bus.entry(raiz).or_insert(w);
            if w > *ent {
                *ent = w;
            }
        }
    }

    // 3. Ordenar pines de entrada y salida (Y descendente)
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

    if !generados.contains(&nombre_entidad) {
        generados.insert(nombre_entidad.clone());

        salida.push_str(
            "------------------------------------------\n",
        );
        salida.push_str(&format!(
            "-- Entidad: {} (desde {})\n",
            nombre_entidad, nombre_base
        ));
        salida.push_str(
            "------------------------------------------\n",
        );
        salida.push_str("library IEEE;\n");
        salida.push_str("use IEEE.STD_LOGIC_1164.ALL;\n\n");

        for (bit, &idx) in pines_in.iter().enumerate() {
            salida.push_str(&format!(
                "-- entradas({}) => {}\n",
                bit, nodos[idx].etiqueta
            ));
        }
        for (bit, &idx) in pines_out.iter().enumerate() {
            salida.push_str(&format!(
                "-- salidas({})  => {}\n",
                bit, nodos[idx].etiqueta
            ));
        }
        salida.push_str("\n");

        salida.push_str(&format!(
            "entity {} is\n",
            nombre_entidad
        ));
        salida.push_str("    Port (\n");
        salida.push_str(&format!(
            "        entradas : in  STD_LOGIC_VECTOR(\
            {} downto 0);\n",
            n_in - 1
        ));
        salida.push_str(&format!(
            "        salidas  : out STD_LOGIC_VECTOR(\
            {} downto 0)\n",
            n_out - 1
        ));
        salida.push_str("    );\n");
        salida.push_str(&format!(
            "end {};\n\n",
            nombre_entidad
        ));

        salida.push_str(&format!(
            "architecture Behavioral of {} is\n",
            nombre_entidad
        ));

        // Señales de nodos simples
        for (idx, nodo) in nodos.iter().enumerate() {
            if nodo.cod_tipo.starts_with("CHIP:") {
                let info = &info_subchips[&idx];
                salida.push_str(&format!(
                    "    signal sub_in_{}  : \
                    STD_LOGIC_VECTOR({} downto 0) \
                    := (others => '0');\n",
                    idx,
                    info.n_in - 1
                ));
                salida.push_str(&format!(
                    "    signal sub_out_{} : \
                    STD_LOGIC_VECTOR({} downto 0) \
                    := (others => '0');\n",
                    idx,
                    info.n_out - 1
                ));
            } else if !nodo.cod_tipo.starts_with("BUS:") {
                salida.push_str(&format!(
                    "    signal n_{} : STD_LOGIC := '0';\n",
                    idx
                ));
            }
        }

        // Señales de redes de bus
        let mut raices_bus: Vec<usize> =
            anchos_red_bus.keys().copied().collect();
        raices_bus.sort();
        for raiz in &raices_bus {
            let w = anchos_red_bus[raiz];
            salida.push_str(&format!(
                "    signal bus_{} : \
                STD_LOGIC_VECTOR({} downto 0) \
                := (others => '0');\n",
                raiz,
                w - 1
            ));
        }

        salida.push_str("begin\n\n");

        // Entradas externas
        for (bit, &idx) in pines_in.iter().enumerate() {
            salida.push_str(&format!(
                "    n_{} <= entradas({});\n",
                idx, bit
            ));
        }
        salida.push_str("\n");

        // Helper para obtener la señal origen de un cable
        let senal_origen = |orig: usize,
                            pin_out: usize,
                            padre_ref: &mut Vec<usize>|
         -> String {
            let cod = &nodos[orig].cod_tipo;
            if cod.starts_with("CHIP:") {
                format!("sub_out_{}({})", orig, pin_out)
            } else if cod.starts_with("BUS:") {
                let r = find_raiz(padre_ref, orig);
                format!("bus_{}({})", r, pin_out)
            } else {
                format!("n_{}", orig)
            }
        };

        // Helper para combinar fuentes hacia un (dest, pin)
        let expr_pin = |dest_idx: usize,
                        pin: usize,
                        padre_ref: &mut Vec<usize>|
         -> String {
            let mut fuentes: Vec<String> = Vec::new();
            for c in &cables {
                if c.dest == dest_idx && c.pin_in == pin {
                    fuentes.push(senal_origen(
                        c.orig,
                        c.pin_out,
                        padre_ref,
                    ));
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

        // Ecuaciones de redes de bus
        for &raiz in &raices_bus {
            let w = anchos_red_bus[&raiz];
            for k in 0..w {
                let mut fuentes: Vec<String> = Vec::new();
                for c in &cables {
                    if nodos[c.dest]
                        .cod_tipo
                        .starts_with("BUS:")
                        && find_raiz(&mut padre, c.dest)
                            == raiz
                        && c.pin_in == k
                    {
                        fuentes.push(senal_origen(
                            c.orig,
                            c.pin_out,
                            &mut padre,
                        ));
                    }
                }
                let expr = if fuentes.is_empty() {
                    "'0'".to_string()
                } else if fuentes.len() == 1 {
                    fuentes[0].clone()
                } else {
                    format!("({})", fuentes.join(" or "))
                };
                salida.push_str(&format!(
                    "    bus_{}({}) <= {};\n",
                    raiz, k, expr
                ));
            }
        }
        if !raices_bus.is_empty() {
            salida.push_str("\n");
        }

        // Puertas, LEDs e instancias de sub-chips
        for (idx, nodo) in nodos.iter().enumerate() {
            if nodo.rol == "PIN_IN"
                || nodo.cod_tipo.starts_with("BUS:")
            {
                continue;
            }

            if nodo.cod_tipo.starts_with("CHIP:") {
                let info = &info_subchips[&idx];
                for p in 0..info.n_in {
                    let expr =
                        expr_pin(idx, p, &mut padre);
                    salida.push_str(&format!(
                        "    sub_in_{}({}) <= {};\n",
                        idx, p, expr
                    ));
                }
                salida.push_str(&format!(
                    "    u_{} : entity work.{}\n",
                    idx, info.entidad
                ));
                salida.push_str("        port map (\n");
                salida.push_str(&format!(
                    "            entradas => sub_in_{},\n",
                    idx
                ));
                salida.push_str(&format!(
                    "            salidas  => sub_out_{}\n",
                    idx
                ));
                salida.push_str("        );\n\n");
            } else {
                let mut unir_pines = |n: usize, op: &str| {
                    (0..n)
                        .map(|p| expr_pin(idx, p, &mut padre))
                        .collect::<Vec<_>>()
                        .join(op)
                };

                let ecuacion = match nodo.cod_tipo.as_str()
                {
                    "AND" => unir_pines(2, " and "),
                    "AND3" => unir_pines(3, " and "),
                    "AND4" => unir_pines(4, " and "),
                    "OR" => unir_pines(2, " or "),
                    "OR3" => unir_pines(3, " or "),
                    "OR4" => unir_pines(4, " or "),
                    "NOT" => {
                        format!("not {}", expr_pin(idx, 0, &mut padre))
                    }
                    "NAND" => {
                        format!(
                            "not ({})",
                            unir_pines(2, " and ")
                        )
                    }
                    "NOR" => {
                        format!(
                            "not ({})",
                            unir_pines(2, " or ")
                        )
                    }
                    "XOR" => unir_pines(2, " xor "),
                    "XNOR" => {
                        format!(
                            "not ({})",
                            unir_pines(2, " xor ")
                        )
                    }
                    "TRI" => unir_pines(2, " and "),
                    "LED" => expr_pin(idx, 0, &mut padre),
                    _ => "'0'".to_string(),
                };

                salida.push_str(&format!(
                    "    n_{} <= {};\n",
                    idx, ecuacion
                ));
            }
        }

        salida.push_str("\n");

        // Salidas externas
        for (bit, &idx) in pines_out.iter().enumerate() {
            salida.push_str(&format!(
                "    salidas({}) <= n_{};\n",
                bit, idx
            ));
        }

        salida.push_str("\nend Behavioral;\n\n");
    }

    let info_final = InfoChipVhdl {
        entidad: nombre_entidad.clone(),
        n_in,
        n_out,
    };
    infos.insert(
        nombre_entidad,
        InfoChipVhdl {
            entidad: info_final.entidad.clone(),
            n_in: info_final.n_in,
            n_out: info_final.n_out,
        },
    );

    Ok(info_final)
}

pub fn exportar_chip_a_vhdl(
    ruta_chp: &Path,
) -> Result<String, String> {
    let mut generados = HashSet::new();
    let mut infos = HashMap::new();
    let mut vhdl = String::new();
    vhdl.push_str(
        "-- Generado automaticamente desde el simulador\n\n",
    );

    let info = generar_vhdl_recursivo(
        ruta_chp,
        &mut generados,
        &mut infos,
        &mut vhdl,
    )?;

    fs::create_dir_all("vhdl").map_err(|e| {
        format!("Error creando carpeta vhdl/: {}", e)
    })?;

    let ruta_salida = format!("vhdl/{}.vhd", info.entidad);
    fs::write(&ruta_salida, vhdl).map_err(|e| {
        format!("Error guardando {}: {}", ruta_salida, e)
    })?;

    Ok(ruta_salida)
}

// ==========================================
// Bloque 5: Sistema Bevy para Exportar con F8 (o Ctrl+V)
// ==========================================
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
        println!(
            "Error: no se pudo leer la carpeta chips/"
        );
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
                    println!(
                        "Error exportando VHDL: {}",
                        err
                    );
                }
            }
        }
    }

    if !encontrado {
        println!("No se encontro and3.chp en chips/");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generar_vhdl_puerta_n(cod_tipo: &str, n: usize) -> String {
        let mut chp = String::new();
        for p in 0..n {
            let y = 100.0 - (p as f32) * 25.0;
            chp.push_str(&format!(
                "NODO|INT|-500|{}|0|1|PIN_IN|I{}\n",
                y, p
            ));
        }
        chp.push_str(&format!(
            "NODO|{}|0|0|0|1|LIBRE|\n",
            cod_tipo
        ));
        chp.push_str("NODO|LED|500|0|0|1|PIN_OUT|OUT\n");
        let idx_puerta = n;
        let idx_led = n + 1;
        for p in 0..n {
            chp.push_str(&format!(
                "CABLE|{}|{}|{}||0\n",
                p, idx_puerta, p
            ));
        }
        chp.push_str(&format!(
            "CABLE|{}|{}|0||0\n",
            idx_puerta, idx_led
        ));

        let mut generados = HashSet::new();
        let mut infos = HashMap::new();
        let mut salida = String::new();
        generar_vhdl_desde_contenido(
            &format!("pba_{}", cod_tipo),
            Path::new("chips"),
            &chp,
            &mut generados,
            &mut infos,
            &mut salida,
        )
        .expect("vhdl valido");
        salida
    }

    #[test]
    fn test_vhdl_and3_and4_or3_or4() {
        let v_and3 = generar_vhdl_puerta_n("AND3", 3);
        assert!(v_and3.contains("n_3 <= n_0 and n_1 and n_2;"));

        let v_and4 = generar_vhdl_puerta_n("AND4", 4);
        assert!(v_and4.contains("n_4 <= n_0 and n_1 and n_2 and n_3;"));

        let v_or3 = generar_vhdl_puerta_n("OR3", 3);
        assert!(v_or3.contains("n_3 <= n_0 or n_1 or n_2;"));

        let v_or4 = generar_vhdl_puerta_n("OR4", 4);
        assert!(v_or4.contains("n_4 <= n_0 or n_1 or n_2 or n_3;"));
    }
}