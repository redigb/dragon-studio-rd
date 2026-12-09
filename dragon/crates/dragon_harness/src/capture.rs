//! Capturas de la ventana completa (research R-35).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};

/// Pide una captura de la ventana principal que se guardará en `path`. Devuelve una marca que
/// se activa cuando la captura llegó (el archivo se escribe en ese mismo momento).
pub fn request(world: &mut World, path: &Path) -> Arc<AtomicBool> {
    let path: PathBuf = path.into();
    let done = Arc::new(AtomicBool::new(false));
    let flag = done.clone();
    world
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(path))
        .observe(move |_: On<ScreenshotCaptured>| flag.store(true, Ordering::Release));
    done
}
