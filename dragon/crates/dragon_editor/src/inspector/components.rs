//! Tarjetas de componentes del Inspector, leídas con `Reflect` (historia 3; FR-018 … FR-023,
//! research R-22 y R-23).

use std::collections::HashSet;

use bevy::ecs::reflect::{AppTypeRegistry, ReflectComponent};
use bevy::feathers::constants::icons;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::reflect::{PartialReflect, ReflectRef, TypePath};

use crate::selection::Selection;
use crate::theme::{self, EditorFonts};

/// Profundidad máxima de anidación que se muestra.
const MAX_DEPTH: u8 = 3;
/// Las colecciones más grandes se resumen con su cantidad de elementos.
const MAX_ITEMS: usize = 8;
/// Filas como máximo por tarjeta, para que un componente enorme no bloquee el editor.
const MAX_ROWS: usize = 64;
/// Largo máximo del texto de un valor.
const MAX_VALUE_CHARS: usize = 48;
/// Así empieza el `Debug` de un valor reflejado cuyo tipo no registra `Debug`.
const NO_DEBUG: &str = "Reflect(";

/// Un componente tal como lo muestra el Inspector.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentView {
    /// Clave estable: la ruta completa del tipo.
    pub type_path: String,
    /// Nombre corto del tipo.
    pub display_name: String,
    /// `false` si el tipo no está registrado para reflexión.
    pub inspectable: bool,
    pub fields: Vec<FieldView>,
}

/// Una fila `etiqueta: valor` de una tarjeta.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldView {
    pub depth: u8,
    pub label: String,
    /// Vacío en las filas que encabezan una estructura anidada.
    pub value: String,
}

/// Lee todos los componentes de `entity`: el `Transform` primero y el resto por nombre.
pub fn inspect_entity(world: &World, entity: Entity) -> Vec<ComponentView> {
    let Ok(components) = world.inspect_entity(entity) else {
        return Vec::new();
    };
    let registry = world.resource::<AppTypeRegistry>().read();
    let entity_ref = world.entity(entity);
    let mut views: Vec<ComponentView> = components
        .map(|(_, info)| {
            let registration = info.type_id().and_then(|type_id| registry.get(type_id));
            // La ruta del registro de reflexión no depende de la feature `debug` de Bevy.
            let type_path = registration.map_or_else(
                || info.name().to_string(),
                |registration| registration.type_info().type_path().to_owned(),
            );
            let display_name = ShortName(&type_path).to_string();
            let reflected = registration
                .and_then(|registration| registration.data::<ReflectComponent>())
                .and_then(|reflect| reflect.reflect(entity_ref));
            let fields = reflected
                .map(|value| describe_component(value.as_partial_reflect()))
                .unwrap_or_default();
            ComponentView {
                type_path,
                display_name,
                inspectable: reflected.is_some(),
                fields,
            }
        })
        .collect();
    let transform = Transform::type_path();
    views.sort_by(|a, b| {
        (a.type_path != transform, &a.display_name)
            .cmp(&(b.type_path != transform, &b.display_name))
    });
    views
}

fn describe_component(value: &dyn PartialReflect) -> Vec<FieldView> {
    // Única excepción por tipo (research R-22): `Name` es la etiqueta de todo objeto y su
    // `Debug` muestra el hash interno.
    if let Some(name) = value.try_downcast_ref::<Name>() {
        return vec![FieldView {
            depth: 0,
            label: "valor".to_owned(),
            value: readable(name.as_str()),
        }];
    }
    let mut rows = describe_component_fields(value);
    // Un componente con `Debug` propio legible (por ejemplo `Name`) se muestra con él si sus
    // campos no son legibles.
    if rows.iter().any(|row| row.value.contains(NO_DEBUG)) {
        let own = format!("{value:?}");
        if !own.contains(NO_DEBUG) {
            rows = vec![FieldView {
                depth: 0,
                label: "valor".to_owned(),
                value: own,
            }];
        }
    }
    for row in &mut rows {
        row.value = readable(&row.value);
    }
    rows
}

/// Texto final de un valor: los tipos sin `Debug` se muestran por su nombre corto y los textos
/// largos se recortan.
fn readable(text: &str) -> String {
    let text = match text
        .strip_prefix(NO_DEBUG)
        .and_then(|inner| inner.strip_suffix(')'))
    {
        Some(type_path) => format!("<{}>", ShortName(type_path)),
        None => text.to_owned(),
    };
    if text.chars().count() > MAX_VALUE_CHARS {
        let short: String = text.chars().take(MAX_VALUE_CHARS - 1).collect();
        format!("{short}…")
    } else {
        text
    }
}

