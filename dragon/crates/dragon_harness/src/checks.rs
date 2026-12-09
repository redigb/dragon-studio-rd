//! Condiciones de las comprobaciones (contrato §2, FR-010).
//!
//! Una condición devuelve `Ok(())` o `Err((esperado, obtenido))`, con textos legibles.

use bevy::prelude::*;
use bevy::text::EditableText;
use dragon_editor::inspector::number_format::parse_number;
use dragon_editor::inspector::transform_editor::{rotation_degrees, TransformField};
use dragon_editor::theme;
use dragon_editor::{EditorHistory, Selection};

use crate::report::format_decimal;
use crate::runner::StepCtx;
use crate::targets;
use dragon_editor::inspector::components::ComponentCard;

pub type CheckResult = Result<(), (String, String)>;
pub type CheckFn = Box<dyn Fn(&mut World, &StepCtx) -> CheckResult + Send + Sync>;

/// Una condición con su descripción.
pub struct Check {
    pub run: CheckFn,
}

impl Check {
    pub fn new(run: impl Fn(&mut World, &StepCtx) -> CheckResult + Send + Sync + 'static) -> Self {
        Self { run: Box::new(run) }
    }

    /// Ambas condiciones.
    pub fn and(self, other: Check) -> Check {
        Check::new(move |world, ctx| {
            (self.run)(world, ctx)?;
            (other.run)(world, ctx)
        })
    }
}

pub fn custom(run: impl Fn(&mut World, &StepCtx) -> CheckResult + Send + Sync + 'static) -> Check {
    Check::new(run)
}

fn fmt2(value: f32) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    format_decimal(f64::from(value), 2)
}

fn not_found(message: String) -> (String, String) {
    ("que exista".into(), message)
}

// ── Transform ──────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformPart {
    Translation,
    RotationDegrees,
    Scale,
}

pub struct VecQuery {
    name: String,
    part: TransformPart,
}

pub fn translation(name: &str) -> VecQuery {
    VecQuery {
        name: name.into(),
        part: TransformPart::Translation,
    }
}

pub fn rotation_deg(name: &str) -> VecQuery {
    VecQuery {
        name: name.into(),
        part: TransformPart::RotationDegrees,
    }
}

pub fn scale(name: &str) -> VecQuery {
    VecQuery {
        name: name.into(),
        part: TransformPart::Scale,
    }
}

pub struct AxisQuery {
    query: VecQuery,
    axis: usize,
}

impl VecQuery {
    pub fn x(self) -> AxisQuery {
        AxisQuery {
            query: self,
            axis: 0,
        }
    }
    pub fn y(self) -> AxisQuery {
        AxisQuery {
            query: self,
            axis: 1,
        }
    }
    pub fn z(self) -> AxisQuery {
        AxisQuery {
            query: self,
            axis: 2,
        }
    }
}

/// Lee una parte del `Transform` de un objeto de la escena.
pub fn read_part(world: &mut World, name: &str, part: TransformPart) -> Result<Vec3, String> {
    let entity = targets::scene_object(world, name)?;
    let transform = world
        .get::<Transform>(entity)
        .ok_or_else(|| format!("«{name}» no tiene Transform"))?;
    Ok(match part {
        TransformPart::Translation => transform.translation,
        TransformPart::RotationDegrees => rotation_degrees(transform.rotation),
        TransformPart::Scale => transform.scale,
    })
}

impl AxisQuery {
    fn label(&self) -> String {
        let part = match self.query.part {
            TransformPart::Translation => "posición",
            TransformPart::RotationDegrees => "rotación",
            TransformPart::Scale => "escala",
        };
        format!(
            "{} {} {}",
            part,
            ["X", "Y", "Z"][self.axis],
            self.query.name
        )
    }

    pub fn approx(self, expected: f32) -> Check {
        let tolerance = match self.query.part {
            TransformPart::RotationDegrees => 0.05,
            _ => 0.005,
        };
        self.approx_tol(expected, tolerance)
    }

