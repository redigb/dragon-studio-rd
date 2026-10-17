# Research: Inspector editable con deshacer/rehacer

Fase 0 del plan. Cada decisión se verificó contra el código de Bevy v0.20.0 de este repositorio
(rutas indicadas) y contra la constitución v1.0.0. Las decisiones de la 001 (R-01 … R-12 de
`specs/001-editor-base/research.md`) siguen vigentes; aquí se numeran desde R-13.

## R-13 · Widget de los campos numéricos

- **Decision**: cada uno de los nueve campos del Transform es un `FeathersNumberInput`
  (`crates/bevy_feathers/src/controls/number_input.rs`) con `NumberInputValue::F32`, un *sigil*
  del color del eje y la etiqueta `X`/`Y`/`Z`. Se crea desde Rust con
  `commands.spawn_scene(bsn! { @FeathersNumberInput { … } … })` y se cuelga de su fila con
  `ChildOf`.
- **Rationale**: el widget ya resuelve dos de los tres modos de FR-001…FR-003. Al arrastrar emite
  `ValueChange<f32>` con `is_final = false` durante el arrastre y `true` al soltar. Con un clic sin
  arrastre pasa a modo escritura, y confirma con Enter o al perder el foco. Es el widget con el que
  Bevy construye su propio inspector (principio II). El ejemplo `examples/ui/widgets/feathers_number_input.rs`
  muestra el patrón de sincronización en ambos sentidos: el widget emite `ValueChange` y la app
  inserta un `NumberInputValue` nuevo cuando cambia el valor real.
- **Alternatives considered**: un campo propio sobre `EditableText` de `bevy_ui_widgets` (habría que
  reimplementar el arrastre, el umbral clic/arrastre y el cursor; es lo que feathers ya hace bien);
  `FeathersSlider` (necesita un rango, y una posición no lo tiene).

## R-14 · Colores de los widgets de feathers

- **Decision**: `ThemePlugin` sobrescribe en el recurso `UiTheme` de feathers los tokens que usan
  los campos (fondo y texto del campo, fondo de la etiqueta, colores de eje X/Y/Z, anillo de foco).
  Los valores salen de las constantes de `theme.rs`. Los colores nuevos de la feature
  (`WARNING`, fondo y borde de tarjeta) también se definen ahí.
- **Rationale**: el principio VI pide un único módulo de tema "apoyado en el sistema de temas de
  `bevy_feathers`". Los widgets de feathers leen sus colores de `UiTheme` mediante `ThemeToken`.
  Rellenar esos tokens desde `theme.rs` mantiene una sola fuente y hace que el Inspector se vea
  igual que los paneles de la 001.
- **Alternatives considered**: dejar el tema oscuro por defecto de feathers (los campos quedarían
  con otros grises y otro azul que el resto del editor).

## R-15 · Separador decimal y valores no finitos

- **Decision**: dos formatos de unidades propios, registrados en el `UnitsRegistry` de feathers:
  - `dragon_decimal` para posición y escala;
  - `dragon_degrees` para rotación, con el valor en grados y el sufijo `°`.

  Al interpretar el texto, los dos aceptan `,` o `.` como separador decimal, quitan un `°` final y
  rechazan `NaN` e infinito. Al mostrar usan dos decimales cuando el campo no está en edición, como
  en la 001, y la precisión completa de `f32` (`{}`) cuando sí lo está. La lógica son dos funciones
  puras, `parse_number` y `format_number`, con pruebas unitarias.
- **Rationale**: feathers interpreta el texto con `UnitsFormat::parse`
  (`number_input.rs`, `emit_value_change`), así que este es el punto de extensión previsto. Hay dos
  problemas que hacen imprescindible un formato propio:
  - `"1,5".parse::<f32>()` falla, lo que incumple FR-007.
  - `"NaN".parse::<f32>()` e `"inf".parse::<f32>()` tienen éxito, lo que incumple FR-004.

  Mostrar la precisión completa durante la edición hace que el ciclo texto → número → texto sea
  exacto, y así confirmar sin cambios no crea un cambio fantasma (FR-012).
- **Alternatives considered**: el `AngleDegrees` de feathers (su valor canónico está en radianes;
  aquí el valor que se edita ya está en grados, y además no acepta la coma); normalizar el texto
  en un observador antes de que feathers lo lea (no hay un punto de enganche anterior a `parse`).

## R-16 · Cancelar con Escape

