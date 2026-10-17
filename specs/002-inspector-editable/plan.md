# Implementation Plan: Inspector editable con deshacer/rehacer

**Branch**: `002-inspector-editable` (trabajo en `main`, D-05) | **Date**: 2026-10-17 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/002-inspector-editable/spec.md`

## Summary

El Inspector de solo lectura de la 001 pasa a ser editable:

- Los nueve valores del `Transform` se convierten en campos `FeathersNumberInput`, que se pueden
  escribir o arrastrar. La coma se acepta como separador decimal, la rotación se edita en grados y
  Escape cancela.
- Un historial nuevo (`EditorHistory`, patrón *command* con el trait `EditorChange`) registra cada
  edición como un único cambio y se maneja con `Ctrl+Z`, `Ctrl+Y` y `Ctrl+Shift+Z`. Está pensado
  como punto de extensión para gizmos, crear y borrar objetos y control remoto.
- El Inspector muestra todos los componentes del objeto mediante `Reflect`, en tarjetas plegables
  y con desplazamiento. Solo el `Transform` es editable.

Todo se hace en `dragon/`, sin modificar Bevy.

## Technical Context

**Language/Version**: Rust estable 1.99.0 (mínimo 1.97.1, exigido por Bevy 0.20)

**Primary Dependencies**: Bevy v0.20.0 del propio repositorio. Se usan
`bevy_feathers::controls::{FeathersNumberInput, NumberInputValue, UnitsFormat, UnitsRegistry}`,
`bevy_ui_widgets::{ValueChange, ScrollArea}`, `bevy_input_focus::{InputFocus, FocusedInput,
FocusLost}`, `bevy_reflect` (`AppTypeRegistry`, `ReflectComponent`, `ReflectRef`) y `bevy_scene`
(`bsn!`, `spawn_scene`). No hay dependencias nuevas.

**Storage**: N/A (el historial vive en memoria, FR-016)

**Testing**: `cargo test` para la lógica pura y la lógica sobre `World` (formato de números,
historial, sesión de edición, `inspect_entity`); validación manual según `quickstart.md`

**Target Platform**: editor de escritorio, Windows 10/11 (referencia) y Linux

**Project Type**: aplicación de escritorio (editor) + biblioteca de plugins

**Performance Goals**: ≥ 60 FPS con el Planeta seleccionado y todas las tarjetas visibles
(SC-006); el valor editado se ve en el mismo cuadro (SC-004); recompilación incremental ≤ 3 s
(meta) / ≤ 10 s (máximo, SC-007)

**Constraints**: cero cambios a archivos de Bevy; colores solo desde `theme.rs`; sin código
específico por componente para las tarjetas (principio VII)

**Scale/Scope**:
- Unas 5 piezas nuevas en el crate `dragon_editor`: `history.rs` y la carpeta `inspector/` con
  cuatro archivos.
- Historial de 100 cambios.
- Objetos de hasta unos 30 componentes.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principio | Cumplimiento en esta feature | Estado |
|-----------|------------------------------|--------|
| I. Bevy único upstream | Solo `dragon/`. Las limitaciones de feathers (Escape confirma, la coma no se acepta, no hay deshacer de texto) se rodean desde fuera: R-15, R-16 y R-21 | ✅ |
| II. 100 % Rust, UI nativa | `FeathersNumberInput`, `bsn!`, `bevy_ui` y `ScrollArea` | ✅ |
| III. Velocidad | Un crate con módulos pequeños (R-26). Tarjetas con firma, sin reconstruir cada cuadro (R-23). Métricas en `quickstart.md` | ✅ |
| IV. Alcance Hammer | Editar el Transform (diseñador) y ver componentes (programador). Nada fuera de alcance | ✅ |
| V. Móvil primera clase | Solo código de editor. El único cambio de runtime (`Spin: Reflect`) es compatible con Android | ✅ |
| VI. Bonito por defecto | Colores nuevos (`WARNING`, tarjetas) y tokens de feathers rellenados desde `theme.rs` (R-14) | ✅ |
| VII. Todo es un plugin | `HistoryPlugin` nuevo e independiente. Inspector basado en `Reflect` (R-22). El juego sigue funcionando sin editor | ✅ |
| VIII. Honestidad del estado | ROADMAP actualizado. Métricas pendientes marcadas como tales | ✅ |

**Re-check post-diseño (Fase 1)**: sin violaciones. Hay una diferencia de comportamiento respecto
de la spec, que se describe abajo y no viola la constitución.

### Desviación respecto de la spec

- **Escenario 2.6 / FR-014 (deshacer dentro del campo)**: el texto editable de Bevy 0.20 no tiene
  deshacer propio. Se implementa como un deshacer de **un nivel**, que devuelve el campo al texto
  con el que empezó la edición (R-21). Cumple el espíritu del escenario: `Ctrl+Z` no toca el
  historial mientras se escribe. Se recomienda ajustar la redacción del escenario 2.6 en la spec,
  o aceptarlo así, antes de `/speckit-tasks`.

## Project Structure

### Documentation (this feature)

```text
specs/002-inspector-editable/
├── plan.md              # Este archivo
├── research.md          # Fase 0: decisiones R-13 … R-26
├── data-model.md        # Fase 1: recursos, componentes y tipos
├── quickstart.md        # Fase 1: validación manual, pruebas y métricas
├── contracts/
│   └── editor-history-api.md
├── checklists/
│   └── requirements.md
└── tasks.md             # Fase 2 (/speckit-tasks)
```

### Source Code (repository root)

```text
dragon/crates/dragon_editor/src/
├── lib.rs                       # + mod history; HistoryPlugin en DragonEditorPlugins
├── history.rs                   # NUEVO: EditorChange, EditorHistory, HistoryCommand, atajos
├── theme.rs                     # + WARNING, colores de tarjeta, tokens de UiTheme (R-14)
├── selection.rs                 # sin cambios
├── demo_scene.rs                # Spin: derive(Reflect)
├── inspector/                   # sustituye a inspector.rs
│   ├── mod.rs                   # InspectorPlugin, panel desplazable, quitar foco al cambiar selección
│   ├── number_format.rs         # parse_number, format_number, dragon_decimal / dragon_degrees
│   ├── transform_editor.rs      # TransformField, EditSession, TransformChange, Escape, resync
│   └── components.rs            # inspect_entity, ComponentView, tarjetas, CollapsedComponents
└── (hierarchy, shell, viewport, status_bar, main sin cambios)
```

**Structure Decision**: un solo crate (`dragon_editor`, igual que en la 001). El Inspector pasa de
un archivo a una carpeta con cuatro módulos, y el historial va en su propio módulo y plugin, porque
lo usarán otras features. Separarlo en un crate se reevaluará en la 003 (R-26).

## Complexity Tracking

Sin violaciones de la constitución que justificar.
