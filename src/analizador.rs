// ==========================================
// Fichero: src/analizador.rs
// Bloque 1: Importaciones, Constantes y Colores
// ==========================================
use std::collections::VecDeque;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::window::WindowCloseRequested;
use bevy::window::WindowRef;
use bevy::window::WindowResolution;
use crate::componentes::*;
use crate::configuracion::ConfigApp;

pub const MAX_CANALES_AG: usize = 8;
const MAX_MUESTRAS_AG: usize = 360;
const PASO_TIEMPO_AG: f32 = 0.04;

pub const COLORES_CANALES_AG: [Color; MAX_CANALES_AG] = [
    Color::srgb(0.95, 0.25, 0.25),
    Color::srgb(0.20, 0.85, 0.35),
    Color::srgb(0.25, 0.65, 1.00),
    Color::srgb(0.98, 0.82, 0.15),
    Color::srgb(0.95, 0.45, 0.10),
    Color::srgb(0.80, 0.35, 0.95),
    Color::srgb(0.15, 0.90, 0.88),
    Color::srgb(0.95, 0.95, 0.95),
];

// ==========================================
// Bloque 2: Componentes y Recurso de Estado AG
// ==========================================
#[derive(Component, Clone, Copy)]
pub struct NodoAg {
    pub canal: usize,
}

#[derive(Component)]
pub struct ConectorAg {
    pub indice_lado: usize,
}

#[derive(Component)]
pub struct ConectorAgDeshabilitado;

#[derive(Component)]
pub struct VentanaAnalizadorGrafico;

#[derive(Component)]
pub struct CamaraAnalizadorGrafico;

#[derive(Component)]
pub struct RaizUiAnalizador;

#[derive(Component)]
pub struct BotonAgPausa;

#[derive(Component)]
pub struct TextoBotonAgPausa;

#[derive(Component)]
pub struct BotonAgLimpiar;

#[derive(Component)]
pub struct BotonAgCerrar;

#[derive(Component)]
pub struct LienzoOndaCanal {
    pub canal: usize,
}

#[derive(Component)]
pub struct TextoEstadoCanalAg {
    pub canal: usize,
}

#[derive(Component)]
pub struct ModalErrorLimiteAg;

#[derive(Component)]
pub struct BotonCerrarErrorLimiteAg;

#[derive(Resource)]
pub struct EstadoAnalizadorGrafico {
    pub ventana: Option<Entity>,
    pub camara: Option<Entity>,
    pub historial: [VecDeque<bool>; MAX_CANALES_AG],
    pub acumulador_tiempo: f32,
    pub pausado: bool,
    pub mostrar_error_limite: bool,
}

impl Default for EstadoAnalizadorGrafico {
    fn default() -> Self {
        Self {
            ventana: None,
            camara: None,
            historial: std::array::from_fn(|_| {
                VecDeque::with_capacity(MAX_MUESTRAS_AG)
            }),
            acumulador_tiempo: 0.0,
            pausado: false,
            mostrar_error_limite: false,
        }
    }
}

// ==========================================
// Bloque 3: Búsqueda de Canal y Apertura de Ventana AG
// ==========================================
pub fn buscar_canal_ag_libre(
    q_ags: &Query<(Entity, &NodoAg)>,
) -> Option<usize> {
    let mut usados = [false; MAX_CANALES_AG];
    for (_, ag) in q_ags.iter() {
        if ag.canal < MAX_CANALES_AG {
            usados[ag.canal] = true;
        }
    }
    usados.iter().position(|&ocupado| !ocupado)
}

pub fn asegurar_ventana_ag(
    commands: &mut Commands,
    estado_ag: &mut EstadoAnalizadorGrafico,
) -> Entity {
    if let Some(ent_win) = estado_ag.ventana {
        return ent_win;
    }

    let ent_win = commands
        .spawn((
            Window {
                title: "Analizador Gráfico (8 Canales)"
                    .to_string(),
                resolution: WindowResolution::new(860, 560),
                ..default()
            },
            VentanaAnalizadorGrafico,
        ))
        .id();

    let ent_cam = commands
        .spawn((
            Camera2d,
            Camera {
                clear_color: ClearColorConfig::Custom(
                    Color::srgb(0.08, 0.09, 0.11),
                ),
                ..default()
            },
            RenderTarget::Window(WindowRef::Entity(
                ent_win,
            )),
            CamaraAnalizadorGrafico,
        ))
        .id();

    estado_ag.ventana = Some(ent_win);
    estado_ag.camara = Some(ent_cam);

    construir_ui_ventana_ag(commands, ent_cam);
    ent_win
}