- **Decision**: un observador en la raíz del campo escucha `FocusedInput<KeyboardInput>` con
  `Key::Escape`. Cuando llega, marca el campo con `CancelEdit` y vuelve a insertar el
  `NumberInputValue` con el valor del objeto, lo que restaura el texto. El `ValueChange` final que
  feathers emite al perder el foco se descarta mientras el campo tenga `CancelEdit`, y la marca se
  quita en ese mismo momento.
- **Rationale**: en Bevy 0.20, Escape dentro de un campo de texto quita el foco y deja que el evento
  siga subiendo (`bevy_ui_widgets/src/text_input.rs`, rama `Key::Escape`, `should_propagate = true`).
  Al perder el foco, feathers **confirma** el texto (`number_input_on_focus_lost`), así que sin este
  observador Escape confirmaría en vez de cancelar (incumple FR-003).
- **Alternatives considered**: comparar el valor final con el de inicio de la edición y descartarlo
  si son iguales (no basta: el usuario pudo escribir otro número antes de pulsar Escape).
- **Riesgo a verificar al implementar**: si el `ValueChange` final llega antes que el `Escape`, el
  respaldo es que, al recibir `CancelEdit`, el campo restaura `EditSession.before` y no deja
  registro en el historial.

## R-17 · Entrada inválida

- **Decision**: si el texto no se puede interpretar, feathers no emite nada (`emit_value_change`
  hace `warn!` y sale), y el texto inválido se quedaría en el campo. Por eso, cuando el campo pierde
  el foco, se marca con `ResyncField`, y un sistema de `Update` le vuelve a insertar el valor actual
  del objeto. Así el campo vuelve al valor anterior (escenario 1.3).
- **Rationale**: el valor del objeto es la fuente de verdad. Resincronizar al perder el foco cubre
  la entrada inválida, la cancelación y los redondeos sin casos especiales.
- **Nota**: el `warn!` de feathers ("number input parsing failed") aparecerá en la consola con cada
  entrada inválida. Es aceptable; no se modifica Bevy (principio I).

## R-18 · Rotación en grados

- **Decision**: se mantiene la convención de la 001: ángulos de Euler en orden `YXZ`, mostrados como
  (X, Y, Z) en grados (`rotation_degrees`). Para editar un eje se calculan los Euler actuales, se
  reemplaza ese eje y se reconstruye el cuaternión con `Quat::from_euler(EulerRot::YXZ, y, x, z)`.
- **Rationale**: cumple FR-005 y el escenario 1.5, y es coherente con lo que ya muestra el Inspector.
- **Limitación conocida**: cerca de X = ±90° (bloqueo de cardán) los otros dos ángulos pueden saltar
  de valor aunque la orientación sea la misma. Es el comportamiento estándar en Unity y Godot y no
  afecta al deshacer: el historial guarda el `Transform` completo, no los ángulos (R-20).

## R-19 · Sesión de edición: un arrastre es un solo cambio

- **Decision**: un recurso `EditSession` guarda la entidad, el campo y el `Transform` de antes. La
  sesión empieza con el primer `ValueChange` de un campo (sea de arrastre o final) o al ganar el
  foco, y fija la entidad en ese momento.
  - Los `ValueChange` con `is_final = false` se aplican al objeto en vivo, sin tocar el historial.
  - El `ValueChange` final aplica el valor, compara el `Transform` de antes con el de después y,
    solo si son distintos, registra **un** `TransformChange` (FR-010, FR-012). Después cierra la
    sesión.
- **Rationale**: cumple el escenario 2.3 y SC-003. Fijar la entidad al empezar resuelve el caso
  borde "cambio de selección durante una edición": la confirmación se aplica al objeto original
  aunque el Inspector ya muestre otro.
- **Complemento**: cuando cambia la `Selection`, el Inspector quita el foco (`InputFocus::clear`).
  Así el campo en edición se confirma de inmediato sobre el objeto original y no queda un cursor
  activo en un campo que ahora muestra otro objeto.
- **Alternatives considered**: fusionar cambios consecutivos del mismo campo en el historial
  ("merge" por tiempo, como hacen algunos editores; es más frágil y depende de umbrales de tiempo).

## R-20 · Diseño del historial

