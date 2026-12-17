// ==========================================
// Fichero: src/archivo_ui.rs
// Bloque 1: Importaciones, Carpetas, Diálogos y Listado de Archivos
// ==========================================
use std::fs;
use std::path::Path;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::componentes::*;
use crate::configuracion::ConfigApp;
use crate::ancho_caja_etiqueta;

pub const CARPETA_CIRCUITOS: &str = "circuitos";
pub const CARPETA_CHIPS: &str = "chips";

// =======================================================================
// Fichero: src/archivo.rs
// Bloque 1:
// =======================================================================
pub fn asegurar_carpetas() {
    let _ = fs::create_dir_all(CARPETA_CIRCUITOS);
    let _ = fs::create_dir_all(CARPETA_CHIPS);
}

pub fn listar_archivos_por_ext(
    carpeta: &str,
    extension: &str,
) -> Vec<String> {
    asegurar_carpetas();
    let mut lista = Vec::new();
    let ext_min = extension.to_lowercase();

    if let Ok(entradas) = fs::read_dir(carpeta) {
        for entrada in entradas.flatten() {
            let path = entrada.path();
            let coincide = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase() == ext_min)
                .unwrap_or(false);

            if coincide {
                if let Some(nombre) =
                    entrada.file_name().to_str()
                {
                    let ruta = format!("{}/{}", carpeta, nombre);
                    lista.push(ruta);
                }
            }
        }
    }
    lista.sort();
    lista
}

// =======================================================================
// Fichero: src/archivo.rs
// Bloque 2: Peticiones Asíncronas de Guardado, Carga e Inspección
// =======================================================================
#[derive(Component)]
pub struct PeticionGuardar {
    pub ruta: String,
    pub es_chip: bool,
}

#[derive(Component)]
pub struct PeticionCargar(pub String);

#[derive(Component)]
pub struct PeticionEntrarChip(pub String);

#[derive(Component)]
pub struct PeticionSalirChip;

// =======================================================================
// Fichero: src/archivo.rs
// Bloque 3: Creación de Ventanas Modales (Guardar, Cargar y Nombrar Pin)
// =======================================================================
pub fn abrir_dialogo_archivo(
    commands: &mut Commands,
    pos_camara: Vec2,
    es_chip: bool,
) {
    let (titulo, valor_defecto) = if es_chip {
        (
            "GUARDAR CHIP EN 'chips/' (.chp) - [Enter] Guardar | [Esc] Cancelar",
            "mi_chip",
        )
    } else {
        (
            "GUARDAR CIRCUITO EN 'circuitos/' (.cir) - [Enter] Guardar | [Esc] Cancelar",
            "mi_circuito",
        )
    };

    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.12, 0.14, 0.20),
                custom_size: Some(Vec2::new(480.0, 120.0)),
                ..default()
            },
            Transform::from_xyz(
                pos_camara.x,
                pos_camara.y,
                20.0,
            ),
            DialogoArchivo {
                texto_actual: valor_defecto.to_string(),
                es_chip,
            },
        ))
        .with_children(|padre| {
            padre.spawn((
                Text2d::new(titulo),
                TextFont {
                    font_size: bevy::text::FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.88, 0.95)),
                Transform::from_xyz(0.0, 32.0, 0.1),
            ));

            padre
                .spawn((
                    Sprite {
                        color: Color::srgb(0.06, 0.08, 0.11),
                        custom_size: Some(Vec2::new(
                            400.0, 38.0,
                        )),
                        ..default()
                    },
                    Transform::from_xyz(0.0, -14.0, 0.1),
                ))
                .with_children(|caja| {
                    caja.spawn((
                        Text2d::new(format!(
                            "{}_",
                            valor_defecto
                        )),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(Color::srgb(
                            0.30, 0.95, 0.50,
                        )),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                        TextoInputArchivo,
                    ));
                });
        });
}

