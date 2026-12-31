// ==========================================
// Fichero: src/archivo.rs
// Bloque 1: Importaciones y Re-exportación de UI
// ==========================================
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use bevy::prelude::*;
use crate::componentes::*;
use crate::configuracion::ConfigApp;
use crate::menus::{
    reconstruir_barra_inferior_chips,
    reconstruir_barra_superior_inspeccion,
};
use simulador_circuitos::beh_ui::{
    CARPETA_BEH,
    EstadoModalBeh,
    ModoModalBeh,
};
use crate::{
    crear_puerta,
    crear_interruptor,
    crear_led,
    crear_reloj,
    crear_display,
    crear_barras_chip_con_dimensiones,
    crear_chip_personalizado,
    crear_conector_bus,
};

pub use crate::archivo_ui::*;

// ==========================================
// Bloque 2: Lector de Chips (.chp) Unificado
// ==========================================
pub fn leer_datos_chip_desde_chp(
    ruta_archivo: &str,
) -> Option<DatosChip> {
    let chip = crate::formato_chp::cargar_datos_chip(
        Path::new(ruta_archivo),
        false,
    )
        .ok()?;
    crate::motor_chip::precompilar_chip(&chip);
    Some(chip)
}

// ==========================================
// Bloque 3: Procesador de Guardado, Carga y Deshacer
// ==========================================
pub fn procesar_guardado_y_carga(
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    q_guardar: Query<(Entity, &PeticionGuardar)>,
    q_cargar: Query<(Entity, &PeticionCargar)>,
    q_entrar_chip: Query<(Entity, &PeticionEntrarChip)>,
    q_salir_chip: Query<Entity, With<PeticionSalirChip>>,
    q_ui_barras: (
        Query<Entity, With<BarraInferiorChips>>,
        Query<Entity, With<BarraSuperiorInspeccion>>,
        Query<Entity, With<BarraChip>>,
        Query<&Transform>,
    ),
    q_nodos: Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &Children,
        Option<&PegadoABarra>,
        Option<&InstanciaChip>,
        Option<&DatosConectorBus>,
        Option<&EtiquetaNodo>,
    )>,
    q_cables: Query<(Entity, &Cable)>,
    q_cables_bus: Query<(Entity, &CableBus)>,
    q_componentes_internos: (
        Query<&BotonInterruptor>,
        Query<&ControlReloj>,
        Query<&TipoConector>,
        Query<&PinEntrada>,
        Query<&PinSalida>,
    ),
    mut estado_historial: (
        ResMut<PilaInspeccion>,
        ResMut<HistorialUndo>,
        Res<DesplazamientoBarraChips>,
        Option<ResMut<EstadoModalBeh>>,
    ),
    mut recursos_escena: (
        Commands,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<ColorMaterial>>,
    ),
    config: Res<ConfigApp>,
) {
    let (
        ref q_barra_inf,
        ref q_barra_sup,
        ref q_barras,
        ref q_transforms_hijos,
    ) = q_ui_barras;
    let (
        ref q_botones,
        ref q_relojes,
        ref q_conectores,
        ref q_pines_in,
        ref q_pines_out,
    ) = q_componentes_internos;
    let (
        ref mut pila_inspeccion,
        ref mut historial_undo,
        ref scroll_barra,
        ref mut modal_beh,
    ) = estado_historial;
    let (
        ref mut commands,
        ref mut meshes,
        ref mut materials,
    ) = recursos_escena;

    let ctrl_presionado = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight);

    if ctrl_presionado && keys.just_pressed(KeyCode::KeyZ) {
        if historial_undo.estados.len() > 1 {
            historial_undo.estados.pop();
            if let Some(estado_previo) =
                historial_undo.estados.last().cloned()
            {
                reconstruir_circuito_desde_texto(
                    &estado_previo,
                    &q_nodos,
                    &q_cables,
                    &q_cables_bus,
                    q_barras,
                    commands,
                    meshes,
                    materials,
                    &config,
                );
            }
        }
        return;
    }

    let hay_peticiones = !q_guardar.is_empty()
        || !q_cargar.is_empty()
        || !q_entrar_chip.is_empty()
        || !q_salir_chip.is_empty();
    let hubo_interaccion = buttons.any_just_pressed([
        MouseButton::Left,
        MouseButton::Right,
        MouseButton::Middle,
    ]) || buttons.any_just_released([
        MouseButton::Left,
        MouseButton::Right,
        MouseButton::Middle,
    ]) || keys.get_just_pressed().len() != 0;

    if historial_undo.estados.is_empty()
        || hay_peticiones
        || hubo_interaccion
    {
        let instantanea_actual = serializar_circuito_a_texto(
            &q_nodos,
            &q_cables,
            &q_cables_bus,
            q_botones,
            q_relojes,
            q_conectores,
            q_pines_in,
            q_pines_out,
            q_transforms_hijos,
        );

        if historial_undo
            .estados
            .last()
            .map(|s| s != &instantanea_actual)
            .unwrap_or(true)
        {
            historial_undo.estados.push(instantanea_actual);
            if historial_undo.estados.len() > 40 {
                historial_undo.estados.remove(0);
            }
        }
    }

    for (ent_pet, peticion) in q_guardar.iter() {
        guardar_en_disco(
            &peticion.ruta,
            &q_nodos,
            &q_cables,
            &q_cables_bus,
            q_botones,
            q_relojes,
            q_conectores,
            q_pines_in,
            q_pines_out,
            q_transforms_hijos,
        );
        if peticion.es_chip {
            reconstruir_barra_inferior_chips(
                commands,
                q_barra_inf,
                scroll_barra.indice_inicio,
            );
        }
        commands.entity(ent_pet).despawn();
    }

    for (ent_pet, peticion) in q_cargar.iter() {
        pila_inspeccion.niveles.clear();
        historial_undo.estados.clear();
        reconstruir_barra_superior_inspeccion(
            commands,
            q_barra_sup,
            pila_inspeccion,
        );
        cargar_desde_disco(
            &peticion.0,
            &q_nodos,
            &q_cables,
            &q_cables_bus,
            q_barras,
            commands,
            meshes,
            materials,
            &config,
        );
        commands.entity(ent_pet).despawn();
    }

    for (ent_pet, pet_entrar) in q_entrar_chip.iter() {
        let ruta_ref = &pet_entrar.0;
        let stem = Path::new(ruta_ref)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        let stem_min = stem.to_lowercase();
        let cand_beh_dir = format!("{}/{}.beh", CARPETA_BEH, stem);
        let cand_beh_dir_min =
            format!("{}/{}.beh", CARPETA_BEH, stem_min);
        let cand_chips_beh = format!("{}/{}.beh", CARPETA_CHIPS, stem);
        let cand_chips_beh_min =
            format!("{}/{}.beh", CARPETA_CHIPS, stem_min);

        let ruta_beh_opt = if ruta_ref.ends_with(".beh")
            && Path::new(ruta_ref).exists()
        {
            Some(ruta_ref.clone())
        } else if Path::new(&cand_beh_dir).exists() {
            Some(cand_beh_dir)
        } else if Path::new(&cand_beh_dir_min).exists() {
            Some(cand_beh_dir_min)
        } else if Path::new(&cand_chips_beh).exists() {
            Some(cand_chips_beh)
        } else if Path::new(&cand_chips_beh_min).exists() {
            Some(cand_chips_beh_min)
        } else {
            None
        };

        if let Some(ruta_beh) = ruta_beh_opt {
            if let Some(ref mut modal) = modal_beh {
                match simulador_circuitos::beh_core::cargar_beh_auto_desde_ruta(
                    Path::new(&ruta_beh),
                    stem,
                    &[],
                    &[],
                ) {
                    Ok(chip_beh) => {
                        modal.nombre_guardar =
                            chip_beh.nombre.clone();
                        modal.chip_activo = Some(chip_beh);
                        modal.modo = ModoModalBeh::Editar;
                        modal.mensaje_estado = format!(
                            "Editando: {}",
                            ruta_beh
                        );
                        modal.es_error = false;
                        modal.visible = true;
                    }
                    Err(err) => {
                        modal.modo = ModoModalBeh::Editar;
                        modal.mensaje_estado = format!(
                            "Error al leer {}: {}",
                            ruta_beh, err
                        );
                        modal.es_error = true;
                        modal.visible = true;
                    }
                }
            }
            commands.entity(ent_pet).despawn();
            continue;
        }

        if !Path::new(ruta_ref).exists() {
            commands.entity(ent_pet).despawn();
            continue;
        }

        let estado_padre = serializar_circuito_a_texto(
            &q_nodos,
            &q_cables,
            &q_cables_bus,
            q_botones,
            q_relojes,
            q_conectores,
            q_pines_in,
            q_pines_out,
            q_transforms_hijos,
        );
        pila_inspeccion
            .niveles
            .push((pet_entrar.0.clone(), estado_padre));
        historial_undo.estados.clear();

        reconstruir_barra_superior_inspeccion(
            commands,
            q_barra_sup,
            pila_inspeccion,
        );
        cargar_desde_disco(
            &pet_entrar.0,
            &q_nodos,
            &q_cables,
            &q_cables_bus,
            q_barras,
            commands,
            meshes,
            materials,
            &config,
        );
        commands.entity(ent_pet).despawn();
    }

    for ent_pet in q_salir_chip.iter() {
        if let Some((_, estado_padre)) =
            pila_inspeccion.niveles.pop()
        {
            historial_undo.estados.clear();
            reconstruir_barra_superior_inspeccion(
                commands,
                q_barra_sup,
                pila_inspeccion,
            );
            reconstruir_circuito_desde_texto(
                &estado_padre,
                &q_nodos,
                &q_cables,
                &q_cables_bus,
                q_barras,
                commands,
                meshes,
                materials,
                &config,
            );
        }
        commands.entity(ent_pet).despawn();
    }
}

