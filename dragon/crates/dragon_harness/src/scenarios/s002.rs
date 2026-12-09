//! Feature 002 · historias 1–3, según `specs/002-inspector-editable/quickstart.md`. Los ids de
//! paso (`H1.2`…) siguen la numeración de ese quickstart.
//!
//! Escena de demostración al empezar: Cubo en (-3, 0.75, 1) girado 0,4 rad en Y; Torre en
//! (3.5, 2, -2); Planeta en (0, 2, 0) con `Spin`.

use bevy::prelude::*;
use dragon_editor::inspector::transform_editor::Axis::{X, Y, Z};
use dragon_editor::inspector::transform_editor::TransformProperty::{Rotation, Scale, Translation};

use crate::builder::ScenarioBuilder;
use crate::checks::{
    card_collapsed, card_first, card_text_changed, cards_include, field_value, field_warning,
    inspector_scroll, inspector_scrolled, no_new_log_problems, redo_len, rotation_deg, scale,
    selected, status_bar_visible, translation, undo_len, unreflected_cards_say_so,
};
use crate::targets::{field, Target};

pub fn h1_transform(s: &mut ScenarioBuilder) {
    // 1. Escribir 5 en la posición X del Cubo.
    s.click_hierarchy_row("Cubo")
        .type_into(field(Translation, X), "5")
        .enter();
    s.check(
        "H1.1",
        "Escribir 5 en la posición X y Enter mueve el Cubo a X = 5",
        translation("Cubo").x().approx(5.0),
    );

    // 2. La coma decimal se acepta.
    s.type_into(field(Translation, X), "1,5").enter();
    s.check(
        "H1.2",
        "Escribir «1,5» se acepta: X = 1,50",
        translation("Cubo")
            .x()
            .approx(1.5)
            .and(field_value(field(Translation, X), 1.5)),
    );

    // 3. Texto inválido: el campo vuelve y el Cubo no se mueve.
    s.type_into(field(Translation, X), "hola").enter();
    s.check(
        "H1.3",
        "Escribir «hola» y Enter: el campo vuelve a 1,50 y el Cubo no se mueve",
        translation("Cubo")
            .x()
            .approx(1.5)
            .and(field_value(field(Translation, X), 1.5)),
    );

    // 4. Escape cancela.
    s.type_into(field(Translation, X), "9").escape();
    s.check(
        "H1.4",
        "Escribir 9 y Escape: el campo vuelve a 1,50",
        translation("Cubo")
            .x()
            .approx(1.5)
            .and(field_value(field(Translation, X), 1.5)),
    );

    // 5. Arrastrar sobre la escala Y estira el Cubo.
    s.remember_part("escala_y", scale("Cubo").y());
    s.drag(
        MouseButton::Left,
        Target::Field(field(Scale, Y)),
        Vec2::new(80.0, 0.0),
        12,
    );
    s.check(
        "H1.5",
        "Arrastrar hacia la derecha sobre la escala Y estira el Cubo",
        scale("Cubo").y().changed_from_remembered("escala_y", true),
    );

    // 6. Rotación en grados.
    s.type_into(field(Rotation, Y), "90").enter();
    s.check(
        "H1.6",
        "Escribir 90 en la rotación Y deja el Cubo girado 90°",
        rotation_deg("Cubo").y().approx(90.0),
    );

    // 7. El Planeta sube y sigue girando.
    s.click_hierarchy_row("Planeta")
        .type_into(field(Translation, Y), "4")
        .enter();
    s.check(
        "H1.7",
        "La posición Y del Planeta pasa a 4",
        translation("Planeta").y().approx(4.0),
    );
    s.remember_part("giro_planeta", rotation_deg("Planeta").y())
        .wait_frames(20);
    s.check(
        "H1.7b",
        "El Planeta sigue girando después de editarlo",
        rotation_deg("Planeta")
            .y()
            .changed_from_remembered("giro_planeta", false),
    );

    // 8. Escala 0: se acepta con aviso.
    s.click_hierarchy_row("Torre")
        .type_into(field(Scale, X), "0")
        .enter();
    s.check(
        "H1.8",
        "Escala X = 0 en la Torre se acepta y el campo muestra el aviso de color",
        scale("Torre")
            .x()
            .approx(0.0)
            .and(field_warning(field(Scale, X), true)),
    )
    .capture();

    // 9. Cambiar de selección con un campo en edición aplica el valor al objeto original.
    s.click_hierarchy_row("Cubo")
        .type_into(field(Translation, X), "3")
        .click_hierarchy_row("Torre");
    s.check(
        "H1.9",
        "Con un campo del Cubo en edición, clic en Torre: el valor se aplica al Cubo y no a la Torre",
        translation("Cubo")
            .x()
            .approx(3.0)
            .and(translation("Torre").x().approx(3.5))
            .and(selected("Torre")),
    );
}

