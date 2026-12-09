//! Localizar elementos del editor por su identidad, nunca por coordenadas fijas (research R-31,
//! R-33).

use std::fmt;

use bevy::prelude::*;
use bevy::text::EditableText;
use dragon_editor::hierarchy::HierarchyRow;
use dragon_editor::inspector::components::{ComponentCard, ComponentCardBody};
use dragon_editor::inspector::transform_editor::{Axis, TransformField, TransformProperty};
use dragon_editor::shell::{HierarchyPanel, InspectorPanel, SceneViewport};
use dragon_editor::EditorOnly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Hierarchy,
    Scene,
    Inspector,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// Fila de la Jerarquía del objeto con ese `Name`.
    HierarchyRow(String),
    Panel(Panel),
    /// Campo del Transform en el Inspector.
    Field(TransformField),
    /// Encabezado de la tarjeta del componente (nombre corto: `Mesh3d`, `Transform`…).
    CardHeader(String),
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Target::HierarchyRow(name) => write!(f, "la fila «{name}» de la Jerarquía"),
            Target::Panel(Panel::Hierarchy) => write!(f, "el panel Jerarquía"),
            Target::Panel(Panel::Scene) => write!(f, "la vista de la Escena"),
            Target::Panel(Panel::Inspector) => write!(f, "el panel Inspector"),
            Target::Field(field) => write!(f, "el campo {}", field_name(*field)),
            Target::CardHeader(name) => write!(f, "la tarjeta «{name}»"),
        }
    }
}

pub fn field(property: TransformProperty, axis: Axis) -> TransformField {
    TransformField { property, axis }
}

pub fn field_name(field: TransformField) -> String {
    let property = match field.property {
        TransformProperty::Translation => "posición",
        TransformProperty::Rotation => "rotación",
        TransformProperty::Scale => "escala",
    };
    let axis = match field.axis {
        Axis::X => "X",
        Axis::Y => "Y",
        Axis::Z => "Z",
    };
    format!("{property} {axis}")
}

/// Rectángulo en píxeles lógicos de la ventana.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogicalRect {
    pub center: Vec2,
    pub size: Vec2,
}

/// Convierte el centro y el tamaño de un nodo (píxeles físicos) a lógicos.
pub fn to_logical(
    center_physical: Vec2,
    size_physical: Vec2,
    inverse_scale_factor: f32,
) -> LogicalRect {
    LogicalRect {
        center: center_physical * inverse_scale_factor,
        size: size_physical * inverse_scale_factor,
    }
}

fn node_rect(world: &World, entity: Entity) -> Option<LogicalRect> {
    let node = world.get::<ComputedNode>(entity)?;
    let transform = world.get::<UiGlobalTransform>(entity)?;
    if node.size().x <= 0.0 || node.size().y <= 0.0 || !visible(world, entity) {
        return None;
    }
    Some(to_logical(
        transform.affine().translation,
        node.size(),
        node.inverse_scale_factor(),
    ))
}

/// Un nodo con `Display::None` en él o en un antepasado no se ve.
fn visible(world: &World, entity: Entity) -> bool {
    let mut current = Some(entity);
    while let Some(entity) = current {
        if world
            .get::<Node>(entity)
            .is_some_and(|node| node.display == Display::None)
        {
            return false;
        }
        current = world.get::<ChildOf>(entity).map(ChildOf::parent);
    }
    true
}

/// Objeto de la escena (no del editor) con ese nombre.
pub fn scene_object(world: &mut World, name: &str) -> Result<Entity, String> {
    world
        .query_filtered::<(Entity, &Name), (With<Transform>, Without<EditorOnly>)>()
        .iter(world)
        .find(|(_, n)| n.as_str() == name)
        .map(|(entity, _)| entity)
        .ok_or_else(|| format!("no existe el objeto «{name}» en la escena"))
}

/// Raíz del campo del Transform.
pub fn field_root(world: &mut World, field: TransformField) -> Result<Entity, String> {
    world
        .query::<(Entity, &TransformField)>()
        .iter(world)
        .find(|(_, f)| **f == field)
        .map(|(entity, _)| entity)
        .ok_or_else(|| format!("no se encontró el campo {}", field_name(field)))
}

/// Entidad con el texto editable del campo.
pub fn field_text_entity(world: &mut World, field: TransformField) -> Result<Entity, String> {
    let root = field_root(world, field)?;
    descendants(world, root)
        .into_iter()
        .find(|&entity| world.get::<EditableText>(entity).is_some())
        .ok_or_else(|| format!("el campo {} no tiene texto editable", field_name(field)))
}

pub fn descendants(world: &World, root: Entity) -> Vec<Entity> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(entity) = stack.pop() {
        if let Some(children) = world.get::<Children>(entity) {
            // En orden: el primer hijo queda arriba de la pila.
            for child in children.iter().rev() {
                stack.push(child);
            }
        }
        if entity != root {
            out.push(entity);
        }
    }
    out
}

/// Nombre corto de un tipo: sin rutas de módulos, también dentro de los genéricos.
/// `bevy_pbr::MeshMaterial3d<bevy_pbr::StandardMaterial>` → `MeshMaterial3d<StandardMaterial>`.
pub fn short_type_name(path: &str) -> String {
    let mut out = String::new();
    let mut token = String::new();
    let flush = |token: &mut String, out: &mut String| {
        out.push_str(token.rsplit("::").next().unwrap_or(token));
        token.clear();
    };
    for c in path.chars() {
        if matches!(c, '<' | '>' | ',' | ' ' | '(' | ')' | '[' | ']' | ';' | '&') {
            flush(&mut token, &mut out);
            out.push(c);
        } else {
            token.push(c);
        }
    }
    flush(&mut token, &mut out);
    out
}

