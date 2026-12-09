//! Edición del `Transform` desde el Inspector (historia 1) y su registro en el historial
//! (historia 2). Research R-13, R-16 … R-21 y R-25.

use bevy::ecs::system::SystemParam;
use bevy::feathers::controls::{FeathersNumberInput, NumberInputUnits, NumberInputValue};
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::{FocusGained, FocusLost, FocusedInput, InputFocus};
use bevy::prelude::*;
use bevy::ui_widgets::ValueChange;

use super::number_format::{DecimalUnits, DegreesUnits};
use crate::hierarchy::label_for;
use crate::history::{EditorChange, EditorHistory};
use crate::selection::Selection;
use crate::theme::{self, EditorFonts};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TransformProperty {
    #[default]
    Translation,
    Rotation,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Axis {
    #[default]
    X,
    Y,
    Z,
}

const PROPERTIES: [(TransformProperty, &str); 3] = [
    (TransformProperty::Translation, "Posición"),
    (TransformProperty::Rotation, "Rotación"),
    (TransformProperty::Scale, "Escala"),
];

const AXES: [(Axis, &str); 3] = [(Axis::X, "X"), (Axis::Y, "Y"), (Axis::Z, "Z")];

/// Rotación como ángulos de Euler en grados (orden Y-X-Z), devueltos como (X, Y, Z).
pub fn rotation_degrees(rotation: Quat) -> Vec3 {
    let (y, x, z) = rotation.to_euler(EulerRot::YXZ);
    Vec3::new(x.to_degrees(), y.to_degrees(), z.to_degrees())
}

fn property_value(transform: &Transform, property: TransformProperty) -> Vec3 {
    match property {
        TransformProperty::Translation => transform.translation,
        TransformProperty::Rotation => rotation_degrees(transform.rotation),
        TransformProperty::Scale => transform.scale,
    }
}

fn axis_mut(value: &mut Vec3, axis: Axis) -> &mut f32 {
    match axis {
        Axis::X => &mut value.x,
        Axis::Y => &mut value.y,
        Axis::Z => &mut value.z,
    }
}

/// Campo numérico del Inspector asociado a un valor del `Transform`. Vive en la raíz de un
/// `FeathersNumberInput`.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TransformField {
    pub property: TransformProperty,
    pub axis: Axis,
}

impl TransformField {
    /// Valor que muestra el campo (la rotación, en grados).
    pub fn value(self, transform: &Transform) -> f32 {
        let mut value = property_value(transform, self.property);
        *axis_mut(&mut value, self.axis)
    }
}

/// Devuelve `transform` con el valor del campo sustituido. Si el valor es el mismo que ya tenía,
/// lo devuelve intacto (para no crear cambios fantasma al reconstruir la rotación).
pub fn apply_field(mut transform: Transform, field: TransformField, value: f32) -> Transform {
    if field.value(&transform) == value {
        return transform;
    }
    match field.property {
        TransformProperty::Translation => *axis_mut(&mut transform.translation, field.axis) = value,
        TransformProperty::Scale => *axis_mut(&mut transform.scale, field.axis) = value,
        TransformProperty::Rotation => {
            let mut degrees = rotation_degrees(transform.rotation);
            *axis_mut(&mut degrees, field.axis) = value;
            transform.rotation = Quat::from_euler(
                EulerRot::YXZ,
                degrees.y.to_radians(),
                degrees.x.to_radians(),
                degrees.z.to_radians(),
            );
        }
    }
    transform
}

/// Edición en curso de un campo (research R-19).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveEdit {
    /// Raíz del campo que se edita.
    pub field_entity: Entity,
    /// Objeto que se edita: se fija al empezar y no cambia aunque cambie la selección.
    pub entity: Entity,
    /// Valor del objeto al empezar.
    pub before: Transform,
}

/// Como máximo hay una edición en curso.
#[derive(Resource, Debug, Default)]
pub struct EditSession(pub Option<ActiveEdit>);

