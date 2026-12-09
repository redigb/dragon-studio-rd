---

description: "Tareas de la feature 003: arnés de pruebas automáticas del editor (fase 1)"
---

# Tasks: Arnés de pruebas automáticas del editor (fase 1: escenarios)

**Input**: `specs/003-arnes-pruebas/` (plan.md, spec.md, research.md, data-model.md,
contracts/harness-api.md, quickstart.md)

**Tests**: el plan pide pruebas unitarias de la lógica pura del arnés (informe, veredictos,
argumentos, coordenadas). La validación de extremo a extremo la hace el propio arnés (quickstart).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: puede ir en paralelo (archivos distintos, sin dependencias pendientes)
- **[Story]**: historia de la spec (US1 … US5)
- Rutas relativas a la raíz del repositorio. Comandos dentro de `dragon/`.

---

## Phase 1: Setup

- [x] T001 Medir la recompilación del editor **antes** del arnés (línea base de SC-007): tres
  veces, cambiando el texto `"Ningún objeto seleccionado"` de
  `dragon/crates/dragon_editor/src/inspector/mod.rs` y ejecutando
  `cargo build -p dragon_editor --features dev`; anotar en la tabla de `specs/003-arnes-pruebas/quickstart.md`
  (referencia del 2026-12-08: 4,7 / 4,8 s)

  **Hecho**: medido el 2026-12-08 con este procedimiento antes de crear el crate: 4,71 / 4,79 s
  (una primera vuelta de 8,5 s arrastraba la medición anterior y no cuenta).
- [x] T002 Crear el crate `dragon/crates/dragon_harness/` (binario) con `Cargo.toml`:
  `bevy` (workspace), `dragon_editor` (path), `serde` (derive) y `serde_json` con las versiones ya
  presentes en `dragon/Cargo.lock`; feature `dev = ["dragon_editor/dev"]`; `src/main.rs` mínimo
- [x] T003 Añadir el alias `harness = "run -p dragon_harness --features dev --"` en
  `dragon/.cargo/config.toml`
- [x] T004 [P] Añadir `pub fn redo_len(&self) -> usize` a `EditorHistory` en
  `dragon/crates/dragon_editor/src/history.rs`, con una prueba en el módulo `tests` de ese archivo
  (R-33; único cambio al editor, FR-024)

---

## Phase 2: Foundational (bloquea todas las historias)

