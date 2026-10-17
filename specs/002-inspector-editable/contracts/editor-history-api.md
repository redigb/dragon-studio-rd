# Contract: historial del editor y cambios en la API de `dragon_editor`

Esta feature amplía la API pública definida en
[`specs/001-editor-base/contracts/editor-plugin-api.md`](../../001-editor-base/contracts/editor-plugin-api.md).
Todos los cambios son compatibles, salvo la sustitución de `InspectorField` por `TransformField`,
que se anota en el ROADMAP.

## Plugins nuevos o modificados

| Tipo | Contenido | Garantía |
|------|-----------|----------|
| `HistoryPlugin` (nuevo) | Recurso `EditorHistory`, mensaje `HistoryCommand`, sistema exclusivo de deshacer y rehacer, y atajos de teclado | Se añade a `DragonEditorPlugins` después de `SelectionPlugin`. Si se deshabilita, los atajos no hacen nada, y el Inspector sigue editando pero sin registrar cambios. |
| `InspectorPlugin` (ampliado) | Campos editables del Transform, tarjetas de componentes y desplazamiento | Registra `dragon_decimal` y `dragon_degrees` en el `UnitsRegistry` de feathers. Funciona sin `HistoryPlugin`. |
| `ThemePlugin` (ampliado) | Rellena los tokens de `UiTheme` que usan los widgets de feathers | Debe seguir antes que cualquier panel. |

## Punto de extensión: registrar cambios (FR-017)

```rust
/// Un cambio reversible del estado de la escena.
pub trait EditorChange: Send + Sync + 'static {
    /// Descripción legible ("Mover Cubo").
    fn label(&self) -> String;
    /// Deja el mundo como antes del cambio. Si el objetivo ya no existe, no hace nada.
    fn undo(&self, world: &mut World);
    /// Vuelve a aplicar el cambio. Si el objetivo ya no existe, no hace nada.
    fn redo(&self, world: &mut World);
}

#[derive(Resource, Default)]
pub struct EditorHistory { /* privado */ }

impl EditorHistory {
    /// Registra un cambio YA APLICADO. Vacía lo que se podía rehacer.
    pub fn record(&mut self, change: impl EditorChange);
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
    pub fn undo_label(&self) -> Option<String>;
    pub fn redo_label(&self) -> Option<String>;
}

/// Peticiones de deshacer y rehacer; las procesa el `HistoryPlugin`.
#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryCommand { Undo, Redo }

pub const HISTORY_LIMIT: usize = 100;
```

**Reglas para quien registre cambios** (gizmos, crear y borrar objetos, control remoto):

1. Aplicar el cambio primero y registrarlo después. `record` no ejecuta `redo`.
2. No registrar cambios sin efecto (FR-012).
3. Una interacción continua (arrastrar un gizmo) se registra como **un** cambio al terminar
   (FR-010).
4. `undo`/`redo` deben tolerar entidades inexistentes (FR-015) y no deben entrar en pánico.
5. Para pedir un deshacer o rehacer desde código (un menú "Editar" o un control remoto) se escribe
   un `HistoryCommand`; no se llama al historial directamente.

## Contrato de interacción del Inspector

| Entrada | Contexto | Resultado |
|---------|----------|-----------|
| Clic sin arrastre sobre un campo | Campo inactivo | Pasa a modo escritura, con el valor completo seleccionable. |
| Arrastre horizontal sobre un campo | Campo inactivo | El valor cambia en vivo. Al soltar se registra un único cambio. |
| `Enter` o clic fuera del campo | Escribiendo | Confirma. Si el texto es inválido, el campo vuelve al valor anterior. Si el valor es el mismo, no se registra nada. |
| `Escape` | Escribiendo | Cancela. El campo y el objeto quedan como al empezar la edición. |
| `Ctrl+Z` | Escribiendo | Restaura el texto con el que empezó la edición (deshacer de un nivel, R-21). No toca el historial. |
| `Ctrl+Z` | Ningún campo en edición | Deshace el último cambio del historial. |
| `Ctrl+Y` o `Ctrl+Shift+Z` | Ningún campo en edición | Rehace el último cambio deshecho. |
| Clic en el encabezado de una tarjeta | — | La pliega o despliega. El estado se recuerda por tipo de componente. |
| Rueda del ratón sobre el Inspector | El contenido no cabe | Desplaza el contenido. |

**Formato de números**:
- Se acepta `.` o `,` como separador decimal y el signo `-`.
- En la rotación se acepta un sufijo `°` opcional.
- Se rechazan `NaN`, `inf` y textos no numéricos.
- Sin edición, el valor se muestra con dos decimales; durante la edición, con precisión completa.

## Tipos públicos nuevos

`EditorChange`, `EditorHistory`, `HistoryCommand`, `HISTORY_LIMIT`, `TransformChange`,
`TransformField`, `ComponentView`, `FieldView`, `inspect_entity`, `parse_number`, `format_number`.
`Spin` pasa a implementar `Reflect`.