/// Se pulsó Escape: el próximo valor final de este campo se descarta (research R-16).
#[derive(Component, Debug, Default)]
pub struct CancelEdit;

/// El campo perdió el foco: hay que volver a mostrar el valor real del objeto (research R-17).
#[derive(Component, Debug, Default)]
pub struct ResyncField;

/// Cambio del `Transform` completo de un objeto.
#[derive(Debug, Clone)]
pub struct TransformChange {
    pub entity: Entity,
    pub before: Transform,
    pub after: Transform,
    pub label: String,
}

impl TransformChange {
    fn write(&self, world: &mut World, value: Transform) {
        if let Ok(mut entity) = world.get_entity_mut(self.entity)
            && let Some(mut transform) = entity.get_mut::<Transform>()
        {
            *transform = value;
        }
    }
}

impl EditorChange for TransformChange {
    fn label(&self) -> String {
        self.label.clone()
    }

    fn undo(&self, world: &mut World) {
        self.write(world, self.before);
    }

    fn redo(&self, world: &mut World) {
        self.write(world, self.after);
    }
}

fn change_label(property: TransformProperty, object: &str) -> String {
    let verb = match property {
        TransformProperty::Translation => "Mover",
        TransformProperty::Rotation => "Rotar",
        TransformProperty::Scale => "Escalar",
    };
    format!("{verb} {object}")
}

pub(super) fn build(app: &mut App) {
    app.init_resource::<EditSession>()
        .add_systems(Update, sync_fields);
}

/// Crea las tres filas de campos (Posición, Rotación, Escala) dentro de `body`.
pub(super) fn spawn_transform_fields(commands: &mut Commands, fonts: &EditorFonts, body: Entity) {
    for (property, label) in PROPERTIES {
        let row = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(4),
                    ..default()
                },
                ChildOf(body),
                children![(
                    Text::new(label),
                    fonts.regular(theme::FONT_SIZE_SMALL),
                    TextColor(theme::TEXT_DIM),
                    Node {
                        width: px(theme::PROPERTY_LABEL_WIDTH),
                        flex_shrink: 0.0,
                        ..default()
                    },
                )],
            ))
            .id();
        for (index, (axis, axis_label)) in AXES.into_iter().enumerate() {
            spawn_field(
                commands,
                row,
                TransformField { property, axis },
                index,
                axis_label,
            );
        }
    }
}

fn spawn_field(
    commands: &mut Commands,
    row: Entity,
    field: TransformField,
    axis_index: usize,
    axis_label: &'static str,
) {
    let sigil = theme::AXIS_TOKENS[axis_index].clone();
    let units = if field.property == TransformProperty::Rotation {
        NumberInputUnits::new(&DegreesUnits)
    } else {
        NumberInputUnits::new(&DecimalUnits)
    };
    commands
        .spawn_scene(bsn! {
            @FeathersNumberInput {
                @sigil_color: {sigil},
                @label_text: {axis_label},
            }
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                min_width: px(0),
            }
        })
        .insert((field, units, NumberInputValue::F32(0.0), ChildOf(row)))
        .observe(on_field_value_change)
        .observe(on_field_focus_gained)
        .observe(on_field_focus_lost)
        .observe(on_field_key);
}

/// Foco del teclado de los campos (defecto D-003-01).
#[derive(SystemParam)]
pub struct FieldFocus<'w, 's> {
    focus: Option<ResMut<'w, InputFocus>>,
    parents: Query<'w, 's, &'static ChildOf>,
}

impl FieldFocus<'_, '_> {
    /// Quita el foco al texto del campo `field_entity` si lo tiene: un campo que confirmó su valor
    /// deja de estar en edición, para que el Inspector vuelva a mostrar el valor real (y el aviso
    /// de escala 0) y los atajos de deshacer/rehacer actúen sobre el historial.
    fn release(&mut self, field_entity: Entity) {
        let Some(focus) = self.focus.as_mut() else {
            return;
        };
        let focused_here = focus
            .get()
            .and_then(|entity| self.parents.get(entity).ok())
            .is_some_and(|parent| parent.parent() == field_entity);
        if focused_here {
            focus.clear();
        }
    }
}