pub fn abrir_dialogo_etiqueta_pin(
    commands: &mut Commands,
    pos_camara: Vec2,
    nodo_objetivo: Entity,
    texto_inicial: &str,
) {
    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.14, 0.16, 0.22),
                custom_size: Some(Vec2::new(420.0, 115.0)),
                ..default()
            },
            Transform::from_xyz(
                pos_camara.x,
                pos_camara.y,
                22.0,
            ),
            DialogoEtiquetaPin {
                nodo_objetivo,
                texto_actual: texto_inicial.to_string(),
            },
        ))
        .with_children(|padre| {
            padre.spawn((
                Text2d::new(
                    "NOMBRE DE CONEXIÓN / PIN (Máx 20) - [Enter] OK | [Esc] Cancelar",
                ),
                TextFont {
                    font_size: bevy::text::FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.85, 0.40)),
                Transform::from_xyz(0.0, 30.0, 0.1),
            ));

            padre
                .spawn((
                    Sprite {
                        color: Color::srgb(0.06, 0.08, 0.11),
                        custom_size: Some(Vec2::new(
                            320.0, 36.0,
                        )),
                        ..default()
                    },
                    Transform::from_xyz(0.0, -14.0, 0.1),
                ))
                .with_children(|caja| {
                    caja.spawn((
                        Text2d::new(format!(
                            "{}_",
                            texto_inicial
                        )),
                        TextFont {
                            font_size:
                            bevy::text::FontSize::Px(17.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Transform::from_xyz(0.0, 0.0, 0.2),
                        TextoInputEtiqueta,
                    ));
                });
        });
}
pub fn abrir_selector_carga(
    commands: &mut Commands,
    pos_camara: Vec2,
) {
    let archivos =
        listar_archivos_por_ext(CARPETA_CIRCUITOS, "cir");
    let num = archivos.len().max(1) as f32;
    let sep = 34.0;
    let alto_total = num * sep + 75.0;
    let ancho_total = 380.0;

    commands
        .spawn((
            Sprite {
                color: Color::srgb(0.12, 0.14, 0.20),
                custom_size: Some(Vec2::new(
                    ancho_total,
                    alto_total,
                )),
                ..default()
            },
            Transform::from_xyz(
                pos_camara.x,
                pos_camara.y,
                20.0,
            ),
            SelectorCarga,
        ))
        .with_children(|padre| {
            let y_titulo = alto_total / 2.0 - 24.0;
            padre.spawn((
                Text2d::new(
                    "CARGAR CIRCUITO DE 'circuitos/' (.cir) - [Esc] Cerrar",
                ),
                TextFont {
                    font_size: bevy::text::FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.90, 1.0)),
                Transform::from_xyz(0.0, y_titulo, 0.1),
            ));

            if archivos.is_empty() {
                padre.spawn((
                    Text2d::new(
                        "No hay circuitos (.cir) en 'circuitos/'",
                    ),
                    TextFont {
                        font_size:
                        bevy::text::FontSize::Px(14.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.75, 0.50, 0.50)),
                    Transform::from_xyz(0.0, -10.0, 0.1),
                ));
            } else {
                let inicio_y = (archivos.len() as f32 - 1.0)
                    * sep
                    / 2.0
                    - 12.0;
                for (i, ruta_completa) in
                    archivos.iter().enumerate()
                {
                    let offset_y =
                        inicio_y - (i as f32 * sep);
                    let centro_btn = Vec2::new(
                        pos_camara.x,
                        pos_camara.y + offset_y,
                    );

                    let nombre_mostrar = Path::new(ruta_completa)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(ruta_completa.as_str());

                    padre
                        .spawn((
                            Sprite {
                                color: Color::srgb(
                                    0.22, 0.28, 0.38,
                                ),
                                custom_size: Some(Vec2::new(
                                    330.0, 28.0,
                                )),
                                ..default()
                            },
                            Transform::from_xyz(
                                0.0, offset_y, 0.1,
                            ),
                            BotonArchivoCarga {
                                nombre_archivo:
                                ruta_completa.clone(),
                                centro_mundo: centro_btn,
                            },
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text2d::new(
                                    nombre_mostrar.to_string(),
                                ),
                                TextFont {
                                    font_size:
                                    bevy::text::FontSize::Px(
                                        14.0,
                                    ),
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                Transform::from_xyz(
                                    0.0, 0.0, 0.2,
                                ),
                            ));
                        });
                }
            }
        });
}

