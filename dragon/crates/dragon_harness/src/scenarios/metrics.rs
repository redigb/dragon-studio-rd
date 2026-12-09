//! Métricas del principio III con la escena de demostración (FR-018 … FR-020).

use std::time::Duration;

use crate::builder::ScenarioBuilder;
use crate::checks::selected;

pub fn metrics(s: &mut ScenarioBuilder) {
    // El arranque se mide solo en cada escenario (R-36).
    s.click_hierarchy_row("Planeta").wait_frames(10);
    s.check(
        "M.0",
        "Planeta seleccionado, con todas sus tarjetas desplegadas",
        selected("Planeta"),
    );
    s.measure_fps(
        "M.1",
        "FPS medios (Planeta seleccionado, tarjetas desplegadas)",
        Duration::from_secs(1),
        Duration::from_secs(5),
    );
    s.not_automated(
        "SC-001",
        "002 SC-001: mover el Cubo a una posición exacta escribiendo en menos de 10 s",
        "mide a una persona, no al editor",
    );
}
