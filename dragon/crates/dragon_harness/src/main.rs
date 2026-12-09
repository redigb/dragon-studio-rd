//! Arnés de pruebas automáticas del editor de Dragon Studio RD (feature 003, fase 1).
//!
//! `cargo harness --list` · `cargo harness <conjunto|escenario>`. Ver
//! `specs/003-arnes-pruebas/contracts/harness-api.md`.

#![allow(
    dead_code,
    reason = "API de escenarios del contrato §2: parte la usan las historias 3–5 (métricas, cámara, scroll)"
)]

mod builder;
mod capture;
mod checks;
mod child;
mod coordinator;
mod input;
mod log_watch;
mod metrics;
mod report;
mod runner;
mod scenarios;
mod targets;

use std::path::PathBuf;
use std::process::ExitCode;

use coordinator::CoordinatorOptions;
use runner::RunOptions;

/// Lo que pide la línea de comandos.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    List,
    Run {
        target: String,
        keep_open: bool,
        step_delay_ms: u64,
    },
    RunOne {
        scenario: String,
        out: PathBuf,
        launched_at_ms: Option<u128>,
        keep_open: bool,
        step_delay_ms: u64,
    },
}

const USAGE: &str = "Uso: cargo harness <conjunto|escenario> [--keep-open] [--step-delay <ms>]\n       cargo harness --list";

fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut target: Option<String> = None;
    let mut run_one: Option<String> = None;
    let mut out: Option<PathBuf> = None;
    let mut launched_at_ms = None;
    let mut keep_open = false;
    let mut step_delay_ms = 0;
    let mut list = false;

    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let mut value = |name: &str| {
            iter.next()
                .cloned()
                .ok_or_else(|| format!("falta el valor de {name}"))
        };
        match arg.as_str() {
            "--list" => list = true,
            "--keep-open" => keep_open = true,
            "--step-delay" => {
                step_delay_ms = value("--step-delay")?
                    .parse()
                    .map_err(|_| "--step-delay espera milisegundos".to_owned())?;
            }
            "--run-one" => run_one = Some(value("--run-one")?),
            "--out" => out = Some(PathBuf::from(value("--out")?)),
            "--t0" => {
                launched_at_ms = Some(
                    value("--t0")?
                        .parse()
                        .map_err(|_| "--t0 espera milisegundos".to_owned())?,
                );
            }
            other if other.starts_with("--") => return Err(format!("opción desconocida: {other}")),
            other => {
                if target.replace(other.to_owned()).is_some() {
                    return Err("indica un solo conjunto o escenario".into());
                }
            }
        }
    }

    if list {
        return Ok(Command::List);
    }
    if let Some(scenario) = run_one {
        let out = out.ok_or("--run-one necesita --out")?;
        return Ok(Command::RunOne {
            scenario,
            out,
            launched_at_ms,
            keep_open,
            step_delay_ms,
        });
    }
    let target = target.ok_or("indica un conjunto o escenario")?;
    Ok(Command::Run {
        target,
        keep_open,
        step_delay_ms,
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let registry = scenarios::registry();

    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(err) => {
            eprintln!("{err}\n{USAGE}\n\n{}", registry.listing());
            return ExitCode::from(2);
        }
    };

    match command {
        Command::List => {
            print!("{}", registry.listing());
            ExitCode::SUCCESS
        }
        Command::Run {
            target,
            keep_open,
            step_delay_ms,
        } => {
            let Some(selection) = registry.select(&target) else {
                eprintln!(
                    "No existe el conjunto o escenario «{target}».\n\n{}",
                    registry.listing()
                );
                return ExitCode::from(2);
            };
            let selected = registry.expand(&selection);
            let options = CoordinatorOptions {
                keep_open,
                step_delay_ms,
            };
            let code = coordinator::run(&target, &selected, &options);
            ExitCode::from(code.clamp(0, 255) as u8)
        }
        Command::RunOne {
            scenario,
            out,
            launched_at_ms,
            keep_open,
            step_delay_ms,
        } => {
            let Some(def) = registry.find(&scenario) else {
                eprintln!("escenario desconocido: {scenario}");
                return ExitCode::from(2);
            };
            let options = RunOptions {
                out_dir: out,
                keep_open,
                step_delay: child::delay_from_ms(step_delay_ms),
                launched_at_ms,
            };
            match child::run(def, options) {
                bevy::app::AppExit::Success => ExitCode::SUCCESS,
                bevy::app::AppExit::Error(code) => ExitCode::from(code.get()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn parses_list_and_run() {
        assert_eq!(parse_args(&args(&["--list"])), Ok(Command::List));
        assert_eq!(
            parse_args(&args(&[
                "validar_002",
                "--step-delay",
                "300",
                "--keep-open"
            ])),
            Ok(Command::Run {
                target: "validar_002".into(),
                keep_open: true,
                step_delay_ms: 300,
            })
        );
    }

    #[test]
    fn parses_run_one() {
        assert_eq!(
            parse_args(&args(&["--run-one", "a", "--out", "x", "--t0", "12"])),
            Ok(Command::RunOne {
                scenario: "a".into(),
                out: PathBuf::from("x"),
                launched_at_ms: Some(12),
                keep_open: false,
                step_delay_ms: 0,
            })
        );
    }

    #[test]
    fn rejects_bad_input() {
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["a", "b"])).is_err());
        assert!(parse_args(&args(&["--nope"])).is_err());
        assert!(parse_args(&args(&["--step-delay", "x", "a"])).is_err());
        assert!(parse_args(&args(&["--run-one", "a"])).is_err());
    }
}
