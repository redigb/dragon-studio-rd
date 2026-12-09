# Feature Specification: Escenas y proyecto

**Feature Branch**: `004-escenas-proyecto` (se trabaja directamente en `main`, decisión D-05)

**Created**: 2026-12-09

**Status**: Draft

**Input**: User description: "Feature 004 de la hoja de ruta de Dragon Studio RD: Escenas y
proyecto. Crear y abrir un proyecto, guardar y cargar escenas, y separar `dragon_runtime` del
editor (el juego no debe depender del editor). Incluir escenarios del arnés
(`cargo harness validar_004`) como forma de validación (constitución D-15)."

## Contexto

Hasta la 003, el editor arranca siempre con la misma escena de demostración, creada por código, y
todo lo que se edita se pierde al cerrarlo. No existe el concepto de proyecto, y el código que
necesitaría un juego (los componentes de la escena) vive dentro del editor. Esta feature convierte
el editor en una herramienta de trabajo: lo que se edita se guarda, se vuelve a abrir y lo puede
cargar un juego que no incluye el editor (principio VII: "un juego MUST poder ejecutarse sin el
editor").

## Decisiones de alcance

Tomadas por RD el 2026-12-09 a partir de las opciones presentadas. Pueden revisarse con
`/speckit-clarify` antes del plan.

| # | Pregunta | Decisión | Motivo |
|---|----------|----------|--------|
| A-1 | ¿Qué es un proyecto? | Una carpeta con un archivo de proyecto, sus escenas y sus assets, más un **juego de ejemplo** en el repositorio que carga una escena guardada usando solo el runtime | Demuestra la separación editor/juego sin tener que generar ni compilar código del usuario (eso queda para una feature posterior) |
| A-2 | ¿Cómo se guardan las formas creadas por código (cubo, esfera…)? | Como **formas básicas** descritas por datos (tipo y medidas) y un **material simple** (color), que se regeneran al cargar | La escena guardada se ve igual al reabrirla y el editor puede crear formas sin depender de archivos externos |
| A-3 | ¿Cómo se crea y se abre un proyecto? | **Pantalla de inicio** dentro del editor (recientes, crear, abrir por ruta), y también por argumento de línea de comandos | Todo se puede validar con el arnés; un diálogo nativo del sistema no se puede automatizar |
| A-4 | ¿Se pueden añadir y quitar objetos? | Sí, lo mínimo: añadir forma básica, luz u objeto vacío, y eliminar el seleccionado, todo deshacible | Sin esto, una escena nueva queda vacía y no hay nada que guardar; la edición completa (duplicar, reordenar, arrastrar en la Jerarquía) queda para más adelante |
| A-5 | ¿Qué pasa con la escena de demostración? | Pasa a ser un **proyecto de demostración** con el mismo contenido | Los conjuntos `validar_001` y `validar_002` del arnés siguen funcionando sin cambios en sus pasos |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Guardar una escena y volver a abrirla igual (Priority: P1)

Un diseñador mueve objetos y cambia valores en el Inspector, guarda la escena, cierra el editor y,
al volver a abrirlo, encuentra la escena exactamente como la dejó.

**Why this priority**: sin guardar, todo el trabajo hecho con el editor se pierde. Es el paso que
convierte el editor de una demostración en una herramienta.

**Independent Test**: abrir el proyecto de demostración, mover el Cubo a X = 5, guardar con
`Ctrl+S`, cerrar el editor, abrirlo de nuevo y comprobar que el Cubo está en X = 5 y que el resto
de los objetos no cambió.

**Acceptance Scenarios**:

1. **Given** una escena abierta con cambios, **When** se pulsa `Ctrl+S` (o *Archivo → Guardar
   escena*), **Then** la escena se guarda en su archivo y el indicador de cambios sin guardar
   desaparece.
2. **Given** una escena guardada, **When** se cierra el editor y se vuelve a abrir el proyecto,
   **Then** aparecen los mismos objetos, con los mismos nombres, jerarquía (padres e hijos),
   Transform, formas, colores, luces y componentes del juego (por ejemplo, el giro del Planeta).
3. **Given** una escena abierta, **When** se cambia cualquier valor, **Then** el editor indica que
   hay cambios sin guardar (en el título de la ventana y junto al nombre de la escena).
4. **Given** cambios sin guardar, **When** se deshacen todos hasta el estado guardado, **Then** el
   indicador de cambios sin guardar desaparece.
5. **Given** cambios sin guardar, **When** se intenta cerrar el editor o abrir otra escena,
   **Then** el editor pregunta *Guardar*, *No guardar* o *Cancelar*, y actúa según la respuesta.
6. **Given** una escena guardada, **When** se abre su archivo con un editor de texto, **Then** su
   contenido es legible (nombres de objetos y valores reconocibles), de modo que los cambios se
   pueden revisar en el control de versiones.

---

### User Story 2 - Crear y abrir proyectos desde la pantalla de inicio (Priority: P2)

Al abrir el editor sin indicar un proyecto, aparece una pantalla de inicio con los proyectos
recientes y las opciones de crear un proyecto nuevo o abrir uno por su ruta. Un proyecto nuevo
arranca con una escena inicial lista para trabajar.

**Why this priority**: es la puerta de entrada al editor; sin ella cada persona tendría que saber
de memoria dónde está su proyecto o usar la línea de comandos.

**Independent Test**: abrir el editor sin argumentos, crear el proyecto "Prueba" en una carpeta
temporal, comprobar que se abre con su escena inicial; cerrar, abrir de nuevo y elegirlo en la
lista de recientes.

**Acceptance Scenarios**:

1. **Given** el editor abierto sin proyecto, **When** termina de arrancar, **Then** muestra la
   pantalla de inicio con la lista de proyectos recientes (vacía la primera vez), *Crear proyecto*
   y *Abrir proyecto*.
2. **Given** la pantalla de inicio, **When** se crea un proyecto escribiendo un nombre y una
   carpeta, **Then** se crea la carpeta con el archivo de proyecto, una carpeta de escenas con una
   escena inicial (suelo, luz y un cubo) y una carpeta de assets, y el editor la abre.
3. **Given** la pantalla de inicio, **When** se escribe la ruta de un proyecto existente y se elige
   *Abrir*, **Then** el editor abre el proyecto en la última escena que se tuvo abierta (o en su
   escena principal la primera vez).
4. **Given** un proyecto abierto antes, **When** se vuelve a la pantalla de inicio, **Then**
   aparece primero en la lista de recientes, y un clic lo abre.
5. **Given** la ruta de un proyecto, **When** se lanza el editor con esa ruta como argumento,
   **Then** el editor abre el proyecto directamente, sin pasar por la pantalla de inicio.
6. **Given** un proyecto abierto, **When** se elige *Archivo → Cerrar proyecto*, **Then** el editor
   vuelve a la pantalla de inicio (preguntando antes si hay cambios sin guardar).
7. **Given** un proyecto abierto, **Then** el título de la ventana muestra el nombre del proyecto y
   el de la escena.

---

### User Story 3 - Trabajar con varias escenas y con su contenido (Priority: P3)

Un diseñador crea una escena nueva, le añade formas básicas y luces, elimina lo que sobra, la
guarda con un nombre y alterna entre esa escena y la principal.

**Why this priority**: un juego tiene varios niveles o pantallas; además, sin poder añadir y quitar
objetos una escena nueva no sirve para nada.

**Independent Test**: crear la escena "Nivel 2", añadir un cubo y una esfera, eliminar el cubo,
guardar, abrir la escena principal y volver a "Nivel 2": contiene solo la esfera.

**Acceptance Scenarios**:

1. **Given** un proyecto abierto, **When** se elige *Archivo → Nueva escena*, **Then** aparece una
   escena vacía sin nombre (solo se le pide un nombre al guardarla por primera vez).
2. **Given** una escena abierta, **When** se elige *Añadir → Cubo* (o Esfera, Cilindro, Plano, Luz,
   Objeto vacío), **Then** el objeto aparece en la Escena y en la Jerarquía, queda seleccionado y el
   Inspector muestra sus valores, incluidos los de su forma y su color.
3. **Given** un objeto seleccionado, **When** se pulsa `Supr` (o *Editar → Eliminar*), **Then** el
   objeto y sus hijos desaparecen de la escena.
4. **Given** un objeto añadido o eliminado, **When** se pulsa `Ctrl+Z`, **Then** el cambio se
   deshace (el objeto añadido desaparece; el eliminado vuelve con sus hijos y sus valores), y
   `Ctrl+Y` lo rehace.
5. **Given** una escena nueva sin guardar, **When** se pulsa `Ctrl+S`, **Then** el editor pide un
   nombre y la guarda en la carpeta de escenas del proyecto con ese nombre.
6. **Given** varias escenas en el proyecto, **When** se elige *Archivo → Abrir escena*, **Then** se
   listan las escenas del proyecto y al elegir una se abre (preguntando antes si hay cambios sin
   guardar).
7. **Given** una escena abierta, **When** se elige *Archivo → Guardar escena como…* con otro nombre,
   **Then** se crea una escena nueva con ese contenido y pasa a ser la escena abierta.
8. **Given** una forma seleccionada, **When** se cambian sus medidas o su color en el Inspector,
   **Then** la Escena muestra el cambio al instante, se puede deshacer y se guarda con la escena.

---

### User Story 4 - El juego carga la escena sin el editor (Priority: P4)

Un programador ejecuta el juego de ejemplo, que carga la escena principal del proyecto de
demostración y la muestra, sin incluir nada del editor.

**Why this priority**: es lo que da sentido a guardar escenas: que un juego las use. También
cumple el principio VII y prepara la exportación a Android (principio V, feature 007).

**Independent Test**: guardar el proyecto de demostración con el Cubo movido, ejecutar el juego de
ejemplo y ver el Cubo en su nueva posición, con el Planeta girando.

**Acceptance Scenarios**:

1. **Given** una escena guardada, **When** se ejecuta el juego de ejemplo, **Then** muestra la
   escena con los mismos objetos, formas, colores y luces que el editor, y los componentes del juego
   funcionan (el Planeta gira).
2. **Given** el juego de ejemplo, **When** se revisan sus dependencias, **Then** no incluye el
   editor ni sus dependencias exclusivas (paneles, Inspector, historial, arnés).
3. **Given** la parte del motor que usa el juego (el runtime), **When** se compila para Android,
   **Then** compila sin errores.
4. **Given** el juego de ejemplo, **When** la escena que debe cargar no existe o está dañada,
   **Then** muestra un mensaje claro en el registro y no se cierra con un fallo.

---

### Edge Cases

- **Archivo de escena dañado o de otra versión**: el editor muestra un mensaje claro, no abre la
  escena y no pierde la que estaba abierta.
- **Componente desconocido** en un archivo de escena (por ejemplo, de código del juego que ya no
  existe): el resto de la escena se carga; el editor avisa qué componentes no pudo cargar y en qué
  objetos, y al volver a guardar esos datos se pierden solo si se confirma.
- **Proyecto reciente que ya no existe** en su carpeta: aparece en la lista marcado como no
  disponible, con la opción de quitarlo; no se cierra el editor al pulsarlo.
- **Crear un proyecto en una carpeta que no está vacía** o con un nombre no válido para el sistema
  de archivos: se rechaza con un mensaje que dice por qué; no se sobrescribe nada.
- **No se puede escribir** el archivo (carpeta de solo lectura, disco lleno): el editor informa del
  error, la escena sigue abierta con sus cambios y el indicador de cambios sin guardar se mantiene.
- **Guardar con un nombre que ya existe** (*Guardar como*): se pide confirmación antes de
  sobrescribir.
- **Elementos del editor**: la interfaz, la cámara del editor y cualquier entidad marcada como del
  editor nunca se guardan en la escena (principio VII).
- **Objetos que se mueven solos** (el Planeta) mientras se edita: se guarda su estado en el momento
  de guardar.
- **Eliminar el objeto seleccionado**: la selección queda vacía y el Inspector muestra "Ningún
  objeto seleccionado".
- **Abrir otra escena**: el historial de deshacer se vacía (los cambios no se pueden deshacer entre
  escenas) y la selección se borra.
- **Referencias entre objetos** (un hijo y su padre): se conservan al guardar y al cargar, aunque
  los identificadores internos cambien.

## Requirements *(mandatory)*

### Functional Requirements

**Proyecto**

- **FR-001**: Un proyecto MUST ser una carpeta que contiene un archivo de proyecto (nombre del
  proyecto, escena principal y versión del formato), una carpeta de escenas y una carpeta de
  assets.
- **FR-002**: El editor MUST mostrar una pantalla de inicio cuando arranca sin proyecto, con: la
  lista de proyectos recientes (más reciente primero, como máximo 10), *Crear proyecto* (nombre y
  carpeta escritos en campos de texto) y *Abrir proyecto* (ruta escrita).
- **FR-003**: Crear un proyecto MUST generar la estructura de FR-001 con una escena principal que
  contiene un suelo, una luz y un cubo, y abrirla.
- **FR-004**: El editor MUST aceptar la ruta de un proyecto como argumento de línea de comandos y
  abrirlo directamente.
- **FR-005**: El editor MUST recordar entre sesiones la lista de proyectos recientes y, por
  proyecto, la última escena abierta.
- **FR-006**: El editor MUST permitir cerrar el proyecto y volver a la pantalla de inicio.
- **FR-007**: El título de la ventana MUST mostrar el nombre del proyecto, el de la escena y un
  indicador de cambios sin guardar.

**Escenas**

- **FR-008**: El editor MUST guardar la escena abierta con `Ctrl+S` y con *Archivo → Guardar
  escena*; una escena sin nombre MUST pedir un nombre la primera vez.
- **FR-009**: Una escena guardada MUST conservar, para cada objeto: nombre, jerarquía, Transform,
  forma básica y sus medidas, material simple, luces y todos los componentes del juego que sean
  reflejables y estén registrados.
- **FR-010**: Una escena MUST NOT contener entidades del editor (interfaz, cámara del editor,
  marcadores del editor).
- **FR-011**: El archivo de escena MUST ser texto legible, con nombres de tipos y valores
  reconocibles por una persona.
- **FR-012**: El editor MUST indicar si la escena tiene cambios sin guardar; el indicador MUST
  desaparecer al guardar y al deshacer hasta el estado guardado.
- **FR-013**: Antes de cerrar el editor, cerrar el proyecto o abrir otra escena con cambios sin
  guardar, el editor MUST preguntar *Guardar*, *No guardar* o *Cancelar*.
- **FR-014**: El editor MUST permitir crear una escena nueva vacía, abrir cualquier escena del
  proyecto desde una lista y guardar la escena actual con otro nombre (*Guardar como*),
  confirmando antes de sobrescribir.
- **FR-015**: Al abrir una escena, el editor MUST vaciar el historial de deshacer y la selección.
- **FR-016**: Si una escena no se puede cargar por completo, el editor MUST informar qué falló
  (archivo dañado, componente desconocido y en qué objeto) sin cerrarse y sin perder la escena que
  estaba abierta si la carga falla del todo.
- **FR-017**: Si una escena no se puede guardar, el editor MUST informar del error y conservar la
  escena abierta con sus cambios.

**Contenido de la escena**

- **FR-018**: El editor MUST permitir añadir a la escena: cubo, esfera, cilindro, plano, luz y
  objeto vacío, desde un menú *Añadir*. El objeto nuevo aparece frente a la cámara del editor (o en
  el origen si no hay espacio claro), seleccionado y con un nombre único.
- **FR-019**: El editor MUST permitir eliminar el objeto seleccionado (y sus hijos) con `Supr` y
  con *Editar → Eliminar*.
- **FR-020**: Añadir y eliminar objetos MUST registrarse en el historial de deshacer de la 002;
  deshacer una eliminación MUST restaurar el objeto con sus hijos y todos sus valores.
- **FR-021**: Las formas básicas MUST describirse por datos (tipo y medidas) y regenerarse al
  cargar; sus medidas y el color de su material simple MUST poderse editar en el Inspector, con
  deshacer.

**Runtime y juego de ejemplo**

- **FR-022**: Todo lo que una escena necesita para cargarse y funcionar (formas básicas, material
  simple, carga de escenas, componentes de ejemplo como el giro del Planeta) MUST vivir en un
  runtime separado del editor, que no dependa del editor.
- **FR-023**: El runtime MUST compilar para Android (`aarch64-linux-android`) y MUST NOT depender de
  APIs exclusivas de escritorio (principio V).
- **FR-024**: El repositorio MUST incluir un juego de ejemplo que, sin el editor, carga la escena
  principal del proyecto de demostración y la muestra con una cámara del juego.
- **FR-025**: El juego de ejemplo MUST informar en el registro, sin cerrarse con un fallo, si la
  escena no existe o está dañada.

**Proyecto de demostración y validación**

- **FR-026**: La escena de demostración de la 001 MUST convertirse en un proyecto de demostración
  con el mismo contenido (Suelo, Cubo, Torre, Planeta con Luna, Sol), y el arnés MUST abrirlo para
  que `validar_001` y `validar_002` sigan pasando sin cambiar sus pasos.
- **FR-027**: El arnés MUST incluir el conjunto `validar_004`, con escenarios para cada historia de
  esta feature, que trabajen sobre copias temporales de proyectos (nunca sobre el proyecto de
  demostración original) y puedan reiniciar el editor dentro del mismo escenario para comprobar que
  lo guardado se vuelve a abrir igual.

### Key Entities

- **Proyecto**: carpeta de trabajo. Atributos: nombre, escena principal, versión del formato,
  ruta. Contiene escenas y assets.
- **Escena**: conjunto de objetos guardado en un archivo del proyecto. Atributos: nombre, archivo,
  objetos, estado (guardada o con cambios).
- **Objeto de escena**: entidad del usuario con nombre, Transform, padre opcional y componentes.
- **Forma básica**: descripción por datos de una malla simple (cubo, esfera, cilindro, plano) y
  sus medidas.
- **Material simple**: color base (y, como mucho, rugosidad y metalicidad) de una forma básica.
- **Lista de recientes**: proyectos abiertos antes, con su ruta, fecha y última escena abierta;
  pertenece al usuario, no al proyecto.
- **Runtime**: la parte del motor que se distribuye con el juego (carga de escenas, formas,
  materiales, componentes de juego), sin nada del editor.
- **Juego de ejemplo**: programa mínimo que usa solo el runtime para mostrar una escena guardada.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Guardar una escena y volver a abrirla da los mismos objetos y valores: el 100 % de
  los objetos del proyecto de demostración, con sus valores numéricos iguales hasta la milésima.
- **SC-002**: Desde lanzar el editor con la ruta del proyecto de demostración hasta ver la escena
  completa: ≤ 3 s (meta), ≤ 6 s (máximo aceptable), igual que el arranque de hoy (principio III).
- **SC-003**: Una escena con 1.000 objetos se guarda y se abre, cada operación, en menos de 2 s.
- **SC-004**: Crear un proyecto nuevo desde la pantalla de inicio y tenerlo abierto lleva a una
  persona menos de 30 s.
- **SC-005**: El juego de ejemplo muestra la escena guardada y su lista de dependencias no incluye
  nada del editor; el runtime compila para Android sin errores.
- **SC-006**: `validar_001`, `validar_002` y `validar_004` pasan sin fallos; cada historia de esta
  feature tiene al menos un escenario del arnés, y como mucho 2 pasos quedan como "no
  automatizado".
- **SC-007**: La recompilación del editor tras cambiar una línea sigue dentro de la meta de la
  constitución (≤ 10 s máximo aceptable) y no empeora más de un 20 % respecto de la medida de la 003
  (4,7 s).
- **SC-008**: Ningún archivo de escena guardado contiene entidades del editor (comprobado en todas
  las escenas que guarda `validar_004`).

## Assumptions

- La cámara del editor no forma parte de la escena: su posición no se guarda en esta feature. El
  juego de ejemplo usa su propia cámara.
- Los componentes del juego se guardan si son reflejables y están registrados; los que no lo son se
  ignoran al guardar sin error, igual que el Inspector de la 002 los muestra como "No
  inspeccionable".
- En el editor, los sistemas del juego siguen ejecutándose mientras se edita (D-12); Play/Stop y la
  restauración de la escena llegan en la feature 006.
- Los assets externos (modelos, texturas) y su importación quedan para la feature 008; esta feature
  solo crea la carpeta de assets.
- La lista de recientes se guarda en la carpeta de configuración del usuario del sistema operativo,
  no dentro de ningún proyecto.
- Una sola escena abierta a la vez; varias escenas abiertas en pestañas queda fuera de alcance.
- Renombrar objetos y editar cualquier componente genérico sigue en la 002b.
- Generar un crate de Rust del usuario ("crear proyecto con código") queda para una feature
  posterior (decisión A-1).
- Compilar para Android solo se comprueba si el objetivo `aarch64-linux-android` está instalado en
  la máquina; si no lo está, el plan indica cómo instalarlo y la tarea se declara pendiente
  (principio VIII).
