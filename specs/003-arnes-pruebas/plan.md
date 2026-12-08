# Implementation Plan: Arnés de pruebas automáticas del editor (fase 1: escenarios)

**Branch**: `003-arnes-pruebas` (se trabaja en `main`, D-05) | **Date**: 2026-12-08 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/003-arnes-pruebas/spec.md`

## Summary

Un crate binario nuevo, `dragon_harness`, arranca el editor real (mismos plugins que `cargo dev`)
en una ventana fija de 1280 × 720 que deja pasar el ratón real y no toma el foco, y ejecuta
escenarios escritos en Rust. La entrada se simula escribiendo los mismos mensajes que escribe
`bevy_winit` (mensaje específico + `WindowEvent` + posición del cursor de la ventana), de modo que
picking, foco, campos de texto y cámara reciben lo mismo que con una persona. Un sistema exclusivo
avanza un paso por frame; las comprobaciones leen componentes y recursos públicos del editor.
Cada escenario corre en su propio proceso hijo (estado inicial limpio, pánicos y bloqueos
aislados); un proceso coordinador agrega los resultados, imprime el informe, guarda JSON y
capturas en `dragon/target/harness/` y devuelve 0/1/2. Primeros escenarios: historia 4 de la 001,
historias 1–3 de la 002 y métricas (arranque, FPS).

## Technical Context

**Language/Version**: Rust estable 1.99.0 (mínimo 1.97.1), edición 2024

**Primary Dependencies**: Bevy v0.20.0 del fork (`DefaultPlugins`, `bevy_feathers`, `bevy_picking`,
`bevy_input_focus`, `bevy_render::view::screenshot`), `dragon_editor` (biblioteca), `serde` +
`serde_json` (ya en `dragon/Cargo.lock`)

**Storage**: archivos en `dragon/target/harness/` (JSON, texto, PNG)

**Testing**: `cargo test` para la lógica pura del arnés (veredictos, formato del informe, parseo
de argumentos, conversión de coordenadas); el propio arnés valida los escenarios de extremo a
extremo (quickstart)

**Target Platform**: Windows 10/11 con GPU (equipo de RD: GTX 1650, Vulkan); Linux como objetivo
secundario del editor

**Project Type**: herramienta de desarrollo (binario CLI que abre ventanas) dentro del workspace
`dragon/`

**Performance Goals**: `cargo harness todo` < 2 min con el editor compilado (SC-002); arranque de
cada escenario ~1,5–3 s

**Constraints**: no tocar Bevy (principio I); el editor no cambia salvo `EditorHistory::redo_len`
(FR-024); la recompilación de `cargo dev` no empeora (FR-025, SC-007); memoria: un solo editor
abierto a la vez

**Scale/Scope**: ~10 escenarios iniciales, ~40 pasos etiquetados; un crate de ~1.500–2.000 líneas

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio | Evaluación | Estado |
|---|---|---|
| I. Bevy única base | Solo usa APIs públicas de Bevy 0.20; ningún archivo fuera de `dragon/` y `specs/` cambia. Ningún crate de terceros nuevo (serde ya viene con Bevy). | ✅ |
| II. 100 % Rust, UI nativa | Escenarios en Rust; sin lenguaje de guiones propio; el arnés no tiene UI. | ✅ |
| III. Velocidad | Crate aparte; `dragon_editor` no depende de él; `cargo dev` no lo compila. Usa `dynamic_linking` vía `dev`. Recompilación medida antes (~4,7 s) y después (SC-007). | ✅ |
| IV. Alcance Hammer | Usuarios concretos: programador (RD) e IA. No es una funcionalidad del editor para el usuario final. | ✅ |
| V. Móvil | No afecta a crates de runtime; el arnés es solo de escritorio. | ✅ (N/A) |
| VI. Bonito por defecto | Sin UI propia. | ✅ (N/A) |
| VII. Todo es un plugin | `HarnessPlugin` es un plugin que se añade a la `App` del arnés; el editor no sabe que lo prueban (sin "modo prueba"). Respeta `EditorOnly`. | ✅ |
| VIII. Honestidad del estado | El arnés produce la evidencia que pide la puerta 2; los pasos no automatizables se declaran como tales (FR-022). | ✅ |
| Puerta 2 ("verificada ejecutando el editor") | Un conjunto de escenarios que pasa en el arnés cuenta como verificación: aprobado por RD el 2026-12-08 (constitución v1.1.0, D-15). | ✅ |

**Re-check tras el diseño (Fase 1)**: sin cambios. El diseño confirma que el editor solo necesita
`redo_len` (R-33) y que ningún archivo de Bevy cambia (R-29 … R-35 usan API pública).

## Project Structure

### Documentation (this feature)

```text
specs/003-arnes-pruebas/
├── plan.md              # este archivo
├── research.md          # R-27 … R-39
├── data-model.md        # Suite, Scenario, Step, resultados, Metric, RunReport
├── quickstart.md        # cómo validar la feature y tabla de criterios de éxito
├── contracts/
│   └── harness-api.md   # comando `cargo harness` y API de escenarios
├── checklists/
│   └── requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code

