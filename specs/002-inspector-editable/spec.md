# Feature Specification: Inspector editable con deshacer/rehacer

**Feature Branch**: `002-inspector-editable` (se trabaja directamente en `main`, decisión D-05)

**Created**: 2026-10-14

**Status**: Implementada; historias 1 y 2 validadas con el arnés de la 003 (2026-12-09, tras corregir
el defecto D-003-01); historia 3 validada salvo el paso 5; faltan los FPS (ver `quickstart.md`)

**Input**: User description: "Feature 002 del ROADMAP: convertir el Inspector de solo lectura en
editable, con deshacer/rehacer. Alcance acordado (opción C): editar el Transform, deshacer/rehacer
y ver todos los componentes del objeto. La edición genérica de cualquier componente y renombrar
objetos quedan para una feature posterior."

## Decisiones de alcance

Tomadas a partir de las recomendaciones presentadas a RD el 2026-10-14. RD aprobó redactar la spec
con ellas; pueden revisarse con `/speckit-clarify` antes del plan.

| # | Pregunta | Decisión | Motivo |
|---|----------|----------|--------|
| A-1 | Alcance de la feature | Historias 1–3: editar el Transform, deshacer/rehacer, ver todos los componentes | La edición genérica de cualquier componente tiene muchos casos especiales y merece su propia spec |
| A-2 | Unidad de la rotación | Grados | Es lo que usan Unity y Godot y lo que ya muestra el Inspector desde la 001 |
| A-3 | ¿El historial sobrevive al cerrar el editor? | No | Comportamiento habitual en editores; guardar historial depende de tener escenas (feature 003) |
| A-4 | Atajos de rehacer | `Ctrl+Y` y `Ctrl+Shift+Z` (los dos) | Cubre la costumbre de Windows y la de Blender/Mac sin obligar a elegir |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Editar el Transform desde el Inspector (Priority: P1)

Un diseñador selecciona un objeto y cambia su posición, rotación o escala desde el Inspector, ya
sea escribiendo un número o arrastrando sobre el campo. El objeto cambia en la Escena al instante.

**Why this priority**: es el primer paso de un editor real. Sin esto, el editor solo sirve para
mirar.

**Independent Test**: seleccionar el Cubo, escribir `5` en su posición X y confirmar que el Cubo se
mueve; arrastrar sobre su escala Y y ver que se estira en tiempo real.

**Acceptance Scenarios**:

1. **Given** un objeto seleccionado, **When** se hace clic en un campo del Transform, se escribe un
   número válido y se confirma (Enter o clic fuera del campo), **Then** el objeto adopta ese valor
   y la Escena lo muestra en el mismo cuadro.
2. **Given** un campo en edición, **When** se pulsa Escape, **Then** la edición se cancela y el
   campo vuelve al valor que tenía.
3. **Given** un campo en edición, **When** se escribe un texto que no es un número y se confirma,
   **Then** el valor se rechaza, el campo vuelve al valor anterior y el objeto no cambia.
4. **Given** un objeto seleccionado, **When** se arrastra horizontalmente sobre un campo numérico,
   **Then** el valor cambia de forma continua según la distancia arrastrada y el objeto se
   actualiza mientras dura el arrastre.
5. **Given** un campo de rotación, **When** se escribe `90` en Y, **Then** el objeto queda girado 90
   grados sobre el eje Y.
6. **Given** un objeto que se mueve solo (el Planeta), **When** se edita uno de sus valores, **Then**
   el cambio se aplica y el movimiento automático continúa a partir del nuevo valor.

---

### User Story 2 - Deshacer y rehacer cambios (Priority: P2)

Una persona se equivoca al editar y pulsa `Ctrl+Z` para volver atrás, o rehace lo deshecho con
`Ctrl+Y` o `Ctrl+Shift+Z`.

**Why this priority**: editar sin poder deshacer da miedo y hace perder trabajo. Además, el
historial es la base de todas las herramientas de edición futuras (gizmos, crear y borrar objetos,
control por IA).

**Independent Test**: hacer tres cambios distintos sobre dos objetos, deshacer los tres en orden
inverso comprobando cada valor y rehacerlos todos.

**Acceptance Scenarios**:

1. **Given** un cambio hecho desde el Inspector, **When** se pulsa `Ctrl+Z`, **Then** el objeto
   vuelve exactamente al valor anterior.
2. **Given** un cambio deshecho, **When** se pulsa `Ctrl+Y` o `Ctrl+Shift+Z`, **Then** el cambio se
   vuelve a aplicar.
3. **Given** un arrastre de varios segundos sobre un campo, **When** se pulsa `Ctrl+Z` una vez,
   **Then** se deshace el arrastre completo, no un fragmento.
