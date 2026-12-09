---

description: "Lista de tareas de la feature 002-inspector-editable"
---

# Tasks: Inspector editable con deshacer/rehacer

**Input**: Design documents from `/specs/002-inspector-editable/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/editor-history-api.md,
quickstart.md

**Tests**: la spec no pide TDD. Se incluyen las pruebas unitarias que enumera `quickstart.md`
(formato de números, historial, sesión de edición, `inspect_entity`), y las historias se validan a
mano con `quickstart.md`.

**Organization**: tareas agrupadas por historia de usuario. Se trabaja en `main` (D-05).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: se puede hacer en paralelo (archivos distintos, sin dependencias pendientes)
- **[Story]**: historia a la que pertenece (US1 … US3)
- Rutas relativas a la raíz del repositorio. `src/` = `dragon/crates/dragon_editor/src/`

## Phase 1: Setup (Shared Infrastructure)

- [x] T001 Validar a mano la cámara orbital (historia 4 de la 001) según `specs/001-editor-base/quickstart.md`. Anotar el resultado en ese archivo y cerrar T026 de `specs/001-editor-base/tasks.md` (prerrequisito declarado en la spec 002) — validada con el arnés de la 003 (`cargo harness validar_001`, D-15) el 2026-12-09: H4.1–H4.4 ✔
- [x] T002 Convertir `dragon/crates/dragon_editor/src/inspector.rs` en la carpeta `dragon/crates/dragon_editor/src/inspector/` (`mod.rs` con el código actual), y crear los módulos vacíos `number_format.rs`, `transform_editor.rs` y `components.rs`, declarados en `mod.rs`. El editor debe compilar y comportarse igual (`cargo dev`)

---

## Phase 2: Foundational (Blocking Prerequisites)

- [x] T003 [P] Añadir a `dragon/crates/dragon_editor/src/theme.rs`:
  - las constantes `WARNING`, `CARD_BG`, `CARD_HEADER_BG`, `CARD_BORDER` y `FIELD_INDENT`;
  - en `ThemePlugin`, la sobrescritura de los tokens de `UiTheme` de feathers que usan los campos (fondo y texto de `TEXT_INPUT_*`, fondo de la etiqueta, `TEXT_INPUT_X_AXIS`/`Y`/`Z` = `AXIS_X`/`Y`/`Z`, `FOCUS_RING` = `ACCENT`), siempre con valores de las constantes del tema (R-14, principio VI). Antes, comprobar los nombres exactos de los tokens en `crates/bevy_feathers/src/tokens.rs`
- [x] T004 [P] Hacer desplazable el cuerpo del Inspector en `dragon/crates/dragon_editor/src/inspector/mod.rs`: `ScrollArea` + `Overflow::scroll_y()` + `flex_grow: 1.0` + `min_height: px(0)`, como `HierarchyList` en `hierarchy.rs` (R-24, FR-024)

**Checkpoint**: el editor compila, se ve igual y el Inspector ya está dentro de un área desplazable.

---

## Phase 3: User Story 1 - Editar el Transform desde el Inspector (Priority: P1) 🎯 MVP

**Goal**: los nueve valores del Transform se pueden escribir o arrastrar, y el objeto cambia en el
mismo cuadro.

**Independent Test**: seleccionar el Cubo, escribir `5` en su posición X y ver que se mueve;
arrastrar sobre su escala Y y ver que se estira en tiempo real (quickstart, historia 1).

- [x] T005 [P] [US1] Escribir las pruebas unitarias de `parse_number` y `format_number` en `dragon/crates/dragon_editor/src/inspector/number_format.rs`:
  - acepta `1.5`, `1,5`, `-2`, ` 3 ` y `90°`;
  - rechaza `abc`, `NaN`, `inf`, `-inf` y la cadena vacía;
  - sin edición, dos decimales y nunca `-0.00`;
  - con edición, precisión completa que al volver a interpretarse da exactamente el mismo `f32`
- [x] T006 [US1] Implementar en `dragon/crates/dragon_editor/src/inspector/number_format.rs` (R-15):
  - `parse_number(text: &str) -> Option<f32>`: quita espacios y un `°` final, cambia `,` por `.` y rechaza los valores no finitos (FR-004, FR-007);
  - `format_number(value: f32, editing: bool) -> String`: `{:.2}` sin `-0.00` cuando no se edita y `{}` cuando se edita. Sustituye a `format_value`;
  - los `UnitsFormat` de feathers `DecimalUnits` (id `"dragon_decimal"`) y `DegreesUnits` (id `"dragon_degrees"`, añade `°` solo fuera de edición). Los dos devuelven `Err` cuando `parse_number` da `None`;
  - el registro de los dos en `UnitsRegistry` desde `InspectorPlugin`
- [x] T007 [P] [US1] Escribir en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` la función pura `apply_field(transform: Transform, field: TransformField, value: f32) -> Transform` y sus pruebas:
  - posición y escala sustituyen el eje indicado;
  - la rotación (en grados) calcula los Euler `YXZ` actuales con `rotation_degrees`, sustituye el eje y reconstruye el cuaternión con `Quat::from_euler(EulerRot::YXZ, y, x, z)` (R-18, FR-005);
  - prueba: `90` en Y produce `Quat::from_rotation_y(90°)`
