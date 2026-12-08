# Contrato: comando `cargo harness` y API de escenarios

Dos interfaces públicas: la **línea de comandos** (la usan RD y la IA) y la **API para escribir
escenarios** (la usan quienes implementan features futuras, historia 5). Ver
[data-model.md](../data-model.md) para los tipos y [research.md](../research.md) para el porqué.

## 1. Línea de comandos

Se ejecuta dentro de `dragon/`. `cargo harness` es un alias de
`cargo run -p dragon_harness --features dev --`.

| Comando | Efecto |
|---|---|
| `cargo harness <conjunto>` | Ejecuta todos los escenarios del conjunto (`validar_001`, `validar_002`, `metricas`, `todo`). |
| `cargo harness <escenario>` | Ejecuta un solo escenario por su id. |
| `cargo harness --list` | Lista conjuntos y escenarios con su descripción. Sin ventana. |
| `cargo harness <x> --keep-open` | Al terminar cada escenario, deja la ventana abierta hasta que se cierre (para mirar). |
| `cargo harness <x> --step-delay <ms>` | Espera extra entre pasos, para verlo en vivo. Por defecto 0. |

Uso interno (no se invoca a mano): `dragon_harness --run-one <escenario> --out <carpeta>`.

**Salida estándar**: el informe de texto (formato de R-37), terminado en una línea de resumen:

```text
Resumen: 34 pasos · 33 ✔ · 1 ✘ · 1 no automatizado · 0 sin ejecutar · 41,2 s
Informe: dragon/target/harness/2026-12-08_15-30-12_validar_002/informe.txt
```

**Códigos de salida**:

| Código | Significado |
|---|---|
| `0` | Todo pasó y ninguna métrica superó su máximo. |
| `1` | Algún paso falló, algún escenario terminó mal (pánico, tiempo, cierre externo) o alguna métrica es `Fail`. |
| `2` | Uso incorrecto: conjunto o escenario desconocido (se imprime la lista), argumentos inválidos. No se abre ninguna ventana. |

**Archivos** (FR-015 … FR-017):

```text
dragon/target/harness/
├── <AAAA-MM-DD_HH-MM-SS>_<conjunto>/
│   ├── informe.txt
│   ├── informe.json          # RunReport
│   └── <escenario>/
│       ├── resultado.json    # ScenarioResult escrito por el proceso hijo
│       └── <id-del-paso>.png # p. ej. H1.8.png
└── ultimo/                   # copia de la última ejecución
```

El formato de `informe.json` es estable: se puede añadir campos, pero no renombrar ni quitar los
existentes sin actualizar este contrato.

## 2. API para escribir escenarios

Un escenario es una función que recibe un `ScenarioBuilder` y encadena acciones. Cada acción con
`id` aparece en el informe; el resto son pasos internos.

```rust
// dragon/crates/dragon_harness/src/scenarios/s002.rs (ilustrativo)
pub fn h1_transform(s: &mut ScenarioBuilder) {
    s.click_hierarchy_row("Cubo");
    s.type_into(field(Translation, X), "5").key(Key::Enter);
    s.check("H1.1", "Escribir 5 en la posición X mueve el Cubo a X = 5",
            translation("Cubo").x().approx(5.0));

    s.type_into(field(Scale, X), "0").key(Key::Enter);   // con la Torre seleccionada
    s.check("H1.8", "Escala X = 0 se acepta y muestra el aviso", field_warning(field(Scale, X)))
     .capture();
}
```

### Acciones (entrada simulada, FR-006 … FR-008)

