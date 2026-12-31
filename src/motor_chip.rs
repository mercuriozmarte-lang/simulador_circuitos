// ==========================================
// Fichero: src/motor_chip.rs
// Bloque 1: Importaciones y Tipos Compilados
// ==========================================
use std::collections::HashMap;
use std::hash::{
    Hash,
    Hasher,
};
use std::sync::{
    Arc,
    Mutex,
    OnceLock,
};
use crate::formato_chp::{
    ConfigMemoriaBeh,
    DatosChip,
    EstadoRedChip,
    TipoMemoriaBeh,
    parsear_memoria_beh,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TipoNodoCompilado {
    And,
    And3,
    And4,
    Or,
    Or3,
    Or4,
    Not,
    Nand,
    Nor,
    Xor,
    Xnor,
    TriState,
    Led,
    Bus {
        num_hilos: usize,
        modo_u8: u8,
    },
    SubChip,
    Otro,
}

#[derive(Clone, Copy)]
struct ConexionEntrante {
    orig: usize,
    pin_out: usize,
    pin_in: usize,
}

struct ChipCompilado {
    tipos: Vec<TipoNodoCompilado>,
    entrantes_por_nodo: Vec<Vec<ConexionEntrante>>,
    indices_bus: Vec<usize>,
    es_pin_entrada: Vec<bool>,
}

static CACHE_CHIPS_COMPILADOS: OnceLock<
    Mutex<HashMap<u64, Arc<ChipCompilado>>>,
> = OnceLock::new();

// ==========================================
// Bloque 2: Caché y Hash Recursivo de Chips
// ==========================================
fn cache_chips()
    -> &'static Mutex<HashMap<u64, Arc<ChipCompilado>>>
{
    CACHE_CHIPS_COMPILADOS
        .get_or_init(|| Mutex::new(HashMap::new()))
}

fn hashear_datos_chip_recursivo<H: Hasher>(
    datos: &DatosChip,
    hasher: &mut H,
) {
    datos.nombre.hash(hasher);
    datos.codigo_beh.hash(hasher);
    datos.nodos.len().hash(hasher);
    for n in datos.nodos.iter() {
        n.cod_tipo.hash(hasher);
        if let Some(sub) = &n.sub_chip {
            true.hash(hasher);
            hashear_datos_chip_recursivo(
                sub,
                hasher,
            );
        } else {
            false.hash(hasher);
        }
    }
    datos.cables.len().hash(hasher);
    for c in datos.cables.iter() {
        c.hash(hasher);
    }
    datos.cables_bus.len().hash(hasher);
    for cb in datos.cables_bus.iter() {
        cb.hash(hasher);
    }
    datos.pines_entrada.hash(hasher);
    datos.pines_salida.hash(hasher);
}

// ==========================================
// Bloque 3: Clasificación de Nodos Internos
// ==========================================
fn huella_datos_chip(datos: &DatosChip) -> u64 {
    let mut hasher =
        std::collections::hash_map::DefaultHasher::new();
    hashear_datos_chip_recursivo(
        datos,
        &mut hasher,
    );
    hasher.finish()
}

fn clasificar_cod_tipo(
    cod: &str,
    tiene_subchip: bool,
) -> TipoNodoCompilado {
    if tiene_subchip {
        return TipoNodoCompilado::SubChip;
    }
    if let Some(cfg_bus) = cod.strip_prefix("BUS:")
    {
        let mut partes = cfg_bus.split(':');
        let num_hilos = partes
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(8)
            .max(2);
        let _rotacion = partes.next();
        let modo_u8 = partes
            .next()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0);
        return TipoNodoCompilado::Bus {
            num_hilos,
            modo_u8,
        };
    }
    match cod {
        "AND" => TipoNodoCompilado::And,
        "AND3" => TipoNodoCompilado::And3,
        "AND4" => TipoNodoCompilado::And4,
        "OR" => TipoNodoCompilado::Or,
        "OR3" => TipoNodoCompilado::Or3,
        "OR4" => TipoNodoCompilado::Or4,
        "NOT" => TipoNodoCompilado::Not,
        "NAND" => TipoNodoCompilado::Nand,
        "NOR" => TipoNodoCompilado::Nor,
        "XOR" => TipoNodoCompilado::Xor,
        "XNOR" => TipoNodoCompilado::Xnor,
        "TRI" => TipoNodoCompilado::TriState,
        "LED" => TipoNodoCompilado::Led,
        _ => TipoNodoCompilado::Otro,
    }
}