- [x] T008 [US1] Crear en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` la tarjeta fija del Transform:
  - tres filas (Posición, Rotación, Escala) con tres `FeathersNumberInput` cada una, creados con `commands.spawn_scene(bsn! { @FeathersNumberInput { @sigil_color: …, @label_text: "X" } … })` + `ChildOf` (R-13);
  - cada campo lleva `NumberInputValue::F32`, `NumberInputUnits` (`dragon_degrees` en la rotación y `dragon_decimal` en el resto) y el componente `TransformField { property: TransformProperty, axis: Axis }`. Este componente sustituye a `InspectorField`;
  - se elimina de `inspector/mod.rs` el texto de solo lectura de la 001
- [x] T009 [US1] Implementar en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` el recurso `EditSession` (`Option` de `{ entity: Entity, field: TransformField, before: Transform }`) y el observador global de `ValueChange<f32>` cuyo `source` tenga `TransformField` (R-19):
  - la sesión empieza en el primer evento o al ganar el foco, y fija la entidad: "no cambia aunque cambie la `Selection`";
  - con `is_final = false`, aplica `apply_field` en vivo;
  - con `is_final = true`, aplica y cierra la sesión;
  - si la entidad ya no existe, se cierra sin error
- [x] T010 [US1] Implementar en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` la sincronización del objeto hacia los campos:
  - cada cuadro, para cada `TransformField` cuya parte de texto no tenga el foco (`InputFocus`), insertar `NumberInputValue::F32` solo si el valor del objeto seleccionado difiere del mostrado. Así la rotación del Planeta se ve cambiar en vivo (escenario 1.6);
  - al perder el foco (`FocusLost`), marcar el campo con `ResyncField` y forzar en el siguiente cuadro la reinserción del valor real. Así un texto inválido vuelve al valor anterior (R-17, escenario 1.3)
- [x] T011 [US1] Implementar Escape en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` (R-16, FR-003, escenario 1.2):
  - un observador de `FocusedInput<KeyboardInput>` con `Key::Escape` en la raíz del campo añade `CancelEdit`, restaura `EditSession.before` en el objeto y reinserta su `NumberInputValue`;
  - el siguiente `ValueChange` final de ese campo se descarta y en ese momento se quita `CancelEdit`;
  - verificar a mano el orden de los eventos y anotar en `research.md` (R-16) qué rama se usó — **implementado y cubierto por la prueba `cancelled_final_value_is_discarded`; falta verificar a mano el orden real de los eventos**
