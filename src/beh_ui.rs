// =========================================================================
// BLOQUE 1: Importaciones y estado del dialogo conductual
// =========================================================================

use std::path::Path;
use crate::beh_core;
use crate::beh_eval;

/// Estado de la ventana modal para editar el codigo conductual
#[derive(Clone, Debug)]
pub struct EstadoModalBeh {
    pub visible: bool,
    pub chip_activo: Option<beh_core::ChipBeh>,
    pub mensaje_estado: String,
    pub es_error: bool,
}

impl EstadoModalBeh {
    pub fn nuevo() -> Self {
        Self {
            visible: false,
            chip_activo: None,
            mensaje_estado: String::new(),
            es_error: false,
        }
    }
}

// =========================================================================
// BLOQUE 2: Acciones del menu contextual del raton
// =========================================================================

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
        match beh_core::cargar_beh(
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

    modal.chip_activo = Some(chip);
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
    let chip = match &modal.chip_activo {
        Some(c) => c.clone(),
        None => {
            modal.mensaje_estado =
                "No hay chip activo".to_string();
            modal.es_error = true;
            return false;
        }
    };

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
            modal.mensaje_estado =
                "Guardado .beh OK".to_string();
            modal.es_error = false;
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