fn describe_component_fields(value: &dyn PartialReflect) -> Vec<FieldView> {
    let mut rows = Vec::new();
    match value.reflect_ref() {
        ReflectRef::Struct(value) => {
            for index in 0..value.field_len() {
                if let (Some(name), Some(field)) = (value.name_at(index), value.field_at(index)) {
                    describe(field, name.to_owned(), 0, &mut rows);
                }
            }
        }
        // Un componente envoltorio (`Spin(f32)`, `Mesh3d(Handle)`) muestra su contenido.
        ReflectRef::TupleStruct(value) if value.field_len() == 1 => {
            if let Some(field) = value.field(0) {
                describe(field, "valor".to_owned(), 0, &mut rows);
            }
        }
        _ => describe(value, "valor".to_owned(), 0, &mut rows),
    }
    if rows.len() > MAX_ROWS {
        let hidden = rows.len() - MAX_ROWS;
        rows.truncate(MAX_ROWS);
        rows.push(FieldView {
            depth: 0,
            label: "…".to_owned(),
            value: format!("{hidden} filas más"),
        });
    }
    rows
}

fn push(rows: &mut Vec<FieldView>, depth: u8, label: String, value: String) {
    rows.push(FieldView {
        depth,
        label,
        value,
    });
}

/// Añade las filas de `value`. Si al expandirlo aparecen campos sin `Debug` y el `Debug` propio
/// de `value` es legible, se usa ese en una sola fila (regla genérica, sin código por tipo).
fn describe(value: &dyn PartialReflect, label: String, depth: u8, rows: &mut Vec<FieldView>) {
    let start = rows.len();
    describe_expanded(value, label.clone(), depth, rows);
    if rows[start..].iter().any(|row| row.value.contains(NO_DEBUG)) {
        let own = format!("{value:?}");
        if !own.contains(NO_DEBUG) {
            rows.truncate(start);
            push(rows, depth, label, own);
        }
    }
}

/// Las estructuras pequeñas de números (`Vec3`, `Quat`) van en una sola línea.
fn describe_expanded(
    value: &dyn PartialReflect,
    label: String,
    depth: u8,
    rows: &mut Vec<FieldView>,
) {
    if let Some(inline) = inline_numbers(value) {
        push(rows, depth, label, inline);
        return;
    }
    let children: Vec<(String, &dyn PartialReflect)> = match value.reflect_ref() {
        ReflectRef::Struct(value) => (0..value.field_len())
            .filter_map(|i| Some((value.name_at(i)?.to_owned(), value.field_at(i)?)))
            .collect(),
        ReflectRef::TupleStruct(value) => (0..value.field_len())
            .filter_map(|i| Some((i.to_string(), value.field(i)?)))
            .collect(),
        ReflectRef::Tuple(value) => (0..value.field_len())
            .filter_map(|i| Some((i.to_string(), value.field(i)?)))
            .collect(),
        ReflectRef::List(value) => {
            return collection(value.len(), value.iter().collect(), label, depth, rows);
        }
        ReflectRef::Array(value) => {
            return collection(value.len(), value.iter().collect(), label, depth, rows);
        }
        ReflectRef::Set(value) => {
            return collection(value.len(), value.iter().collect(), label, depth, rows);
        }
        ReflectRef::Map(value) => {
            if value.len() > MAX_ITEMS || depth >= MAX_DEPTH {
                push(rows, depth, label, items_label(value.len()));
                return;
            }
            push(rows, depth, label, items_label(value.len()));
            for (key, item) in value.iter() {
                describe(item, leaf_text(key), depth + 1, rows);
            }
            return;
        }
        ReflectRef::Enum(value) => {
            let variant = value.variant_name().to_owned();
            if value.field_len() == 0 || depth >= MAX_DEPTH {
                push(rows, depth, label, variant);
                return;
            }
            push(rows, depth, label, variant);
            for index in 0..value.field_len() {
                if let Some(field) = value.field_at(index) {
                    let name = value
                        .name_at(index)
                        .map_or_else(|| index.to_string(), str::to_owned);
                    describe(field, name, depth + 1, rows);
                }
            }
            return;
        }
        _ => {
            push(rows, depth, label, leaf_text(value));
            return;
        }
    };
    if depth >= MAX_DEPTH {
        push(rows, depth, label, "…".to_owned());
        return;
    }
    push(rows, depth, label, String::new());
    for (name, child) in children {
        describe(child, name, depth + 1, rows);
    }
}

