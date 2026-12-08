# Research: Arnés de pruebas automáticas del editor (fase 1)

Fase 0 del plan. Cada decisión se verificó contra el código de Bevy v0.20.0 de este repositorio
(rutas indicadas), contra el código actual de `dragon_editor` y contra la constitución v1.0.0. Las
decisiones de la 001 y la 002 (R-01 … R-26) siguen vigentes; aquí se numeran desde R-27.

## R-27 · Cómo se arranca el editor: el arnés construye su propia `App`

- **Decision**: `dragon_harness` depende de `dragon_editor` como biblioteca y construye una `App`
  con los mismos plugins que `dragon_editor/src/main.rs` (`DefaultPlugins` + `FeathersPlugins` +
  `DragonEditorPlugins`), más su propio `HarnessPlugin`. Solo cambia la ventana: tamaño fijo
  **1280 × 720** lógicos, no maximizada, con `scale_factor_override = 1.0` (ver R-31).
- **Rationale**: es "el editor real" (A-2): los mismos plugins, la misma escena de demostración. La
  ventana fija hace que las posiciones calculadas y las capturas sean comparables entre equipos y
  ejecuciones. `dragon_editor` ya es una biblioteca con `DragonEditorPlugins` público, así que no
  hace falta tocarlo.
- **Alternatives considered**: lanzar el binario `dragon_editor` y controlarlo desde fuera (eso es
  la fase 2, con BRP); añadir una opción "modo prueba" dentro del editor (violaría FR-024 y el
  principio VII: el editor no debe saber que lo prueban).

## R-28 · Un proceso por escenario

- **Decision**: el comando `cargo harness <conjunto>` arranca un **proceso coordinador** sin
  ventana. Por cada escenario lanza el mismo binario como **proceso hijo**
  (`dragon_harness --run-one <escenario> --out <carpeta>`), que abre el editor, ejecuta el
  escenario, escribe su resultado en JSON y sale. El coordinador agrega los resultados, imprime el
  informe y decide el código de salida.
- **Rationale**:
  - **FR-004** (estado inicial limpio) se cumple por construcción: cada escenario empieza con un
    editor recién abierto. Reiniciar el estado dentro del mismo proceso (despawn de la escena,
    vaciar historial, selección, cámara y tarjetas plegadas) es frágil y tendría que mantenerse al
    día con cada feature.
  - **FR-013** (pánicos y bloqueos): un pánico mata solo al hijo; el coordinador lo detecta por el
    código de salida y la falta de JSON. Un bloqueo se corta con un límite de tiempo por proceso
    (por defecto 60 s) desde el coordinador.
  - **Memoria** (ya pasó que el sistema cerró el editor): solo hay un editor abierto a la vez y el
    coordinador apenas usa memoria; un cierre externo se informa como fallo con informe parcial.
  - **Coste**: el arranque medido es de ~1,5 s hasta crear la ventana (quickstart de la 001). Con
    ~10 escenarios, ~30 s de arranques; dentro de SC-002 (< 2 min).
- **Alternatives considered**: un solo proceso para todo el conjunto con reinicio interno (más
  rápido pero frágil, y un pánico tumba todo el conjunto); `cargo test` con un test por escenario
  (los tests de Rust corren en hilos que no son el principal, y winit exige el hilo principal en
  Windows; además el informe y las capturas no encajan en la salida de `cargo test`).

## R-29 · Inyección de entrada: los mismos mensajes que escribe winit

- **Decision**: la entrada simulada se escribe como lo hace `bevy_winit`
  (`crates/bevy_winit/src/state.rs`, `forward_bevy_events`): **cada evento se escribe dos veces**,
  como mensaje específico (`CursorMoved`, `MouseButtonInput`, `MouseMotion`, `MouseWheel`,
  `KeyboardInput`) **y** envuelto en `WindowEvent`. Además, al mover el puntero se actualiza
  `Window::set_physical_cursor_position`, igual que winit (`state.rs`, ~l. 306).
  El sistema exclusivo que inyecta corre en `First`, después de `MessageUpdateSystems`, para que los
  sistemas de entrada de `PreUpdate` lo lean en el mismo frame.
