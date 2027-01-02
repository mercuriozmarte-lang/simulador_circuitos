// ==========================================
// Fichero: tests/tests.rs
// Bloque 1: Importaciones y utilidades
// ==========================================
use std::path::Path;
use simulador_circuitos::formato_chp::{
    cargar_datos_chip,
    cargar_datos_chip_desde_str,
    DatosChip,
    EstadoRedChip,
    NodoInternoChip,
};
use simulador_circuitos::motor_chip::{
    simular_red_chip,
    simular_red_chip_con_errores,
};
use simulador_circuitos::simulador::Circuito;

fn bits_msb(valor: u8, n: usize) -> Vec<bool> {
    let mut res = Vec::with_capacity(n);
    for i in (0..n).rev() {
        res.push(((valor >> i) & 1) != 0);
    }
    res
}

fn a_u8_msb(bits: &[bool]) -> u8 {
    let mut val = 0u8;
    for &b in bits {
        val = (val << 1) | if b { 1 } else { 0 };
    }
    val
}

fn cargar(nombre: &str) -> Circuito {
    let ruta = format!("chips/{}", nombre);
    Circuito::cargar(Path::new(&ruta))
        .unwrap_or_else(|e| {
            panic!("Error cargando {}: {}", ruta, e)
        })
}

fn cargar_puerta(
    cod_tipo: &str,
    cantidad_entradas: usize,
) -> Circuito {
    let nodo_puerta = cantidad_entradas;
    let nodo_salida = nodo_puerta + 1;
    let mut contenido = String::new();

    for pin in 0..cantidad_entradas {
        contenido.push_str(&format!(
            "NODO|INT|-500|{}|0|1|PIN_IN|I{}\n",
            pin * 50,
            pin
        ));
    }

    contenido.push_str(&format!(
        "NODO|{}|0|0|0|1|LIBRE|\n\
         NODO|LED|500|0|0|1|PIN_OUT|Y\n",
        cod_tipo
    ));

    for pin in 0..cantidad_entradas {
        contenido.push_str(&format!(
            "CABLE|{}|{}|{}||0\n",
            pin, nodo_puerta, pin
        ));
    }
    contenido.push_str(&format!(
        "CABLE|{}|{}|0||0",
        nodo_puerta, nodo_salida
    ));

    Circuito::cargar_desde_str(
        &contenido,
        Path::new("chips"),
    )
        .unwrap_or_else(|e| {
            panic!(
                "Error construyendo {}: {}",
                cod_tipo, e
            )
        })
}

// ==========================================
// Bloque 2: Puertas basicas y zeroflag
// ==========================================
#[test]
fn test_and3_and4_or4() {
    for (cod_tipo, cantidad_entradas, combinaciones) in [
        ("AND3", 3, 8u8),
        ("AND4", 4, 16),
        ("OR4", 4, 16),
    ] {
        let mut puerta =
            cargar_puerta(cod_tipo, cantidad_entradas);
        for v in 0..combinaciones {
            let esperado = match cod_tipo {
                "AND3" | "AND4" => v == combinaciones - 1,
                "OR4" => v != 0,
                _ => unreachable!(),
            };
            assert_eq!(
                puerta.evaluar(&bits_msb(
                    v,
                    cantidad_entradas
                ))[0],
                esperado,
                "{} con entrada {}",
                cod_tipo,
                v
            );
        }
    }
}

#[test]
fn test_zeroflag() {
    let mut zf = cargar("zero8.chp");
    for v in 0..=255u8 {
        let ent = bits_msb(v, 8);
        assert_eq!(
            zf.evaluar(&ent)[0],
            v == 0,
            "Fallo zeroflag en {}",
            v
        );
    }
}

// ==========================================
// Bloque 3: Buffers, negate y shifter
// ==========================================
#[test]
fn test_buffers() {
    let mut b4 = cargar("buff.chp");
    for v in 0..16u8 {
        let mut e0 = bits_msb(v, 4);
        e0.push(false);
        assert_eq!(a_u8_msb(&b4.evaluar(&e0)), 0);

        let mut e1 = bits_msb(v, 4);
        e1.push(true);
        assert_eq!(a_u8_msb(&b4.evaluar(&e1)), v);
    }

    for nom in ["8buffer.chp", "bbuffer.chp"] {
        let mut b8 = cargar(nom);
        for v in [0u8, 1, 85, 170, 255] {
            let mut e0 = bits_msb(v, 8);
            e0.push(false);
            assert_eq!(a_u8_msb(&b8.evaluar(&e0)), 0);

            let mut e1 = bits_msb(v, 8);
            e1.push(true);
            assert_eq!(a_u8_msb(&b8.evaluar(&e1)), v);
        }
    }
}

#[test]
fn test_negate() {
    let mut neg = cargar("negate.chp");
    for v in [0u8, 1, 42, 170, 255] {
        let mut e0 = vec![false];
        e0.extend(bits_msb(v, 8));
        assert_eq!(a_u8_msb(&neg.evaluar(&e0)), v);

        // Con ENABLE=true hace complemento a 2
        let mut e1 = vec![true];
        e1.extend(bits_msb(v, 8));
        assert_eq!(
            a_u8_msb(&neg.evaluar(&e1)),
            v.wrapping_neg()
        );
    }
}

#[test]
fn test_updwnshift() {
    let mut sh = cargar("updwnshift.chp");
    let v = 0b0011_0100u8;

    // Sin desplazamiento
    let mut e_none = bits_msb(v, 8);
    e_none.extend([false, false]);
    let s_none = a_u8_msb(&sh.evaluar(&e_none));
    assert!(s_none == v || s_none == 0);

    // Shift UP (izquierda << 1)
    let mut e_up = bits_msb(v, 8);
    e_up.extend([true, false]);
    assert_eq!(a_u8_msb(&sh.evaluar(&e_up)), v << 1);

    // Shift DOWN (derecha >> 1)
    let mut e_dn = bits_msb(v, 8);
    e_dn.extend([false, true]);
    assert_eq!(a_u8_msb(&sh.evaluar(&e_dn)), v >> 1);
}

// ==========================================
// Bloque 4: Comparadores (1, 4 y 8 bits)
// ==========================================
#[test]
fn test_comparadores() {
    let mut c1 = cargar("comparator.chp");
    for a in 0..2u8 {
        for b in 0..2u8 {
            let s = c1.evaluar(&[a != 0, b != 0]);
            assert_eq!(s, vec![a > b, a == b, a < b]);
        }
    }

    let mut c4 = cargar("4bitcomp.chp");
    for a in 0..16u8 {
        for b in 0..16u8 {
            let mut ent = bits_msb(a, 4);
            ent.extend(bits_msb(b, 4));
            let s = c4.evaluar(&ent);
            assert_eq!(s, vec![a > b, a == b, a < b]);
        }
    }

    let mut c8 = cargar("8bitcomp.chp");
    let casos = [0u8, 1, 127, 128, 200, 255];
    for &a in &casos {
        for &b in &casos {
            let mut ent = bits_msb(a, 8);
            ent.extend(bits_msb(b, 8));
            let s = c8.evaluar(&ent);
            assert_eq!(s, vec![a > b, a == b, a < b]);
        }
    }
}

// ==========================================
// Bloque 5: Sumadores y restadores
// ==========================================
#[test]
fn test_adder_1bit() {
    let mut add = cargar("adder.chp");
    for a in 0..2u8 {
        for b in 0..2u8 {
            for cin in 0..2u8 {
                let s = add.evaluar(&[
                    a != 0,
                    b != 0,
                    cin != 0,
                ]);
                let suma = a + b + cin;
                assert_eq!(
                    s,
                    vec![
                        (suma & 1) != 0,
                        (suma & 2) != 0
                    ]
                );
            }
        }
    }
}

