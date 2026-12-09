# Feature Specification: Arnés de pruebas automáticas del editor (fase 1: escenarios)

**Feature Branch**: `003-arnes-pruebas` (se trabaja directamente en `main`, decisión D-05)

**Created**: 2026-12-08

**Status**: Implementada (fase 1); validada salvo el paso 4 de la historia 1 (ratón real encima, necesita a
RD). Ver `quickstart.md`

**Input**: User description: "Arnés de pruebas automáticas del editor (fase 1 de 2: escenarios en
Rust). Un crate nuevo `dragon_harness` arranca el editor real de Dragon y ejecuta escenarios que
simulan lo que haría una persona (ratón, clics, arrastres, texto, Enter, Escape, Ctrl+Z, Ctrl+Y,
Ctrl+Shift+Z, rueda), comprueba el estado del editor entre pasos, guarda capturas PNG y mide el
arranque y los FPS. Un solo comando imprime un informe por pasos y falla si algo falla, para que
Claude o RD validen las historias sin hacerlo a mano. Primeros escenarios: historia 4 de la 001 e
historias 1–3 de la 002. Solo para desarrollo. La fase 2 (control remoto con Bevy Remote Protocol +
MCP, propuesta P-01) es otra feature."

## Contexto

Las features 001 y 002 están implementadas, pero su validación manual sigue pendiente porque el
asistente de IA que las implementa no ve la pantalla. Cada feature futura añade más pasos manuales
y nada impide que una feature rompa lo que validó otra. Este arnés convierte los pasos de los
`quickstart.md` en pruebas que se ejecutan solas, con el editor real, y deja evidencia (informe y
capturas) que una persona o una IA pueden revisar.

Usuarios concretos (principio IV): **el programador** (RD), que valida una feature sin repetir
pasos a mano, y **el asistente de IA**, que hoy no puede verificar lo que implementa.

## Decisiones de alcance

Tomadas a partir de las recomendaciones presentadas a RD el 2026-12-08 ("Ambos, por fases").
Pueden revisarse con `/speckit-clarify` antes del plan.

| # | Pregunta | Decisión | Motivo |
|---|----------|----------|--------|
| A-1 | ¿Arnés por escenarios, control remoto o ambos? | Ambos, por fases. Esta feature es la fase 1: escenarios escritos en Rust | Los escenarios dan pruebas repetibles ya; el control remoto (P-01) reutilizará su inyección de entrada y sus capturas |
| A-2 | ¿Editor real o una versión simplificada? | El editor real, con los mismos plugins y la misma escena de demostración que `cargo dev`, en una ventana real | Lo que se valida tiene que ser lo que usa la persona; la UI y la selección por puntero dependen de una ventana con tamaño real |
| A-3 | ¿Cómo encuentra un escenario los elementos de la interfaz? | Por su identidad (nombre del objeto, nombre del campo, panel), nunca por coordenadas fijas de píxel | Un cambio de diseño o de tamaño de ventana no debe romper los escenarios |
| A-4 | ¿Comparación automática de capturas (píxel a píxel)? | No en esta fase: las capturas se guardan como evidencia para revisión humana o de la IA | Las diferencias de GPU y controladores hacen frágil la comparación de píxeles; el estado del editor ya se comprueba directamente |
| A-5 | ¿Una métrica fuera de la meta hace fallar la ejecución? | Fuera de la meta se marca como aviso (⚠); fuera del máximo aceptable, como fallo (✘) | Igual que la constitución: la meta orienta y el máximo es el límite |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Validar una feature con un solo comando (Priority: P1)

RD o el asistente de IA ejecutan un comando con el nombre de un conjunto de escenarios (por
ejemplo, la validación de la 002). Se abre el editor, los pasos se ejecutan solos —clics, texto,
atajos, arrastres— y al terminar se cierra y se imprime un informe paso a paso: qué se hizo, qué se
esperaba, qué se obtuvo y si pasó. El comando termina con éxito solo si todo pasó.

**Why this priority**: es el valor central. Sin esto, las features 001 y 002 siguen sin poder
darse por terminadas y cada feature nueva acumula más validación manual.