- **Rationale**: cada parte del editor lee una fuente distinta, y así todas reciben lo mismo que
  con una persona (FR-007):
  - `bevy_picking` (clics en la Jerarquía, en las tarjetas y arrastre de los campos de feathers)
    lee `WindowEvent` (`crates/bevy_picking/src/input.rs`, `mouse_pick_events`).
  - `RelativeCursorPosition` (¿está el cursor sobre la Escena?) sale de
    `Window::physical_cursor_position` (`crates/bevy_ui/src/focus.rs`).
  - La cámara lee `ButtonInput<MouseButton>`, `AccumulatedMouseMotion` y `AccumulatedMouseScroll`,
    alimentados por los mensajes específicos (`dragon_editor/src/viewport.rs`).
  - Los campos de texto reciben `FocusedInput<KeyboardInput>` desde el `KeyboardInput` mediante
    `InputDispatchPlugin`; los modificadores salen de `ButtonInput<Key>`
    (`crates/bevy_ui_widgets/src/text_input.rs`, `on_focused_keyboard_input`). Este mismo patrón
    ya lo usan las pruebas de Bevy (`crates/bevy_ui_widgets/src/checkbox.rs`, ~l. 449).
- **Detalles**:
  - Escribir texto: un `KeyboardInput` *pressed* + *released* por carácter, con
    `logical_key = Key::Character(c)`, `text = Some(c)` y el `KeyCode` correspondiente (`Digit5`,
    `Comma`, `Minus`, `Period`, letras). Teclas especiales: `Key::Enter`/`KeyCode::Enter`,
    `Key::Escape`/`KeyCode::Escape`.
  - Combinaciones: se pulsan los modificadores (`ControlLeft`, `ShiftLeft`), un frame después la
    tecla, y se sueltan en orden inverso, cada cambio en su propio frame.
  - Arrastre: pulsar, N movimientos pequeños (uno por frame, con `CursorMoved` y `MouseMotion`
    del mismo delta), soltar. Así se supera el umbral clic/arrastre de feathers y el arrastre de la
    cámara, que acumulan por frame.
  - Rueda: `MouseWheel` con `MouseScrollUnit::Line`.
- **Alternatives considered**: mover el ratón real del sistema operativo (frágil: depende de la
  posición de la ventana, del monitor y de que nadie toque el equipo; contradice el supuesto de la
  spec); escribir solo en `ButtonInput`/`InputFocus` directamente (no pasaría por picking ni por el
  despacho de foco, así que no probaría lo que usa una persona).

## R-30 · Ignorar la entrada real (FR-009)

