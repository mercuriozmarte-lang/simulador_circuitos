// =========================================================================
// BLOQUE 1: Importaciones y estado del dialogo conductual
// =========================================================================

use std::fs;
use std::path::Path;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::beh_core;
use crate::beh_eval;

/// Carpeta por defecto para ficheros conductuales (.beh)
pub const CARPETA_BEH: &str = "beh";

/// Modo actual de la ventana modal de ficheros .beh
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ModoModalBeh {
    #[default]
    Editar,
    Cargar,
    Guardar,
}

/// Estado de la ventana modal para editar el codigo conductual
#[derive(Resource, Clone, Debug)]
pub struct EstadoModalBeh {
    pub visible: bool,
    pub modo: ModoModalBeh,
    pub chip_activo: Option<beh_core::ChipBeh>,
    pub archivos_beh: Vec<String>,
    pub indice_seleccion: usize,
    pub nombre_guardar: String,
    pub mensaje_estado: String,
    pub es_error: bool,
    pub pendiente_instanciar: bool,
    pub pos_x: f32,
    pub pos_y: f32,
    pub ancho: f32,
    pub arrastrando: bool,
    pub offset_x: f32,
    pub offset_y: f32,
}

impl EstadoModalBeh {
    pub fn nuevo() -> Self {
        Self {
            visible: false,
            modo: ModoModalBeh::Editar,
            chip_activo: None,
            archivos_beh: Vec::new(),
            indice_seleccion: 0,
            nombre_guardar: String::new(),
            mensaje_estado: String::new(),
            es_error: false,
            pendiente_instanciar: false,
            pos_x: 620.0,
            pos_y: 70.0,
            ancho: 460.0,
            arrastrando: false,
            offset_x: 0.0,
            offset_y: 0.0,
        }
    }
}

impl Default for EstadoModalBeh {
    fn default() -> Self {
        Self::nuevo()
    }
}

/// Marca el contenedor raiz de la ventana modal .beh
#[derive(Component)]
pub struct ModalBehUi;

/// Marca el texto de contenido dentro de la ventana modal .beh
#[derive(Component)]
pub struct TextoModalBeh;

// =========================================================================
// BLOQUE 2: Acciones del menu contextual del raton
// =========================================================================

/// Lista los nombres base (sin .beh) de los ficheros en la carpeta indicada
pub fn listar_nombres_beh(
    carpeta: &Path,
) -> Vec<String> {
    let mut nombres: Vec<String> = Vec::new();
    let Ok(entradas) = fs::read_dir(carpeta) else {
        return nombres;
    };

    for entrada in entradas.flatten() {
        let ruta = entrada.path();
        let es_beh = ruta
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("beh"))
            .unwrap_or(false);
        if es_beh {
            if let Some(stem) = ruta
                .file_stem()
                .and_then(|s| s.to_str())
            {
                nombres.push(stem.to_string());
            }
        }
    }

    nombres.sort();
    nombres
}

/// Abre el modal cargando el .beh si existe, o creando plantilla nueva
pub fn abrir_editor_conductual(
    modal: &mut EstadoModalBeh,
    carpeta: &Path,
    nombre: &str,
    entradas: &[String],
    salidas: &[String],
) {
    let chip = if beh_core::existe_beh(
        carpeta,
        nombre,
    ) {
        match beh_core::cargar_beh_auto(
            carpeta,
            nombre,
            entradas,
            salidas,
        ) {
            Ok(c) => c,
            Err(_) => beh_core::crear_plantilla(
                nombre,
                entradas,
                salidas,
            ),
        }
    } else {
        beh_core::crear_plantilla(
            nombre,
            entradas,
            salidas,
        )
    };

    modal.nombre_guardar = chip.nombre.clone();
    modal.chip_activo = Some(chip);
    modal.modo = ModoModalBeh::Editar;
    modal.mensaje_estado.clear();
    modal.es_error = false;
    modal.visible = true;
}

/// Abre el editor completamente vacio y listo para escribir
pub fn nuevo_editor_conductual(
    modal: &mut EstadoModalBeh,
) {
    modal.chip_activo = Some(beh_core::ChipBeh {
        nombre: String::new(),
        entradas: Vec::new(),
        salidas: Vec::new(),
        codigo: String::new(),
    });
    modal.nombre_guardar.clear();
    modal.modo = ModoModalBeh::Editar;
    modal.mensaje_estado.clear();
    modal.es_error = false;
    modal.visible = true;
}

