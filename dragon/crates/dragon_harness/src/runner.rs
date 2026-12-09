//! Núcleo de ejecución dentro del proceso hijo (research R-34, data-model `Step`/`StepCtx`).
//!
//! Un sistema exclusivo en `First` ejecuta el paso actual cada frame. Un paso `Pending` vuelve a
//! llamarse el frame siguiente hasta su límite de tiempo. Los fallos de comprobaciones no detienen
//! el escenario; los de acciones sí (los pasos siguientes dependerían de un estado desconocido).

use std::any::Any;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy::app::AppExit;
use bevy::ecs::message::MessageUpdateSystems;
use bevy::prelude::*;
use bevy::window::WindowFocused;

use crate::capture;
use crate::metrics::StartupProbe;
use crate::report::{Metric, Outcome, ScenarioResult, StepResult};

/// Límite de tiempo por defecto de un paso (FR-011).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

/// Resultado de una llamada a un paso.
#[derive(Debug, Clone, PartialEq)]
pub enum StepStatus {
    /// Volver a llamar el frame siguiente.
    Pending,
    Done,
    Failed {
        expected: String,
        actual: String,
    },
}

impl StepStatus {
    pub fn failed(expected: impl Into<String>, actual: impl Into<String>) -> Self {
        Self::Failed {
            expected: expected.into(),
            actual: actual.into(),
        }
    }
}

pub type StepFn = Box<dyn FnMut(&mut World, &mut StepCtx) -> StepStatus + Send + Sync>;

/// Paso que aparece en el informe.
#[derive(Debug, Clone)]
pub struct StepLabel {
    pub id: String,
    pub description: String,
}

pub struct Step {
    /// Solo los pasos que aparecen en el informe.
    pub label: Option<StepLabel>,
    /// Qué hace el paso, para los mensajes de error de las acciones.
    pub what: String,
    pub run: StepFn,
    pub timeout: Duration,
    pub capture: bool,
    /// Si falla, el escenario termina.
    pub fatal: bool,
    /// Paso etiquetado al que se atribuye el fallo de este paso (el siguiente etiquetado).
    pub owner: Option<StepLabel>,
    /// Un resultado ya decidido al construir el escenario (p. ej. "no automatizado").
    pub preset: Option<Outcome>,
}

impl Step {
    pub fn new(what: impl Into<String>, run: StepFn) -> Self {
        Self {
            label: None,
            what: what.into(),
            run,
            timeout: DEFAULT_TIMEOUT,
            capture: false,
            fatal: true,
            owner: None,
            preset: None,
        }
    }
}

/// Estado compartido por los pasos de un escenario.
pub struct StepCtx {
    /// Posición lógica actual del puntero simulado.
    pub pointer: Vec2,
    /// Llamadas al paso actual (0 en la primera).
    pub calls: u32,
    /// Valores guardados por pasos anteriores.
    pub memory: HashMap<String, Box<dyn Any + Send + Sync>>,
    /// Eventos `ERROR`/`WARN` del registro desde que empezó el escenario (R-39).
    pub log_problems: Arc<AtomicUsize>,
    /// Métricas que registran los pasos.
    pub metrics: Vec<Metric>,
    /// Carpeta del escenario (capturas).
    pub out_dir: PathBuf,
}

impl StepCtx {
    pub fn remember<T: Any + Send + Sync>(&mut self, key: &str, value: T) {
        self.memory.insert(key.to_owned(), Box::new(value));
    }

    pub fn recall<T: Any + Send + Sync + Clone>(&self, key: &str) -> Option<T> {
        self.memory.get(key)?.downcast_ref::<T>().cloned()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Esperando a que la interfaz esté completa.
    Starting,
    Running,
    /// Esperando la captura del paso anterior.
    Capturing,
    /// Pausa entre pasos (`--step-delay`).
    Delaying,
    Finished,
}

/// Opciones del proceso hijo.
#[derive(Debug, Clone)]
pub struct RunOptions {
    pub out_dir: PathBuf,
    pub keep_open: bool,
    pub step_delay: Duration,
    /// Instante de lanzamiento del proceso, en ms desde la época Unix, si lo pasó el coordinador.
    pub launched_at_ms: Option<u128>,
}

#[derive(Resource)]
pub struct Runner {
    steps: Vec<Step>,
    index: usize,
    phase: Phase,
    step_started: Instant,
    phase_until: Option<Instant>,
    capture_done: Option<(Arc<AtomicBool>, PathBuf, Instant)>,
    pub ctx: StepCtx,
    pub result: ScenarioResult,
    options: RunOptions,
    startup: StartupProbe,
    focus_warned: bool,
}

impl Runner {
    pub fn new(
        scenario_id: &str,
        title: &str,
        steps: Vec<Step>,
        options: RunOptions,
        log_problems: Arc<AtomicUsize>,
    ) -> Self {
        Self {
            steps: assign_owners(steps),
            index: 0,
            phase: Phase::Starting,
            step_started: Instant::now(),
            phase_until: None,
            capture_done: None,
            ctx: StepCtx {
                pointer: Vec2::ZERO,
                calls: 0,
                memory: HashMap::new(),
                log_problems,
                metrics: Vec::new(),
                out_dir: options.out_dir.clone(),
            },
            result: ScenarioResult::new(scenario_id, title),
            startup: StartupProbe::new(options.launched_at_ms),
            options,
            focus_warned: false,
        }
    }

