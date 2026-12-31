// ==========================================
// Fichero: src/logica.rs
// Bloque 1: Importaciones y Reexportaciones
// ==========================================
use std::collections::HashMap;
use bevy::prelude::*;
use crate::componentes::*;
use crate::configuracion::ConfigApp;
pub use crate::motor_chip::precompilar_chip;
use crate::motor_chip::simular_red_chip_con_errores;

// ==========================================
// Bloque 2: Temporizador de Relojes
// ==========================================
pub fn actualizar_relojes(
    time: Res<Time>,
    mut q_relojes: Query<(&mut ControlReloj, &mut Sprite)>,
    config: Res<ConfigApp>,
) {
    let freqs: [f32; 5] = [0.0, 1.0, 2.0, 5.0, 10.0];
    let dt = time.delta_secs();

    for (mut reloj, mut sprite) in q_relojes.iter_mut() {
        let f = freqs
            .get(reloj.indice_frec)
            .copied()
            .unwrap_or(0.0);
        if f <= 0.0 {
            reloj.estado = false;
            sprite.color = config.col_estado_0;
            continue;
        }

        let semiperiodo = 0.5 / f;
        reloj.acumulador += dt;

        if reloj.acumulador >= semiperiodo {
            reloj.acumulador -= semiperiodo;
            reloj.estado = !reloj.estado;
            if reloj.estado {
                sprite.color = config.col_estado_1;
            } else {
                sprite.color = config.col_estado_0;
            }
        }
    }
}

// ==========================================
// Bloque 3: Limpieza de Cables Huérfanos
// ==========================================
pub fn limpiar_cables_huerfanos(
    q_cables: Query<(Entity, &Cable)>,
    q_cables_bus: Query<(Entity, &CableBus)>,
    q_conectores: Query<
        Entity,
        (
            With<TipoConector>,
            Without<crate::analizador::ConectorAgDeshabilitado>,
        ),
    >,
    q_nodos: Query<Entity, With<NodoLogico>>,
    mut commands: Commands,
) {
    for (ent_cable, cable) in q_cables.iter() {
        let orig_ok = q_conectores.contains(cable.origen);
        let dest_ok = q_conectores.contains(cable.destino);
        if !orig_ok || !dest_ok {
            commands.entity(ent_cable).despawn();
        }
    }

    for (ent_cb, cb) in q_cables_bus.iter() {
        let orig_ok = q_nodos.contains(cb.origen_nodo);
        let dest_ok = q_nodos.contains(cb.destino_nodo);
        if !orig_ok || !dest_ok {
            commands.entity(ent_cb).despawn();
        }
    }
}

