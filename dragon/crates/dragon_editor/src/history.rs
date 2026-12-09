//! Historial de deshacer/rehacer del editor (FR-008 … FR-017, research R-20 y R-21).
//!
//! Cualquier herramienta registra sus cambios con [`EditorHistory::record`] y pide deshacer o
//! rehacer escribiendo un [`HistoryCommand`]. Ver `specs/002-inspector-editable/contracts/`.

use std::collections::VecDeque;

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;

/// Cambios que se conservan como máximo; al superarlo se descarta el más antiguo (FR-013).
pub const HISTORY_LIMIT: usize = 100;

/// Un cambio reversible del estado de la escena.
pub trait EditorChange: Send + Sync + 'static {
    /// Descripción legible ("Mover Cubo").
    fn label(&self) -> String;
    /// Deja el mundo como antes del cambio. Si el objetivo ya no existe, no hace nada.
    fn undo(&self, world: &mut World);
    /// Vuelve a aplicar el cambio. Si el objetivo ya no existe, no hace nada.
    fn redo(&self, world: &mut World);
}

/// Historial único del editor. Vive solo en memoria (FR-016).
#[derive(Resource, Default)]
pub struct EditorHistory {
    undo: VecDeque<Box<dyn EditorChange>>,
    redo: Vec<Box<dyn EditorChange>>,
}

impl EditorHistory {
    /// Registra un cambio YA APLICADO. Vacía lo que se podía rehacer (FR-011).
    pub fn record(&mut self, change: impl EditorChange) {
        self.redo.clear();
        self.undo.push_back(Box::new(change));
        while self.undo.len() > HISTORY_LIMIT {
            self.undo.pop_front();
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_label(&self) -> Option<String> {
        self.undo.back().map(|change| change.label())
    }

    pub fn redo_label(&self) -> Option<String> {
        self.redo.last().map(|change| change.label())
    }

    /// Cantidad de cambios que se pueden deshacer.
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Cantidad de cambios que se pueden rehacer.
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }
}

/// Peticiones de deshacer y rehacer; las procesa el [`HistoryPlugin`].
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryCommand {
    Undo,
    Redo,
}

pub struct HistoryPlugin;

impl Plugin for HistoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EditorHistory>()
            .add_message::<HistoryCommand>()
            .add_systems(Update, (read_shortcuts, apply_history_commands).chain());
    }
}

/// Ejecuta los [`HistoryCommand`] pendientes sobre el mundo.
pub fn apply_history_commands(world: &mut World) {
    let commands: Vec<HistoryCommand> = world
        .resource_mut::<Messages<HistoryCommand>>()
        .drain()
        .collect();
    if commands.is_empty() {
        return;
    }
    world.resource_scope(|world, mut history: Mut<EditorHistory>| {
        for command in commands {
            match command {
                HistoryCommand::Undo => {
                    if let Some(change) = history.undo.pop_back() {
                        change.undo(world);
                        history.redo.push(change);
                    }
                }
                HistoryCommand::Redo => {
                    if let Some(change) = history.redo.pop() {
                        change.redo(world);
                        history.undo.push_back(change);
                    }
                }
            }
        }
    });
}