// ==========================================
// Fichero: src/archivo.rs
// Bloque 4: Gestión de Teclado para Nombrar Conexiones
// ==========================================
pub fn gestionar_nombrado_pin(
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    q_modales_otros: Query<
        Entity,
        Or<(
            With<DialogoArchivo>,
            With<SelectorCarga>,
            With<MenuContextual>,
        )>,
    >,
    mut q_dialogo: Query<(Entity, &mut DialogoEtiquetaPin)>,
    mut q_texto_input: Query<
        &mut Text2d,
        (
            With<TextoInputEtiqueta>,
            Without<TextoEtiquetaNodo>,
        ),
    >,
    mut q_nodos: Query<(
        Entity,
        &Transform,
        &NodoLogico,
        &mut EtiquetaNodo,
        &Children,
    )>,
    mut q_fondo_etq: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (
            With<FondoEtiquetaNodo>,
            Without<NodoLogico>,
            Without<TextoEtiquetaNodo>,
        ),
    >,
    mut q_texto_etq: Query<
        (&mut Text2d, &mut Transform),
        (
            With<TextoEtiquetaNodo>,
            Without<TextoInputEtiqueta>,
            Without<NodoLogico>,
            Without<FondoEtiquetaNodo>,
        ),
    >,
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    if !q_modales_otros.is_empty() {
        return;
    }

    let max_chars = 20usize;

    if let Ok((ent_dlg, mut dlg)) = q_dialogo.single_mut() {
        if keys.just_pressed(KeyCode::Escape) {
            commands.entity(ent_dlg).despawn();
            return;
        }

        if keys.just_pressed(KeyCode::Enter) {
            let nuevo_nombre: String = dlg
                .texto_actual
                .trim()
                .chars()
                .take(max_chars)
                .collect();
            if let Ok((_, _, nodo, mut etq_nodo, hijos)) =
                q_nodos.get_mut(dlg.nodo_objetivo)
            {
                etq_nodo.0 = nuevo_nombre.clone();
                let w_box = ancho_caja_etiqueta(&nuevo_nombre);
                let w_agarre = config.ancho_agarre_io;
                let x_nueva =
                    if nodo.tipo == TipoPuerta::Interruptor {
                        -(w_agarre / 2.0 + 11.0)
                            - 16.0
                            - w_box / 2.0
                    } else {
                        (w_agarre / 2.0 + 11.0)
                            + 16.0
                            + w_box / 2.0
                    };

                for hijo in hijos.iter() {
                    if let Ok((
                                  mut spr_f,
                                  mut trf_f,
                                  mut vis,
                              )) = q_fondo_etq.get_mut(hijo)
                    {
                        spr_f.custom_size =
                            Some(Vec2::new(w_box, 18.0));
                        trf_f.translation.x = x_nueva;
                        *vis = if nuevo_nombre.is_empty() {
                            Visibility::Hidden
                        } else {
                            Visibility::Inherited
                        };
                    }
                    if let Ok((mut txt_e, mut trf_t)) =
                        q_texto_etq.get_mut(hijo)
                    {
                        txt_e.0 = nuevo_nombre.clone();
                        trf_t.translation.x = x_nueva;
                    }
                }
            }
            commands.entity(ent_dlg).despawn();
            return;
        }

        let mut hubo_cambio = false;
        if keys.just_pressed(KeyCode::Backspace) {
            dlg.texto_actual.pop();
            hubo_cambio = true;
        }

        let shift = keys.pressed(KeyCode::ShiftLeft)
            || keys.pressed(KeyCode::ShiftRight);
        let bajo_limite =
            dlg.texto_actual.chars().count() < max_chars;

        // Símbolos <, >, =, +, - y Espacio para etiquetas como A>B, INC A+B, DEC A-B
        if keys.just_pressed(KeyCode::IntlBackslash)
            && bajo_limite
        {
            let simbolo = if shift { '>' } else { '<' };
            dlg.texto_actual.push(simbolo);
            hubo_cambio = true;
        } else if keys.just_pressed(KeyCode::Period)
            && bajo_limite
        {
            let simbolo = if shift { '>' } else { '>' };
            dlg.texto_actual.push(simbolo);
            hubo_cambio = true;
        } else if keys.just_pressed(KeyCode::Comma)
            && bajo_limite
        {
            let simbolo = if shift { '<' } else { '<' };
            dlg.texto_actual.push(simbolo);
            hubo_cambio = true;
        } else if (keys.just_pressed(KeyCode::NumpadAdd)
            || (shift && keys.just_pressed(KeyCode::BracketRight)))
            && bajo_limite
        {
            dlg.texto_actual.push('+');
            hubo_cambio = true;
        } else if (keys.just_pressed(KeyCode::NumpadSubtract)
            || keys.just_pressed(KeyCode::Slash))
            && bajo_limite
        {
            dlg.texto_actual.push('-');
            hubo_cambio = true;
        } else if keys.just_pressed(KeyCode::Space)
            && bajo_limite
        {
            dlg.texto_actual.push(' ');
            hubo_cambio = true;
        } else if ((keys.just_pressed(KeyCode::Equal)
            || (shift && keys.just_pressed(KeyCode::Digit0))))
            && bajo_limite
        {
            dlg.texto_actual.push('=');
            hubo_cambio = true;
        } else {
            let mapa_teclas: [(KeyCode, char); 37] = [
                (KeyCode::KeyA, 'A'),
                (KeyCode::KeyB, 'B'),
                (KeyCode::KeyC, 'C'),
                (KeyCode::KeyD, 'D'),
                (KeyCode::KeyE, 'E'),
                (KeyCode::KeyF, 'F'),
                (KeyCode::KeyG, 'G'),
                (KeyCode::KeyH, 'H'),
                (KeyCode::KeyI, 'I'),
                (KeyCode::KeyJ, 'J'),
                (KeyCode::KeyK, 'K'),
                (KeyCode::KeyL, 'L'),
                (KeyCode::KeyM, 'M'),
                (KeyCode::KeyN, 'N'),
                (KeyCode::KeyO, 'O'),
                (KeyCode::KeyP, 'P'),
                (KeyCode::KeyQ, 'Q'),
                (KeyCode::KeyR, 'R'),
                (KeyCode::KeyS, 'S'),
                (KeyCode::KeyT, 'T'),
                (KeyCode::KeyU, 'U'),
                (KeyCode::KeyV, 'V'),
                (KeyCode::KeyW, 'W'),
                (KeyCode::KeyX, 'X'),
                (KeyCode::KeyY, 'Y'),
                (KeyCode::KeyZ, 'Z'),
                (KeyCode::Digit0, '0'),
                (KeyCode::Digit1, '1'),
                (KeyCode::Digit2, '2'),
                (KeyCode::Digit3, '3'),
                (KeyCode::Digit4, '4'),
                (KeyCode::Digit5, '5'),
                (KeyCode::Digit6, '6'),
                (KeyCode::Digit7, '7'),
                (KeyCode::Digit8, '8'),
                (KeyCode::Digit9, '9'),
                (KeyCode::Minus, '-'),
            ];

            for (codigo, caracter) in mapa_teclas {
                if keys.just_pressed(codigo)
                    && dlg.texto_actual.chars().count()
                    < max_chars
                {
                    dlg.texto_actual.push(caracter);
                    hubo_cambio = true;
                }
            }
        }

        if hubo_cambio {
            for mut txt in q_texto_input.iter_mut() {
                txt.0 = format!("{}_", dlg.texto_actual);
            }
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyN) {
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
        let Ok(pos_mundo) =
            cam.viewport_to_world_2d(cam_trf, pos_pantalla)
        else {
            return;
        };
        let pos_cam = cam_trf.translation().truncate();

        let candidato_cercano = q_nodos
            .iter()
            .filter(|(_, _, nodo, _, _)| {
                matches!(
                    nodo.tipo,
                    TipoPuerta::Interruptor | TipoPuerta::Led
                )
            })
            .filter_map(|(ent, trf, _, etq, _)| {
                let c = trf.translation.truncate();
                let dist = pos_mundo.distance(c);
                if dist < 38.0 {
                    Some((dist, ent, etq.0.clone()))
                } else {
                    None
                }
            })
            .min_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });

        if let Some((_, ent, texto_actual)) = candidato_cercano {
            abrir_dialogo_etiqueta_pin(
                &mut commands,
                pos_cam,
                ent,
                &texto_actual,
            );
        }
    }
}