#[test]
fn test_adder4_variantes() {
    let lista = ["adder4.chp", "miadder4.chp"];
    for nom in lista {
        let mut chip = cargar(nom);
        for a in 0..16u8 {
            for b in 0..16u8 {
                for cin in 0..2u8 {
                    let mut ent = bits_msb(a, 4);
                    ent.extend(bits_msb(b, 4));
                    ent.push(cin != 0);

                    let sal = chip.evaluar(&ent);
                    let suma = a + b + cin;
                    assert_eq!(
                        sal[0],
                        (suma & 16) != 0,
                        "COUT fallo en {}",
                        nom
                    );
                    assert_eq!(
                        a_u8_msb(&sal[1..5]),
                        suma & 15,
                        "SUM fallo en {}",
                        nom
                    );
                }
            }
        }
    }
}

#[test]
fn test_adder8_y_addsub8() {
    let mut add8 = cargar("adder8.chp");
    let pares = [
        (0u8, 0u8, 0u8),
        (10, 20, 0),
        (255, 1, 0),
        (127, 128, 1),
        (200, 100, 0),
    ];
    for (a, b, cin) in pares {
        // IN: B7..B0, A7..A0, CIN
        let mut ent = bits_msb(b, 8);
        ent.extend(bits_msb(a, 8));
        ent.push(cin != 0);

        let sal = add8.evaluar(&ent);
        let suma = (a as u16)
            + (b as u16)
            + (cin as u16);
        assert_eq!(sal[0], suma > 255);
        assert_eq!(
            a_u8_msb(&sal[1..9]),
            (suma & 0xFF) as u8
        );
    }

    for nom in ["8bitaddsub.chp", "addsub8.chp"] {
        let mut chip = cargar(nom);
        // Suma: 50 + 25 = 75 (SUBTRACT=0, CIN=0)
        let mut ent_s = bits_msb(25, 8);
        ent_s.extend(bits_msb(50, 8));
        ent_s.extend([false, false]);
        let sal_s = chip.evaluar(&ent_s);
        assert_eq!(
            a_u8_msb(&sal_s[1..9]),
            75,
            "Suma fallo en {}",
            nom
        );

        // Resta: 50 - 25 = 25 (SUBTRACT=1, CIN=1)
        let mut ent_r = bits_msb(25, 8);
        ent_r.extend(bits_msb(50, 8));
        ent_r.extend([true, true]);
        let sal_r = chip.evaluar(&ent_r);
        assert_eq!(
            a_u8_msb(&sal_r[1..9]),
            25,
            "Resta fallo en {}",
            nom
        );
    }
}

// ==========================================
// Bloque 6: LogicChip, ArithmaticUnit y ALU
// ==========================================
#[test]
fn test_logicchip() {
    let mut lc = cargar("logicchip.chp");
    let a = 0b1010_1100u8;
    let b = 0b1100_1010u8;

    // NOT, AND, OR, XOR
    let pruebas = [
        ([true, false, false, false], !a),
        ([false, true, false, false], a & b),
        ([false, false, true, false], a | b),
        ([false, false, false, true], a ^ b),
    ];

    for (ctrl, esp) in pruebas {
        let mut ent = bits_msb(a, 8);
        ent.extend(bits_msb(b, 8));
        ent.extend(ctrl);
        assert_eq!(a_u8_msb(&lc.evaluar(&ent)), esp);
    }
}

#[test]
fn test_arithmaticunit_y_alu() {
    let mut au = cargar("arithmaticunit.chp");
    // ADD: 30 + 12 = 42
    let mut ent = bits_msb(30, 8);
    ent.extend(bits_msb(12, 8));
    ent.extend([true, false, false, false]);
    let sal = au.evaluar(&ent);
    assert_eq!(a_u8_msb(&sal[1..9]), 42);

    // SUB: 30 - 12 = 18
    let mut ent_sub = bits_msb(30, 8);
    ent_sub.extend(bits_msb(12, 8));
    ent_sub.extend([false, true, false, false]);
    let sal_sub = au.evaluar(&ent_sub);
    assert_eq!(a_u8_msb(&sal_sub[1..9]), 18);

    // ALU: ADD 40 + 2 = 42
    let mut alu = cargar("alu.chp");
    let mut e_alu = bits_msb(40, 8);
    e_alu.extend(bits_msb(2, 8));
    // ADD,SUB,INC,DEC,NOT,AND,OR,XOR
    e_alu.extend([
        true, false, false, false,
        false, false, false, false,
    ]);
    let s_alu = alu.evaluar(&e_alu);
    // OUT: A>B, A=B, A<B, COUT, ZERO, D7..D0
    assert_eq!(s_alu[0], true);
    assert_eq!(s_alu[4], false);
    assert_eq!(a_u8_msb(&s_alu[5..13]), 42);
}

// ==========================================
// Bloque 7: Secuenciales (Latch, FF, Regs)
// ==========================================
#[test]
fn test_dlatch_y_dflipflop() {
    let mut dl = cargar("dlatch.chp");
    assert_eq!(dl.evaluar(&[true, true])[0], true);
    assert_eq!(dl.evaluar(&[false, false])[0], true);
    assert_eq!(dl.evaluar(&[false, true])[0], false);

    let mut ff = cargar("dflipflop.chp");
    ff.evaluar(&[true, false]);
    assert_eq!(ff.evaluar(&[true, true])[0], true);
    assert_eq!(ff.evaluar(&[false, false])[0], true);
    assert_eq!(ff.evaluar(&[false, true])[0], false);
}

#[test]
fn test_registros_1_4_8() {
    // REG1: DATA, STORE, CLOCK
    let mut r1 = cargar("reg1.chp");
    r1.evaluar(&[true, true, false]);
    assert_eq!(
        r1.evaluar(&[true, true, true])[0],
        true
    );
    assert_eq!(
        r1.evaluar(&[false, false, false])[0],
        true
    );
    assert_eq!(
        r1.evaluar(&[false, false, true])[0],
        true
    );

    // REG4: D3..D0, STORE, CLOCK
    let mut r4 = cargar("reg4.chp");
    let mut e_load = bits_msb(0b1010, 4);
    e_load.extend([true, false]);
    r4.evaluar(&e_load);
    let mut e_clk = bits_msb(0b1010, 4);
    e_clk.extend([true, true]);
    assert_eq!(a_u8_msb(&r4.evaluar(&e_clk)), 0b1010);

    // REG8: D7..D0, STORE, CLOCK
    let mut r8 = cargar("reg8.chp");
    let mut e8_l = bits_msb(0xA5, 8);
    e8_l.extend([true, false]);
    r8.evaluar(&e8_l);
    let mut e8_c = bits_msb(0xA5, 8);
    e8_c.extend([true, true]);
    assert_eq!(a_u8_msb(&r8.evaluar(&e8_c)), 0xA5);
}

// ==========================================
// Bloque 8: BCD y Drivers de Display
// ==========================================
#[test]
fn test_dabble_y_doubledabble() {
    let mut dab = cargar("dabble.chp");
    for v in 0..10u8 {
        let esp = if v >= 5 { v + 3 } else { v };
        let sal = dab.evaluar(&bits_msb(v, 4));
        assert_eq!(a_u8_msb(&sal), esp);
    }

    let mut dd = cargar("doubledabble.chp");
    for v in [0u8, 7, 42, 99, 123, 255] {
        let sal = dd.evaluar(&bits_msb(v, 8));
        let cent = a_u8_msb(&sal[0..2]);
        let dec = a_u8_msb(&sal[2..6]);
        let uni = a_u8_msb(&sal[6..10]);
        assert_eq!(cent, v / 100);
        assert_eq!(dec, (v / 10) % 10);
        assert_eq!(uni, v % 10);
    }
}