pub fn h2_undo(s: &mut ScenarioBuilder) {
    // 7. Al arrancar, Ctrl+Z no hace nada.
    s.wait_frames(5).mark_log("antes_ctrl_z").ctrl('z');
    s.check(
        "H2.7",
        "Al arrancar, Ctrl+Z no hace nada y no aparece ningún aviso ni error",
        undo_len(0)
            .and(translation("Cubo").x().approx(-3.0))
            .and(translation("Cubo").z().approx(1.0))
            .and(no_new_log_problems("antes_ctrl_z")),
    );

    // 1. Tres cambios.
    s.click_hierarchy_row("Cubo")
        .type_into(field(Translation, X), "2")
        .enter();
    s.click_hierarchy_row("Torre")
        .type_into(field(Scale, Y), "3")
        .enter();
    s.click_hierarchy_row("Cubo")
        .type_into(field(Translation, Z), "-1")
        .enter();
    s.check(
        "H2.1",
        "Mover el Cubo (X = 2), escalar la Torre (Y = 3) y mover el Cubo (Z = -1) deja 3 cambios",
        undo_len(3)
            .and(translation("Cubo").x().approx(2.0))
            .and(scale("Torre").y().approx(3.0))
            .and(translation("Cubo").z().approx(-1.0)),
    );

    // 2. Ctrl+Z tres veces, en orden inverso.
    s.ctrl('z');
    s.check(
        "H2.2a",
        "Primer Ctrl+Z: el Cubo vuelve a Z = 1",
        translation("Cubo").z().approx(1.0),
    );
    s.ctrl('z');
    s.check(
        "H2.2b",
        "Segundo Ctrl+Z: la Torre vuelve a escala Y = 1 (aunque no esté seleccionada)",
        scale("Torre").y().approx(1.0),
    );
    s.ctrl('z');
    s.check(
        "H2.2c",
        "Tercer Ctrl+Z: el Cubo vuelve a X = -3; quedan 3 cambios para rehacer",
        translation("Cubo")
            .x()
            .approx(-3.0)
            .and(undo_len(0))
            .and(redo_len(3)),
    );

    // 3. Rehacer con Ctrl+Y y Ctrl+Shift+Z.
    s.ctrl('y').ctrl('y').ctrl_shift('z');
    s.check(
        "H2.3",
        "Ctrl+Y dos veces y Ctrl+Shift+Z una vez rehacen los tres cambios",
        translation("Cubo")
            .x()
            .approx(2.0)
            .and(scale("Torre").y().approx(3.0))
            .and(translation("Cubo").z().approx(-1.0))
            .and(redo_len(0)),
    )
    .capture();

    // 4. Un arrastre largo se deshace de una vez.
    s.remember_part("x_antes", translation("Cubo").x());
    s.drag(
        MouseButton::Left,
        Target::Field(field(Translation, X)),
        Vec2::new(120.0, 0.0),
        30,
    );
    s.check(
        "H2.4a",
        "Arrastrar la posición X del Cubo la cambia",
        translation("Cubo")
            .x()
            .changed_from_remembered("x_antes", false),
    );
    s.ctrl('z');
    s.check(
        "H2.4",
        "Un Ctrl+Z tras el arrastre devuelve el valor de antes del arrastre",
        translation("Cubo").x().equals_remembered("x_antes"),
    );

    // 5. Un cambio nuevo vacía lo que se podía rehacer.
    s.ctrl('z').ctrl('z');
    s.type_into(field(Translation, Y), "7").enter();
    s.ctrl('y');
    s.check(
        "H2.5",
        "Deshacer dos cambios y hacer uno nuevo: Ctrl+Y ya no rehace nada",
        redo_len(0).and(translation("Cubo").y().approx(7.0)),
    );

    // 6. Ctrl+Z dentro de un campo en edición solo afecta al texto.
    s.remember("historial", |world| {
        Some(crate::checks::history_lens(world).0)
    });
    s.remember_part("x_campo", translation("Cubo").x());
    s.type_into(field(Translation, X), "8").ctrl('z');
    s.check(
        "H2.6",
        "Con texto escrito en un campo, Ctrl+Z devuelve el texto inicial y no toca el historial",
        crate::checks::custom(|world, ctx| {
            let before = ctx.recall::<usize>("historial").unwrap_or(usize::MAX);
            let now = crate::checks::history_lens(world).0;
            if now == before {
                Ok(())
            } else {
                Err((
                    format!("{before} cambios para deshacer"),
                    format!("{now} cambios para deshacer"),
                ))
            }
        })
        .and(crate::checks::custom(|world, ctx| {
            let x = ctx.recall::<f32>("x_campo").unwrap_or(f32::NAN);
            (field_value(field(Translation, X), x).run)(world, ctx)
        })),
    );
    s.escape();
}