    pub fn approx_tol(self, expected: f32, tolerance: f32) -> Check {
        Check::new(move |world, _| {
            let value = read_part(world, &self.query.name, self.query.part).map_err(not_found)?;
            let actual = value[self.axis];
            if (actual - expected).abs() <= tolerance {
                Ok(())
            } else {
                Err((
                    format!("{} = {}", self.label(), fmt2(expected)),
                    format!("{} = {}", self.label(), fmt2(actual)),
                ))
            }
        })
    }

    /// Igual al valor guardado con `remember_part` bajo `key`.
    pub fn equals_remembered(self, key: &str) -> Check {
        let key = key.to_owned();
        Check::new(move |world, ctx| {
            let Some(expected) = ctx.recall::<f32>(&key) else {
                return Err((format!("un valor guardado «{key}»"), "nada guardado".into()));
            };
            let value = read_part(world, &self.query.name, self.query.part).map_err(not_found)?;
            let actual = value[self.axis];
            let tolerance = 0.005_f32.max(expected.abs() * 1e-4);
            if (actual - expected).abs() <= tolerance {
                Ok(())
            } else {
                Err((
                    format!("{} = {} (valor guardado)", self.label(), fmt2(expected)),
                    format!("{} = {}", self.label(), fmt2(actual)),
                ))
            }
        })
    }

    /// Distinto (y mayor si `greater`) que el valor guardado bajo `key`.
    pub fn changed_from_remembered(self, key: &str, greater: bool) -> Check {
        let key = key.to_owned();
        Check::new(move |world, ctx| {
            let Some(before) = ctx.recall::<f32>(&key) else {
                return Err((format!("un valor guardado «{key}»"), "nada guardado".into()));
            };
            let value = read_part(world, &self.query.name, self.query.part).map_err(not_found)?;
            let actual = value[self.axis];
            let ok = if greater {
                actual > before + 0.005
            } else {
                (actual - before).abs() > 0.005
            };
            if ok {
                Ok(())
            } else {
                let relation = if greater { "mayor que" } else { "distinto de" };
                Err((
                    format!("{} {relation} {}", self.label(), fmt2(before)),
                    format!("{} = {}", self.label(), fmt2(actual)),
                ))
            }
        })
    }

    /// Guarda el valor actual bajo `key` (para usar con `remember`).
    pub fn read(&self, world: &mut World) -> Option<f32> {
        read_part(world, &self.query.name, self.query.part)
            .ok()
            .map(|v| v[self.axis])
    }
}

// ── Selección ──────────────────────────────────────────────────────────────────────────────

fn selected_name(world: &World) -> Option<String> {
    let entity = world.get_resource::<Selection>()?.entity?;
    Some(
        world
            .get::<Name>(entity)
            .map(|name| name.as_str().to_owned())
            .unwrap_or_else(|| format!("{entity}")),
    )
}

pub fn selected(name: &str) -> Check {
    let name = name.to_owned();
    Check::new(move |world, _| {
        let actual = selected_name(world);
        if actual.as_deref() == Some(name.as_str()) {
            Ok(())
        } else {
            Err((
                format!("seleccionado «{name}»"),
                actual.map_or("nada seleccionado".into(), |n| {
                    format!("seleccionado «{n}»")
                }),
            ))
        }
    })
}

pub fn nothing_selected() -> Check {
    Check::new(|world, _| match selected_name(world) {
        None => Ok(()),
        Some(name) => Err(("nada seleccionado".into(), format!("seleccionado «{name}»"))),
    })
}

// ── Campos ─────────────────────────────────────────────────────────────────────────────────

pub fn read_field_text(world: &mut World, field: TransformField) -> Result<String, String> {
    let entity = targets::field_text_entity(world, field)?;
    Ok(world
        .get::<EditableText>(entity)
        .map(|text| text.value().to_string())
        .unwrap_or_default())
}