**Independent Test**: ejecutar el conjunto de la historia 1 de la 002 con el editor sin cambios y
ver que todos los pasos pasan; romper a propósito el parseo de números (que deje de aceptar `1,5`)
y ver que el paso correspondiente falla con el valor esperado y el obtenido, y que el comando
termina con error.

**Acceptance Scenarios**:

1. **Given** el editor compilado en modo desarrollo, **When** se ejecuta el conjunto de escenarios
   de la 002, **Then** el editor se abre, los pasos de las historias 1–3 del `quickstart.md` de la
   002 se ejecutan sin intervención humana y el editor se cierra solo.
2. **Given** una ejecución terminada, **When** se lee el informe, **Then** cada paso muestra su
   identificador (por ejemplo `H1.2`), su descripción, su resultado (✔/✘) y, si falló, el valor
   esperado y el obtenido.
3. **Given** que al menos un paso falló, **When** termina la ejecución, **Then** el comando
   devuelve un código de salida distinto de cero; si todos pasaron, devuelve cero.
4. **Given** un paso que falla, **When** continúa la ejecución, **Then** el resto de escenarios
   del conjunto se ejecutan igualmente (un fallo no oculta los demás), salvo que el fallo deje el
   editor en un estado que impida seguir, en cuyo caso se informa como tal.
5. **Given** que se pide un conjunto o escenario que no existe, **When** se ejecuta el comando,
   **Then** se lista lo disponible y termina con error, sin abrir el editor.

---

### User Story 2 - Ver la evidencia de cada paso (Priority: P2)

Quien revisa (RD o la IA) abre la carpeta de resultados de la última ejecución y encuentra una
captura de la ventana del editor en los pasos marcados como "con captura" y en todos los que
fallaron, con nombres que indican a qué paso corresponden. El informe enlaza cada captura.

**Why this priority**: el estado interno confirma el comportamiento, pero solo una imagen confirma
que la persona lo vería (un campo que cambia de valor pero no se redibuja, un aviso de color que
no aparece). Además permite a la IA "ver" el editor.

**Independent Test**: ejecutar la historia 1 de la 002 y comprobar que existe la captura del paso
de escala 0 de la Torre, que en ella se ve el aviso de color del campo, y que el informe da su ruta.

**Acceptance Scenarios**:

1. **Given** un paso marcado como "con captura", **When** se ejecuta, **Then** se guarda una
   imagen de la ventana completa del editor tal como se ve tras el paso.
2. **Given** un paso que falla, **When** se registra el fallo, **Then** se guarda una captura
   aunque el paso no la pidiera.
3. **Given** una ejecución nueva, **When** empieza, **Then** las capturas de la ejecución anterior
   no se mezclan con las nuevas (cada ejecución tiene su carpeta, o la anterior se reemplaza).

---

### User Story 3 - Medir las métricas de velocidad (Priority: P3)

Al ejecutar el conjunto, el arnés mide el tiempo desde que se lanza el editor hasta que la
interfaz está completa y los FPS medios durante un intervalo con una escena dada (por ejemplo, el
Planeta seleccionado y todas las tarjetas desplegadas), y los compara con las metas del principio
III. El informe incluye las métricas con su meta, su máximo y su veredicto.

**Why this priority**: las métricas pendientes de la 001 y la 002 (arranque, FPS) solo podían
medirse a mano. Medirlas igual cada vez detecta regresiones de rendimiento.

**Independent Test**: ejecutar el escenario de métricas y comprobar que el informe muestra el
arranque en segundos y los FPS medios con su comparación contra la meta (≤ 3 s, ≥ 60 FPS).

**Acceptance Scenarios**:

1. **Given** el editor ya compilado, **When** se ejecuta el escenario de métricas, **Then** el
   informe muestra el tiempo de arranque hasta la interfaz completa y los FPS medios, cada uno con
   su meta y su veredicto (✔, ⚠ o ✘ según A-5).
2. **Given** que los FPS se miden mientras se toman capturas, **When** se calcula la media,
   **Then** los frames afectados por las capturas no cuentan (la medición se hace en un intervalo
   sin capturas).

---

### User Story 4 - Validar la cámara de la Escena (Priority: P4)

El conjunto de la 001 comprueba la historia 4 de la 001: arrastrar con botón derecho sobre la
Escena orbita la cámara, con botón central la desplaza, la rueda la acerca o la aleja, y las mismas
acciones sobre los paneles no mueven la cámara.

