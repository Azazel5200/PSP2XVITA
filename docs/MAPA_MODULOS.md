# Mapa de módulos para PSP2XVita

Fuente auditada: NativeRes commit 944e556cea317bf112043ba3bf8bc06460647f9b.

## Flujo real

1. El juego PSP escribe y encola display lists.
2. psp/main.rs intercepta las llamadas GE y de presentación.
3. Los eventos se publican en un ring compartido.
4. Vita/capture.rs consume el ring, espera/copia VRAM y usa core::capture.
5. core::display_list recorre comandos, sublistas y control de flujo.
6. core::frame_builder construye draws, vértices, índices y recursos.
7. vita/frame_loop.rs dibuja cada frame con GXM.
8. vita/display_hooks.rs integra el resultado en el bucle de presentación de Adrenaline.
9. replay permite guardar y reproducir capturas fuera de Vita.

## Módulos que deben permanecer intactos al inicio

- vita/src/display_hooks.rs
- vita/src/frame_loop.rs
- vita/src/draw.rs
- vita/src/basic_programs.rs
- vita/src/gxm.rs
- vita/src/targets.rs
- vita/src/shaders/
- psp/src/sys.rs
- plugin/src/lib.rs

Estos módulos ya resuelven integración con Adrenaline, presentación, GXM y empaquetado. Tocarlos antes del baseline dificultaría saber qué se rompió.

## Módulos prioritarios para observación

### PSP

- psp/src/main.rs
  - hooks GE;
  - publicación de eventos;
  - sincronización;
  - identificación del juego;
  - límites de espera antes de reutilizar memoria.

- psp/src/copy.rs
  - solicitudes de VRAM;
  - copia por bloques;
  - estados de publicación y finalización.

### Core

- core/src/event_ring.rs
  - formato del ring;
  - tipos de eventos;
  - versión y direcciones compartidas.

- core/src/display_list.rs
  - recorrido de comandos;
  - sublistas;
  - CALL/RET;
  - SIGNAL/FINISH;
  - transferencias.

- core/src/capture.rs
  - máquina de captura;
  - manejo de eventos;
  - frames incompletos;
  - waits de VRAM;
  - estadísticas.

- core/src/frame_builder.rs
  - conversión de la escena capturada;
  - draws;
  - índices;
  - vértices;
  - fallback.

- core/src/vram_requests.rs
  - rangos requeridos;
  - generaciones;
  - copias completas o parciales;
  - recursos pendientes.

- core/src/psp_link.rs
  - contrato de memoria entre PSP y Vita;
  - tabla de solicitudes;
  - direcciones compartidas.

### Vita

- vita/src/capture.rs
  - thread de captura;
  - lectura del ring;
  - espera por VRAM;
  - perfilado por frame;
  - configuración de diagnósticos.

- vita/src/frames.rs
  - entrega entre captura y display;
  - frame más reciente;
  - protección contra reutilización temprana.

- vita/src/textures.rs
  - caché;
  - preparación;
  - copias;
  - trabajo diferido;
  - estadísticas.

- vita/src/recorder_thread.rs
  - trabajo de CPU ARM;
  - stream de grabación;
  - tiempo ocupado.

- vita/src/copy_thread.rs
  - trabajo de copias;
  - tiempo ocupado;
  - posible cuello de botella.

- vita/src/render_log.rs y vita/src/user_log.rs
  - registro de errores;
  - telemetría;
  - salida de diagnóstico.

## Primer punto de instrumentación

No se añadirá un hook nuevo inicialmente. Se aprovecharán los puntos de logging existentes y se documentará:

- frame ID;
- title ID;
- eventos GE;
- listas encoladas;
- stalls;
- flip;
- waits;
- bytes y rangos copiados;
- tiempo de captura;
- tiempo del ARM;
- tiempo de texturas;
- tiempo de render;
- fallback.

Si los logs existentes no permiten separar estas etapas, la primera modificación será una ampliación del logger, no del renderer.

## Direcciones y contrato compartido

NativeRes usa constantes compartidas para el ring y las solicitudes de VRAM. No se copiarán a ciegas:

- RING_ADDRESS;
- VRAM_REQUESTS_ADDRESS;
- VRAM_COPY_ADDRESS;
- MAGIC;
- VERSION;
- tamaño y alineación de las estructuras.

PSP2XVita deberá registrar estas constantes por commit y validarlas contra Adrenaline 8.1 antes de modificarlas.

## Primeras ramas de trabajo

- main: documentación y estado estable.
- baseline/nativeres-944e556: copia de referencia sin modificaciones.
- phase0/log-observation: ampliación de logs.
- phase0/psp-test-app: escenas controladas PSP.
- phase1/replay: captura y reproducción.

No se mezclará una optimización de rendimiento con un cambio de compatibilidad en el mismo commit.

## Resultado esperado de esta auditoría

La base NativeRes ya tiene la arquitectura que necesitamos. El trabajo propio inicial no es crear otro renderer, sino:

1. congelar el baseline;
2. hacer observables sus etapas;
3. separar fallos heredados de fallos propios;
4. crear pruebas controladas;
5. modificar un módulo por vez.