// ==========================================
// Bloque 4: Compilación del Plan de Simulación
// ==========================================
fn compilar_chip(datos: &DatosChip) -> ChipCompilado {
    let n_nodos = datos.nodos.len();
    let mut tipos = Vec::with_capacity(n_nodos);
    let mut indices_bus = Vec::new();
    let mut es_pin_entrada = vec![false; n_nodos];

    for &idx_in in datos.pines_entrada.iter() {
        if idx_in < n_nodos {
            es_pin_entrada[idx_in] = true;
        }
    }

    for (i, nodo) in datos.nodos.iter().enumerate() {
        let tipo = clasificar_cod_tipo(
            nodo.cod_tipo.as_str(),
            nodo.sub_chip.is_some(),
        );
        if matches!(
            tipo,
            TipoNodoCompilado::Bus { .. }
        ) {
            indices_bus.push(i);
        }
        tipos.push(tipo);
    }

    let mut entrantes_por_nodo =
        vec![Vec::new(); n_nodos];
    for &(orig, pin_out, dest, pin_in) in
        datos.cables.iter()
    {
        if orig >= n_nodos || dest >= n_nodos {
            continue;
        }
        let pin_in_seguro = if let Some(sub) =
            datos.nodos[dest].sub_chip.as_deref()
        {
            let n_in = sub.pines_entrada.len();
            if n_in == 0 {
                0
            } else {
                pin_in.min(n_in - 1)
            }
        } else {
            pin_in
        };
        entrantes_por_nodo[dest].push(
            ConexionEntrante {
                orig,
                pin_out,
                pin_in: pin_in_seguro,
            },
        );
    }

    ChipCompilado {
        tipos,
        entrantes_por_nodo,
        indices_bus,
        es_pin_entrada,
    }
}

// ==========================================
// Bloque 5: Precompilación y Copia de Estado
// ==========================================
// Precompila y guarda en caché el plan de simulación de un chip.
pub fn precompilar_chip(datos: &DatosChip) {
    let clave = huella_datos_chip(datos);
    if let Ok(mut mapa) = cache_chips().lock() {
        mapa.entry(clave).or_insert_with(|| {
            Arc::new(compilar_chip(datos))
        });
    }
}

fn obtener_o_compilar_chip(
    datos: &DatosChip,
) -> Arc<ChipCompilado> {
    let clave = huella_datos_chip(datos);
    if let Ok(mapa) = cache_chips().lock() {
        if let Some(existente) = mapa.get(&clave) {
            return Arc::clone(existente);
        }
    }
    let compilado = Arc::new(compilar_chip(datos));
    if let Ok(mut mapa) = cache_chips().lock() {
        mapa.insert(clave, Arc::clone(&compilado));
    }
    compilado
}

fn copiar_matriz_bool(
    dst: &mut Vec<Vec<bool>>,
    src: &[Vec<bool>],
) {
    if dst.len() != src.len() {
        dst.resize_with(src.len(), Vec::new);
    }
    for (d, s) in dst.iter_mut().zip(src.iter()) {
        if d.len() != s.len() {
            d.resize(s.len(), false);
        }
        d.copy_from_slice(s.as_slice());
    }
}

// ==========================================
// Bloque 6: Errores y Memoria Conductual .beh
// ==========================================
// Ejecuta un paso discreto de simulación sobre un chip y sus sub-chips anidados.
static ERRORES_BEH_REPORTADOS: OnceLock<
    Mutex<std::collections::HashSet<u64>>,
> = OnceLock::new();

fn registrar_errores_beh_una_vez(
    nombre_chip: &str,
    errores: &[String],
) {
    if errores.is_empty() {
        return;
    }
    let mut hasher =
        std::collections::hash_map::DefaultHasher::new();
    nombre_chip.hash(&mut hasher);
    for e in errores {
        e.hash(&mut hasher);
    }
    let firma = hasher.finish();

    let set = ERRORES_BEH_REPORTADOS.get_or_init(
        || Mutex::new(std::collections::HashSet::new()),
    );
    if let Ok(mut guard) = set.lock() {
        if guard.insert(firma) {
            eprintln!(
                "[BEH ERROR {}] {}",
                nombre_chip,
                errores.join(" | ")
            );
        }
    }
}

fn leer_bus_memoria_beh(
    pines: &[String],
    mapa_in: &HashMap<String, u8>,
) -> usize {
    pines.iter().enumerate().fold(0, |valor, (bit, pin)| {
        if mapa_in.get(pin).copied().unwrap_or(0) != 0 {
            valor | (1usize << bit)
        } else {
            valor
        }
    })
}

