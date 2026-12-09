//! Proceso hijo: abre el editor real y ejecuta un escenario (research R-27, R-30, R-32).

use std::time::Duration;

use bevy::feathers::FeathersPlugins;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::window::{CursorOptions, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use dragon_editor::DragonEditorPlugins;

use crate::builder::ScenarioBuilder;
use crate::log_watch;
use crate::runner::{HarnessPlugin, RunOptions, Runner};
use crate::scenarios::ScenarioDef;

/// Tamaño lógico fijo de la ventana del arnés.
pub const WINDOW_SIZE: (u32, u32) = (1280, 720);

pub fn run(scenario: &ScenarioDef, options: RunOptions) -> AppExit {
    if let Err(err) = std::fs::create_dir_all(&options.out_dir) {
        eprintln!("no se pudo crear {}: {err}", options.out_dir.display());
        return AppExit::from_code(1);
    }

    let mut builder = ScenarioBuilder::new();
    (scenario.build)(&mut builder);

    let window = Window {
        title: format!("Dragon Studio RD — arnés · {}", scenario.id),
        resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1)
            .with_scale_factor_override(1.0),
        // La persona sigue usando el equipo: la ventana no toma el teclado (R-30).
        focused: false,
        ..default()
    };

    let runner = Runner::new(
        scenario.id,
        scenario.title,
        builder.into_steps(),
        options,
        log_watch::counter(),
    );

    App::new()
        .add_plugins((
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    // El ratón real atraviesa la ventana (R-30).
                    primary_cursor_options: Some(CursorOptions {
                        hit_test: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(LogPlugin {
                    custom_layer: log_watch::layer,
                    ..default()
                })
                // La misma carpeta de assets que el editor (sin avisos falsos del vigilante).
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../dragon_editor/assets")
                        .into(),
                    ..default()
                }),
            FeathersPlugins,
            DragonEditorPlugins,
            HarnessPlugin,
        ))
        // Sin foco, Bevy bajaría a 60 Hz de bajo consumo (R-32).
        .insert_resource(WinitSettings {
            focused_mode: UpdateMode::Continuous,
            unfocused_mode: UpdateMode::Continuous,
        })
        .insert_resource(runner)
        .run()
}

/// Para `--step-delay`.
pub fn delay_from_ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}
