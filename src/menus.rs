// ==========================================
// Fichero: src/menus.rs
// Bloque 1: Importaciones
// ==========================================
use std::path::Path;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::componentes::*;
use crate::configuracion::ConfigApp;
use crate::vhdl::exportar_chip_a_vhdl;
use simulador_circuitos::beh_ui::{
    abrir_guardar_beh,
    abrir_selector_beh,
    nuevo_editor_conductual,
    EstadoModalBeh,
    ModoModalBeh,
    CARPETA_BEH,
};
use crate::archivo::{
    abrir_dialogo_archivo,
    abrir_selector_carga,
    listar_archivos_por_ext,
    leer_datos_chip_desde_chp,
    PeticionSalirChip,
};
use crate::{
    crear_puerta,
    crear_interruptor,
    crear_led,
    crear_reloj,
    crear_display,
    crear_barras_chip,
    crear_chip_personalizado,
};

// ==========================================
// Bloque 2: Firma y Hover del Menú Contextual
// ==========================================

pub fn gestionar_clic_menu(
    buttons: Res<ButtonInput<MouseButton>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    consultas_escena: (
        Query<Entity, With<NodoLogico>>,
        Query<Entity, With<SondaDebug>>,
        Query<(Entity, &crate::analizador::NodoAg)>,
        Query<Entity, With<crate::analizador::NodoAg>>,
        Query<
            Entity,
            With<crate::analizador::RaizUiAnalizador>,
        >,
        Query<
            Entity,
            With<crate::analizador::ModalErrorLimiteAg>,
        >,
    ),
    q_cables: Query<Entity, With<Cable>>,
    q_cables_bus: Query<Entity, With<CableBus>>,
    q_barras: Query<Entity, With<BarraChip>>,
    q_menu: Query<(Entity, &Transform, &MenuContextual)>,
    q_submenu: Query<(Entity, &SubMenuContextual)>,
    mut q_botones_menu: Query<(&BotonMenu, &mut Sprite)>,
    mut estado_ag: ResMut<
        crate::analizador::EstadoAnalizadorGrafico,
    >,
    mut modal_beh: Option<ResMut<EstadoModalBeh>>,
    mut recursos_gfx: (
        ResMut<Assets<Mesh>>,
        ResMut<Assets<ColorMaterial>>,
    ),
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    let (
        ref q_nodos,
        ref q_sondas_debug,
        ref q_ags,
        ref q_nodos_ag,
        ref q_raiz_ag,
        ref q_modales_ag,
    ) = consultas_escena;
    let (ref mut meshes, ref mut materials) = recursos_gfx;

    let Ok((ent_menu, trf_menu, menu)) = q_menu.single()
    else {
        return;
    };

    let Ok(window) = q_windows.single() else {
        return;
    };
    let Ok((cam, cam_trf)) = q_camera.single() else {
        return;
    };

    let Some(pos_pantalla) = window.cursor_position()
    else {
        return;
    };
    let Ok(pos_mundo) = cam.viewport_to_world_2d(
        cam_trf,
        pos_pantalla,
    ) else {
        return;
    };

    let pos_cam = cam_trf.translation().truncate();

    let mut accion_bajo_cursor = None;
    let mitad_ancho = 65.0;
    let mitad_alto = 16.0;

    for (btn_menu, mut sprite) in q_botones_menu.iter_mut() {
        let pos_btn = btn_menu.centro_mundo;
        let dentro_x =
            (pos_mundo.x - pos_btn.x).abs() < mitad_ancho;
        let dentro_y =
            (pos_mundo.y - pos_btn.y).abs() < mitad_alto;

        if dentro_x && dentro_y {
            accion_bajo_cursor = Some(btn_menu.accion);
            sprite.color = Color::srgb(0.38, 0.48, 0.62);
        } else {
            sprite.color = Color::srgb(0.24, 0.28, 0.36);
        }
    }

    if let Some(AccionMenu::AbrirCategoria(cat)) =
        accion_bajo_cursor
    {
        let mut ya_abierto = false;
        for (ent_sub, sub) in q_submenu.iter() {
            if sub.categoria == cat {
                ya_abierto = true;
            } else {
                commands.entity(ent_sub).despawn();
            }
        }

        if !ya_abierto {
            let pos_base = trf_menu.translation.truncate();
            abrir_submenu(&mut commands, pos_base, cat);
        }
    }

    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    // ==========================================
    // Bloque 3: Acciones de Creación en el Menú Contextual
    // ==========================================
    if let Some(accion) = accion_bajo_cursor {
        match accion {
            AccionMenu::AbrirCategoria(cat) => {
                for (ent_sub, sub) in q_submenu.iter() {
                    if sub.categoria != cat {
                        commands.entity(ent_sub).despawn();
                    }
                }
                let pos_base =
                    trf_menu.translation.truncate();
                abrir_submenu(&mut commands, pos_base, cat);
                return;
            }
            AccionMenu::CrearConectorBus(num_hilos) => {
                let (ent_bus, _, _) =
                    crate::crear_conector_bus(
                        &mut commands,
                        pos_mundo,
                        DatosConectorBus {
                            num_hilos,
                            rotacion: 0,
                            modo: ModoDireccionBus::HaciaBus,
                        },
                        &config,
                    );
                commands
                    .entity(ent_bus)
                    .insert(Arrastrando {
                        offset: Vec2::ZERO,
                    });
            }
            AccionMenu::CrearSondaDebug => {
                crate::crear_sonda_debug(
                    &mut commands,
                    meshes,
                    materials,
                    menu.pos_creacion,
                    &config,
                );
            }
            AccionMenu::CrearAnalizadorGrafico => {
                crate::analizador::crear_elemento_ag(
                    &mut commands,
                    menu.pos_creacion,
                    &config,
                    &mut estado_ag,
                    q_ags,
                );
            }
            AccionMenu::CrearNodo(tipo) => {
                let paso = if matches!(
                    tipo,
                    TipoPuerta::Interruptor
                        | TipoPuerta::Led
                        | TipoPuerta::ConectorBus
                ) {
                    config.paso_snap_io
                } else {
                    config.paso_snap_puerta
                };

                let pos_snap = Vec2::new(
                    (menu.pos_creacion.x / paso).round()
                        * paso,
                    (menu.pos_creacion.y / paso).round()
                        * paso,
                );

                match tipo {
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
                            &mut commands,
                            meshes,
                            materials,
                            pos_snap,
                            tipo,
                            &config,
                        );
                    }
                    TipoPuerta::Interruptor => {
                        crear_interruptor(
                            &mut commands,
                            meshes,
                            materials,
                            pos_snap,
                            false,
                            "",
                            &config,
                        );
                    }
                    TipoPuerta::Led => {
                        crear_led(
                            &mut commands,
                            meshes,
                            materials,
                            pos_snap,
                            "",
                            &config,
                        );
                    }
                    TipoPuerta::Reloj => {
                        crear_reloj(
                            &mut commands,
                            meshes,
                            materials,
                            pos_snap,
                            1,
                            &config,
                        );
                    }
                    TipoPuerta::Display4Bits => {
                        crear_display(
                            &mut commands,
                            pos_snap,
                            true,
                            &config,
                        );
                    }
                    TipoPuerta::Display7Seg => {
                        crear_display(
                            &mut commands,
                            pos_snap,
                            false,
                            &config,
                        );
                    }
                    TipoPuerta::ConectorBus => {
                        crate::crear_conector_bus(
                            &mut commands,
                            pos_snap,
                            DatosConectorBus {
                                num_hilos: 8,
                                rotacion: 0,
                                modo:
                                ModoDireccionBus::HaciaBus,
                            },
                            &config,
                        );
                    }
                    TipoPuerta::Chip => {}
                }
            }
            // ==========================================
            // Bloque 4: Acciones de Archivo, Beh y Limpieza
            // ==========================================
            AccionMenu::AlternarBarrasChip => {
                if q_barras.is_empty() {
                    crear_barras_chip(&mut commands, &config);
                } else {
                    for ent_b in q_barras.iter() {
                        commands.entity(ent_b).despawn();
                    }
                }
            }
            AccionMenu::GuardarChip => {
                abrir_dialogo_archivo(
                    &mut commands,
                    pos_cam,
                    true,
                );
            }
            AccionMenu::GuardarCircuito => {
                abrir_dialogo_archivo(
                    &mut commands,
                    pos_cam,
                    false,
                );
            }
            AccionMenu::CargarCircuito => {
                abrir_selector_carga(&mut commands, pos_cam);
            }
            AccionMenu::NuevoBeh => {
                if let Some(ref mut modal) = modal_beh {
                    nuevo_editor_conductual(modal);
                }
            }
            AccionMenu::CargarBeh => {
                if let Some(ref mut modal) = modal_beh {
                    abrir_selector_beh(
                        modal,
                        Path::new(CARPETA_BEH),
                    );
                }
            }
            AccionMenu::GuardarBeh => {
                if let Some(ref mut modal) = modal_beh {
                    abrir_guardar_beh(modal);
                }
            }
            AccionMenu::EditarBeh => {
                if let Some(ref mut modal) = modal_beh {
                    if modal.chip_activo.is_some() {
                        modal.modo = ModoModalBeh::Editar;
                        modal.mensaje_estado.clear();
                        modal.es_error = false;
                        modal.visible = true;
                    } else {
                        abrir_selector_beh(
                            modal,
                            Path::new(CARPETA_BEH),
                        );
                    }
                }
            }
            AccionMenu::LimpiarTodo => {
                crate::analizador::limpiar_analizador_grafico(
                    &mut commands,
                    &mut estado_ag,
                    q_nodos_ag,
                    q_raiz_ag,
                    q_modales_ag,
                );
                for ent_n in q_nodos.iter() {
                    commands.entity(ent_n).despawn();
                }
                for ent_s in q_sondas_debug.iter() {
                    commands.entity(ent_s).despawn();
                }
                for (ent_ag, _) in q_ags.iter() {
                    commands.entity(ent_ag).despawn();
                }
                for ent_c in q_cables.iter() {
                    commands.entity(ent_c).despawn();
                }
                for ent_cb in q_cables_bus.iter() {
                    commands.entity(ent_cb).despawn();
                }
                for ent_b in q_barras.iter() {
                    commands.entity(ent_b).despawn();
                }
            }
        }
    }

    commands.entity(ent_menu).despawn();
    for (ent_sub, _) in q_submenu.iter() {
        commands.entity(ent_sub).despawn();
    }
}