fn sincronizar_estado_beh(
    config: &ConfigMemoriaBeh,
    memoria: &mut EstadoRedChip,
    mapa_in: &mut HashMap<String, u8>,
) {
    if memoria.memoria_beh.len()
        != config.inicial.len()
    {
        memoria
            .memoria_beh
            .clone_from(&config.inicial);
        memoria.prev_clk_beh = None;
    }

    if config.tipo == TipoMemoriaBeh::Ram {
        let reloj = config
            .reloj
            .as_deref()
            .filter(|s| !s.is_empty());
        let escritura = config
            .escritura
            .as_deref()
            .filter(|s| !s.is_empty());

        let clk_actual = reloj
            .and_then(|r| mapa_in.get(r))
            .copied()
            .unwrap_or(0)
            != 0;
        let habilitar = escritura
            .and_then(|w| mapa_in.get(w))
            .copied()
            .unwrap_or(0)
            != 0;
        let flanco_subida =
            memoria.prev_clk_beh == Some(false)
                && clk_actual;
        memoria.prev_clk_beh = Some(clk_actual);

        if habilitar && flanco_subida {
            let addr = leer_bus_memoria_beh(
                &config.direcciones,
                mapa_in,
            );
            let dato = leer_bus_memoria_beh(
                &config.datos,
                mapa_in,
            ) as u8;
            if let Some(celda) =
                memoria.memoria_beh.get_mut(addr)
            {
                *celda = dato;
            }
        }
    }
}

// ==========================================
// Bloque 7: Simulación de Chips .beh y Entrada
// ==========================================
/// Ejecuta un paso discreto devolviendo `(salidas, errores_beh)`
pub fn simular_red_chip_con_errores(
    datos: &DatosChip,
    memoria: &mut EstadoRedChip,
    entradas_ext: &[bool],
) -> (Vec<bool>, Vec<String>) {
    if let Some(codigo_beh) = &datos.codigo_beh {
        let mut mapa_in = HashMap::with_capacity(
            datos.nombres_entrada.len() + 8,
        );
        for (i, nom) in
            datos.nombres_entrada.iter().enumerate()
        {
            let v = if entradas_ext
                .get(i)
                .copied()
                .unwrap_or(false)
            {
                1
            } else {
                0
            };
            mapa_in.insert(nom.clone(), v);
        }

        let (config_memoria, error_memoria) =
            match parsear_memoria_beh(
                codigo_beh,
                &datos.nombres_entrada,
                &datos.nombres_salida,
            ) {
                Ok(config) => (config, None),
                Err(error) => (None, Some(error)),
            };
        if let Some(config) = &config_memoria {
            sincronizar_estado_beh(
                config,
                memoria,
                &mut mapa_in,
            );
        }

        let mut mapa_eval = mapa_in;
        let mut salidas_memoria = HashMap::new();
        if let Some(config) = &config_memoria {
            let addr = leer_bus_memoria_beh(
                &config.direcciones,
                &mapa_eval,
            );
            let valor = memoria
                .memoria_beh
                .get(addr)
                .copied()
                .unwrap_or(0);
            for (bit, pin) in
                config.salidas.iter().enumerate()
            {
                let bit_valor = (valor >> bit) & 1;
                mapa_eval
                    .insert(pin.clone(), bit_valor);
                salidas_memoria
                    .insert(pin.clone(), bit_valor);
            }
        } else if !memoria.memoria_beh.is_empty() {
            let byte_leido = memoria.memoria_beh[0];
            for bit in 0..8u8 {
                let nombre = format!("M{}", bit);
                let val =
                    if (byte_leido >> bit) & 1 != 0 {
                        1
                    } else {
                        0
                    };
                mapa_eval.insert(nombre, val);
            }
        }

        let tiene_comb = codigo_beh.lines().any(
            |linea| {
                linea
                    .trim_start()
                    .starts_with("comb")
            },
        );
        let mut res = if tiene_comb
            || config_memoria.is_none()
        {
            crate::beh_eval::evaluar_comb(
                codigo_beh,
                &mapa_eval,
                &datos.nombres_salida,
            )
        } else {
            crate::beh_eval::ResultadoEval {
                salidas: HashMap::new(),
                errores: Vec::new(),
            }
        };
        for (nombre, valor) in salidas_memoria {
            res.salidas
                .entry(nombre)
                .or_insert(valor);
        }
        if let Some(error) = error_memoria {
            res.errores.push(error);
        }

        registrar_errores_beh_una_vez(
            &datos.nombre,
            &res.errores,
        );

        let mut salidas_finales = Vec::with_capacity(
            datos.nombres_salida.len(),
        );
        for nom_out in datos.nombres_salida.iter() {
            let v = res
                .salidas
                .get(nom_out)
                .copied()
                .unwrap_or(0)
                != 0;
            salidas_finales.push(v);
        }
        memoria.salidas_nodos =
            vec![salidas_finales.clone()];
        return (salidas_finales, res.errores);
    }

    simular_red_chip_interna(
        datos,
        memoria,
        entradas_ext,
    )
}