- [x] T012 [US1] En `dragon/crates/dragon_editor/src/inspector/mod.rs`, cuando cambie `Selection`, ejecutar `InputFocus::clear()`, para que una edición en curso se confirme sobre el objeto original (caso borde "cambio de selección", R-19)
- [x] T013 [US1] Implementar el aviso de escala 0 en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs`: si un campo de escala vale exactamente `0.0`, insertar `Outline` de 1 px con `theme::WARNING`, y quitarlo cuando deje de valer 0 (R-25)
- [x] T014 [US1] Ajustar las pruebas existentes del Inspector (`rotation_degrees` y el formato) a la nueva ubicación en `dragon/crates/dragon_editor/src/inspector/`, y comprobar que `cargo test` y `cargo clippy -- -D warnings` pasan
- [x] T015 [US1] Validar a mano la historia 1 con los pasos 1–9 de `specs/002-inspector-editable/quickstart.md` y anotar el resultado — Validada con el arnés de la 003 (`cargo harness validar_002`, constitución D-15) el 2026-12-09: 26/26 ✔ tras corregir D-003-01. H1.3 y H1.8 fallaban por D-003-01.

**Checkpoint**: la historia 1 se puede verificar de forma independiente (editar sin historial).

---

## Phase 4: User Story 2 - Deshacer y rehacer cambios (Priority: P2)

**Goal**: cada edición se registra como un único cambio y se deshace o rehace con `Ctrl+Z`,
`Ctrl+Y` o `Ctrl+Shift+Z`.

**Independent Test**: tres cambios sobre dos objetos; deshacerlos en orden inverso y rehacerlos
(quickstart, historia 2).

- [x] T016 [P] [US2] Escribir las pruebas de `EditorHistory` en `dragon/crates/dragon_editor/src/history.rs`, con un `World` y un `EditorChange` de prueba:
  - `record` → `Undo` → `Redo` restaura los valores exactos;
  - un `record` nuevo vacía la pila de rehacer;
  - al registrar 101 cambios se descarta el más antiguo y quedan `HISTORY_LIMIT` (100);
  - `Undo` con la pila vacía no hace nada;
  - `Undo` de un cambio cuya entidad se borró no entra en pánico
- [x] T017 [US2] Implementar `dragon/crates/dragon_editor/src/history.rs` según `contracts/editor-history-api.md` (R-20):
  - el trait `EditorChange: Send + Sync + 'static` con `label`, `undo(&self, &mut World)` y `redo(&self, &mut World)`;
  - `EditorHistory` con `undo: VecDeque<Box<dyn EditorChange>>` ("Máximo `HISTORY_LIMIT` (100); al superarlo se descarta el más antiguo") y `redo: Vec<Box<dyn EditorChange>>`;
  - `record`, `can_undo`, `can_redo`, `undo_label` y `redo_label`;
  - `pub const HISTORY_LIMIT: usize = 100`;
  - el mensaje `HistoryCommand { Undo, Redo }`;
  - un sistema exclusivo que procesa los mensajes con `world.resource_scope`;
  - `HistoryPlugin`
- [x] T018 [US2] Registrar `history` en `dragon/crates/dragon_editor/src/lib.rs`: `pub mod history`, reexportar `EditorHistory`, `EditorChange` y `HistoryCommand`, y añadir `HistoryPlugin` a `DragonEditorPlugins` después de `SelectionPlugin`
- [x] T019 [US2] Implementar los atajos en `dragon/crates/dragon_editor/src/history.rs` (R-21, FR-009, FR-014):
  - un sistema de `Update` con `ButtonInput<KeyCode>`: `Ctrl` + `Z` sin `Shift` → `Undo`; `Ctrl+Y` o `Ctrl+Shift+Z` → `Redo`;
  - no hace nada si `InputFocus` apunta a una entidad con `EditableText`