// ==========================================
// Bloque 4: Construcción de la UI de la Ventana AG
// ==========================================
fn construir_ui_ventana_ag(
    commands: &mut Commands,
    camara_ag: Entity,
) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(10.0)),
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.09, 0.11)),
            UiTargetCamera(camara_ag),
            RaizUiAnalizador,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(34.0),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        justify_content:
                        JustifyContent::SpaceBetween,
                        padding: UiRect::horizontal(
                            Val::Px(10.0),
                        ),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(
                        0.14, 0.15, 0.19,
                    )),
                    BorderColor::all(Color::srgb(
                        0.32, 0.35, 0.42,
                    )),
                ))
                .with_children(|barra| {
                    barra.spawn((
                        Text::new(
                            "ANALIZADOR GRÁFICO (8 CANALES)",
                        ),
                        TextFont {
                            font_size: bevy::text::FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    barra
                        .spawn(Node {
                            flex_direction:
                            FlexDirection::Row,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            btns.spawn((
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(10.0),
                                        Val::Px(4.0),
                                    ),
                                    border: UiRect::all(
                                        Val::Px(1.0),
                                    ),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(
                                    0.22, 0.32, 0.48,
                                )),
                                BorderColor::all(Color::srgb(
                                    0.45, 0.60, 0.85,
                                )),
                                BotonAgPausa,
                            ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Pausar"),
                                        TextFont {
                                            font_size: bevy::text::FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                        TextoBotonAgPausa,
                                    ));
                                });

                            btns.spawn((
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(10.0),
                                        Val::Px(4.0),
                                    ),
                                    border: UiRect::all(
                                        Val::Px(1.0),
                                    ),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(
                                    0.25, 0.26, 0.30,
                                )),
                                BorderColor::all(Color::srgb(
                                    0.48, 0.50, 0.55,
                                )),
                                BotonAgLimpiar,
                            ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Limpiar"),
                                        TextFont {
                                            font_size: bevy::text::FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });

                            btns.spawn((
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(10.0),
                                        Val::Px(4.0),
                                    ),
                                    border: UiRect::all(
                                        Val::Px(1.0),
                                    ),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(
                                    0.55, 0.18, 0.18,
                                )),
                                BorderColor::all(Color::srgb(
                                    0.85, 0.35, 0.35,
                                )),
                                BotonAgCerrar,
                            ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("Cerrar AG"),
                                        TextFont {
                                            font_size: bevy::text::FontSize::Px(13.0),
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                        });
                });

            for canal in 0..MAX_CANALES_AG {
                let col_canal = COLORES_CANALES_AG[canal];

                parent
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            flex_grow: 1.0,
                            flex_direction:
                            FlexDirection::Row,
                            align_items:
                            AlignItems::Center,
                            border: UiRect::all(Val::Px(1.0)),
                            padding: UiRect::horizontal(
                                Val::Px(6.0),
                            ),
                            column_gap: Val::Px(8.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(
                            0.11, 0.12, 0.15,
                        )),
                        BorderColor::all(Color::srgb(
                            0.22, 0.24, 0.29,
                        )),
                    ))
                    .with_children(|fila| {
                        fila.spawn(Node {
                            width: Val::Px(125.0),
                            height: Val::Percent(100.0),
                            flex_direction:
                            FlexDirection::Column,
                            justify_content:
                            JustifyContent::Center,
                            ..default()
                        })
                            .with_children(|info| {
                                info.spawn((
                                    Text::new(format!(
                                        "CH{}",
                                        canal
                                    )),
                                    TextFont {
                                        font_size: bevy::text::FontSize::Px(14.0),
                                        ..default()
                                    },
                                    TextColor(col_canal),
                                ));

                                info.spawn((
                                    Text::new("Libre"),
                                    TextFont {
                                        font_size: bevy::text::FontSize::Px(12.0),
                                        ..default()
                                    },
                                    TextColor(Color::srgb(
                                        0.45, 0.48, 0.52,
                                    )),
                                    TextoEstadoCanalAg { canal },
                                ));
                            });

                        fila.spawn((
                            Node {
                                flex_grow: 1.0,
                                height: Val::Percent(82.0),
                                border: UiRect::all(
                                    Val::Px(1.0),
                                ),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(
                                0.06, 0.07, 0.09,
                            )),
                            BorderColor::all(Color::srgb(
                                0.18, 0.20, 0.24,
                            )),
                            LienzoOndaCanal { canal },
                        ));
                    });
            }
        });
}