| Acción | Qué hace |
|---|---|
| `click_hierarchy_row(name)` | Clic izquierdo en el centro de la fila de la Jerarquía del objeto `name`. |
| `click(target)` / `click_with(button, target)` | Clic en el centro de un `Target`. |
| `move_to(target)` | Mueve el puntero al centro de un `Target`. |
| `drag(button, target, delta, frames)` | Pulsa sobre `target`, mueve `delta` px repartidos en `frames` frames y suelta. |
| `wheel(target, lines)` | Mueve el puntero a `target` y gira la rueda `lines` líneas. |
| `type_into(field, text)` | Clic en el campo para editarlo, selecciona todo y escribe `text` carácter a carácter. |
| `type_text(text)` | Escribe en lo que tenga el foco. |
| `key(key)` | Pulsa y suelta una tecla (`Enter`, `Escape`…). |
| `chord(&[mods], key)` | Combinación: `chord(&[Ctrl], Z)`, `chord(&[Ctrl, Shift], Z)`. |
| `toggle_card(type_path)` | Clic en el encabezado de la tarjeta del componente. |
| `set_window_size(w, h)` | Cambia el tamaño lógico de la ventana. |
| `wait_frames(n)` / `wait_until(desc, cond)` | Esperas (FR-011). |
| `remember(key, query)` | Guarda un valor para compararlo después (por ejemplo la cámara antes de un arrastre). |

**Targets**: `hierarchy_row(name)`, `panel(Panel::Scene \| Hierarchy \| Inspector)`,
`field(property, axis)`, `card(type_path)`. Si un `Target` no existe o tiene tamaño cero, la
acción falla de forma **fatal** con "no se encontró <target>" (edge case de la spec).

### Comprobaciones (FR-010)

`check(id, description, condition)` evalúa la condición una vez (tras esperar 1 frame) y registra
el resultado; `check_eventually(id, description, condition)` la reintenta hasta el límite de
tiempo. Condiciones disponibles:

| Condición | Comprueba |
|---|---|
| `translation(name)` / `rotation_deg(name)` / `scale(name)` + `.x()/.y()/.z()` + `.approx(v)` / `.approx_tol(v, tol)` | Valor del `Transform` (tolerancia por defecto 0,005; rotación 0,05°). |
| `selected(name)` / `nothing_selected()` | Recurso `Selection`. |
| `field_text(field, "1.50")` | Texto mostrado por el campo. |
| `field_warning(field)` | El campo muestra el aviso de color. |
| `undo_len(n)` / `redo_len(n)` | Recurso `EditorHistory`. |
| `cards(&["Transform", "Spin", …])` / `card_first("Transform")` / `card_collapsed(path, bool)` | Tarjetas del Inspector. |
| `camera()` + `.changed_since(key)` / `.unchanged_since(key)` / `.distance_to_focus_kept(key)` / `.distance_changed(key)` | `EditorCamera`. |
| `inspector_scrolled()` | El Inspector se desplazó. |
| `no_log_errors()` | Ningún `ERROR`/`WARN` registrado durante el escenario. |
| `custom(desc, |world| -> Result<(), (String, String)>)` | Salida de emergencia para casos nuevos; `Err((esperado, obtenido))`. |

Modificadores de un paso: `.capture()` (captura al terminar), `.timeout(Duration)`.

### Métricas (FR-018 … FR-020)

| Acción | Qué hace |
|---|---|
| `measure_fps(id, description, warmup, window)` | Mide los FPS medios (R-36) y registra una `Metric`. |
| (automático) | El arranque se mide en cada escenario y se informa en el escenario `metricas`. |

### No automatizado (FR-022)

`s.not_automated(id, description, reason)` registra el paso como `NotAutomated` con su motivo.

### Registro

```rust
// dragon/crates/dragon_harness/src/scenarios/mod.rs (ilustrativo)
pub fn registry() -> Registry {
    Registry::new()
        .scenario("001_h4_camara", "001 · Historia 4: cámara del editor", s001::h4_camera)
        .scenario("002_h1_transform", "002 · Historia 1: editar el Transform", s002::h1_transform)
        // …
        .suite("validar_001", "Validación de la feature 001", &["001_h4_camara"])
        .suite("validar_002", "Validación de la feature 002", &["002_h1_transform", /* … */])
}
```

Añadir un escenario = escribir su función y una línea en el registro; no se toca el núcleo
(historia 5).

## 3. Lo que el arnés pide al editor

Solo lectura de componentes y recursos públicos ya existentes (R-33) y una función nueva:
`EditorHistory::redo_len(&self) -> usize`. Cualquier necesidad futura de identificar un elemento se
resuelve con un componente público del propio editor, nunca con un "modo prueba" (FR-024).