// ==========================================
// Bloque 4: Propagación de Cables y Buses
// ==========================================
pub fn propagar_cables(
    q_cables: Query<&Cable>,
    mut q_cables_bus: Query<&mut CableBus>,
    q_nodos_bus: Query<(Entity, &DatosConectorBus, &Children)>,
    q_pines_in: Query<&PinEntrada>,
    q_pines_out: Query<&PinSalida>,
    mut q_conectores: Query<(
        &TipoConector,
        &mut ValorSeñal,
        Option<&ConectorBidireccional>,
    )>,
) {
    // 1. Poner a false todas las entradas normales y las patillas bidireccionales
    for (tipo, mut val, opt_bi) in q_conectores.iter_mut() {
        if *tipo == TipoConector::Entrada || opt_bi.is_some() {
            val.0 = false;
        }
    }

    // 1B. Limpiar también a false todas las patillas de salida de los Conectores de Bus
    //     para que no retengan el estado '1' de fotogramas anteriores
    for (_, _, hijos) in q_nodos_bus.iter() {
        for hijo in hijos.iter() {
            if let Ok((_, mut val_pin, _)) =
                q_conectores.get_mut(hijo)
            {
                val_pin.0 = false;
            }
        }
    }

    // 2. Propagar cables simples desde los componentes hacia las entradas (y hacia conectores de bus)
    for cable in q_cables.iter() {
        let es_origen_bi = q_conectores
            .get(cable.origen)
            .map(|(_, _, b)| b.is_some())
            .unwrap_or(false);
        if es_origen_bi {
            continue;
        }

        let valor_origen = q_conectores
            .get(cable.origen)
            .map(|(_, v, _)| v.0)
            .unwrap_or(false);

        if let Ok((_, mut val_destino, _)) =
            q_conectores.get_mut(cable.destino)
        {
            val_destino.0 |= valor_origen;
        }
    }

    // 3. Recolectar las N señales que cada Conector de Bus inyecta al Bus (Modo "->" o "<->")
    let mut mapa_aportacion: HashMap<Entity, Vec<bool>> =
        HashMap::new();

    for (ent_bus, datos_b, hijos) in q_nodos_bus.iter() {
        let n = datos_b.num_hilos.max(2);
        let mut bits = vec![false; n];

        if datos_b.modo != ModoDireccionBus::DesdeBus {
            for hijo in hijos.iter() {
                if let Ok(pin_in) = q_pines_in.get(hijo) {
                    if pin_in.0 < n {
                        let v = q_conectores
                            .get(hijo)
                            .map(|(_, val, _)| val.0)
                            .unwrap_or(false);
                        bits[pin_in.0] |= v;
                    }
                }
            }
        }
        mapa_aportacion.insert(ent_bus, bits);
    }

    // 4. Igualar todos los Conectores de Bus unidos por CableBus (soporta árboles y derivaciones en T)
    for _ in 0..6 {
        for cb in q_cables_bus.iter() {
            let n = cb.num_hilos.max(2);
            let a = mapa_aportacion
                .get(&cb.origen_nodo)
                .cloned()
                .unwrap_or_else(|| vec![false; n]);
            let b = mapa_aportacion
                .get(&cb.destino_nodo)
                .cloned()
                .unwrap_or_else(|| vec![false; n]);

            let mut combinado = vec![false; n];
            for i in 0..n {
                let va = a.get(i).copied().unwrap_or(false);
                let vb = b.get(i).copied().unwrap_or(false);
                combinado[i] = va || vb;
            }

            mapa_aportacion
                .insert(cb.origen_nodo, combinado.clone());
            mapa_aportacion.insert(cb.destino_nodo, combinado);
        }
    }

    // 5. Actualizar los colores verde/rojo de cada CableBus y volcar a las patillas de salida ("<-" y "<->")
    for mut cb in q_cables_bus.iter_mut() {
        if let Some(estados_red) =
            mapa_aportacion.get(&cb.origen_nodo)
        {
            cb.estados = estados_red.clone();
        }
    }

    for (ent_bus, datos_b, hijos) in q_nodos_bus.iter() {
        if datos_b.modo == ModoDireccionBus::HaciaBus {
            continue;
        }
        let Some(estados_red) = mapa_aportacion.get(&ent_bus)
        else {
            continue;
        };
        for hijo in hijos.iter() {
            if let Ok(pin_out) = q_pines_out.get(hijo) {
                let bit = estados_red
                    .get(pin_out.0)
                    .copied()
                    .unwrap_or(false);
                if let Ok((_, mut val_pin, _)) =
                    q_conectores.get_mut(hijo)
                {
                    val_pin.0 |= bit;
                }
            }
        }
    }

    // 6. Propagar cables simples que salen desde patillas de Conectores de Bus hacia otros nodos
    for cable in q_cables.iter() {
        let valor_origen = q_conectores
            .get(cable.origen)
            .map(|(_, v, _)| v.0)
            .unwrap_or(false);

        if let Ok((_, mut val_destino, _)) =
            q_conectores.get_mut(cable.destino)
        {
            val_destino.0 |= valor_origen;
        }
    }
}