// ==========================================
// Bloque 5: Constructor del Menú Contextual Principal
// ==========================================
pub fn abrir_menu_contextual(
    commands: &mut Commands,
    pos_mundo: Vec2,
) {
    let items_principales: [(&str, AccionMenu); 10] = [
        (
            "Puertas     >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Puertas),
        ),
        (
            "Entradas    >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Entradas),
        ),
        (
            "Salidas     >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Salidas),
        ),
        (
            "Bus         >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Bus),
        ),
        (
            "Chip        >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Chip),
        ),
        (
            "Archivo     >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Archivo),
        ),
        (
            "Beh         >>",
            AccionMenu::AbrirCategoria(CategoriaMenu::Beh),
        ),
        ("Debug", AccionMenu::CrearSondaDebug),
        (
            "Analizador AG",
            AccionMenu::CrearAnalizadorGrafico,
        ),
        ("Limpiar Todo", AccionMenu::LimpiarTodo),
    ];

    let ancho_boton = 130.0;
    let alto_boton = 32.0;
    let separacion = 36.0;
    let num_items = items_principales.len() as f32;
    let total_alto = num_items * separacion + 12.0;

    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.14, 0.16, 0.22),
                custom_size: Some(Vec2::new(
                    ancho_boton + 16.0,
                    total_alto,
                )),
                ..default()
            },
            Transform::from_xyz(
                pos_mundo.x,
                pos_mundo.y,
                10.0,
            ),
            MenuContextual {
                pos_creacion: pos_mundo,
            },
        ))
        .with_children(|padre| {
            let inicio_y =
                ((num_items - 1.0) * separacion) / 2.0;

            for (i, (etiqueta, accion)) in
                items_principales.iter().enumerate()
            {
                let offset_y =
                    inicio_y - (i as f32 * separacion);
                let centro_btn = Vec2::new(
                    pos_mundo.x,
                    pos_mundo.y + offset_y,
                );

                padre
                    .spawn((
                        Sprite {
                            color: Color::srgb(
                                0.24, 0.28, 0.36,
                            ),
                            custom_size: Some(Vec2::new(
                                ancho_boton,
                                alto_boton,
                            )),
                            ..default()
                        },
                        Transform::from_xyz(
                            0.0, offset_y, 0.1,
                        ),
                        BotonMenu {
                            accion: *accion,
                            centro_mundo: centro_btn,
                        },
                    ))
                    .with_children(|boton| {
                        boton.spawn((
                            Text2d::new(*etiqueta),
                            TextFont {
                                font_size:
                                bevy::text::FontSize::Px(
                                    14.0,
                                ),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Transform::from_xyz(0.0, 0.0, 0.2),
                        ));
                    });
            }
        });
}