/// Abre el selector de ficheros .beh existentes en disco
pub fn abrir_selector_beh(
    modal: &mut EstadoModalBeh,
    carpeta: &Path,
) {
    modal.archivos_beh = listar_nombres_beh(carpeta);
    modal.indice_seleccion = 0;
    modal.modo = ModoModalBeh::Cargar;
    modal.mensaje_estado.clear();
    modal.es_error = false;
    modal.visible = true;
}

/// Abre el dialogo para introducir el nombre del fichero destino
pub fn abrir_guardar_beh(
    modal: &mut EstadoModalBeh,
) {
    if let Some(chip) = &modal.chip_activo {
        if modal.nombre_guardar.is_empty() {
            modal.nombre_guardar = chip.nombre.clone();
        }
    } else {
        modal.chip_activo = Some(beh_core::ChipBeh {
            nombre: String::new(),
            entradas: Vec::new(),
            salidas: Vec::new(),
            codigo: String::new(),
        });
    }
    modal.modo = ModoModalBeh::Guardar;
    modal.mensaje_estado.clear();
    modal.es_error = false;
    modal.visible = true;
}

/// Cierra la ventana modal sin guardar cambios
pub fn cerrar_editor_conductual(
    modal: &mut EstadoModalBeh,
) {
    modal.visible = false;
    modal.mensaje_estado.clear();
    modal.es_error = false;
}

// =========================================================================
// BLOQUE 3: Validacion basica y guardado desde el modal
// =========================================================================

/// Comprueba sintaxis, señales y sentencias del bloque comb antes de guardar el .beh
pub fn guardar_desde_modal(
    modal: &mut EstadoModalBeh,
    carpeta: &Path,
) -> bool {
    let mut chip = match &modal.chip_activo {
        Some(c) => c.clone(),
        None => {
            modal.mensaje_estado =
                "No hay chip activo".to_string();
            modal.es_error = true;
            return false;
        }
    };

    let nombre_limpio = modal
        .nombre_guardar
        .trim()
        .trim_end_matches(".beh")
        .to_string();

    if nombre_limpio.is_empty() {
        modal.mensaje_estado =
            "Escribe un nombre de fichero".to_string();
        modal.es_error = true;
        return false;
    }

    chip.nombre = nombre_limpio;

    if let Err(err) = beh_eval::extraer_bloque_comb(
        &chip.codigo,
    ) {
        modal.mensaje_estado = err;
        modal.es_error = true;
        return false;
    }

    let errores_comb = beh_eval::validar_comb(
        &chip.codigo,
        &chip.entradas,
        &chip.salidas,
    );
    if !errores_comb.is_empty() {
        modal.mensaje_estado = errores_comb.join(" | ");
        modal.es_error = true;
        return false;
    }

    match beh_core::guardar_beh(
        carpeta,
        &chip,
    ) {
        Ok(()) => {
            modal.chip_activo = Some(chip);
            modal.mensaje_estado =
                "Guardado .beh OK".to_string();
            modal.es_error = false;
            modal.modo = ModoModalBeh::Editar;
            true
        }
        Err(err) => {
            modal.mensaje_estado = err;
            modal.es_error = true;
            false
        }
    }
}

// =========================================================================
// BLOQUE 4: Adaptador de estilo visual para el marco negro interior
// =========================================================================

/// Parametros del marco negro interior para chips conductuales
#[derive(Clone, Copy, Debug)]
pub struct EstiloMarcoBeh {
    pub grosor: f32,
    pub margen: f32,
    pub color_rgba: [u8; 4],
}

/// Devuelve el estilo por defecto (negro opaco, varios px de grosor)
pub fn estilo_marco_defecto() -> EstiloMarcoBeh {
    EstiloMarcoBeh {
        grosor: 4.0,
        margen: 3.0,
        color_rgba: [0, 0, 0, 255],
    }
}

/// Calcula los 4 rectangulos listos para dibujar bajo pines y texto
pub fn obtener_rects_marco(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) -> [(f32, f32, f32, f32); 4] {
    let estilo = estilo_marco_defecto();
    beh_eval::rects_marco_interior(
        x,
        y,
        w,
        h,
        estilo.grosor,
        estilo.margen,
    )
}

// =========================================================================
// BLOQUE 5: Sistema Bevy para mostrar/ocultar y editar el modal .beh
// =========================================================================

