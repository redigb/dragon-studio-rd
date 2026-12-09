//! `ScenarioBuilder`: acciones de alto nivel para escribir escenarios (contrato §2).
//!
//! Cada acción añade uno o varios pasos primitivos. Las acciones no llevan etiqueta y, si fallan,
//! terminan el escenario (su fallo se atribuye a la siguiente comprobación). Las comprobaciones
//! llevan etiqueta (`H1.2`), aparecen en el informe y, si fallan, el escenario sigue.

use std::time::Duration;

use bevy::prelude::*;
use dragon_editor::inspector::transform_editor::TransformField;

use crate::checks::{card_text, AxisQuery, Check};
use crate::input::{self, SimKey};
use crate::report::Outcome;
use crate::runner::{Step, StepCtx, StepLabel, StepStatus};
use crate::targets::{self, Target};

/// Frames entre cambios de entrada, para que cada sistema vea cada cambio por separado.
const SETTLE_FRAMES: u32 = 2;

#[derive(Default)]
pub struct ScenarioBuilder {
    steps: Vec<Step>,
}

impl ScenarioBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn into_steps(self) -> Vec<Step> {
        self.steps
    }

    fn push(
        &mut self,
        what: impl Into<String>,
        run: impl FnMut(&mut World, &mut StepCtx) -> StepStatus + Send + Sync + 'static,
    ) -> &mut Self {
        self.steps.push(Step::new(what, Box::new(run)));
        self
    }

    fn last(&mut self) -> &mut Step {
        self.steps.last_mut().expect("no hay pasos")
    }

    /// Pide una captura al terminar el último paso.
    pub fn capture(&mut self) -> &mut Self {
        self.last().capture = true;
        self
    }

    /// Cambia el límite de tiempo del último paso.
    pub fn timeout(&mut self, timeout: Duration) -> &mut Self {
        self.last().timeout = timeout;
        self
    }

    // ── Esperas ─────────────────────────────────────────────────────────────────────────────

    pub fn wait_frames(&mut self, frames: u32) -> &mut Self {
        self.push(format!("esperar {frames} frames"), move |_, ctx| {
            if ctx.calls + 1 >= frames {
                StepStatus::Done
            } else {
                StepStatus::Pending
            }
        })
    }

    pub fn wait_until(
        &mut self,
        what: &str,
        condition: impl Fn(&mut World) -> bool + Send + Sync + 'static,
    ) -> &mut Self {
        let what = what.to_owned();
        self.push(what.clone(), move |world, _| {
            if condition(world) {
                StepStatus::Done
            } else {
                StepStatus::Pending
            }
        })
    }

    // ── Puntero ─────────────────────────────────────────────────────────────────────────────

    pub fn move_to(&mut self, target: Target) -> &mut Self {
        self.push(
            format!("llevar el puntero a {target}"),
            move |world, ctx| {
                match targets::resolve(world, &target) {
                    Ok(rect) => {
                        input::move_pointer(world, ctx, rect.center);
                        StepStatus::Done
                    }
                    Err(err) if ctx.calls < 30 => {
                        // La UI puede tardar unos frames en construirse tras un cambio.
                        let _ = err;
                        StepStatus::Pending
                    }
                    Err(err) => StepStatus::failed(format!("llegar a {target}"), err),
                }
            },
        )
        .wait_frames(SETTLE_FRAMES)
    }

    fn button(&mut self, button: MouseButton, pressed: bool) -> &mut Self {
        let verb = if pressed { "pulsar" } else { "soltar" };
        self.push(format!("{verb} {button:?}"), move |world, _| {
            input::mouse_button(world, button, pressed);
            StepStatus::Done
        })
        .wait_frames(SETTLE_FRAMES)
    }

    pub fn click_with(&mut self, button: MouseButton, target: Target) -> &mut Self {
        self.move_to(target)
            .button(button, true)
            .button(button, false)
    }

    pub fn click(&mut self, target: Target) -> &mut Self {
        self.click_with(MouseButton::Left, target)
    }

    pub fn click_hierarchy_row(&mut self, name: &str) -> &mut Self {
        self.click(Target::HierarchyRow(name.to_owned()))
    }

    /// Pulsa sobre `target`, mueve `delta` píxeles repartidos en `frames` frames y suelta.
    pub fn drag(
        &mut self,
        button: MouseButton,
        target: Target,
        delta: Vec2,
        frames: u32,
    ) -> &mut Self {
        let frames = frames.max(1);
        self.move_to(target.clone()).button(button, true);
        self.push(
            format!("arrastrar {delta} sobre {target}"),
            move |world, ctx| {
                let step = delta / frames as f32;
                let next = ctx.pointer + step;
                input::move_pointer(world, ctx, next);
                if ctx.calls + 1 >= frames {
                    StepStatus::Done
                } else {
                    StepStatus::Pending
                }
            },
        )
        .wait_frames(SETTLE_FRAMES)
        .button(button, false)
    }

    /// Mueve el puntero a `target` y gira la rueda `lines` líneas.
    pub fn wheel(&mut self, target: Target, lines: f32) -> &mut Self {
        self.move_to(target);
        self.push(
            format!("girar la rueda {lines} líneas"),
            move |world, _| {
                input::wheel(world, lines);
                StepStatus::Done
            },
        )
        .wait_frames(SETTLE_FRAMES)
    }

    // ── Teclado ─────────────────────────────────────────────────────────────────────────────

    fn key_event(&mut self, key: SimKey, pressed: bool) -> &mut Self {
        let verb = if pressed { "pulsar" } else { "soltar" };
        self.push(format!("{verb} {:?}", key.code), move |world, _| {
            input::key(world, &key, pressed);
            StepStatus::Done
        })
        .wait_frames(1)
    }

    /// Pulsa y suelta una tecla.
    pub fn key(&mut self, key: SimKey) -> &mut Self {
        self.key_event(key.clone(), true)
            .key_event(key, false)
            .wait_frames(SETTLE_FRAMES)
    }

    pub fn enter(&mut self) -> &mut Self {
        self.key(SimKey::enter())
    }

    pub fn escape(&mut self) -> &mut Self {
        self.key(SimKey::escape())
    }

    /// Combinación: modificadores pulsados en orden, la tecla, y se sueltan en orden inverso.
    pub fn chord(&mut self, modifiers: &[SimKey], key: SimKey) -> &mut Self {
        for modifier in modifiers {
            self.key_event(modifier.clone(), true);
        }
        self.key_event(key.clone(), true).key_event(key, false);
        for modifier in modifiers.iter().rev() {
            self.key_event(modifier.clone(), false);
        }
        self.wait_frames(SETTLE_FRAMES)
    }

    pub fn ctrl(&mut self, letter: char) -> &mut Self {
        let key = SimKey::letter(letter).expect("letra sin tecla");
        self.chord(&[SimKey::ctrl()], key)
    }

    pub fn ctrl_shift(&mut self, letter: char) -> &mut Self {
        let key = SimKey::letter(letter).expect("letra sin tecla");
        self.chord(&[SimKey::ctrl(), SimKey::shift()], key)
    }

    /// Escribe en lo que tenga el foco, carácter a carácter.
    pub fn type_text(&mut self, text: &str) -> &mut Self {
        for c in text.chars() {
            let key = SimKey::character(c).unwrap_or_else(|| panic!("sin tecla para {c:?}"));
            self.key_event(key.clone(), true).key_event(key, false);
        }
        self.wait_frames(SETTLE_FRAMES)
    }

    /// Clic en el campo para editarlo, selecciona todo y escribe `text` (sin confirmar).
    pub fn type_into(&mut self, field: TransformField, text: &str) -> &mut Self {
        self.click(Target::Field(field))
            .wait_frames(SETTLE_FRAMES)
            .ctrl('a')
            .type_text(text)
    }

    /// Clic en el encabezado de la tarjeta del componente.
    pub fn toggle_card(&mut self, name: &str) -> &mut Self {
        self.click(Target::CardHeader(name.to_owned()))
    }

    pub fn set_window_size(&mut self, width: f32, height: f32) -> &mut Self {
        self.push(
            format!("cambiar la ventana a {width} × {height}"),
            move |world, _| {
                let Some(window) = input::primary_window(world) else {
                    return StepStatus::failed("una ventana", "no hay ventana principal");
                };
                if let Some(mut window) = world.get_mut::<Window>(window) {
                    window.resolution.set(width, height);
                }
                StepStatus::Done
            },
        )
        .wait_frames(10)
    }

    // ── Memoria ─────────────────────────────────────────────────────────────────────────────

    /// Guarda el valor actual de un eje del `Transform` bajo `key`.
    pub fn remember_part(&mut self, key: &str, query: AxisQuery) -> &mut Self {
        let key = key.to_owned();
        self.push(
            format!("guardar «{key}»"),
            move |world, ctx| match query.read(world) {
                Some(value) => {
                    ctx.remember(&key, value);
                    StepStatus::Done
                }
                None => StepStatus::failed(format!("leer «{key}»"), "no se pudo leer el valor"),
            },
        )
    }

    /// Guarda el texto del cuerpo de una tarjeta bajo `key`.
    pub fn remember_card_text(&mut self, key: &str, card: &str) -> &mut Self {
        let key = key.to_owned();
        let card = card.to_owned();
        self.push(
            format!("guardar el texto de «{card}»"),
            move |world, ctx| match card_text(world, &card) {
                Ok(text) => {
                    ctx.remember(&key, text);
                    StepStatus::Done
                }
                Err(err) => StepStatus::failed(format!("leer la tarjeta «{card}»"), err),
            },
        )
    }

    /// Guarda cualquier valor calculado a partir del mundo.
    pub fn remember<T: Send + Sync + 'static>(
        &mut self,
        key: &str,
        read: impl Fn(&mut World) -> Option<T> + Send + Sync + 'static,
    ) -> &mut Self {
        let key = key.to_owned();
        self.push(format!("guardar «{key}»"), move |world, ctx| {
            match read(world) {
                Some(value) => {
                    ctx.memory.insert(key.clone(), Box::new(value));
                    StepStatus::Done
                }
                None => StepStatus::failed(format!("leer «{key}»"), "no se pudo leer el valor"),
            }
        })
    }

    /// Guarda la cámara del editor bajo `key`.
    pub fn remember_camera(&mut self, key: &str) -> &mut Self {
        self.remember(key, crate::checks::read_camera)
    }

    /// Guarda el contador de avisos y errores del registro bajo `key`.
    pub fn mark_log(&mut self, key: &str) -> &mut Self {
        let key = key.to_owned();
        self.push(format!("marcar el registro «{key}»"), move |_, ctx| {
            let count = ctx.log_problems.load(std::sync::atomic::Ordering::Relaxed);
            ctx.remember(&key, count);
            StepStatus::Done
        })
    }

    // ── Métricas ────────────────────────────────────────────────────────────────────────────

    /// Mide los FPS medios durante `window` tras `warmup`, sin capturas en el intervalo (R-36).
    /// Registra la métrica y un paso etiquetado que falla solo si los FPS no llegan al mínimo
    /// aceptable (D-16).
    pub fn measure_fps(
        &mut self,
        id: &str,
        description: &str,
        warmup: Duration,
        window: Duration,
    ) -> &mut Self {
        let name = description.to_owned();
        let mut start: Option<std::time::Instant> = None;
        let mut frames: u32 = 0;
        let mut second_start: Option<std::time::Instant> = None;
        let mut second_frames: u32 = 0;
        let mut worst: Option<f64> = None;
        self.push(description, move |_, ctx| {
            let now = std::time::Instant::now();
            let started = *start.get_or_insert(now);
            let elapsed = now - started;
            if elapsed < warmup {
                return StepStatus::Pending;
            }
            let measured = elapsed - warmup;
            let second = *second_start.get_or_insert(now);
            frames += 1;
            second_frames += 1;
            if now - second >= Duration::from_secs(1) {
                let fps = f64::from(second_frames) / (now - second).as_secs_f64();
                worst = Some(worst.map_or(fps, |w: f64| w.min(fps)));
                second_start = Some(now);
                second_frames = 0;
            }
            if measured < window {
                return StepStatus::Pending;
            }
            let fps = f64::from(frames) / measured.as_secs_f64();
            let metric = crate::report::Metric::fps(&name, fps);
            let verdict = metric.verdict;
            ctx.metrics.push(metric);
            let worst = worst.unwrap_or(fps);
            if verdict == crate::report::Verdict::Fail {
                StepStatus::failed(
                    "al menos 30 FPS",
                    format!("{fps:.0} FPS de media (peor segundo: {worst:.0})"),
                )
            } else {
                StepStatus::Done
            }
        })
        .labeled(id, description)
        .timeout(warmup + window + Duration::from_secs(5))
    }

    // ── Comprobaciones ──────────────────────────────────────────────────────────────────────

    fn labeled(&mut self, id: &str, description: &str) -> &mut Self {
        let step = self.last();
        step.label = Some(StepLabel {
            id: id.into(),
            description: description.into(),
        });
        step.fatal = false;
        self
    }

    /// Evalúa la condición una vez, tras esperar un frame.
    pub fn check(&mut self, id: &str, description: &str, check: Check) -> &mut Self {
        self.wait_frames(1);
        self.push(description, move |world, ctx| {
            match (check.run)(world, ctx) {
                Ok(()) => StepStatus::Done,
                Err((expected, actual)) => StepStatus::Failed { expected, actual },
            }
        })
        .labeled(id, description)
    }

    /// Reintenta la condición cada frame hasta que se cumpla o se agote el tiempo; si se agota,
    /// informa el último esperado/obtenido.
    pub fn check_eventually(&mut self, id: &str, description: &str, check: Check) -> &mut Self {
        let deadline = crate::runner::DEFAULT_TIMEOUT - Duration::from_millis(100);
        let mut started: Option<std::time::Instant> = None;
        self.push(description, move |world, ctx| {
            let started = *started.get_or_insert_with(std::time::Instant::now);
            match (check.run)(world, ctx) {
                Ok(()) => StepStatus::Done,
                Err((expected, actual)) => {
                    if started.elapsed() >= deadline {
                        StepStatus::Failed { expected, actual }
                    } else {
                        StepStatus::Pending
                    }
                }
            }
        })
        .labeled(id, description)
    }

    /// Un paso que no se automatiza, con su motivo (FR-022).
    pub fn not_automated(&mut self, id: &str, description: &str, reason: &str) -> &mut Self {
        self.push(description, |_, _| StepStatus::Done)
            .labeled(id, description);
        self.last().preset = Some(Outcome::NotAutomated {
            reason: reason.into(),
        });
        self
    }
}