/// Empieza una sesión para el objeto seleccionado si `field_entity` no tiene una.
fn ensure_session(
    session: &mut EditSession,
    field_entity: Entity,
    selection: &Selection,
    transform_of: impl Fn(Entity) -> Option<Transform>,
) -> Option<ActiveEdit> {
    if let Some(active) = session.0
        && active.field_entity == field_entity
    {
        return Some(active);
    }
    let entity = selection.entity?;
    let before = transform_of(entity)?;
    let active = ActiveEdit {
        field_entity,
        entity,
        before,
    };
    session.0 = Some(active);
    Some(active)
}

/// Aplica los valores del campo al objeto: en vivo durante un arrastre y, al terminar, registra
/// un único cambio si el valor cambió (FR-010, FR-012).
#[expect(
    clippy::too_many_arguments,
    reason = "observador de Bevy: cada parámetro es un recurso o una consulta"
)]
fn on_field_value_change(
    change: On<ValueChange<f32>>,
    fields: Query<(&TransformField, Has<CancelEdit>)>,
    selection: Res<Selection>,
    mut session: ResMut<EditSession>,
    mut objects: Query<(&mut Transform, Option<&Name>)>,
    history: Option<ResMut<EditorHistory>>,
    mut field_focus: FieldFocus,
    mut commands: Commands,
) {
    let field_entity = change.source;
    let Ok((&field, cancelled)) = fields.get(field_entity) else {
        return;
    };
    if cancelled {
        if change.is_final {
            commands.entity(field_entity).remove::<CancelEdit>();
        }
        return;
    }
    let transform_of = |entity| objects.get(entity).ok().map(|(transform, _)| *transform);
    let Some(active) = ensure_session(&mut session, field_entity, &selection, transform_of) else {
        return;
    };
    let Ok((mut transform, name)) = objects.get_mut(active.entity) else {
        // El objeto dejó de existir: se descarta la edición sin error.
        session.0 = None;
        return;
    };
    let updated = apply_field(*transform, field, change.value);
    if *transform != updated {
        *transform = updated;
    }
    if !change.is_final {
        return;
    }
    session.0 = None;
    // Al confirmar (Enter o fin de un arrastre), el campo suelta el foco.
    field_focus.release(field_entity);
    let edited = apply_field(active.before, field, change.value) != active.before;
    if edited && let Some(mut history) = history {
        let object = label_for(active.entity, name);
        history.record(TransformChange {
            entity: active.entity,
            before: active.before,
            after: updated,
            label: change_label(field.property, &object),
        });
    }
}

fn on_field_focus_gained(
    focus: On<FocusGained>,
    selection: Res<Selection>,
    mut session: ResMut<EditSession>,
    transforms: Query<&Transform>,
) {
    ensure_session(&mut session, focus.event_target(), &selection, |entity| {
        transforms.get(entity).ok().copied()
    });
}

fn on_field_focus_lost(focus: On<FocusLost>, mut commands: Commands) {
    commands.entity(focus.event_target()).insert(ResyncField);
}