#[test]
fn test_displays_carga_y_evaluacion() {
    // seg7drv: 0 -> A,B,C,D,E,F encendidos, G apagado
    let mut s7 = cargar("seg7drv.chp");
    let seg0 = s7.evaluar(&bits_msb(0, 4));
    assert_eq!(
        seg0,
        vec![true, true, true, true, true, true, false]
    );

    // blankdrv y twocompdrv: verificacion basica
    let mut blk = cargar("blankdrv.chp");
    assert_eq!(blk.evaluar(&[false; 6]).len(), 10);

    let mut two = cargar("twocompdrv.chp");
    assert_eq!(two.evaluar(&[false; 10]).len(), 24);
}

// ==========================================
// Bloque 9: Motor en vivo (motor_chip)
// ==========================================
fn cargar_motor(
    nombre: &str,
) -> (DatosChip, EstadoRedChip) {
    let ruta = format!("chips/{}", nombre);
    let datos = cargar_datos_chip(Path::new(&ruta), true)
        .unwrap_or_else(|e| {
            panic!("Error cargando {}: {}", ruta, e)
        });
    let mem = EstadoRedChip::nuevo_desde_datos(&datos);
    (datos, mem)
}

fn eval_motor(
    datos: &DatosChip,
    mem: &mut EstadoRedChip,
    ent: &[bool],
) -> Vec<bool> {
    let max_pasos = (datos.nodos.len() * 4).max(48);
    let mut salida = Vec::new();
    for _ in 0..max_pasos {
        let antes = mem.clone();
        salida = simular_red_chip(datos, mem, ent);
        if *mem == antes {
            return salida;
        }
    }
    salida
}

#[test]
fn test_motor_chip_combinacionales_y_alu() {
    // Primitivas AND3, AND4, OR3, OR4 en motor_chip
    let chp_and3 = "\
NODO|INT|-500|50|0|1|PIN_IN|A
NODO|INT|-500|25|0|1|PIN_IN|B
NODO|INT|-500|0|0|1|PIN_IN|C
NODO|AND3|0|0|0|1|LIBRE|
NODO|LED|500|0|0|1|PIN_OUT|Y
CABLE|0|3|0||0
CABLE|1|3|1||0
CABLE|2|3|2||0
CABLE|3|4|0||0";
    let d_and3 = cargar_datos_chip_desde_str(
        "PBA_AND3",
        chp_and3,
        Path::new("chips"),
        true,
    )
        .unwrap();
    let mut m_and3 =
        EstadoRedChip::nuevo_desde_datos(&d_and3);
    for v in 0..8u8 {
        let ent = bits_msb(v, 3);
        assert_eq!(
            eval_motor(&d_and3, &mut m_and3, &ent),
            vec![v == 7]
        );
    }

    // zeroflag, adder8, 8bitcomp, logicchip, alu
    let (d_zf, mut m_zf) = cargar_motor("zero8.chp");
    assert_eq!(
        eval_motor(&d_zf, &mut m_zf, &[false; 8]),
        vec![true]
    );
    assert_eq!(
        eval_motor(&d_zf, &mut m_zf, &bits_msb(42, 8)),
        vec![false]
    );

    let (d_add8, mut m_add8) = cargar_motor("adder8.chp");
    let mut ent_add = bits_msb(200, 8);
    ent_add.extend(bits_msb(100, 8));
    ent_add.push(false);
    let sal_add =
        eval_motor(&d_add8, &mut m_add8, &ent_add);
    assert_eq!(sal_add[0], true);
    assert_eq!(a_u8_msb(&sal_add[1..9]), 44);

    let (d_alu, mut m_alu) = cargar_motor("alu.chp");
    let mut ent_alu = bits_msb(40, 8);
    ent_alu.extend(bits_msb(2, 8));
    ent_alu.extend([
        true, false, false, false,
        false, false, false, false,
    ]);
    let sal_alu =
        eval_motor(&d_alu, &mut m_alu, &ent_alu);
    assert_eq!(sal_alu[0], true);
    assert_eq!(sal_alu[4], false);
    assert_eq!(a_u8_msb(&sal_alu[5..13]), 42);
}

#[test]
fn test_motor_chip_secuencial_reg8() {
    let (d_r8, mut m_r8) = cargar_motor("reg8.chp");
    let mut load = bits_msb(0xA5, 8);
    load.extend([true, false]);
    eval_motor(&d_r8, &mut m_r8, &load);

    let mut clk = bits_msb(0xA5, 8);
    clk.extend([true, true]);
    let out_loaded =
        eval_motor(&d_r8, &mut m_r8, &clk);
    assert_eq!(a_u8_msb(&out_loaded), 0xA5);

    // Con STORE=0 y otro dato en entrada, debe retener 0xA5
    let mut hold = bits_msb(0x3C, 8);
    hold.extend([false, false]);
    assert_eq!(
        a_u8_msb(&eval_motor(&d_r8, &mut m_r8, &hold)),
        0xA5
    );
    let mut hold_clk = bits_msb(0x3C, 8);
    hold_clk.extend([false, true]);
    assert_eq!(
        a_u8_msb(&eval_motor(
            &d_r8,
            &mut m_r8,
            &hold_clk
        )),
        0xA5
    );
}

#[test]
fn test_motor_chip_alu8_carga_y_suma_basica() {
    let (datos, mut mem) = cargar_motor("alu8.chp");

    // Orden según PIN_IN en alu8.chp:
    // B2, B1, B0, SEL_LOGIC, SEL_ROT, LEFT, IN_R, IN_L,
    // IS_LOGIC, IS_AND, SUB_MODE, ZERO, ONE,
    // B3, B4, B5, B6, B7, OP0, OP1, OP2, CIN_F,
    // A0, A1, A2, A3, A4, A5, A6, A7
    let mut ent = vec![false; datos.pines_entrada.len()];
    let poner_pin =
        |ent: &mut Vec<bool>, nombre: &str, val: bool| {
            if let Some(idx) = datos
                .nombres_entrada
                .iter()
                .position(|n| n == nombre)
            {
                ent[idx] = val;
            }
        };

    // A = 3 (A0=1, A1=1), B = 2 (B1=1), CIN_F = 0
    poner_pin(&mut ent, "A0", true);
    poner_pin(&mut ent, "A1", true);
    poner_pin(&mut ent, "B1", true);

    let sal = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        sal.len(),
        datos.pines_salida.len(),
        "Número de salidas en alu8.chp"
    );
    assert_eq!(
        leer_byte_salida(&datos, &sal, "Q"),
        5
    );
}

#[test]
fn test_motor_chip_alu8_rotacion_integrada() {
    let (datos, mut mem) = cargar_motor("alu8.chp");

    for (left, in_r, in_l, esperado) in [
        (false, true, false, 0b1100_1001),
        (true, false, true, 0b0010_0101),
    ] {
        let mut ent =
            vec![false; datos.pines_entrada.len()];
        poner_byte_msb(&datos, &mut ent, "A", 0b1001_0010);
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "SEL_LOGIC",
            false,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "SEL_ROT",
            true,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "LEFT",
            left,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "IN_R",
            in_r,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "IN_L",
            in_l,
        );

        let sal = eval_motor(&datos, &mut mem, &ent);
        assert_eq!(
            leer_byte_salida(&datos, &sal, "Q"),
            esperado,
            "LEFT={left}, IN_R={in_r}, IN_L={in_l}",
        );
    }
}

