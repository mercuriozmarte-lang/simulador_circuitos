// ==========================================
// Fichero: src/main.rs
// Bloque 1: Módulos e Importaciones
// ==========================================
use bevy::prelude::*;
use bevy::window::WindowCloseRequested;

pub mod configuracion;
pub mod componentes;
pub mod constructores;
pub mod camara;
pub mod menus;
pub mod raton;
pub mod lineas;
pub mod logica;
pub mod archivo;
pub mod archivo_ui;
pub mod vhdl;
pub mod analizador;

pub use simulador_circuitos::{formato_chp, motor_chip};

use configuracion::ConfigApp;
use componentes::*;
pub use constructores::*;
use camara::*;
use menus::*;
use raton::*;
use lineas::*;
use logica::*;
use archivo::*;
pub use vhdl::*;
pub use analizador::*;

// ==========================================
// Bloque 2: Condiciones y Cierre de Ventana Principal
// ==========================================
fn emulacion_encendida(
    emulacion: Res<ModoEmulacion>,
) -> bool {
    emulacion.activa
        && emulacion.modo_barra == ModoBarra::Emulacion
}

fn gestionar_cierre_ventana_principal(
    mut ev_cierre: MessageReader<WindowCloseRequested>,
    q_principal: Query<
        Entity,
        With<bevy::window::PrimaryWindow>,
    >,
    mut app_exit: MessageWriter<AppExit>,
) {
    let Ok(ent_ppal) = q_principal.single() else {
        return;
    };
    for ev in ev_cierre.read() {
        if ev.window == ent_ppal {
            app_exit.write(AppExit::Success);
        }
    }
}

// ==========================================
// Bloque 3: Configuración y Registro de Sistemas (main)
// ==========================================
fn main() {
    let config_inicial = ConfigApp::default();
    let color_fondo = config_inicial.col_fondo;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Simulador Lógico Moderno".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            close_when_requested: false,
            ..default()
        }))
        .insert_resource(ClearColor(color_fondo))
        .insert_resource(config_inicial)
        .init_resource::<EstadoCrearLinea>()
        .init_resource::<EstadoReposicionConexion>()
        .init_resource::<CodoArrastrado>()
        .init_resource::<EstadoArrastreBarra>()
        .init_resource::<CajaSeleccion>()
        .init_resource::<PilaInspeccion>()
        .init_resource::<HistorialUndo>()
        .init_resource::<DesplazamientoBarraChips>()
        .init_resource::<ModoEmulacion>()
        .init_resource::<simulador_circuitos::beh_ui::EstadoModalBeh>()
        .init_resource::<EstadoAnalizadorGrafico>()
        .init_state::<ModoApp>()
        .add_systems(Startup, setup_entorno)
        .add_systems(Update, controlar_camara)
        .add_systems(Update, actualizar_cuadricula_infinita)
        .add_systems(Update, gestionar_teclado_archivo)
        .add_systems(Update, gestionar_nombrado_pin)
        .add_systems(Update, gestionar_clic_selector_carga)
        .add_systems(Update, gestionar_clic_barras_ui)
        .add_systems(Update, gestionar_clic_menu)
        .add_systems(Update, gestionar_modal_error_limite_ag)
        .add_systems(Update, gestionar_eventos_ventana_ag)
        .add_systems(Update, detectar_clic_nodo)
        .add_systems(Update, soltar_nodo)
        .add_systems(Update, mover_nodo_arrastrado)
        .add_systems(
            Update,
            simulador_circuitos::beh_ui::sincronizar_modal_beh_ui,
        )
        .add_systems(Update, instanciar_chip_beh_pendiente)
        .add_systems(
            Update,
            gestionar_reposicion_vertical_conexiones,
        )
        .add_systems(Update, borrar_con_clic_derecho)
        .add_systems(Update, procesar_guardado_y_carga)
        .add_systems(
            Update,
            gestionar_cierre_ventana_principal,
        )
        .add_systems(Update, limpiar_cables_huerfanos)
        .add_systems(Update, actualizar_conectores_ag)
        .add_systems(
            Update,
            (
                actualizar_relojes,
                propagar_cables,
                evaluar_puertas,
                propagar_debug_hilos,
            )
                .chain()
                .run_if(emulacion_encendida),
        )
        .add_systems(
            Update,
            logica::actualizar_indicadores_error_beh
                .after(evaluar_puertas),
        )
        .add_systems(Update, muestrear_senales_ag)
        .add_systems(
            Update,
            logica::actualizar_visuales_conectores,
        )
        .add_systems(Update, dibuja_linea_temporal)
        .add_systems(Update, dibuja_cables_permanentes)
        .add_systems(Update, renderizar_ondas_ag)
        .add_systems(Update, gestionar_exportacion_vhdl)
        .run();
}

// ==========================================
// Bloque 4: Inicialización del Entorno (setup_entorno)
// ==========================================
fn setup_entorno(
    mut commands: Commands,
    q_barra_inf: Query<Entity, With<BarraInferiorChips>>,
    mut config_store: ResMut<GizmoConfigStore>,
    config: Res<ConfigApp>,
) {
    commands.spawn((
        Camera2d,
        CamaraPrincipal,
    ));

    // Creamos únicamente la cuadrícula infinita y la barra inferior de Chips (lienzo limpio)
    crear_cuadricula_fondo(
        &mut commands,
        &mut config_store,
        &config,
    );
    reconstruir_barra_inferior_chips(
        &mut commands,
        &q_barra_inf,
        0,
    );
}

// ==========================================
// Bloque 5: Instanciación Pendiente de Chip .beh
// ==========================================
pub fn instanciar_chip_beh_pendiente(
    mut modal: ResMut<
        simulador_circuitos::beh_ui::EstadoModalBeh,
    >,
    mut commands: Commands,
    config: Res<ConfigApp>,
) {
    if !modal.pendiente_instanciar {
        return;
    }
    modal.pendiente_instanciar = false;

    let Some(chip) = modal.chip_activo.clone() else {
        modal.mensaje_estado =
            "No hay chip .beh cargado".to_string();
        modal.es_error = true;
        println!("[BEH] F5 sin chip_activo");
        return;
    };

    let errores_beh = simulador_circuitos::beh_eval::validar_comb(
        &chip.codigo,
        &chip.entradas,
        &chip.salidas,
    );
    if !errores_beh.is_empty() {
        modal.mensaje_estado = format!(
            "No se puede instanciar '{}': {}",
            chip.nombre,
            errores_beh.join(" | "),
        );
        modal.es_error = true;
        return;
    }

    println!(
        "[BEH] F5 recibido: nombre='{}' in={} out={}",
        chip.nombre,
        chip.entradas.len(),
        chip.salidas.len(),
    );

    let datos = simulador_circuitos::formato_chp::datos_chip_desde_beh(
        &chip.nombre,
        &chip.entradas,
        &chip.salidas,
        &chip.codigo,
    );

    let (ent_chip, _, _) = crear_chip_personalizado(
        &mut commands,
        Vec2::ZERO,
        datos,
        &config,
    );
    commands.entity(ent_chip).insert(Arrastrando {
        offset: Vec2::ZERO,
    });
    modal.mensaje_estado = format!(
        "Puesto en lienzo: {}",
        chip.nombre
    );
    modal.es_error = false;
    println!(
        "[BEH] Instanciado en lienzo: {} (entity={:?})",
        chip.nombre,
        ent_chip,
    );
}
