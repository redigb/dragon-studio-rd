//! Resultados de pasos, escenarios y métricas, y el informe de una ejecución (data-model.md,
//! research R-36 y R-37). Lógica pura: sin Bevy.

use std::fmt::Write as _;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Resultado de un paso etiquetado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Passed,
    Failed,
    NotAutomated { reason: String },
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepResult {
    pub id: String,
    pub description: String,
    pub outcome: Outcome,
    /// Obligatorio si `Failed`.
    pub expected: Option<String>,
    /// Obligatorio si `Failed`.
    pub actual: Option<String>,
    /// Relativa a la carpeta de la ejecución.
    pub screenshot: Option<String>,
    pub duration_ms: u64,
}

impl StepResult {
    pub fn passed(id: &str, description: &str, duration_ms: u64) -> Self {
        Self {
            id: id.into(),
            description: description.into(),
            outcome: Outcome::Passed,
            expected: None,
            actual: None,
            screenshot: None,
            duration_ms,
        }
    }

    pub fn failed(
        id: &str,
        description: &str,
        expected: impl Into<String>,
        actual: impl Into<String>,
        duration_ms: u64,
    ) -> Self {
        Self {
            outcome: Outcome::Failed,
            expected: Some(expected.into()),
            actual: Some(actual.into()),
            ..Self::passed(id, description, duration_ms)
        }
    }

    pub fn with_outcome(id: &str, description: &str, outcome: Outcome) -> Self {
        Self {
            outcome,
            ..Self::passed(id, description, 0)
        }
    }
}

