// ==========================================
// Fichero: src/raton.rs
// Bloque 1: Importaciones
// ==========================================
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use simulador_circuitos::beh_ui::{
    EstadoModalBeh,
    ModalBehUi,
};
use crate::componentes::*;
use crate::configuracion::ConfigApp;
use crate::menus::abrir_menu_contextual;
use crate::lineas::ajustar_ortogonal_90;
use crate::archivo::PeticionEntrarChip;
use crate::{
    crear_puerta,
    crear_interruptor,
    crear_led,
    crear_reloj,
    crear_display,
    crear_chip_personalizado,
    crear_conector_bus,
};

// ==========================================
// Bloque 2: Firma y Guardas de Clic Izquierdo
// ==========================================
pub fn detectar_clic_nodo(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    q_ui_abierta: Query<
        Entity,
        Or<(
            With<MenuContextual>,
            With<DialogoArchivo>,
            With<DialogoEtiquetaPin>,
            With<SelectorCarga>,
            With<SelectorChips>,
            With<ModalBehUi>
        )>
    >,
    consultas_circuito: (
        Query<
            (
                Entity,
                &Transform,
                &NodoLogico,
                Option<&InstanciaChip>,
                Option<&DatosConectorBus>,
                Option<&Arrastrando>,
                Option<&Seleccionado>,
            ),
            With<NodoLogico>
        >,
        Query<
            (
                Entity,
                &Transform,
                &mut SondaDebug,
                &Children,
            )
        >,
        Query<
            (
                Entity,
                &GlobalTransform,
                &TipoConector,
                Option<&ConectorBidireccional>,
            ),
            Without<crate::analizador::ConectorAgDeshabilitado>
        >,
        Query<(&GlobalTransform, &PuertoTroncoBus)>,
        Query<(Entity, &Cable)>,
        Query<(Entity, &CableBus)>,
    ),
    controles_nodos: (
        Query<
            (&GlobalTransform, &mut BotonInterruptor, &mut Sprite),
            (Without<ControlReloj>, Without<BotonSondaDebug>)
        >,
        Query<
            (&GlobalTransform, &mut ControlReloj, &mut Sprite, &Children),
            (Without<BotonInterruptor>, Without<BotonSondaDebug>)
        >,
        Query<
            (&GlobalTransform, &mut Sprite),
            (With<BotonSondaDebug>, Without<BotonInterruptor>, Without<ControlReloj>)
        >,
        Query<(&GlobalTransform, &BotonVerInteriorChip)>,
        Query<(&GlobalTransform, &ControlFlechaBus)>,
        Query<(&GlobalTransform, &BotonReguladorBus)>,
        Query<(&GlobalTransform, &AsaMoverBarra)>,
        Query<(&GlobalTransform, &AsaAltoBarra)>,
    ),
    mut q_textos_reloj: Query<&mut Text2d, With<TextoReloj>>,
    estado_app: Res<State<ModoApp>>,
    estado_modal_beh: Option<Res<EstadoModalBeh>>,
    mut estados_edicion: (
        ResMut<EstadoCrearLinea>,
        ResMut<CodoArrastrado>,
        ResMut<EstadoArrastreBarra>,
        ResMut<CajaSeleccion>,
        ResMut<NextState<ModoApp>>,
    ),
    mut recursos_render: (
        Commands,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<ColorMaterial>>,
    ),
    config: Res<ConfigApp>,
) {
    if !q_ui_abierta.is_empty() {
        return;
    }

    let (
        ref q_nodos,
        mut q_sondas_debug,
        ref q_conectores,
        ref q_puertos_bus,
        ref q_cables,
        ref q_cables_bus,
    ) = consultas_circuito;

    let (
        ref mut commands,
        ref mut meshes,
        ref mut materials
    ) = recursos_render;
    let (
        ref mut estado_linea,
        ref mut codo_arrastrado,
        ref mut arrastre_barra,
        ref mut caja_sel,
        ref mut next_state,
    ) = estados_edicion;

    if *estado_app.get() == ModoApp::ReposicionConexiones {
        caja_sel.activa = false;
        estado_linea.origen_entidad = None;
        estado_linea.puntos_intermedios.clear();
        estado_linea.es_bus = false;
        return;
    }

    let Ok(window) = q_windows.single() else { return; };
    let Ok((cam, cam_trf)) = q_camera.single() else { return; };
    let Some(pos_pantalla) = window.cursor_position() else {
        return;
    };

    if let Some(ref modal) = estado_modal_beh {
        if modal.visible {
            let dentro_x = pos_pantalla.x >= modal.pos_x
                && pos_pantalla.x <= modal.pos_x + modal.ancho;
            let dentro_y = pos_pantalla.y >= modal.pos_y
                && pos_pantalla.y <= modal.pos_y + 420.0;
            if dentro_x && dentro_y {
                caja_sel.activa = false;
                return;
            }
        }
    }

    let Ok(pos_mundo) = cam.viewport_to_world_2d(
        cam_trf,
        pos_pantalla
    ) else {
        return;
    };

    // ==========================================
    // Bloque 3: Atajos de Teclado y Duplicado en Clic Izquierdo
    // ==========================================
    if keys.just_pressed(KeyCode::Delete)
        || keys.just_pressed(KeyCode::Backspace)
    {
        let mut borrado = false;
        for (ent, _, _, _, _, _, opt_sel) in q_nodos.iter() {
            if opt_sel.is_some() {
                commands.entity(ent).despawn();
                borrado = true;
            }
        }
        if borrado {
            return;
        }
    }

    let cambio_r = keys.just_pressed(KeyCode::KeyR);
    let cambio_f = keys.just_pressed(KeyCode::KeyF);
    let subir_n = keys.just_pressed(KeyCode::ArrowUp)
        || keys.just_pressed(KeyCode::PageUp)
        || keys.just_pressed(KeyCode::NumpadAdd)
        || keys.just_pressed(KeyCode::Equal);
    let bajar_n = keys.just_pressed(KeyCode::ArrowDown)
        || keys.just_pressed(KeyCode::PageDown)
        || keys.just_pressed(KeyCode::NumpadSubtract)
        || keys.just_pressed(KeyCode::Minus);

    if cambio_r || cambio_f || subir_n || bajar_n {
        for (ent, trf, nodo, _, opt_bus, opt_arr, _) in q_nodos.iter() {
            if nodo.tipo != TipoPuerta::ConectorBus {
                continue;
            }
            let Some(&datos_b) = opt_bus else { continue; };
            let centro = trf.translation.truncate();
            let radio_bus = (datos_b.num_hilos as f32 * 14.0).max(65.0);
            let es_objetivo = opt_arr.is_some()
                || pos_mundo.distance(centro) < radio_bus;

            if es_objetivo {
                let mut nuevos_datos = datos_b;
                if cambio_r {
                    nuevos_datos.rotacion = (nuevos_datos.rotacion + 1) % 4;
                }
                if cambio_f {
                    nuevos_datos.modo = nuevos_datos.modo.siguiente();
                }
                if subir_n {
                    nuevos_datos.num_hilos =
                        (nuevos_datos.num_hilos + 1).min(16);
                }
                if bajar_n {
                    nuevos_datos.num_hilos =
                        nuevos_datos.num_hilos.saturating_sub(1).max(2);
                }

                let offset_previo = opt_arr.map(|a| a.offset);
                commands.entity(ent).despawn();
                let (nuevo_ent, _, _) = crear_conector_bus(
                    commands,
                    centro,
                    nuevos_datos,
                    &config,
                );
                if let Some(off) = offset_previo {
                    commands
                        .entity(nuevo_ent)
                        .insert(Arrastrando { offset: off });
                }
                return;
            }
        }
    }

    let mut en_mano: Vec<(Entity, TipoPuerta, Option<DatosChip>, f32)> =
        Vec::new();
    for (ent, _, nodo, opt_chip, _, opt_arr, _) in q_nodos.iter() {
        if let Some(arr) = opt_arr {
            en_mano.push((
                ent,
                nodo.tipo,
                opt_chip.map(|c| c.datos.clone()),
                arr.offset.y,
            ));
        }
    }

    if !en_mano.is_empty() {
        if keys.just_pressed(KeyCode::KeyD)
            || keys.just_pressed(KeyCode::ArrowUp)
        {
            let (_, tipo_base, datos_base, min_offset) = en_mano
                .iter()
                .min_by(|a, b| a.3.partial_cmp(&b.3).unwrap())
                .cloned()
                .unwrap();

            let paso = config.paso_snap_puerta;
            let sep_vertical = if let Some(ref d) = datos_base {
                let max_p = d
                    .pines_entrada
                    .len()
                    .max(d.pines_salida.len())
                    .max(1);
                let alto_est = (
                    max_p as f32 * config.sep_pines_chip + 36.0
                ).max(100.0);
                (alto_est / paso).ceil() * paso
            } else {
                50.0
            };

            let nuevo_offset = min_offset - sep_vertical;
            let pos_nueva = Vec2::new(
                pos_mundo.x,
                pos_mundo.y + nuevo_offset
            );

            if tipo_base == TipoPuerta::Chip {
                if let Some(datos) = datos_base {
                    let (ent_nuevo, _, _) = crear_chip_personalizado(
                        commands,
                        pos_nueva,
                        datos,
                        &config,
                    );
                    commands
                        .entity(ent_nuevo)
                        .insert(Arrastrando {
                            offset: Vec2::new(0.0, nuevo_offset)
                        });
                }
            }
            return;
        }

        if keys.just_pressed(KeyCode::ArrowDown) && en_mano.len() > 1 {
            if let Some((ent_ultimo, _, _, _)) = en_mano
                .iter()
                .min_by(|a, b| a.3.partial_cmp(&b.3).unwrap())
            {
                commands.entity(*ent_ultimo).despawn();
            }
            return;
        }

        if keys.just_pressed(KeyCode::Escape) {
            for (ent, _, _, _) in en_mano {
                commands.entity(ent).despawn();
            }
            return;
        }
    }

    if en_mano.is_empty() && keys.just_pressed(KeyCode::KeyD) {
        for (_, trf, nodo, opt_chip, opt_bus, _, _) in q_nodos.iter() {
            let centro = trf.translation.truncate();
            if pos_mundo.distance(centro) < config.rad_clic_nodo {
                let nueva_pos = Vec2::new(
                    centro.x,
                    centro.y - config.sep_pines_chip
                );
                match nodo.tipo {
                    TipoPuerta::And
                    | TipoPuerta::And3
                    | TipoPuerta::And4
                    | TipoPuerta::Or
                    | TipoPuerta::Or3
                    | TipoPuerta::Or4
                    | TipoPuerta::Not
                    | TipoPuerta::Nand
                    | TipoPuerta::Nor
                    | TipoPuerta::Xor
                    | TipoPuerta::Xnor
                    | TipoPuerta::TriState => {
                        crear_puerta(
                            commands,
                            meshes,
                            materials,
                            Vec2::new(centro.x, centro.y - 50.0),
                            nodo.tipo,
                            &config,
                        );
                    }
                    TipoPuerta::Interruptor => {
                        crear_interruptor(
                            commands,
                            meshes,
                            materials,
                            nueva_pos,
                            false,
                            "",
                            &config,
                        );
                    }
                    TipoPuerta::Led => {
                        crear_led(
                            commands,
                            meshes,
                            materials,
                            nueva_pos,
                            "",
                            &config,
                        );
                    }
                    TipoPuerta::Reloj => {
                        crear_reloj(
                            commands,
                            meshes,
                            materials,
                            Vec2::new(centro.x, centro.y - 100.0),
                            1,
                            &config,
                        );
                    }
                    TipoPuerta::Display4Bits => {
                        crear_display(
                            commands,
                            Vec2::new(centro.x, centro.y - 100.0),
                            true,
                            &config
                        );
                    }
                    TipoPuerta::Display7Seg => {
                        crear_display(
                            commands,
                            Vec2::new(centro.x, centro.y - 200.0),
                            false,
                            &config
                        );
                    }
                    TipoPuerta::ConectorBus => {
                        if let Some(&datos_b) = opt_bus {
                            let (ent_b, _, _) = crear_conector_bus(
                                commands,
                                pos_mundo,
                                datos_b,
                                &config,
                            );
                            commands
                                .entity(ent_b)
                                .insert(Arrastrando { offset: Vec2::ZERO });
                        }
                    }
                    TipoPuerta::Chip => {
                        if let Some(chip) = opt_chip {
                            let (ent_c, _, _) = crear_chip_personalizado(
                                commands,
                                pos_mundo,
                                chip.datos.clone(),
                                &config,
                            );
                            commands
                                .entity(ent_c)
                                .insert(Arrastrando { offset: Vec2::ZERO });
                        }
                    }
                }
                return;
            }
        }
    }

    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let (
        mut q_botones,
        mut q_relojes,
        mut q_botones_sonda,
        q_botones_ver_chip,
        q_flechas_bus,
        q_regulador_bus,
        q_asas_mover,
        q_asas_alto,
    ) = controles_nodos;

    if keys.pressed(KeyCode::Space) {
        return;
    }

    if !en_mano.is_empty() {
        return;
    }

    // ==========================================
    // Bloque 4: Trazado de Cables y Buses en Clic Izquierdo
    // ==========================================
    if *estado_app.get() == ModoApp::CreandoLinea {
        let pto_previo = estado_linea
            .puntos_intermedios
            .last()
            .copied()
            .unwrap_or(estado_linea.origen_pos);

        if estado_linea.es_bus {
            let n_bus = estado_linea.num_hilos_bus.max(2);

            for (g_trf, puerto_dest) in q_puertos_bus.iter() {
                let pos_puerto = g_trf.translation().truncate();
                if pos_mundo.distance(pos_puerto) < 16.0 {
                    if let Some(orig_nodo) = estado_linea.origen_entidad {
                        if orig_nodo != puerto_dest.nodo_padre {
                            let n_dest = q_nodos
                                .get(puerto_dest.nodo_padre)
                                .ok()
                                .and_then(|(_, _, _, _, opt_b, _, _)| {
                                    opt_b.map(|b| b.num_hilos)
                                })
                                .unwrap_or(0);

                            if n_dest == n_bus {
                                let mut codos = estado_linea
                                    .puntos_intermedios
                                    .clone();
                                if keys.pressed(KeyCode::KeyL) {
                                    let esquina = ajustar_ortogonal_90(
                                        pto_previo,
                                        pos_puerto
                                    );
                                    if esquina.distance(pto_previo) > 1.0
                                        && esquina.distance(pos_puerto) > 1.0
                                    {
                                        codos.push(esquina);
                                    }
                                }
                                commands.spawn(CableBus {
                                    origen_nodo: orig_nodo,
                                    destino_nodo: puerto_dest.nodo_padre,
                                    puntos_intermedios: codos,
                                    num_hilos: n_bus,
                                    estados: vec![false; n_bus],
                                });
                            }
                        }
                    }
                    estado_linea.puntos_intermedios.clear();
                    estado_linea.es_bus = false;
                    next_state.set(ModoApp::Edicion);
                    return;
                }
            }

            for (_, cb_existente) in q_cables_bus.iter() {
                if cb_existente.num_hilos != n_bus {
                    continue;
                }
                for (idx_codo, &pos_codo) in cb_existente
                    .puntos_intermedios
                    .iter()
                    .enumerate()
                {
                    if pos_mundo.distance(pos_codo) < 14.0 {
                        if let Some(orig_nodo) = estado_linea.origen_entidad {
                            let mut nuevos_codos = estado_linea
                                .puntos_intermedios
                                .clone();
                            if keys.pressed(KeyCode::KeyL) {
                                let esquina = ajustar_ortogonal_90(
                                    pto_previo,
                                    pos_codo
                                );
                                if esquina.distance(pto_previo) > 1.0
                                    && esquina.distance(pos_codo) > 1.0
                                {
                                    nuevos_codos.push(esquina);
                                }
                            }
                            nuevos_codos.push(pos_codo);
                            for k in (0..idx_codo).rev() {
                                nuevos_codos.push(
                                    cb_existente.puntos_intermedios[k]
                                );
                            }
                            commands.spawn(CableBus {
                                origen_nodo: orig_nodo,
                                destino_nodo: cb_existente.origen_nodo,
                                puntos_intermedios: nuevos_codos,
                                num_hilos: n_bus,
                                estados: vec![false; n_bus],
                            });
                        }
                        estado_linea.puntos_intermedios.clear();
                        estado_linea.es_bus = false;
                        next_state.set(ModoApp::Edicion);
                        return;
                    }
                }
            }
        } else {
            for (ent_destino, g_trf, tipo, opt_bi) in q_conectores.iter() {
                let pos_conector = g_trf.translation().truncate();
                if pos_mundo.distance(pos_conector) < config.rad_clic_con {
                    if *tipo == TipoConector::Entrada || opt_bi.is_some() {
                        if let Some(orig) = estado_linea.origen_entidad {
                            if orig != ent_destino {
                                let duplicado = q_cables
                                    .iter()
                                    .any(|(_, c)| {
                                        c.origen == orig
                                            && c.destino == ent_destino
                                    });

                                if !duplicado {
                                    let mut codos = estado_linea
                                        .puntos_intermedios
                                        .clone();
                                    if keys.pressed(KeyCode::KeyL) {
                                        let esquina = ajustar_ortogonal_90(
                                            pto_previo,
                                            pos_conector
                                        );
                                        if esquina.distance(pto_previo) > 1.0
                                            && esquina.distance(pos_conector) > 1.0
                                        {
                                            codos.push(esquina);
                                        }
                                    }
                                    commands.spawn(Cable {
                                        origen: orig,
                                        destino: ent_destino,
                                        puntos_intermedios: codos,
                                    });
                                }
                            }
                        }
                        estado_linea.puntos_intermedios.clear();
                        next_state.set(ModoApp::Edicion);
                        return;
                    }
                }
            }
        }

        let pos_objetivo = if keys.pressed(KeyCode::KeyL) {
            ajustar_ortogonal_90(pto_previo, pos_mundo)
        } else {
            pos_mundo
        };

        let paso_codo = config.paso_snap_codo;
        let codo_snap = if keys.pressed(KeyCode::KeyL) {
            let dx = (pos_mundo.x - pto_previo.x).abs();
            let dy = (pos_mundo.y - pto_previo.y).abs();
            if dx >= dy {
                Vec2::new(
                    (pos_objetivo.x / paso_codo).round() * paso_codo,
                    pto_previo.y,
                )
            } else {
                Vec2::new(
                    pto_previo.x,
                    (pos_objetivo.y / paso_codo).round() * paso_codo,
                )
            }
        } else {
            Vec2::new(
                (pos_objetivo.x / paso_codo).round() * paso_codo,
                (pos_objetivo.y / paso_codo).round() * paso_codo,
            )
        };
        estado_linea.puntos_intermedios.push(codo_snap);
        return;
    }

    // ==========================================
    // Bloque 5: Controles de Nodos, Barras, Buses y Selección
    // ==========================================
    let clic_en_agarradero_seleccionado = q_nodos
        .iter()
        .any(|(_, trf, _, _, _, _, opt_sel)| {
            if opt_sel.is_some() {
                let c = trf.translation.truncate();
                (pos_mundo.x - c.x).abs() <= 46.0
                    && (pos_mundo.y - c.y).abs() <= 28.0
            } else {
                false
            }
        });

    if clic_en_agarradero_seleccionado {
        for (ent, trf, _, _, _, _, opt_sel) in q_nodos.iter() {
            if opt_sel.is_some() {
                let centro = trf.translation.truncate();
                commands.entity(ent).insert(Arrastrando {
                    offset: centro - pos_mundo,
                });
            }
        }
        return;
    }

    for (g_trf, puerto_bus) in q_puertos_bus.iter() {
        let pos_puerto = g_trf.translation().truncate();
        if pos_mundo.distance(pos_puerto) < 14.0 {
            if let Ok((_, _, _, _, Some(&datos_b), _, _)) =
                q_nodos.get(puerto_bus.nodo_padre)
            {
                estado_linea.origen_entidad = Some(puerto_bus.nodo_padre);
                estado_linea.origen_pos = pos_puerto;
                estado_linea.puntos_intermedios.clear();
                estado_linea.es_bus = true;
                estado_linea.num_hilos_bus = datos_b.num_hilos;
                next_state.set(ModoApp::CreandoLinea);
                return;
            }
        }
    }

    for (g_trf, btn_reg) in q_regulador_bus.iter() {
        let pos_btn = g_trf.translation().truncate();
        if pos_mundo.distance(pos_btn) < 10.0 {
            if let Ok((ent_b, trf_b, _, _, Some(&datos_b), _, _)) =
                q_nodos.get(btn_reg.nodo_padre)
            {
                let centro = trf_b.translation.truncate();
                let mut nuevos_datos = datos_b;
                let n_actual = nuevos_datos.num_hilos as isize;
                nuevos_datos.num_hilos =
                    (n_actual + btn_reg.delta).clamp(2, 16) as usize;
                commands.entity(ent_b).despawn();
                crear_conector_bus(
                    commands,
                    centro,
                    nuevos_datos,
                    &config
                );
                return;
            }
        }
    }

    for (g_trf, ctrl_flecha) in q_flechas_bus.iter() {
        let pos_flecha = g_trf.translation().truncate();
        if pos_mundo.distance(pos_flecha) < 16.0 {
            if let Ok((ent_b, trf_b, _, _, Some(&datos_b), _, _)) =
                q_nodos.get(ctrl_flecha.nodo_padre)
            {
                let centro = trf_b.translation.truncate();
                let mut nuevos_datos = datos_b;
                nuevos_datos.modo = nuevos_datos.modo.siguiente();
                commands.entity(ent_b).despawn();
                crear_conector_bus(
                    commands,
                    centro,
                    nuevos_datos,
                    &config
                );
                return;
            }
        }
    }

    for (g_trf, asa_m) in q_asas_mover.iter() {
        let pos_asa = g_trf.translation().truncate();
        if (pos_mundo.x - pos_asa.x).abs() < 45.0
            && (pos_mundo.y - pos_asa.y).abs() < 13.0
        {
            arrastre_barra.activo = Some((
                asa_m.0,
                ModoAjusteBarra::MoverHorizontal
            ));
            return;
        }
    }

    for (g_trf, asa_a) in q_asas_alto.iter() {
        let pos_asa = g_trf.translation().truncate();
        if (pos_mundo.x - pos_asa.x).abs() < 43.0
            && (pos_mundo.y - pos_asa.y).abs() < 13.0
        {
            arrastre_barra.activo = Some((
                asa_a.0,
                ModoAjusteBarra::CambiarAltura
            ));
            return;
        }
    }

    for (ent_conector, g_trf, tipo, opt_bi) in q_conectores.iter() {
        let pos_conector = g_trf.translation().truncate();
        if pos_mundo.distance(pos_conector) < config.rad_clic_con {
            if *tipo == TipoConector::Salida || opt_bi.is_some() {
                estado_linea.origen_entidad = Some(ent_conector);
                estado_linea.origen_pos = pos_conector;
                estado_linea.puntos_intermedios.clear();
                estado_linea.es_bus = false;
                next_state.set(ModoApp::CreandoLinea);
                return;
            }
        }
    }

    for (g_trf, mut spr_btn) in q_botones_sonda.iter_mut() {
        let pos_btn = g_trf.translation().truncate();
        if (pos_mundo.x - pos_btn.x).abs() < 9.5
            && (pos_mundo.y - pos_btn.y).abs() < 9.5
        {
            for (_, _, mut sonda, _) in q_sondas_debug.iter_mut() {
                let centro_sonda = g_trf.translation().truncate();
                if pos_mundo.distance(centro_sonda) < 28.0 {
                    sonda.estado = !sonda.estado;
                    spr_btn.color = if sonda.estado {
                        config.col_estado_1
                    } else {
                        config.col_estado_0
                    };
                    return;
                }
            }
        }
    }

    let mut codos_bus_en_punto = Vec::new();
    for (ent_cb, cb) in q_cables_bus.iter() {
        for (idx, &pos_codo) in cb.puntos_intermedios.iter().enumerate() {
            if pos_mundo.distance(pos_codo) < 12.0 {
                codos_bus_en_punto.push((ent_cb, idx));
            }
        }
    }
    if !codos_bus_en_punto.is_empty() {
        codo_arrastrado.seleccion_bus = codos_bus_en_punto;
        return;
    }

    for (ent_cable, cable) in q_cables.iter() {
        for (idx, &pos_codo) in cable.puntos_intermedios.iter().enumerate() {
            if pos_mundo.distance(pos_codo) < 10.0 {
                codo_arrastrado.seleccion = Some((ent_cable, idx));
                return;
            }
        }
    }

    for (g_trf, mut boton, mut sprite) in q_botones.iter_mut() {
        let pos_boton = g_trf.translation().truncate();
        if (pos_mundo.x - pos_boton.x).abs() < 11.0
            && (pos_mundo.y - pos_boton.y).abs() < (config.alto_io / 2.0 + 1.0)
        {
            boton.estado = !boton.estado;
            if boton.estado {
                sprite.color = config.col_estado_1;
            } else {
                sprite.color = config.col_estado_0;
            }
            return;
        }
    }

    let etiquetas_frec = ["OFF", "1Hz", "2Hz", "5Hz", "10Hz"];
    for (g_trf, mut reloj, mut sprite, hijos) in q_relojes.iter_mut() {
        let pos_ctrl = g_trf.translation().truncate();
        if (pos_mundo.x - pos_ctrl.x).abs() < 17.0
            && (pos_mundo.y - pos_ctrl.y).abs() < 13.0
        {
            reloj.indice_frec =
                (reloj.indice_frec + 1) % etiquetas_frec.len();
            reloj.acumulador = 0.0;

            if reloj.indice_frec == 0 {
                reloj.estado = false;
                sprite.color = config.col_estado_0;
            }

            for hijo in hijos.iter() {
                if let Ok(mut txt) = q_textos_reloj.get_mut(hijo) {
                    txt.0 =
                        etiquetas_frec[reloj.indice_frec].to_string();
                }
            }
            return;
        }
    }

    for (g_trf, btn_ver) in q_botones_ver_chip.iter() {
        let pos_btn = g_trf.translation().truncate();
        let dx = (pos_mundo.x - pos_btn.x).abs();
        let dy = (pos_mundo.y - pos_btn.y).abs();
        if dx < 28.0 && dy < 14.0 {
            commands.spawn(PeticionEntrarChip(btn_ver.archivo_chp.clone()));
            return;
        }
    }

    let mut nodo_clicado = None;
    for (entidad, trf, nodo, _, opt_bus, _, _) in q_nodos.iter() {
        let centro_nodo = trf.translation.truncate();
        let clic_dentro = if matches!(
            nodo.tipo,
            TipoPuerta::Interruptor | TipoPuerta::Led
        ) {
            (pos_mundo.x - centro_nodo.x).abs()
                <= (config.ancho_agarre_io / 2.0 + 4.0)
                && (pos_mundo.y - centro_nodo.y).abs()
                <= (config.alto_io / 2.0 + 2.0)
        } else if nodo.tipo == TipoPuerta::ConectorBus {
            let n_hilos = opt_bus.map(|b| b.num_hilos).unwrap_or(8);
            let rot = opt_bus.map(|b| b.rotacion % 4).unwrap_or(0);
            let semialto = (n_hilos as f32 * config.sep_pines_chip) / 2.0;
            let delta = pos_mundo - centro_nodo;
            if rot % 2 == 0 {
                delta.x.abs() <= 14.0 && delta.y.abs() <= semialto
            } else {
                delta.y.abs() <= 14.0 && delta.x.abs() <= semialto
            }
        } else if nodo.tipo == TipoPuerta::Chip {
            (pos_mundo.x - centro_nodo.x).abs()
                <= config.rad_clic_nodo.max(55.0)
                && (pos_mundo.y - centro_nodo.y).abs()
                <= config.rad_clic_nodo.max(45.0)
        } else {
            pos_mundo.distance(centro_nodo) < config.rad_clic_nodo
        };

        if clic_dentro {
            nodo_clicado = Some(entidad);
            break;
        }
    }

    if let Some(ent_clic) = nodo_clicado {
        for (ent, _, _, _, _, _, opt_sel) in q_nodos.iter() {
            if opt_sel.is_some() {
                commands.entity(ent).remove::<Seleccionado>();
            }
        }
        commands.entity(ent_clic).insert(Arrastrando {
            offset: Vec2::ZERO,
        });
        return;
    }

    for (ent_sonda, trf_sonda, _, _) in q_sondas_debug.iter() {
        let centro_sonda = trf_sonda.translation.truncate();
        if pos_mundo.distance(centro_sonda) < 25.0 {
            commands.entity(ent_sonda).insert(Arrastrando {
                offset: Vec2::ZERO,
            });
            return;
        }
    }

    for (ent, _, _, _, _, _, opt_sel) in q_nodos.iter() {
        if opt_sel.is_some() {
            commands.entity(ent).remove::<Seleccionado>();
        }
    }
    caja_sel.activa = true;
    caja_sel.inicio = pos_mundo;
    caja_sel.actual = pos_mundo;

    if pos_pantalla.y >= (window.height() - 56.0) {
        caja_sel.activa = false;
    }
}