fn items_label(len: usize) -> String {
    match len {
        1 => "[1 elemento]".to_owned(),
        n => format!("[{n} elementos]"),
    }
}

fn collection(
    len: usize,
    items: Vec<&dyn PartialReflect>,
    label: String,
    depth: u8,
    rows: &mut Vec<FieldView>,
) {
    push(rows, depth, label, items_label(len));
    if len > MAX_ITEMS || depth >= MAX_DEPTH {
        return;
    }
    for (index, item) in items.into_iter().enumerate() {
        describe(item, format!("[{index}]"), depth + 1, rows);
    }
}

/// Texto de un número, si `value` es uno.
fn number_text(value: &dyn PartialReflect) -> Option<String> {
    let value = value.try_as_reflect()?;
    if let Some(v) = value.downcast_ref::<f32>() {
        return Some(super::number_format::format_number(*v, false));
    }
    if let Some(v) = value.downcast_ref::<f64>() {
        return Some(super::number_format::format_number(*v as f32, false));
    }
    None
}

/// `(1.00, 2.00, 3.00)` para estructuras de hasta 4 campos `f32`/`f64`.
fn inline_numbers(value: &dyn PartialReflect) -> Option<String> {
    let ReflectRef::Struct(value) = value.reflect_ref() else {
        return None;
    };
    if value.field_len() == 0 || value.field_len() > 4 {
        return None;
    }
    let parts: Option<Vec<String>> = (0..value.field_len())
        .map(|i| number_text(value.field_at(i)?))
        .collect();
    Some(format!("({})", parts?.join(", ")))
}

fn leaf_text(value: &dyn PartialReflect) -> String {
    number_text(value).unwrap_or_else(|| format!("{value:?}"))
}

/// Componentes del objeto seleccionado, leídos este cuadro.
#[derive(Resource, Debug, Default)]
pub struct InspectedComponents {
    pub entity: Option<Entity>,
    pub components: Vec<ComponentView>,
}

/// Tipos de componente plegados. Se conserva al cambiar de objeto y se pierde al cerrar el
/// editor (FR-020).
#[derive(Resource, Debug, Default)]
pub struct CollapsedComponents(pub HashSet<String>);

/// Contenedor de las tarjetas que se reconstruyen (todas menos la del `Transform`).
#[derive(Component, Debug, Default)]
pub struct ComponentCardList;

#[derive(Component, Debug, Clone)]
pub struct ComponentCard {
    pub type_path: String,
}

#[derive(Component, Debug, Default)]
pub struct ComponentCardBody;

#[derive(Component, Debug, Default)]
pub struct CardChevron;

/// Texto con el valor de la fila `field` del componente `component` de [`InspectedComponents`].
#[derive(Component, Debug, Clone, Copy)]
pub struct ComponentFieldText {
    pub component: usize,
    pub field: usize,
}

/// Imágenes de los chevrons de las tarjetas.
#[derive(Resource, Debug, Clone)]
pub struct CardIcons {
    pub expanded: Handle<Image>,
    pub collapsed: Handle<Image>,
}

pub(super) fn build(app: &mut App) {
    let assets = app.world().resource::<AssetServer>();
    let icons = CardIcons {
        expanded: assets.load(icons::CHEVRON_DOWN),
        collapsed: assets.load(icons::CHEVRON_RIGHT),
    };
    app.insert_resource(icons)
        .init_resource::<InspectedComponents>()
        .init_resource::<CollapsedComponents>()
        .add_systems(
            Update,
            (
                read_components,
                rebuild_cards,
                update_field_texts,
                apply_collapsed,
            )
                .chain(),
        );
}

/// Rellena [`InspectedComponents`] con el objeto seleccionado (FR-021: se lee cada cuadro).
fn read_components(world: &mut World) {
    let entity = world.resource::<Selection>().entity;
    let components = entity
        .map(|entity| inspect_entity(world, entity))
        .unwrap_or_default();
    let mut inspected = world.resource_mut::<InspectedComponents>();
    inspected.entity = entity;
    if inspected.components != components {
        inspected.components = components;
    }
}