/// Escape cancela la edición (FR-003). `Ctrl+Z` dentro del campo devuelve el texto con el que
/// empezó la edición, sin tocar el historial (FR-014, deshacer de un nivel).
fn on_field_key(
    key: On<FocusedInput<KeyboardInput>>,
    keys: Res<ButtonInput<KeyCode>>,
    fields: Query<&TransformField>,
    mut session: ResMut<EditSession>,
    mut field_focus: FieldFocus,
    mut commands: Commands,
) {
    let field_entity = key.event_target();
    let Ok(&field) = fields.get(field_entity) else {
        return;
    };
    if !key.input.state.is_pressed() {
        return;
    }
    let active = session
        .0
        .filter(|active| active.field_entity == field_entity);
    // Enter confirma aunque el texto no sea válido: también entonces el campo suelta el foco y
    // vuelve a mostrar el valor real (H1.3 del quickstart de la 002).
    if key.input.key_code == KeyCode::Enter {
        field_focus.release(field_entity);
        return;
    }
    if key.input.logical_key == Key::Escape {
        commands.entity(field_entity).insert(CancelEdit);
        if active.is_some() {
            session.0 = None;
        }
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if ctrl
        && key.input.key_code == KeyCode::KeyZ
        && let Some(active) = active
    {
        commands
            .entity(field_entity)
            .insert(NumberInputValue::F32(field.value(&active.before)));
    }
}

/// Estado de un campo que necesita la sincronización.
type FieldState<'a> = (
    Entity,
    &'a TransformField,
    &'a NumberInputValue,
    Has<ResyncField>,
    Has<Outline>,
);

