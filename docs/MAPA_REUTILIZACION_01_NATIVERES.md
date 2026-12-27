# Mapa de reutilización 01 — NativeRes hacia PSP2XVita

## Objetivo

Definir qué partes de NativeRes pueden servir como base, cuáles deben adaptarse y cuáles solo se consultan como referencia.

## Estado legal y técnico

NativeRes declara GPL-3.0-or-later en sus crates principales. PSP2XVita también usa GPL-3.0-or-later en su planificación inicial.

Esto no significa copiar todo automáticamente. Antes de incorporar código se debe:

- conservar avisos;
- conservar historial o atribución;
- revisar dependencias;
- registrar el commit de origen;
- documentar cambios;
- comprobar que no se mezcle código con licencia incompatible.

GePatch y GePatchUltra se mantienen como referencias separadas hasta revisar archivo por archivo sus licencias y compatibilidad.

## Mapa principal

| NativeRes | PSP2XVita | Acción |
|---|---|---|
| core/src/event_ring.rs | core/protocol/event_ring.rs | reutilizar concepto y pruebas; revisar nombres/versionado |
| core/src/psp_link.rs | core/protocol/psp_link.rs | adaptar direcciones y contrato |
| core/src/vram_requests.rs | core/memory/vram_requests.rs | reutilizar estructura; añadir logs PSP2XVita |
| core/src/capture.rs | core/capture/capture.rs | reutilizar por etapas; conservar fallback |
| core/src/display_list.rs | core/capture/display_list.rs | reutilizar parser y pruebas |
| core/src/frame_builder.rs | core/frame/frame_builder.rs | reutilizar modelo; revisar límites |
| core/src/frame.rs | core/frame/frame.rs | reutilizar representación; documentar tamaño |
| core/src/texture_cache.rs | core/resources/texture_cache.rs | reutilizar después del MVP mínimo |
| core/src/game_quirks.rs | game_profiles/engine_rules.rs | convertir decisiones en perfiles declarativos |
| vita/src/capture.rs | vita/capture.rs | adaptar hilos, logs y memoria |
| vita/src/copy_thread.rs | vita/workers/copy.rs | reutilizar patrón de worker |
| vita/src/recorder_thread.rs | vita/workers/recorder.rs | reutilizar patrón, medir afinidad |
| vita/src/textures.rs | vita/resources/textures.rs | integrar después de captura |
| vita/src/frame_loop.rs | vita/renderer/frame_loop.rs | adaptar presentación y fallback |
| vita/src/display_hooks.rs | vita/integration/display_hooks.rs | validar Adrenaline 8.1 antes de usar |
| vita/src/draw.rs | vita/renderer/draw.rs | adaptar shaders y GXM |
| vita/src/render_log.rs | vita/logging/render_ring.rs | reutilizar concepto de ring en RAM |
| vita/src/user_log.rs | vita/logging/boot_log.rs | reutilizar concepto de log de arranque |
| vita/src/frames.rs | vita/frame_queue.rs | reutilizar triple buffer |
| psp/src/main.rs | psp/hooks.rs | adaptar hooks y protocolo |
| psp/src/copy.rs | psp/vram_copy.rs | adaptar copias y generaciones |
| plugin/src/lib.rs | plugin/start.rs | adaptar carga e integración |
| replay/ | replay/ | priorizar como banco de pruebas |
| shadercompiler/ | tools/shadercompiler/ | usar cuando el renderer base esté definido |

## Orden de incorporación

### Grupo A — base sin render

- protocolo;
- event ring;
- logs;
- configuración;
- replay sintético.

### Grupo B — observación PSP

- hooks;
- display lists;
- sincronización;
- framebuffers;
- copia VRAM.

### Grupo C — captura ARM

- captura;
- frame builder;
- frame queue;
- workers;
- métricas.

### Grupo D — renderer

- targets;
- texturas;
- draw;
- shaders;
- presentación;
- fallback.

### Grupo E — compatibilidad

- quirks;
- perfiles;
- filtros;
- opciones por juego.

## Módulos que no deben tocarse al principio

- ejecución original del juego;
- llamada original de cada hook;
- semántica del GE;
- rutas de salida de Adrenaline;
- savestates;
- filtros;
- reglas específicas de juegos.

Primero deben observarse y tener logs.

## Dependencias entre módulos

~~~text
protocol
  -> psp_hooks
  -> vram_copy
  -> capture
  -> frame_builder
  -> frame_queue
  -> renderer
  -> profiles
~~~

Logging observa todos los módulos. Replay consume el protocolo y los resultados de captura, pero no depende del renderer Vita.

## Adaptaciones obligatorias

### Direcciones

No copiar direcciones compartidas sin validar Adrenaline 8.1 y el área libre.

### ABI

Los NIDs y firmas deben verificarse contra el entorno objetivo. Un hook fallido debe poder desactivarse sin detener Adrenaline.

### Memoria

Los tamaños de Frame, triple buffer, staging, targets y stacks deben calcularse y registrarse.

### Threads

Prioridad y afinidad de NativeRes son datos de referencia, no valores finales. Se deben medir en la Vita objetivo.

### Renderer

El renderer depende de GXM, shaders, targets y fences. No se debe incorporar junto con el parser en el primer commit.

## Primer commit de código previsto

El primer commit funcional no incluirá todavía todos los módulos de NativeRes. Debe contener únicamente:

- protocolo mínimo;
- logger en RAM;
- configuración;
- pruebas de estructuras;
- fallback desactivado;
- replay sintético.

El segundo grupo incorporará captura y hooks con renderer todavía apagado.

## Criterio de reutilización

Un módulo se reutiliza cuando:

- su función está entendida;
- la licencia está documentada;
- su interfaz está aislada;
- tiene pruebas;
- tiene logs;
- tiene fallback;
- no exige copiar una dependencia completa sin necesidad.

## Resultado

PSP2XVita no será una copia ciega de NativeRes. Será una integración modular basada en sus partes comprobadas, con contratos propios, perfiles separados y validación progresiva.