pub fn simular_red_chip(
    datos: &DatosChip,
    memoria: &mut EstadoRedChip,
    entradas_ext: &[bool],
) -> Vec<bool> {
    let (salidas, _) = simular_red_chip_con_errores(
        datos,
        memoria,
        entradas_ext,
    );
    salidas
}

// ==========================================
// Bloque 8: Simulación Interna de Red .chp
// ==========================================
fn simular_red_chip_interna(
    datos: &DatosChip,
    memoria: &mut EstadoRedChip,
    entradas_ext: &[bool],
) -> (Vec<bool>, Vec<String>) {
    let n_nodos = datos.nodos.len();
    if memoria.salidas_nodos.len() != n_nodos {
        *memoria =
            EstadoRedChip::nuevo_desde_datos(datos);
    }
    if memoria.sub_redes.len() != n_nodos {
        memoria
            .sub_redes
            .resize_with(n_nodos, || None);
    }

    let plan = obtener_o_compilar_chip(datos);

    for (idx_pin, &idx_nodo) in
        datos.pines_entrada.iter().enumerate()
    {
        let v = entradas_ext
            .get(idx_pin)
            .copied()
            .unwrap_or(false);
        if idx_nodo < memoria.salidas_nodos.len() {
            if memoria.salidas_nodos[idx_nodo].is_empty()
            {
                memoria.salidas_nodos[idx_nodo].push(v);
            } else {
                memoria.salidas_nodos[idx_nodo][0] = v;
            }
        }
    }

    let mut estado_previo: Vec<Vec<bool>> = Vec::new();
    copiar_matriz_bool(
        &mut estado_previo,
        &memoria.salidas_nodos,
    );

    let tiene_buses = !datos.cables_bus.is_empty()
        || !plan.indices_bus.is_empty();

    if tiene_buses {
        for &i in plan.indices_bus.iter() {
            let TipoNodoCompilado::Bus {
                num_hilos,
                modo_u8,
            } = plan.tipos[i]
            else {
                continue;
            };

            if memoria.salidas_nodos[i].len()
                < num_hilos
            {
                memoria.salidas_nodos[i]
                    .resize(num_hilos, false);
            }

            memoria.salidas_nodos[i].fill(false);
            if modo_u8 != 1 {
                for con in
                    plan.entrantes_por_nodo[i].iter()
                {
                    if con.pin_in < num_hilos {
                        let val_cable = estado_previo
                            .get(con.orig)
                            .and_then(|salidas| {
                                salidas.get(con.pin_out)
                            })
                            .copied()
                            .unwrap_or(false);
                        memoria.salidas_nodos[i]
                            [con.pin_in] |= val_cable;
                    }
                }
            }
        }

        for _ in 0..3 {
            for &(b_orig, b_dest) in
                datos.cables_bus.iter()
            {
                if b_orig < n_nodos && b_dest < n_nodos
                {
                    let len = memoria.salidas_nodos
                        [b_orig]
                        .len()
                        .min(
                            memoria.salidas_nodos
                                [b_dest]
                                .len(),
                        );
                    for k in 0..len {
                        let comb = memoria
                            .salidas_nodos[b_orig][k]
                            || memoria.salidas_nodos
                            [b_dest][k];
                        memoria.salidas_nodos[b_orig]
                            [k] = comb;
                        memoria.salidas_nodos[b_dest]
                            [k] = comb;
                    }
                }
            }
        }

        for &i in plan.indices_bus.iter() {
            if estado_previo.get(i).is_some() {
                estado_previo[i].clone_from(
                    &memoria.salidas_nodos[i],
                );
            }
        }
    }

    let mut errores_subchips = Vec::new();
    let mut in_pines = vec![false; 32];

    for i in 0..n_nodos {
        if plan.es_pin_entrada[i] {
            continue;
        }

        let tipo = plan.tipos[i];
        if matches!(
            tipo,
            TipoNodoCompilado::Bus { .. }
        ) {
            continue;
        }

        in_pines.fill(false);
        let mut tiene_cables = false;
        let mut max_pin_in = 0usize;

        for con in plan.entrantes_por_nodo[i].iter() {
            tiene_cables = true;
            if con.pin_in >= max_pin_in {
                max_pin_in = con.pin_in + 1;
            }
            if con.pin_in >= in_pines.len() {
                in_pines.resize(con.pin_in + 1, false);
            }
            let val_cable = estado_previo
                .get(con.orig)
                .and_then(|salidas| {
                    salidas.get(con.pin_out)
                })
                .copied()
                .unwrap_or(false);
            in_pines[con.pin_in] |= val_cable;
        }

        if let Some(sub_datos) =
            &datos.nodos[i].sub_chip
        {
            if memoria.sub_redes[i].is_none() {
                memoria.sub_redes[i] = Some(Box::new(
                    EstadoRedChip::nuevo_desde_datos(
                        sub_datos,
                    ),
                ));
            }
            let n_in_sub =
                sub_datos.pines_entrada.len();
            if in_pines.len() < n_in_sub {
                in_pines.resize(n_in_sub, false);
            }
            if let Some(sub_mem) =
                &mut memoria.sub_redes[i]
            {
                let (sal_sub, errores_sub) = simular_red_chip_con_errores(
                    sub_datos,
                    sub_mem,
                    &in_pines[..n_in_sub],
                );
                errores_subchips.extend(
                    errores_sub.into_iter().map(|error| {
                        format!("Subchip {}: {}", sub_datos.nombre, error)
                    }),
                );
                let n_out_sub = sub_datos
                    .pines_salida
                    .len()
                    .max(1);
                let mut sal_normalizada = sal_sub;
                if sal_normalizada.len() < n_out_sub {
                    sal_normalizada
                        .resize(n_out_sub, false);
                }
                memoria.salidas_nodos[i] =
                    sal_normalizada;
            }
            continue;
        }

        let num_pines_eval = match tipo {
            TipoNodoCompilado::And3
            | TipoNodoCompilado::Or3 => {
                max_pin_in.max(3)
            }
            TipoNodoCompilado::And4
            | TipoNodoCompilado::Or4 => {
                max_pin_in.max(4)
            }
            TipoNodoCompilado::Not
            | TipoNodoCompilado::Led => {
                max_pin_in.max(1)
            }
            _ => max_pin_in.max(2),
        };
        let pines_activos = &in_pines[..num_pines_eval];

        let res = match tipo {
            TipoNodoCompilado::And
            | TipoNodoCompilado::And3
            | TipoNodoCompilado::And4 => {
                tiene_cables
                    && pines_activos.iter().all(|&v| v)
            }
            TipoNodoCompilado::Or
            | TipoNodoCompilado::Or3
            | TipoNodoCompilado::Or4 => {
                pines_activos.iter().any(|&v| v)
            }
            TipoNodoCompilado::Not => !pines_activos[0],
            TipoNodoCompilado::Nand => {
                !(tiene_cables
                    && pines_activos.iter().all(|&v| v))
            }
            TipoNodoCompilado::Nor => {
                !pines_activos.iter().any(|&v| v)
            }
            TipoNodoCompilado::Xor => {
                let unos = pines_activos
                    .iter()
                    .filter(|&&v| v)
                    .count();
                unos % 2 == 1
            }
            TipoNodoCompilado::Xnor => {
                let unos = pines_activos
                    .iter()
                    .filter(|&&v| v)
                    .count();
                unos % 2 == 0
            }
            TipoNodoCompilado::TriState => {
                tiene_cables
                    && in_pines[0]
                    && in_pines[1]
            }
            TipoNodoCompilado::Led => in_pines[0],
            TipoNodoCompilado::Bus { .. }
            | TipoNodoCompilado::SubChip
            | TipoNodoCompilado::Otro => false,
        };

        if memoria.salidas_nodos[i].is_empty() {
            memoria.salidas_nodos[i].push(res);
        } else {
            memoria.salidas_nodos[i][0] = res;
        }
    }

    let mut salidas_finales = Vec::with_capacity(
        datos.pines_salida.len(),
    );
    for &idx_led in datos.pines_salida.iter() {
        let v = memoria
            .salidas_nodos
            .get(idx_led)
            .and_then(|s| s.first())
            .copied()
            .unwrap_or(false);
        salidas_finales.push(v);
    }

    (salidas_finales, errores_subchips)
}