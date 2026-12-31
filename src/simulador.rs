// ==========================================
// Fichero: src/simulador.rs
// Bloque 1: Importaciones y Estructuras
// ==========================================
use std::fs;
use std::path::{Path, PathBuf};
use crate::formato_chp::{
    ancho_bus,
    buscar_fichero_chip,
    parsear_chp_desde_str,
    CableBusChp,
    CableChp,
};

struct NodoSim {
    cod_tipo: String,
    rol: String,
    etiqueta: String,
    subchip: Option<Box<Circuito>>,
    num_salidas: usize,
}

pub struct Circuito {
    nodos: Vec<NodoSim>,
    cables: Vec<CableChp>,
    cables_bus: Vec<CableBusChp>,
    pines_in: Vec<usize>,
    pines_out: Vec<usize>,
    // Estado persistente: salidas[nodo][pin_out]
    salidas_nodo: Vec<Vec<bool>>,
}

// ==========================================
// Bloque 2: Carga Recursiva desde .chp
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

        let mut rutas_activas = vec![
            fs::canonicalize(ruta).unwrap_or_else(|_| ruta.to_path_buf()),
        ];
        Self::cargar_interno(&contenido, carpeta, &mut rutas_activas)
    }

    pub fn cargar_desde_str(
        contenido: &str,
        carpeta: &Path,
    ) -> Result<Self, String> {
        Self::cargar_interno(contenido, carpeta, &mut Vec::new())
    }

    fn cargar_interno(
        contenido: &str,
        carpeta: &Path,
        rutas_activas: &mut Vec<PathBuf>,
    ) -> Result<Self, String> {
        let chp = parsear_chp_desde_str(contenido)?;
        let mut nodos = Vec::with_capacity(chp.nodos.len());

        for n in chp.nodos {
            let (subchip, num_salidas) =
                if let Some(nom) =
                    n.cod_tipo.strip_prefix("CHIP:")
                {
                    let r_sub =
                        buscar_fichero_chip(carpeta, nom)?;
                    let identidad = fs::canonicalize(&r_sub)
                        .unwrap_or_else(|_| r_sub.clone());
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
                    let contenido_sub = fs::read_to_string(&r_sub)
                        .map_err(|e| {
                            format!("Error leyendo {:?}: {}", r_sub, e)
                        })?;
                    rutas_activas.push(identidad);
                    let resultado_sub = Self::cargar_interno(
                        &contenido_sub,
                        carpeta,
                        rutas_activas,
                    );
                    rutas_activas.pop();
                    let sub = resultado_sub?;
                    let n_out = sub.pines_out.len().max(1);
                    (Some(Box::new(sub)), n_out)
                } else if n.cod_tipo.starts_with("BUS:") {
                    (None, ancho_bus(&n.cod_tipo))
                } else {
                    (None, 1)
                };

            nodos.push(NodoSim {
                cod_tipo: n.cod_tipo,
                rol: n.rol,
                etiqueta: n.etiqueta,
                subchip,
                num_salidas,
            });
        }

        let salidas_nodo = nodos
            .iter()
            .map(|n| vec![false; n.num_salidas])
            .collect();

        Ok(Self {
            nodos,
            cables: chp.cables,
            cables_bus: chp.cables_bus,
            pines_in: chp.pines_in,
            pines_out: chp.pines_out,
            salidas_nodo,
        })
    }

    // ==========================================
    // Bloque 3: Consulta de Nombres de Pines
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
    // Bloque 4: Evaluación con Estado Persistente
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
// Bloque 5: Lectura de Pines de Entrada
// ==========================================
fn leer_pin(
    cables: &[CableChp],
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

// ==========================================
// Bloque 6: Pruebas Unitarias
// ==========================================
#[cfg(test)]
mod tests {
    use super::*;

    fn carpeta_temporal() -> PathBuf {
        let marca = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("reloj del sistema valido")
            .as_nanos();
        let carpeta = std::env::temp_dir().join(format!(
            "simulador_recursion_chip_{}_{}",
            std::process::id(),
            marca,
        ));
        fs::create_dir(&carpeta)
            .expect("crear carpeta temporal de prueba");
        carpeta
    }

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

    #[test]
    fn rechaza_ciclo_entre_subchips_al_simular() {
        let carpeta = carpeta_temporal();
        let ruta_a = carpeta.join("a.chp");
        fs::write(&ruta_a, "NODO|CHIP:b|0|0|0|1|LIBRE|\n")
            .expect("escribir chip A de prueba");
        fs::write(
            carpeta.join("b.chp"),
            "NODO|CHIP:a|0|0|0|1|LIBRE|\n",
        )
            .expect("escribir chip B de prueba");

        let resultado = Circuito::cargar(&ruta_a);
        let _ = fs::remove_dir_all(&carpeta);

        assert!(matches!(resultado, Err(ref error) if error.contains("Ciclo de sub-chips")));
    }
}