// ==========================================
// Bloque 5: Creación del Nodo AG en Lienzo
// ==========================================
pub fn crear_elemento_ag(
    commands: &mut Commands,
    pos: Vec2,
    config: &ConfigApp,
    estado_ag: &mut EstadoAnalizadorGrafico,
    q_ags: &Query<(Entity, &NodoAg)>,
) {
    let Some(canal) = buscar_canal_ag_libre(q_ags) else {
        estado_ag.mostrar_error_limite = true;
        return;
    };

    asegurar_ventana_ag(commands, estado_ag);

    let lado = 30.0;
    let mitad = lado * 0.5;
    let color_canal = COLORES_CANALES_AG[canal];

    commands
        .spawn((
            Sprite {
                color: color_canal,
                custom_size: Some(Vec2::splat(lado)),
                ..default()
            },
            Transform::from_xyz(pos.x, pos.y, 2.0),
            NodoLogico {
                tipo: TipoPuerta::Chip,
            },
            NodoAg { canal },
        ))
        .with_children(|parent| {
            parent.spawn((
                Sprite {
                    color: Color::srgb(0.10, 0.11, 0.14),
                    custom_size: Some(Vec2::splat(
                        lado - 6.0,
                    )),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 0.1),
            ));

            parent.spawn((
                Text2d::new(format!("{}", canal)),
                TextFont {
                    font_size: bevy::text::FontSize::Px(14.0),
                    ..default()
                },
                TextColor(color_canal),
                Transform::from_xyz(0.0, 0.0, 0.3),
            ));

            let offsets = [
                Vec2::new(-mitad, 0.0),
                Vec2::new(mitad, 0.0),
                Vec2::new(0.0, mitad),
                Vec2::new(0.0, -mitad),
            ];

            for (idx_lado, offset) in
                offsets.iter().enumerate()
            {
                parent
                    .spawn((
                        Sprite {
                            color: config.col_con_hueco,
                            custom_size: Some(
                                config.tam_conector,
                            ),
                            ..default()
                        },
                        Transform::from_xyz(
                            offset.x, offset.y, 0.5,
                        ),
                        TipoConector::Entrada,
                        PinEntrada(idx_lado),
                        ValorSeñal(false),
                        ConectorAg { indice_lado: idx_lado },
                    ))
                    .with_children(|con_p| {
                        con_p.spawn((
                            Sprite {
                                color: config.col_fondo,
                                custom_size: Some(
                                    config.tam_conector
                                        - Vec2::splat(4.0),
                                ),
                                ..default()
                            },
                            Transform::from_xyz(
                                0.0, 0.0, 0.05,
                            ),
                            CentroHueco,
                        ));
                    });
            }
        });
}