/// `Ctrl+Z` deshace; `Ctrl+Y` y `Ctrl+Shift+Z` rehacen (FR-009). Mientras se escribe en un campo
/// no actúan sobre el historial (FR-014).
fn read_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    editable: Query<(), With<EditableText>>,
    mut commands: MessageWriter<HistoryCommand>,
) {
    if focus.get().is_some_and(|entity| editable.contains(entity)) {
        return;
    }
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if !ctrl {
        return;
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        commands.write(if shift {
            HistoryCommand::Redo
        } else {
            HistoryCommand::Undo
        });
    } else if keys.just_pressed(KeyCode::KeyY) {
        commands.write(HistoryCommand::Redo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Debug, PartialEq)]
    struct Value(i32);

    struct SetValue {
        entity: Entity,
        before: i32,
        after: i32,
    }

    impl SetValue {
        fn write(&self, world: &mut World, value: i32) {
            if let Ok(mut entity) = world.get_entity_mut(self.entity)
                && let Some(mut current) = entity.get_mut::<Value>()
            {
                current.0 = value;
            }
        }
    }

    impl EditorChange for SetValue {
        fn label(&self) -> String {
            format!("Valor {}", self.after)
        }

        fn undo(&self, world: &mut World) {
            self.write(world, self.before);
        }

        fn redo(&self, world: &mut World) {
            self.write(world, self.after);
        }
    }

    fn world_with_history() -> World {
        let mut world = World::new();
        world.init_resource::<EditorHistory>();
        world.init_resource::<Messages<HistoryCommand>>();
        world
    }

    /// Aplica el cambio y lo registra, como haría una herramienta.
    fn change(world: &mut World, entity: Entity, after: i32) {
        let before = world.get::<Value>(entity).unwrap().0;
        world.get_mut::<Value>(entity).unwrap().0 = after;
        world.resource_mut::<EditorHistory>().record(SetValue {
            entity,
            before,
            after,
        });
    }

    fn run(world: &mut World, command: HistoryCommand) {
        world.write_message(command);
        apply_history_commands(world);
    }

    #[test]
    fn redo_len_counts_undone_changes() {
        let mut world = world_with_history();
        let a = world.spawn(Value(0)).id();
        change(&mut world, a, 1);
        change(&mut world, a, 2);
        assert_eq!(world.resource::<EditorHistory>().redo_len(), 0);
        run(&mut world, HistoryCommand::Undo);
        run(&mut world, HistoryCommand::Undo);
        let history = world.resource::<EditorHistory>();
        assert_eq!((history.undo_len(), history.redo_len()), (0, 2));
        change(&mut world, a, 5);
        assert_eq!(world.resource::<EditorHistory>().redo_len(), 0);
    }

    #[test]
    fn undo_and_redo_restore_exact_values() {
        let mut world = world_with_history();
        let a = world.spawn(Value(0)).id();
        let b = world.spawn(Value(10)).id();
        change(&mut world, a, 1);
        change(&mut world, b, 11);
        change(&mut world, a, 2);

        run(&mut world, HistoryCommand::Undo);
        assert_eq!(world.get::<Value>(a), Some(&Value(1)));
        run(&mut world, HistoryCommand::Undo);
        assert_eq!(world.get::<Value>(b), Some(&Value(10)));
        run(&mut world, HistoryCommand::Undo);
        assert_eq!(world.get::<Value>(a), Some(&Value(0)));

        run(&mut world, HistoryCommand::Redo);
        run(&mut world, HistoryCommand::Redo);
        run(&mut world, HistoryCommand::Redo);
        assert_eq!(world.get::<Value>(a), Some(&Value(2)));
        assert_eq!(world.get::<Value>(b), Some(&Value(11)));
    }

    #[test]
    fn new_change_clears_redo() {
        let mut world = world_with_history();
        let a = world.spawn(Value(0)).id();
        change(&mut world, a, 1);
        change(&mut world, a, 2);
        run(&mut world, HistoryCommand::Undo);
        assert!(world.resource::<EditorHistory>().can_redo());

        change(&mut world, a, 5);
        assert!(!world.resource::<EditorHistory>().can_redo());
        run(&mut world, HistoryCommand::Redo);
        assert_eq!(world.get::<Value>(a), Some(&Value(5)));
    }

    #[test]
    fn history_keeps_the_last_hundred_changes() {
        let mut world = world_with_history();
        let a = world.spawn(Value(0)).id();
        for value in 1..=(HISTORY_LIMIT as i32 + 1) {
            change(&mut world, a, value);
        }
        let history = world.resource::<EditorHistory>();
        assert_eq!(history.undo_len(), HISTORY_LIMIT);
        // El más antiguo (0 → 1) se descartó: deshacer todo deja el valor en 1.
        for _ in 0..=HISTORY_LIMIT {
            run(&mut world, HistoryCommand::Undo);
        }
        assert_eq!(world.get::<Value>(a), Some(&Value(1)));
    }

    #[test]
    fn undo_with_empty_history_does_nothing() {
        let mut world = world_with_history();
        run(&mut world, HistoryCommand::Undo);
        run(&mut world, HistoryCommand::Redo);
        assert!(!world.resource::<EditorHistory>().can_undo());
    }

    #[test]
    fn undo_on_despawned_entity_does_not_panic() {
        let mut world = world_with_history();
        let a = world.spawn(Value(0)).id();
        change(&mut world, a, 1);
        world.despawn(a);
        run(&mut world, HistoryCommand::Undo);
        run(&mut world, HistoryCommand::Redo);
        assert!(world.resource::<EditorHistory>().can_undo());
    }
}