// ==========================================
// Bloque 4: Serialización a Texto y Guardado
// ==========================================
pub fn serializar_circuito_a_texto(
    q_nodos: &Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &Children,
        Option<&PegadoABarra>,
        Option<&InstanciaChip>,
        Option<&DatosConectorBus>,
        Option<&EtiquetaNodo>,
    )>,
    q_cables: &Query<(Entity, &Cable)>,
    q_cables_bus: &Query<(Entity, &CableBus)>,
    q_botones: &Query<&BotonInterruptor>,
    q_relojes: &Query<&ControlReloj>,
    q_conectores: &Query<&TipoConector>,
    q_pines_in: &Query<&PinEntrada>,
    q_pines_out: &Query<&PinSalida>,
    q_transforms_hijos: &Query<&Transform>,
) -> String {
    let mut lineas_nodos = Vec::new();
    let mut lineas_offsets = Vec::new();
    let mut mapa_salidas: HashMap<Entity, (usize, usize)> =
        HashMap::new();
    let mut mapa_entradas: HashMap<Entity, (usize, usize)> =
        HashMap::new();
    let mut indice_por_entidad: HashMap<Entity, usize> =
        HashMap::new();
    let mut pines_chip_por_nodo: HashMap<
        usize,
        (Vec<String>, Vec<String>),
    > = HashMap::new();

    let mut nodos_ordenados: Vec<_> = q_nodos.iter().collect();
    nodos_ordenados
        .sort_by_key(|(ent, _, _, _, _, _, _, _)| *ent);

    for (
        idx_nodo,
        (
            ent_nodo,
            trf,
            nodo,
            hijos,
            opt_pegado,
            opt_chip,
            opt_bus,
            opt_etq,
        ),
    ) in nodos_ordenados.into_iter().enumerate()
    {
        if let Some(chip) = opt_chip {
            pines_chip_por_nodo.insert(
                idx_nodo,
                (
                    chip.datos.nombres_salida.clone(),
                    chip.datos.nombres_entrada.clone(),
                ),
            );
        }

        let mut estado_bool = 0;
        let mut indice_frec = 1;
        let mut pines_in_y: Vec<(usize, f32)> = Vec::new();
        let mut pines_out_y: Vec<(usize, f32)> = Vec::new();

        for hijo in hijos.iter() {
            if let Ok(btn) = q_botones.get(hijo) {
                if btn.estado {
                    estado_bool = 1;
                }
            }
            if let Ok(rel) = q_relojes.get(hijo) {
                indice_frec = rel.indice_frec;
            }
            if let Ok(tipo_con) = q_conectores.get(hijo) {
                let y_hijo = q_transforms_hijos
                    .get(hijo)
                    .map(|t| t.translation.y)
                    .unwrap_or(0.0);
                match tipo_con {
                    TipoConector::Salida => {
                        let pin_s = q_pines_out
                            .get(hijo)
                            .map(|p| p.0)
                            .unwrap_or(0);
                        mapa_salidas
                            .insert(hijo, (idx_nodo, pin_s));
                        pines_out_y.push((pin_s, y_hijo));
                    }
                    TipoConector::Entrada => {
                        let pin_e = q_pines_in
                            .get(hijo)
                            .map(|p| p.0)
                            .unwrap_or(0);
                        mapa_entradas
                            .insert(hijo, (idx_nodo, pin_e));
                        pines_in_y.push((pin_e, y_hijo));
                    }
                }
            }
        }

        let cod_tipo = match nodo.tipo {
            TipoPuerta::And => "AND".to_string(),
            TipoPuerta::And3 => "AND3".to_string(),
            TipoPuerta::And4 => "AND4".to_string(),
            TipoPuerta::Or => "OR".to_string(),
            TipoPuerta::Or3 => "OR3".to_string(),
            TipoPuerta::Or4 => "OR4".to_string(),
            TipoPuerta::Not => "NOT".to_string(),
            TipoPuerta::Nand => "NAND".to_string(),
            TipoPuerta::Nor => "NOR".to_string(),
            TipoPuerta::Xor => "XOR".to_string(),
            TipoPuerta::Xnor => "XNOR".to_string(),
            TipoPuerta::TriState => "TRI".to_string(),
            TipoPuerta::Interruptor => "INT".to_string(),
            TipoPuerta::Led => "LED".to_string(),
            TipoPuerta::Reloj => "CLK".to_string(),
            TipoPuerta::Display7Seg => "D7S".to_string(),
            TipoPuerta::Display4Bits => "D4B".to_string(),
            TipoPuerta::ConectorBus => {
                let db = opt_bus.copied().unwrap_or(
                    DatosConectorBus {
                        num_hilos: 8,
                        rotacion: 0,
                        modo: ModoDireccionBus::HaciaBus,
                    },
                );
                format!(
                    "BUS:{}:{}:{}",
                    db.num_hilos,
                    db.rotacion,
                    db.modo.a_u8()
                )
            }
            TipoPuerta::Chip => {
                let nom = opt_chip
                    .map(|c| c.datos.nombre.clone())
                    .unwrap_or_else(|| "CHIP".to_string());
                format!("CHIP:{}", nom)
            }
        };

        if cod_tipo.starts_with("CHIP:") {
            let nombres_chip = opt_chip.map(|c| {
                (
                    &c.datos.nombres_entrada,
                    &c.datos.nombres_salida,
                )
            });
            for (pin_e, y_e) in pines_in_y {
                let nom_e = nombres_chip
                    .and_then(|(ins, _)| ins.get(pin_e))
                    .map(|s| s.trim())
                    .unwrap_or("");
                lineas_offsets.push(format!(
                    "PIN_OFF_IN|{}|{}|{}|{}",
                    idx_nodo,
                    pin_e,
                    y_e,
                    nom_e
                ));
            }
            for (pin_s, y_s) in pines_out_y {
                let nom_s = nombres_chip
                    .and_then(|(_, outs)| outs.get(pin_s))
                    .map(|s| s.trim())
                    .unwrap_or("");
                lineas_offsets.push(format!(
                    "PIN_OFF_OUT|{}|{}|{}|{}",
                    idx_nodo,
                    pin_s,
                    y_s,
                    nom_s
                ));
            }
        }

        let x = trf.translation.x;
        let y = trf.translation.y;

        let tag_barra = match opt_pegado {
            Some(PegadoABarra(
                     BarraChip::IzquierdaEntradas,
                 )) => "PIN_IN",
            Some(PegadoABarra(
                     BarraChip::DerechaSalidas,
                 )) => "PIN_OUT",
            None => {
                if cod_tipo == "INT"
                    && (x - (-500.0)).abs() < 20.0
                {
                    "PIN_IN"
                } else if cod_tipo == "LED"
                    && (x - 500.0).abs() < 20.0
                {
                    "PIN_OUT"
                } else {
                    "LIBRE"
                }
            }
        };

        let texto_etq =
            opt_etq.map(|e| e.0.as_str()).unwrap_or("");

        let linea = format!(
            "NODO|{}|{}|{}|{}|{}|{}|{}",
            cod_tipo,
            x,
            y,
            estado_bool,
            indice_frec,
            tag_barra,
            texto_etq
        );
        lineas_nodos.push(linea);
        indice_por_entidad.insert(ent_nodo, idx_nodo);
    }

    let mut lineas_cables = Vec::new();
    let mut cables_ordenados: Vec<_> = q_cables.iter().collect();
    cables_ordenados.sort_by_key(|(ent, _)| *ent);

    for (_, cable) in cables_ordenados {
        let orig_info =
            mapa_salidas.get(&cable.origen).copied();
        let dest_info =
            mapa_entradas.get(&cable.destino).copied();

        if let (
            Some((orig, pin_origen)),
            Some((dest, pin_destino)),
        ) = (orig_info, dest_info)
        {
            let codos_str: Vec<String> = cable
                .puntos_intermedios
                .iter()
                .map(|p| format!("{},{}", p.x, p.y))
                .collect();

            let nom_orig = pines_chip_por_nodo
                .get(&orig)
                .and_then(|(outs, _)| outs.get(pin_origen))
                .map(|s| s.trim())
                .unwrap_or("");
            let nom_dest = pines_chip_por_nodo
                .get(&dest)
                .and_then(|(_, ins)| ins.get(pin_destino))
                .map(|s| s.trim())
                .unwrap_or("");

            let linea = format!(
                "CABLE|{}|{}|{}|{}|{}|{}|{}",
                orig,
                dest,
                pin_destino,
                codos_str.join(";"),
                pin_origen,
                nom_orig,
                nom_dest
            );
            lineas_cables.push(linea);
        }
    }

    let mut cables_bus_ordenados: Vec<_> =
        q_cables_bus.iter().collect();
    cables_bus_ordenados.sort_by_key(|(ent, _)| *ent);

    for (_, cb) in cables_bus_ordenados {
        let idx_orig =
            indice_por_entidad.get(&cb.origen_nodo).copied();
        let idx_dest =
            indice_por_entidad.get(&cb.destino_nodo).copied();

        if let (Some(o), Some(d)) = (idx_orig, idx_dest) {
            let codos_str: Vec<String> = cb
                .puntos_intermedios
                .iter()
                .map(|p| format!("{},{}", p.x, p.y))
                .collect();

            let linea_cb = format!(
                "CABLE_BUS|{}|{}|{}|{}",
                o,
                d,
                codos_str.join(";"),
                cb.num_hilos
            );
            lineas_cables.push(linea_cb);
        }
    }

    lineas_nodos.extend(lineas_cables);
    lineas_nodos.extend(lineas_offsets);
    lineas_nodos.join("\n")
}

