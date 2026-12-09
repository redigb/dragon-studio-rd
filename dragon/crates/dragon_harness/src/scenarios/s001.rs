//! Feature 001 · historia 4: cámara del editor en la Escena, según
//! `specs/001-editor-base/quickstart.md` y los escenarios de aceptación de su spec.

use bevy::prelude::*;

use crate::builder::ScenarioBuilder;
use dragon_editor::inspector::transform_editor::{Axis::Y, TransformProperty::Rotation};

use crate::checks::{
    camera_orbited, camera_panned, camera_unchanged, camera_zoomed_in, custom, read_field_text,
    selected,
};
use crate::targets::field;
use crate::targets::{Panel, Target};

const SCENE: Target = Target::Panel(Panel::Scene);
const HIERARCHY: Target = Target::Panel(Panel::Hierarchy);
const INSPECTOR: Target = Target::Panel(Panel::Inspector);

pub fn h4_camera(s: &mut ScenarioBuilder) {
    // 1. Botón derecho sobre la Escena: orbitar.
    s.remember_camera("c0")
        .drag(MouseButton::Right, SCENE, Vec2::new(120.0, 40.0), 15);
    s.check(
        "H4.1",
        "Arrastrar con el botón derecho sobre la Escena orbita la cámara (misma distancia al foco)",
        camera_orbited("c0"),
    );

    // 2. Botón central: desplazar.
    s.remember_camera("c1")
        .drag(MouseButton::Middle, SCENE, Vec2::new(80.0, -30.0), 15);
    s.check(
        "H4.2",
        "Arrastrar con el botón central sobre la Escena desplaza la cámara y su foco",
        camera_panned("c1"),
    );

    // 3. Rueda: acercar.
    s.remember_camera("c2").wheel(SCENE, 3.0);
    s.check(
        "H4.3",
        "Girar la rueda sobre la Escena acerca la cámara",
        camera_zoomed_in("c2"),
    );

    // 4. Sobre los paneles, la cámara no se mueve.
    s.remember_camera("c3")
        .drag(MouseButton::Right, HIERARCHY, Vec2::new(-60.0, 30.0), 10)
        .drag(MouseButton::Middle, HIERARCHY, Vec2::new(-60.0, -30.0), 10)
        .wheel(HIERARCHY, 3.0)
        .drag(MouseButton::Right, INSPECTOR, Vec2::new(60.0, 30.0), 10)
        .drag(MouseButton::Middle, INSPECTOR, Vec2::new(60.0, -30.0), 10)
        .wheel(INSPECTOR, -3.0);
    s.check(
        "H4.4",
        "Las mismas acciones sobre la Jerarquía y el Inspector no mueven la cámara",
        camera_unchanged("c3"),
    )
    .capture();
}

/// Historia 3: con el Planeta seleccionado, su rotación Y cambia en vivo en el Inspector.
pub fn h3_live_rotation(s: &mut ScenarioBuilder) {
    s.click_hierarchy_row("Planeta")
        .wait_frames(5)
        .remember("rot", |world| {
            read_field_text(world, field(Rotation, Y)).ok()
        })
        .wait_frames(30);
    s.check(
        "H3.L",
        "Con el Planeta seleccionado, el Inspector muestra su rotación Y cambiando en vivo",
        selected("Planeta").and(custom(|world, ctx| {
            let before = ctx.recall::<String>("rot").unwrap_or_default();
            let now = read_field_text(world, field(Rotation, Y))
                .map_err(|e| ("el campo de rotación Y".to_owned(), e))?;
            if now != before {
                Ok(())
            } else {
                Err((format!("un texto distinto de «{before}»"), now))
            }
        })),
    );
}