/// Cómo terminó el proceso hijo de un escenario (lo rellena el coordinador).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ProcessEnd {
    Exited {
        code: i32,
    },
    Panicked {
        message: String,
    },
    TimedOut,
    Killed {
        message: String,
    },
    /// El escenario terminó y guardó todo, pero el proceso falló al cerrarse. Se informa como
    /// aviso: los resultados son completos (ver D-003-03 en el quickstart de la 003).
    CrashedOnExit {
        code: i32,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScenarioResult {
    pub id: String,
    pub title: String,
    pub steps: Vec<StepResult>,
    pub metrics: Vec<Metric>,
    pub warnings: Vec<String>,
    pub process: ProcessEnd,
    /// El proceso hijo llegó al final del escenario y guardó el resultado completo.
    #[serde(default)]
    pub finished: bool,
}

impl ScenarioResult {
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            steps: Vec::new(),
            metrics: Vec::new(),
            warnings: Vec::new(),
            process: ProcessEnd::Exited { code: 0 },
            finished: false,
        }
    }

    /// Si el proceso no terminó con 0, el escenario cuenta como fallido aunque sus pasos pasaran.
    pub fn process_failed(&self) -> bool {
        !matches!(
            self.process,
            ProcessEnd::Exited { code: 0 } | ProcessEnd::CrashedOnExit { .. }
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Ok,
    Warning,
    Fail,
}

impl Verdict {
    pub fn symbol(self) -> &'static str {
        match self {
            Verdict::Ok => "✔",
            Verdict::Warning => "⚠",
            Verdict::Fail => "✘",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub goal: f64,
    pub max: f64,
    pub higher_is_better: bool,
    pub verdict: Verdict,
}

impl Metric {
    /// Arranque hasta la interfaz completa (principio III: meta 3 s, máximo 6 s, D-16).
    pub fn startup(seconds: f64) -> Self {
        Self::new(
            "Arranque hasta la interfaz completa",
            seconds,
            "s",
            3.0,
            6.0,
            false,
        )
    }

    /// FPS medios (principio III: meta 60, mínimo 30, D-16).
    pub fn fps(name: &str, fps: f64) -> Self {
        Self::new(name, fps, "FPS", 60.0, 30.0, true)
    }

    pub fn new(
        name: &str,
        value: f64,
        unit: &str,
        goal: f64,
        max: f64,
        higher_is_better: bool,
    ) -> Self {
        Self {
            name: name.into(),
            value,
            unit: unit.into(),
            goal,
            max,
            higher_is_better,
            verdict: verdict(value, goal, max, higher_is_better),
        }
    }
}

/// `Ok` si cumple la meta; `Warning` si cumple el máximo aceptable; `Fail` si no (A-5).
pub fn verdict(value: f64, goal: f64, max: f64, higher_is_better: bool) -> Verdict {
    let within = |limit: f64| {
        if higher_is_better {
            value >= limit
        } else {
            value <= limit
        }
    };
    if within(goal) {
        Verdict::Ok
    } else if within(max) {
        Verdict::Warning
    } else {
        Verdict::Fail
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub not_automated: usize,
    pub not_run: usize,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunReport {
    pub suite: String,
    pub started_at: String,
    pub dragon_version: String,
    pub bevy_version: String,
    pub git_commit: String,
    pub scenarios: Vec<ScenarioResult>,
    pub summary: Summary,
    pub exit_code: i32,
}

impl RunReport {
    /// Calcula el resumen y el código de salida (FR-005).
    pub fn finish(&mut self, duration_ms: u64) {
        let mut summary = Summary {
            duration_ms,
            ..Summary::default()
        };
        for step in self.scenarios.iter().flat_map(|scenario| &scenario.steps) {
            summary.total += 1;
            match step.outcome {
                Outcome::Passed => summary.passed += 1,
                Outcome::Failed => summary.failed += 1,
                Outcome::NotAutomated { .. } => summary.not_automated += 1,
                Outcome::NotRun => summary.not_run += 1,
            }
        }
        let process_failed = self.scenarios.iter().any(ScenarioResult::process_failed);
        let metric_failed = self
            .scenarios
            .iter()
            .flat_map(|scenario| &scenario.metrics)
            .any(|metric| metric.verdict == Verdict::Fail);
        self.exit_code = i32::from(summary.failed > 0 || process_failed || metric_failed);
        self.summary = summary;
    }

    /// Informe de texto (R-37, contrato §1). `run_dir` es la carpeta de la ejecución.
    pub fn render(&self, run_dir: &Path) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "Dragon Studio RD {} · Bevy {} · {} · {}",
            self.dragon_version, self.bevy_version, self.git_commit, self.started_at
        );
        let _ = writeln!(out, "Conjunto: {}", self.suite);
        for scenario in &self.scenarios {
            out.push('\n');
            let _ = writeln!(out, "■ {}  [{}]", scenario.title, scenario.id);
            for step in &scenario.steps {
                out.push_str(&step_line(step, run_dir));
                out.push('\n');
            }
            for metric in &scenario.metrics {
                out.push_str(&metric_line(metric));
                out.push('\n');
            }
            for warning in &scenario.warnings {
                let _ = writeln!(out, "  ⚠ {warning}");
            }
            if let ProcessEnd::CrashedOnExit { code } = scenario.process {
                let _ = writeln!(
                    out,
                    "  ⚠ el proceso falló al cerrarse (código {code}) después de guardar todos sus resultados"
                );
            } else if let Some(problem) = process_line(&scenario.process) {
                let _ = writeln!(out, "  ✘ {problem}");
            }
        }
        out.push('\n');
        out.push_str(&summary_line(&self.summary));
        out.push('\n');
        out
    }
}

/// `✔ H1.2  …` / `✘ H2.4  …  esperado: …  obtenido: …  captura: …` / `– H3.5  …  no automatizado: …`.
pub fn step_line(step: &StepResult, run_dir: &Path) -> String {
    let mut line = match &step.outcome {
        Outcome::Passed => format!("  ✔ {}  {}", step.id, step.description),
        Outcome::Failed => format!(
            "  ✘ {}  {}  esperado: {}  obtenido: {}",
            step.id,
            step.description,
            step.expected.as_deref().unwrap_or("?"),
            step.actual.as_deref().unwrap_or("?"),
        ),
        Outcome::NotAutomated { reason } => {
            format!(
                "  – {}  {}  no automatizado: {reason}",
                step.id, step.description
            )
        }
        Outcome::NotRun => format!("  · {}  {}  sin ejecutar", step.id, step.description),
    };
    if let Some(screenshot) = &step.screenshot {
        let _ = write!(line, "  captura: {}", run_dir.join(screenshot).display());
    }
    line
}

pub fn metric_line(metric: &Metric) -> String {
    let (relation, limit) = if metric.higher_is_better {
        ("≥", "mínimo")
    } else {
        ("≤", "máximo")
    };
    format!(
        "  {} {}: {}  (meta {relation} {}, {limit} aceptable {relation} {})",
        metric.verdict.symbol(),
        metric.name,
        format_value(metric.value, &metric.unit),
        format_value(metric.goal, &metric.unit),
        format_value(metric.max, &metric.unit),
    )
}

fn format_value(value: f64, unit: &str) -> String {
    let number = if unit == "FPS" {
        format!("{value:.0}")
    } else {
        format_decimal(value, 2)
    };
    format!("{number} {unit}")
}

/// Número con coma decimal, como en el resto de la documentación del proyecto.
pub fn format_decimal(value: f64, decimals: usize) -> String {
    format!("{value:.decimals$}").replace('.', ",")
}

fn process_line(process: &ProcessEnd) -> Option<String> {
    match process {
        ProcessEnd::Exited { code: 0 } => None,
        ProcessEnd::Exited { code } => Some(format!("el proceso terminó con código {code}")),
        ProcessEnd::Panicked { message } => Some(format!("pánico del editor: {message}")),
        ProcessEnd::TimedOut => Some("el escenario superó el tiempo máximo y se detuvo".into()),
        ProcessEnd::Killed { message } => {
            Some(format!("el proceso terminó sin resultado: {message}"))
        }
        ProcessEnd::CrashedOnExit { .. } => None,
    }
}

pub fn summary_line(summary: &Summary) -> String {
    format!(
        "Resumen: {} pasos · {} ✔ · {} ✘ · {} no automatizado · {} sin ejecutar · {} s",
        summary.total,
        summary.passed,
        summary.failed,
        summary.not_automated,
        summary.not_run,
        format_decimal(summary.duration_ms as f64 / 1000.0, 1),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(scenarios: Vec<ScenarioResult>) -> RunReport {
        let mut report = RunReport {
            suite: "prueba".into(),
            started_at: "2026-12-08T15:30:12".into(),
            dragon_version: "0.1.0".into(),
            bevy_version: "0.20.0".into(),
            git_commit: "abc1234".into(),
            scenarios,
            summary: Summary::default(),
            exit_code: -1,
        };
        report.finish(41_200);
        report
    }

    fn scenario_with(steps: Vec<StepResult>) -> ScenarioResult {
        let mut scenario = ScenarioResult::new("s", "Escenario");
        scenario.steps = steps;
        scenario
    }

    #[test]
    fn startup_verdicts_follow_d16() {
        assert_eq!(Metric::startup(2.9).verdict, Verdict::Ok);
        assert_eq!(Metric::startup(3.0).verdict, Verdict::Ok);
        assert_eq!(Metric::startup(4.0).verdict, Verdict::Warning);
        assert_eq!(Metric::startup(7.0).verdict, Verdict::Fail);
    }

    #[test]
    fn fps_verdicts_follow_d16() {
        assert_eq!(Metric::fps("FPS", 75.0).verdict, Verdict::Ok);
        assert_eq!(Metric::fps("FPS", 45.0).verdict, Verdict::Warning);
        assert_eq!(Metric::fps("FPS", 20.0).verdict, Verdict::Fail);
    }

    #[test]
    fn exit_code_is_zero_only_when_everything_passed() {
        let ok = report(vec![scenario_with(vec![StepResult::passed(
            "H1.1", "a", 1,
        )])]);
        assert_eq!(ok.exit_code, 0);

        let failed = report(vec![scenario_with(vec![
            StepResult::passed("H1.1", "a", 1),
            StepResult::failed("H1.2", "b", "X = 1,50", "X = 0,00", 1),
        ])]);
        assert_eq!(failed.exit_code, 1);
        assert_eq!((failed.summary.passed, failed.summary.failed), (1, 1));

        let mut panicked = scenario_with(vec![StepResult::passed("H1.1", "a", 1)]);
        panicked.process = ProcessEnd::Panicked {
            message: "boom".into(),
        };
        assert_eq!(report(vec![panicked]).exit_code, 1);

        let mut crashed_on_exit = scenario_with(vec![StepResult::passed("H1.1", "a", 1)]);
        crashed_on_exit.process = ProcessEnd::CrashedOnExit { code: -1073741819 };
        assert_eq!(report(vec![crashed_on_exit]).exit_code, 0);

        let mut slow = scenario_with(vec![]);
        slow.metrics.push(Metric::startup(9.0));
        assert_eq!(report(vec![slow]).exit_code, 1);

        let mut warned = scenario_with(vec![StepResult::with_outcome(
            "SC-001",
            "persona",
            Outcome::NotAutomated {
                reason: "mide a una persona".into(),
            },
        )]);
        warned.metrics.push(Metric::fps("FPS", 45.0));
        let warned = report(vec![warned]);
        assert_eq!(warned.exit_code, 0);
        assert_eq!(warned.summary.not_automated, 1);
    }

    #[test]
    fn step_lines_follow_r37() {
        let dir = Path::new("run");
        assert_eq!(
            step_line(&StepResult::passed("H1.2", "Escribir \"1,5\"", 3), dir),
            "  ✔ H1.2  Escribir \"1,5\""
        );
        let mut failed = StepResult::failed("H2.4", "Deshacer arrastre", "X = 0,00", "X = 3,21", 3);
        failed.screenshot = Some("002/H2.4.png".into());
        let line = step_line(&failed, dir);
        assert!(
            line.starts_with("  ✘ H2.4  Deshacer arrastre  esperado: X = 0,00  obtenido: X = 3,21")
        );
        assert!(line.contains("captura: run"));
        let skipped = StepResult::with_outcome(
            "SC-001",
            "Mover el Cubo",
            Outcome::NotAutomated {
                reason: "mide a una persona".into(),
            },
        );
        assert_eq!(
            step_line(&skipped, dir),
            "  – SC-001  Mover el Cubo  no automatizado: mide a una persona"
        );
    }

    #[test]
    fn summary_line_matches_contract() {
        let summary = Summary {
            total: 34,
            passed: 33,
            failed: 1,
            not_automated: 1,
            not_run: 0,
            duration_ms: 41_200,
        };
        assert_eq!(
            summary_line(&summary),
            "Resumen: 34 pasos · 33 ✔ · 1 ✘ · 1 no automatizado · 0 sin ejecutar · 41,2 s"
        );
    }

    #[test]
    fn metric_line_shows_goal_and_max() {
        assert_eq!(
            metric_line(&Metric::startup(1.84)),
            "  ✔ Arranque hasta la interfaz completa: 1,84 s  (meta ≤ 3,00 s, máximo aceptable ≤ 6,00 s)"
        );
    }

    #[test]
    fn report_round_trips_as_json() {
        let original = report(vec![scenario_with(vec![StepResult::passed(
            "H1.1", "a", 1,
        )])]);
        let json = serde_json::to_string(&original).unwrap();
        let parsed: RunReport = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, original);
    }
}