- **Decision**: un recurso `EditorHistory` con dos pilas de `Box<dyn EditorChange>`: deshacer
  (`VecDeque`, con un límite de `HISTORY_LIMIT = 100`) y rehacer (`Vec`). El trait
  `EditorChange: Send + Sync + 'static` define tres métodos: `label()`, `undo(&self, &mut World)` y
  `redo(&self, &mut World)`.
  - `EditorHistory::record(change)` registra un cambio **ya aplicado**, vacía la pila de rehacer
    (FR-011) y descarta el más antiguo al superar el límite (FR-013).
  - Deshacer y rehacer se piden con el mensaje `HistoryCommand::{Undo, Redo}`. Los procesa un
    sistema exclusivo, que saca el cambio de la pila, lo ejecuta sobre el `World` y lo pasa a la
    otra pila.
  - Un cambio cuyo objeto ya no existe no hace nada y no falla (FR-015). Se usa
    `world.get_entity_mut(e)`.
  - El primer cambio concreto es `TransformChange { entity, before, after, label }`, que guarda el
    `Transform` completo. Restaurar el `Transform` entero es exacto (SC-002) y no depende de los
    Euler.
- **Rationale**: es el patrón *command* clásico. Que el trait reciba `&mut World` permite que
  futuras herramientas (gizmos, crear y borrar objetos, control remoto P-01) registren cambios de
  cualquier tipo sin tocar el historial (FR-017). El historial vive solo en memoria (FR-016).
- **Alternatives considered**:
  - Instantáneas completas de la escena por cada cambio (memoria y tiempo desproporcionados).
  - Un historial basado en `Reflect`, del tipo "componente, campo, valor de antes, valor de
    después" (encaja con la 002b, pero no sirve para crear o borrar objetos; podrá ser un
    `EditorChange` más).
  - Un crate de terceros de undo (principio I: no hay ninguno en Bevy, y el diseño es pequeño).

## R-21 · Atajos de teclado

- **Decision**: un sistema en `Update` lee `ButtonInput<KeyCode>`. Con `Ctrl` (izquierdo o derecho)
  pulsado:
  - `Z` sin `Shift` → `Undo`;
  - `Y`, o `Z` con `Shift` → `Redo` (FR-009).

  Si `InputFocus` apunta a una entidad con `EditableText`, el sistema no hace nada (FR-014).
- **Dentro de un campo**: el `EditableText` de Bevy 0.20 **no implementa deshacer**
  (`crates/bevy_text/src/editing.rs`, sección "planned but currently not implemented: Undo/redo").
  Para cumplir el escenario 2.6, el observador de teclado del campo trata `Ctrl+Z` como "volver al
  texto con el que empezó la edición": restaura el valor de `EditSession.before` sin confirmar.
  Es un deshacer de un solo nivel. `Ctrl+Y` dentro del campo no hace nada.
- **Rationale**: es lo más cercano a la spec que permite el widget sin modificar Bevy.
- **Nota**: `KeyCode` es la tecla física. En teclados AZERTY, `Ctrl+Z` está en otra posición; se
  acepta por ahora (el teclado de referencia es QWERTY en español).

## R-22 · Leer todos los componentes con `Reflect`

- **Decision**: una función pura, `inspect_entity(world: &World, entity) -> Vec<ComponentView>`,
  recorre `world.inspect_entity(entity)` (`crates/bevy_ecs/src/world/mod.rs`) para obtener el
  `ComponentInfo` de cada componente.
  - Busca el `type_id` en `AppTypeRegistry`. Si el tipo tiene `ReflectComponent`, obtiene
    `&dyn Reflect` y lo convierte en una lista de `FieldView { depth, label, value }` recorriendo
    `ReflectRef` (`Struct`, `TupleStruct`, `Tuple`, `List`, `Array`, `Map`, `Set`, `Enum`,
    `Opaque`).
  - Límites: profundidad máxima de 3 niveles. Las listas, mapas y conjuntos de más de 8 elementos
    se resumen como `[N elementos]`. Los valores `Opaque` se muestran con su `Debug`.
  - Un componente sin `ReflectComponent` produce `ComponentView { inspectable: false, .. }`, que se
    muestra con la nota "No inspeccionable" (FR-022).
  - Nombre visible: `ShortName` del tipo (`bevy::utils::ShortName`), por ejemplo `Transform`,
    `Mesh3d` o `MeshMaterial3d<StandardMaterial>`.
  - Orden de las tarjetas: `Transform` primero (es la tarjeta editable) y después el resto por
    nombre, para que no bailen entre cuadros.
- **Ejecución**: un sistema que recibe `&World` produce el `Vec<ComponentView>` del objeto
  seleccionado en un recurso `InspectedComponents`. Otro sistema normal compara ese resultado con
  la UI y la actualiza. Separar la lectura de la UI permite probar la lectura sin ventana.