// =======================================================================
// Fichero: src/archivo.rs
// Bloque 5: Gestión de Teclado en el Cuadro de Guardado de Archivos
// =======================================================================
pub fn gestionar_teclado_archivo(
    keys: Res<ButtonInput<KeyCode>>,
    mut q_dialogo: Query<(Entity, &mut DialogoArchivo)>,
    mut q_texto: Query<&mut Text2d, With<TextoInputArchivo>>,
    q_selector: Query<Entity, With<SelectorCarga>>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::Escape) {
        for ent_sel in q_selector.iter() {
            commands.entity(ent_sel).despawn();
        }
    }

    let Ok((ent_dlg, mut dialogo)) = q_dialogo.single_mut()
    else {
        return;
    };

    if keys.just_pressed(KeyCode::Escape) {
        commands.entity(ent_dlg).despawn();
        return;
    }

    if keys.just_pressed(KeyCode::Enter) {
        let base = dialogo.texto_actual.trim();
        if !base.is_empty() {
            let (carpeta, ext) = if dialogo.es_chip {
                (CARPETA_CHIPS, "chp")
            } else {
                (CARPETA_CIRCUITOS, "cir")
            };

            let sufijo = format!(".{}", ext);
            let nombre_limpio = base
                .strip_prefix("chips/")
                .or_else(|| base.strip_prefix("circuitos/"))
                .unwrap_or(base);

            let ruta_final =
                if nombre_limpio.ends_with(&sufijo) {
                    format!("{}/{}", carpeta, nombre_limpio)
                } else {
                    format!(
                        "{}/{}.{}",
                        carpeta, nombre_limpio, ext
                    )
                };

            commands.spawn(PeticionGuardar {
                ruta: ruta_final,
                es_chip: dialogo.es_chip,
            });
        }
        commands.entity(ent_dlg).despawn();
        return;
    }

    let mut hubo_cambio = false;

    if keys.just_pressed(KeyCode::Backspace) {
        dialogo.texto_actual.pop();
        hubo_cambio = true;
    }

    let mapa_teclas: [(KeyCode, char); 37] = [
        (KeyCode::KeyA, 'a'),
        (KeyCode::KeyB, 'b'),
        (KeyCode::KeyC, 'c'),
        (KeyCode::KeyD, 'd'),
        (KeyCode::KeyE, 'e'),
        (KeyCode::KeyF, 'f'),
        (KeyCode::KeyG, 'g'),
        (KeyCode::KeyH, 'h'),
        (KeyCode::KeyI, 'i'),
        (KeyCode::KeyJ, 'j'),
        (KeyCode::KeyK, 'k'),
        (KeyCode::KeyL, 'l'),
        (KeyCode::KeyM, 'm'),
        (KeyCode::KeyN, 'n'),
        (KeyCode::KeyO, 'o'),
        (KeyCode::KeyP, 'p'),
        (KeyCode::KeyQ, 'q'),
        (KeyCode::KeyR, 'r'),
        (KeyCode::KeyS, 's'),
        (KeyCode::KeyT, 't'),
        (KeyCode::KeyU, 'u'),
        (KeyCode::KeyV, 'v'),
        (KeyCode::KeyW, 'w'),
        (KeyCode::KeyX, 'x'),
        (KeyCode::KeyY, 'y'),
        (KeyCode::KeyZ, 'z'),
        (KeyCode::Digit0, '0'),
        (KeyCode::Digit1, '1'),
        (KeyCode::Digit2, '2'),
        (KeyCode::Digit3, '3'),
        (KeyCode::Digit4, '4'),
        (KeyCode::Digit5, '5'),
        (KeyCode::Digit6, '6'),
        (KeyCode::Digit7, '7'),
        (KeyCode::Digit8, '8'),
        (KeyCode::Digit9, '9'),
        (KeyCode::Minus, '_'),
    ];

    for (codigo, caracter) in mapa_teclas {
        if keys.just_pressed(codigo)
            && dialogo.texto_actual.len() < 24
        {
            dialogo.texto_actual.push(caracter);
            hubo_cambio = true;
        }
    }

    if hubo_cambio {
        for mut txt in q_texto.iter_mut() {
            txt.0 = format!("{}_", dialogo.texto_actual);
        }
    }
}