pub fn h3_components(s: &mut ScenarioBuilder) {
    // 1. Tarjetas del Planeta.
    s.click_hierarchy_row("Planeta").wait_frames(5);
    s.check(
        "H3.1",
        "Al seleccionar el Planeta aparecen sus componentes, con el Transform primero",
        card_first("Transform").and(cards_include(&[
            "Transform",
            "Spin",
            "Mesh3d",
            "MeshMaterial3d<StandardMaterial>",
            "Name",
            "Visibility",
            "GlobalTransform",
            "Children",
        ])),
    )
    .capture();

    // 2. Los valores se actualizan solos.
    s.remember_card_text("global", "GlobalTransform");
    s.check_eventually(
        "H3.2",
        "Los valores de GlobalTransform cambian solos mientras el Planeta gira",
        card_text_changed("GlobalTransform", "global"),
    );

    // 3. El plegado se conserva al cambiar de objeto.
    s.toggle_card("Mesh3d");
    s.check(
        "H3.3a",
        "Clic en el encabezado de Mesh3d la pliega",
        card_collapsed("Mesh3d", true),
    );
    s.click_hierarchy_row("Cubo").wait_frames(5);
    s.check(
        "H3.3b",
        "En el Cubo, Mesh3d también aparece plegada",
        selected("Cubo").and(card_collapsed("Mesh3d", true)),
    );
    s.click_hierarchy_row("Planeta").wait_frames(5);
    s.check(
        "H3.3",
        "Al volver al Planeta, Mesh3d sigue plegada",
        selected("Planeta").and(card_collapsed("Mesh3d", true)),
    )
    .capture();

    // 4. Los componentes sin reflexión lo dicen.
    s.check(
        "H3.4",
        "Los componentes sin reflexión aparecen con la nota «No inspeccionable»",
        unreflected_cards_say_so(),
    );
}

/// Historia 3, paso 5: con el panel de poca altura, la rueda desplaza el Inspector.
pub fn h3_inspector_scroll(s: &mut ScenarioBuilder) {
    s.set_window_size(1280.0, 420.0)
        .click_hierarchy_row("Planeta")
        .wait_frames(10)
        .remember("scroll", inspector_scroll)
        .wheel(Target::Panel(crate::targets::Panel::Inspector), -5.0);
    s.check(
        "H3.5",
        "Con la ventana baja, la rueda desplaza el Inspector",
        inspector_scrolled("scroll"),
    )
    .capture();
    s.check(
        "H3.5b",
        "La interfaz cabe en la ventana: la barra de estado sigue visible",
        status_bar_visible(),
    );
}