// ==========================================
// Bloque 10: Sub-bloques ALU y helpers de pines
// ==========================================
fn poner_pin_por_nombre(
    datos: &DatosChip,
    entradas: &mut [bool],
    nombre: &str,
    valor: bool,
) {
    let idx = datos
        .nombres_entrada
        .iter()
        .position(|n| n == nombre)
        .unwrap_or_else(|| {
            panic!("No existe el pin `{}`", nombre)
        });
    let entrada = entradas.get_mut(idx).unwrap_or_else(
        || panic!("Sin valor para pin `{}`", nombre),
    );
    *entrada = valor;
}

fn poner_byte_msb(
    datos: &DatosChip,
    entradas: &mut [bool],
    prefijo: &str,
    valor: u8,
) {
    for bit in 0..8 {
        let nombre = format!("{}{}", prefijo, bit);
        let activo = ((valor >> bit) & 1) != 0;
        poner_pin_por_nombre(
            datos,
            entradas,
            &nombre,
            activo,
        );
    }
}

fn leer_byte_salida(
    datos: &DatosChip,
    salidas: &[bool],
    prefijo: &str,
) -> u8 {
    let mut acc = 0u8;
    for bit in 0..8 {
        let nombre = format!("{}{}", prefijo, bit);
        let idx = datos
            .nombres_salida
            .iter()
            .position(|n| n == &nombre)
            .unwrap_or_else(|| {
                panic!("No existe salida `{}`", nombre)
            });
        let activo = salidas
            .get(idx)
            .copied()
            .unwrap_or_else(|| {
                panic!("Sin valor salida `{}`", nombre)
            });
        if activo {
            acc |= 1 << bit;
        }
    }
    acc
}

fn leer_pin_salida(
    datos: &DatosChip,
    salidas: &[bool],
    nombre: &str,
) -> bool {
    let idx = datos
        .nombres_salida
        .iter()
        .position(|n| n == nombre)
        .unwrap_or_else(|| {
            panic!("No existe salida `{}`", nombre)
        });
    salidas.get(idx).copied().unwrap_or_else(|| {
        panic!("Sin valor salida `{}`", nombre)
    })
}

#[test]
fn test_motor_chip_alulogic8_combinaciones() {
    let (datos, mut mem) = cargar_motor("alulogic8.chp");
    let a = 0b1010_1100u8;
    let b = 0b1100_1010u8;

    for op in 0..4u8 {
        let mut ent =
            vec![false; datos.pines_entrada.len()];
        poner_byte_msb(&datos, &mut ent, "A", a);
        poner_byte_msb(&datos, &mut ent, "B", b);
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "OP0",
            (op & 1) != 0,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "OP1",
            (op & 2) != 0,
        );

        let sal = eval_motor(&datos, &mut mem, &ent);
        assert_eq!(sal.len(), datos.pines_salida.len());
        let q = leer_byte_salida(&datos, &sal, "Q");
        let esperado = match op {
            0 => a & b,
            1 => a ^ b,
            2 => a | b,
            3 => 0,
            _ => unreachable!(),
        };
        assert_eq!(
            q, esperado,
            "OP={:#02b} A={:#08b} B={:#08b}",
            op, a, b
        );
    }
}

// ==========================================
// Bloque 11: Pruebas ALU, flags y mux
// ==========================================
#[test]
fn test_motor_chip_aluaddsub8_basico() {
    let (datos, mut mem) = cargar_motor("aluaddsub8.chp");
    let mut ent = vec![false; datos.pines_entrada.len()];

    poner_byte_msb(&datos, &mut ent, "A", 0x12);
    poner_byte_msb(&datos, &mut ent, "B", 0x05);
    poner_pin_por_nombre(&datos, &mut ent, "OP0", false);
    poner_pin_por_nombre(&datos, &mut ent, "OP1", false);
    poner_pin_por_nombre(&datos, &mut ent, "OP2", false);
    poner_pin_por_nombre(&datos, &mut ent, "CIN_F", false);

    let sal = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(sal.len(), datos.pines_salida.len());
    assert_eq!(leer_byte_salida(&datos, &sal, "Q"), 0x17);
}

#[test]
fn test_motor_chip_aluaddsub8_carry_y_resta() {
    let (datos, mut mem) = cargar_motor("aluaddsub8.chp");

    for (a, b, sub, cin, esperado) in [
        (0xAC, 0xCA, false, false, 0x76),
        (0x12, 0x05, true, true, 0x0D),
    ] {
        let mut ent =
            vec![false; datos.pines_entrada.len()];
        poner_byte_msb(&datos, &mut ent, "A", a);
        poner_byte_msb(&datos, &mut ent, "B", b);
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "OP0",
            false,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "OP1",
            sub,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "OP2",
            false,
        );
        poner_pin_por_nombre(
            &datos,
            &mut ent,
            "CIN_F",
            cin,
        );

        let sal = eval_motor(&datos, &mut mem, &ent);
        assert_eq!(
            leer_byte_salida(&datos, &sal, "Q"),
            esperado,
            "A={a:#04x}, B={b:#04x}, SUB={sub}, CIN={cin}",
        );
    }
}

#[test]
fn test_motor_chip_alurot8_left_y_right() {
    let (datos, mut mem) = cargar_motor("alurot8.chp");
    let a = 0b1001_0010u8;

    let mut ent_der =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_der, "A", a);
    poner_pin_por_nombre(
        &datos,
        &mut ent_der,
        "LEFT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_der,
        "IN_R",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_der,
        "IN_L",
        false,
    );
    let sal_der =
        eval_motor(&datos, &mut mem, &ent_der);
    assert_eq!(sal_der.len(), datos.pines_salida.len());
    assert_eq!(
        leer_byte_salida(&datos, &sal_der, "Q"),
        0b1100_1001
    );

    let mut ent_izq =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_izq, "A", a);
    poner_pin_por_nombre(
        &datos,
        &mut ent_izq,
        "LEFT",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_izq,
        "IN_R",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_izq,
        "IN_L",
        true,
    );
    let sal_izq =
        eval_motor(&datos, &mut mem, &ent_izq);
    assert_eq!(sal_izq.len(), datos.pines_salida.len());
    assert_eq!(
        leer_byte_salida(&datos, &sal_izq, "Q"),
        0b0010_0101
    );
}

#[test]
fn test_motor_chip_alu8_integracion_flags() {
    let (datos, mut mem) = cargar_motor("alu8.chp");

    let mut ent_and =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_and, "A", 0b1010_1100);
    poner_byte_msb(&datos, &mut ent_and, "B", 0b1100_1010);
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "SEL_LOGIC",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "SEL_ROT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "IS_LOGIC",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "IS_AND",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "SUB_MODE",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "ZERO",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "ONE",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "OP0",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "OP1",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "OP2",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_and,
        "CIN_F",
        false,
    );

    let sal_and =
        eval_motor(&datos, &mut mem, &ent_and);
    assert_eq!(sal_and.len(), datos.pines_salida.len());
    let q_and = leer_byte_salida(&datos, &sal_and, "Q");
    assert_eq!(q_and, 0x88);
    assert_eq!(
        leer_pin_salida(&datos, &sal_and, "F_Z"),
        false
    );

    let mut ent_z = ent_and.clone();
    poner_byte_msb(&datos, &mut ent_z, "A", 0x00);
    poner_byte_msb(&datos, &mut ent_z, "B", 0xFF);
    let sal_z = eval_motor(&datos, &mut mem, &ent_z);
    assert_eq!(leer_byte_salida(&datos, &sal_z, "Q"), 0x00);
    assert_eq!(
        leer_pin_salida(&datos, &sal_z, "F_Z"),
        true
    );
}