4. **Given** varios cambios deshechos, **When** se hace un cambio nuevo, **Then** los cambios
   deshechos ya no se pueden rehacer.
5. **Given** un historial vacío, **When** se pulsa `Ctrl+Z`, **Then** no pasa nada y no hay error.
6. **Given** un campo de texto en edición, **When** se pulsa `Ctrl+Z`, **Then** el campo vuelve
   al texto con el que empezó la edición (un nivel; Bevy 0.20 no tiene deshacer de texto, ver
   research R-21) y el historial del editor no cambia.
7. **Given** un cambio sobre un objeto que no está seleccionado, **When** se deshace, **Then** el
   cambio se revierte igualmente sobre ese objeto.

---

### User Story 3 - Ver todos los componentes del objeto (Priority: P3)

Un programador o diseñador selecciona un objeto y ve en el Inspector la lista completa de sus
componentes, cada uno en una tarjeta plegable con sus campos y valores, incluidos los componentes
propios del juego del usuario.

**Why this priority**: entender qué compone un objeto sin leer código es la otra mitad de "editor
visual". Prepara la feature de edición genérica.

**Independent Test**: seleccionar el Planeta y comprobar que aparecen tarjetas para todos sus
componentes registrados (transformación, malla, material, rotación automática…) con sus valores;
plegar y desplegar una.

**Acceptance Scenarios**:

1. **Given** un objeto seleccionado, **When** se mira el Inspector, **Then** aparece una tarjeta por
   cada componente inspeccionable, con su nombre legible y sus campos con valores.
2. **Given** las tarjetas visibles, **When** se hace clic en el encabezado de una, **Then** se pliega
   o despliega, y ese estado se conserva al cambiar de objeto y volver.
3. **Given** un componente cuyos valores cambian solos, **When** pasa el tiempo, **Then** los valores
   de su tarjeta se actualizan.
4. **Given** un componente que no puede inspeccionarse, **When** se mira el Inspector, **Then**
   aparece con su nombre y la nota "No inspeccionable", sin ocultar que existe.
5. **Given** un componente propio del juego del usuario registrado para inspección, **When** se
   selecciona un objeto que lo tiene, **Then** aparece su tarjeta como la de cualquier componente
   de Bevy.
6. **Given** muchas tarjetas, **When** no caben en el panel, **Then** el Inspector permite
   desplazarse.

### Edge Cases

- **Objeto eliminado con historial pendiente:** si un cambio del historial afecta a un objeto que ya
  no existe, deshacerlo o rehacerlo lo omite sin error y continúa con el siguiente.
- **Cambio de selección durante una edición:** si se selecciona otro objeto con un campo en edición,
  la edición en curso se confirma sobre el objeto original.
- **Valores extremos:** se aceptan números negativos y decimales. La escala `0` se permite
  (estándar en motores), pero se avisa con un indicador visual en el campo.
- **Notación decimal:** se aceptan tanto el punto (`1.5`) como la coma (`1,5`) como separador
  decimal.
- **Valores no finitos:** `NaN` o infinito se rechazan como entrada inválida.
- **Cambio sin efecto:** confirmar el mismo valor que ya tenía no crea una entrada en el historial.
- **Historial largo:** el historial guarda como mínimo los últimos 100 cambios; al superarse, se
  descartan los más antiguos.
- **Componentes muy grandes:** listas o estructuras con muchos elementos se muestran resumidas
  (con su cantidad de elementos) y no bloquean el editor.

## Requirements *(mandatory)*

### Functional Requirements

**Edición del Transform (historia 1)**

- **FR-001**: Los nueve campos del Transform (posición, rotación y escala en X, Y, Z) MUST poder
  editarse escribiendo un valor.
- **FR-002**: Los campos numéricos MUST poder modificarse arrastrando horizontalmente sobre ellos.
- **FR-003**: Una edición escrita MUST confirmarse con Enter o al salir del campo, y cancelarse con
  Escape.
- **FR-004**: Una entrada no numérica o no finita MUST rechazarse sin modificar el objeto.
- **FR-005**: La rotación MUST editarse en grados (A-2).
- **FR-006**: El objeto MUST reflejar el cambio en la Escena en el mismo cuadro en que se aplica.
- **FR-007**: El punto y la coma MUST aceptarse como separador decimal.

**Historial (historia 2)**