    fn write_result(&self) {
        let path = self.options.out_dir.join("resultado.json");
        let mut result = self.result.clone();
        result.metrics = self.ctx.metrics.clone();
        match serde_json::to_string_pretty(&result) {
            Ok(json) => {
                if let Err(err) = std::fs::write(&path, json) {
                    error!("no se pudo escribir {}: {err}", path.display());
                }
            }
            Err(err) => error!("no se pudo serializar el resultado: {err}"),
        }
    }

    fn record(&mut self, result: StepResult) {
        self.result.steps.push(result);
        // Resultado parcial en disco: si el proceso muere, el coordinador conserva lo hecho.
        self.write_result();
    }
}

/// Cada paso sin etiqueta se atribuye al siguiente paso etiquetado (el que prepara).
fn assign_owners(mut steps: Vec<Step>) -> Vec<Step> {
    let mut next: Option<StepLabel> = None;
    for step in steps.iter_mut().rev() {
        if let Some(label) = &step.label {
            next = Some(label.clone());
        } else {
            step.owner = next.clone();
        }
    }
    steps
}

pub struct HarnessPlugin;

impl Plugin for HarnessPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(First, run_steps.after(MessageUpdateSystems))
            .add_systems(Last, watch_focus);
    }
}

/// Si la ventana gana el foco, la entrada real pudo interferir (R-30).
fn watch_focus(mut focus: MessageReader<WindowFocused>, runner: Option<ResMut<Runner>>) {
    let gained = focus.read().any(|event| event.focused);
    if gained
        && let Some(mut runner) = runner
        && !runner.focus_warned
    {
        runner.focus_warned = true;
        runner
            .result
            .warnings
            .push("la ventana ganó el foco: la entrada real pudo interferir".into());
    }
}

fn run_steps(world: &mut World) {
    if !world.contains_resource::<Runner>() {
        return;
    }
    world.resource_scope(|world, mut runner: Mut<Runner>| {
        let runner = &mut *runner;
        match runner.phase {
            Phase::Starting => {
                if let Some(seconds) = runner.startup.poll(world) {
                    runner.ctx.metrics.push(Metric::startup(seconds));
                    runner.phase = Phase::Running;
                    runner.step_started = Instant::now();
                    runner.ctx.calls = 0;
                }
            }
            Phase::Running => run_current(world, runner),
            Phase::Capturing => {
                let Some((done, path, started)) = &runner.capture_done else {
                    runner.phase = Phase::Running;
                    return;
                };
                if done.load(Ordering::Acquire) && path.exists() {
                    runner.capture_done = None;
                    after_step(runner);
                } else if started.elapsed() > DEFAULT_TIMEOUT {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    runner
                        .result
                        .warnings
                        .push(format!("captura no disponible: {name}"));
                    if let Some(last) = runner.result.steps.last_mut() {
                        last.screenshot = None;
                    }
                    runner.capture_done = None;
                    after_step(runner);
                }
            }
            Phase::Delaying => {
                if runner
                    .phase_until
                    .is_none_or(|until| Instant::now() >= until)
                {
                    runner.phase_until = None;
                    begin_next(runner);
                }
            }
            Phase::Finished => {}
        }
    });
}