- **Componentes del usuario**: con la feature `reflect_auto_register`, que Bevy activa por defecto,
  un `#[derive(Component, Reflect)] #[reflect(Component)]` basta para que aparezca (FR-023). `Spin`
  de la escena de demostración pasa a derivar `Reflect`, y es la prueba de la historia 3,
  escenario 5.
- **Hallazgo al implementar (2026-10-17)**: `ComponentInfo::name()` devuelve
  `"<Enable the debug feature to see the name>"` si Bevy se compila sin su feature `debug`. Por
  eso:
  - la ruta del tipo se toma del registro de reflexión (`TypeRegistration::type_info().type_path()`),
    que no depende de esa feature;
  - `dragon_editor` activa `bevy/debug`, para que también los componentes no reflejados muestren
    su nombre. Solo el editor la activa; los crates de runtime futuros no la necesitan.

  Legibilidad de los valores:
  - Si al expandir un valor aparecen campos cuyo tipo no registra `Debug` (Bevy los imprime como
    `Reflect(ruta)`), y el `Debug` propio del valor es legible, se muestra ese en una sola fila.
  - Los que quedan sin `Debug` se muestran por su nombre corto, por ejemplo `<Arc<StrongHandle>>`.
  - **Única excepción por tipo**: `Name` se muestra como su texto, porque su `Debug` expone el
    hash interno y es la etiqueta de todos los objetos. Queda justificada aquí, como pide el
    principio VII.

  Además, `Transform` añade sus componentes requeridos (`GlobalTransform`,
  `TransformTreeChanged`), que también aparecen como tarjetas.
- **Alternatives considered**: código específico por componente (prohibido por el principio VII);
  serializar a RON y mostrar el texto (no deja preparada la edición por campo de la 002b).

## R-23 · UI de las tarjetas

- **Decision**: se reutiliza el patrón de "firma" de la Jerarquía (R-07 de la 001):
  - las tarjetas se reconstruyen solo si cambia la entidad seleccionada o la lista de tipos de
    componente;
  - los textos de valor se actualizan cada cuadro solo si cambió su cadena (FR-021).

  Cada tarjeta tiene:
  - un encabezado clicable (`PointerClick`) con un chevron (`bevy_feathers::display::icon`,
    `icons::CHEVRON_DOWN`/`CHEVRON_RIGHT`) y el nombre;
  - un cuerpo con las filas `etiqueta: valor`, con la etiqueta indentada según `depth`.

  El estado plegado se guarda en el recurso `CollapsedComponents(HashSet<String>)`, cuya clave es
  la ruta completa del tipo (FR-020).
- **Tarjeta del Transform**: es la misma tarjeta plegable, pero su cuerpo son las tres filas de
  campos de R-13 en lugar de texto.
- **Rationale**: es un patrón ya probado en la 001, y no reconstruir cada cuadro evita parpadeos y
  mantiene los 60 FPS (SC-006).

## R-24 · Desplazamiento del Inspector

- **Decision**: el cuerpo del Inspector pasa a ser un nodo con `ScrollArea` y
  `Overflow::scroll_y()`, como la lista de la Jerarquía (FR-024).

## R-25 · Aviso de escala 0

- **Decision**: cuando el valor de un campo de escala es exactamente `0`, se le añade un `Outline`
  de `bevy_ui` de 1 px con el color `theme::WARNING`, y se quita cuando deja de serlo.
- **Rationale**: es un indicador visual que no compite con el *sigil* del eje (borde izquierdo), que
  ya usa feathers.

## R-26 · Organización del código

- **Decision**: se sigue con un solo crate (`dragon_editor`). El crecimiento se reparte en módulos
  pequeños:
  - `history.rs`: `EditorHistory`, `EditorChange`, `HistoryCommand`, `HistoryPlugin` y los atajos.
  - `inspector/mod.rs`: panel, desplazamiento, cambio de selección y `InspectorPlugin`.
  - `inspector/number_format.rs`: `parse_number`, `format_number` y los dos `UnitsFormat`.
  - `inspector/transform_editor.rs`: campos, `EditSession`, `TransformChange`, Escape y la
    resincronización.
  - `inspector/components.rs`: `inspect_entity`, `ComponentView` y las tarjetas.
- **Rationale**: el principio III pide crates pequeños para recompilar poco. Separar `history` en
  otro crate hoy no ahorra tiempo de compilación, porque el binario depende de todo. Se reevaluará
  en la feature 003, cuando aparezca `dragon_runtime`. La recompilación se mide igual que en la 001
  (SC-007).
