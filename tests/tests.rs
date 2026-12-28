use std::path::Path;
use simulador_circuitos::simulador::Circuito;

fn cargar_chip(nombre: &str) -> Circuito {
    let ruta = Path::new("chips").join(nombre);
    Circuito::cargar(&ruta)
        .unwrap_or_else(|error| panic!("Error cargando {:?}: {}", ruta, error))
}

fn evaluar_con_pines(
    circuito: &mut Circuito,
    entradas: &[(&str, bool)],
) -> Vec<(String, bool)> {
    let valores = circuito
        .nombres_entradas()
        .iter()
        .map(|nombre| {
            entradas
                .iter()
                .find(|(etiqueta, _)| *etiqueta == nombre)
                .map(|(_, valor)| *valor)
                .unwrap_or_else(|| panic!("Falta asignar el pin de entrada {}", nombre))
        })
        .collect::<Vec<_>>();
    let salidas = circuito.evaluar(&valores);

    circuito
        .nombres_salidas()
        .into_iter()
        .zip(salidas)
        .collect()
}

fn salida_por_nombre(salidas: &[(String, bool)], nombre: &str) -> bool {
    salidas
        .iter()
        .find(|(etiqueta, _)| etiqueta == nombre)
        .map(|(_, valor)| *valor)
        .unwrap_or_else(|| panic!("No existe el pin de salida {}", nombre))
}

#[test]
fn prueba_halfadder_chp() {
    let mut circuito = cargar_chip("halfadder.chp");

    for a in [false, true] {
        for b in [false, true] {
            let salidas = evaluar_con_pines(&mut circuito, &[("A", a), ("B", b)]);
            assert_eq!(salida_por_nombre(&salidas, "SUM"), a ^ b, "A={a}, B={b}");
            assert_eq!(salida_por_nombre(&salidas, "CARRY"), a && b, "A={a}, B={b}");
        }
    }
}

#[test]
fn prueba_reg8_chp_almacena_y_retiene_byte() {
    let mut circuito = cargar_chip("reg8.chp");
    let entradas_reg8 = |dato: u8, store: bool, clock: bool| {
        [
            ("D7", dato & 0x80 != 0),
            ("D6", dato & 0x40 != 0),
            ("D5", dato & 0x20 != 0),
            ("D4", dato & 0x10 != 0),
            ("D3", dato & 0x08 != 0),
            ("D2", dato & 0x04 != 0),
            ("D1", dato & 0x02 != 0),
            ("D0", dato & 0x01 != 0),
            ("STORE", store),
            ("CLOCK", clock),
        ]
    };

    evaluar_con_pines(&mut circuito, &entradas_reg8(0xA5, true, false));
    let almacenado = evaluar_con_pines(&mut circuito, &entradas_reg8(0xA5, true, true));
    for bit in 0..8 {
        let esperado = 0xA5 & (1 << bit) != 0;
        assert_eq!(
            salida_por_nombre(&almacenado, &format!("Q{bit}")),
            esperado,
            "Q{bit} tras almacenar 0xA5"
        );
    }

    evaluar_con_pines(&mut circuito, &entradas_reg8(0x5A, false, false));
    let retenido = evaluar_con_pines(&mut circuito, &entradas_reg8(0x5A, false, true));
    for bit in 0..8 {
        let esperado = 0xA5 & (1 << bit) != 0;
        assert_eq!(
            salida_por_nombre(&retenido, &format!("Q{bit}")),
            esperado,
            "Q{bit} debe conservar 0xA5 con STORE desactivado"
        );
    }
}