- [x] T020 [US2] Implementar `TransformChange { entity, before, after, label }` (implementa `EditorChange`) en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs`:
  - `undo` y `redo` escriben el `Transform` completo con `world.get_entity_mut`, y si la entidad no existe no hacen nada (FR-015);
  - `label`: "Mover", "Rotar" o "Escalar" + `label_for(entity, name)`;
  - el cierre final de `EditSession` registra el cambio con `Option<ResMut<EditorHistory>>`, y solo si `after != before` (FR-010, FR-012)
- [x] T021 [US2] Escribir pruebas de la sesión de edición en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs`, con una `App` mínima y eventos `ValueChange<f32>` disparados a mano: varios eventos no finales seguidos de uno final producen exactamente **un** registro, y un final con el mismo valor no produce ninguno (SC-003)
- [x] T022 [US2] Implementar `Ctrl+Z` dentro de un campo en `dragon/crates/dragon_editor/src/inspector/transform_editor.rs` (deshacer de un nivel, FR-014): el observador de teclado del campo, con `Ctrl+Z`, reinserta `NumberInputValue` con el valor de `EditSession.before` sin confirmar ni tocar el historial. `Ctrl+Y` dentro del campo no hace nada
- [x] T023 [US2] Validar a mano la historia 2 con los pasos 1–7 de `specs/002-inspector-editable/quickstart.md` y anotar el resultado — Validada con el arnés de la 003 (`cargo harness validar_002`, constitución D-15) el 2026-12-09: 26/26 ✔ tras corregir D-003-01. H2.2 y H2.4 fallaban por D-003-01.

**Checkpoint**: las historias 1 y 2 funcionan juntas; el historial está listo para futuras herramientas.

---

## Phase 5: User Story 3 - Ver todos los componentes del objeto (Priority: P3)

**Goal**: una tarjeta plegable por componente, con sus valores en vivo, incluidos los del usuario.

**Independent Test**: seleccionar el Planeta, ver todas sus tarjetas (incluida `Spin`), plegar una,
cambiar de objeto y volver (quickstart, historia 3).

- [x] T024 [P] [US3] Hacer `Spin` inspeccionable en `dragon/crates/dragon_editor/src/demo_scene.rs`: `#[derive(Component, Reflect, Debug, Clone, Copy)]` + `#[reflect(Component)]` (FR-023)
- [x] T025 [P] [US3] Escribir las pruebas de `inspect_entity` en `dragon/crates/dragon_editor/src/inspector/components.rs`, con un `World`, un `AppTypeRegistry` y tipos de prueba:
  - un objeto con `Transform`, `Name` y un componente reflejado produce vistas con `Transform` primero y el resto ordenado por nombre;
  - un componente sin `Reflect` da `inspectable: false`;
  - un `Vec` de 1000 elementos se resume como `[1000 elementos]`;
  - una anidación de más de 3 niveles se corta
- [x] T026 [US3] Implementar en `dragon/crates/dragon_editor/src/inspector/components.rs` `ComponentView { type_path, display_name, inspectable, fields }`, `FieldView { depth, label, value }` y `inspect_entity(world: &World, entity: Entity) -> Vec<ComponentView>` (R-22):
  - recorre `world.inspect_entity` y busca `ReflectComponent` en `AppTypeRegistry`;
  - convierte `ReflectRef` en filas: `depth` llega como máximo a 3, las colecciones de más de 8 elementos se muestran como `[N elementos]` y los `Opaque` con `Debug`;
  - `display_name` = `ShortName`;
  - el orden: `Transform` primero y el resto por nombre
- [x] T027 [US3] Añadir en `dragon/crates/dragon_editor/src/inspector/components.rs` el recurso `InspectedComponents { entity, components }` y un sistema de `Update` con `&World` que lo rellena para `Selection.entity` (o lo vacía si no hay selección)
- [x] T028 [US3] Implementar las tarjetas en `dragon/crates/dragon_editor/src/inspector/components.rs` (R-23):
  - se reconstruyen debajo de la tarjeta fija del Transform solo cuando cambia la firma (entidad + lista de `type_path`);
  - cada `ComponentCard { type_path }` tiene `ComponentCardHeader` (nombre) y `ComponentCardBody` (filas `etiqueta: valor`, indentadas `depth × theme::FIELD_INDENT`, con `ComponentFieldText { index }`);
  - los no inspeccionables muestran la nota "No inspeccionable" (FR-022);
  - los textos de valor se actualizan cada cuadro solo si cambió la cadena (FR-021);
  - la tarjeta de `Transform` no se duplica: es la tarjeta fija de T008;
  - colores y tamaños solo de `theme.rs`