#[test]
fn test_motor_chip_addsub4_suma_basica() {
    let (datos, mut mem) = cargar_motor("addsub4.chp");
    let mut entradas =
        vec![false; datos.pines_entrada.len()];
    for (nombre, valor) in [
        ("A0", false),
        ("A1", true),
        ("A2", false),
        ("A3", false),
        ("B0", true),
        ("B1", false),
        ("B2", true),
        ("B3", false),
        ("CIN", false),
        ("SUB", false),
    ] {
        poner_pin_por_nombre(
            &datos,
            &mut entradas,
            nombre,
            valor,
        );
    }
    let salidas = eval_motor(&datos, &mut mem, &entradas);
    assert_eq!(
        leer_pin_salida(&datos, &salidas, "S0"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &salidas, "S1"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &salidas, "S2"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &salidas, "S3"),
        false
    );
    assert_eq!(
        leer_pin_salida(&datos, &salidas, "COUT"),
        false
    );
}

#[test]
fn test_motor_chip_alumux8_logica_and() {
    let (datos, mut mem) = cargar_motor("alumux8.chp");
    let mut entradas =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut entradas, "A", 0b1010_1100);
    poner_byte_msb(&datos, &mut entradas, "B", 0b1100_1010);
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_LOGIC",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_ROT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "LEFT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_R",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_L",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP0",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP1",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP2",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "CIN_F",
        false,
    );

    let salidas = eval_motor(&datos, &mut mem, &entradas);
    assert_eq!(
        leer_byte_salida(&datos, &salidas, "Q"),
        0x88
    );
}

#[test]
fn test_motor_chip_alumux8_suma() {
    let (datos, mut mem) = cargar_motor("alumux8.chp");
    let mut entradas =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut entradas, "A", 0x12);
    poner_byte_msb(&datos, &mut entradas, "B", 0x05);
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_LOGIC",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_ROT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "LEFT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_R",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_L",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP0",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP1",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "OP2",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "CIN_F",
        false,
    );

    let salidas = eval_motor(&datos, &mut mem, &entradas);
    assert_eq!(
        leer_byte_salida(&datos, &salidas, "Q"),
        0x17
    );
}

#[test]
fn test_motor_chip_alumux8_rotacion() {
    let (datos, mut mem) = cargar_motor("alumux8.chp");
    let mut entradas =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(
        &datos,
        &mut entradas,
        "A",
        0b1001_0010,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_LOGIC",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "SEL_ROT",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "LEFT",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_R",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut entradas,
        "IN_L",
        false,
    );

    let salidas = eval_motor(&datos, &mut mem, &entradas);
    assert_eq!(
        leer_byte_salida(&datos, &salidas, "Q"),
        0b1100_1001
    );
}

// ==========================================
// Bloque 12: Registros BEH, RAM/ROM y errores
// ==========================================
#[test]
fn test_motor_chip_reg_flags8_carga_y_retencion() {
    let (datos, mut mem) = cargar_motor("regflags8.chp");

    // 1) Cargar patron de flags: S=1, Z=0, H=1, PV=0, N=1, C=1
    let mut ent_load =
        vec![false; datos.pines_entrada.len()];
    poner_pin_por_nombre(&datos, &mut ent_load, "D_S", true);
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "D_Z",
        false,
    );
    poner_pin_por_nombre(&datos, &mut ent_load, "D_H", true);
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "D_PV",
        false,
    );
    poner_pin_por_nombre(&datos, &mut ent_load, "D_N", true);
    poner_pin_por_nombre(&datos, &mut ent_load, "D_C", true);
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "WE_F",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_load);

    let mut ent_clk = ent_load.clone();
    poner_pin_por_nombre(&datos, &mut ent_clk, "CLK", true);
    let sal_load =
        eval_motor(&datos, &mut mem, &ent_clk);

    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_S"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_Z"),
        false
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_H"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_PV"),
        false
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_N"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_load, "F_C"),
        true
    );

    // 2) Invertir todas las entradas con WE_F=0: debe retener el valor previo
    let mut ent_hold =
        vec![false; datos.pines_entrada.len()];
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "D_S",
        false,
    );
    poner_pin_por_nombre(&datos, &mut ent_hold, "D_Z", true);
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "D_H",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "D_PV",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "D_N",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "D_C",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "WE_F",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_hold);

    let mut ent_hold_clk = ent_hold.clone();
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold_clk,
        "CLK",
        true,
    );
    let sal_hold =
        eval_motor(&datos, &mut mem, &ent_hold_clk);

    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_S"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_Z"),
        false
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_H"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_PV"),
        false
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_N"),
        true
    );
    assert_eq!(
        leer_pin_salida(&datos, &sal_hold, "F_C"),
        true
    );
}

#[test]
fn test_motor_chip_acc8_carga_y_retencion() {
    let (datos, mut mem) = cargar_motor("acc8.chp");

    // 1) Cargar 0xA5 con WE_A=1 y flanco de CLK
    let mut ent_load =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_load, "D", 0xA5);
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "WE_A",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_load);

    let mut ent_clk = ent_load.clone();
    poner_pin_por_nombre(&datos, &mut ent_clk, "CLK", true);
    let sal_load =
        eval_motor(&datos, &mut mem, &ent_clk);
    assert_eq!(
        leer_byte_salida(&datos, &sal_load, "Q"),
        0xA5
    );

    // 2) Con WE_A=0, cambiar D a 0x3C debe retener 0xA5
    let mut ent_hold =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_hold, "D", 0x3C);
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "WE_A",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_hold);

    let mut ent_hold_clk = ent_hold.clone();
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold_clk,
        "CLK",
        true,
    );
    let sal_hold =
        eval_motor(&datos, &mut mem, &ent_hold_clk);
    assert_eq!(
        leer_byte_salida(&datos, &sal_hold, "Q"),
        0xA5
    );
}

#[test]
fn test_motor_chip_tmp8_carga_y_retencion() {
    let (datos, mut mem) = cargar_motor("tmp8.chp");

    // 1) Cargar 0x5A con WE_T=1 y flanco de CLK
    let mut ent_load =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_load, "D", 0x5A);
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "WE_T",
        true,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_load,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_load);

    let mut ent_clk = ent_load.clone();
    poner_pin_por_nombre(&datos, &mut ent_clk, "CLK", true);
    let sal_load =
        eval_motor(&datos, &mut mem, &ent_clk);
    assert_eq!(
        leer_byte_salida(&datos, &sal_load, "Q"),
        0x5A
    );

    // 2) Con WE_T=0, cambiar D a 0xC3 debe retener 0x5A
    let mut ent_hold =
        vec![false; datos.pines_entrada.len()];
    poner_byte_msb(&datos, &mut ent_hold, "D", 0xC3);
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "WE_T",
        false,
    );
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold,
        "CLK",
        false,
    );
    eval_motor(&datos, &mut mem, &ent_hold);

    let mut ent_hold_clk = ent_hold.clone();
    poner_pin_por_nombre(
        &datos,
        &mut ent_hold_clk,
        "CLK",
        true,
    );
    let sal_hold =
        eval_motor(&datos, &mut mem, &ent_hold_clk);
    assert_eq!(
        leer_byte_salida(&datos, &sal_hold, "Q"),
        0x5A
    );
}