- **Decision**:
  1. La ventana se crea con `CursorOptions { hit_test: false, .. }`: el ratón real la atraviesa
     (`crates/bevy_winit/src/winit_windows.rs`, ~l. 318), así que winit no genera `CursorMoved`,
     `CursorLeft` ni clics reales que pisen la posición simulada.
  2. La ventana se crea sin foco (`Window { focused: false, .. }` → `with_active(false)`,
     `winit_windows.rs` ~l. 124): el teclado real sigue yendo a la aplicación que la persona usa.
  3. Si la ventana gana el foco durante la ejecución (Alt+Tab, clic en la barra de tareas), el
     arnés lo detecta por `WindowFocused` y marca el escenario con un aviso ("la entrada real pudo
     interferir"), sin darlo por pasado si además falló algún paso.
- **Rationale**: cubre los casos reales (la persona sigue trabajando, mueve el ratón por encima)
  sin parchear Bevy. El caso residual (alguien enfoca la ventana a propósito) queda señalado en el
  informe en vez de producir un resultado silenciosamente falso.
- **Alternatives considered**: filtrar los mensajes reales (no se pueden distinguir de los
  simulados una vez escritos); un parche `[bevy]` en `bevy_winit` (contra el principio I, para un
  caso que el aviso ya cubre).

## R-31 · Coordenadas: siempre a partir del nodo de UI, en píxeles físicos

- **Decision**: para hacer clic en un elemento, el arnés busca su entidad por identidad (R-33), lee
  su `ComputedNode` (tamaño) y su `UiGlobalTransform` (centro) y obtiene el punto en píxeles
  físicos; para `CursorMoved` lo convierte a lógicos dividiendo por el `scale_factor` de la
  ventana. Con `scale_factor_override = 1.0` (R-27) ambos coinciden y las capturas tienen siempre
  1280 × 720 px.
- **Rationale**: A-3 (nada de coordenadas fijas). Un cambio de diseño mueve el nodo y el arnés lo
  sigue. Fijar el factor de escala evita que el escalado de Windows (125 %, 150 %) cambie el tamaño
  de la ventana y de las capturas.
- **Alternatives considered**: coordenadas fijas por escenario (se rompen con cualquier cambio de
  diseño); `Interaction`/`Pressed` simulados escribiendo componentes (saltan picking).

## R-32 · Ritmo de actualización: continuo durante la ejecución

- **Decision**: el arnés inserta `WinitSettings { focused_mode: Continuous, unfocused_mode:
  Continuous }`.
- **Rationale**: por defecto Bevy usa `WinitSettings::game()`, que **sin foco** pasa a
  `reactive_low_power` a 60 Hz (`crates/bevy_winit/src/winit_config.rs`). Como la ventana del arnés
  nunca tiene foco (R-30), los FPS medidos quedarían topados en 60 y cada espera iría más lenta. En
  continuo, la medición equivale a la del editor enfocado, que es lo que vive la persona. Afecta
  solo a la `App` del arnés, no al editor.
- **Alternatives considered**: dar foco a la ventana (rompe R-30).

## R-33 · Cómo se encuentra cada elemento (FR-008)

El editor ya expone componentes públicos que identifican todo lo que piden las historias, así que
**no hace falta añadir marcadores**:

| Elemento | Identidad | Origen |
|---|---|---|
| Objeto de la escena | `Name` (`"Cubo"`, `"Torre"`, `"Planeta"`…) sin `EditorOnly` | `demo_scene.rs`, `lib.rs` |
| Fila de la Jerarquía | `HierarchyRow { target }` cuyo `target` tiene ese `Name` | `hierarchy.rs` |
| Paneles | `HierarchyPanel`, `ScenePanel`, `SceneViewport`, `InspectorPanel`, `StatusBar` | `shell.rs` |
| Campo del Transform | `TransformField { property, axis }` en la raíz del `FeathersNumberInput`; el texto editable es su descendiente con `EditableText` | `inspector/transform_editor.rs` |
| Aviso de escala 0 | `Outline` con color `theme::WARNING` en el campo | `transform_editor.rs` ~l. 419 |
| Tarjeta de componente | `ComponentCard { type_path }`; cuerpo `ComponentCardBody` (plegada = `Display::None`) | `inspector/components.rs` |
| Tarjetas plegadas | recurso `CollapsedComponents` | `inspector/components.rs` |
| Selección | recurso `Selection { entity }` | `selection.rs` |
| Historial | recurso `EditorHistory` (`undo_len`, `can_undo`, `can_redo`) | `history.rs` |
| Cámara del editor | `EditorCamera { focus, distance, yaw, pitch }` | `viewport.rs` |
| FPS | `DiagnosticsStore` con `FrameTimeDiagnosticsPlugin` (ya lo añade `StatusBarPlugin`) | `status_bar.rs` |

- **Único cambio al editor**: `EditorHistory::redo_len()` (hoy solo hay `undo_len` y
  `can_redo`), para comprobar "rehacer vacío" y contar pasos de rehacer. Es una función de lectura
  de una línea; cumple FR-024.
- **Rationale**: depender de los componentes que el editor ya usa hace que, si un panel cambia de
  identidad, el compilador lo señale en el arnés.

## R-34 · Escenarios como secuencias de pasos ejecutadas por un sistema exclusivo

- **Decision**: un escenario es una lista de **pasos**; cada paso es una función
  `FnMut(&mut World, &mut StepCtx) -> StepStatus` (`Pending` = vuelve a llamarme el frame
  siguiente, `Done`, `Failed { expected, actual }`). Un sistema exclusivo en `First` (R-29) ejecuta
  el paso actual cada frame. Las acciones de alto nivel ("hacer clic en la fila Cubo", "escribir
  `1,5`", "pulsar Ctrl+Z", "comprobar posición X ≈ 1.5") son constructores que añaden uno o varios
  pasos primitivos. Cada paso `Pending` tiene un límite de tiempo (5 s por defecto, FR-011).
- **Rationale**: la `App` de Bevy la conduce el bucle de winit, no el arnés; un sistema que avanza
  un paso por frame encaja con ese bucle sin hilos ni `async`. Las acciones de alto nivel cumplen
  la historia 5 (escribir escenarios en pocas líneas legibles).
- **Alternatives considered**: `async`/corrutinas sobre el `World` (más elegante, pero Bevy 0.20 no
  ofrece un ejecutor con acceso exclusivo al `World` entre frames y habría que construirlo); un
  formato de guion en texto (RON/YAML) interpretado (es un lenguaje propio; la spec pide Rust).

## R-35 · Capturas

- **Decision**: `commands.spawn(Screenshot::primary_window()).observe(save_to_disk(ruta))`
  (`crates/bevy_render/src/view/window/screenshot.rs`, ejemplo `examples/window/screenshot.rs`).
  El paso de captura queda `Pending` hasta recibir `ScreenshotCaptured` y comprobar que el archivo
  existe. En un paso fallido, el ejecutor encola la captura antes de pasar al siguiente escenario.
- **Rationale**: es la API oficial; captura la ventana completa tal como se presentó, con la UI y
  la Escena.
- **Riesgo**: si la ventana está minimizada, Windows puede no presentar frames y la captura no
  llegaría; el límite de tiempo la convierte en aviso ("captura no disponible"), no en fallo del
  paso (edge case de la spec).

## R-36 · Métricas

- **Arranque (FR-018)**: el coordinador anota el instante antes de lanzar el hijo; el hijo anota
  el instante en que se cumplen las dos condiciones de "interfaz completa": existen los cinco
  paneles de `shell.rs` con `ComputedNode` de tamaño no nulo **y** se recibió la primera captura
  de la ventana (prueba de que un frame se presentó con ellos). Se informa el tiempo desde el
  lanzamiento del proceso (incluye cargar las bibliotecas dinámicas de `dev`) y no incluye
  compilar: el coordinador compila antes de medir.
- **FPS (FR-019)**: el escenario prepara la escena (Planeta seleccionado, todas las tarjetas
  desplegadas), espera 1 s de calentamiento y mide durante 5 s contando frames y tiempo real
  (`FrameCount` y `Instant`), sin capturas en el intervalo. Se informa la media y el peor segundo.
- **Veredicto (A-5)**: arranque ≤ 3 s ✔, ≤ 6 s ⚠, > 6 s ✘; FPS ≥ 60 ✔, ≥ 30 ⚠, < 30 ✘. El
  máximo aceptable del arranque y de los FPS no está en la constitución; estos son los propuestos
  (ratificados por RD, constitución D-16).
- **Rationale**: medir con el propio motor evita cronometrar a ojo; contar frames reales es más
  fiable que leer el FPS suavizado de `DiagnosticsStore`.

## R-37 · Informe

- **Decision**: cada hijo escribe `resultado.json` en su carpeta; el coordinador escribe
  `informe.json` (estructurado, FR-015) e `informe.txt` (lo mismo que imprime, FR-014). Carpeta:
  `dragon/target/harness/<AAAA-MM-DD_HH-MM-SS>_<conjunto>/`, con una subcarpeta por escenario para
  sus capturas, y un enlace o copia `dragon/target/harness/ultimo/` a la última ejecución.
  `dragon/target/` ya está fuera del control de versiones (FR-017).
- **Formato de las líneas**: `✔ H1.2  Escribir "1,5" en posición X del Cubo` /
  `✘ H2.4  …  esperado: X = 0.00  obtenido: X = 3.21  captura: …/H2.4.png` /
  `– H3.5  …  no automatizado: <motivo>`.
- **Serialización**: `serde` + `serde_json`, ya presentes en el árbol de dependencias de Bevy (no
  añaden compilación nueva).

## R-38 · Compilación y comando (principio III, FR-023, FR-025)

- **Decision**:
  - Crate `dragon/crates/dragon_harness` (binario), dependencia de `dragon_editor`; con una
    característica `dev` que activa `dragon_editor/dev` (Bevy enlazado dinámicamente, comparte la
    biblioteca ya compilada por `cargo dev`).
  - Alias en `dragon/.cargo/config.toml`: `harness = "run -p dragon_harness --features dev --"`.
  - `dragon_editor` **no** depende del arnés: `cargo dev` sigue compilando solo el editor, y un
    cambio en el editor solo recompila el arnés cuando se ejecuta el arnés.
  - `cargo distrib` (`-p dragon_editor --release`) no incluye el arnés.
- **Rationale**: FR-023 y FR-025 por construcción. SC-007 se comprueba midiendo la recompilación
  del editor antes y después (hoy ~4,7 s).
- **Alternatives considered**: módulo dentro de `dragon_editor` detrás de una característica
  (mezcla código de pruebas con el editor y lo recompila al tocar el arnés).

## R-39 · Pasos que no se automatizan de forma fiable

- **H3.5** ("con el panel de poca altura, la rueda desplaza el Inspector"): **sí se automatiza**:
  el arnés puede cambiar la resolución de la ventana (`Window::resolution`) a una altura pequeña,
  desplegar todas las tarjetas y comprobar que `ScrollPosition` del Inspector cambia con la rueda.
- **H2.7** ("al arrancar, `Ctrl+Z` no hace nada y no hay errores en consola"): se automatiza
  comprobando que `undo_len() == 0` y que no cambió ningún `Transform`; los errores de consola se
  cubren capturando el registro con un `tracing` layer del arnés que cuenta eventos de nivel
  `ERROR`/`WARN` durante el paso.
- **SC-001 de la 002** ("mover el Cubo a una posición exacta escribiendo en < 10 s"): mide a una
  persona, no al editor; queda **no automatizado** con ese motivo.
- Resultado: como máximo 1 paso "no automatizado" (cumple SC-001 de esta spec, ≤ 2).