- **FR-008**: Todo cambio hecho desde el Inspector MUST registrarse en un historial único del editor.
- **FR-009**: `Ctrl+Z` MUST deshacer el último cambio; `Ctrl+Y` y `Ctrl+Shift+Z` MUST rehacerlo (A-4).
- **FR-010**: Un arrastre continuo MUST registrarse como un único cambio.
- **FR-011**: Hacer un cambio nuevo MUST descartar los cambios que podían rehacerse.
- **FR-012**: Un cambio que no altera el valor MUST NOT registrarse.
- **FR-013**: El historial MUST conservar al menos 100 cambios y descartar los más antiguos al
  superarlos.
- **FR-014**: Mientras un campo de texto está en edición, los atajos de deshacer y rehacer MUST
  NOT actuar sobre el historial del editor; `Ctrl+Z` MUST devolver el campo al texto con el que
  empezó la edición (deshacer de un nivel, aceptado por RD el 2026-10-17).
- **FR-015**: Deshacer o rehacer un cambio sobre un objeto inexistente MUST omitirse sin error.
- **FR-016**: El historial MUST NOT persistir al cerrar el editor (A-3).
- **FR-017**: El historial MUST estar diseñado para que futuras herramientas (gizmos, crear y borrar
  objetos, control remoto) registren sus cambios en él sin modificarlo.

**Componentes (historia 3)**

- **FR-018**: El Inspector MUST mostrar una tarjeta por cada componente del objeto seleccionado.
- **FR-019**: Cada tarjeta MUST mostrar el nombre legible del componente y sus campos con valores.
- **FR-020**: Las tarjetas MUST poder plegarse y desplegarse, y el estado plegado MUST recordarse por
  tipo de componente mientras el editor esté abierto.
- **FR-021**: Los valores de las tarjetas MUST actualizarse cuando cambien.
- **FR-022**: Los componentes que no puedan inspeccionarse MUST listarse con la nota
  "No inspeccionable".
- **FR-023**: El Inspector MUST funcionar con componentes definidos por el juego del usuario sin
  código específico por componente (principio VII).
- **FR-024**: El Inspector MUST permitir desplazarse cuando su contenido no quepa.
- **FR-025**: En esta feature solo el Transform es editable; los demás componentes son de solo
  lectura (A-1).

**Generales**

- **FR-026**: Todos los colores, tamaños y tipografías nuevos MUST venir del módulo de tema
  (principio VI).
- **FR-027**: El editor MUST seguir cumpliendo las metas de velocidad del principio III.

### Key Entities

- **Cambio**: una modificación reversible del estado de la escena. Sabe a qué objeto afecta, qué
  valor tenía antes y qué valor tiene después, y tiene una descripción legible (por ejemplo,
  "Mover Cubo").
- **Historial**: secuencia ordenada de cambios con una posición actual; distingue entre lo que se
  puede deshacer y lo que se puede rehacer.
- **Campo editable**: valor del Inspector asociado a un objeto, un componente y una propiedad, con
  estado de edición (inactivo, escribiendo, arrastrando).
- **Tarjeta de componente**: representación de un componente en el Inspector, con estado plegado o
  desplegado.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Una persona que ya usó la 001 mueve un objeto a una posición exacta escribiendo en el
  Inspector en menos de 10 segundos.
- **SC-002**: El 100 % de los cambios hechos desde el Inspector puede deshacerse y rehacerse,
  devolviendo exactamente el valor anterior.
- **SC-003**: Un arrastre de cualquier duración se deshace con una sola pulsación de `Ctrl+Z`.
- **SC-004**: El objeto refleja el valor editado en el mismo cuadro, sin retraso perceptible.
- **SC-005**: El Inspector muestra el 100 % de los componentes del objeto seleccionado (cada uno
  como tarjeta o como "No inspeccionable").
- **SC-006**: Con la escena de demostración y el Inspector mostrando todos los componentes, el
  editor mantiene ≥ 60 FPS.
- **SC-007**: La recompilación incremental del editor sigue dentro del máximo del principio III
  (≤ 10 s).

## Assumptions

- Parte de la feature 001 implementada: selección, Inspector de solo lectura y escena de
  demostración.
- Un componente es "inspeccionable" si está registrado en el sistema de reflexión de Bevy; los
  componentes de Bevy ya lo están y el usuario registra los suyos.
- No hay escenas guardadas todavía (feature 003): los cambios viven solo mientras el editor está
  abierto.
- Editar componentes distintos del Transform, renombrar objetos, editar varios objetos a la vez y
  el historial de crear/borrar objetos quedan fuera de esta feature.
- El movimiento automático de la escena de demostración (el giro del Planeta) sigue activo durante
  la edición; pausar la simulación llega con Play/Stop (feature 005).
- Pendiente de la 001: la validación manual de la cámara (historia 4 de la 001) se hace antes de
  implementar esta feature.