// ==========================================
// Bloque 6: Deshabilitación de Conectores AG Libres
// ==========================================
pub fn actualizar_conectores_ag(
    q_ags: Query<&Children, With<NodoAg>>,
    q_cables: Query<&Cable>,
    mut q_conectores: Query<
        (
            Entity,
            &mut Visibility,
            Option<&ConectorAgDeshabilitado>,
        ),
        With<ConectorAg>,
    >,
    mut commands: Commands,
) {
    for hijos in q_ags.iter() {
        let mut conector_conectado: Option<Entity> = None;
        let mut lista_conectores: Vec<Entity> =
            Vec::with_capacity(4);

        for hijo in hijos.iter() {
            if q_conectores.contains(hijo) {
                lista_conectores.push(hijo);
                if conector_conectado.is_none() {
                    let tiene_cable =
                        q_cables.iter().any(|c| {
                            c.origen == hijo
                                || c.destino == hijo
                        });
                    if tiene_cable {
                        conector_conectado = Some(hijo);
                    }
                }
            }
        }

        for ent_con in lista_conectores {
            let Ok((_, mut vis, opt_deshab)) =
                q_conectores.get_mut(ent_con)
            else {
                continue;
            };

            match conector_conectado {
                Some(ent_activo) if ent_activo != ent_con => {
                    *vis = Visibility::Hidden;
                    if opt_deshab.is_none() {
                        commands
                            .entity(ent_con)
                            .insert(ConectorAgDeshabilitado);
                    }
                }
                _ => {
                    *vis = Visibility::Inherited;
                    if opt_deshab.is_some() {
                        commands
                            .entity(ent_con)
                            .remove::<ConectorAgDeshabilitado>(
                            );
                    }
                }
            }
        }
    }
}

// ==========================================
// Bloque 7: Muestreo de Señales y Estados de Canal
// ==========================================
pub fn muestrear_senales_ag(
    time: Res<Time>,
    mut estado_ag: ResMut<EstadoAnalizadorGrafico>,
    q_ags: Query<(&NodoAg, &Children)>,
    q_cables: Query<&Cable>,
    q_conectores: Query<&ValorSeñal, With<ConectorAg>>,
    mut q_textos_canal: Query<(
        &TextoEstadoCanalAg,
        &mut Text,
        &mut TextColor,
    )>,
) {
    if estado_ag.ventana.is_none() {
        return;
    }

    let mut estado_actual = [false; MAX_CANALES_AG];

    for (ag, hijos) in q_ags.iter() {
        if ag.canal >= MAX_CANALES_AG {
            continue;
        }
        let mut valor_canal = false;

        for hijo in hijos.iter() {
            if let Ok(val) = q_conectores.get(hijo) {
                let tiene_cable = q_cables.iter().any(|c| {
                    c.origen == hijo || c.destino == hijo
                });
                if tiene_cable {
                    valor_canal |= val.0;
                }
            }
        }

        estado_actual[ag.canal] = valor_canal;
    }

    for (info_txt, mut txt, mut col) in
        q_textos_canal.iter_mut()
    {
        if info_txt.canal >= MAX_CANALES_AG {
            continue;
        }
        let tiene_nodo = q_ags
            .iter()
            .any(|(ag, _)| ag.canal == info_txt.canal);

        if !tiene_nodo {
            txt.0 = "Libre".to_string();
            col.0 = Color::srgb(0.45, 0.48, 0.52);
        } else if estado_actual[info_txt.canal] {
            txt.0 = "Estado: 1".to_string();
            col.0 = Color::srgb(0.30, 0.90, 0.40);
        } else {
            txt.0 = "Estado: 0".to_string();
            col.0 = Color::srgb(0.85, 0.35, 0.35);
        }
    }

    if estado_ag.pausado {
        return;
    }

    estado_ag.acumulador_tiempo += time.delta_secs();
    if estado_ag.acumulador_tiempo < PASO_TIEMPO_AG {
        return;
    }
    estado_ag.acumulador_tiempo -= PASO_TIEMPO_AG;

    for canal in 0..MAX_CANALES_AG {
        let muestra = estado_actual[canal];
        let buf = &mut estado_ag.historial[canal];
        if buf.len() >= MAX_MUESTRAS_AG {
            buf.pop_front();
        }
        buf.push_back(muestra);
    }
}