/// El campo muestra exactamente `expected`.
pub fn field_text(field: TransformField, expected: &str) -> Check {
    let expected = expected.to_owned();
    Check::new(move |world, _| {
        let actual = read_field_text(world, field).map_err(not_found)?;
        let name = targets::field_name(field);
        if actual == expected {
            Ok(())
        } else {
            Err((
                format!("{name} muestra «{expected}»"),
                format!("{name} muestra «{actual}»"),
            ))
        }
    })
}

/// El texto del campo, leído como número, vale `expected` (admite `1.50`, `1.5`, `90°`).
pub fn field_value(field: TransformField, expected: f32) -> Check {
    Check::new(move |world, _| {
        let text = read_field_text(world, field).map_err(not_found)?;
        let name = targets::field_name(field);
        match parse_number(&text) {
            Some(value) if (value - expected).abs() <= 0.005 => Ok(()),
            _ => Err((
                format!("{name} muestra {}", fmt2(expected)),
                format!("{name} muestra «{text}»"),
            )),
        }
    })
}

pub fn field_warning(field: TransformField, expected: bool) -> Check {
    Check::new(move |world, _| {
        let root = targets::field_root(world, field).map_err(not_found)?;
        let warned = world
            .get::<Outline>(root)
            .is_some_and(|outline| outline.color == theme::WARNING);
        let name = targets::field_name(field);
        let describe = |on: bool| {
            if on {
                format!("{name} con el aviso de color")
            } else {
                format!("{name} sin aviso")
            }
        };
        if warned == expected {
            Ok(())
        } else {
            Err((describe(expected), describe(warned)))
        }
    })
}

// ── Historial ──────────────────────────────────────────────────────────────────────────────

pub fn history_lens(world: &World) -> (usize, usize) {
    world
        .get_resource::<EditorHistory>()
        .map_or((0, 0), |history| (history.undo_len(), history.redo_len()))
}

pub fn undo_len(expected: usize) -> Check {
    Check::new(move |world, _| {
        let (actual, _) = history_lens(world);
        if actual == expected {
            Ok(())
        } else {
            Err((
                format!("{expected} cambios para deshacer"),
                format!("{actual} cambios para deshacer"),
            ))
        }
    })
}

pub fn redo_len(expected: usize) -> Check {
    Check::new(move |world, _| {
        let (_, actual) = history_lens(world);
        if actual == expected {
            Ok(())
        } else {
            Err((
                format!("{expected} cambios para rehacer"),
                format!("{actual} cambios para rehacer"),
            ))
        }
    })
}

// ── Tarjetas ───────────────────────────────────────────────────────────────────────────────

fn card_names(world: &mut World) -> Vec<String> {
    targets::cards_in_order(world)
        .into_iter()
        .map(|(_, name)| name)
        .collect()
}

pub fn card_first(name: &str) -> Check {
    let name = name.to_owned();
    Check::new(move |world, _| {
        let names = card_names(world);
        if names.first() == Some(&name) {
            Ok(())
        } else {
            Err((
                format!("primera tarjeta «{name}»"),
                format!("tarjetas: {}", names.join(", ")),
            ))
        }
    })
}

/// Todas esas tarjetas están presentes (puede haber más).
pub fn cards_include(expected: &[&str]) -> Check {
    let expected: Vec<String> = expected.iter().map(|s| (*s).to_owned()).collect();
    Check::new(move |world, _| {
        let names = card_names(world);
        let missing: Vec<&String> = expected.iter().filter(|e| !names.contains(e)).collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err((
                format!("tarjetas que incluyan: {}", expected.join(", ")),
                format!(
                    "faltan: {} · hay: {}",
                    missing
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                    names.join(", ")
                ),
            ))
        }
    })
}

pub fn is_card_collapsed(world: &mut World, name: &str) -> Result<bool, String> {
    let body = targets::card_body(world, name)?;
    Ok(world
        .get::<Node>(body)
        .is_some_and(|node| node.display == Display::None))
}

