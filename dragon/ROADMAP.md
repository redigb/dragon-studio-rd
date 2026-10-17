# Hoja de ruta de Dragon Studio RD

Estado real del desarrollo (principio VIII de la [constitución](../.specify/memory/constitution.md)).
Cada feature tiene su carpeta en [`specs/`](../specs) con spec, plan y tareas.

Leyenda: ✅ terminada · 🔨 en curso · ⏳ pendiente

| # | Feature | Qué entrega | Estado |
|---|---------|-------------|--------|
| 001 | [Editor base](../specs/001-editor-base/spec.md) | Ventana del editor (Jerarquía, Escena 3D, Inspector, barras), cámara orbital, selección, compilación rápida | ✅ implementada · falta probar a mano la cámara (historia 4) |
| 002 | [Inspector editable + deshacer/rehacer](../specs/002-inspector-editable/spec.md) | Editar el `Transform`, historial de deshacer/rehacer, ver todos los componentes (solo lectura) | 🔨 implementada · faltan la validación manual (historias 1–3) y las métricas de pantalla |
| 002b | Edición genérica de componentes | Editar cualquier componente vía `Reflect` (números, booleanos, textos, colores, vectores) y renombrar objetos | ⏳ |
| 003 | Escenas y proyecto | Crear/abrir proyecto, guardar y cargar escenas, separar `dragon_runtime` del editor | ⏳ |
| 004 | Herramientas en la Escena | Seleccionar con clic en el 3D, gizmos de mover/rotar/escalar, rejilla | ⏳ |
| 005 | Play / Stop en el editor | Ejecutar el juego dentro del editor y restaurar la escena al detenerlo | ⏳ |
| 006 | Exportar a Android | `dragon export android`: verificación de SDK/NDK, `cargo-ndk`, Gradle con `GameActivity`, APK/AAB | ⏳ |
| 007 | Navegador de assets | Explorar, previsualizar e importar assets con recarga en caliente | ⏳ |
| 008 | Iteración de código en caliente | Hotpatching de sistemas Rust sin reiniciar | ⏳ |
| 009 | Paneles acoplables y espacios de trabajo | Reorganizar paneles con pestañas; espacios por rol | ⏳ |
| 010 | Editor y juego en procesos separados | Comunicación por Bevy Remote Protocol (D-12) | ⏳ |

El orden puede cambiar; cualquier cambio se registra aquí con su motivo.

## Historial

- 2026-10-14 — Constitución v1.0.0 ratificada. Inicio de la feature 001.
- 2026-10-14 — Feature 001 implementada: compila en desarrollo y distribución, `clippy` y 10 pruebas
  en verde, historias 1–3 validadas con capturas. Recompilación de la biblioteca: 3,67 s (meta 3 s).
  Siguiente paso: probar la cámara a mano y empezar la 002.
- 2026-10-14 — Spec de la 002 escrita (alcance C: historias 1–3). La edición genérica pasa a una
  feature aparte (002b). Próxima sesión: `/speckit-plan` de la 002.
- 2026-10-17 — Plan de la 002 (`plan.md`, `research.md`, `data-model.md`, contrato del historial,
  `quickstart.md`). RD aceptó que deshacer dentro de un campo sea de un solo nivel (Bevy 0.20 no
  tiene deshacer de texto). Tareas generadas (35).
  Siguiente paso: validar la cámara de la 001 (T001) y `/speckit-implement` de la 002.
- 2026-10-17 — Feature 002 implementada: compila, `fmt` y `clippy` limpios, 29 pruebas en verde,
  y el editor arranca sin avisos. Recompilación incremental: 7,2–7,7 s, dentro del máximo pero
  fuera de la meta de 3 s (regresión respecto de la 001; propuesta en el quickstart de la 002).
  Pendiente de RD: validar a mano las historias 1–3 de la 002 y la cámara de la 001, y medir FPS
  y arranque.