// ==========================================
// Bloque 8: Renderizado de Ondas AG
// ==========================================
pub fn renderizar_ondas_ag(
    estado_ag: Res<EstadoAnalizadorGrafico>,
    q_lienzos: Query<(
        Entity,
        &LienzoOndaCanal,
        Option<&Children>,
    )>,
    mut commands: Commands,
) {
    if estado_ag.ventana.is_none() {
        return;
    }

    for (ent_lienzo, lienzo, opt_hijos) in q_lienzos.iter()
    {
        if let Some(hijos) = opt_hijos {
            for hijo in hijos.iter() {
                commands.entity(hijo).despawn();
            }
        }

        if lienzo.canal >= MAX_CANALES_AG {
            continue;
        }
        let buf = &estado_ag.historial[lienzo.canal];
        if buf.len() < 2 {
            continue;
        }

        let color_onda = COLORES_CANALES_AG[lienzo.canal];
        let paso_pct =
            100.0 / (MAX_MUESTRAS_AG as f32);
        let top_alto = 14.0;
        let top_bajo = 80.0;

        commands
            .entity(ent_lienzo)
            .with_children(|parent| {
                let mut prev_val: Option<bool> = None;

                for (i, &val) in buf.iter().enumerate() {
                    let left_pct = (i as f32) * paso_pct;
                    let top_pct = if val {
                        top_alto
                    } else {
                        top_bajo
                    };

                    if let Some(v_ant) = prev_val {
                        if v_ant != val {
                            parent.spawn((
                                Node {
                                    position_type:
                                    PositionType::Absolute,
                                    left: Val::Percent(
                                        left_pct,
                                    ),
                                    top: Val::Percent(
                                        top_alto,
                                    ),
                                    width: Val::Px(2.0),
                                    height: Val::Percent(
                                        top_bajo - top_alto,
                                    ),
                                    ..default()
                                },
                                BackgroundColor(color_onda),
                            ));
                        }
                    }

                    parent.spawn((
                        Node {
                            position_type:
                            PositionType::Absolute,
                            left: Val::Percent(left_pct),
                            top: Val::Percent(top_pct),
                            width: Val::Percent(
                                paso_pct + 0.15,
                            ),
                            height: Val::Px(2.0),
                            ..default()
                        },
                        BackgroundColor(color_onda),
                    ));

                    prev_val = Some(val);
                }
            });
    }
}

// ==========================================
// Bloque 9: Eventos de Ventana y Cierre Limpio AG
// ==========================================
pub fn gestionar_eventos_ventana_ag(
    mut ev_cierre: MessageReader<WindowCloseRequested>,
    mut estado_ag: ResMut<EstadoAnalizadorGrafico>,
    q_btns_pausa: Query<
        Entity,
        (Added<bevy::ui::Pressed>, With<BotonAgPausa>),
    >,
    mut q_txt_pausa: Query<
        &mut Text,
        With<TextoBotonAgPausa>,
    >,
    q_btns_limpiar: Query<
        Entity,
        (Added<bevy::ui::Pressed>, With<BotonAgLimpiar>),
    >,
    q_btns_cerrar: Query<
        Entity,
        (Added<bevy::ui::Pressed>, With<BotonAgCerrar>),
    >,
    q_ags: Query<Entity, With<NodoAg>>,
    q_raiz_ui: Query<Entity, With<RaizUiAnalizador>>,
    mut commands: Commands,
) {
    for _ in q_btns_pausa.iter() {
        estado_ag.pausado = !estado_ag.pausado;
        for mut txt in q_txt_pausa.iter_mut() {
            if estado_ag.pausado {
                txt.0 = "Reanudar".to_string();
            } else {
                txt.0 = "Pausar".to_string();
            }
        }
    }

    for _ in q_btns_limpiar.iter() {
        for buf in estado_ag.historial.iter_mut() {
            buf.clear();
        }
    }

    let mut cerrar_todo = false;

    if !q_btns_cerrar.is_empty() {
        cerrar_todo = true;
    }

    if let Some(ent_win_ag) = estado_ag.ventana {
        for ev in ev_cierre.read() {
            if ev.window == ent_win_ag {
                cerrar_todo = true;
            }
        }
    }

    if cerrar_todo {
        for ent_ag in q_ags.iter() {
            commands.entity(ent_ag).despawn();
        }
        for ent_ui in q_raiz_ui.iter() {
            commands.entity(ent_ui).despawn();
        }
        if let Some(ent_cam) = estado_ag.camara.take() {
            commands.entity(ent_cam).despawn();
        }
        if let Some(ent_win) = estado_ag.ventana.take() {
            commands.entity(ent_win).despawn();
        }
        for buf in estado_ag.historial.iter_mut() {
            buf.clear();
        }
        estado_ag.pausado = false;
        estado_ag.acumulador_tiempo = 0.0;
    }
}