fn run_current(world: &mut World, runner: &mut Runner) {
    if runner.index >= runner.steps.len() {
        finish(world, runner);
        return;
    }
    let step = &mut runner.steps[runner.index];

    if let Some(outcome) = step.preset.clone() {
        let label = step.label.clone().unwrap_or_else(|| StepLabel {
            id: "?".into(),
            description: step.what.clone(),
        });
        runner.record(StepResult::with_outcome(
            &label.id,
            &label.description,
            outcome,
        ));
        runner.index += 1;
        begin_next(runner);
        return;
    }

    let status = (step.run)(world, &mut runner.ctx);
    runner.ctx.calls += 1;
    let elapsed = runner.step_started.elapsed();
    let status = match status {
        StepStatus::Pending if elapsed > step.timeout => StepStatus::failed(
            step.what.clone(),
            format!("tiempo agotado ({} s)", step.timeout.as_secs()),
        ),
        other => other,
    };
    let duration_ms = elapsed.as_millis() as u64;
    let step = &runner.steps[runner.index];

    match status {
        StepStatus::Pending => {}
        StepStatus::Done => {
            let capture = step.capture;
            if let Some(label) = step.label.clone() {
                runner.record(StepResult::passed(
                    &label.id,
                    &label.description,
                    duration_ms,
                ));
            }
            runner.index += 1;
            if capture {
                start_capture(world, runner);
            } else {
                after_step(runner);
            }
        }
        StepStatus::Failed { expected, actual } => {
            let fatal = step.fatal;
            let (id, description, expected) = match (&step.label, &step.owner) {
                (Some(label), _) => (label.id.clone(), label.description.clone(), expected),
                (None, Some(owner)) => (
                    owner.id.clone(),
                    owner.description.clone(),
                    format!("poder {expected}"),
                ),
                (None, None) => ("—".into(), step.what.clone(), format!("poder {expected}")),
            };
            runner.record(StepResult::failed(
                &id,
                &description,
                expected,
                actual,
                duration_ms,
            ));
            if fatal {
                // Saltar hasta el final: el resto de pasos etiquetados quedan sin ejecutar.
                let mut skipped = Vec::new();
                for later in &runner.steps[runner.index + 1..] {
                    if let Some(label) = &later.label
                        && label.id != id
                    {
                        skipped.push(StepResult::with_outcome(
                            &label.id,
                            &label.description,
                            Outcome::NotRun,
                        ));
                    }
                }
                runner.result.steps.extend(skipped);
                runner.index = runner.steps.len();
            } else {
                runner.index += 1;
            }
            start_capture(world, runner);
        }
    }
}

fn start_capture(world: &mut World, runner: &mut Runner) {
    let Some(last) = runner.result.steps.last_mut() else {
        after_step(runner);
        return;
    };
    let file = format!("{}.png", sanitize(&last.id));
    let path = runner.options.out_dir.join(&file);
    let scenario_dir = runner
        .options
        .out_dir
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    last.screenshot = Some(format!("{scenario_dir}/{file}"));
    let done = capture::request(world, &path);
    runner.capture_done = Some((done, path, Instant::now()));
    runner.phase = Phase::Capturing;
    runner.write_result();
}

fn sanitize(id: &str) -> String {
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn after_step(runner: &mut Runner) {
    if runner.options.step_delay > Duration::ZERO {
        runner.phase = Phase::Delaying;
        runner.phase_until = Some(Instant::now() + runner.options.step_delay);
    } else {
        begin_next(runner);
    }
}

fn begin_next(runner: &mut Runner) {
    runner.phase = Phase::Running;
    runner.step_started = Instant::now();
    runner.ctx.calls = 0;
}

fn finish(world: &mut World, runner: &mut Runner) {
    runner.phase = Phase::Finished;
    runner.result.finished = true;
    let problems = runner.ctx.log_problems.load(Ordering::Relaxed);
    if problems > 0 {
        info!("el registro tuvo {problems} avisos o errores durante el escenario");
    }
    runner.write_result();
    if !runner.options.keep_open {
        world.write_message(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(label: Option<&str>) -> Step {
        let mut step = Step::new("x", Box::new(|_, _| StepStatus::Done));
        step.label = label.map(|id| StepLabel {
            id: id.into(),
            description: String::new(),
        });
        step
    }

    #[test]
    fn unlabeled_steps_belong_to_the_next_labeled_one() {
        let steps = assign_owners(vec![step(None), step(None), step(Some("H1.1")), step(None)]);
        let owners: Vec<Option<String>> = steps
            .iter()
            .map(|step| step.owner.as_ref().map(|owner| owner.id.clone()))
            .collect();
        assert_eq!(
            owners,
            vec![Some("H1.1".into()), Some("H1.1".into()), None, None]
        );
    }

    #[test]
    fn sanitize_keeps_ids_readable() {
        assert_eq!(sanitize("H1.2"), "H1.2");
        assert_eq!(sanitize("SC/001 x"), "SC_001_x");
    }
}
