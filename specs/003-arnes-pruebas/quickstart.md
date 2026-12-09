# Quickstart: Arnés de pruebas automáticas del editor (fase 1)

## Requisitos

- Los mismos que la 001 (ver [quickstart de la 001](../001-editor-base/quickstart.md)).
- Sesión de escritorio iniciada: el arnés abre una ventana real (no funciona por SSH ni en CI).
- La ventana no debe estar minimizada (las capturas no llegarían; el informe lo avisaría).

## Ejecutar

Todos los comandos se ejecutan dentro de `dragon/`:

```sh
cargo harness --list          # conjuntos y escenarios disponibles
cargo harness validar_001     # historia 4 de la 001 (cámara)
cargo harness validar_002     # historias 1–3 de la 002
cargo harness metricas        # arranque y FPS
cargo harness todo            # todo lo anterior
cargo harness 002_h2_deshacer --step-delay 300 --keep-open   # mirar un escenario en vivo
```

Resultados: `dragon/target/harness/ultimo/informe.txt` (y `informe.json`, capturas por escenario).
Detalles del comando, los códigos de salida y la API: [contracts/harness-api.md](contracts/harness-api.md).

## Validación de la feature

### Historia 1: validar una feature con un solo comando

1. `cargo harness validar_002` con el editor sin cambios. Se abre una ventana por escenario, los
   pasos corren solos y se cierran. El informe muestra todos los pasos ✔ y el comando termina con
   código 0 (`echo $?` / `$LASTEXITCODE`).
2. Romper `parse_number` a propósito para que rechace la coma (`dragon_editor/src/inspector/number_format.rs`).
   `cargo harness validar_002`: falla el paso `H1.2` con "esperado: X = 1.50 / obtenido: …", el
   resto de escenarios sigue ejecutándose y el código de salida es 1. Revertir el cambio.
3. `cargo harness no_existe`: imprime la lista, código 2, no se abre ninguna ventana.
4. Durante una ejecución, mover el ratón por encima de la ventana del arnés y hacer clic en ella:
   el resultado no cambia (la ventana deja pasar el ratón).

### Historia 2: evidencia

1. Tras `cargo harness validar_002`, abrir `target/harness/ultimo/002_h1_transform/H1.8.png`: se
   ve el editor con la Torre seleccionada y el campo de escala X con el aviso de color.
2. En la ejecución del paso 2 de la historia 1, existe la captura del paso fallido `H1.2.png`.
3. Dos ejecuciones seguidas generan dos carpetas con fecha distinta.

### Historia 3: métricas

1. `cargo harness metricas`: el informe muestra "Arranque hasta la interfaz completa" en segundos y
   "FPS medios" con su meta y su veredicto ✔/⚠/✘.

### Historia 4: cámara

1. `cargo harness validar_001`: pasan los pasos de orbitar, desplazar, acercar y "sobre los paneles
   la cámara no cambia". La captura del final muestra la vista girada.

### Historia 5: escenario nuevo

1. Añadir un escenario de 5 pasos (por ejemplo: seleccionar Planeta, plegar `Name`, comprobar que
   está plegada, desplegarla, comprobar). Registrarlo y ejecutarlo con `cargo harness <id>`.
   Anotar el tiempo que llevó escribirlo (SC-005, < 15 min).

## Criterios de éxito (anotar aquí al terminar)

| Criterio | Meta | Resultado |
|---|---|---|
| SC-001: pasos de 001 (H4) y 002 (H1–H3) automatizados | ≤ 2 "no automatizado" | _pendiente_ |
| SC-002: `cargo harness todo` con el editor compilado | < 2 min | _pendiente_ |
| SC-003: 5 ejecuciones seguidas de `todo` | mismo resultado las 5 | _pendiente_ |
| SC-004: 3 defectos introducidos (uno por historia de la 002) | 3 detectados | _pendiente_ |
| SC-005: escenario nuevo de 5 pasos | < 15 min | _pendiente_ |
| SC-006: la IA valida la 002 solo con informe y capturas | sí | _pendiente_ |
| SC-007: recompilación del editor tras cambiar un texto de `inspector/mod.rs` | igual que antes (~4,7 s) | _pendiente_ (línea base: 4,71 / 4,79 s, 2026-12-08) |

## Resultado de la validación de la 001 y la 002

Al terminar, el informe de `cargo harness todo` cierra las tareas pendientes:
T026 de la 001 (cámara), T001, T030 y T033 de la 002 (historias y métricas). Copiar aquí la línea
de resumen y la fecha, y actualizar los `quickstart.md` de la 001 y la 002 con las métricas.

## Defectos del editor encontrados por el arnés

### D-003-01 · Tras confirmar un campo, el campo conserva el foco del teclado (feature 002)

**Encontrado**: 2026-12-09, primera ejecución de `cargo harness validar_002` (20 ✔ / 6 ✘).

**Síntoma** (capturas `002_h1_transform/H1.3.png`, `H1.8.png`, `002_h2_deshacer/H2.2c.png`):
después de escribir un valor y pulsar Enter, el campo sigue en modo edición (con las flechas
`‹ ›`). Mientras tanto:

- un texto inválido (`hola`) sigue visible en vez de volver a 1,50 (H1.3);
- la escala 0 no muestra el aviso de color (H1.8);
- `Ctrl+Z`, `Ctrl+Y` y `Ctrl+Shift+Z` no actúan sobre el historial (H2.2a/b/c); hay que hacer clic
  en otro sitio primero;
- tras arrastrar un campo, `Ctrl+Z` tampoco deshace el arrastre (H2.4; probablemente la misma
  causa: el arrastre empieza con una pulsación que da el foco al campo).

**Causa** (leída en el código): `number_input_on_enter_key` de feathers sale del modo edición
pero no quita el foco; `sync_fields` no actualiza el campo enfocado
(`dragon_editor/src/inspector/transform_editor.rs`), y `read_shortcuts` ignora los atajos si el
foco está en un `EditableText` (`dragon_editor/src/history.rs`).

**Nota**: H2.3 (rehacer) sale ✔ en esa ejecución, pero no prueba nada mientras exista D-003-01,
porque los cambios nunca llegaron a deshacerse.

**Estado**: ✅ corregido el 2026-12-09 por decisión de RD, como arreglo de la 002: al confirmar un
valor (Enter o fin de un arrastre) el campo suelta el foco (`FieldFocus::release` en
`dragon_editor/src/inspector/transform_editor.rs`). `cargo harness validar_002`: 26/26 ✔ en
tres ejecuciones seguidas.

### Observación: escala Z de la Torre muestra «1» en lugar de «1.00»

En las capturas `H1.8.png` (antes y después de la corrección), el campo de escala Z de la Torre
muestra `1` mientras Y muestra `1.00`. Es solo de presentación; sin investigar.

### Observación: cierre del proceso con 0xC0000005

En la primera ejecución, el proceso de `002_h1_transform` terminó con el código -1073741819
(violación de acceso) **después** de completar y guardar todos sus pasos. No se reprodujo en
tres ejecuciones seguidas ni en las siguientes. Se vigila con SC-003 (5 ejecuciones seguidas).
