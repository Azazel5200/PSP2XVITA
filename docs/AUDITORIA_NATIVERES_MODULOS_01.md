# Auditoría NativeRes 01 — mapa de módulos y flujo funcional

Fecha: 2026-12-27
Repositorio auditado: Divi-0/adrenaline-native-res
Commit funcional de referencia: 944e556cea317bf112043ba3bf8bc06460647f9b

## Resultado general

NativeRes no es un único parche. Es un workspace Rust de seis piezas:

| Capa | Crate o carpeta | Función | Prioridad |
|---|---|---|---|
| Contrato gráfico | core | interpreta display lists, estado GE, memoria, texturas y frame | crítica |
| Lado PSP | psp | hooks GE, ring y copias VRAM | crítica |
| Lado Vita | vita | captura, renderer GXM, presentación, memoria y logs | crítica |
| Carga | plugin | módulo taiHEN que enlaza el renderer | crítica |
| Pruebas PC | replay | abre dumps, rasteriza y compara frames | alta |
| Herramientas | shadercompiler | compila variantes de shaders GXM | posterior |

El workspace declara estos miembros en Cargo.toml:

- core
- vita
- plugin
- psp
- replay
- shadercompiler

## Flujo real de un frame

1. El juego llama funciones del GE PSP.
2. psp/src/main.rs intercepta las llamadas, conserva la función original y
   registra eventos.
3. El lado PSP escribe en el ring compartido no cacheado.
4. psp/src/copy.rs atiende solicitudes de rangos VRAM y publica el resultado.
5. vita/src/capture.rs consume eventos, camina las display lists y construye
   un Frame mediante nativeres-core.
6. core/src/capture.rs coordina listas, estado GE, memoria, texturas, VRAM,
   stalls, sincronización y final de frame.
7. core/src/frame.rs y frame_builder.rs construyen la representación de draws.
8. vita/src/frame_loop.rs espera el frame, prepara texturas/targets y dibuja.
9. vita/src/gxm.rs, draw.rs, programs.rs y shaders ejecutan la segunda pasada
   en la GPU Vita.
10. display_hooks.rs presenta la imagen NativeRes en lugar de la imagen PSP
    normal cuando la ruta lo permite.
11. vita/src/log.rs y render_log.rs exportan diagnóstico; render_stats.rs
    registra rendimiento.

## Módulos críticos que debemos auditar primero

### Grupo A — integración PSP

- psp/src/main.rs
  - NIDs y hooks de enqueue/head/stall/framebuffer/draw sync/list sync.
  - conservación de llamadas originales.
  - espera opcional del lado Vita antes de que el juego reutilice memoria.
  - identificación del Title ID.
- psp/src/copy.rs
  - métodos de copia VRAM;
  - detección de rangos modificados;
  - solicitudes Vita;
  - timeout y verificación;
  - sincronización antes de caminar listas.
- core/src/event_ring.rs
  - protocolo, secuencias, eventos, estado GE y tamaños binarios.
- core/src/psp_link.rs
  - tabla de solicitudes VRAM, dirección compartida y métodos de copia.

### Grupo B — captura y modelo gráfico

- core/src/capture.rs
  - máquina de estados de captura;
  - listas pendientes;
  - stall;
  - VRAM;
  - frames completos/parciales;
  - límites y fallback.
- core/src/display_list.rs
  - control de flujo GE;
  - CALL/RET/JUMP;
  - límites y detección de loops.
- core/src/ge_state.rs y ge_context.rs
  - estado persistente del GE;
  - save/restore;
  - matrices y registros.
- core/src/memory.rs
  - traducción de RAM/VRAM y mirrors;
  - lecturas seguras;
  - memoria PSP mapeada.
- core/src/frame.rs y frame_builder.rs
  - representación de draws;
  - vértices, índices, transformaciones, texturas y límites.
- core/src/vram_requests.rs
  - rangos, generaciones, stale, spans y prefetch.
- core/src/game_quirks.rs
  - excepciones por Title ID.

### Grupo C — renderer Vita

- vita/src/plugin.rs
  - espera de Adrenaline;
  - creación de hilos;
  - arranque de captura y display.
- vita/src/capture.rs
  - hilo de captura;
  - lectura de RAM PSP;
  - copias;
  - sincronización;
  - configuración de diagnóstico.
- vita/src/frame_loop.rs
  - espera y selección de frame;
  - renderizado;
  - texturas;
  - targets;
  - timing;
  - frame rate.