/// Tarjetas del Inspector en el orden en que se ven: (entidad, nombre corto).
pub fn cards_in_order(world: &mut World) -> Vec<(Entity, String)> {
    let Some(panel) = world
        .query_filtered::<Entity, With<InspectorPanel>>()
        .iter(world)
        .next()
    else {
        return Vec::new();
    };
    descendants(world, panel)
        .into_iter()
        .filter_map(|entity| {
            let card = world.get::<ComponentCard>(entity)?;
            Some((entity, short_type_name(&card.type_path)))
        })
        .collect()
}

pub fn card(world: &mut World, name: &str) -> Result<Entity, String> {
    cards_in_order(world)
        .into_iter()
        .find(|(_, short)| short == name)
        .map(|(entity, _)| entity)
        .ok_or_else(|| format!("no se encontró la tarjeta «{name}»"))
}

pub fn card_body(world: &mut World, name: &str) -> Result<Entity, String> {
    let card = card(world, name)?;
    descendants(world, card)
        .into_iter()
        .find(|&entity| world.get::<ComponentCardBody>(entity).is_some())
        .ok_or_else(|| format!("la tarjeta «{name}» no tiene cuerpo"))
}

/// Entidad sobre la que se actúa para un objetivo.
pub fn entity_of(world: &mut World, target: &Target) -> Result<Entity, String> {
    match target {
        Target::HierarchyRow(name) => {
            let object = scene_object(world, name)?;
            world
                .query::<(Entity, &HierarchyRow)>()
                .iter(world)
                .find(|(_, row)| row.target == object)
                .map(|(entity, _)| entity)
                .ok_or_else(|| format!("no se encontró {target}"))
        }
        Target::Panel(panel) => {
            let found = match panel {
                Panel::Hierarchy => first_with::<HierarchyPanel>(world),
                Panel::Scene => first_with::<SceneViewport>(world),
                Panel::Inspector => first_with::<InspectorPanel>(world),
            };
            found.ok_or_else(|| format!("no se encontró {target}"))
        }
        Target::Field(field) => field_text_entity(world, *field),
        Target::CardHeader(name) => {
            let card = card(world, name)?;
            world
                .get::<Children>(card)
                .and_then(|children| children.first().copied())
                .ok_or_else(|| format!("la tarjeta «{name}» no tiene encabezado"))
        }
    }
}

fn first_with<T: Component>(world: &mut World) -> Option<Entity> {
    world.query_filtered::<Entity, With<T>>().iter(world).next()
}

/// Parte visible del objetivo dentro de la ventana, en píxeles lógicos. El puntero va al centro
/// de esa parte: un elemento que la ventana corta sigue siendo alcanzable por lo que se ve de él.
pub fn resolve(world: &mut World, target: &Target) -> Result<LogicalRect, String> {
    let entity = entity_of(world, target)?;
    let rect = node_rect(world, entity).ok_or_else(|| format!("{target} no está visible"))?;
    let window = window_size(world).ok_or_else(|| "no hay ventana principal".to_owned())?;
    clip_to_window(rect, window).ok_or_else(|| format!("{target} queda fuera de la ventana"))
}

fn window_size(world: &mut World) -> Option<Vec2> {
    let window = crate::input::primary_window(world)?;
    world.get::<Window>(window).map(|window| window.size())
}

/// Intersección del rectángulo con la ventana `(0,0)–window`; `None` si no se tocan.
pub fn clip_to_window(rect: LogicalRect, window: Vec2) -> Option<LogicalRect> {
    let min = (rect.center - rect.size / 2.0).max(Vec2::ZERO);
    let max = (rect.center + rect.size / 2.0).min(window);
    (max.x > min.x && max.y > min.y).then(|| LogicalRect {
        center: (min + max) / 2.0,
        size: max - min,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logical_rect_divides_by_scale() {
        let rect = to_logical(Vec2::new(300.0, 150.0), Vec2::new(100.0, 40.0), 0.5);
        assert_eq!(rect.center, Vec2::new(150.0, 75.0));
        assert_eq!(rect.size, Vec2::new(50.0, 20.0));
    }

    #[test]
    fn clipping_keeps_the_visible_part() {
        let tall = LogicalRect {
            center: Vec2::new(1110.0, 600.0),
            size: Vec2::new(340.0, 1100.0),
        };
        let visible = clip_to_window(tall, Vec2::new(1280.0, 420.0)).unwrap();
        assert_eq!(visible.center, Vec2::new(1110.0, 235.0));
        assert_eq!(visible.size, Vec2::new(340.0, 370.0));
        let outside = LogicalRect {
            center: Vec2::new(100.0, 900.0),
            size: Vec2::new(10.0, 10.0),
        };
        assert!(clip_to_window(outside, Vec2::new(1280.0, 420.0)).is_none());
    }

    #[test]
    fn short_names_strip_module_paths() {
        assert_eq!(
            short_type_name("bevy_transform::components::transform::Transform"),
            "Transform"
        );
        assert_eq!(
            short_type_name(
                "bevy_pbr::mesh_material::MeshMaterial3d<bevy_pbr::pbr_material::StandardMaterial>"
            ),
            "MeshMaterial3d<StandardMaterial>"
        );
        assert_eq!(short_type_name("Spin"), "Spin");
    }
}