#[test]
fn test_motor_chip_ram8_instancia_minima() {
    let codigo = concat!(
    "in ADDR0, ADDR1, D0, D1, WE, CLK\n",
    "out Q0, Q1\n",
    "memory ram {\n",
    "    address: ADDR0, ADDR1;\n",
    "    data: D0, D1;\n",
    "    output: Q0, Q1;\n",
    "    write: WE;\n",
    "    clock: CLK;\n",
    "}\n",
    );
    let entradas = vec![
        "ADDR0".to_string(),
        "ADDR1".to_string(),
        "D0".to_string(),
        "D1".to_string(),
        "WE".to_string(),
        "CLK".to_string(),
    ];
    let salidas = vec!["Q0".to_string(), "Q1".to_string()];
    let datos =
        simulador_circuitos::formato_chp::datos_chip_desde_beh(
            "ram8",
            &entradas,
            &salidas,
            codigo,
        );

    let mut mem_a =
        EstadoRedChip::nuevo_desde_datos(&datos);
    let mut mem_b =
        EstadoRedChip::nuevo_desde_datos(&datos);

    // Flanco de subida con WE=1 en addr=1 escribe 0b11
    let e_low = vec![
        true, false, true, true, true, false,
    ];
    let _ = eval_motor(&datos, &mut mem_a, &e_low);
    let e_high = vec![
        true, false, true, true, true, true,
    ];
    let _ = eval_motor(&datos, &mut mem_a, &e_high);

    // Lectura observable en mem_a con WE=0
    let e_read = vec![
        true, false, false, false, false, false,
    ];
    let sal_a = eval_motor(&datos, &mut mem_a, &e_read);
    assert_eq!(sal_a, vec![true, true]);

    // Simular mem_b en la misma direccion debe dar 0
    let sal_b = eval_motor(&datos, &mut mem_b, &e_read);
    assert_eq!(sal_b, vec![false, false]);
}

#[test]
fn test_motor_chip_rom_beh_inicializada_y_solo_lectura() {
    let codigo = concat!(
    "in A0, A1\n",
    "out Q0, Q1, Q2\n",
    "memory rom {\n",
    "    address: A0, A1;\n",
    "    output: Q0, Q1;\n",
    "    init: 0x0, 0x1, 0x2, 0x3;\n",
    "}\n",
    "comb {\n",
    "    Q2 = Q0 ^ Q1;\n",
    "}\n",
    );
    let entradas = vec!["A0".to_string(), "A1".to_string()];
    let salidas = vec![
        "Q0".to_string(),
        "Q1".to_string(),
        "Q2".to_string(),
    ];
    assert!(simulador_circuitos::beh_eval::validar_comb(
        codigo,
        &entradas,
        &salidas,
    )
        .is_empty());
    let datos =
        simulador_circuitos::formato_chp::datos_chip_desde_beh(
            "rom2x2",
            &entradas,
            &salidas,
            codigo,
        );
    let mut estado =
        EstadoRedChip::nuevo_desde_datos(&datos);

    for (direccion, esperado) in [
        (0, vec![false, false, false]),
        (1, vec![true, false, true]),
        (2, vec![false, true, true]),
        (3, vec![true, true, false]),
    ] {
        let ent =
            vec![direccion & 1 != 0, direccion & 2 != 0];
        let sal = eval_motor(&datos, &mut estado, &ent);
        assert_eq!(sal, esperado, "dirección {direccion}");
    }
    assert_eq!(estado.memoria_beh, vec![0, 1, 2, 3]);
}

#[test]
fn test_validar_memoria_beh_sin_comb_y_rechazar_memoria_invalida() {
    let entradas = vec!["A0".to_string()];
    let salidas = vec!["Q0".to_string()];
    let rom = concat!(
    "in A0\n",
    "out Q0\n",
    "memory rom {\n",
    "    address: A0;\n",
    "    output: Q0;\n",
    "    init: 0, 1;\n",
    "}\n",
    );
    assert!(simulador_circuitos::beh_eval::validar_comb(
        rom,
        &entradas,
        &salidas,
    )
        .is_empty());

    let ram_invalida = concat!(
    "in A0, D0, WE, CLK\n",
    "out Q0\n",
    "memory ram {\n",
    "    address: A0;\n",
    "    data: D0;\n",
    "    output: Q1;\n",
    "    write: WE;\n",
    "    clock: CLK;\n",
    "}\n",
    );
    let errores = simulador_circuitos::beh_eval::validar_comb(
        concat!(
        "in A0, D0, WE, CLK\n",
        "out Q0\n",
        "memory ram {\n",
        "    address: A0;\n",
        "    data: D0;\n",
        "    output: Q0;\n",
        "    write: WE;\n",
        "    clock: CLK;\n",
        "}\n",
        ),
        &[
            "A0".to_string(),
            "D0".to_string(),
            "WE".to_string(),
            "CLK".to_string(),
        ],
        &salidas,
    );
    assert!(errores.is_empty());

    let errores = simulador_circuitos::beh_eval::validar_comb(
        ram_invalida,
        &[
            "A0".to_string(),
            "D0".to_string(),
            "WE".to_string(),
            "CLK".to_string(),
        ],
        &salidas,
    );
    assert!(!errores.is_empty());
    assert!(errores[0].contains("Q1"));
}

#[test]
fn test_beh_rom2x2_archivo_ignora_bloque_comb_en_comentario() {
    let datos = cargar_datos_chip(
        Path::new("beh/rom2x2.beh"),
        false,
    )
        .expect("cargar el ejemplo BEH ROM");
    let mut estado =
        EstadoRedChip::nuevo_desde_datos(&datos);

    for (direccion, esperado) in [
        (0, vec![false, false, false]),
        (1, vec![true, false, true]),
        (2, vec![false, true, true]),
        (3, vec![true, true, false]),
    ] {
        let entradas =
            [direccion & 1 != 0, direccion & 2 != 0];
        let (salidas, errores) =
            simular_red_chip_con_errores(
                &datos,
                &mut estado,
                &entradas,
            );
        assert!(
            errores.is_empty(),
            "errores BEH: {errores:?}"
        );
        assert_eq!(salidas, esperado, "dirección {direccion}");
    }
}

#[test]
fn test_propaga_errores_beh_de_subchips() {
    let entradas = vec!["A".to_string()];
    let salidas = vec!["Y".to_string()];
    let subchip =
        simulador_circuitos::formato_chp::datos_chip_desde_beh(
            "beh_invalido",
            &entradas,
            &salidas,
            "in A\nout Y\ncomb {\n    Y = DESCONOCIDA;\n}\n",
        );
    let datos = DatosChip {
        nombre: "PADRE".to_string(),
        nodos: vec![NodoInternoChip {
            cod_tipo: "CHIP:BEH_INVALIDO".to_string(),
            sub_chip: Some(Box::new(subchip)),
        }],
        pines_salida: vec![0],
        nombres_salida: vec!["Y".to_string()],
        ..Default::default()
    };
    let mut estado =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let (_, errores) = simular_red_chip_con_errores(
        &datos,
        &mut estado,
        &[],
    );

    assert!(
        errores
            .iter()
            .any(|error| error.contains("DESCONOCIDA")),
        "error subchip debe llegar al padre: {errores:?}",
    );
}

