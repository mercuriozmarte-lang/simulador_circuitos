// =========================================================================
// BLOQUE 1: Importaciones y estado del dialogo conductual
// =========================================================================

use std::fs;
use std::path::Path;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::ButtonState;
use bevy::prelude::*;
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

/// Comprueba sintaxis minima del bloque comb y guarda el .beh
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

/// Sincroniza la ventana UI y la entrada de teclado con `EstadoModalBeh`
pub fn sincronizar_modal_beh_ui(
    keys: Res<ButtonInput<KeyCode>>,
    mut ev_teclado: MessageReader<KeyboardInput>,
    mut modal: ResMut<EstadoModalBeh>,
    mut commands: Commands,
    q_modales: Query<Entity, With<ModalBehUi>>,
    mut q_textos: Query<
        &mut Text,
        With<TextoModalBeh>,
    >,
) {
    if !modal.visible {
        ev_teclado.clear();
        for ent in q_modales.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        cerrar_editor_conductual(&mut modal);
        for ent in q_modales.iter() {
            commands.entity(ent).despawn();
        }
        return;
    }

    if keys.just_pressed(KeyCode::F5)
        && modal.chip_activo.is_some()
    {
        modal.pendiente_instanciar = true;
        modal.mensaje_estado =
            "Colocando chip en lienzo...".to_string();
        modal.es_error = false;
    }

    let ctrl = keys.pressed(KeyCode::ControlLeft)
        || keys.pressed(KeyCode::ControlRight);

    match modal.modo {
        ModoModalBeh::Cargar => {
            ev_teclado.clear();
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
                            modal.mensaje_estado =
                                format!("Cargado {}.beh", nombre);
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
            for ev in ev_teclado.read() {
                if ev.state != ButtonState::Pressed {
                    continue;
                }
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
            if ctrl && keys.just_pressed(KeyCode::KeyS) {
                ev_teclado.clear();
                abrir_guardar_beh(&mut modal);
            } else {
                let Some(ref mut chip) = modal.chip_activo
                else {
                    ev_teclado.clear();
                    return;
                };
                for ev in ev_teclado.read() {
                    if ev.state != ButtonState::Pressed {
                        continue;
                    }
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
                            chip.codigo.push_str(txt.as_str());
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
                lista.push_str("  (No hay ficheros .beh en beh/)\n");
            } else {
                for (i, nom) in
                    modal.archivos_beh.iter().enumerate()
                {
                    let marca = if i == modal.indice_seleccion {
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
                "CARGAR .BEH (beh/){}\n\n{}\n[Arriba/Abajo] Elegir  [Enter] Abrir  [F5] Poner  [Esc] Cerrar",
                estado_txt,
                lista,
            )
        }
        ModoModalBeh::Guardar => {
            format!(
                "GUARDAR .BEH (beh/){}\n\nNombre: {}.beh_\n\n[Enter] Guardar  [F5] Poner  [Esc] Cerrar",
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
                "EDITAR .BEH — {}{}\n\n{}_\n\n[Ctrl+S] Guardar  [F5] Poner  [Esc] Cerrar",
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
                    top: Val::Px(70.0),
                    right: Val::Px(24.0),
                    width: Val::Px(460.0),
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
                    TextColor(Color::srgb(0.92, 0.95, 0.98)),
                    TextoModalBeh,
                ));
            });
    } else {
        for mut texto in q_textos.iter_mut() {
            *texto = Text::new(contenido.clone());
        }
    }
}