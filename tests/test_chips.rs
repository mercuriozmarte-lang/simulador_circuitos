// ==========================================
// Fichero: tests/test_chips.rs
// Bloque 1: Importaciones y utilidades
// ==========================================
use std::path::Path;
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

// ==========================================
// Fichero: tests/test_chips.rs
// Bloque 2: Puertas basicas y zeroflag
// ==========================================
#[test]
fn test_and3_and4_or4() {
    let mut and3 = cargar("and3.chp");
    for v in 0..8u8 {
        let ent = bits_msb(v, 3);
        assert_eq!(and3.evaluar(&ent)[0], v == 7);
    }

    let mut and4 = cargar("and4.chp");
    for v in 0..16u8 {
        let ent = bits_msb(v, 4);
        assert_eq!(and4.evaluar(&ent)[0], v == 15);
    }

    let mut or4 = cargar("or4.chp");
    for v in 0..16u8 {
        let ent = bits_msb(v, 4);
        assert_eq!(or4.evaluar(&ent)[0], v != 0);
    }
}

#[test]
fn test_zeroflag() {
    let mut zf = cargar("zeroflag.chp");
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
// Fichero: tests/test_chips.rs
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
            assert_eq!(
                a_u8_msb(&b8.evaluar(&e0)),
                0
            );

            let mut e1 = bits_msb(v, 8);
            e1.push(true);
            assert_eq!(
                a_u8_msb(&b8.evaluar(&e1)),
                v
            );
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
    assert_eq!(
        a_u8_msb(&sh.evaluar(&e_up)),
        v << 1
    );

    // Shift DOWN (derecha >> 1)
    let mut e_dn = bits_msb(v, 8);
    e_dn.extend([false, true]);
    assert_eq!(
        a_u8_msb(&sh.evaluar(&e_dn)),
        v >> 1
    );
}

// ==========================================
// Fichero: tests/test_chips.rs
// Bloque 4: Comparadores (1, 4 y 8 bits)
// ==========================================
#[test]
fn test_comparadores() {
    let mut c1 = cargar("comparator.chp");
    for a in 0..2u8 {
        for b in 0..2u8 {
            let s = c1.evaluar(&[a != 0, b != 0]);
            assert_eq!(
                s,
                vec![a > b, a == b, a < b]
            );
        }
    }

    let mut c4 = cargar("4bitcomp.chp");
    for a in 0..16u8 {
        for b in 0..16u8 {
            let mut ent = bits_msb(a, 4);
            ent.extend(bits_msb(b, 4));
            let s = c4.evaluar(&ent);
            assert_eq!(
                s,
                vec![a > b, a == b, a < b]
            );
        }
    }

    let mut c8 = cargar("8bitcomp.chp");
    let casos = [0u8, 1, 127, 128, 200, 255];
    for &a in &casos {
        for &b in &casos {
            let mut ent = bits_msb(a, 8);
            ent.extend(bits_msb(b, 8));
            let s = c8.evaluar(&ent);
            assert_eq!(
                s,
                vec![a > b, a == b, a < b]
            );
        }
    }
}

// ==========================================
// Fichero: tests/test_chips.rs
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
    let lista = [
        "adder4.chp",
        "mi_adder4.chp",
        "miadder4.chp",
    ];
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
// Fichero: tests/test_chips.rs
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
        assert_eq!(
            a_u8_msb(&lc.evaluar(&ent)),
            esp
        );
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
// Fichero: tests/test_chips.rs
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
    assert_eq!(
        a_u8_msb(&r4.evaluar(&e_clk)),
        0b1010
    );

    // REG8: D7..D0, STORE, CLOCK
    let mut r8 = cargar("reg8.chp");
    let mut e8_l = bits_msb(0xA5, 8);
    e8_l.extend([true, false]);
    r8.evaluar(&e8_l);
    let mut e8_c = bits_msb(0xA5, 8);
    e8_c.extend([true, true]);
    assert_eq!(
        a_u8_msb(&r8.evaluar(&e8_c)),
        0xA5
    );
}

// ==========================================
// Fichero: tests/test_chips.rs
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