pub fn limpiar_analizador_grafico(
    commands: &mut Commands,
    estado_ag: &mut EstadoAnalizadorGrafico,
    q_ags: &Query<Entity, With<NodoAg>>,
    q_raiz_ui: &Query<Entity, With<RaizUiAnalizador>>,
    q_modales_error: &Query<
        Entity,
        With<ModalErrorLimiteAg>,
    >,
) {
    for ent_ag in q_ags.iter() {
        commands.entity(ent_ag).despawn();
    }
    for ent_ui in q_raiz_ui.iter() {
        commands.entity(ent_ui).despawn();
    }
    for ent_modal in q_modales_error.iter() {
        commands.entity(ent_modal).despawn();
    }
    if let Some(ent_cam) = estado_ag.camara.take() {
        commands.entity(ent_cam).despawn();
    }
    if let Some(ent_win) = estado_ag.ventana.take() {
        commands.entity(ent_win).despawn();
    }
    for buf in estado_ag.historial.iter_mut() {
        buf.clear();
    }
    estado_ag.pausado = false;
    estado_ag.acumulador_tiempo = 0.0;
    estado_ag.mostrar_error_limite = false;
}

// ==========================================
// Bloque 10: Modal de Error al Superar 8 Canales
// ==========================================
pub fn gestionar_modal_error_limite_ag(
    mut estado_ag: ResMut<EstadoAnalizadorGrafico>,
    q_modal: Query<Entity, With<ModalErrorLimiteAg>>,
    q_btn_cerrar: Query<
        Entity,
        (
            Added<bevy::ui::Pressed>,
            With<BotonCerrarErrorLimiteAg>,
        ),
    >,
    teclado: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
) {
    if estado_ag.mostrar_error_limite && q_modal.is_empty()
    {
        commands
            .spawn((
                Node {
                    position_type:
                    PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    justify_content:
                    JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(
                    0.0, 0.0, 0.0, 0.55,
                )),
                GlobalZIndex(250),
                ModalErrorLimiteAg,
            ))
            .with_children(|fondo| {
                fondo
                    .spawn((
                        Node {
                            width: Val::Px(420.0),
                            flex_direction:
                            FlexDirection::Column,
                            align_items:
                            AlignItems::Center,
                            padding: UiRect::all(
                                Val::Px(22.0),
                            ),
                            row_gap: Val::Px(14.0),
                            border: UiRect::all(
                                Val::Px(2.0),
                            ),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(
                            0.16, 0.14, 0.16,
                        )),
                        BorderColor::all(Color::srgb(
                            0.90, 0.30, 0.30,
                        )),
                    ))
                    .with_children(|caja| {
                        caja.spawn((
                            Text::new(
                                "Límite del Analizador Gráfico",
                            ),
                            TextFont {
                                font_size: bevy::text::FontSize::Px(18.0),
                                ..default()
                            },
                            TextColor(Color::srgb(
                                1.0, 0.45, 0.45,
                            )),
                        ));

                        caja.spawn((
                            Text::new(
                                "Ya existen 8 elementos de Analizador Gráfico (CH0 a CH7).\nBorra uno existente si quieres añadir otro.",
                            ),
                            TextFont {
                                font_size: bevy::text::FontSize::Px(14.0),
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));

                        caja.spawn((
                            Node {
                                padding: UiRect::axes(
                                    Val::Px(20.0),
                                    Val::Px(8.0),
                                ),
                                border: UiRect::all(
                                    Val::Px(1.0),
                                ),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(
                                0.65, 0.22, 0.22,
                            )),
                            BorderColor::all(Color::srgb(
                                0.95, 0.45, 0.45,
                            )),
                            BotonCerrarErrorLimiteAg,
                        ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("Aceptar"),
                                    TextFont {
                                        font_size: bevy::text::FontSize::Px(14.0),
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                    });
            });
    }

    let mut cerrar_modal = !q_btn_cerrar.is_empty();
    if !q_modal.is_empty()
        && (teclado.just_pressed(KeyCode::Escape)
        || teclado.just_pressed(KeyCode::Enter))
    {
        cerrar_modal = true;
    }

    if cerrar_modal {
        estado_ag.mostrar_error_limite = false;
        for ent in q_modal.iter() {
            commands.entity(ent).despawn();
        }
    }
}