pub fn card_collapsed(name: &str, expected: bool) -> Check {
    let name = name.to_owned();
    Check::new(move |world, _| {
        let actual = is_card_collapsed(world, &name).map_err(not_found)?;
        let describe = |c: bool| {
            if c {
                format!("«{name}» plegada")
            } else {
                format!("«{name}» desplegada")
            }
        };
        if actual == expected {
            Ok(())
        } else {
            Err((describe(expected), describe(actual)))
        }
    })
}

/// Todos los textos dentro del cuerpo de una tarjeta, unidos.
pub fn card_text(world: &mut World, name: &str) -> Result<String, String> {
    let body = targets::card_body(world, name)?;
    let texts: Vec<String> = targets::descendants(world, body)
        .into_iter()
        .filter_map(|entity| world.get::<Text>(entity).map(|text| text.0.clone()))
        .collect();
    Ok(texts.join(" | "))
}

/// Quickstart 002, historia 3, paso 4: un componente sin reflexión aparece con la nota
/// «No inspeccionable». Una tarjeta solo puede quedar vacía si su tipo está registrado y no tiene
/// campos (un marcador como `TransformTreeChanged`).
pub fn unreflected_cards_say_so() -> Check {
    Check::new(|world, _| {
        let cards: Vec<(Entity, String)> = targets::cards_in_order(world);
        let mut wrong = Vec::new();
        for (entity, name) in cards {
            if name == "Transform" {
                continue;
            }
            let type_path = world
                .get::<ComponentCard>(entity)
                .map(|card| card.type_path.clone())
                .unwrap_or_default();
            let text = card_text(world, &name).unwrap_or_default();
            let registered = world
                .get_resource::<AppTypeRegistry>()
                .and_then(|registry| {
                    let registry = registry.read();
                    registry
                        .get_with_type_path(&type_path)
                        .map(|registration| field_count(registration.type_info()))
                });
            let ok = match registered {
                // No registrado: tiene que decirlo.
                None => text.contains("No inspeccionable"),
                // Registrado sin campos: puede quedar vacía.
                Some(0) => true,
                // Registrado con campos: tiene que mostrar algo.
                Some(_) => !text.trim().is_empty(),
            };
            if !ok {
                wrong.push(name);
            }
        }
        if wrong.is_empty() {
            Ok(())
        } else {
            Err((
                "componentes sin reflexión con la nota «No inspeccionable» y el resto con valores"
                    .into(),
                format!("incorrectas: {}", wrong.join(", ")),
            ))
        }
    })
}

fn field_count(info: &bevy::reflect::TypeInfo) -> usize {
    use bevy::reflect::TypeInfo;
    match info {
        TypeInfo::Struct(info) => info.field_len(),
        TypeInfo::TupleStruct(info) => info.field_len(),
        TypeInfo::Tuple(info) => info.field_len(),
        // Enums, listas, mapas, valores opacos: algo se muestra.
        _ => 1,
    }
}

/// El texto de la tarjeta cambió respecto del guardado bajo `key` (con `remember_card_text`).
pub fn card_text_changed(name: &str, key: &str) -> Check {
    let name = name.to_owned();
    let key = key.to_owned();
    Check::new(move |world, ctx| {
        let Some(before) = ctx.recall::<String>(&key) else {
            return Err((format!("un texto guardado «{key}»"), "nada guardado".into()));
        };
        let now = card_text(world, &name).map_err(not_found)?;
        if now != before {
            Ok(())
        } else {
            Err((
                format!("los valores de «{name}» cambian solos"),
                format!("siguen en «{now}»"),
            ))
        }
    })
}

// ── Registro ───────────────────────────────────────────────────────────────────────────────

pub fn no_log_problems() -> Check {
    Check::new(|_, ctx| {
        let count = ctx.log_problems.load(std::sync::atomic::Ordering::Relaxed);
        if count == 0 {
            Ok(())
        } else {
            Err((
                "ningún aviso ni error en el registro".into(),
                format!("{count} avisos o errores"),
            ))
        }
    })
}