```text
dragon/
├── .cargo/config.toml                 # + alias `harness`
└── crates/
    ├── dragon_editor/
    │   └── src/history.rs             # + EditorHistory::redo_len()
    └── dragon_harness/                # NUEVO (binario)
        ├── Cargo.toml                 # dragon_editor, bevy, serde, serde_json; feature `dev`
        └── src/
            ├── main.rs                # parseo de argumentos: --list, <conjunto|escenario>, --run-one
            ├── coordinator.rs         # lanza un hijo por escenario, límites de tiempo, agrega
            ├── report.rs              # RunReport, veredictos, informe.txt / informe.json (puro, con tests)
            ├── child.rs               # construye la App del editor + HarnessPlugin y escribe resultado.json
            ├── runner.rs              # HarnessPlugin: sistema exclusivo en First, StepCtx, timeouts, fallos
            ├── input.rs               # inyección de entrada (R-29): puntero, botones, rueda, teclas, texto
            ├── targets.rs             # localizar elementos (R-31, R-33) y sus centros en pantalla
            ├── checks.rs              # condiciones de comprobación (FR-010)
            ├── capture.rs             # capturas (R-35)
            ├── metrics.rs             # arranque y FPS (R-36)
            ├── log_watch.rs           # capa de tracing que cuenta ERROR/WARN (R-39)
            ├── builder.rs             # ScenarioBuilder: acciones de alto nivel (contrato §2)
            └── scenarios/
                ├── mod.rs             # registry(): escenarios y conjuntos
                ├── s001.rs            # 001 · historia 4 (cámara)
                ├── s002.rs            # 002 · historias 1, 2 y 3
                └── metrics.rs         # escenario `metricas`
```

**Structure Decision**: un único crate binario nuevo en el workspace `dragon/` (todo lo propio vive
en `dragon/`, principio I), separado del editor para no afectar a su recompilación (principio III).
Los módulos siguen responsabilidades pequeñas; `report.rs`, `targets.rs` (conversión de
coordenadas) y el parseo de argumentos son lógica pura con pruebas unitarias.

## Implementation phases (resumen para `/speckit-tasks`)

1. **Esqueleto**: crate, alias, `--list`, coordinador que lanza un hijo vacío que abre el editor y
   cierra; `report.rs` con pruebas. *Checkpoint*: `cargo harness --list` y un escenario vacío que
   abre y cierra el editor con código 0.
2. **Núcleo del hijo**: `HarnessPlugin`, pasos y estados, timeouts, ventana (R-27, R-30, R-32),
   `resultado.json`, pánicos.
3. **Entrada y objetivos**: `input.rs`, `targets.rs`; escenario de prueba "clic en la fila Cubo →
   `selected("Cubo")`". *Checkpoint*: el primer ✔ real.
4. **Historia 1 de la 002** + capturas (US1, US2 del arnés).
5. **Historias 2 y 3 de la 002** + `redo_len` + `log_watch`.
6. **Cámara de la 001** (US4).
7. **Métricas** (US3).
8. **Validación**: quickstart completo, SC-001 … SC-007, cerrar T026 (001), T001/T030/T033 (002),
   ROADMAP (renumeración: esta es la 003; las pendientes se desplazan un número).

## Complexity Tracking

| Punto | Por qué | Alternativa más simple descartada |
|---|---|---|
| Un proceso por escenario (coordinador + hijos) | Estado inicial limpio sin código de reinicio, pánicos y bloqueos aislados (R-28) | Un proceso con reinicio interno: más rápido, pero frágil y hay que mantenerlo con cada feature |
| Máximos aceptables propios para arranque (6 s) y FPS (30) | La constitución solo da metas para estas dos métricas; A-5 necesita un máximo para decidir ⚠/✘ | Sin máximo (todo ⚠): el comando nunca fallaría por rendimiento. Ratificados por RD el 2026-12-08 (D-16) |