// ==========================================
// Bloque 6: Constructor de Submenús Contextuales
// ==========================================
fn abrir_submenu(
    commands: &mut Commands,
    pos_menu_principal: Vec2,
    categoria: CategoriaMenu,
) {
    let opciones: Vec<(&str, AccionMenu)> = match categoria {
        CategoriaMenu::Puertas => vec![
            (
                "Puerta AND",
                AccionMenu::CrearNodo(TipoPuerta::And),
            ),
            (
                "Puerta AND3",
                AccionMenu::CrearNodo(TipoPuerta::And3),
            ),
            (
                "Puerta AND4",
                AccionMenu::CrearNodo(TipoPuerta::And4),
            ),
            (
                "Puerta OR",
                AccionMenu::CrearNodo(TipoPuerta::Or),
            ),
            (
                "Puerta OR3",
                AccionMenu::CrearNodo(TipoPuerta::Or3),
            ),
            (
                "Puerta OR4",
                AccionMenu::CrearNodo(TipoPuerta::Or4),
            ),
            (
                "Puerta NOT",
                AccionMenu::CrearNodo(TipoPuerta::Not),
            ),
            (
                "Puerta NAND",
                AccionMenu::CrearNodo(TipoPuerta::Nand),
            ),
            (
                "Puerta NOR",
                AccionMenu::CrearNodo(TipoPuerta::Nor),
            ),
            (
                "Puerta XOR",
                AccionMenu::CrearNodo(TipoPuerta::Xor),
            ),
            (
                "Puerta XNOR",
                AccionMenu::CrearNodo(TipoPuerta::Xnor),
            ),
            (
                "Buffer TriState",
                AccionMenu::CrearNodo(TipoPuerta::TriState),
            ),
        ],
        CategoriaMenu::Entradas => vec![
            (
                "Interruptor",
                AccionMenu::CrearNodo(TipoPuerta::Interruptor),
            ),
            (
                "Reloj (CLK)",
                AccionMenu::CrearNodo(TipoPuerta::Reloj),
            ),
        ],
        CategoriaMenu::Salidas => vec![
            (
                "LED Simple",
                AccionMenu::CrearNodo(TipoPuerta::Led),
            ),
            (
                "Display 4-Bit",
                AccionMenu::CrearNodo(
                    TipoPuerta::Display4Bits,
                ),
            ),
            (
                "Display 7-Seg",
                AccionMenu::CrearNodo(TipoPuerta::Display7Seg),
            ),
        ],
        CategoriaMenu::Bus => vec![
            (
                "Conector Bus 4",
                AccionMenu::CrearConectorBus(4),
            ),
            (
                "Conector Bus 8",
                AccionMenu::CrearConectorBus(8),
            ),
        ],
        CategoriaMenu::Chip => vec![
            ("Barras I/O", AccionMenu::AlternarBarrasChip),
            ("Guardar .chp", AccionMenu::GuardarChip),
        ],
        CategoriaMenu::Archivo => vec![
            ("Guardar .cir", AccionMenu::GuardarCircuito),
            ("Cargar .cir", AccionMenu::CargarCircuito),
        ],
        CategoriaMenu::Beh => vec![
            ("Nuevo .beh", AccionMenu::NuevoBeh),
            ("Cargar .beh", AccionMenu::CargarBeh),
            ("Guardar .beh", AccionMenu::GuardarBeh),
            ("Editar .beh", AccionMenu::EditarBeh),
        ],
    };

    let ancho_boton = 130.0;
    let alto_boton = 30.0;
    let separacion = 34.0;
    let num_items = opciones.len() as f32;
    let total_alto = num_items * separacion + 12.0;

    let pos_sub = Vec2::new(
        pos_menu_principal.x + 150.0,
        pos_menu_principal.y,
    );

    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.14, 0.16, 0.22),
                custom_size: Some(Vec2::new(
                    ancho_boton + 16.0,
                    total_alto,
                )),
                ..default()
            },
            Transform::from_xyz(pos_sub.x, pos_sub.y, 11.0),
            SubMenuContextual { categoria },
        ))
        .with_children(|padre| {
            let inicio_y =
                ((num_items - 1.0) * separacion) / 2.0;

            for (i, (etiqueta, accion)) in
                opciones.iter().enumerate()
            {
                let offset_y =
                    inicio_y - (i as f32 * separacion);
                let centro_btn = Vec2::new(
                    pos_sub.x,
                    pos_sub.y + offset_y,
                );

                padre
                    .spawn((
                        Sprite {
                            color: Color::srgb(
                                0.24, 0.28, 0.36,
                            ),
                            custom_size: Some(Vec2::new(
                                ancho_boton,
                                alto_boton,
                            )),
                            ..default()
                        },
                        Transform::from_xyz(
                            0.0, offset_y, 0.1,
                        ),
                        BotonMenu {
                            accion: *accion,
                            centro_mundo: centro_btn,
                        },
                    ))
                    .with_children(|boton| {
                        boton.spawn((
                            Text2d::new(*etiqueta),
                            TextFont {
                                font_size:
                                bevy::text::FontSize::Px(
                                    13.5,
                                ),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Transform::from_xyz(0.0, 0.0, 0.2),
                        ));
                    });
            }
        });
}

