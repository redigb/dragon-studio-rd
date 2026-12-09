//! Métricas del principio III (research R-36).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use dragon_editor::hierarchy::HierarchyRow;
use dragon_editor::shell::{HierarchyPanel, InspectorPanel, ScenePanel, StatusBar, TopBar};

use crate::capture;

/// Detecta cuándo la interfaz está completa: los cinco paneles tienen tamaño, la Jerarquía tiene
/// filas y una captura demuestra que un frame se presentó con ellos.
pub struct StartupProbe {
    launched_at_ms: Option<u128>,
    process_start: Instant,
    presented: Option<Arc<AtomicBool>>,
}

impl StartupProbe {
    pub fn new(launched_at_ms: Option<u128>) -> Self {
        Self {
            launched_at_ms,
            process_start: Instant::now(),
            presented: None,
        }
    }

    /// Devuelve los segundos desde el lanzamiento cuando la interfaz está completa.
    pub fn poll(&mut self, world: &mut World) -> Option<f64> {
        if let Some(done) = &self.presented {
            if !done.load(Ordering::Acquire) {
                return None;
            }
            return Some(self.elapsed_seconds());
        }
        if panels_ready(world) {
            // Captura descartable, fuera de la carpeta de resultados.
            let path = std::env::temp_dir().join(format!(
                "dragon_harness_arranque_{}.png",
                std::process::id()
            ));
            self.presented = Some(capture::request(world, &path));
        }
        None
    }

    fn elapsed_seconds(&self) -> f64 {
        match self.launched_at_ms {
            Some(launched) => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(launched);
                now.saturating_sub(launched) as f64 / 1000.0
            }
            None => self.process_start.elapsed().as_secs_f64(),
        }
    }
}

fn has_size<T: Component>(world: &mut World) -> bool {
    let mut query = world.query_filtered::<&ComputedNode, With<T>>();
    query
        .iter(world)
        .next()
        .is_some_and(|node| node.size().x > 0.0 && node.size().y > 0.0)
}

fn panels_ready(world: &mut World) -> bool {
    let rows = world.query::<&HierarchyRow>().iter(world).next().is_some();
    rows && has_size::<TopBar>(world)
        && has_size::<HierarchyPanel>(world)
        && has_size::<ScenePanel>(world)
        && has_size::<InspectorPanel>(world)
        && has_size::<StatusBar>(world)
}