#[test]
fn test_motor_chip_ram2x2_beh_completa() {
    let codigo = concat!(
    "in A0, A1, D0, D1, WE, CLK\n",
    "out Q0, Q1, PARITY\n",
    "memory ram {\n",
    "    address: A0, A1;\n",
    "    data: D0, D1;\n",
    "    write: WE;\n",
    "    clock: CLK;\n",
    "    output: Q0, Q1;\n",
    "    init: 0x0, 0x0, 0x0, 0x0;\n",
    "}\n",
    "comb {\n",
    "    PARITY = Q0 ^ Q1;\n",
    "}\n",
    );
    let entradas = vec![
        "A0".to_string(),
        "A1".to_string(),
        "D0".to_string(),
        "D1".to_string(),
        "WE".to_string(),
        "CLK".to_string(),
    ];
    let salidas = vec![
        "Q0".to_string(),
        "Q1".to_string(),
        "PARITY".to_string(),
    ];
    let datos =
        simulador_circuitos::formato_chp::datos_chip_desde_beh(
            "ram2x2",
            &entradas,
            &salidas,
            codigo,
        );

    let mut mem_a =
        EstadoRedChip::nuevo_desde_datos(&datos);
    let mut mem_b =
        EstadoRedChip::nuevo_desde_datos(&datos);

    // 1) Escribir 0b10 (D1=1, D0=0) en dir 1 (A1=0, A0=1) de mem_a
    let e_write_low = vec![
        true, false, false, true, true, false,
    ];
    let _ = eval_motor(&datos, &mut mem_a, &e_write_low);
    let e_write_high = vec![
        true, false, false, true, true, true,
    ];
    let sal_w = eval_motor(&datos, &mut mem_a, &e_write_high);
    assert_eq!(sal_w, vec![false, true, true]);

    // 2) Escribir 0b11 (D1=1, D0=1) en dir 2 (A1=1, A0=0) de mem_a
    let e_w2_low = vec![
        false, true, true, true, true, false,
    ];
    let _ = eval_motor(&datos, &mut mem_a, &e_w2_low);
    let e_w2_high = vec![
        false, true, true, true, true, true,
    ];
    let sal_w2 = eval_motor(&datos, &mut mem_a, &e_w2_high);
    assert_eq!(sal_w2, vec![true, true, false]);

    // 3) Volver a dir 1 con WE=0, D=0b01 y flanco: debe seguir leyendo 0b10
    let e_hold_low = vec![
        true, false, true, false, false, false,
    ];
    let _ = eval_motor(&datos, &mut mem_a, &e_hold_low);
    let e_hold_high = vec![
        true, false, true, false, false, true,
    ];
    let sal_hold =
        eval_motor(&datos, &mut mem_a, &e_hold_high);
    assert_eq!(sal_hold, vec![false, true, true]);

    // 4) Comprobar que mem_b en dir 1 sigue a 0
    let e_read_b = vec![
        true, false, false, false, false, false,
    ];
    let sal_b = eval_motor(&datos, &mut mem_b, &e_read_b);
    assert_eq!(sal_b, vec![false, false, false]);
}

// ==========================================
// Bloque 13: Pruebas por nombre de pin (ex-tests.rs)
// ==========================================
fn cargar_chip(nombre: &str) -> Circuito {
    let ruta = Path::new("chips").join(nombre);
    Circuito::cargar(&ruta).unwrap_or_else(|error| {
        panic!("Error cargando {:?}: {}", ruta, error)
    })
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
                .unwrap_or_else(|| {
                    panic!("Falta pin entrada {}", nombre)
                })
        })
        .collect::<Vec<_>>();
    let salidas = circuito.evaluar(&valores);

    circuito
        .nombres_salidas()
        .into_iter()
        .zip(salidas)
        .collect()
}

fn salida_por_nombre(
    salidas: &[(String, bool)],
    nombre: &str,
) -> bool {
    salidas
        .iter()
        .find(|(etiqueta, _)| etiqueta == nombre)
        .map(|(_, valor)| *valor)
        .unwrap_or_else(|| {
            panic!("No existe pin salida {}", nombre)
        })
}

#[test]
fn prueba_halfadder_chp() {
    let mut circuito = cargar_chip("halfadder.chp");

    for a in [false, true] {
        for b in [false, true] {
            let salidas = evaluar_con_pines(
                &mut circuito,
                &[("A", a), ("B", b)],
            );
            assert_eq!(
                salida_por_nombre(&salidas, "SUM"),
                a ^ b,
                "A={a}, B={b}"
            );
            assert_eq!(
                salida_por_nombre(&salidas, "CARRY"),
                a && b,
                "A={a}, B={b}"
            );
        }
    }
}

#[test]
fn prueba_reg8_chp_almacena_y_retiene_byte() {
    let mut circuito = cargar_chip("reg8.chp");
    let entradas_reg8 =
        |dato: u8, store: bool, clock: bool| {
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

    evaluar_con_pines(
        &mut circuito,
        &entradas_reg8(0xA5, true, false),
    );
    let almacenado = evaluar_con_pines(
        &mut circuito,
        &entradas_reg8(0xA5, true, true),
    );
    for bit in 0..8 {
        let esperado = 0xA5 & (1 << bit) != 0;
        assert_eq!(
            salida_por_nombre(
                &almacenado,
                &format!("Q{bit}")
            ),
            esperado,
            "Q{bit} tras almacenar 0xA5"
        );
    }

    evaluar_con_pines(
        &mut circuito,
        &entradas_reg8(0x5A, false, false),
    );
    let retenido = evaluar_con_pines(
        &mut circuito,
        &entradas_reg8(0x5A, false, true),
    );
    for bit in 0..8 {
        let esperado = 0xA5 & (1 << bit) != 0;
        assert_eq!(
            salida_por_nombre(
                &retenido,
                &format!("Q{bit}")
            ),
            esperado,
            "Q{bit} debe conservar 0xA5 con STORE desactivado"
        );
    }
}

#[test]
fn test_beh_regs_gp8_escritura_y_retencion() {
    let datos = cargar_datos_chip(
        Path::new("beh/regs_gp8.beh"),
        false,
    )
        .expect("cargar beh/regs_gp8.beh");
    let mut mem =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let mut ent =
        vec![false; datos.pines_entrada.len()];
    // Seleccionar registro 1 (C) y cargar 0xA5
    poner_pin_por_nombre(&datos, &mut ent, "SEL0", true);
    poner_byte_msb(&datos, &mut ent, "D", 0xA5);
    poner_pin_por_nombre(&datos, &mut ent, "WE", true);
    poner_pin_por_nombre(&datos, &mut ent, "CLK", false);
    let _ = eval_motor(&datos, &mut mem, &ent);

    poner_pin_por_nombre(&datos, &mut ent, "CLK", true);
    let sal = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(leer_byte_salida(&datos, &sal, "Q"), 0xA5);

    // Retención con WE=0 y otro dato en D
    poner_pin_por_nombre(&datos, &mut ent, "WE", false);
    poner_byte_msb(&datos, &mut ent, "D", 0x3C);
    poner_pin_por_nombre(&datos, &mut ent, "CLK", false);
    let _ = eval_motor(&datos, &mut mem, &ent);
    poner_pin_por_nombre(&datos, &mut ent, "CLK", true);
    let sal_ret = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal_ret, "Q"),
        0xA5
    );

    // Otro registro (0) debe seguir en 0x00
    poner_pin_por_nombre(&datos, &mut ent, "SEL0", false);
    let sal_r0 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal_r0, "Q"),
        0x00
    );
}