// ==========================================
// Bloque 7: Barra Inferior de Chips y Colores de Modo
// ==========================================
pub fn reconstruir_barra_inferior_chips(
    commands: &mut Commands,
    q_barra_previa: &Query<Entity, With<BarraInferiorChips>>,
    indice_inicio: usize,
) {
    reconstruir_barra_inferior_con_estado(
        commands,
        q_barra_previa,
        indice_inicio,
        1,
        false,
        ModoBarra::Emulacion,
    );
}

fn colores_boton_modo_barra(
    modo: ModoBarra,
    hover: bool,
) -> Color {
    match (modo, hover) {
        (ModoBarra::Emulacion, false) => {
            Color::srgb(0.16, 0.48, 0.26)
        }
        (ModoBarra::Emulacion, true) => {
            Color::srgb(0.22, 0.62, 0.34)
        }
        (ModoBarra::Edicion, false) => {
            Color::srgb(0.58, 0.42, 0.12)
        }
        (ModoBarra::Edicion, true) => {
            Color::srgb(0.75, 0.55, 0.16)
        }
        (ModoBarra::EdConect, false) => {
            Color::srgb(0.22, 0.38, 0.68)
        }
        (ModoBarra::EdConect, true) => {
            Color::srgb(0.32, 0.52, 0.86)
        }
    }
}