- vita/src/display_hooks.rs
  - sustitución de la imagen presentada;
  - integración con el ciclo de pantalla de Adrenaline.
- vita/src/gxm.rs, draw.rs, programs.rs, shaders.rs
  - API GXM y shaders.
- vita/src/gpu_memory.rs, gpu_textures.rs, arenas.rs
  - asignación y mapeo de memoria GPU.
- vita/src/log.rs, render_log.rs y render_stats.rs
  - logs persistentes, progreso y métricas.

### Grupo D — pruebas

- replay/src/dump_file.rs
  - lectura de dumps de memoria/frame.
- replay/src/main.rs
  - herramienta de replay/rasterizado.
- replay/src/compare.rs
  - comparación de imágenes.
- replay/src/raster.rs
  - rasterizador PC.
- replay/src/trace.rs, frag_stats.rs y plane_check.rs
  - diagnóstico y análisis de resultados.

## Módulos que no debemos tocar al inicio

Se dejan fuera de la primera integración hasta que el renderer base compile y
pase sus pruebas:

- draw_ahead.rs;
- early_frame.rs y early_palettes.rs;
- módulos de experimentos y medición;
- opciones gráficas adicionales;
- filtros;
- shaders nuevos;
- game_quirks, salvo el perfil inicial;
- herramientas de shadercompiler.

No son irrelevantes, pero aumentan el área de fallo antes de tener una línea
base funcional.

## Qué reutilizamos de PSP2XVita

Nuestro núcleo portátil no reemplaza inmediatamente a nativeres-core. Se
conservará como laboratorio de contratos, logs y validación, pero no se
conectará al renderer hasta demostrar una necesidad concreta.

Se trasladarán gradualmente:

- perfiles por Title ID;
- matriz de compatibilidad;
- estados de fallback;
- códigos de diagnóstico;
- exportación de dumps;
- métricas unificadas;
- documentación de cambios;
- pruebas específicas de MTX Mototrax.

## Dependencias de compilación observadas

NativeRes requiere:

- Rust nightly fijado en el Dockerfile;
- VitaSDK;
- PSPDev;
- targets armv7-sony-vita-newlibeabihf y mipsel-sony-psp;
- build-std para targets tier-3;
- Docker como entorno reproducible recomendado;
- libshacccg.suprx en la máquina Vita para compilar shaders nuevos.

El script scripts/build.sh realiza, en orden:

1. cargo test de nativeres-core;
2. build del replay PC;
3. regresión del replay;
4. build del plugin;
5. shadercompiler opcional.

Esto define la primera prueba externa que debemos reproducir antes de modificar
el código.

## Riesgos detectados

- NativeRes ya tiene muchas optimizaciones y quirk por juego; cambiar el núcleo
  puede romper juegos que hoy funcionan.
- El ring tiene direcciones y tamaños binarios que deben conservarse de forma
  exacta entre PSP y Vita.
- El renderer depende de GXM, shaders compilados y límites de memoria.
- El README reconoce caídas de FPS y cuadros incorrectos en algunos juegos.
- Una integración parcial puede compilar pero fallar al sincronizar VRAM.
- Nuestros contratos experimentales no son compatibles automáticamente con el
  protocolo NativeRes.

## Orden recomendado

1. Congelar la referencia NativeRes.
2. Reproducir core/replay en PC.
3. Auditar el grupo A.
4. Auditar el grupo B.
5. Auditar el grupo C.
6. Integrar primero sin cambios de renderer.
7. Añadir logs/perfiles de PSP2XVita.
8. Ejecutar MTX Mototrax como primer perfil.
9. Medir antes de cambiar filtros o CPU ARM.

## Licencia

La licencia raíz contiene el texto GPL versión 3 y los Cargo.toml auditados
declaran GPL-3.0-or-later para core, psp, vita, plugin, replay y
shadercompiler. PSP2XVita también declara GPL-3.0-or-later.

La integración debe conservar avisos de autoría, licencia y modificaciones.
Antes de publicar código combinado se revisará el alcance exacto de los avisos
y de cada dependencia.

## Conclusión

La base funcional que necesitamos existe. El trabajo pendiente no es crear un
renderer desde cero, sino reproducirlo, auditarlo por capas, preservar su
compatibilidad y colocar encima las mejoras de PSP2XVita de forma modular.
