//! Proceso coordinador: un proceso hijo por escenario, informe y código de salida (research R-28,
//! R-37).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use dragon_editor::{BEVY_VERSION, DRAGON_VERSION};

use crate::report::{ProcessEnd, RunReport, ScenarioResult, Summary};
use crate::scenarios::ScenarioDef;

/// Límite de tiempo de un proceso hijo.
pub const SCENARIO_TIMEOUT: Duration = Duration::from_secs(90);

pub struct CoordinatorOptions {
    pub keep_open: bool,
    pub step_delay_ms: u64,
}

/// `dragon/target/harness`.
pub fn harness_root() -> PathBuf {
    let dragon = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    clean_path(&dragon).join("target").join("harness")
}

/// Ruta absoluta sin `..` y sin el prefijo `\\?\` que añade Windows al canonicalizar.
fn clean_path(path: &Path) -> PathBuf {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let text = canonical.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned())
}

pub fn run(selection_name: &str, scenarios: &[&ScenarioDef], options: &CoordinatorOptions) -> i32 {
    let started = Instant::now();
    let stamp = utc_stamp(SystemTime::now());
    let root = harness_root();
    let run_dir = root.join(format!(
        "{}_{selection_name}",
        stamp.replace(':', "-").replace('T', "_")
    ));
    if let Err(err) = fs::create_dir_all(&run_dir) {
        eprintln!("no se pudo crear {}: {err}", run_dir.display());
        return 1;
    }
    let run_dir = clean_path(&run_dir);

    let mut report = RunReport {
        suite: selection_name.to_owned(),
        started_at: format!("{stamp} UTC"),
        dragon_version: DRAGON_VERSION.to_owned(),
        bevy_version: BEVY_VERSION.to_owned(),
        git_commit: git_commit(),
        scenarios: Vec::new(),
        summary: Summary::default(),
        exit_code: 1,
    };

    for (index, scenario) in scenarios.iter().enumerate() {
        println!("[{}/{}] {} …", index + 1, scenarios.len(), scenario.title);
        let result = run_child(scenario, &run_dir, options);
        let failed = result.process_failed()
            || result
                .steps
                .iter()
                .any(|step| step.outcome == crate::report::Outcome::Failed);
        println!("      {}", if failed { "✘ con fallos" } else { "✔" });
        report.scenarios.push(result);
    }

    report.finish(started.elapsed().as_millis() as u64);
    let text = report.render(&run_dir);
    println!("\n{text}");
    let _ = fs::write(run_dir.join("informe.txt"), &text);
    match serde_json::to_string_pretty(&report) {
        Ok(json) => {
            let _ = fs::write(run_dir.join("informe.json"), json);
        }
        Err(err) => eprintln!("no se pudo serializar el informe: {err}"),
    }
    let latest = root.join("ultimo");
    let _ = fs::remove_dir_all(&latest);
    if let Err(err) = copy_dir(&run_dir, &latest) {
        eprintln!("no se pudo copiar a {}: {err}", latest.display());
    }
    println!("Informe: {}", run_dir.join("informe.txt").display());
    println!("Última ejecución: {}", latest.display());
    report.exit_code
}

fn run_child(
    scenario: &ScenarioDef,
    run_dir: &Path,
    options: &CoordinatorOptions,
) -> ScenarioResult {
    let out_dir = run_dir.join(scenario.id);
    let _ = fs::create_dir_all(&out_dir);
    let log_path = out_dir.join("registro.txt");
    let launched_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);

    let spawn = || -> io::Result<std::process::Child> {
        let log = fs::File::create(&log_path)?;
        let mut command = Command::new(std::env::current_exe()?);
        command
            .arg("--run-one")
            .arg(scenario.id)
            .arg("--out")
            .arg(&out_dir)
            .arg("--t0")
            .arg(launched_ms.to_string())
            .arg("--step-delay")
            .arg(options.step_delay_ms.to_string())
            .stdout(Stdio::from(log.try_clone()?))
            .stderr(Stdio::from(log));
        if options.keep_open {
            command.arg("--keep-open");
        }
        command.spawn()
    };

    let mut result = ScenarioResult::new(scenario.id, scenario.title);
    let mut child = match spawn() {
        Ok(child) => child,
        Err(err) => {
            result.process = ProcessEnd::Killed {
                message: format!("no se pudo lanzar el proceso: {err}"),
            };
            return result;
        }
    };

    let limit = if options.keep_open {
        Duration::MAX
    } else {
        SCENARIO_TIMEOUT
    };
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() > limit => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => break None,
        }
    };

    if let Ok(json) = fs::read_to_string(out_dir.join("resultado.json"))
        && let Ok(partial) = serde_json::from_str::<ScenarioResult>(&json)
    {
        result = partial;
    }
    result.process = match status {
        None => ProcessEnd::TimedOut,
        Some(status) if status.success() => {
            if out_dir.join("resultado.json").exists() {
                ProcessEnd::Exited { code: 0 }
            } else {
                ProcessEnd::Killed {
                    message: "terminó sin escribir resultado.json".into(),
                }
            }
        }
        Some(status) if result.finished && panic_message(&log_path).is_none() => {
            ProcessEnd::CrashedOnExit {
                code: status.code().unwrap_or(-1),
            }
        }
        Some(status) => {
            let tail = panic_message(&log_path);
            match (status.code(), tail) {
                (_, Some(message)) => ProcessEnd::Panicked { message },
                (Some(code), None) => ProcessEnd::Exited { code },
                (None, None) => ProcessEnd::Killed {
                    message: "terminado desde fuera (¿falta de memoria?)".into(),
                },
            }
        }
    };
    result
}

/// Línea del pánico en el registro del hijo, si la hay.
fn panic_message(log: &Path) -> Option<String> {
    let text = fs::read_to_string(log).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let index = lines
        .iter()
        .rposition(|line| line.contains("panicked at"))?;
    let detail = lines.get(index + 1).map_or("", |line| line.trim());
    Some(
        format!("{} {detail}", lines[index].trim())
            .trim()
            .to_owned(),
    )
}

fn git_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "desconocido".into())
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// `AAAA-MM-DDTHH:MM:SS` en UTC, sin dependencias de fechas.
pub fn utc_stamp(time: SystemTime) -> String {
    let secs = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Algoritmo de Howard Hinnant: días desde 1970-01-01 → fecha civil.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamp_formats_known_dates() {
        assert_eq!(utc_stamp(UNIX_EPOCH), "1970-01-01T00:00:00");
        let t = UNIX_EPOCH + Duration::from_secs(1_796_743_812); // 2026-12-08T15:30:12Z
        assert_eq!(utc_stamp(t), "2026-12-08T15:30:12");
    }
}