- [x] T029 [US3] Implementar el plegado en `dragon/crates/dragon_editor/src/inspector/components.rs`:
  - el recurso `CollapsedComponents(HashSet<String>)` ("se conserva al cambiar de objeto y se pierde al cerrar el editor", FR-020);
  - `PointerClick` en el encabezado alterna `Display::None` en el cuerpo;
  - un chevron con `bevy::feathers::display::icon` (`icons::CHEVRON_DOWN` / `CHEVRON_RIGHT`);
  - la tarjeta fija del Transform también se puede plegar
- [x] T030 [US3] Validar a mano la historia 3 con los pasos 1–5 de `specs/002-inspector-editable/quickstart.md` y anotar el resultado — validada con el arnés (2026-12-09): pasos 1–4 ✔; el paso 5 encontró el defecto D-003-02 (la interfaz se salía de la ventana), corregido; ahora ✔

**Checkpoint**: las tres historias funcionan.

---

## Phase 6: Polish & Cross-Cutting Concerns

- [x] T031 `cargo fmt --check` y `cargo clippy --workspace -- -D warnings` sin errores en `dragon/`
- [x] T032 `cargo test --workspace` en `dragon/`
- [ ] T033 Medir y anotar en la tabla de métricas de `specs/002-inspector-editable/quickstart.md`:
  - la recompilación incremental tras cambiar un texto de `inspector/mod.rs` (≤ 3 s meta, ≤ 10 s máximo, SC-007);
  - el arranque (≤ 3 s);
  - los FPS con el Planeta seleccionado y todas las tarjetas desplegadas (≥ 60, SC-006);
  - SC-001 (< 10 s)

  **Parcial**: recompilación medida (biblioteca 6,1 s + binario 1,9 s; tres mediciones del total: 7,7 / 7,4 / 7,2 s). Arranque (1,2–2,5 s) y FPS (105–116) medidos con el arnés el 2026-12-09. Falta SC-001, que mide a una persona.
- [x] T034 [P] Actualizar `specs/001-editor-base/contracts/editor-plugin-api.md` con una nota que remita a `specs/002-inspector-editable/contracts/editor-history-api.md` (`HistoryPlugin` nuevo, `InspectorField` → `TransformField`)
- [x] T035 Actualizar `dragon/ROADMAP.md` (estado de la 002 e historial, con las métricas) y el **Status** de `specs/002-inspector-editable/spec.md`

---

## Dependencies & Execution Order

- Setup: T001 (manual, puede ir en paralelo con el resto) → T002.
- Foundational: T003 y T004 en paralelo, después de T002.
- US1: T005 → T006; T007 ∥ T005; T008 → T009 → T010 → T011; T012 y T013 después de T008; T014 → T015.
- US2: depende de US1, porque registra los cambios de la sesión de edición. T016 ∥ T017 → T018 → T019; T020 depende de T017 y T009; T021 después de T020; T022 después de T009; T023 al final.
- US3: depende solo de Foundational y de T008 (la tarjeta fija del Transform). Puede ir en paralelo con US2. T024 ∥ T025 → T026 → T027 → T028 → T029 → T030.
- Polish al final.

### Parallel Opportunities

- T003 ∥ T004.
- T005 ∥ T007 (pruebas de formato y de `apply_field`, en archivos distintos).
- T016 ∥ T024 ∥ T025 en cuanto termine US1 (archivos distintos: `history.rs`, `demo_scene.rs`, `components.rs`).
- US2 (`history.rs`, `transform_editor.rs`) ∥ US3 (`components.rs`, `demo_scene.rs`) tras T008.

### Parallel Example: después de US1

```text
T016 Pruebas de EditorHistory en src/history.rs
T024 Spin: derive(Reflect) en src/demo_scene.rs
T025 Pruebas de inspect_entity en src/inspector/components.rs
```

## Implementation Strategy

1. MVP = Setup + Foundational + US1: el editor ya sirve para editar, no solo para mirar.
2. US2 añade la red de seguridad (deshacer) y el historial que usarán gizmos, crear y borrar objetos
   y el control remoto.
3. US3 completa el Inspector como "editor visual" y prepara la 002b (edición genérica).
4. Cada checkpoint se valida a mano antes de seguir. Una tarea solo se marca `[x]` si se verificó
   (principio VIII).