fn guardar_en_disco(
    ruta_archivo: &str,
    q_nodos: &Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &Children,
        Option<&PegadoABarra>,
        Option<&InstanciaChip>,
        Option<&DatosConectorBus>,
        Option<&EtiquetaNodo>,
    )>,
    q_cables: &Query<(Entity, &Cable)>,
    q_cables_bus: &Query<(Entity, &CableBus)>,
    q_botones: &Query<&BotonInterruptor>,
    q_relojes: &Query<&ControlReloj>,
    q_conectores: &Query<&TipoConector>,
    q_pines_in: &Query<&PinEntrada>,
    q_pines_out: &Query<&PinSalida>,
    q_transforms_hijos: &Query<&Transform>,
) {
    asegurar_carpetas();
    let contenido = serializar_circuito_a_texto(
        q_nodos,
        q_cables,
        q_cables_bus,
        q_botones,
        q_relojes,
        q_conectores,
        q_pines_in,
        q_pines_out,
        q_transforms_hijos,
    );

    if let Err(err) = fs::write(ruta_archivo, contenido) {
        println!(
            "Error al guardar {}: {}",
            ruta_archivo, err
        );
    } else {
        println!(
            "Guardado correctamente en {}",
            ruta_archivo
        );
    }
}

// ==========================================
// Bloque 5: Visuales de Conectores y Auxiliares .beh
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
    let mut conectados: std::collections::HashSet<Entity> =
        std::collections::HashSet::new();
    for c in q_cables.iter() {
        conectados.insert(c.origen);
        conectados.insert(c.destino);
    }

    for (ent_con, val_senal, mut sprite_con, hijos) in
        q_conectores.iter_mut()
    {
        let esta_conectado = conectados.contains(&ent_con);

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

fn buscar_indice_pin_por_nombre(
    nombres: &[String],
    nombre_buscado: &str,
) -> Option<usize> {
    let objetivo = nombre_buscado.trim();
    if objetivo.is_empty() {
        return None;
    }
    nombres
        .iter()
        .position(|n| n.trim().eq_ignore_ascii_case(objetivo))
}

fn leer_datos_chip_desde_beh(
    nom_chip: &str,
) -> Option<DatosChip> {
    let min = nom_chip.to_lowercase();
    let candidatos = [
        format!("{}/{}.beh", CARPETA_BEH, min),
        format!("{}/{}.beh", CARPETA_BEH, nom_chip),
        format!("{}/{}.beh", CARPETA_CHIPS, min),
        format!("{}/{}.beh", CARPETA_CHIPS, nom_chip),
    ];
    let ruta_existente = candidatos
        .iter()
        .find(|r| Path::new(r).exists())?;
    let chip_beh = simulador_circuitos::beh_core::cargar_beh_auto_desde_ruta(
        Path::new(ruta_existente),
        nom_chip,
        &[],
        &[],
    )
        .ok()?;
    let codigo_beh = chip_beh.codigo.clone();

    let errores = simulador_circuitos::beh_eval::validar_comb(
        &chip_beh.codigo,
        &chip_beh.entradas,
        &chip_beh.salidas,
    );
    if !errores.is_empty() {
        eprintln!(
            "[BEH ERROR {}] {}",
            nom_chip,
            errores.join(" | "),
        );
        return None;
    }

    let num_in = chip_beh.entradas.len();
    let num_out = chip_beh.salidas.len();
    Some(DatosChip {
        nombre: chip_beh.nombre,
        nodos: Vec::new(),
        cables: Vec::new(),
        cables_bus: Vec::new(),
        pines_entrada: (0..num_in).collect(),
        pines_salida: (0..num_out).collect(),
        nombres_entrada: chip_beh.entradas,
        nombres_salida: chip_beh.salidas,
        codigo_beh: Some(codigo_beh),
    })
}

// ==========================================
// Bloque 6: Reconstrucción de Nodos y Cables
// ==========================================
pub fn reconstruir_circuito_desde_texto(
    contenido: &str,
    q_nodos: &Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &Children,
        Option<&PegadoABarra>,
        Option<&InstanciaChip>,
        Option<&DatosConectorBus>,
        Option<&EtiquetaNodo>,
    )>,
    q_cables: &Query<(Entity, &Cable)>,
    q_cables_bus: &Query<(Entity, &CableBus)>,
    q_barras: &Query<Entity, With<BarraChip>>,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    config: &ConfigApp,
) {
    for (ent_nodo, _, _, _, _, _, _, _) in q_nodos.iter() {
        commands.entity(ent_nodo).despawn();
    }
    for (ent_cable, _) in q_cables.iter() {
        commands.entity(ent_cable).despawn();
    }
    for (ent_cb, _) in q_cables_bus.iter() {
        commands.entity(ent_cb).despawn();
    }
    for ent_b in q_barras.iter() {
        commands.entity(ent_b).despawn();
    }

    let mut necesita_barras = false;
    let mut x_barra_izq: Option<f32> = None;
    let mut x_barra_der: Option<f32> = None;
    let mut max_abs_y: f32 = 400.0;
    let mut entidades_nodos: Vec<Entity> = Vec::new();
    let mut conectores_creados: Vec<(
        Vec<Entity>,
        Vec<Entity>,
    )> = Vec::new();
    let mut datos_chips_creados: Vec<Option<DatosChip>> =
        Vec::new();
    let mut pendientes_in: Vec<(usize, usize, f32)> =
        Vec::new();
    let mut pendientes_out: Vec<(usize, usize, f32)> =
        Vec::new();

    for linea in contenido.lines() {
        let partes: Vec<&str> = linea.split('|').collect();
        if partes.is_empty() {
            continue;
        }

        if partes[0] == "NODO" && partes.len() >= 6 {
            let cod = partes[1];
            let x: f32 = partes[2].parse().unwrap_or(0.0);
            let y: f32 = partes[3].parse().unwrap_or(0.0);
            let est: bool = partes[4] == "1";
            let frec: usize = partes[5].parse().unwrap_or(1);
            let tag_barra = if partes.len() >= 7 {
                partes[6]
            } else {
                "LIBRE"
            };
            let etq_nodo = if partes.len() >= 8 {
                partes[7]
            } else {
                ""
            };

            if tag_barra == "PIN_IN" {
                necesita_barras = true;
                x_barra_izq = Some(x);
                max_abs_y = max_abs_y.max(y.abs() + 80.0);
            } else if tag_barra == "PIN_OUT" {
                necesita_barras = true;
                x_barra_der = Some(x);
                max_abs_y = max_abs_y.max(y.abs() + 80.0);
            }

            let pos = Vec2::new(x, y);

            let (
                ent_creada,
                salidas_vec,
                entradas_vec,
                datos_chip_opt,
            ) = if let Some(nom_chip) =
                cod.strip_prefix("CHIP:")
            {
                let arch_sub_min = format!(
                    "{}/{}.chp",
                    CARPETA_CHIPS,
                    nom_chip.to_lowercase()
                );
                let arch_sub_orig = format!(
                    "{}/{}.chp",
                    CARPETA_CHIPS, nom_chip
                );
                let datos_opt = leer_datos_chip_desde_chp(
                    &arch_sub_min,
                )
                    .or_else(|| {
                        leer_datos_chip_desde_chp(
                            &arch_sub_orig,
                        )
                    })
                    .or_else(|| {
                        leer_datos_chip_desde_beh(nom_chip)
                    });

                if let Some(datos_sub) = datos_opt {
                    let copia_datos = datos_sub.clone();
                    let (e_c, s_c, e_c_in) =
                        crear_chip_personalizado(
                            commands,
                            pos,
                            datos_sub,
                            config,
                        );
                    (e_c, s_c, e_c_in, Some(copia_datos))
                } else {
                    (
                        Entity::PLACEHOLDER,
                        Vec::new(),
                        Vec::new(),
                        None,
                    )
                }
            } else if let Some(cfg_bus) =
                cod.strip_prefix("BUS:")
            {
                let p_b: Vec<&str> =
                    cfg_bus.split(':').collect();
                let num_hilos: usize = p_b
                    .first()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(8);
                let rotacion: u8 = p_b
                    .get(1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);
                let modo_u8: u8 = p_b
                    .get(2)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0);

                let (e_b, s_b, e_b_in) = crear_conector_bus(
                    commands,
                    pos,
                    DatosConectorBus {
                        num_hilos,
                        rotacion,
                        modo: ModoDireccionBus::desde_u8(
                            modo_u8,
                        ),
                    },
                    config,
                );
                (e_b, s_b, e_b_in, None)
            } else if cod == "INT" {
                let (ent_i, s_i, e_i) = crear_interruptor(
                    commands, meshes, materials, pos, est,
                    etq_nodo, config,
                );
                if tag_barra == "PIN_IN" {
                    commands.entity(ent_i).insert(
                        PegadoABarra(
                            BarraChip::IzquierdaEntradas,
                        ),
                    );
                }
                (
                    ent_i,
                    s_i.into_iter().collect(),
                    e_i,
                    None,
                )
            } else if cod == "LED" {
                let (ent_l, s_l, e_l) = crear_led(
                    commands, meshes, materials, pos,
                    etq_nodo, config,
                );
                if tag_barra == "PIN_OUT" {
                    commands.entity(ent_l).insert(
                        PegadoABarra(
                            BarraChip::DerechaSalidas,
                        ),
                    );
                }
                (
                    ent_l,
                    s_l.into_iter().collect(),
                    e_l,
                    None,
                )
            } else {
                let info_simple = match cod {
                    "AND" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::And,
                        config,
                    ),
                    "AND3" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::And3,
                        config,
                    ),
                    "AND4" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::And4,
                        config,
                    ),
                    "OR" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Or,
                        config,
                    ),
                    "OR3" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Or3,
                        config,
                    ),
                    "OR4" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Or4,
                        config,
                    ),
                    "NOT" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Not,
                        config,
                    ),
                    "NAND" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Nand,
                        config,
                    ),
                    "NOR" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Nor,
                        config,
                    ),
                    "XOR" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Xor,
                        config,
                    ),
                    "XNOR" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::Xnor,
                        config,
                    ),
                    "TRI" => crear_puerta(
                        commands,
                        meshes,
                        materials,
                        pos,
                        TipoPuerta::TriState,
                        config,
                    ),
                    "CLK" => crear_reloj(
                        commands, meshes, materials, pos,
                        frec, config,
                    ),
                    "D7S" => crear_display(
                        commands, pos, false, config,
                    ),
                    "D4B" => crear_display(
                        commands, pos, true, config,
                    ),
                    _ => (None, Vec::new()),
                };
                let v_sal =
                    info_simple.0.into_iter().collect();
                (
                    Entity::PLACEHOLDER,
                    v_sal,
                    info_simple.1,
                    None,
                )
            };

            entidades_nodos.push(ent_creada);
            conectores_creados
                .push((salidas_vec, entradas_vec));
            datos_chips_creados.push(datos_chip_opt);
        } else if partes[0] == "PIN_OFF_IN"
            && partes.len() >= 4
        {
            let idx_n: usize =
                partes[1].parse().unwrap_or(9999);
            let idx_p_raw: usize =
                partes[2].parse().unwrap_or(9999);
            let y_loc: f32 = partes[3].parse().unwrap_or(0.0);
            let nom_p = if partes.len() >= 5 {
                partes[4]
            } else {
                ""
            };
            let idx_p = datos_chips_creados
                .get(idx_n)
                .and_then(|opt| opt.as_ref())
                .and_then(|d| {
                    buscar_indice_pin_por_nombre(
                        &d.nombres_entrada,
                        nom_p,
                    )
                })
                .unwrap_or(idx_p_raw);
            pendientes_in.push((idx_n, idx_p, y_loc));
        } else if partes[0] == "PIN_OFF_OUT"
            && partes.len() >= 4
        {
            let idx_n: usize =
                partes[1].parse().unwrap_or(9999);
            let idx_p_raw: usize =
                partes[2].parse().unwrap_or(9999);
            let y_loc: f32 = partes[3].parse().unwrap_or(0.0);
            let nom_p = if partes.len() >= 5 {
                partes[4]
            } else {
                ""
            };
            let idx_p = datos_chips_creados
                .get(idx_n)
                .and_then(|opt| opt.as_ref())
                .and_then(|d| {
                    buscar_indice_pin_por_nombre(
                        &d.nombres_salida,
                        nom_p,
                    )
                })
                .unwrap_or(idx_p_raw);
            pendientes_out.push((idx_n, idx_p, y_loc));
        } else if partes[0] == "CABLE" && partes.len() >= 4
        {
            let orig_idx: usize =
                partes[1].parse().unwrap_or(9999);
            let dest_idx: usize =
                partes[2].parse().unwrap_or(9999);
            let pin_in_idx_raw: usize =
                partes[3].parse().unwrap_or(0);
            let pin_out_idx_raw: usize = if partes.len() >= 6
            {
                partes[5].parse().unwrap_or(0)
            } else {
                0
            };
            let nom_out_cable = if partes.len() >= 7 {
                partes[6]
            } else {
                ""
            };
            let nom_in_cable = if partes.len() >= 8 {
                partes[7]
            } else {
                ""
            };

            let mut puntos_intermedios = Vec::new();
            if partes.len() >= 5 && !partes[4].is_empty() {
                for par in partes[4].split(';') {
                    let coords: Vec<&str> =
                        par.split(',').collect();
                    if coords.len() == 2 {
                        let cx: f32 =
                            coords[0].parse().unwrap_or(0.0);
                        let cy: f32 =
                            coords[1].parse().unwrap_or(0.0);
                        puntos_intermedios
                            .push(Vec2::new(cx, cy));
                    }
                }
            }

            if orig_idx < conectores_creados.len()
                && dest_idx < conectores_creados.len()
            {
                let pin_out_idx = datos_chips_creados
                    .get(orig_idx)
                    .and_then(|opt| opt.as_ref())
                    .and_then(|d| {
                        buscar_indice_pin_por_nombre(
                            &d.nombres_salida,
                            nom_out_cable,
                        )
                    })
                    .unwrap_or(pin_out_idx_raw);

                let pin_in_idx = datos_chips_creados
                    .get(dest_idx)
                    .and_then(|opt| opt.as_ref())
                    .and_then(|d| {
                        buscar_indice_pin_por_nombre(
                            &d.nombres_entrada,
                            nom_in_cable,
                        )
                    })
                    .unwrap_or(pin_in_idx_raw);

                let salidas_orig =
                    &conectores_creados[orig_idx].0;
                let entradas_dest =
                    &conectores_creados[dest_idx].1;

                if let (Some(&origen), Some(&destino)) = (
                    salidas_orig.get(pin_out_idx),
                    entradas_dest.get(pin_in_idx),
                ) {
                    commands.spawn(Cable {
                        origen,
                        destino,
                        puntos_intermedios,
                    });
                } else {
                    println!(
                        "[WARN CABLE] Sin pin al cargar: orig={} out={}/{} dest={} in={}/{}",
                        orig_idx,
                        nom_out_cable,
                        pin_out_idx_raw,
                        dest_idx,
                        nom_in_cable,
                        pin_in_idx_raw
                    );
                }
            }
        } else if partes[0] == "CABLE_BUS"
            && partes.len() >= 5
        {
            let orig_idx: usize =
                partes[1].parse().unwrap_or(9999);
            let dest_idx: usize =
                partes[2].parse().unwrap_or(9999);
            let num_hilos: usize =
                partes[4].parse().unwrap_or(8);

            let mut puntos_intermedios = Vec::new();
            if !partes[3].is_empty() {
                for par in partes[3].split(';') {
                    let coords: Vec<&str> =
                        par.split(',').collect();
                    if coords.len() == 2 {
                        let cx: f32 =
                            coords[0].parse().unwrap_or(0.0);
                        let cy: f32 =
                            coords[1].parse().unwrap_or(0.0);
                        puntos_intermedios
                            .push(Vec2::new(cx, cy));
                    }
                }
            }

            if let (Some(&ent_o), Some(&ent_d)) = (
                entidades_nodos.get(orig_idx),
                entidades_nodos.get(dest_idx),
            ) {
                if ent_o != Entity::PLACEHOLDER
                    && ent_d != Entity::PLACEHOLDER
                {
                    commands.spawn(CableBus {
                        origen_nodo: ent_o,
                        destino_nodo: ent_d,
                        puntos_intermedios,
                        num_hilos,
                        estados: vec![
                            false;
                            num_hilos.max(2)
                        ],
                    });
                }
            }
        }
    }

    // ==========================================
    // Bloque 7: Offsets de Pines, Barras y Carga
    // ==========================================
    if !pendientes_in.is_empty()
        || !pendientes_out.is_empty()
    {
        let nodos_snap = entidades_nodos.clone();
        let conectores_snap = conectores_creados.clone();
        let ins_snap = pendientes_in.clone();
        let outs_snap = pendientes_out.clone();

        commands.queue(move |world: &mut World| {
            let mut y_inicial_pin: HashMap<Entity, f32> =
                HashMap::new();
            for (salidas, entradas) in &conectores_snap {
                for &e in entradas {
                    if e != Entity::PLACEHOLDER {
                        if let Some(t) =
                            world.get::<Transform>(e)
                        {
                            y_inicial_pin.insert(
                                e,
                                t.translation.y,
                            );
                        }
                    }
                }
                for &e in salidas {
                    if e != Entity::PLACEHOLDER {
                        if let Some(t) =
                            world.get::<Transform>(e)
                        {
                            y_inicial_pin.insert(
                                e,
                                t.translation.y,
                            );
                        }
                    }
                }
            }

            let mut deltas_por_padre: HashMap<
                Entity,
                Vec<(bool, f32, f32)>,
            > = HashMap::new();

            for (idx_n, idx_p, y_loc) in ins_snap {
                let Some(&ent_padre) =
                    nodos_snap.get(idx_n)
                else {
                    continue;
                };
                let Some((_, entradas_vec)) =
                    conectores_snap.get(idx_n)
                else {
                    continue;
                };
                let Some(&ent_pin) = entradas_vec.get(idx_p)
                else {
                    continue;
                };
                if ent_padre == Entity::PLACEHOLDER
                    || ent_pin == Entity::PLACEHOLDER
                {
                    continue;
                }
                let Some(&y_antes) =
                    y_inicial_pin.get(&ent_pin)
                else {
                    continue;
                };
                if let Some(mut trf_pin) =
                    world.get_mut::<Transform>(ent_pin)
                {
                    trf_pin.translation.y = y_loc;
                }
                let delta_y = y_loc - y_antes;
                if delta_y.abs() > 0.0 {
                    deltas_por_padre
                        .entry(ent_padre)
                        .or_default()
                        .push((false, y_antes, delta_y));
                }
            }

            for (idx_n, idx_p, y_loc) in outs_snap {
                let Some(&ent_padre) =
                    nodos_snap.get(idx_n)
                else {
                    continue;
                };
                let Some((salidas_vec, _)) =
                    conectores_snap.get(idx_n)
                else {
                    continue;
                };
                let Some(&ent_pin) = salidas_vec.get(idx_p)
                else {
                    continue;
                };
                if ent_padre == Entity::PLACEHOLDER
                    || ent_pin == Entity::PLACEHOLDER
                {
                    continue;
                }
                let Some(&y_antes) =
                    y_inicial_pin.get(&ent_pin)
                else {
                    continue;
                };
                if let Some(mut trf_pin) =
                    world.get_mut::<Transform>(ent_pin)
                {
                    trf_pin.translation.y = y_loc;
                }
                let delta_y = y_loc - y_antes;
                if delta_y.abs() > 0.0 {
                    deltas_por_padre
                        .entry(ent_padre)
                        .or_default()
                        .push((true, y_antes, delta_y));
                }
            }

            for (ent_padre, ajustes) in deltas_por_padre {
                let hijos: Vec<Entity> = world
                    .get::<Children>(ent_padre)
                    .map(|c| c.iter().collect())
                    .unwrap_or_default();

                for hijo in hijos {
                    if y_inicial_pin.contains_key(&hijo) {
                        continue;
                    }
                    let es_acompanante =
                        world.get::<Text2d>(hijo).is_some()
                            || world
                            .get::<Sprite>(hijo)
                            .is_some();
                    if !es_acompanante {
                        continue;
                    }
                    let Some(trf_orig) =
                        world.get::<Transform>(hijo).copied()
                    else {
                        continue;
                    };
                    let lado_der = trf_orig.translation.x > 0.0;
                    let lado_izq = trf_orig.translation.x < 0.0;

                    let ajuste_match = ajustes.iter().find(
                        |(es_sal, y_antes, _)| {
                            let lado_ok = if *es_sal {
                                lado_der
                            } else {
                                lado_izq
                            };
                            lado_ok
                                && (trf_orig.translation.y
                                - *y_antes)
                                .abs()
                                <= 8.0
                        },
                    );

                    if let Some((_, _, delta_y)) = ajuste_match
                    {
                        if let Some(mut trf_h) =
                            world.get_mut::<Transform>(hijo)
                        {
                            trf_h.translation.y += *delta_y;
                        }
                    }
                }
            }
        });
    }

    if necesita_barras {
        let x_izq = x_barra_izq.unwrap_or(-500.0);
        let x_der = x_barra_der.unwrap_or(500.0);
        let alto_barras = (max_abs_y * 2.0).max(800.0);
        crear_barras_chip_con_dimensiones(
            commands,
            config,
            x_izq,
            x_der,
            alto_barras,
        );
    }
}

fn cargar_desde_disco(
    ruta_archivo: &str,
    q_nodos: &Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &Children,
        Option<&PegadoABarra>,
        Option<&InstanciaChip>,
        Option<&DatosConectorBus>,
        Option<&EtiquetaNodo>,
    )>,
    q_cables: &Query<(Entity, &Cable)>,
    q_cables_bus: &Query<(Entity, &CableBus)>,
    q_barras: &Query<Entity, With<BarraChip>>,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    config: &ConfigApp,
) {
    let Ok(contenido) = fs::read_to_string(ruta_archivo)
    else {
        println!(
            "No se encontró el fichero {}",
            ruta_archivo
        );
        return;
    };

    reconstruir_circuito_desde_texto(
        &contenido,
        q_nodos,
        q_cables,
        q_cables_bus,
        q_barras,
        commands,
        meshes,
        materials,
        config,
    );

    println!(
        "Circuito cargado correctamente desde {}",
        ruta_archivo
    );
}
