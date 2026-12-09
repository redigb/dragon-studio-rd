# Quickstart: Inspector editable con deshacer/rehacer

## Requisitos

- Los mismos que la 001 (ver [quickstart de la 001](../001-editor-base/quickstart.md)).
- **Antes de empezar**: hacer la validación manual pendiente de la cámara (historia 4 de la 001) — hecha con el arnés el 2026-12-09.

## Ejecutar y comprobar

Todos los comandos se ejecutan dentro de `dragon/`:

```sh
cargo dev                                  # editor en modo desarrollo
cargo test                                 # pruebas de la lógica pura
cargo fmt --check
cargo clippy --workspace -- -D warnings
```

Pruebas automáticas que debe incluir la feature (sin ventana, con `World`/`App` mínimos):

- `parse_number`: acepta `1.5`, `1,5`, `-2`, `90°`; rechaza `abc`, `NaN`, `inf`, el texto vacío.
- `format_number`: dos decimales sin edición, precisión completa con edición, sin `-0.00`.
- `EditorHistory`:
  - `record` → `Undo` → `Redo` devuelve exactamente los valores;
  - un cambio nuevo vacía la pila de rehacer;
  - el límite de 100 descarta el más antiguo;
  - deshacer con la pila vacía no hace nada;
  - deshacer sobre una entidad borrada no entra en pánico.
- Sesión de edición: varios `ValueChange` no finales y uno final producen **un** solo registro;
  un final con el mismo valor no registra nada.
- `inspect_entity`:
  - un objeto con `Transform`, `Name` y `Spin` produce tarjetas legibles con `Transform` primero;
  - un componente sin `Reflect` aparece como no inspeccionable;
  - una lista de 1000 elementos se resume.

## Validación de las historias (manual, con `cargo dev`)

### Historia 1: editar el Transform

1. Seleccionar **Cubo**. Hacer clic en su posición X, escribir `5` y pulsar Enter. El Cubo se mueve
   a X = 5.
2. Repetir escribiendo `1,5`. Se acepta y queda X = 1.50.
3. Escribir `hola` y pulsar Enter. El campo vuelve a 1.50 y el Cubo no se mueve.
4. Escribir `9` y pulsar Escape. El campo vuelve a 1.50.
5. Arrastrar horizontalmente sobre la escala Y. El Cubo se estira mientras se arrastra.
6. Escribir `90` en la rotación Y. El Cubo queda girado 90°.
7. Seleccionar **Planeta** y cambiar su posición Y a `4`. Sube y sigue girando.
8. Poner la escala X de la **Torre** a `0`. Se acepta y el campo muestra el aviso de color.
9. Con un campo del Cubo en edición, hacer clic en **Torre** en la Jerarquía. El valor escrito se
   aplica al Cubo, no a la Torre.

### Historia 2: deshacer y rehacer

1. Mover el Cubo (X = 2), escalar la Torre (Y = 3) y volver a mover el Cubo (Z = -1).
2. Pulsar `Ctrl+Z` tres veces. Cada pulsación revierte un cambio en orden inverso, aunque el objeto
   no esté seleccionado.
3. Pulsar `Ctrl+Y` dos veces y `Ctrl+Shift+Z` una vez. Los tres cambios vuelven.
4. Arrastrar la posición X del Cubo durante unos segundos y pulsar `Ctrl+Z` una vez. Vuelve al
   valor de antes del arrastre.
5. Deshacer dos cambios y hacer uno nuevo. `Ctrl+Y` ya no rehace nada.
6. Con un campo en edición y texto escrito, pulsar `Ctrl+Z`. El texto vuelve al de inicio y el
   historial del editor no cambia.
7. Al arrancar el editor, pulsar `Ctrl+Z`. No pasa nada y no aparece ningún error en la consola.

### Historia 3: ver todos los componentes

1. Seleccionar **Planeta**. Aparecen tarjetas para `Transform` (editable, primera), `Spin`,
   `Mesh3d`, `MeshMaterial3d<StandardMaterial>`, `Name`, `Visibility`, `GlobalTransform`,
   `Children`… Cada una tiene sus valores.
2. El valor de `GlobalTransform` y el de la rotación del `Transform` cambian solos mientras el
   Planeta gira.
3. Plegar `Mesh3d`, seleccionar **Cubo** y volver al **Planeta**. `Mesh3d` sigue plegada (también
   en el Cubo).
4. Si algún componente no está registrado para reflexión, aparece con la nota "No inspeccionable".
5. Con el panel de poca altura, la rueda del ratón desplaza el Inspector.

## Métricas (principio III): anotar aquí al terminar

| Métrica | Meta | Resultado |
|---------|------|-----------|
| Recompilación incremental tras cambiar un texto de `inspector/mod.rs` | ≤ 3 s (máx. 10 s) | **7,2–7,7 s** (biblioteca 6,1 s + binario 1,9 s), 2026-10-17. Dentro del máximo, fuera de la meta: regresión respecto de la 001 (3,67 s) |
| Editor compilado → interfaz completa | ≤ 3 s | ✅ 1,50–2,46 s (arnés de la 003, 2026-12-09; una medición aislada de 3,11 s en el primer arranque del día) |
| FPS con Planeta seleccionado y todas las tarjetas desplegadas | ≥ 60 | ✅ 105–116 FPS (arnés, `metricas`, ventana de 1280×720, 2026-12-09) |
| SC-001: mover el Cubo a una posición exacta escribiendo | < 10 s | _pendiente_ (mide a una persona; el arnés lo marca «no automatizado») |

**Nota sobre la recompilación**: la biblioteca pasó de 3,67 s (001) a 6,1 s. El crate casi
duplicó su código, y `bsn!`, los observadores y la reflexión añaden instanciaciones genéricas.
Propuesta para una feature posterior (principio III): separar el Inspector y el historial en
crates propios (`dragon_inspector`, `dragon_history`), para que un cambio en un panel recompile
solo ese crate.

## Validación con el arnés (2026-12-09)

`cargo harness validar_002` (feature 003; constitución D-15): **26/26 ✔** (historias 1 y 2
completas, historia 3 pasos 1–4). La primera ejecución dio 20 ✔ / 6 ✘ por el defecto
**D-003-01** (el campo conservaba el foco del teclado tras Enter o tras arrastrar: el texto
inválido no volvía, faltaba el aviso de escala 0 y `Ctrl+Z`/`Ctrl+Y` no llegaban al historial).
Corregido en `inspector/transform_editor.rs`: al confirmar un valor (Enter o fin de arrastre) el
campo suelta el foco. Detalle en `specs/003-arnes-pruebas/quickstart.md`.

Después (2026-12-09): el paso 5 de la historia 3 encontró **D-003-02** (con la ventana baja, la
interfaz se salía de la ventana y el Inspector no se desplazaba), corregido en `shell.rs`.
`cargo harness todo`: 37 pasos · 36 ✔ · 0 ✘ · 1 no automatizado (SC-001). Pendiente: SC-001.