// ==========================================
// Bloque 6: Soltar Ratón, Selección e Imantado
// ==========================================
pub fn soltar_nodo(
    buttons: Res<ButtonInput<MouseButton>>,
    q_nodos_todos: Query<
        (Entity, &Transform, Option<&DatosConectorBus>),
        (With<NodoLogico>, Without<Arrastrando>)
    >,
    mut q_arrastrando: Query<
        (Entity, &mut Transform, Option<&NodoLogico>),
        With<Arrastrando>
    >,
    q_barras: Query<
        (&Transform, &Sprite, &BarraChip),
        Without<Arrastrando>
    >,
    mut consultas_cables: (
        Query<(
            Entity,
            &GlobalTransform,
            &TipoConector,
            Option<&ConectorBidireccional>,
        )>,
        Query<(&GlobalTransform, &PuertoTroncoBus)>,
        Query<&mut Cable>,
        Query<&mut CableBus>,
    ),
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>
    >,
    estado_app: Res<State<ModoApp>>,
    mut estados_soltar: (
        ResMut<EstadoCrearLinea>,
        ResMut<CodoArrastrado>,
        ResMut<EstadoArrastreBarra>,
        ResMut<CajaSeleccion>,
        ResMut<NextState<ModoApp>>,
    ),
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    if !buttons.just_released(MouseButton::Left) {
        return;
    }

    let (
        ref q_conectores,
        ref q_puertos_bus,
        ref mut q_cables,
        ref mut q_cables_bus,
    ) = consultas_cables;

    let (
        ref mut estado_linea,
        ref mut codo_arrastrado,
        ref mut arrastre_barra,
        ref mut caja_sel,
        ref mut next_state,
    ) = estados_soltar;

    if *estado_app.get() == ModoApp::ReposicionConexiones {
        caja_sel.activa = false;
        return;
    }

    if caja_sel.activa {
        caja_sel.activa = false;
        let min_x = caja_sel.inicio.x.min(caja_sel.actual.x);
        let max_x = caja_sel.inicio.x.max(caja_sel.actual.x);
        let min_y = caja_sel.inicio.y.min(caja_sel.actual.y);
        let max_y = caja_sel.inicio.y.max(caja_sel.actual.y);

        if (max_x - min_x) > 6.0 || (max_y - min_y) > 6.0 {
            for (ent, trf, _) in q_nodos_todos.iter() {
                let p = trf.translation.truncate();
                if p.x >= min_x
                    && p.x <= max_x
                    && p.y >= min_y
                    && p.y <= max_y
                {
                    commands.entity(ent).insert(Seleccionado);
                }
            }
        }
        return;
    }

    if arrastre_barra.activo.take().is_some() {
        return;
    }

    let Ok(window) = q_windows.single() else { return; };
    if let Some(pos_cur) = window.cursor_position() {
        if pos_cur.y >= (window.height() - 56.0) {
            return;
        }
    }

    if !codo_arrastrado.seleccion_bus.is_empty() {
        let paso_codo = config.paso_snap_codo;
        for (ent_cb, idx) in codo_arrastrado.seleccion_bus.drain(..) {
            if let Ok(mut cb) = q_cables_bus.get_mut(ent_cb) {
                if let Some(codo) = cb.puntos_intermedios.get_mut(idx) {
                    codo.x = (codo.x / paso_codo).round() * paso_codo;
                    codo.y = (codo.y / paso_codo).round() * paso_codo;
                }
            }
        }
        return;
    }

    if let Some((ent_cable, idx)) = codo_arrastrado.seleccion.take() {
        if let Ok(mut cable) = q_cables.get_mut(ent_cable) {
            if let Some(codo) = cable.puntos_intermedios.get_mut(idx) {
                let paso_codo = config.paso_snap_codo;
                codo.x = (codo.x / paso_codo).round() * paso_codo;
                codo.y = (codo.y / paso_codo).round() * paso_codo;
            }
        }
        return;
    }

    for (entidad, mut trf, opt_nodo) in q_arrastrando.iter_mut() {
        let Some(nodo) = opt_nodo else {
            let paso = config.paso_snap_io;
            trf.translation.x =
                (trf.translation.x / paso).round() * paso;
            trf.translation.y =
                (trf.translation.y / paso).round() * paso;
            commands.entity(entidad).remove::<Arrastrando>();
            continue;
        };

        let paso = if matches!(
            nodo.tipo,
            TipoPuerta::Interruptor
            | TipoPuerta::Led
            | TipoPuerta::Display4Bits
            | TipoPuerta::Display7Seg
            | TipoPuerta::ConectorBus
        ) {
            config.paso_snap_io
        } else {
            config.paso_snap_puerta
        };

        let mut x_final = (trf.translation.x / paso).round() * paso;
        let y_final = (trf.translation.y / paso).round() * paso;

        let mut barra_pegada = None;

        for (trf_barra, spr_barra, tipo_barra) in q_barras.iter() {
            let x_barra = trf_barra.translation.x;
            let alto_b = spr_barra
                .custom_size
                .map(|s| s.y)
                .unwrap_or(800.0);
            let dist_x = (trf.translation.x - x_barra).abs();
            let dentro_alto = y_final.abs() <= (alto_b / 2.0 + 10.0);

            if dentro_alto
                && *tipo_barra == BarraChip::IzquierdaEntradas
                && nodo.tipo == TipoPuerta::Interruptor
                && dist_x < 60.0
            {
                x_final = x_barra;
                barra_pegada = Some(BarraChip::IzquierdaEntradas);
            }

            if dentro_alto
                && *tipo_barra == BarraChip::DerechaSalidas
                && nodo.tipo == TipoPuerta::Led
                && dist_x < 60.0
            {
                x_final = x_barra;
                barra_pegada = Some(BarraChip::DerechaSalidas);
            }
        }

        trf.translation.x = x_final;
        trf.translation.y = y_final;

        if let Some(b) = barra_pegada {
            commands.entity(entidad).insert(PegadoABarra(b));
        } else {
            commands.entity(entidad).remove::<PegadoABarra>();
        }

        println!("[DBG SOLTAR] soltado {:?}", entidad);
        commands.entity(entidad).remove::<Arrastrando>();
    }

    if *estado_app.get() == ModoApp::CreandoLinea
        && estado_linea.puntos_intermedios.is_empty()
    {
        let Ok((cam, cam_trf)) = q_camera.single() else { return; };

        if let Some(pos_pantalla) = window.cursor_position() {
            if let Ok(pos_mundo) = cam.viewport_to_world_2d(
                cam_trf,
                pos_pantalla
            ) {
                if estado_linea.es_bus {
                    let n_bus = estado_linea.num_hilos_bus.max(2);
                    for (g_trf, puerto_dest) in q_puertos_bus.iter() {
                        let pos_puerto = g_trf.translation().truncate();
                        if pos_mundo.distance(pos_puerto) < 16.0 {
                            if let Some(orig_nodo) = estado_linea.origen_entidad {
                                if orig_nodo != puerto_dest.nodo_padre {
                                    let n_dest = q_nodos_todos
                                        .get(puerto_dest.nodo_padre)
                                        .ok()
                                        .and_then(|(_, _, opt_b)| {
                                            opt_b.map(|b| b.num_hilos)
                                        })
                                        .unwrap_or(0);
                                    if n_dest == n_bus {
                                        commands.spawn(CableBus {
                                            origen_nodo: orig_nodo,
                                            destino_nodo: puerto_dest.nodo_padre,
                                            puntos_intermedios: Vec::new(),
                                            num_hilos: n_bus,
                                            estados: vec![false; n_bus],
                                        });
                                    }
                                    estado_linea.puntos_intermedios.clear();
                                    estado_linea.es_bus = false;
                                    next_state.set(ModoApp::Edicion);
                                    return;
                                }
                            }
                        }
                    }
                } else {
                    for (ent_destino, g_trf, tipo, opt_bi) in q_conectores.iter() {
                        let pos_conector = g_trf.translation().truncate();
                        if pos_mundo.distance(pos_conector) < config.rad_clic_con {
                            if *tipo == TipoConector::Entrada || opt_bi.is_some() {
                                if let Some(orig) = estado_linea.origen_entidad {
                                    if orig != ent_destino {
                                        let duplicado = q_cables
                                            .iter()
                                            .any(|c| {
                                                c.origen == orig
                                                    && c.destino == ent_destino
                                            });

                                        if !duplicado {
                                            commands.spawn(Cable {
                                                origen: orig,
                                                destino: ent_destino,
                                                puntos_intermedios: Vec::new(),
                                            });
                                        }
                                    }
                                    estado_linea.puntos_intermedios.clear();
                                    next_state.set(ModoApp::Edicion);
                                    return;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ==========================================
// Bloque 7: Arrastre de Nodos, Codos y Barras
// ==========================================
pub fn mover_nodo_arrastrado(
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>
    >,
    q_global_trf: Query<
        &GlobalTransform,
        Without<CamaraPrincipal>
    >,
    arrastre_barra: Res<EstadoArrastreBarra>,
    mut caja_sel: ResMut<CajaSeleccion>,
    q_barras_y_nodos: (
        Query<
            (&mut Transform, &Arrastrando, Option<&NodoLogico>),
            Without<BarraChip>,
        >,
        Query<
            (
                &mut Transform,
                &mut Sprite,
                &BarraChip,
                &Children
            ),
            (
                Without<Arrastrando>,
                Without<PegadoABarra>
            ),
        >,
        Query<
            (&mut Transform, &PegadoABarra),
            (
                Without<BarraChip>,
                Without<Arrastrando>
            ),
        >,
        Query<
            (
                &mut Transform,
                Option<&AsaAltoBarra>,
                Option<&AsaMoverBarra>,
                Option<&EtiquetaSuperiorBarra>,
            ),
            (
                Without<BarraChip>,
                Without<Arrastrando>,
                Without<PegadoABarra>,
            ),
        >,
    ),
    codo_arrastrado: Res<CodoArrastrado>,
    mut q_cables: Query<&mut Cable>,
    mut q_cables_bus: Query<&mut CableBus>,
    config: Res<ConfigApp>,
) {
    let Ok(window) = q_windows.single() else {
        return;
    };
    let Ok((cam, cam_trf)) = q_camera.single() else {
        return;
    };

    let Some(pos_pantalla) = window.cursor_position() else {
        return;
    };
    let Ok(pos_mundo) = cam.viewport_to_world_2d(
        cam_trf,
        pos_pantalla
    ) else {
        return;
    };

    if caja_sel.activa {
        caja_sel.actual = pos_mundo;
        return;
    }

    let (
        mut q_arrastrando,
        mut q_barras,
        mut q_pegados,
        mut q_hijos_barra,
    ) = q_barras_y_nodos;

    if let Some((barra_obj, modo_ajuste)) = arrastre_barra.activo {
        for (mut trf_b, mut spr_b, tipo_b, hijos_b) in
            q_barras.iter_mut()
        {
            if *tipo_b != barra_obj {
                continue;
            }

            match modo_ajuste {
                ModoAjusteBarra::MoverHorizontal => {
                    let paso = 25.0;
                    let mut nuevo_x = (pos_mundo.x / paso).round()
                        * paso;
                    if barra_obj == BarraChip::IzquierdaEntradas {
                        nuevo_x = nuevo_x.min(-100.0);
                    } else {
                        nuevo_x = nuevo_x.max(100.0);
                    }
                    trf_b.translation.x = nuevo_x;

                    for (mut trf_pin, pegado) in
                        q_pegados.iter_mut()
                    {
                        if pegado.0 == barra_obj {
                            trf_pin.translation.x = nuevo_x;
                        }
                    }
                }
                ModoAjusteBarra::CambiarAltura => {
                    let paso = 50.0;
                    let base_y = (pos_mundo.y.abs() - 12.0)
                        .max(100.0);
                    let semialto = (base_y / paso).round() * paso;
                    let nuevo_alto = (semialto * 2.0).max(200.0);
                    spr_b.custom_size = Some(
                        Vec2::new(18.0, nuevo_alto)
                    );

                    for hijo in hijos_b.iter() {
                        if let Ok((
                                      mut trf_h,
                                      opt_alto,
                                      opt_mover,
                                      opt_etq
                                  )) = q_hijos_barra.get_mut(hijo) {
                            if opt_alto.is_some() {
                                trf_h.translation.y =
                                    nuevo_alto / 2.0 + 12.0;
                            } else if opt_mover.is_some() {
                                trf_h.translation.y =
                                    -nuevo_alto / 2.0 - 12.0;
                            } else if opt_etq.is_some() {
                                trf_h.translation.y =
                                    nuevo_alto / 2.0 + 38.0;
                            }
                        }
                    }
                }
            }
        }
        return;
    }

    for (mut trf, arr, opt_nodo) in q_arrastrando.iter_mut() {
        let paso = match opt_nodo {
            Some(nodo) => if matches!(
                nodo.tipo,
                TipoPuerta::Interruptor
                | TipoPuerta::Led
                | TipoPuerta::Display4Bits
                | TipoPuerta::Display7Seg
                | TipoPuerta::ConectorBus
            ) {
                config.paso_snap_io
            } else {
                config.paso_snap_puerta
            },
            None => config.paso_snap_io,
        };

        let raw_x = pos_mundo.x + arr.offset.x;
        let raw_y = pos_mundo.y + arr.offset.y;
        trf.translation.x = (raw_x / paso).round() * paso;
        trf.translation.y = (raw_y / paso).round() * paso;
    }

    let paso_codo = config.paso_snap_codo;
    if !codo_arrastrado.seleccion_bus.is_empty() {
        for &(ent_cb, idx) in
            codo_arrastrado.seleccion_bus.iter()
        {
            if let Ok(mut cb) = q_cables_bus.get_mut(ent_cb) {
                let pto_ref = if idx > 0 {
                    cb.puntos_intermedios
                        .get(idx - 1)
                        .copied()
                } else {
                    None
                };
                if let Some(codo) =
                    cb.puntos_intermedios.get_mut(idx)
                {
                    let objetivo = if keys.pressed(KeyCode::KeyL) {
                        if let Some(base) = pto_ref {
                            ajustar_ortogonal_90(base, pos_mundo)
                        } else {
                            pos_mundo
                        }
                    } else {
                        pos_mundo
                    };
                    codo.x = (objetivo.x / paso_codo).round()
                        * paso_codo;
                    codo.y = (objetivo.y / paso_codo).round()
                        * paso_codo;
                }
            }
        }
        return;
    }

    if let Some((ent_cable, idx)) = codo_arrastrado.seleccion {
        if let Ok(mut cable) = q_cables.get_mut(ent_cable) {
            let pto_ref = if idx > 0 {
                cable.puntos_intermedios
                    .get(idx - 1)
                    .copied()
            } else {
                q_global_trf
                    .get(cable.origen)
                    .ok()
                    .map(|t| t.translation().truncate())
            };

            if let Some(codo) =
                cable.puntos_intermedios.get_mut(idx)
            {
                let objetivo = if keys.pressed(KeyCode::KeyL) {
                    if let Some(base) = pto_ref {
                        ajustar_ortogonal_90(base, pos_mundo)
                    } else {
                        pos_mundo
                    }
                } else {
                    pos_mundo
                };
                codo.x = (objetivo.x / paso_codo).round()
                    * paso_codo;
                codo.y = (objetivo.y / paso_codo).round()
                    * paso_codo;
            }
        }
    }
}

// ==========================================
// Bloque 8: Reposición Vertical de Pines
// ==========================================
pub fn gestionar_reposicion_vertical_conexiones(
    modo_app: Res<State<ModoApp>>,
    buttons: Res<ButtonInput<MouseButton>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    mut estado: ResMut<EstadoReposicionConexion>,
    mut estado_linea: ResMut<EstadoCrearLinea>,
    mut caja_sel: ResMut<CajaSeleccion>,
    q_padres: Query<(
        &GlobalTransform,
        Option<&Sprite>,
        Option<&Children>,
    )>,
    mut q_entradas: Query<
        (
            Entity,
            &ChildOf,
            &PinEntrada,
            &GlobalTransform,
            &mut Transform,
        ),
        Without<PinSalida>,
    >,
    mut q_salidas: Query<
        (
            Entity,
            &ChildOf,
            &PinSalida,
            &GlobalTransform,
            &mut Transform,
        ),
        Without<PinEntrada>,
    >,
    mut q_acompanantes: Query<
        &mut Transform,
        (
            Or<(With<Text2d>, With<Sprite>)>,
            Without<PinEntrada>,
            Without<PinSalida>,
        ),
    >,
    config: Res<ConfigApp>,
) {
    if *modo_app.get() != ModoApp::ReposicionConexiones {
        estado.conector_arrastrado = None;
        estado.nodo_padre = None;
        estado.hijos_asociados.clear();
        return;
    }

    caja_sel.activa = false;
    estado_linea.origen_entidad = None;
    estado_linea.puntos_intermedios.clear();
    estado_linea.es_bus = false;

    let Ok(window) = q_windows.single() else {
        return;
    };
    let Ok((camera, cam_trf)) = q_camera.single() else {
        return;
    };
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let Ok(mundo_pos) =
        camera.viewport_to_world_2d(cam_trf, cursor_pos)
    else {
        return;
    };

    let radio_hit = 16.0_f32;
    let paso_y = config.paso_snap_puerta.max(1.0);

    if buttons.just_pressed(MouseButton::Left) {
        estado.hijos_asociados.clear();

        let mut mejor_in: Option<(
            Entity,
            Entity,
            usize,
            f32,
            f32,
            f32,
        )> = None;
        for (ent, padre, pin, g_trf, trf) in q_entradas.iter() {
            let g_pos = g_trf.translation().truncate();
            let dist = g_pos.distance(mundo_pos);
            if dist <= radio_hit {
                let es_mejor = mejor_in
                    .map(|(_, _, _, d, _, _)| dist < d)
                    .unwrap_or(true);
                if es_mejor {
                    mejor_in = Some((
                        ent,
                        padre.parent(),
                        pin.0,
                        dist,
                        trf.translation.y,
                        g_pos.y,
                    ));
                }
            }
        }

        let mut mejor_out: Option<(
            Entity,
            Entity,
            usize,
            f32,
            f32,
            f32,
        )> = None;
        for (ent, padre, pin, g_trf, trf) in q_salidas.iter() {
            let g_pos = g_trf.translation().truncate();
            let dist = g_pos.distance(mundo_pos);
            if dist <= radio_hit {
                let es_mejor = mejor_out
                    .map(|(_, _, _, d, _, _)| dist < d)
                    .unwrap_or(true);
                if es_mejor {
                    mejor_out = Some((
                        ent,
                        padre.parent(),
                        pin.0,
                        dist,
                        trf.translation.y,
                        g_pos.y,
                    ));
                }
            }
        }

        let usar_salida = match (&mejor_in, &mejor_out) {
            (
                Some((_, _, _, d_in, _, _)),
                Some((_, _, _, d_out, _, _)),
            ) => d_out < d_in,
            (None, Some(_)) => true,
            _ => false,
        };

        let seleccion = if usar_salida {
            mejor_out.map(|x| (x, true))
        } else {
            mejor_in.map(|x| (x, false))
        };

        if let Some((
                        (ent, padre_ent, idx_pin, _, y_loc, g_y),
                        es_sal,
                    )) = seleccion
        {
            estado.conector_arrastrado = Some(ent);
            estado.nodo_padre = Some(padre_ent);
            estado.es_salida = es_sal;
            estado.y_inicial_local = y_loc;
            estado.offset_y_cursor = mundo_pos.y - g_y;

            let mut pines_mismo_lado: Vec<(Entity, usize, f32)> =
                if es_sal {
                    q_salidas
                        .iter()
                        .filter(|(_, p, _, _, _)| {
                            p.parent() == padre_ent
                        })
                        .map(|(e, _, p, _, t)| {
                            (e, p.0, t.translation.y)
                        })
                        .collect()
                } else {
                    q_entradas
                        .iter()
                        .filter(|(_, p, _, _, _)| {
                            p.parent() == padre_ent
                        })
                        .map(|(e, _, p, _, t)| {
                            (e, p.0, t.translation.y)
                        })
                        .collect()
                };
            pines_mismo_lado.sort_by_key(|(_, idx, _)| *idx);

            if let Ok((_, _, Some(hijos))) =
                q_padres.get(padre_ent)
            {
                let mut candidatos: Vec<Entity> = Vec::new();
                for hijo in hijos.iter() {
                    if let Ok(t_hijo) =
                        q_acompanantes.get(hijo)
                    {
                        let mismo_lado = if es_sal {
                            t_hijo.translation.x > 0.0
                        } else {
                            t_hijo.translation.x < 0.0
                        };
                        let y_h = t_hijo.translation.y;
                        let dist_sel = (y_h - y_loc).abs();
                        if !mismo_lado || dist_sel > 4.0 {
                            continue;
                        }

                        let otro_mas_cerca = pines_mismo_lado
                            .iter()
                            .any(|(e_p, _, y_p)| {
                                *e_p != ent
                                    && (y_h - *y_p).abs()
                                    < dist_sel
                            });

                        if !otro_mas_cerca {
                            candidatos.push(hijo);
                        }
                    }
                }

                // Si varios pines comparten esta Y, reparte los
                // candidatos de forma determinista por indice.
                let solapados: Vec<usize> = pines_mismo_lado
                    .iter()
                    .filter(|(_, _, y_p)| {
                        (*y_p - y_loc).abs() <= 4.0
                    })
                    .map(|(_, idx, _)| *idx)
                    .collect();

                if solapados.len() > 1 {
                    if let Some(pos_slot) = solapados
                        .iter()
                        .position(|&i| i == idx_pin)
                    {
                        let total = candidatos.len();
                        let n_sol = solapados.len();
                        let ini = (pos_slot * total) / n_sol;
                        let fin =
                            ((pos_slot + 1) * total) / n_sol;
                        estado.hijos_asociados.extend(
                            candidatos[ini..fin].iter().copied(),
                        );
                    }
                } else {
                    estado.hijos_asociados.extend(candidatos);
                }
            }
            return;
        }
    }

    if buttons.pressed(MouseButton::Left) {
        let (Some(ent_con), Some(ent_padre)) = (
            estado.conector_arrastrado,
            estado.nodo_padre,
        ) else {
            return;
        };
        let Ok((padre_g_trf, padre_spr_opt, _)) =
            q_padres.get(ent_padre)
        else {
            return;
        };

        let y_mundo_objetivo =
            mundo_pos.y - estado.offset_y_cursor;
        let y_local_objetivo =
            y_mundo_objetivo - padre_g_trf.translation().y;

        let mut y_snapped =
            (y_local_objetivo / paso_y).round() * paso_y;

        if let Some(spr) = padre_spr_opt {
            if let Some(tam) = spr.custom_size {
                let margen = 12.0;
                let max_y = (tam.y / 2.0 - margen).max(0.0);
                y_snapped = y_snapped.clamp(-max_y, max_y);
            }
        }

        let y_previa = if estado.es_salida {
            q_salidas
                .get_mut(ent_con)
                .ok()
                .map(|(_, _, _, _, mut trf)| {
                    let prev = trf.translation.y;
                    trf.translation.y = y_snapped;
                    prev
                })
        } else {
            q_entradas
                .get_mut(ent_con)
                .ok()
                .map(|(_, _, _, _, mut trf)| {
                    let prev = trf.translation.y;
                    trf.translation.y = y_snapped;
                    prev
                })
        };

        if let Some(prev) = y_previa {
            let delta_y = y_snapped - prev;
            if delta_y.abs() > 0.0 {
                for &ent_h in estado.hijos_asociados.iter() {
                    if let Ok(mut t_h) =
                        q_acompanantes.get_mut(ent_h)
                    {
                        t_h.translation.y += delta_y;
                    }
                }
            }
        }
    }

    if buttons.just_released(MouseButton::Left) {
        estado.conector_arrastrado = None;
        estado.nodo_padre = None;
        estado.hijos_asociados.clear();
    }
}

// ==========================================
// Bloque 9: Clic Derecho, Codos y Menú
// ==========================================
pub fn borrar_con_clic_derecho(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>
    >,
    q_arrastrando: Query<Entity, With<Arrastrando>>,
    q_sondas_debug: Query<(Entity, &Transform), With<SondaDebug>>,
    q_nodos: Query<
        (Entity, &Transform, Option<&Seleccionado>),
        With<NodoLogico>
    >,
    mut consultas_cables_borrar: (
        Query<(Entity, &mut Cable)>,
        Query<(Entity, &mut CableBus)>,
        Query<(&GlobalTransform, &PuertoTroncoBus)>,
        Query<&GlobalTransform>,
    ),
    q_menus: (
        Query<Entity, With<MenuContextual>>,
        Query<Entity, With<SubMenuContextual>>,
    ),
    estado_app: Res<State<ModoApp>>,
    mut estado_linea: ResMut<EstadoCrearLinea>,
    mut next_state: ResMut<NextState<ModoApp>>,
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    if !buttons.just_pressed(MouseButton::Right) {
        return;
    }

    if !q_arrastrando.is_empty() {
        for ent in q_arrastrando.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if *estado_app.get() == ModoApp::CreandoLinea {
        if estado_linea.puntos_intermedios.pop().is_none() {
            estado_linea.es_bus = false;
            next_state.set(ModoApp::Edicion);
        }
        return;
    }

    let (ref q_menu, ref q_submenu) = q_menus;
    for ent_menu in q_menu.iter() {
        commands.entity(ent_menu).despawn();
    }
    for ent_sub in q_submenu.iter() {
        commands.entity(ent_sub).despawn();
    }

    let Ok(window) = q_windows.single() else { return; };
    let Ok((cam, cam_trf)) = q_camera.single() else { return; };

    let (
        ref mut q_cables,
        ref mut q_cables_bus,
        ref q_puertos_bus,
        ref q_global_trf,
    ) = consultas_cables_borrar;

    let pos_puerto_de_nodo = |nodo_id: Entity| -> Option<Vec2> {
        for (g_trf, p) in q_puertos_bus.iter() {
            if p.nodo_padre == nodo_id {
                return Some(g_trf.translation().truncate());
            }
        }
        None
    };

    if let Some(pos_pantalla) = window.cursor_position() {
        if let Ok(pos_mundo) = cam.viewport_to_world_2d(
            cam_trf,
            pos_pantalla
        ) {
            if keys.pressed(KeyCode::KeyP) {
                for (_, mut cb) in q_cables_bus.iter_mut() {
                    if let (Some(p_ori), Some(p_des)) = (
                        pos_puerto_de_nodo(cb.origen_nodo),
                        pos_puerto_de_nodo(cb.destino_nodo),
                    ) {
                        let mut puntos = Vec::new();
                        puntos.push(p_ori);
                        for &codo in cb.puntos_intermedios.iter() {
                            puntos.push(codo);
                        }
                        puntos.push(p_des);

                        for (idx_seg, ventana_pts) in
                            puntos.windows(2).enumerate()
                        {
                            let a = ventana_pts[0];
                            let b = ventana_pts[1];
                            let ab = b - a;
                            let len_sq = ab.length_squared();
                            if len_sq > 0.001 {
                                let ap = pos_mundo - a;
                                let t = (ap.dot(ab) / len_sq).clamp(0.0, 1.0);
                                let cercano = a + ab * t;
                                if pos_mundo.distance(cercano) < 14.0 {
                                    let paso = config.paso_snap_codo;
                                    let nuevo_codo = Vec2::new(
                                        (cercano.x / paso).round() * paso,
                                        (cercano.y / paso).round() * paso,
                                    );
                                    cb.puntos_intermedios
                                        .insert(idx_seg, nuevo_codo);
                                    return;
                                }
                            }
                        }
                    }
                }

                for (_, mut cable) in q_cables.iter_mut() {
                    if let (Ok(trf_ori), Ok(trf_des)) = (
                        q_global_trf.get(cable.origen),
                        q_global_trf.get(cable.destino),
                    ) {
                        let mut puntos = Vec::new();
                        puntos.push(trf_ori.translation().truncate());
                        for &codo in cable.puntos_intermedios.iter() {
                            puntos.push(codo);
                        }
                        puntos.push(trf_des.translation().truncate());

                        for (idx_seg, ventana_pts) in
                            puntos.windows(2).enumerate()
                        {
                            let a = ventana_pts[0];
                            let b = ventana_pts[1];
                            let ab = b - a;
                            let len_sq = ab.length_squared();
                            if len_sq > 0.001 {
                                let ap = pos_mundo - a;
                                let t = (ap.dot(ab) / len_sq).clamp(0.0, 1.0);
                                let cercano = a + ab * t;
                                if pos_mundo.distance(cercano) < 10.0 {
                                    let paso = config.paso_snap_codo;
                                    let nuevo_codo = Vec2::new(
                                        (cercano.x / paso).round() * paso,
                                        (cercano.y / paso).round() * paso,
                                    );
                                    cable.puntos_intermedios
                                        .insert(idx_seg, nuevo_codo);
                                    return;
                                }
                            }
                        }
                    }
                }
                return;
            }

            for (ent_sonda, trf_sonda) in q_sondas_debug.iter() {
                let centro = trf_sonda.translation.truncate();
                if pos_mundo.distance(centro) < 28.0 {
                    commands.entity(ent_sonda).despawn();
                    return;
                }
            }

            for (ent_nodo, trf, opt_sel) in q_nodos.iter() {
                let centro = trf.translation.truncate();
                if pos_mundo.distance(centro) < config.rad_clic_nodo {
                    if opt_sel.is_some() {
                        for (e_s, _, s) in q_nodos.iter() {
                            if s.is_some() {
                                commands.entity(e_s).despawn();
                            }
                        }
                    } else {
                        commands.entity(ent_nodo).despawn();
                    }
                    return;
                }
            }

            let mut codo_bus_a_borrar = None;
            for (ent_cb, cb) in q_cables_bus.iter() {
                if let Some(idx) = cb
                    .puntos_intermedios
                    .iter()
                    .position(|&c| pos_mundo.distance(c) < 12.0)
                {
                    codo_bus_a_borrar = Some((ent_cb, idx));
                    break;
                }
            }
            if let Some((ent_cb, idx)) = codo_bus_a_borrar {
                if let Ok((_, mut cb)) = q_cables_bus.get_mut(ent_cb) {
                    cb.puntos_intermedios.remove(idx);
                }
                return;
            }

            let mut codo_a_borrar = None;
            for (ent_c, cable) in q_cables.iter() {
                if let Some(idx) = cable
                    .puntos_intermedios
                    .iter()
                    .position(|&c| pos_mundo.distance(c) < 10.0)
                {
                    codo_a_borrar = Some((ent_c, idx));
                    break;
                }
            }

            if let Some((ent_c, idx)) = codo_a_borrar {
                if let Ok((_, mut cable)) = q_cables.get_mut(ent_c) {
                    cable.puntos_intermedios.remove(idx);
                }
                return;
            }

            for (ent_cb, cb) in q_cables_bus.iter() {
                if let (Some(p_ori), Some(p_des)) = (
                    pos_puerto_de_nodo(cb.origen_nodo),
                    pos_puerto_de_nodo(cb.destino_nodo),
                ) {
                    let mut puntos = Vec::new();
                    puntos.push(p_ori);
                    for &codo in cb.puntos_intermedios.iter() {
                        puntos.push(codo);
                    }
                    puntos.push(p_des);

                    for ventana_pts in puntos.windows(2) {
                        let a = ventana_pts[0];
                        let b = ventana_pts[1];
                        let ab = b - a;
                        let len_sq = ab.length_squared();
                        if len_sq > 0.001 {
                            let ap = pos_mundo - a;
                            let t = (ap.dot(ab) / len_sq).clamp(0.0, 1.0);
                            let cercano = a + ab * t;
                            if pos_mundo.distance(cercano) < 14.0 {
                                commands.entity(ent_cb).despawn();
                                return;
                            }
                        }
                    }
                }
            }

            for (ent_cable, cable) in q_cables.iter() {
                if let (Ok(trf_ori), Ok(trf_des)) = (
                    q_global_trf.get(cable.origen),
                    q_global_trf.get(cable.destino),
                ) {
                    let mut puntos = Vec::new();
                    puntos.push(trf_ori.translation().truncate());
                    for &codo in cable.puntos_intermedios.iter() {
                        puntos.push(codo);
                    }
                    puntos.push(trf_des.translation().truncate());

                    for ventana_pts in puntos.windows(2) {
                        let a = ventana_pts[0];
                        let b = ventana_pts[1];
                        let ab = b - a;
                        let len_sq = ab.length_squared();
                        if len_sq > 0.001 {
                            let ap = pos_mundo - a;
                            let t = (ap.dot(ab) / len_sq).clamp(0.0, 1.0);
                            let cercano = a + ab * t;
                            if pos_mundo.distance(cercano) < 8.0 {
                                commands.entity(ent_cable).despawn();
                                return;
                            }
                        }
                    }
                }
            }

            abrir_menu_contextual(&mut commands, pos_mundo);
        }
    }
}