/// Crea una tarjeta plegable dentro de `parent` y devuelve su cuerpo.
pub(super) fn spawn_card(
    commands: &mut Commands,
    fonts: &EditorFonts,
    icons: &CardIcons,
    parent: Entity,
    type_path: &str,
    title: &str,
) -> Entity {
    let card = commands
        .spawn((
            ComponentCard {
                type_path: type_path.to_owned(),
            },
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(theme::RADIUS)),
                ..default()
            },
            BackgroundColor(theme::CARD_BG),
            BorderColor::all(theme::CARD_BORDER),
            ChildOf(parent),
        ))
        .id();
    let card_type = type_path.to_owned();
    commands
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(4),
                padding: UiRect::axes(px(6), px(4)),
                ..default()
            },
            BackgroundColor(theme::CARD_HEADER_BG),
            ChildOf(card),
            children![
                (
                    CardChevron,
                    ImageNode::new(icons.expanded.clone()).with_color(theme::TEXT_DIM),
                    Node {
                        width: px(theme::ICON_SIZE),
                        height: px(theme::ICON_SIZE),
                        flex_shrink: 0.0,
                        ..default()
                    },
                ),
                (
                    Text::new(title),
                    fonts.bold(theme::FONT_SIZE_SMALL),
                    TextColor(theme::TEXT_MAIN),
                ),
            ],
        ))
        .observe(
            move |_: On<PointerClick>, mut collapsed: ResMut<CollapsedComponents>| {
                if !collapsed.0.remove(&card_type) {
                    collapsed.0.insert(card_type.clone());
                }
            },
        );
    commands
        .spawn((
            ComponentCardBody,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                padding: UiRect::all(px(6)),
                ..default()
            },
            ChildOf(card),
        ))
        .id()
}

/// Estructura de las tarjetas: si no cambia, solo se actualizan los valores (research R-23).
type CardsSignature = (Option<Entity>, Vec<(String, Vec<(u8, String)>)>);

fn signature(inspected: &InspectedComponents) -> CardsSignature {
    let components = inspected
        .components
        .iter()
        .map(|view| {
            let fields = view
                .fields
                .iter()
                .map(|field| (field.depth, field.label.clone()))
                .collect();
            (view.type_path.clone(), fields)
        })
        .collect();
    (inspected.entity, components)
}

/// Reconstruye las tarjetas cuando cambia el objeto o la forma de sus componentes. La del
/// `Transform` es fija y no se reconstruye.
fn rebuild_cards(
    mut commands: Commands,
    mut current: Local<Option<CardsSignature>>,
    fonts: Res<EditorFonts>,
    icons: Res<CardIcons>,
    inspected: Res<InspectedComponents>,
    lists: Query<Entity, With<ComponentCardList>>,
) {
    let Ok(list) = lists.single() else {
        return;
    };
    let new_signature = signature(&inspected);
    if current.as_ref() == Some(&new_signature) {
        return;
    }
    commands.entity(list).despawn_related::<Children>();
    let transform = Transform::type_path();
    for (component, view) in inspected.components.iter().enumerate() {
        if view.type_path == transform {
            continue;
        }
        let body = spawn_card(
            &mut commands,
            &fonts,
            &icons,
            list,
            &view.type_path,
            &view.display_name,
        );
        if !view.inspectable {
            commands.spawn((
                Text::new("No inspeccionable"),
                fonts.regular(theme::FONT_SIZE_SMALL),
                TextColor(theme::TEXT_DIM),
                ChildOf(body),
            ));
            continue;
        }
        for (field, row) in view.fields.iter().enumerate() {
            commands.spawn((
                Node {
                    column_gap: px(6),
                    padding: UiRect::left(px(row.depth as f32 * theme::FIELD_INDENT)),
                    ..default()
                },
                ChildOf(body),
                children![
                    (
                        Text::new(row.label.clone()),
                        fonts.regular(theme::FONT_SIZE_SMALL),
                        TextColor(theme::TEXT_DIM),
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                    ),
                    (
                        ComponentFieldText { component, field },
                        Text::new(row.value.clone()),
                        fonts.mono(theme::FONT_SIZE_SMALL),
                        TextColor(theme::TEXT_MAIN),
                    ),
                ],
            ));
        }
    }
    *current = Some(new_signature);
}

/// Actualiza los valores que cambiaron (FR-021).
fn update_field_texts(
    inspected: Res<InspectedComponents>,
    mut texts: Query<(&ComponentFieldText, &mut Text)>,
) {
    for (index, mut text) in &mut texts {
        let Some(value) = inspected
            .components
            .get(index.component)
            .and_then(|view| view.fields.get(index.field))
        else {
            continue;
        };
        if text.0 != value.value {
            text.0.clone_from(&value.value);
        }
    }
}