// ==========================================
// Bloque 5: Evaluación de Puertas y Chips
// ==========================================
pub fn evaluar_puertas(
    mut q_puertas: Query<
        (
            Entity,
            &NodoLogico,
            Option<&mut InstanciaChip>,
            Option<&mut EstadoErrorBeh>,
        ),
        With<NodoLogico>,
    >,
    q_sondas_debug: Query<(&SondaDebug, &Children)>,
    q_children: Query<&Children>,
    q_botones: Query<&BotonInterruptor>,
    q_relojes: Query<&ControlReloj>,
    q_pines_in: Query<&PinEntrada>,
    q_pines_out: Query<&PinSalida>,
    mut q_conectores: Query<(&TipoConector, &mut ValorSeñal)>,
    mut q_leds: Query<
        &mut Sprite,
        (
            With<IndicadorLed>,
            Without<TipoConector>,
            Without<SegmentoDisplay>,
        ),
    >,
    mut q_segmentos: Query<
        (&SegmentoDisplay, &mut Sprite),
        (Without<TipoConector>, Without<IndicadorLed>),
    >,
    config: Res<ConfigApp>,
) {
    // Actualizar los 4 conectores de salida de cada SondaDebug con su estado (1 / 0)
    for (sonda, hijos_sonda) in q_sondas_debug.iter() {
        for hijo in hijos_sonda.iter() {
            if let Ok((tipo, mut val_sal)) =
                q_conectores.get_mut(hijo)
            {
                if *tipo == TipoConector::Salida {
                    val_sal.0 = sonda.estado;
                }
            }
        }
    }

    let mut valores_entradas: Vec<bool> = Vec::with_capacity(16);
    let mut entradas_ordenadas: Vec<bool> = vec![false; 32];
    let mut salidas: Vec<Entity> = Vec::with_capacity(8);
    let mut leds: Vec<Entity> = Vec::with_capacity(4);
    let mut segmentos: Vec<Entity> = Vec::with_capacity(8);

    for (entidad_puerta, puerta, opt_chip, opt_err_beh) in
        q_puertas.iter_mut()
    {
        let Ok(hijos) = q_children.get(entidad_puerta) else {
            continue;
        };

        valores_entradas.clear();
        entradas_ordenadas.fill(false);
        salidas.clear();
        leds.clear();
        segmentos.clear();
        let mut estado_emisor = false;

        for hijo in hijos.iter() {
            if let Ok((tipo, val)) = q_conectores.get(hijo) {
                match tipo {
                    TipoConector::Entrada => {
                        valores_entradas.push(val.0);
                        if let Ok(pin) = q_pines_in.get(hijo) {
                            if pin.0 >= entradas_ordenadas.len()
                            {
                                entradas_ordenadas
                                    .resize(pin.0 + 1, false);
                            }
                            entradas_ordenadas[pin.0] = val.0;
                        }
                    }
                    TipoConector::Salida => {
                        salidas.push(hijo);
                    }
                }
            }
            if let Ok(boton) = q_botones.get(hijo) {
                estado_emisor = boton.estado;
            }
            if let Ok(reloj) = q_relojes.get(hijo) {
                estado_emisor = reloj.estado;
            }
            if q_leds.contains(hijo) {
                leds.push(hijo);
            }
            if q_segmentos.contains(hijo) {
                segmentos.push(hijo);
            }
        }

        if puerta.tipo == TipoPuerta::Chip {
            if let Some(mut chip) = opt_chip {
                let InstanciaChip {
                    ref datos,
                    ref mut memoria,
                } = *chip;

                let (resultados_chip, errores_beh) =
                    simular_red_chip_con_errores(
                        datos,
                        memoria,
                        &entradas_ordenadas,
                    );

                if let Some(mut estado_err) = opt_err_beh {
                    estado_err.errores = errores_beh;
                }

                for id_salida in salidas.iter().copied() {
                    let idx_out = q_pines_out
                        .get(id_salida)
                        .map(|p| p.0)
                        .unwrap_or(0);
                    let val_pin = resultados_chip
                        .get(idx_out)
                        .copied()
                        .unwrap_or(false);

                    if let Ok((_, mut val_salida)) =
                        q_conectores.get_mut(id_salida)
                    {
                        val_salida.0 = val_pin;
                    }
                }
            }
            continue;
        }

        if puerta.tipo == TipoPuerta::ConectorBus {
            continue;
        }

        let resultado = match puerta.tipo {
            TipoPuerta::And
            | TipoPuerta::And3
            | TipoPuerta::And4 => {
                !valores_entradas.is_empty()
                    && valores_entradas.iter().all(|&v| v)
            }
            TipoPuerta::Or
            | TipoPuerta::Or3
            | TipoPuerta::Or4 => {
                valores_entradas.iter().any(|&v| v)
            }
            TipoPuerta::Not => !valores_entradas
                .first()
                .copied()
                .unwrap_or(false),
            TipoPuerta::Nand => !( !valores_entradas.is_empty()
                && valores_entradas.iter().all(|&v| v) ),
            TipoPuerta::Nor => {
                !valores_entradas.iter().any(|&v| v)
            }
            TipoPuerta::Xor => {
                let unos = valores_entradas
                    .iter()
                    .filter(|&&v| v)
                    .count();
                unos % 2 == 1
            }
            TipoPuerta::Xnor => {
                let unos = valores_entradas
                    .iter()
                    .filter(|&&v| v)
                    .count();
                unos % 2 == 0
            }
            TipoPuerta::TriState => {
                entradas_ordenadas[0] && entradas_ordenadas[1]
            }
            TipoPuerta::Interruptor | TipoPuerta::Reloj => {
                estado_emisor
            }
            TipoPuerta::Led => valores_entradas
                .first()
                .copied()
                .unwrap_or(false),
            TipoPuerta::Display7Seg
            | TipoPuerta::Display4Bits
            | TipoPuerta::ConectorBus
            | TipoPuerta::Chip => false,
        };

        for id_salida in salidas.iter().copied() {
            if let Ok((_, mut val_salida)) =
                q_conectores.get_mut(id_salida)
            {
                val_salida.0 = resultado;
            }
        }

        let estado_indicador =
            if puerta.tipo == TipoPuerta::TriState {
                entradas_ordenadas[0]
            } else {
                resultado
            };

        for id_led in leds.iter().copied() {
            if let Ok(mut sprite_led) = q_leds.get_mut(id_led) {
                if estado_indicador {
                    sprite_led.color = config.col_estado_1;
                } else {
                    sprite_led.color = config.col_estado_0;
                }
            }
        }

        if !segmentos.is_empty() {
            let mascara_seg: [bool; 8] = match puerta.tipo {
                TipoPuerta::Display7Seg => [
                    entradas_ordenadas[1],
                    entradas_ordenadas[2],
                    entradas_ordenadas[3],
                    entradas_ordenadas[4],
                    entradas_ordenadas[5],
                    entradas_ordenadas[6],
                    entradas_ordenadas[7],
                    entradas_ordenadas[0],
                ],
                TipoPuerta::Display4Bits => {
                    let mut valor_hex = 0u8;
                    if entradas_ordenadas[0] {
                        valor_hex += 8;
                    }
                    if entradas_ordenadas[1] {
                        valor_hex += 4;
                    }
                    if entradas_ordenadas[2] {
                        valor_hex += 2;
                    }
                    if entradas_ordenadas[3] {
                        valor_hex += 1;
                    }
                    let seg7 = decodificar_hex_7seg(valor_hex);
                    [
                        seg7[0], seg7[1], seg7[2], seg7[3],
                        seg7[4], seg7[5], seg7[6], false,
                    ]
                }
                _ => [false; 8],
            };

            let col_apagado = Color::srgb(0.18, 0.18, 0.20);
            for id_seg in segmentos.iter().copied() {
                if let Ok((seg_idx, mut sprite_seg)) =
                    q_segmentos.get_mut(id_seg)
                {
                    if seg_idx.0 < 8 && mascara_seg[seg_idx.0] {
                        sprite_seg.color = config.col_estado_1;
                    } else {
                        sprite_seg.color = col_apagado;
                    }
                }
            }
        }
    }
}

