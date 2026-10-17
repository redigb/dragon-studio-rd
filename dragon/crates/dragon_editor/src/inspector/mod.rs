//! Panel Inspector: nombre del objeto seleccionado, su `Transform` editable y una tarjeta por
//! cada componente (specs 001 FR-012 y 002).

use bevy::feathers::controls::UnitsRegistry;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::ui_widgets::ScrollArea;

use crate::hierarchy::label_for;
use crate::selection::Selection;
use crate::shell::{panel_header, InspectorPanel};
use crate::theme::{self, EditorFonts};
use crate::EditorStartup;

pub mod components;
pub mod number_format;
pub mod transform_editor;

pub use components::{inspect_entity, ComponentView, FieldView};
pub use number_format::{format_number, parse_number};
pub use transform_editor::{
    apply_field, rotation_degrees, Axis, TransformChange, TransformField, TransformProperty,
};

use components::{spawn_card, CardIcons, ComponentCardList};

/// Mensaje que se muestra sin selección.
#[derive(Component, Debug, Default)]
pub struct InspectorPlaceholder;

/// Contenedor con los datos del objeto seleccionado.
#[derive(Component, Debug, Default)]
pub struct InspectorDetails;

/// Texto con el nombre del objeto.
#[derive(Component, Debug, Default)]
pub struct InspectorName;

pub struct InspectorPlugin;

impl Plugin for InspectorPlugin {
    fn build(&self, app: &mut App) {
        if let Some(mut registry) = app.world_mut().get_resource_mut::<UnitsRegistry>() {
            number_format::register_units(&mut registry);
        } else {
            warn!("UnitsRegistry no encontrado: añade FeathersPlugins antes que el editor");
        }
        transform_editor::build(app);
        components::build(app);
        app.add_systems(Startup, spawn_inspector_panel.in_set(EditorStartup::Panels))
            .add_systems(Update, (update_inspector, blur_on_selection_change));
    }
}

fn spawn_inspector_panel(
    mut commands: Commands,
    fonts: Res<EditorFonts>,
    icons: Res<CardIcons>,
    panels: Query<Entity, With<InspectorPanel>>,
) {
    let Ok(panel) = panels.single() else {
        return;
    };
    commands.entity(panel).with_children(|panel| {
        panel.spawn(panel_header(&fonts, "Inspector"));
    });

    // Cuerpo desplazable (FR-024).
    let body = commands
        .spawn((
            ScrollArea,
            Node {
                flex_grow: 1.0,
                min_height: px(0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(px(theme::PADDING)),
                row_gap: px(theme::PADDING),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ChildOf(panel),
            children![(
                InspectorPlaceholder,
                Text::new("Ningún objeto seleccionado"),
                fonts.regular(theme::FONT_SIZE),
                TextColor(theme::TEXT_DIM),
            )],
        ))
        .id();

    let details = commands
        .spawn((
            InspectorDetails,
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                row_gap: px(6),
                ..default()
            },
            ChildOf(body),
            children![(
                InspectorName,
                Text::new(""),
                fonts.bold(theme::FONT_SIZE_TITLE),
                TextColor(theme::TEXT_MAIN),
            )],
        ))
        .id();

    let transform_body = spawn_card(
        &mut commands,
        &fonts,
        &icons,
        details,
        Transform::type_path(),
        "Transform",
    );
    transform_editor::spawn_transform_fields(&mut commands, &fonts, transform_body);

    commands.spawn((
        ComponentCardList,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        },
        ChildOf(details),
    ));
}

fn update_inspector(
    selection: Res<Selection>,
    objects: Query<Option<&Name>, With<Transform>>,
    mut placeholder: Query<&mut Node, (With<InspectorPlaceholder>, Without<InspectorDetails>)>,
    mut details: Query<&mut Node, (With<InspectorDetails>, Without<InspectorPlaceholder>)>,
    mut name_text: Query<&mut Text, With<InspectorName>>,
) {
    let selected = selection
        .entity
        .and_then(|entity| objects.get(entity).ok().map(|name| (entity, name)));

    let (show_placeholder, show_details) = match selected {
        Some(_) => (Display::None, Display::Flex),
        None => (Display::Flex, Display::None),
    };
    for mut node in &mut placeholder {
        if node.display != show_placeholder {
            node.display = show_placeholder;
        }
    }
    for mut node in &mut details {
        if node.display != show_details {
            node.display = show_details;
        }
    }

    let Some((entity, name)) = selected else {
        return;
    };
    let label = label_for(entity, name);
    for mut text in &mut name_text {
        if text.0 != label {
            text.0.clone_from(&label);
        }
    }
}

/// Al cambiar la selección se quita el foco: una edición en curso se confirma sobre el objeto
/// original (research R-19).
fn blur_on_selection_change(selection: Res<Selection>, mut focus: ResMut<InputFocus>) {
    if selection.is_changed() && !selection.is_added() && focus.get().is_some() {
        focus.clear();
    }
}
