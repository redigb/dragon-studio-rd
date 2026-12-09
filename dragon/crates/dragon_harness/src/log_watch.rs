//! Cuenta los avisos y errores del registro durante un escenario (research R-39).
//!
//! `LogPlugin::custom_layer` es un puntero a función, sin captura: el contador es global al
//! proceso hijo, que solo ejecuta un escenario.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use bevy::log::tracing::{Event, Level, Subscriber};
use bevy::log::tracing_subscriber::layer::Context;
use bevy::log::tracing_subscriber::Layer;
use bevy::log::BoxedLayer;
use bevy::prelude::*;

static PROBLEMS: OnceLock<Arc<AtomicUsize>> = OnceLock::new();

/// Contador compartido de eventos `WARN`/`ERROR`.
pub fn counter() -> Arc<AtomicUsize> {
    PROBLEMS
        .get_or_init(|| Arc::new(AtomicUsize::new(0)))
        .clone()
}

struct ProblemCounter(Arc<AtomicUsize>);

impl<S: Subscriber> Layer<S> for ProblemCounter {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        let level = *event.metadata().level();
        if level == Level::WARN || level == Level::ERROR {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Para `LogPlugin { custom_layer: log_watch::layer, .. }`.
pub fn layer(_app: &mut App) -> Option<BoxedLayer> {
    Some(Box::new(ProblemCounter(counter())))
}