/// Sincroniza la ventana UI, el arrastre y la entrada de teclado con `EstadoModalBeh`
pub fn sincronizar_modal_beh_ui(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    q_windows: Query<&Window, With<PrimaryWindow>>,
    mut ev_teclado: MessageReader<KeyboardInput>,
    mut modal: ResMut<EstadoModalBeh>,
    mut commands: Commands,
    mut q_modales: Query<
        (Entity, &mut Node),
        With<ModalBehUi>,
    >,
    mut q_textos: Query<
        &mut Text,
        With<TextoModalBeh>,
    >,
) {
    if !modal.visible {
        modal.arrastrando = false;
        ev_teclado.clear();
        for (ent, _) in q_modales.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if let Ok(window) = q_windows.single() {
        if let Some(cursor) = window.cursor_position() {
            let alto_cabecera = 38.0;
            let dentro_x = cursor.x >= modal.pos_x
                && cursor.x <= modal.pos_x + modal.ancho;
            let dentro_cab = cursor.y >= modal.pos_y
                && cursor.y <= modal.pos_y + alto_cabecera;

            if buttons.just_pressed(MouseButton::Left)
                && dentro_x
                && dentro_cab
            {
                modal.arrastrando = true;
                modal.offset_x = cursor.x - modal.pos_x;
                modal.offset_y = cursor.y - modal.pos_y;
            }

            if modal.arrastrando {
                if buttons.pressed(MouseButton::Left) {
                    let max_x = (window.width() - 120.0)
                        .max(0.0);
                    let max_y = (window.height() - 60.0)
                        .max(0.0);
                    modal.pos_x = (cursor.x - modal.offset_x)
                        .clamp(0.0, max_x);
                    modal.pos_y = (cursor.y - modal.offset_y)
                        .clamp(0.0, max_y);
                } else {
                    modal.arrastrando = false;
                }
            }
        }
    }

    let ctrl = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight);
    let super_activo = keys.pressed(KeyCode::SuperLeft)
        || keys.pressed(KeyCode::SuperRight);

    let mut pulso_esc =
        keys.just_pressed(KeyCode::Escape);
    let mut pulso_poner =
        keys.just_pressed(KeyCode::F5)
            || (ctrl && keys.just_pressed(KeyCode::KeyP));
    let mut eventos_utiles: Vec<KeyboardInput> =
        Vec::new();

    for ev in ev_teclado.read() {
        if ev.state != ButtonState::Pressed {
            continue;
        }
        if ev.key_code == KeyCode::Escape {
            pulso_esc = true;
            continue;
        }
        if ev.key_code == KeyCode::F5 {
            pulso_poner = true;
            continue;
        }
        if matches!(
            ev.key_code,
            KeyCode::F1
                | KeyCode::F2
                | KeyCode::F3
                | KeyCode::F4
                | KeyCode::F5
                | KeyCode::F6
                | KeyCode::F7
                | KeyCode::F8
                | KeyCode::F9
                | KeyCode::F10
                | KeyCode::F11
                | KeyCode::F12
                | KeyCode::SuperLeft
                | KeyCode::SuperRight
        ) {
            continue;
        }
        eventos_utiles.push(ev.clone());
    }

    if pulso_esc {
        modal.arrastrando = false;
        cerrar_editor_conductual(&mut modal);
        for (ent, _) in q_modales.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if pulso_poner {
        if modal.chip_activo.is_some() {
            modal.pendiente_instanciar = true;
            modal.mensaje_estado =
                "Colocando chip en lienzo...".to_string();
            modal.es_error = false;
            println!("[BEH] pendiente_instanciar = true");
        }
        return;
    }

    match modal.modo {
        ModoModalBeh::Cargar => {
            let total = modal.archivos_beh.len();
            if total > 0 {
                if keys.just_pressed(KeyCode::ArrowDown) {
                    modal.indice_seleccion =
                        (modal.indice_seleccion + 1) % total;
                }
                if keys.just_pressed(KeyCode::ArrowUp) {
                    if modal.indice_seleccion == 0 {
                        modal.indice_seleccion = total - 1;
                    } else {
                        modal.indice_seleccion -= 1;
                    }
                }
                if keys.just_pressed(KeyCode::Enter) {
                    let nombre = modal.archivos_beh
                        [modal.indice_seleccion]
                        .clone();
                    let carpeta = Path::new(CARPETA_BEH);
                    match beh_core::cargar_beh_auto(
                        carpeta,
                        &nombre,
                        &[],
                        &[],
                    ) {
                        Ok(chip) => {
                            modal.nombre_guardar =
                                chip.nombre.clone();
                            modal.chip_activo = Some(chip);
                            modal.modo = ModoModalBeh::Editar;
                            modal.mensaje_estado = format!(
                                "Cargado {}.beh",
                                nombre
                            );
                            modal.es_error = false;
                        }
                        Err(err) => {
                            modal.mensaje_estado = err;
                            modal.es_error = true;
                        }
                    }
                }
            }
        }
        ModoModalBeh::Guardar => {
            if super_activo {
                return;
            }
            for ev in &eventos_utiles {
                if ctrl {
                    continue;
                }
                match &ev.logical_key {
                    Key::Backspace => {
                        modal.nombre_guardar.pop();
                    }
                    Key::Enter => {
                        guardar_desde_modal(
                            &mut modal,
                            Path::new(CARPETA_BEH),
                        );
                    }
                    Key::Character(txt) => {
                        for ch in txt.chars() {
                            if ch.is_alphanumeric()
                                || ch == '_'
                                || ch == '-'
                            {
                                modal.nombre_guardar.push(ch);
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        ModoModalBeh::Editar => {
            if super_activo {
                return;
            }
            if ctrl && keys.just_pressed(KeyCode::KeyS) {
                abrir_guardar_beh(&mut modal);
            } else if ctrl && keys.just_pressed(KeyCode::KeyP) {
                return;
            } else {
                let Some(ref mut chip) = modal.chip_activo
                else {
                    return;
                };
                for ev in &eventos_utiles {
                    if ctrl {
                        continue;
                    }
                    match &ev.logical_key {
                        Key::Backspace => {
                            chip.codigo.pop();
                        }
                        Key::Enter => {
                            chip.codigo.push('\n');
                        }
                        Key::Tab => {
                            chip.codigo.push_str("    ");
                        }
                        Key::Character(txt) => {
                            if !txt
                                .chars()
                                .any(|c| c.is_control())
                            {
                                chip.codigo.push_str(
                                    txt.as_str(),
                                );
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    let estado_txt = if modal.mensaje_estado.is_empty() {
        String::new()
    } else if modal.es_error {
        format!("\nERROR: {}", modal.mensaje_estado)
    } else {
        format!("\nOK: {}", modal.mensaje_estado)
    };

    let contenido = match modal.modo {
        ModoModalBeh::Cargar => {
            let mut lista = String::new();
            if modal.archivos_beh.is_empty() {
                lista.push_str(
                    "  (No hay ficheros .beh en beh/)\n",
                );
            } else {
                for (i, nom) in
                    modal.archivos_beh.iter().enumerate()
                {
                    let marca =
                        if i == modal.indice_seleccion {
                            ">"
                        } else {
                            " "
                        };
                    lista.push_str(&format!(
                        "{} {}.beh\n",
                        marca,
                        nom,
                    ));
                }
            }
            format!(
                "CARGAR .BEH (beh/){}\n\n{}\n[Arriba/Abajo] Elegir  [Enter] Abrir  [Ctrl+P/F5] Poner  [Esc] Cerrar",
                estado_txt,
                lista,
            )
        }
        ModoModalBeh::Guardar => {
            format!(
                "GUARDAR .BEH (beh/){}\n\nNombre: {}.beh_\n\n[Enter] Guardar  [Ctrl+P/F5] Poner  [Esc] Cerrar",
                estado_txt,
                modal.nombre_guardar,
            )
        }
        ModoModalBeh::Editar => {
            let (nombre_chip, codigo_chip) =
                match &modal.chip_activo {
                    Some(c) => (
                        if c.nombre.is_empty() {
                            "(nuevo)"
                        } else {
                            c.nombre.as_str()
                        },
                        c.codigo.as_str(),
                    ),
                    None => ("(sin chip)", ""),
                };
            format!(
                "EDITAR .BEH — {}{}\n\n{}_\n\n[Ctrl+S] Guardar  [Ctrl+P/F5] Poner  [Esc] Cerrar",
                nombre_chip,
                estado_txt,
                codigo_chip,
            )
        }
    };

    if q_modales.is_empty() {
        commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(modal.pos_y),
                    left: Val::Px(modal.pos_x),
                    width: Val::Px(modal.ancho),
                    padding: UiRect::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(
                    Color::srgba(0.08, 0.10, 0.14, 0.96),
                ),
                BorderColor::all(
                    if modal.es_error {
                        Color::srgb(0.85, 0.25, 0.25)
                    } else {
                        Color::srgb(0.35, 0.65, 0.90)
                    },
                ),
                ModalBehUi,
            ))
            .with_children(|parent| {
                parent.spawn((
                    Text::new(contenido),
                    TextFont {
                        font_size: bevy::text::FontSize::Px(
                            13.0,
                        ),
                        ..default()
                    },
                    TextColor(
                        Color::srgb(0.92, 0.95, 0.98),
                    ),
                    TextoModalBeh,
                ));
            });
    } else {
        for (_, mut node) in q_modales.iter_mut() {
            node.top = Val::Px(modal.pos_y);
            node.left = Val::Px(modal.pos_x);
            node.width = Val::Px(modal.ancho);
        }
        for mut texto in q_textos.iter_mut() {
            *texto = Text::new(contenido.clone());
        }
    }
}