// ==========================================
// Bloque 6: Propagación de Sondas Debug
// ==========================================
// Propaga bidireccionalmente el estado (1/0) inyectado por las sondas de debug
// a través de cables, conectores de bus y tramos de CableBus
pub fn propagar_debug_hilos(
    q_sondas_debug: Query<(&SondaDebug, &Children)>,
    q_cables: Query<&Cable>,
    mut q_cables_bus: Query<&mut CableBus>,
    q_children: Query<&Children>,
    q_parent: Query<&ChildOf>,
    q_nodos_bus: Query<&NodoLogico>,
    q_pines_in: Query<&PinEntrada>,
    q_pines_out: Query<&PinSalida>,
    mut q_conectores: Query<(&TipoConector, &mut ValorSeñal)>,
) {
    for (sonda, hijos_sonda) in q_sondas_debug.iter() {
        let mut visitados: Vec<Entity> = Vec::new();
        let mut pila: Vec<Entity> = Vec::new();
        // Pares (nodo_bus, indice_hilo) ya visitados para propagar por CableBus
        let mut hilos_bus_visitados: Vec<(Entity, usize)> = Vec::new();
        let mut pila_hilos_bus: Vec<(Entity, usize)> = Vec::new();

        for hijo in hijos_sonda.iter() {
            if let Ok((tipo, mut val)) =
                q_conectores.get_mut(hijo)
            {
                if *tipo == TipoConector::Salida {
                    val.0 = sonda.estado;
                    pila.push(hijo);
                }
            }
        }

        loop {
            while let Some(actual) = pila.pop() {
                if visitados.contains(&actual) {
                    continue;
                }
                visitados.push(actual);

                if let Ok((_, mut val)) =
                    q_conectores.get_mut(actual)
                {
                    val.0 = sonda.estado;
                }

                // Recorrer cables simples en ambos sentidos
                for cable in q_cables.iter() {
                    if cable.origen == actual
                        && !visitados.contains(&cable.destino)
                    {
                        pila.push(cable.destino);
                    } else if cable.destino == actual
                        && !visitados.contains(&cable.origen)
                    {
                        pila.push(cable.origen);
                    }
                }

                // Si el conector pertenece a un ConectorBus, encolar su hilo del bus
                if let Ok(padre_info) = q_parent.get(actual) {
                    let nodo_padre = padre_info.parent();
                    if let Ok(nodo) = q_nodos_bus.get(nodo_padre)
                    {
                        if nodo.tipo == TipoPuerta::ConectorBus {
                            let idx_res = q_pines_in
                                .get(actual)
                                .map(|p| p.0)
                                .or_else(|_| {
                                    q_pines_out
                                        .get(actual)
                                        .map(|p| p.0)
                                });

                            if let Ok(idx) = idx_res {
                                if !hilos_bus_visitados
                                    .contains(&(nodo_padre, idx))
                                {
                                    pila_hilos_bus
                                        .push((nodo_padre, idx));
                                }
                            }
                        }
                    }
                }
            }

            let Some((nodo_bus, idx_hilo)) =
                pila_hilos_bus.pop()
            else {
                break;
            };

            if hilos_bus_visitados
                .contains(&(nodo_bus, idx_hilo))
            {
                continue;
            }
            hilos_bus_visitados.push((nodo_bus, idx_hilo));

            // Actualizar todos los pines del mismo índice en este ConectorBus
            if let Ok(hijos_bus) = q_children.get(nodo_bus) {
                for h in hijos_bus.iter() {
                    let idx_h = q_pines_in
                        .get(h)
                        .map(|p| p.0)
                        .or_else(|_| {
                            q_pines_out
                                .get(h)
                                .map(|p| p.0)
                        });
                    if idx_h == Ok(idx_hilo) {
                        if let Ok((_, mut val)) =
                            q_conectores.get_mut(h)
                        {
                            val.0 = sonda.estado;
                        }
                        if !visitados.contains(&h) {
                            pila.push(h);
                        }
                    }
                }
            }

            // Propagar a los CableBus conectados a `nodo_bus` y a sus nodos opuestos
            for mut cb in q_cables_bus.iter_mut() {
                if idx_hilo < cb.estados.len() {
                    if cb.origen_nodo == nodo_bus {
                        cb.estados[idx_hilo] = sonda.estado;
                        if !hilos_bus_visitados.contains(&(
                            cb.destino_nodo,
                            idx_hilo,
                        )) {
                            pila_hilos_bus.push((
                                cb.destino_nodo,
                                idx_hilo,
                            ));
                        }
                    } else if cb.destino_nodo == nodo_bus {
                        cb.estados[idx_hilo] = sonda.estado;
                        if !hilos_bus_visitados.contains(&(
                            cb.origen_nodo,
                            idx_hilo,
                        )) {
                            pila_hilos_bus.push((
                                cb.origen_nodo,
                                idx_hilo,
                            ));
                        }
                    }
                }
            }
        }
    }
}