/// Pliega o despliega cada tarjeta según [`CollapsedComponents`] y ajusta su chevron.
fn apply_collapsed(
    collapsed: Res<CollapsedComponents>,
    icons: Res<CardIcons>,
    cards: Query<&ComponentCard>,
    parents: Query<&ChildOf>,
    mut bodies: Query<(&ChildOf, &mut Node), With<ComponentCardBody>>,
    mut chevrons: Query<(&ChildOf, &mut ImageNode), With<CardChevron>>,
) {
    let is_collapsed = |card: Entity| {
        cards
            .get(card)
            .is_ok_and(|card| collapsed.0.contains(&card.type_path))
    };
    for (card, mut node) in &mut bodies {
        let display = if is_collapsed(card.parent()) {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
    }
    for (header, mut image) in &mut chevrons {
        let Ok(card) = parents.get(header.parent()) else {
            continue;
        };
        let handle = if is_collapsed(card.parent()) {
            &icons.collapsed
        } else {
            &icons.expanded
        };
        if image.image != *handle {
            image.image = handle.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Component, Reflect, Default)]
    #[reflect(Component)]
    struct Speed(f32);

    #[derive(Component, Reflect, Default)]
    #[reflect(Component)]
    struct Inventory {
        items: Vec<u32>,
    }

    #[derive(Component, Reflect, Default)]
    #[reflect(Component)]
    struct Deep {
        a: Level1,
    }

    #[derive(Reflect, Default)]
    struct Level1 {
        b: Level2,
    }

    #[derive(Reflect, Default)]
    struct Level2 {
        c: Level3,
    }

    #[derive(Reflect, Default)]
    struct Level3 {
        d: Level4,
    }

    #[derive(Reflect, Default)]
    struct Level4 {
        value: u8,
        name: String,
    }

    /// Componente sin `Reflect`.
    #[derive(Component)]
    struct Opaque;

    fn world() -> World {
        let mut world = World::new();
        let registry = AppTypeRegistry::default();
        {
            let mut registry = registry.write();
            registry.register::<Transform>();
            registry.register::<Name>();
            registry.register::<Speed>();
            registry.register::<Inventory>();
            registry.register::<Deep>();
        }
        world.insert_resource(registry);
        world
    }

    #[test]
    fn transform_first_then_by_name() {
        let mut world = world();
        let entity = world
            .spawn((
                Speed(0.8),
                Name::new("Planeta"),
                Transform::from_xyz(1.0, 2.0, 3.0),
            ))
            .id();
        let views = inspect_entity(&world, entity);
        // `Transform` añade sus componentes requeridos (`GlobalTransform`, …).
        let names: Vec<&str> = views.iter().map(|v| v.display_name.as_str()).collect();
        assert_eq!(names[0], "Transform");
        let mut rest = names[1..].to_vec();
        rest.sort_unstable();
        assert_eq!(rest, names[1..]);
        assert!(names.contains(&"Name") && names.contains(&"Speed"));
        assert_eq!(views[0].fields[0].label, "translation");
        assert_eq!(views[0].fields[0].value, "(1.00, 2.00, 3.00)");
        let speed = views.iter().find(|v| v.display_name == "Speed").unwrap();
        assert_eq!(speed.fields[0].value, "0.80");
    }

    #[test]
    fn name_uses_its_own_debug() {
        let mut world = world();
        let entity = world.spawn(Name::new("Cubo")).id();
        let fields = &inspect_entity(&world, entity)[0].fields;
        assert_eq!(fields.len(), 1);
        assert!(fields[0].value.contains("Cubo"), "{fields:?}");
        assert!(!fields[0].value.contains("Reflect("));
    }

    #[test]
    fn unreflected_component_is_not_inspectable() {
        let mut world = world();
        let entity = world.spawn((Transform::default(), Opaque)).id();
        let views = inspect_entity(&world, entity);
        let opaque = views.iter().find(|v| v.display_name == "Opaque").unwrap();
        assert!(!opaque.inspectable);
        assert!(opaque.fields.is_empty());
    }

    #[test]
    fn large_lists_are_summarised() {
        let mut world = world();
        let items = (0..1000).collect();
        let entity = world.spawn(Inventory { items }).id();
        let views = inspect_entity(&world, entity);
        assert_eq!(views[0].fields.len(), 1);
        assert_eq!(views[0].fields[0].value, "[1000 elementos]");
    }

    #[test]
    fn deep_nesting_is_cut() {
        let mut world = world();
        let entity = world.spawn(Deep::default()).id();
        let fields = &inspect_entity(&world, entity)[0].fields;
        assert!(fields.iter().all(|field| field.depth <= MAX_DEPTH));
        assert_eq!(fields.last().unwrap().value, "…");
    }
}