// =======================================================================
// Fichero: src/archivo.rs
// Bloque 6: Gestión de Clics en el Selector de Carga (.cir)
// =======================================================================
pub fn gestionar_clic_selector_carga(
    buttons: Res<ButtonInput<MouseButton>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<
        (&Camera, &GlobalTransform),
        With<CamaraPrincipal>,
    >,
    q_selector: Query<Entity, With<SelectorCarga>>,
    mut q_botones: Query<(&BotonArchivoCarga, &mut Sprite)>,
    mut commands: Commands,
) {
    let Ok(ent_sel) = q_selector.single() else {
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
    let Ok(pos_mundo) =
        cam.viewport_to_world_2d(cam_trf, pos_pantalla)
    else {
        return;
    };

    let mut archivo_elegido = None;

    for (btn, mut sprite) in q_botones.iter_mut() {
        let dentro_x =
            (pos_mundo.x - btn.centro_mundo.x).abs() < 165.0;
        let dentro_y =
            (pos_mundo.y - btn.centro_mundo.y).abs() < 14.0;

        if dentro_x && dentro_y {
            sprite.color = Color::srgb(0.35, 0.48, 0.65);
            if buttons.just_pressed(MouseButton::Left) {
                archivo_elegido =
                    Some(btn.nombre_archivo.clone());
            }
        } else {
            sprite.color = Color::srgb(0.22, 0.28, 0.38);
        }
    }

    if buttons.just_pressed(MouseButton::Left) {
        if let Some(nombre) = archivo_elegido {
            commands.spawn(PeticionCargar(nombre));
        }
        commands.entity(ent_sel).despawn();
    }
}
