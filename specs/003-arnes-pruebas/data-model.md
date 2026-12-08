# Data Model: Arnés de pruebas automáticas del editor (fase 1)

Entidades de la spec (Key Entities) tal como las modela el crate `dragon_harness`. Los nombres de
tipos están en inglés (constitución, *Idioma*); los textos del informe, en español.

## Suite (conjunto de escenarios)

| Campo | Tipo | Regla |
|---|---|---|
| `name` | `&'static str` | Único. Es el argumento del comando (`validar_001`, `validar_002`, `metricas`, `todo`). Solo `[a-z0-9_]`. |
| `description` | `&'static str` | Una línea, para `cargo harness --list`. |
| `scenarios` | `Vec<&'static str>` | Ids de escenarios registrados. Un escenario puede estar en varios conjuntos. |

`todo` es implícito: todos los escenarios registrados, sin repetir.

## Scenario (escenario)

| Campo | Tipo | Regla |
|---|---|---|
| `id` | `&'static str` | Único. Ejemplo: `002_h1_transform`. Se usa como nombre de su carpeta de capturas. |
| `title` | `&'static str` | Ejemplo: "002 · Historia 1: editar el Transform". |
| `window` | `WindowSetup` | Por defecto 1280 × 720 lógicos (R-27). Un escenario puede pedir otro tamaño. |
| `build` | `fn(&mut ScenarioBuilder)` | Construye la lista de pasos. Se llama una vez, dentro del proceso hijo. |

**Estado inicial**: siempre el de un editor recién abierto (R-28, FR-004).

## Step (paso)

Unidad que ejecuta el sistema del arnés, un frame tras otro hasta que deja de estar `Pending`.

| Campo | Tipo | Regla |
|---|---|---|
| `label` | `Option<StepLabel>` | Solo los pasos que aparecen en el informe (comprobaciones y acciones con nombre). Los primitivos internos (un `CursorMoved`, esperar un frame) no llevan etiqueta. |
| `run` | `Box<dyn FnMut(&mut World, &mut StepCtx) -> StepStatus>` | Lógica del paso. |
| `timeout` | `Duration` | 5 s por defecto (FR-011). |
| `capture` | `bool` | Pedir captura al terminar (FR-016). |

**StepLabel**: `id` (`"H1.2"`, único dentro del escenario) + `description` (texto del
`quickstart.md` de la feature que se valida).

**StepStatus** (transiciones):

```text
          ┌──── Pending ────┐ (cada frame, hasta timeout)
 inicio ──┤                 ├──▶ Done ──▶ siguiente paso
          └─────────────────┴──▶ Failed{expected, actual} ──▶ captura ──▶ ¿fatal?
                                                                     ├─ no ─▶ saltar al siguiente
                                                                     │        paso etiquetado
                                                                     └─ sí ─▶ fin del escenario
 timeout ──▶ Failed{expected: "<condición>", actual: "tiempo agotado (5 s)"}
```

- Un fallo **no fatal** (una comprobación) deja seguir el escenario (FR-012).
- Un fallo **fatal** (no se encontró el elemento sobre el que hay que actuar, se agotó el tiempo
  de una acción) termina el escenario: los pasos siguientes dependerían de un estado desconocido.
  Los pasos etiquetados restantes se informan como `NotRun`.

## StepCtx (contexto del paso)

Estado compartido por los pasos de un escenario dentro del proceso hijo: el instante de inicio
del paso (para el límite de tiempo), la posición actual del puntero simulado, los botones y
modificadores pulsados, los valores guardados por pasos anteriores (por ejemplo, la cámara antes de
un arrastre, para comparar después) y el contador de avisos/errores del registro (R-39).

## StepResult (resultado de paso)

| Campo | Tipo | Regla |
|---|---|---|
| `id`, `description` | `String` | Del `StepLabel`. |
| `outcome` | `Passed \| Failed \| NotAutomated { reason } \| NotRun` | `NotRun` solo tras un fallo fatal. |
| `expected`, `actual` | `Option<String>` | Obligatorios si `Failed`. Formato legible, números con 2 decimales. |
| `screenshot` | `Option<PathBuf>` | Relativa a la carpeta de la ejecución. |
| `duration_ms` | `u64` | |

## ScenarioResult

| Campo | Tipo | Regla |
|---|---|---|
| `id`, `title` | `String` | |
| `steps` | `Vec<StepResult>` | En orden de ejecución. |
| `metrics` | `Vec<Metric>` | Vacío salvo en escenarios de métricas (y el arranque, que se mide en todos y se informa una vez). |
| `warnings` | `Vec<String>` | Por ejemplo "la ventana ganó el foco" (R-30), "captura no disponible" (R-35). |
| `process` | `Exited(code) \| Panicked { message } \| TimedOut \| Killed` | Rellenado por el coordinador. Si no es `Exited(0)` o falta el JSON, el escenario cuenta como fallido aunque sus pasos pasaran. |

## Metric (métrica)

| Campo | Tipo | Regla |
|---|---|---|
| `name` | `String` | "Arranque hasta la interfaz completa", "FPS medios (Planeta, tarjetas desplegadas)". |
| `value` | `f64` | |
| `unit` | `String` | `s`, `FPS`. |
| `goal`, `max` | `f64` | Del principio III y R-36. |
| `higher_is_better` | `bool` | `true` para FPS. |
| `verdict` | `Ok \| Warning \| Fail` | `Ok` si cumple la meta; `Warning` si cumple el máximo; `Fail` si no (A-5). |

## RunReport (informe de ejecución)

| Campo | Tipo | Regla |
|---|---|---|
| `suite` | `String` | Lo pedido en el comando. |
| `started_at` | `String` | Fecha y hora local, ISO 8601. |
| `dragon_version`, `bevy_version`, `git_commit` | `String` | `DRAGON_VERSION`, `BEVY_VERSION`, `git rev-parse --short HEAD` (o `"desconocido"`). |
| `scenarios` | `Vec<ScenarioResult>` | |
| `summary` | `{ total, passed, failed, not_automated, not_run, duration_ms }` | Solo pasos etiquetados. |
| `exit_code` | `i32` | `0` solo si `failed == 0`, ningún proceso falló y ninguna métrica es `Fail` (FR-005). |

Se guarda como `informe.json` y como `informe.txt` (R-37).