#[test]
fn test_beh_pc16_partes_carga_y_retencion() {
    // 1) Parte baja: beh/pc_lo8.beh (bits 0..7)
    let datos_lo = cargar_datos_chip(
        Path::new("beh/pc_lo8.beh"),
        false,
    )
        .expect("cargar beh/pc_lo8.beh");
    let mut mem_lo =
        EstadoRedChip::nuevo_desde_datos(&datos_lo);

    let mut ent_lo =
        vec![false; datos_lo.pines_entrada.len()];
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "RESET", false);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "LOAD", true);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "D4", true);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "CLK", false);
    let _ = eval_motor(&datos_lo, &mut mem_lo, &ent_lo);

    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "CLK", true);
    let sal_lo = eval_motor(&datos_lo, &mut mem_lo, &ent_lo);
    assert_eq!(leer_pin_salida(&datos_lo, &sal_lo, "Q4"), true);

    // Retencion en pc_lo8 con LOAD=0
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "LOAD", false);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "D4", false);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "CLK", false);
    let _ = eval_motor(&datos_lo, &mut mem_lo, &ent_lo);
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "CLK", true);
    let sal_lo_ret = eval_motor(&datos_lo, &mut mem_lo, &ent_lo);
    assert_eq!(
        leer_pin_salida(&datos_lo, &sal_lo_ret, "Q4"),
        true
    );

    // Celda RESET=1 en pc_lo8 debe seguir a 0
    poner_pin_por_nombre(&datos_lo, &mut ent_lo, "RESET", true);
    let sal_lo_rst = eval_motor(&datos_lo, &mut mem_lo, &ent_lo);
    assert_eq!(
        leer_pin_salida(&datos_lo, &sal_lo_rst, "Q4"),
        false
    );

    // 2) Parte alta: beh/pc_hi8.beh (bits 8..15)
    let datos_hi = cargar_datos_chip(
        Path::new("beh/pc_hi8.beh"),
        false,
    )
        .expect("cargar beh/pc_hi8.beh");
    let mut mem_hi =
        EstadoRedChip::nuevo_desde_datos(&datos_hi);

    let mut ent_hi =
        vec![false; datos_hi.pines_entrada.len()];
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "RESET", false);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "LOAD", true);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "D12", true);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "CLK", false);
    let _ = eval_motor(&datos_hi, &mut mem_hi, &ent_hi);

    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "CLK", true);
    let sal_hi = eval_motor(&datos_hi, &mut mem_hi, &ent_hi);
    assert_eq!(leer_pin_salida(&datos_hi, &sal_hi, "Q12"), true);

    // Retencion en pc_hi8 con LOAD=0
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "LOAD", false);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "D12", false);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "CLK", false);
    let _ = eval_motor(&datos_hi, &mut mem_hi, &ent_hi);
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "CLK", true);
    let sal_hi_ret = eval_motor(&datos_hi, &mut mem_hi, &ent_hi);
    assert_eq!(
        leer_pin_salida(&datos_hi, &sal_hi_ret, "Q12"),
        true
    );

    // Celda RESET=1 en pc_hi8 debe seguir a 0
    poner_pin_por_nombre(&datos_hi, &mut ent_hi, "RESET", true);
    let sal_hi_rst = eval_motor(&datos_hi, &mut mem_hi, &ent_hi);
    assert_eq!(
        leer_pin_salida(&datos_hi, &sal_hi_rst, "Q12"),
        false
    );
}

// ==========================================
// Bloque 14: Registros BEH, RAM/ROM y errores
// ==========================================
#[test]
fn test_beh_inc8_incremento_y_carry() {
    let datos = cargar_datos_chip(
        Path::new("beh/inc8.beh"),
        false,
    )
        .expect("cargar beh/inc8.beh");
    let mut mem =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let mut ent =
        vec![false; datos.pines_entrada.len()];

    // Caso 1: 00001010 + 0 = 00001010, COUT = 0
    poner_byte_msb(&datos, &mut ent, "A", 0b0000_1010);
    poner_pin_por_nombre(&datos, &mut ent, "CIN", false);
    let sal1 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(leer_byte_salida(&datos, &sal1, "S"), 0b0000_1010);
    assert_eq!(leer_pin_salida(&datos, &sal1, "COUT"), false);

    // Caso 2: 00001010 + 1 = 00001011, COUT = 0
    poner_pin_por_nombre(&datos, &mut ent, "CIN", true);
    let sal2 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(leer_byte_salida(&datos, &sal2, "S"), 0b0000_1011);
    assert_eq!(leer_pin_salida(&datos, &sal2, "COUT"), false);

    // Caso 3: 11111111 + 1 = 00000000, COUT = 1
    poner_byte_msb(&datos, &mut ent, "A", 0b1111_1111);
    poner_pin_por_nombre(&datos, &mut ent, "CIN", true);
    let sal3 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(leer_byte_salida(&datos, &sal3, "S"), 0b0000_0000);
    assert_eq!(leer_pin_salida(&datos, &sal3, "COUT"), true);
}

#[test]
fn test_beh_mux2x8_seleccion() {
    let datos = cargar_datos_chip(
        Path::new("beh/mux2x8.beh"),
        false,
    )
        .expect("cargar beh/mux2x8.beh");
    let mut mem =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let mut ent =
        vec![false; datos.pines_entrada.len()];

    poner_byte_msb(&datos, &mut ent, "A", 0b1010_1010);
    poner_byte_msb(&datos, &mut ent, "B", 0b0101_0101);

    // SEL = 0 -> Y = A
    poner_pin_por_nombre(&datos, &mut ent, "SEL", false);
    let sal_a = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal_a, "Y"),
        0b1010_1010
    );

    // SEL = 1 -> Y = B
    poner_pin_por_nombre(&datos, &mut ent, "SEL", true);
    let sal_b = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal_b, "Y"),
        0b0101_0101
    );
}


#[test]
fn test_beh_prog_rom_lectura() {
    let datos = cargar_datos_chip(
        Path::new("beh/prog_rom.beh"),
        false,
    )
        .expect("cargar beh/prog_rom.beh");
    let mut mem =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let mut ent =
        vec![false; datos.pines_entrada.len()];

    // Direccion 001 -> 0x3E (0011_1110)
    poner_pin_por_nombre(&datos, &mut ent, "A0", true);
    poner_pin_por_nombre(&datos, &mut ent, "A1", false);
    poner_pin_por_nombre(&datos, &mut ent, "A2", false);
    let sal1 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal1, "O"),
        0b0011_1110
    );

    // Direccion 110 -> 0x76 (0111_0110)
    poner_pin_por_nombre(&datos, &mut ent, "A0", false);
    poner_pin_por_nombre(&datos, &mut ent, "A1", true);
    poner_pin_por_nombre(&datos, &mut ent, "A2", true);
    let sal2 = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal2, "O"),
        0b0111_0110
    );
}

#[test]
fn test_beh_ir8_captura_y_retencion() {
    let datos = cargar_datos_chip(
        Path::new("beh/ir8.beh"),
        false,
    )
        .expect("cargar beh/ir8.beh");
    let mut mem =
        EstadoRedChip::nuevo_desde_datos(&datos);

    let mut ent =
        vec![false; datos.pines_entrada.len()];

    // Capturar 0b0011_1110 (0x3E)
    poner_byte_msb(&datos, &mut ent, "D", 0b0011_1110);
    poner_pin_por_nombre(&datos, &mut ent, "WE", true);
    poner_pin_por_nombre(&datos, &mut ent, "CLK", false);
    let _ = eval_motor(&datos, &mut mem, &ent);

    poner_pin_por_nombre(&datos, &mut ent, "CLK", true);
    let sal = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal, "Q"),
        0b0011_1110
    );

    // Retener con WE=0 aunque cambie D
    poner_pin_por_nombre(&datos, &mut ent, "WE", false);
    poner_byte_msb(&datos, &mut ent, "D", 0b0111_0110);
    poner_pin_por_nombre(&datos, &mut ent, "CLK", false);
    let _ = eval_motor(&datos, &mut mem, &ent);

    poner_pin_por_nombre(&datos, &mut ent, "CLK", true);
    let sal_ret = eval_motor(&datos, &mut mem, &ent);
    assert_eq!(
        leer_byte_salida(&datos, &sal_ret, "Q"),
        0b0011_1110
    );
}