// ==========================================
// Bloque 7: Decodificador 7 Segmentos
// ==========================================
// (La compilación y simulación de chips vive en src/motor_chip.rs)
fn decodificar_hex_7seg(valor: u8) -> [bool; 7] {
    match valor {
        0 => [true, true, true, true, true, true, false],
        1 => [false, true, true, false, false, false, false],
        2 => [true, true, false, true, true, false, true],
        3 => [true, true, true, true, false, false, true],
        4 => [false, true, true, false, false, true, true],
        5 => [true, false, true, true, false, true, true],
        6 => [true, false, true, true, true, true, true],
        7 => [true, true, true, false, false, false, false],
        8 => [true, true, true, true, true, true, true],
        9 => [true, true, true, true, false, true, true],
        10 => [true, true, true, false, true, true, true],
        11 => [false, false, true, true, true, true, true],
        12 => [true, false, false, true, true, true, false],
        13 => [false, true, true, true, true, false, true],
        14 => [true, false, false, true, true, true, true],
        15 => [true, false, false, false, true, true, true],
        _ => [false; 7],
    }
}

// ==========================================
// Bloque 8: Visuales de Conectores y Error BEH
// ==========================================
pub fn actualizar_visuales_conectores(
    q_cables: Query<&Cable>,
    mut q_conectores: Query<(
        Entity,
        &ValorSeñal,
        &mut Sprite,
        &Children,
    )>,
    mut q_huecos: Query<&mut Visibility, With<CentroHueco>>,
    config: Res<ConfigApp>,
) {
    for (ent_con, val_senal, mut sprite_con, hijos) in
        q_conectores.iter_mut()
    {
        let esta_conectado = q_cables.iter().any(|c| {
            c.origen == ent_con || c.destino == ent_con
        });

        if esta_conectado {
            if val_senal.0 {
                sprite_con.color = config.col_estado_1;
            } else {
                sprite_con.color = config.col_estado_0;
            }
        } else {
            sprite_con.color = config.col_con_hueco;
        }

        for hijo in hijos.iter() {
            if let Ok(mut vis_hueco) = q_huecos.get_mut(hijo) {
                if esta_conectado {
                    *vis_hueco = Visibility::Hidden;
                } else {
                    *vis_hueco = Visibility::Inherited;
                }
            }
        }
    }
}

pub fn actualizar_indicadores_error_beh(
    q_chips: Query<(&EstadoErrorBeh, &Children), With<InstanciaChip>>,
    mut q_indicadores: Query<
        &mut Visibility,
        With<IndicadorErrorBeh>,
    >,
) {
    for (estado, hijos) in q_chips.iter() {
        let visibilidad = if estado.errores.is_empty() {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        for hijo in hijos.iter() {
            if let Ok(mut vis) = q_indicadores.get_mut(hijo) {
                *vis = visibilidad;
            }
        }
    }
}
