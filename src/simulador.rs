// ==========================================
// Fichero: src/simulador.rs
// Bloque 1: Importaciones
// ==========================================
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

// ==========================================
// Bloque 2: Estructuras del Circuito
// ==========================================
struct NodoSim {
    cod_tipo: String,
    y: f32,
    rol: String,
    etiqueta: String,
    subchip: Option<Box<Circuito>>,
    num_salidas: usize,
}

struct CableSim {
    orig: usize,
    dest: usize,
    pin_in: usize,
    pin_out: usize,
}

struct CableBusSim {
    a: usize,
    b: usize,
    ancho: usize,
}

pub struct Circuito {
    nodos: Vec<NodoSim>,
    cables: Vec<CableSim>,
    cables_bus: Vec<CableBusSim>,
    pines_in: Vec<usize>,
    pines_out: Vec<usize>,
    // Estado persistente: salidas[nodo][pin_out]
    salidas_nodo: Vec<Vec<bool>>,
}

// ==========================================
// Bloque 3: Busqueda de Ficheros de Sub-chips
// ==========================================
fn buscar_fichero_chip(
    carpeta: &Path,
    nombre: &str,
) -> Result<PathBuf, String> {
    let objetivo = format!("{}.chp", nombre);
    let entradas = fs::read_dir(carpeta)
        .map_err(|e| {
            format!(
                "Error leyendo {:?}: {}",
                carpeta, e
            )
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

fn ancho_bus(cod_tipo: &str) -> usize {
    let partes: Vec<&str> = cod_tipo
        .split(':')
        .collect();
    if partes.len() >= 2 {
        partes[1].parse::<usize>().unwrap_or(1)
    } else {
        1
    }
}

// ==========================================
// Bloque 4: Carga Recursiva desde .chp
// ==========================================
impl Circuito {
    pub fn cargar(
        ruta: &Path,
    ) -> Result<Self, String> {
        let carpeta = ruta
            .parent()
            .unwrap_or_else(|| Path::new("chips"));

        let contenido = fs::read_to_string(ruta)
            .map_err(|e| {
                format!(
                    "Error leyendo {:?}: {}",
                    ruta, e
                )
            })?;

        Self::cargar_desde_str(&contenido, carpeta)
    }

    pub fn cargar_desde_str(
        contenido: &str,
        carpeta: &Path,
    ) -> Result<Self, String> {

        let mut nodos = Vec::new();
        let mut cables = Vec::new();
        let mut cables_bus = Vec::new();

        for linea in contenido.lines() {
            let p: Vec<&str> = linea
                .split('|')
                .collect();
            if p.is_empty() {
                continue;
            }

            if p[0] == "NODO" && p.len() >= 8 {
                let cod_tipo = p[1].to_string();
                let y = p[3]
                    .parse::<f32>()
                    .unwrap_or(0.0);
                let rol = p[6].to_string();
                let etiqueta = p[7].to_string();

                let (subchip, num_salidas) =
                    if let Some(nom) =
                        cod_tipo.strip_prefix("CHIP:")
                    {
                        let r_sub =
                            buscar_fichero_chip(
                                carpeta,
                                nom,
                            )?;
                        let sub =
                            Circuito::cargar(&r_sub)?;
                        let n_out = sub
                            .pines_out
                            .len()
                            .max(1);
                        (Some(Box::new(sub)), n_out)
                    } else if cod_tipo
                        .starts_with("BUS:")
                    {
                        (None, ancho_bus(&cod_tipo))
                    } else {
                        (None, 1)
                    };

                nodos.push(NodoSim {
                    cod_tipo,
                    y,
                    rol,
                    etiqueta,
                    subchip,
                    num_salidas,
                });
            } else if p[0] == "CABLE"
                && p.len() >= 6
            {
                let orig = p[1]
                    .parse::<usize>()
                    .unwrap_or(0);
                let dest = p[2]
                    .parse::<usize>()
                    .unwrap_or(0);
                let pin_in = p[3]
                    .parse::<usize>()
                    .unwrap_or(0);
                let pin_out = p[5]
                    .parse::<usize>()
                    .unwrap_or(0);

                cables.push(CableSim {
                    orig,
                    dest,
                    pin_in,
                    pin_out,
                });
            } else if p[0] == "CABLE_BUS"
                && p.len() >= 5
            {
                let a = p[1]
                    .parse::<usize>()
                    .unwrap_or(0);
                let b = p[2]
                    .parse::<usize>()
                    .unwrap_or(0);
                let ancho = p[4]
                    .parse::<usize>()
                    .unwrap_or(0);

                cables_bus.push(CableBusSim {
                    a,
                    b,
                    ancho,
                });
            }
        }

        let mut pines_in = Vec::new();
        let mut pines_out = Vec::new();

        for (i, n) in nodos.iter().enumerate() {
            if n.rol == "PIN_IN" {
                pines_in.push(i);
            } else if n.rol == "PIN_OUT" {
                pines_out.push(i);
            }
        }

        // Orden de arriba a abajo (Y descendente)
        pines_in.sort_by(|&a, &b| {
            nodos[b]
                .y
                .partial_cmp(&nodos[a].y)
                .unwrap_or(Ordering::Equal)
        });
        pines_out.sort_by(|&a, &b| {
            nodos[b]
                .y
                .partial_cmp(&nodos[a].y)
                .unwrap_or(Ordering::Equal)
        });

        let salidas_nodo = nodos
            .iter()
            .map(|n| vec![false; n.num_salidas])
            .collect();

        Ok(Self {
            nodos,
            cables,
            cables_bus,
            pines_in,
            pines_out,
            salidas_nodo,
        })
    }

// ==========================================
// Bloque 5: Consulta de Nombres de Pines
// ==========================================
    pub fn nombres_entradas(&self) -> Vec<String> {
        self.pines_in
            .iter()
            .map(|&i| self.nodos[i].etiqueta.clone())
            .collect()
    }

    pub fn nombres_salidas(&self) -> Vec<String> {
        self.pines_out
            .iter()
            .map(|&i| self.nodos[i].etiqueta.clone())
            .collect()
    }

// ==========================================
// Bloque 6: Evaluacion con Estado Persistente
// ==========================================
    pub fn evaluar(
        &mut self,
        entradas: &[bool],
    ) -> Vec<bool> {
        // Aplicar entradas a los nodos PIN_IN
        for (bit, &idx) in
            self.pines_in.iter().enumerate()
        {
            if let Some(&val) = entradas.get(bit) {
                self.salidas_nodo[idx][0] = val;
            }
        }

        // Propagar hasta estabilizar el circuito
        let max_pasos = (self.nodos.len() * 2).max(16);
        for _ in 0..max_pasos {
            let mut cambio = false;
            let estado_actual =
                self.salidas_nodo.clone();

            // 1. Evaluar puertas, subchips y entradas de bus
            for i in 0..self.nodos.len() {
                if self.nodos[i].rol == "PIN_IN" {
                    continue;
                }

                let nuevas = if self.nodos[i]
                    .subchip
                    .is_some()
                {
                    let n_in = self.nodos[i]
                        .subchip
                        .as_ref()
                        .unwrap()
                        .pines_in
                        .len();
                    let mut ent_sub =
                        vec![false; n_in];
                    for pin in 0..n_in {
                        ent_sub[pin] = leer_pin(
                            &self.cables,
                            &estado_actual,
                            i,
                            pin,
                        );
                    }
                    self.nodos[i]
                        .subchip
                        .as_mut()
                        .unwrap()
                        .evaluar(&ent_sub)
                } else if self.nodos[i]
                    .cod_tipo
                    .starts_with("BUS:")
                {
                    let ancho =
                        self.nodos[i].num_salidas;
                    let mut res = vec![false; ancho];
                    for pin in 0..ancho {
                        res[pin] = leer_pin(
                            &self.cables,
                            &estado_actual,
                            i,
                            pin,
                        );
                    }
                    res
                } else {
                    let pin = |p: usize| {
                        leer_pin(
                            &self.cables,
                            &estado_actual,
                            i,
                            p,
                        )
                    };

                    let val = match self.nodos[i]
                        .cod_tipo
                        .as_str()
                    {
                        "AND" => (0..2).all(&pin),
                        "AND3" => (0..3).all(&pin),
                        "AND4" => (0..4).all(&pin),
                        "OR" => (0..2).any(&pin),
                        "OR3" => (0..3).any(&pin),
                        "OR4" => (0..4).any(&pin),
                        "NOT" => !pin(0),
                        "NAND" => !(0..2).all(&pin),
                        "NOR" => !(0..2).any(&pin),
                        "XOR" => pin(0) ^ pin(1),
                        "XNOR" => !(pin(0) ^ pin(1)),
                        "TRI" => pin(0) && pin(1),
                        "LED" => pin(0),
                        _ => false,
                    };
                    vec![val]
                };

                if nuevas != self.salidas_nodo[i] {
                    self.salidas_nodo[i] = nuevas;
                    cambio = true;
                }
            }

            // 2. Propagar buses bidireccionalmente sin latch-up
            loop {
                let mut bus_cambio = false;
                for cb in &self.cables_bus {
                    for k in 0..cb.ancho {
                        let va = self.salidas_nodo[cb.a]
                            .get(k)
                            .copied()
                            .unwrap_or(false);
                        let vb = self.salidas_nodo[cb.b]
                            .get(k)
                            .copied()
                            .unwrap_or(false);
                        let unido = va || vb;
                        if unido && !va {
                            self.salidas_nodo[cb.a][k] =
                                true;
                            bus_cambio = true;
                            cambio = true;
                        }
                        if unido && !vb {
                            self.salidas_nodo[cb.b][k] =
                                true;
                            bus_cambio = true;
                            cambio = true;
                        }
                    }
                }
                if !bus_cambio {
                    break;
                }
            }

            if !cambio {
                break;
            }
        }

        self.pines_out
            .iter()
            .map(|&idx| self.salidas_nodo[idx][0])
            .collect()
    }
}

// ==========================================
// Bloque 7: Lectura de Pines de Entrada
// ==========================================
fn leer_pin(
    cables: &[CableSim],
    estado: &[Vec<bool>],
    dest: usize,
    pin_in: usize,
) -> bool {
    let mut valor = false;
    for c in cables {
        if c.dest == dest && c.pin_in == pin_in {
            if let Some(sal) = estado.get(c.orig) {
                if let Some(&bit) =
                    sal.get(c.pin_out)
                {
                    if bit {
                        valor = true;
                    }
                }
            }
        }
    }
    valor
}

#[cfg(test)]
mod tests {
    use super::*;

    fn circuito_puerta_n(cod_tipo: &str, n: usize) -> Circuito {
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
        Circuito::cargar_desde_str(&chp, Path::new("chips"))
            .expect("circuito de prueba valido")
    }

    #[test]
    fn test_primitivas_and3_and4_or3_or4() {
        let mut and3 = circuito_puerta_n("AND3", 3);
        let mut or3 = circuito_puerta_n("OR3", 3);
        for v in 0..8u8 {
            let ent = [
                (v & 4) != 0,
                (v & 2) != 0,
                (v & 1) != 0,
            ];
            assert_eq!(and3.evaluar(&ent), vec![v == 7]);
            assert_eq!(or3.evaluar(&ent), vec![v != 0]);
        }

        let mut and4 = circuito_puerta_n("AND4", 4);
        let mut or4 = circuito_puerta_n("OR4", 4);
        for v in 0..16u8 {
            let ent = [
                (v & 8) != 0,
                (v & 4) != 0,
                (v & 2) != 0,
                (v & 1) != 0,
            ];
            assert_eq!(and4.evaluar(&ent), vec![v == 15]);
            assert_eq!(or4.evaluar(&ent), vec![v != 0]);
        }
    }
}