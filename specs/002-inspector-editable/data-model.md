# Data Model: Inspector editable con deshacer/rehacer

Todo el estado vive en el ECS de Bevy (recursos y componentes). Nada persiste al cerrar el editor
(FR-016). Los tipos de la 001 (`Selection`, `EditorOnly`, `EditorCamera`…) no cambian.

## Recursos

### `EditorHistory` (`history.rs`)

| Campo | Tipo | Regla |
|-------|------|-------|
| `undo` | `VecDeque<Box<dyn EditorChange>>` | Cambios que se pueden deshacer, el más reciente al final. Máximo `HISTORY_LIMIT` (100); al superarlo se descarta el más antiguo (FR-013). |
| `redo` | `Vec<Box<dyn EditorChange>>` | Cambios deshechos que se pueden rehacer, el más reciente al final. |

**Operaciones**
- `record(change)`: registra un cambio ya aplicado → `undo.push_back(change)`, `redo.clear()`
  (FR-011) y recorte por el límite.
- `Undo` (mensaje): si `undo` está vacío, no hace nada (escenario 2.5). Si no, saca el último,
  ejecuta `change.undo(world)` y lo mueve a `redo`.
- `Redo` (mensaje): es la operación simétrica.
- `can_undo()`, `can_redo()`, `undo_label()`, `redo_label()`: consultas de solo lectura para
  futuras barras y menús.

**Estados**

```text
            record                 Undo                    Redo
  ┌────────┐ ───► undo+1, redo=∅   undo-1, redo+1          undo+1, redo-1
  │ vacío  │
  └────────┘  Undo/Redo con la pila correspondiente vacía → sin efecto, sin error
```

### `EditSession` (`inspector/transform_editor.rs`)

`Option` dentro de un recurso: como máximo hay una edición en curso.

| Campo | Tipo | Regla |
|-------|------|-------|
| `entity` | `Entity` | Objeto que se edita. Se fija al empezar la sesión y **no** cambia aunque cambie la `Selection` (caso borde de selección). |
| `field` | `TransformField` | Campo que originó la sesión. |
| `before` | `Transform` | Valor del objeto al empezar. |

**Transiciones**
- `None` → `Some`: primer `ValueChange` de un campo, o el campo gana el foco.
- `Some` → `Some`: `ValueChange` con `is_final = false` (arrastre). Se aplica en vivo y no se
  registra nada.
- `Some` → `None` con registro: `ValueChange` final con `after != before` → `record(TransformChange)`.
- `Some` → `None` sin registro: `ValueChange` final con `after == before` (FR-012), cancelación
  (`CancelEdit`) o el objeto dejó de existir.

### `CollapsedComponents` (`inspector/components.rs`)

| Campo | Tipo | Regla |
|-------|------|-------|
| `0` | `HashSet<String>` | Rutas de tipo (`ComponentInfo::name`) de los componentes plegados. Se conserva al cambiar de objeto y se pierde al cerrar el editor (FR-020). |

### `InspectedComponents` (`inspector/components.rs`)

| Campo | Tipo | Regla |
|-------|------|-------|
| `entity` | `Option<Entity>` | Objeto leído este cuadro. |
| `components` | `Vec<ComponentView>` | Resultado de `inspect_entity`, con el `Transform` primero y el resto ordenado por nombre. |

## Tipos de datos (no ECS)

### `trait EditorChange` (`history.rs`)

| Método | Contrato |
|--------|----------|
| `label(&self) -> String` | Descripción legible en español, por ejemplo "Mover Cubo", "Rotar Planeta", "Escalar Torre". |
| `undo(&self, world: &mut World)` | Deja el mundo como estaba antes del cambio. Si el objetivo no existe, no hace nada (FR-015). |
| `redo(&self, world: &mut World)` | Vuelve a aplicar el cambio. Si el objetivo no existe, no hace nada. |

Requisitos: `Send + Sync + 'static`.

### `TransformChange` (implementa `EditorChange`)

| Campo | Tipo | Regla |
|-------|------|-------|
| `entity` | `Entity` | Objeto afectado. |
| `before` | `Transform` | Valor completo antes del cambio. |
| `after` | `Transform` | Valor completo después del cambio. Siempre `!= before`. |
| `label` | `String` | "Mover", "Rotar" o "Escalar" según la propiedad, seguido de la etiqueta del objeto (`label_for`). |

### `ComponentView` / `FieldView` (`inspector/components.rs`)

| Campo | Tipo | Regla |
|-------|------|-------|
| `type_path` | `String` | Clave estable (`ComponentInfo::name`). |
| `display_name` | `String` | `ShortName` del tipo. |
| `inspectable` | `bool` | `false` si el tipo no tiene `ReflectComponent` registrado → nota "No inspeccionable". |
| `fields` | `Vec<FieldView>` | Vacía si no es inspeccionable. |

`FieldView { depth: u8, label: String, value: String }`:
- `depth` llega como máximo a 3; lo que esté más hondo se muestra resumido.
- Las colecciones de más de 8 elementos se muestran como `[N elementos]`.
- `value` está vacío en las filas que son "encabezado" de una estructura anidada.

## Componentes

### `TransformField` (en la raíz de cada `FeathersNumberInput` del Transform)

| Campo | Tipo | Regla |
|-------|------|-------|
| `property` | `TransformProperty` | `Translation`, `Rotation` o `Scale` (tipo existente de la 001). |
| `axis` | `Axis` | `X`, `Y` o `Z` (tipo existente). |

Sustituye a `InspectorField`, el texto de solo lectura de la 001.

**Validación del valor recibido** (`ValueChange<f32>`): llega ya filtrado por `parse_number`. Es
finito, y la coma ya se convirtió en punto (FR-004, FR-007). La rotación llega en grados (FR-005).
La escala admite `0`, que activa el `Outline` de aviso (R-25).

### `CancelEdit` (marcador temporal)

Se añade al pulsar Escape en un campo. Mientras exista, el `ValueChange` final se descarta. Se
quita al procesar ese evento (R-16).

### `ResyncField` (marcador temporal)

Se añade cuando el campo pierde el foco. El sistema de sincronización vuelve a insertar el
`NumberInputValue` con el valor real del objeto y quita la marca (R-17).

### `ComponentCard`

| Campo | Tipo | Regla |
|-------|------|-------|
| `type_path` | `String` | Componente que representa; es la clave en `CollapsedComponents`. |

Tiene dos hijos marcados: `ComponentCardHeader`, clicable para plegar o desplegar, y
`ComponentCardBody`, que se oculta con `Display::None` cuando la tarjeta está plegada. Los textos
de valor llevan `ComponentFieldText { index }` para actualizarse sin reconstruir la tarjeta.

### `Spin` (escena de demostración)

Añade `#[derive(Reflect)]` y `#[reflect(Component)]` para que el Inspector lo muestre como
componente del usuario (FR-023, escenario 3.5).

## Relaciones

```text
Selection ──► InspectedComponents ──► ComponentCard* ──► ComponentCardBody ──► texto / TransformField×9
                                                                                   │ ValueChange<f32>
                                                                                   ▼
                                        EditSession ──(final, after≠before)──► EditorHistory.record(TransformChange)
                                                                                   ▲
                    Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z ──► HistoryCommand ─────────────┘ (undo/redo sobre World)
```