**Why this priority**: es la validación manual más antigua pendiente (prerrequisito declarado de
la 002) y demuestra que el arnés sabe distinguir dónde está el puntero.

**Independent Test**: ejecutar el conjunto de la 001 y comprobar en el informe que la posición y
la orientación de la cámara del editor cambian como se espera en cada acción sobre la Escena y no
cambian en cada acción sobre los paneles.

**Acceptance Scenarios**:

1. **Given** el puntero sobre la Escena, **When** el arnés arrastra con el botón derecho, **Then**
   la cámara gira alrededor de su punto focal (la distancia al punto focal se mantiene).
2. **Given** el puntero sobre la Escena, **When** arrastra con el botón central, **Then** la
   cámara y su punto focal se desplazan juntos.
3. **Given** el puntero sobre la Escena, **When** gira la rueda, **Then** la distancia al punto
   focal cambia.
4. **Given** el puntero sobre la Jerarquía o el Inspector, **When** repite las tres acciones,
   **Then** la cámara no cambia.

---

### User Story 5 - Escribir un escenario nuevo para una feature futura (Priority: P5)

Al implementar una feature nueva, quien la programa (RD o la IA) añade sus escenarios usando
acciones de alto nivel ya existentes ("seleccionar el objeto X en la Jerarquía", "escribir en el
campo Y", "pulsar Ctrl+Z", "comprobar que Z vale W", "capturar") sin tocar el núcleo del arnés.

**Why this priority**: el arnés solo rinde si cada feature añade sus escenarios. Es lo que lo
convierte en pruebas de regresión.

**Independent Test**: escribir un escenario nuevo de pocos pasos (por ejemplo, plegar y desplegar
la tarjeta `Name`) usando solo las acciones disponibles y ejecutarlo.

**Acceptance Scenarios**:

1. **Given** las acciones disponibles, **When** se escribe un escenario de la 002, **Then** cada
   paso del `quickstart.md` se expresa en una o pocas líneas legibles, sin coordenadas de píxel.
2. **Given** un escenario nuevo, **When** se registra en un conjunto, **Then** aparece en la lista
   de lo disponible y se puede ejecutar solo o con todo el conjunto.

---

### Edge Cases

- **El elemento buscado no existe** (un objeto renombrado, un campo que ya no está): el paso falla
  con un mensaje que dice qué se buscaba y dónde, no con un cierre inesperado.
- **Un paso se queda esperando para siempre** (una condición que nunca se cumple): cada espera
  tiene un límite de tiempo; al superarlo el paso falla con "tiempo agotado" y su captura.
- **El editor entra en pánico durante un escenario**: el comando no se queda colgado; el informe
  registra el pánico, el paso en curso y termina con error.
- **La persona mueve el ratón o pulsa teclas sobre la ventana durante la ejecución**: la entrada
  real no debe alterar los escenarios; mientras corre el arnés, solo cuenta la entrada simulada.
- **La ventana queda tapada, minimizada o en otro monitor**: los escenarios siguen funcionando
  porque la entrada es simulada dentro del editor, no del sistema operativo; si las capturas no
  pueden tomarse, se informa como aviso.
- **Poca memoria en el equipo** (ya ocurrió que el sistema cerró el editor): una ejecución
  interrumpida desde fuera termina con error y un informe parcial, no con un falso éxito.
- **Pasos que dependen del tiempo** (el Planeta gira solo): las comprobaciones toleran pequeñas
  diferencias numéricas y usan tolerancias explícitas.
- **Orden y estado entre escenarios**: cada escenario empieza con el editor en el estado inicial
  de la escena de demostración (historial vacío, nada seleccionado), para que el orden no cambie
  el resultado.

## Requirements *(mandatory)*

### Functional Requirements

**Ejecución**

- **FR-001**: El arnés MUST arrancar el editor real con los mismos plugins y la misma escena de
  demostración que el modo desarrollo, en una ventana real de tamaño fijo y conocido.
- **FR-002**: El arnés MUST ejecutarse con un solo comando que reciba el nombre de un conjunto o
  de un escenario, y MUST poder listar los conjuntos y escenarios disponibles.
- **FR-003**: El editor MUST cerrarse solo al terminar la ejecución, haya pasado o fallado.
- **FR-004**: Cada escenario MUST empezar desde el estado inicial de la escena de demostración:
  objetos en su sitio, nada seleccionado, historial de deshacer vacío y cámara en su posición
  inicial.
- **FR-005**: El comando MUST devolver código de salida cero solo si todos los pasos pasaron y
  ninguna métrica superó su máximo aceptable.

**Entrada simulada**

- **FR-006**: Los escenarios MUST poder simular: mover el puntero, clic con los botones izquierdo,
  derecho y central, arrastrar con cualquiera de ellos, girar la rueda, escribir texto (incluidos
  `,` y `-`), pulsar teclas sueltas (Enter, Escape) y combinaciones (Ctrl+Z, Ctrl+Y,
  Ctrl+Shift+Z).
- **FR-007**: La entrada simulada MUST recorrer el mismo camino que la entrada de una persona
  (selección por puntero, foco de los campos, atajos), de modo que lo que pasa en el arnés pase
  también al usarlo a mano.
- **FR-008**: Los escenarios MUST localizar los elementos por su identidad: un objeto de la escena
  por su nombre, un panel por su nombre, un campo del Inspector por componente y eje (por ejemplo,
  "posición X del Transform"), una tarjeta por el nombre de su componente. Si para ello el editor
  necesita identificar sus elementos de interfaz, esa identificación MUST ser estable y no cambiar
  el comportamiento del editor.
- **FR-009**: Mientras corre el arnés, la entrada real del ratón y del teclado MUST ignorarse.

**Comprobaciones y esperas**

- **FR-010**: Los escenarios MUST poder comprobar: el Transform de un objeto (con tolerancia), el
  objeto seleccionado, el texto mostrado por un campo, si un campo muestra el aviso de color, el
  número de cambios que se pueden deshacer y rehacer, las tarjetas del Inspector (nombres, orden,
  plegadas o no) y la posición y orientación de la cámara del editor.
- **FR-011**: Los escenarios MUST poder esperar un número de frames o hasta que se cumpla una
  condición, con un límite de tiempo por espera (por defecto 5 s).
- **FR-012**: Un paso fallido MUST registrar el valor esperado y el obtenido y MUST NOT detener el
  resto de escenarios del conjunto (ver historia 1, escenario 4).
- **FR-013**: Un pánico del editor o un límite de tiempo agotado MUST registrarse en el informe
  como fallo del paso en curso, y la ejecución MUST terminar con error sin quedarse colgada.

**Informe y evidencia**

- **FR-014**: Al terminar, el arnés MUST imprimir un informe legible por pasos: identificador,
  descripción, resultado (✔/✘), esperado y obtenido si falló, y ruta de la captura si la hay; y al
  final un resumen (pasos totales, pasados, fallidos, duración).
- **FR-015**: El arnés MUST guardar, además, el mismo informe en un formato estructurado legible
  por máquina, para que la IA lo procese sin depender del texto de la consola.
- **FR-016**: El arnés MUST guardar una captura PNG de la ventana completa en los pasos que la
  pidan y en todos los pasos que fallen, con un nombre que identifique el paso.
- **FR-017**: Los resultados de cada ejecución (informe y capturas) MUST guardarse en una carpeta
  de resultados fuera del control de versiones, sin mezclarse con los de ejecuciones anteriores.

**Métricas**

- **FR-018**: El arnés MUST medir el tiempo desde el lanzamiento del editor hasta que la interfaz
  está completa (paneles construidos y primer frame dibujado).
- **FR-019**: El arnés MUST medir los FPS medios durante un intervalo configurable (por defecto
  5 s) con una configuración de escena dada por el escenario, sin capturas en ese intervalo.
- **FR-020**: Cada métrica MUST mostrarse con su meta, su máximo aceptable y su veredicto según
  A-5. Las metas son las del principio III: arranque ≤ 3 s; ≥ 60 FPS.

**Escenarios iniciales**

- **FR-021**: El arnés MUST incluir un conjunto para la 001 con la historia 4 (cámara) y un
  conjunto para la 002 con todos los pasos de las historias 1, 2 y 3 de
  `specs/002-inspector-editable/quickstart.md`, más el escenario de métricas.
- **FR-022**: Los pasos que dependan de algo que el arnés no pueda comprobar de forma fiable
  (por ejemplo, "con la ventana baja, la rueda desplaza el Inspector" si el tamaño de ventana no lo
  permite) MUST marcarse en el informe como "no automatizado" en vez de darse por pasados.

**Aislamiento (principios I, III y VII)**

- **FR-023**: El arnés MUST vivir en un crate propio dentro de `dragon/` y MUST NOT incluirse en
  las builds de distribución del editor ni en los crates de runtime.
- **FR-024**: El arnés MUST usar el editor como una persona: los cambios que necesite en el
  editor se limitan a hacerlo observable o identificable (FR-008), nunca a añadir caminos
  especiales que se comporten distinto en pruebas.
- **FR-025**: Añadir el arnés MUST NOT empeorar la recompilación incremental del editor (principio
  III): un cambio en el editor no debe recompilar más que antes por culpa del arnés.

### Key Entities

- **Conjunto de escenarios**: grupo con nombre (por ejemplo, "validar_002") que agrupa los
  escenarios de una feature. Es lo que se pide al ejecutar el comando.
- **Escenario**: secuencia ordenada de pasos que corresponde a una historia o parte de una
  historia. Empieza siempre desde el estado inicial (FR-004).
- **Paso**: una acción (entrada simulada, espera o comprobación) con un identificador legible
  (por ejemplo, `H2.4`), una descripción y una indicación de si pide captura.
- **Resultado de paso**: pasó / falló / no automatizado, con esperado, obtenido, ruta de captura y
  duración.
- **Métrica**: nombre, valor medido, unidad, meta, máximo aceptable y veredicto (✔/⚠/✘).
- **Informe de ejecución**: los resultados de todos los pasos y métricas, el resumen, la fecha y
  la versión del editor; se guarda como texto y en formato estructurado.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Todos los pasos de las historias 1–3 de la 002 y de la historia 4 de la 001 quedan
  automatizados, salvo como máximo 2 marcados como "no automatizado" con su motivo.
- **SC-002**: La validación completa de la 001 y la 002 (todos los escenarios y métricas) termina
  en menos de 2 minutos con el editor ya compilado, frente a unos 20 minutos a mano.
- **SC-003**: Ejecutar el mismo conjunto 5 veces seguidas sin cambios en el código da el mismo
  resultado las 5 veces (ningún paso intermitente).
- **SC-004**: Al introducir a propósito 3 defectos distintos (uno por historia de la 002), el
  arnés detecta los 3 y señala el paso que los revela.
- **SC-005**: Un escenario nuevo de 5 pasos para una feature futura se escribe en menos de
  15 minutos usando solo las acciones disponibles.
- **SC-006**: La IA puede validar una feature solo a partir del informe y las capturas, sin pedir
  a RD que mire la pantalla.
- **SC-007**: La recompilación incremental del editor tras cambiar una línea sigue igual que antes
  de añadir el arnés (medida hoy: unos 4,7 s).

## Assumptions

- Se ejecuta en el equipo de desarrollo de RD (Windows, con GPU), con sesión de escritorio
  iniciada: el arnés abre una ventana real. Ejecutarlo en CI sin pantalla queda fuera de alcance.
- La escena de demostración actual (Cubo, Torre, Planeta, cámara y luz) es la base de los
  escenarios; si cambia, se actualizan los escenarios que dependan de ella.
- La entrada se simula dentro del editor (eventos del motor), no moviendo el ratón real del
  sistema operativo; por eso la ventana puede estar tapada y la persona puede seguir usando el
  equipo.
- Los escenarios se escriben en Rust, como el resto de Dragon (principio II); no se crea un
  lenguaje de guiones propio.
- La validación manual de una feature sigue siendo posible; el arnés la sustituye para lo que
  automatiza, y la constitución considera una historia "verificada ejecutando el editor" si su
  conjunto de escenarios pasa en el arnés.
- La comparación automática de capturas (A-4) y el control remoto en vivo (fase 2, P-01) quedan
  fuera de alcance.
- La numeración de la hoja de ruta se desplaza: esta feature toma el número 003 y las pendientes
  (escenas y proyecto, herramientas, Play/Stop…) pasan al siguiente número; el cambio se registra
  en `dragon/ROADMAP.md` con su motivo.