/// Muestra en cada campo el valor real del objeto seleccionado, salvo en el campo que se está
/// escribiendo. Marca la escala 0 con un aviso (research R-25).
fn sync_fields(
    selection: Res<Selection>,
    focus: Res<InputFocus>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    fields: Query<FieldState>,
    mut session: ResMut<EditSession>,
    mut commands: Commands,
) {
    let focused_field = focus
        .get()
        .and_then(|entity| parents.get(entity).ok())
        .map(ChildOf::parent);
    let transform = selection
        .entity
        .and_then(|entity| transforms.get(entity).ok());

    for (field_entity, field, shown, resync, has_outline) in &fields {
        if resync {
            commands
                .entity(field_entity)
                .remove::<(ResyncField, CancelEdit)>();
            // Una edición sin valor final (texto vacío o inválido) se cierra aquí.
            if session
                .0
                .is_some_and(|active| active.field_entity == field_entity)
            {
                session.0 = None;
            }
        } else if focused_field == Some(field_entity) {
            continue;
        }
        let Some(transform) = transform else {
            continue;
        };
        let value = field.value(transform);
        if resync || *shown != NumberInputValue::F32(value) {
            commands
                .entity(field_entity)
                .insert(NumberInputValue::F32(value));
        }
        let warn = field.property == TransformProperty::Scale && value == 0.0;
        if warn && !has_outline {
            commands
                .entity(field_entity)
                .insert(Outline::new(px(1), px(0), theme::WARNING));
        } else if !warn && has_outline {
            commands.entity(field_entity).remove::<Outline>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::{apply_history_commands, EditorHistory, HistoryCommand};

    const POSITION_X: TransformField = TransformField {
        property: TransformProperty::Translation,
        axis: Axis::X,
    };

    #[test]
    fn rotation_is_reported_in_degrees_per_axis() {
        let rotation = Quat::from_rotation_y(90f32.to_radians());
        let degrees = rotation_degrees(rotation);
        assert!((degrees.y - 90.0).abs() < 1e-3);
        assert!(degrees.x.abs() < 1e-3);
        assert!(degrees.z.abs() < 1e-3);

        let rotation = Quat::from_rotation_x(30f32.to_radians());
        assert!((rotation_degrees(rotation).x - 30.0).abs() < 1e-3);
    }

    #[test]
    fn position_and_scale_replace_one_axis() {
        let transform = Transform::from_xyz(1.0, 2.0, 3.0);
        let moved = apply_field(transform, POSITION_X, 5.0);
        assert_eq!(moved.translation, Vec3::new(5.0, 2.0, 3.0));

        let scale_y = TransformField {
            property: TransformProperty::Scale,
            axis: Axis::Y,
        };
        assert_eq!(
            apply_field(transform, scale_y, 0.0).scale,
            Vec3::new(1.0, 0.0, 1.0)
        );
    }

    #[test]
    fn rotation_in_degrees_builds_the_quaternion() {
        let rotation_y = TransformField {
            property: TransformProperty::Rotation,
            axis: Axis::Y,
        };
        let rotated = apply_field(Transform::IDENTITY, rotation_y, 90.0);
        let expected = Quat::from_rotation_y(90f32.to_radians());
        assert!(rotated.rotation.abs_diff_eq(expected, 1e-5));
        assert!((rotation_degrees(rotated.rotation).y - 90.0).abs() < 1e-3);
    }

    #[test]
    fn same_value_leaves_transform_untouched() {
        let transform = Transform::from_rotation(Quat::from_rotation_y(0.4));
        let rotation_y = TransformField {
            property: TransformProperty::Rotation,
            axis: Axis::Y,
        };
        let current = rotation_y.value(&transform);
        assert_eq!(apply_field(transform, rotation_y, current), transform);
    }

    /// App mínima con un objeto seleccionado y un campo de posición X sobre él.
    fn editing_app() -> (App, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<EditSession>()
            .init_resource::<EditorHistory>()
            .init_resource::<Messages<HistoryCommand>>();
        let object = app
            .world_mut()
            .spawn((Name::new("Cubo"), Transform::from_xyz(1.0, 0.0, 0.0)))
            .id();
        app.insert_resource(Selection {
            entity: Some(object),
        });
        let field = app
            .world_mut()
            .spawn(POSITION_X)
            .observe(on_field_value_change)
            .id();
        (app, object, field)
    }

    fn send(app: &mut App, field: Entity, value: f32, is_final: bool) {
        app.world_mut().trigger(ValueChange {
            source: field,
            value,
            is_final,
        });
        app.world_mut().flush();
    }

    #[test]
    fn a_drag_is_recorded_as_a_single_change() {
        let (mut app, object, field) = editing_app();
        for value in [1.5, 2.0, 2.5, 3.0] {
            send(&mut app, field, value, false);
        }
        assert_eq!(
            app.world().get::<Transform>(object).unwrap().translation.x,
            3.0
        );
        send(&mut app, field, 3.0, true);
        let history = app.world().resource::<EditorHistory>();
        assert_eq!(history.undo_len(), 1);
        assert_eq!(history.undo_label().as_deref(), Some("Mover Cubo"));

        app.world_mut().write_message(HistoryCommand::Undo);
        apply_history_commands(app.world_mut());
        assert_eq!(
            app.world().get::<Transform>(object).unwrap().translation.x,
            1.0
        );
    }

    #[test]
    fn confirming_the_same_value_records_nothing() {
        let (mut app, _, field) = editing_app();
        send(&mut app, field, 1.0, true);
        assert_eq!(app.world().resource::<EditorHistory>().undo_len(), 0);
    }

    #[test]
    fn edit_stays_on_the_original_object_after_selection_changes() {
        let (mut app, object, field) = editing_app();
        send(&mut app, field, 4.0, false);
        let other = app.world_mut().spawn(Transform::default()).id();
        app.world_mut().resource_mut::<Selection>().entity = Some(other);
        send(&mut app, field, 5.0, true);
        assert_eq!(
            app.world().get::<Transform>(object).unwrap().translation.x,
            5.0
        );
        assert_eq!(
            app.world().get::<Transform>(other).unwrap().translation.x,
            0.0
        );
    }

    #[test]
    fn cancelled_final_value_is_discarded() {
        let (mut app, object, field) = editing_app();
        app.world_mut().entity_mut(field).insert(CancelEdit);
        send(&mut app, field, 9.0, true);
        assert_eq!(
            app.world().get::<Transform>(object).unwrap().translation.x,
            1.0
        );
        assert!(!app.world().entity(field).contains::<CancelEdit>());
        assert_eq!(app.world().resource::<EditorHistory>().undo_len(), 0);
    }
}