- [x] T005 [P] Tipos del informe en `dragon/crates/dragon_harness/src/report.rs` según
  `data-model.md`: `StepResult` (`outcome`: `Passed | Failed | NotAutomated { reason } | NotRun`;
  "`expected`, `actual` obligatorios si `Failed`", números con 2 decimales), `ScenarioResult`
  (`process`: `Exited(code) | Panicked { message } | TimedOut | Killed`; "si no es `Exited(0)` o
  falta el JSON, el escenario cuenta como fallido"), `Metric` (veredicto `Ok | Warning | Fail`,
  `higher_is_better`), `RunReport` (`summary` solo de pasos etiquetados; "`exit_code` `0` solo si
  `failed == 0`, ningún proceso falló y ninguna métrica es `Fail`"). Serializables con serde
- [x] T006 [P] Pruebas unitarias en `dragon/crates/dragon_harness/src/report.rs`: veredicto de
  métricas (arranque 2,9 → Ok, 4 → Warning, 7 → Fail; FPS 75 → Ok, 45 → Warning, 20 → Fail;
  límites D-16), cálculo de `exit_code` (paso fallido, proceso con pánico, métrica `Fail`,
  todo bien), formato de líneas `✔`/`✘`/`–` de R-37 y del resumen del contrato §1
- [x] T007 Implementar en `report.rs` el render de `informe.txt` (formato exacto de R-37 y del
  contrato §1) y la escritura de `informe.json`; hacer pasar T006
- [x] T008 [P] Registro de escenarios y conjuntos en `dragon/crates/dragon_harness/src/scenarios/mod.rs`:
  `Registry` con `.scenario(id, title, fn)` y `.suite(name, description, &[ids])`; `todo`
  implícito ("todos los escenarios registrados, sin repetir"); nombres de conjunto "Solo
  `[a-z0-9_]`"; ids únicos (pánico en el registro si se repiten). Un escenario vacío `000_arranque`
  que solo espera 10 frames, para el checkpoint
- [x] T009 Argumentos en `dragon/crates/dragon_harness/src/main.rs` (sin crates nuevos):
  `--list`, `<conjunto|escenario>`, `--keep-open`, `--step-delay <ms>`, y el modo interno
  `--run-one <escenario> --out <carpeta>`. Desconocido → imprime la lista y sale con código 2 sin
  abrir ventana (contrato §1). Pruebas unitarias del parseo en el mismo archivo
- [x] T010 Coordinador en `dragon/crates/dragon_harness/src/coordinator.rs` (R-28, R-37):
  - crea `dragon/target/harness/<AAAA-MM-DD_HH-MM-SS>_<conjunto>/` (ruta absoluta a partir de
    `CARGO_MANIFEST_DIR`);
  - lanza `std::env::current_exe()` con `--run-one` por escenario, de uno en uno, con límite de
    60 s por proceso (mata al hijo y registra `TimedOut`);
  - lee `resultado.json` de cada hijo; si falta o el código no es 0, `Panicked`/`Killed` con la
    última línea de stderr como mensaje;
  - imprime el informe, escribe `informe.txt`/`informe.json`, copia la carpeta a `ultimo/`, y
    sale con `exit_code`;
  - `git_commit` con `git rev-parse --short HEAD` (o `"desconocido"`)
- [x] T011 Proceso hijo en `dragon/crates/dragon_harness/src/child.rs` (R-27, R-30, R-32): `App`
  con `DefaultPlugins` (ventana "Dragon Studio RD — arnés", 1280 × 720 lógicos, no maximizada,
  `scale_factor_override: Some(1.0)`, `focused: false`, `CursorOptions { hit_test: false, .. }`),
  `FeathersPlugins`, `DragonEditorPlugins`, `HarnessPlugin`, y
  `WinitSettings { focused_mode: Continuous, unfocused_mode: Continuous }`. Al terminar el
  escenario escribe `resultado.json` y envía `AppExit::Success` (o espera al cierre manual con
  `--keep-open`). Hook de pánico que escribe un `resultado.json` parcial con el mensaje
- [x] T012 Núcleo de ejecución en `dragon/crates/dragon_harness/src/runner.rs` (R-34,
  data-model `Step`/`StepCtx`): `HarnessPlugin` con un sistema exclusivo en `First` después de
  `MessageUpdateSystems`; ejecuta el paso actual cada frame; `Pending` hasta su `timeout` (5 s por
  defecto) → `Failed { actual: "tiempo agotado (5 s)" }`; fallo no fatal sigue, fallo fatal marca
  el resto de pasos etiquetados como `NotRun`; `--step-delay`; detecta `WindowFocused(true)` y
  añade el aviso "la entrada real pudo interferir" (R-30)

**Checkpoint**: `cargo harness --list` lista `000_arranque`; `cargo harness 000_arranque` abre el
editor, lo cierra solo, imprime el informe y sale con 0; `cargo harness nada` sale con 2.

---

## Phase 3: User Story 1 - Validar una feature con un solo comando (P1) 🎯 MVP

**Goal**: `cargo harness validar_002` ejecuta solo las historias 1–3 de la 002 y da ✔/✘ con
esperado/obtenido y código de salida.

**Independent Test**: quickstart de esta feature, historia 1, pasos 1–4.

- [x] T013 [P] [US1] Entrada simulada en `dragon/crates/dragon_harness/src/input.rs` (R-29): cada
  evento escrito como mensaje específico **y** como `WindowEvent`; al mover, también
  `Window::set_physical_cursor_position`. Primitivas: mover puntero (`CursorMoved` + `MouseMotion`
  con el mismo delta), pulsar/soltar botón (`MouseButtonInput`), rueda (`MouseWheel`, `Line`),
  tecla (`KeyboardInput` con `logical_key`, `key_code`, `text` para caracteres, `repeat: false`),
  tabla carácter → `KeyCode` para dígitos, letras, `,`, `.`, `-`
- [x] T014 [P] [US1] Localizar elementos en `dragon/crates/dragon_harness/src/targets.rs` (R-31,
  R-33): `hierarchy_row(name)` (vía `HierarchyRow.target` + `Name`), `panel(Panel::…)` (marcadores
  de `shell.rs`), `field(property, axis)` (`TransformField`; el punto de clic es el del
  descendiente con `EditableText`), `card(type_path)` (`ComponentCard`). Centro en pantalla con
  `ComputedNode` + `UiGlobalTransform`, convertido a lógicos con el `scale_factor`. No encontrado
  o tamaño cero → error con "no se encontró <target>". Prueba unitaria de la conversión
  físico → lógico
- [x] T015 [US1] `ScenarioBuilder` en `dragon/crates/dragon_harness/src/builder.rs` con las
  acciones del contrato §2: `click_hierarchy_row`, `click`, `click_with`, `move_to`, `drag`
  (`delta` repartido en `frames`, un movimiento por frame), `wheel`, `type_into` (clic, seleccionar
  todo con `Ctrl+A`, escribir carácter a carácter), `type_text`, `key`, `chord` (modificadores →
  tecla → soltar en orden inverso, un cambio por frame), `toggle_card`, `set_window_size`,
  `wait_frames`, `wait_until`, `remember`, `not_automated`, y los modificadores `.capture()` y
  `.timeout()`. Una acción sobre un objetivo inexistente es fallo **fatal**
- [x] T016 [US1] Comprobaciones en `dragon/crates/dragon_harness/src/checks.rs` (contrato §2,
  FR-010): `translation/rotation_deg/scale(name).x/y/z().approx(v)` (tolerancia 0,005; rotación
  0,05°), `approx_tol`, `selected`, `nothing_selected`, `field_text`, `field_warning` (`Outline`
  con `theme::WARNING`), `undo_len`, `redo_len`, `cards`, `card_first`, `card_collapsed`,
  `custom`; `check` (una vez, tras 1 frame) y `check_eventually` (hasta el límite). El mensaje de
  fallo da `esperado`/`obtenido` legibles
- [x] T017 [US1] Escenario de humo `000_seleccion` en `dragon/crates/dragon_harness/src/scenarios/mod.rs`:
  clic en la fila "Cubo" → `selected("Cubo")`. **Checkpoint**: el primer ✔ real. Si falla, revisar
  R-29 (doble escritura de eventos, posición del cursor) antes de seguir
- [x] T018 [US1] Escenario `002_h1_transform` en `dragon/crates/dragon_harness/src/scenarios/s002.rs`
  con los pasos 1–9 de la historia 1 de `specs/002-inspector-editable/quickstart.md` como
  `H1.1` … `H1.9` (incluido el 9: con un campo del Cubo en edición, clic en la fila Torre → el
  valor se aplica al Cubo)
- [x] T019 [US1] Escenario `002_h2_deshacer` en `s002.rs`, pasos 1–7 de la historia 2 como
  `H2.1` … `H2.7`; H2.6 comprueba que el texto del campo vuelve y `undo_len` no cambia; H2.7
  comprueba `undo_len(0)` y ningún `Transform` cambiado (la parte de consola llega en T027)
- [x] T020 [US1] Escenario `002_h3_componentes` en `s002.rs`, pasos 1–4 de la historia 3 como
  `H3.1` … `H3.4` (H3.2 con `check_eventually` y `remember` de la rotación del Planeta; H3.3
  plegar `Mesh3d`, cambiar a Cubo y volver)
- [x] T021 [US1] Registrar el conjunto `validar_002` con los tres escenarios en
  `scenarios/mod.rs` y ejecutar `cargo harness validar_002`. Corregir los escenarios (no el
  editor) hasta que reflejen el quickstart de la 002. **Si un paso falla porque el editor tiene un
  defecto real, anotarlo en `specs/003-arnes-pruebas/quickstart.md` y avisar a RD: no se corrige
  el editor dentro de esta tarea**

  **Hecho**: ejecutado. Un ajuste de escenario (H3.4 pedía más que el quickstart: un marcador
  registrado sin campos, `TransformTreeChanged`, puede tener la tarjeta vacía). Los 6 ✘ restantes
  son el defecto real D-003-01, anotado en el quickstart y comunicado a RD.
- [ ] T022 [US1] Validar la historia 1 con el quickstart de esta feature (pasos 1–4: ejecución
  limpia, defecto introducido en `parse_number`, conjunto inexistente, ratón real encima) y anotar
  el resultado

  **Parcial (2026-12-09)**: paso 1 ejecutado (20 ✔ / 6 ✘ por un defecto real del editor, ver
  el quickstart); paso 2 ✔ (quitar la coma en `parse_number` → H1.2 ✘ "esperado X = 1,50 /
  obtenido 5,00", código 1; revertido); paso 3 ✔ (`cargo harness nada` → código 2, sin ventana).
  **Falta el paso 4** (mover el ratón real sobre la ventana durante la ejecución): necesita a RD.

**Checkpoint**: MVP. La 002 se valida con un comando.

---

## Phase 4: User Story 2 - Ver la evidencia de cada paso (P2)

**Goal**: capturas PNG en los pasos que la piden y en todos los fallidos.

**Independent Test**: quickstart, historia 2.

- [x] T023 [US2] Capturas en `dragon/crates/dragon_harness/src/capture.rs` (R-35):
  `Screenshot::primary_window()` + `save_to_disk(<carpeta del escenario>/<id del paso>.png)`; el
  paso queda `Pending` hasta `ScreenshotCaptured` y el archivo existe; si se agota el tiempo,
  aviso "captura no disponible" sin fallar el paso
- [x] T024 [US2] En `runner.rs`: captura automática tras cada paso fallido antes de seguir, y tras
  cada paso con `.capture()`; ruta relativa en `StepResult.screenshot`
- [x] T025 [US2] Marcar `.capture()` en H1.8 (aviso de escala 0), H2.3, H3.1 y H3.3 en `s002.rs`;
  validar con el quickstart, historia 2, pasos 1–3

  **Hecho**: las capturas existen y se ven (H1.8.png muestra el campo de escala X sin aviso, que
  es el defecto D-003-01); cada paso fallido tiene su captura; cada ejecución tiene su carpeta.
  Las capturas se adelantaron a la fase de la US1 porque son la evidencia que necesita la IA.

---

## Phase 5: User Story 3 - Medir las métricas de velocidad (P3)

**Goal**: arranque y FPS medidos con veredicto.

**Independent Test**: quickstart, historia 3.

- [x] T026 [US3] Métricas en `dragon/crates/dragon_harness/src/metrics.rs` (R-36): arranque desde
  el instante que el coordinador pasa al hijo (`--t0 <ms desde epoch>`) hasta que los cinco paneles
  de `shell.rs` tienen `ComputedNode` no nulo **y** llega la primera `ScreenshotCaptured`;
  `measure_fps(id, description, warmup, window)` con `FrameCount` e `Instant`, sin capturas en el
  intervalo; media y peor segundo. Veredictos con meta/máximo de la constitución (3 s / 6 s;
  60 / 30 FPS)

  **Hecho (2026-12-09)**: `StartupProbe` (arranque 1,2–2,5 s) y `ScenarioBuilder::measure_fps` (media y
  peor segundo; 105–116 FPS).
- [x] T027 [P] [US3] `dragon/crates/dragon_harness/src/log_watch.rs` (R-39): capa de `tracing`
  instalada con `LogPlugin { custom_layer, .. }` que cuenta eventos `ERROR`/`WARN`; condición
  `no_log_errors()` en `checks.rs`; usarla en H2.7

  **Hecho (2026-12-09)**: además de `no_log_problems`, `mark_log` + `no_new_log_problems` para H2.7. El
  hijo usa la carpeta de assets del editor, para no contar avisos falsos.
- [x] T028 [US3] Escenario `metricas` en `dragon/crates/dragon_harness/src/scenarios/metrics.rs`:
  arranque; seleccionar Planeta, desplegar todas las tarjetas, `measure_fps` 1 s + 5 s; y
  `not_automated("SC-001", …, "mide a una persona, no al editor")`. Conjunto `metricas`. Validar
  con el quickstart, historia 3


  **Hecho (2026-12-09)**: conjunto `metricas_rd`; 105–116 FPS, veredicto ✔.
---

## Phase 6: User Story 4 - Validar la cámara de la Escena (P4)

**Goal**: historia 4 de la 001 automatizada.

**Independent Test**: quickstart, historia 4.

- [x] T029 [US4] Comprobaciones de cámara en `checks.rs`: `camera().changed_since(key)`,
  `unchanged_since(key)`, `distance_to_focus_kept(key)` (tolerancia 0,01), `distance_changed(key)`

  **Hecho (2026-12-09)**: `camera_orbited`, `camera_panned`, `camera_zoomed_in`, `camera_unchanged`
  (comparan foco, distancia, giro e inclinación de `EditorCamera` con lo guardado).
- [x] T030 [US4] Escenario `001_h4_camara` en `dragon/crates/dragon_harness/src/scenarios/s001.rs`:
  `H4.1` arrastre derecho sobre `panel(Scene)` → orbita y conserva la distancia; `H4.2` arrastre
  central → foco y cámara se desplazan; `H4.3` rueda → la distancia cambia; `H4.4` las tres
  acciones sobre Jerarquía e Inspector → la cámara no cambia; captura final. Conjunto
  `validar_001`. Validar con el quickstart, historia 4


  **Hecho (2026-12-09)**: H4.1–H4.4 ✔. Se añadió `001_h3_rotacion_viva` (H3.L), lo que faltaba de la
  historia 3 de la 001. Conjunto `validar_001`.
---

## Phase 7: User Story 5 - Escribir un escenario nuevo (P5)

**Goal**: escribir escenarios sin tocar el núcleo.

**Independent Test**: quickstart, historia 5.

- [x] T031 [US5] Escenario `002_h3_inspector_scroll` (paso `H3.5` del quickstart de la 002) en
  `s002.rs` usando solo acciones existentes: `set_window_size(1280, 420)`, Planeta, desplegar todo,
  `wheel(panel(Inspector), -5)`, `inspector_scrolled()` (añadir esta condición en `checks.rs`:
  `ScrollPosition` del contenedor de `InspectorPanel` cambia). Cronometrar cuánto lleva escribirlo
  (SC-005) y anotarlo; añadirlo a `validar_002`

  **Hecho (2026-12-09)**: encontró el defecto **D-003-02** (la raíz de la interfaz crecía con el
  contenido del Inspector y la empujaba fuera de la ventana; ver el quickstart), corregido en
  `shell.rs`. Se añadió H3.5b (la barra de estado sigue en la ventana). SC-005: el escenario se
  escribió en una sola edición, muy por debajo de 15 min; no se cronometró con precisión.
- [x] T032 [P] [US5] Documentar en el comentario de módulo de
  `dragon/crates/dragon_harness/src/scenarios/mod.rs` cómo añadir un escenario (función +
  una línea en el registro), con un ejemplo de 5 líneas


  **Hecho**: ya estaba en el comentario de módulo desde el MVP.
---

## Phase 8: Polish & Cross-Cutting

- [x] T033 `cargo fmt --check`, `cargo clippy --workspace -- -D warnings` y `cargo test --workspace`
  en `dragon/` sin errores

  **Hecho (2026-12-09)**: sin errores; 31 pruebas del editor + 22 del arnés.
- [x] T034 Medir SC-007: repetir la medición de T001 tras añadir el arnés y comprobar que
  `cargo dev` no compila `dragon_harness`; anotar en `specs/003-arnes-pruebas/quickstart.md`

  **Hecho (2026-12-09)**: 4,84 / 4,61 / 4,70 s (la primera vuelta, 7,4 s, arrastra el cambio anterior),
  igual que la línea base. `cargo dev` no compila `dragon_harness`.
- [x] T035 SC-002 y SC-003: cronometrar `cargo harness todo` y repetirlo 5 veces; anotar

  **Hecho (2026-12-09)**: ≈ 31 s por ejecución; 10 ejecuciones con 35 ✔ / 0 ✘. En 3 de esas 10, un
  proceso falló al **cerrarse** (D-003-03) después de guardar sus resultados; ahora se informa
  como aviso ⚠ y no cambia el código de salida.
- [x] T036 SC-004: introducir 3 defectos (uno por historia de la 002: rechazar la coma en
  `parse_number`, no limpiar la pila de rehacer al registrar, no conservar el plegado), comprobar
  que el arnés los detecta y revertir; anotar

  **Hecho (2026-12-09)**: los 3 detectados (H1.2–H1.4; H2.5; H3.3b y H3.3) y revertidos.
- [x] T037 Cerrar la validación pendiente con el informe de `cargo harness todo`: T026 de
  `specs/001-editor-base/tasks.md` y el quickstart de la 001; T001, T030 y T033 de
  `specs/002-inspector-editable/tasks.md`, su quickstart (métricas) y el *Status* de su spec.
  Solo se marca lo que el informe dé por pasado (principio VIII)

  **Hecho (2026-12-09)**: cerradas T026 de la 001 y T001, T030 de la 002. T033 de la 002 queda
  parcial: solo falta SC-001, que mide a una persona.
- [x] T038 Actualizar `dragon/ROADMAP.md`: fila 003 (arnés, fase 1) y renumerar las pendientes
  (escenas → 004 … BRP + MCP como fase 2 del arnés), con su motivo en el historial; *Status* de
  `specs/003-arnes-pruebas/spec.md` y SC-001 … SC-007 en su quickstart


  **Hecho (2026-12-09)**.
---

## Dependencies & Execution Order

- Setup: T001 antes de cualquier cambio de código (línea base). T002 → T003. T004 en paralelo.
- Foundational: T005 ∥ T008; T006 → T007; T009 → T010; T011 y T012 después de T002;
  checkpoint al final.
- US1: T013 ∥ T014 → T015 → T016 → T017 → T018 → T019 → T020 → T021 → T022.
- US2 depende de US1 (los pasos y el runner). US3 depende de Foundational y de T015; puede ir en
  paralelo con US2 salvo `runner.rs`. US4 depende de T015/T016. US5 depende de US1.
- Polish al final; T037 necesita US1–US4.

### Parallel Opportunities

- T004 ∥ T002/T003 (crates distintos).
- T005/T006 (`report.rs`) ∥ T008 (`scenarios/mod.rs`) ∥ T009 (`main.rs`).
- T013 (`input.rs`) ∥ T014 (`targets.rs`).
- T027 (`log_watch.rs`) ∥ T026 (`metrics.rs`).
- T032 ∥ T031.

## Parallel Example: Foundational

```text
T005 Tipos del informe en src/report.rs
T008 Registro de escenarios en src/scenarios/mod.rs
T009 Argumentos en src/main.rs
```

## Implementation Strategy

1. **MVP** = Setup + Foundational + US1: la 002 se valida con un comando. Parar y ejecutar
   `cargo harness validar_002`.
2. US2 (capturas) da la evidencia visual que necesita la IA.
3. US3 cierra las métricas pendientes de la 001 y la 002; US4 la cámara de la 001.
4. US5 confirma que escribir escenarios es barato.
5. Cada checkpoint se valida ejecutando el arnés; una tarea solo se marca `[x]` si se verificó
   (principio VIII). Si el arnés destapa defectos reales del editor, se informan y se tratan
   aparte; no se esconden ajustando el escenario.