pub fn reconstruir_barra_inferior_con_estado(
    commands: &mut Commands,
    q_barra_previa: &Query<
        Entity,
        With<BarraInferiorChips>,
    >,
    _indice_inicio: usize,
    cantidad_copias: usize,
    modo_vhdl: bool,
    modo_barra: ModoBarra,
) {
    for ent in q_barra_previa.iter() {
        commands.entity(ent).despawn();
    }

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(20.0),
                height: Val::Px(42.0),
                padding: UiRect::axes(
                    Val::Px(10.0),
                    Val::Px(5.0),
                ),
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(
                Color::srgba(0.08, 0.10, 0.15, 0.94),
            ),
            BarraInferiorChips,
        ))
        .with_children(|barra| {
            let mut cursor_x = 30.0;

            let w_cant = 26.0;
            barra
                .spawn((
                    Node {
                        width: Val::Px(w_cant),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(
                        Color::srgb(0.22, 0.24, 0.32),
                    ),
                    BotonCantidadChips {
                        delta: -1,
                        x_min: cursor_x,
                        x_max: cursor_x + w_cant,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("-"),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                15.0,
                            ),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            cursor_x += w_cant + 8.0;

            let w_num = 28.0;
            barra
                .spawn((
                    Node {
                        width: Val::Px(w_num),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(
                        Color::srgb(0.12, 0.14, 0.20),
                    ),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(format!(
                            "{}x",
                            cantidad_copias
                        )),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                12.5,
                            ),
                            ..default()
                        },
                        TextColor(
                            Color::srgb(0.95, 0.85, 0.45),
                        ),
                    ));
                });
            cursor_x += w_num + 8.0;

            barra
                .spawn((
                    Node {
                        width: Val::Px(w_cant),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(
                        Color::srgb(0.22, 0.24, 0.32),
                    ),
                    BotonCantidadChips {
                        delta: 1,
                        x_min: cursor_x,
                        x_max: cursor_x + w_cant,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("+"),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                15.0,
                            ),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            cursor_x += w_cant + 8.0;

            let w_chips = 92.0;
            let col_chips = if modo_vhdl {
                Color::srgb(0.65, 0.36, 0.12)
            } else {
                Color::srgb(0.20, 0.34, 0.50)
            };
            barra
                .spawn((
                    Node {
                        width: Val::Px(w_chips),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(col_chips),
                    BotonAbrirSelectorChips {
                        x_min: cursor_x,
                        x_max: cursor_x + w_chips,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("CHIPS..."),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                12.5,
                            ),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            cursor_x += w_chips + 8.0;

            let w_vhdl = 56.0;
            let col_vhdl = if modo_vhdl {
                Color::srgb(0.80, 0.45, 0.12)
            } else {
                Color::srgb(0.18, 0.26, 0.36)
            };
            barra
                .spawn((
                    Node {
                        width: Val::Px(w_vhdl),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(col_vhdl),
                    BotonModoVhdl {
                        x_min: cursor_x,
                        x_max: cursor_x + w_vhdl,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("VHDL"),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                12.5,
                            ),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
            cursor_x += w_vhdl + 8.0;

            let w_emu = 96.0;
            let texto_emu = modo_barra.texto();
            let col_emu =
                colores_boton_modo_barra(modo_barra, false);
            barra
                .spawn((
                    Node {
                        width: Val::Px(w_emu),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(col_emu),
                    BotonModoEmulacion {
                        x_min: cursor_x,
                        x_max: cursor_x + w_emu,
                    },
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(texto_emu),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                12.0,
                            ),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

// ==========================================
// Bloque 8: Selector de Chips y Barra de Inspección
// ==========================================
pub fn abrir_selector_chips(
    commands: &mut Commands,
    _pos_camara: Vec2,
    modo_vhdl: bool,
) {
    let archivos =
        listar_archivos_por_ext("chips", "chp");

    let titulo = if modo_vhdl {
        "EXPORTAR CHIP A VHDL (chips/) - [Esc] Cerrar"
    } else {
        "INSERTAR CHIP DE 'chips/' (.chp) - [Esc] Cerrar"
    };

    let col_base = if modo_vhdl {
        Color::srgb(0.55, 0.30, 0.12)
    } else {
        Color::srgb(0.20, 0.34, 0.50)
    };

    let cols = 4usize;
    let w_btn = 145.0;
    let h_btn = 30.0;
    let gap = 8.0;
    let x_grid_izq = 80.0 + 16.0;
    let y_grid_sup = 70.0 + 16.0 + 24.0 + 12.0;

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(70.0),
                left: Val::Px(80.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.0),
                padding: UiRect::all(Val::Px(16.0)),
                ..default()
            },
            BackgroundColor(
                Color::srgba(0.08, 0.10, 0.15, 0.96),
            ),
            SelectorChips,
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    height: Val::Px(24.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|cab| {
                    cab.spawn((
                        Text::new(titulo),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(
                                14.0,
                            ),
                            ..default()
                        },
                        TextColor(Color::srgb(
                            0.95, 0.85, 0.45,
                        )),
                    ));
                });

            if archivos.is_empty() {
                panel.spawn((
                    Text::new(
                        "No hay chips (.chp) en 'chips/'",
                    ),
                    TextFont {
                        font_size:
                        bevy::text::FontSize::Px(
                            13.0,
                        ),
                        ..default()
                    },
                    TextColor(
                        Color::srgb(0.75, 0.50, 0.50),
                    ),
                ));
            } else {
                panel
                    .spawn(Node {
                        flex_direction:
                        FlexDirection::Column,
                        row_gap: Val::Px(gap),
                        ..default()
                    })
                    .with_children(|rejilla| {
                        for (fila, trozo) in
                            archivos.chunks(cols).enumerate()
                        {
                            rejilla
                                .spawn(Node {
                                    flex_direction:
                                    FlexDirection::Row,
                                    column_gap: Val::Px(gap),
                                    ..default()
                                })
                                .with_children(|f_ui| {
                                    for (col, ruta) in
                                        trozo.iter().enumerate()
                                    {
                                        let nombre =
                                            Path::new(ruta)
                                                .file_stem()
                                                .and_then(|s| {
                                                    s.to_str()
                                                })
                                                .unwrap_or(
                                                    "CHIP",
                                                )
                                                .to_uppercase();

                                        let cx = x_grid_izq
                                            + col as f32
                                            * (w_btn + gap)
                                            + w_btn / 2.0;
                                        let cy = y_grid_sup
                                            + fila as f32
                                            * (h_btn + gap)
                                            + h_btn / 2.0;

                                        f_ui.spawn((
                                            Node {
                                                width: Val::Px(
                                                    w_btn,
                                                ),
                                                height: Val::Px(
                                                    h_btn,
                                                ),
                                                justify_content:
                                                JustifyContent::Center,
                                                align_items:
                                                AlignItems::Center,
                                                ..default()
                                            },
                                            BackgroundColor(
                                                col_base,
                                            ),
                                            BotonElegirChipModal {
                                                archivo_chp:
                                                ruta.clone(),
                                                centro_mundo:
                                                Vec2::new(
                                                    cx, cy,
                                                ),
                                            },
                                        ))
                                            .with_children(|btn| {
                                                btn.spawn((
                                                    Text::new(
                                                        nombre,
                                                    ),
                                                    TextFont {
                                                        font_size:
                                                        bevy::text::FontSize::Px(
                                                            12.5,
                                                        ),
                                                        ..default()
                                                    },
                                                    TextColor(
                                                        Color::WHITE,
                                                    ),
                                                ));
                                            });
                                    }
                                });
                        }
                    });
            }
        });
}

pub fn reconstruir_barra_superior_inspeccion(
    commands: &mut Commands,
    q_barra_sup: &Query<
        Entity,
        With<BarraSuperiorInspeccion>,
    >,
    pila: &PilaInspeccion,
) {
    for ent in q_barra_sup.iter() {
        commands.entity(ent).despawn();
    }

    if pila.niveles.is_empty() {
        return;
    }

    let ruta_actual: Vec<String> = pila
        .niveles
        .iter()
        .map(|(arch, _)| {
            Path::new(arch)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or(arch.as_str())
                .to_uppercase()
        })
        .collect();

    let texto_ruta = format!(
        "INSPECCIONANDO: {}   \
        (Usa [Ctrl+Z] para deshacer cambios)",
        ruta_actual.join(" > ")
    );

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(20.0),
                height: Val::Px(42.0),
                padding: UiRect::axes(
                    Val::Px(12.0),
                    Val::Px(6.0),
                ),
                column_gap: Val::Px(16.0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(
                Color::srgba(0.12, 0.14, 0.20, 0.95),
            ),
            BarraSuperiorInspeccion,
        ))
        .with_children(|barra| {
            barra
                .spawn((
                    Node {
                        width: Val::Px(160.0),
                        height: Val::Px(30.0),
                        justify_content:
                        JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(
                        Color::srgb(0.65, 0.25, 0.25),
                    ),
                    BotonVolverInspeccion,
                ))
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("<< VOLVER AL CIRCUITO"),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(12.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            barra.spawn((
                Text::new(texto_ruta),
                TextFont {
                    font_size: bevy::text::FontSize::Px(13.5),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.85, 0.45)),
            ));
        });
}

fn avanzar_modo_barra_ui(
    commands: &mut Commands,
    q_barra_inf: &Query<Entity, With<BarraInferiorChips>>,
    scroll_barra: &DesplazamientoBarraChips,
    emulacion: &mut ModoEmulacion,
    next_modo_app: &mut ResMut<NextState<ModoApp>>,
) {
    let sig = emulacion.modo_barra.siguiente();
    emulacion.modo_barra = sig;
    emulacion.activa = sig == ModoBarra::Emulacion;
    if sig == ModoBarra::EdConect {
        next_modo_app.set(ModoApp::ReposicionConexiones);
    } else {
        next_modo_app.set(ModoApp::Edicion);
    }
    reconstruir_barra_inferior_con_estado(
        commands,
        q_barra_inf,
        scroll_barra.indice_inicio,
        scroll_barra.cantidad_copias,
        scroll_barra.modo_vhdl,
        sig,
    );
}

// ==========================================
// Bloque 9: Selector Modal de Chips en Barras UI
// ==========================================
pub fn gestionar_clic_barras_ui(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    q_barra_inf: Query<Entity, With<BarraInferiorChips>>,
    q_selector_chips: Query<Entity, With<SelectorChips>>,
    mut scroll_barra: ResMut<DesplazamientoBarraChips>,
    mut emulacion: ResMut<ModoEmulacion>,
    mut next_modo_app: ResMut<NextState<ModoApp>>,
    q_botones_ui: (
        Query<
            (&BotonAbrirSelectorChips, &mut BackgroundColor),
            (
                Without<BotonVolverInspeccion>,
                Without<BotonCantidadChips>,
                Without<BotonModoVhdl>,
                Without<BotonModoEmulacion>,
                Without<BotonElegirChipModal>,
            ),
        >,
        Query<
            &mut BackgroundColor,
            (
                With<BotonVolverInspeccion>,
                Without<BotonAbrirSelectorChips>,
                Without<BotonCantidadChips>,
                Without<BotonModoVhdl>,
                Without<BotonModoEmulacion>,
                Without<BotonElegirChipModal>,
            ),
        >,
        Query<
            (&BotonCantidadChips, &mut BackgroundColor),
            (
                Without<BotonAbrirSelectorChips>,
                Without<BotonVolverInspeccion>,
                Without<BotonModoVhdl>,
                Without<BotonModoEmulacion>,
                Without<BotonElegirChipModal>,
            ),
        >,
        Query<
            (&BotonModoVhdl, &mut BackgroundColor),
            (
                Without<BotonAbrirSelectorChips>,
                Without<BotonVolverInspeccion>,
                Without<BotonCantidadChips>,
                Without<BotonModoEmulacion>,
                Without<BotonElegirChipModal>,
            ),
        >,
        Query<
            (&BotonModoEmulacion, &mut BackgroundColor),
            (
                Without<BotonAbrirSelectorChips>,
                Without<BotonVolverInspeccion>,
                Without<BotonCantidadChips>,
                Without<BotonModoVhdl>,
                Without<BotonElegirChipModal>,
            ),
        >,
        Query<
            (&BotonElegirChipModal, &mut BackgroundColor),
            (
                Without<BotonAbrirSelectorChips>,
                Without<BotonVolverInspeccion>,
                Without<BotonCantidadChips>,
                Without<BotonModoVhdl>,
                Without<BotonModoEmulacion>,
            ),
        >,
    ),
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    let Ok(window) = q_windows.single() else {
        return;
    };
    let Ok((_, cam_trf)) = q_camera.single() else {
        return;
    };
    let centro_cam = cam_trf.translation().truncate();

    let (
        mut q_boton_chips,
        mut q_boton_volver,
        mut q_botones_cant,
        mut q_boton_vhdl,
        mut q_boton_emu,
        mut q_botones_modal,
    ) = q_botones_ui;

    if keys.just_pressed(KeyCode::Tab) {
        avanzar_modo_barra_ui(
            &mut commands,
            &q_barra_inf,
            &scroll_barra,
            &mut emulacion,
            &mut next_modo_app,
        );
        return;
    }

    let Some(pos_cursor) = window.cursor_position()
    else {
        return;
    };

    if let Ok(ent_sel) = q_selector_chips.single() {
        if keys.just_pressed(KeyCode::Escape) {
            commands.entity(ent_sel).despawn();
            return;
        }

        let mut elegido = None;
        for (btn, mut color) in q_botones_modal.iter_mut() {
            let dentro_x =
                (pos_cursor.x - btn.centro_mundo.x).abs()
                    <= 72.5;
            let dentro_y =
                (pos_cursor.y - btn.centro_mundo.y).abs()
                    <= 15.0;

            if dentro_x && dentro_y {
                *color = if scroll_barra.modo_vhdl {
                    BackgroundColor(
                        Color::srgb(0.85, 0.50, 0.18),
                    )
                } else {
                    BackgroundColor(
                        Color::srgb(0.35, 0.48, 0.65),
                    )
                };
                if buttons.just_pressed(MouseButton::Left) {
                    elegido = Some(btn.archivo_chp.clone());
                }
            } else {
                *color = if scroll_barra.modo_vhdl {
                    BackgroundColor(
                        Color::srgb(0.55, 0.30, 0.12),
                    )
                } else {
                    BackgroundColor(
                        Color::srgb(0.20, 0.34, 0.50),
                    )
                };
            }
        }

        if buttons.just_pressed(MouseButton::Left) {
            if let Some(ruta_chp) = elegido {
                if scroll_barra.modo_vhdl {
                    println!(
                        "Exportando VHDL: {}",
                        ruta_chp
                    );
                    match exportar_chip_a_vhdl(Path::new(
                        &ruta_chp,
                    )) {
                        Ok(fich) => {
                            println!(
                                "VHDL generado: {}",
                                fich
                            );
                        }
                        Err(err) => {
                            println!(
                                "Error exportando VHDL: {}",
                                err
                            );
                        }
                    }
                } else if let Some(datos) =
                    leer_datos_chip_desde_chp(&ruta_chp)
                {
                    let shift =
                        keys.pressed(KeyCode::ShiftLeft)
                            || keys
                            .pressed(KeyCode::ShiftRight);
                    let ctrl =
                        keys.pressed(KeyCode::ControlLeft)
                            || keys.pressed(
                            KeyCode::ControlRight,
                        );
                    let cantidad = if shift {
                        4
                    } else if ctrl {
                        2
                    } else {
                        scroll_barra.cantidad_copias
                    };

                    let paso = config.paso_snap_puerta;
                    let max_pines = datos
                        .pines_entrada
                        .len()
                        .max(datos.pines_salida.len())
                        .max(1);
                    let alto_est = (max_pines as f32
                        * config.sep_pines_chip
                        + 36.0)
                        .max(100.0);
                    let sep_vertical =
                        (alto_est / paso).ceil() * paso;

                    for i in 0..cantidad {
                        let offset_y =
                            -(i as f32 * sep_vertical);
                        let pos_inicial = Vec2::new(
                            centro_cam.x,
                            centro_cam.y + offset_y,
                        );
                        let (ent_chip, _, _) =
                            crear_chip_personalizado(
                                &mut commands,
                                pos_inicial,
                                datos.clone(),
                                &config,
                            );
                        commands
                            .entity(ent_chip)
                            .insert(Arrastrando {
                                offset: Vec2::new(
                                    0.0, offset_y,
                                ),
                            });
                    }
                }
            }
            commands.entity(ent_sel).despawn();
        }
        return;
    }

    // ==========================================
    // Bloque 10: Botones Volver, Cantidad, VHDL, Modo y Chips
    // ==========================================
    for mut color_volver in q_boton_volver.iter_mut() {
        let en_y_sup =
            pos_cursor.y >= 10.0 && pos_cursor.y <= 54.0;
        let en_x_sup =
            pos_cursor.x >= 30.0 && pos_cursor.x <= 190.0;

        if en_y_sup && en_x_sup {
            if buttons.just_pressed(MouseButton::Left) {
                *color_volver = BackgroundColor(
                    Color::srgb(0.85, 0.40, 0.20),
                );
                commands.spawn(PeticionSalirChip);
                return;
            } else {
                *color_volver = BackgroundColor(
                    Color::srgb(0.80, 0.32, 0.32),
                );
            }
        } else {
            *color_volver = BackgroundColor(
                Color::srgb(0.65, 0.25, 0.25),
            );
        }
    }

    let alto_ventana = window.height();
    let dentro_franja_y =
        pos_cursor.y >= (alto_ventana - 52.0)
            && pos_cursor.y <= (alto_ventana - 10.0);

    let mut cambio_cant = None;
    for (btn_c, mut color_c) in q_botones_cant.iter_mut() {
        let dentro_x = pos_cursor.x >= btn_c.x_min
            && pos_cursor.x <= btn_c.x_max;
        if dentro_franja_y && dentro_x {
            if buttons.just_pressed(MouseButton::Left) {
                cambio_cant = Some(btn_c.delta);
            }
            *color_c = BackgroundColor(
                Color::srgb(0.32, 0.38, 0.50),
            );
        } else {
            *color_c = BackgroundColor(
                Color::srgb(0.22, 0.24, 0.32),
            );
        }
    }

    if let Some(delta) = cambio_cant {
        let nueva = (scroll_barra.cantidad_copias as isize
            + delta)
            .clamp(1, 8) as usize;
        scroll_barra.cantidad_copias = nueva;
        reconstruir_barra_inferior_con_estado(
            &mut commands,
            &q_barra_inf,
            scroll_barra.indice_inicio,
            scroll_barra.cantidad_copias,
            scroll_barra.modo_vhdl,
            emulacion.modo_barra,
        );
        return;
    }

    let mut toggle_vhdl = false;
    for (btn_v, mut color_v) in q_boton_vhdl.iter_mut() {
        let dentro_x = pos_cursor.x >= btn_v.x_min
            && pos_cursor.x <= btn_v.x_max;
        if dentro_franja_y && dentro_x {
            if buttons.just_pressed(MouseButton::Left) {
                toggle_vhdl = true;
            }
            *color_v = BackgroundColor(
                Color::srgb(0.92, 0.55, 0.18),
            );
        } else if scroll_barra.modo_vhdl {
            *color_v = BackgroundColor(
                Color::srgb(0.80, 0.45, 0.12),
            );
        } else {
            *color_v = BackgroundColor(
                Color::srgb(0.18, 0.26, 0.36),
            );
        }
    }

    if toggle_vhdl {
        scroll_barra.modo_vhdl = !scroll_barra.modo_vhdl;
        reconstruir_barra_inferior_con_estado(
            &mut commands,
            &q_barra_inf,
            scroll_barra.indice_inicio,
            scroll_barra.cantidad_copias,
            scroll_barra.modo_vhdl,
            emulacion.modo_barra,
        );
        return;
    }

    let modo_actual = emulacion.modo_barra;
    let mut toggle_emu = false;
    for (btn_e, mut color_e) in q_boton_emu.iter_mut() {
        let dentro_x = pos_cursor.x >= btn_e.x_min
            && pos_cursor.x <= btn_e.x_max;
        if dentro_franja_y && dentro_x {
            if buttons.just_pressed(MouseButton::Left) {
                toggle_emu = true;
            }
            *color_e = BackgroundColor(
                colores_boton_modo_barra(
                    modo_actual,
                    true,
                ),
            );
        } else {
            *color_e = BackgroundColor(
                colores_boton_modo_barra(
                    modo_actual,
                    false,
                ),
            );
        }
    }

    if toggle_emu {
        avanzar_modo_barra_ui(
            &mut commands,
            &q_barra_inf,
            &scroll_barra,
            &mut emulacion,
            &mut next_modo_app,
        );
        return;
    }

    for (btn_ch, mut color_ch) in q_boton_chips.iter_mut() {
        let dentro_x = pos_cursor.x >= btn_ch.x_min
            && pos_cursor.x <= btn_ch.x_max;
        if dentro_franja_y && dentro_x {
            if buttons.just_pressed(MouseButton::Left) {
                abrir_selector_chips(
                    &mut commands,
                    centro_cam,
                    scroll_barra.modo_vhdl,
                );
                return;
            }
            *color_ch = if scroll_barra.modo_vhdl {
                BackgroundColor(
                    Color::srgb(0.82, 0.48, 0.18),
                )
            } else {
                BackgroundColor(
                    Color::srgb(0.28, 0.46, 0.68),
                )
            };
        } else if scroll_barra.modo_vhdl {
            *color_ch = BackgroundColor(
                Color::srgb(0.65, 0.36, 0.12),
            );
        } else {
            *color_ch = BackgroundColor(
                Color::srgb(0.20, 0.34, 0.50),
            );
        }
    }
}