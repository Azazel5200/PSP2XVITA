# Auditoría NativeRes Grupo B — captura, GE, memoria y perfiles

Fecha: 2026-12-27
Referencia: Divi-0/adrenaline-native-res, rama main

## Conclusión

El Grupo B confirma que NativeRes ya implementa una reconstrucción estructurada
del GE PSP. La unidad de trabajo no es la imagen final: es la display list con
su control de flujo, el estado GE, la memoria que consulta y los recursos que
terminan en el Frame.

## Display lists

Archivo: core/src/display_list.rs
SHA: d80f21ce8594e5a2e34c1358661a722025fc38cb

DisplayList conserva:

- queue id;
- PC de ejecución;
- stall;
- OFFSET/ORIGIN por lista;
- contexto de save/restore;
- estado de PAUSE;
- stack de retorno;
- posición para reanudar.

El walker implementa:

- comandos GE;
- CALL/RET/JUMP;
- stack de retorno;
- stall y reanudación;
- FINISH/END;
- SIGNAL con pausa;
- lectura por ventanas y caché;
- listas llamadas capturadas;
- batches de PRIM;
- límite máximo de comandos;
- detección de dirección inválida;
- detección de que el juego modificó la lista mientras se caminaba.

Estados de salida:

- Stalled;
- Finished;
- Paused;
- TooManyCommands;
- BadAddress;
- GameWentOn.

Hallazgo: GameWentOn es una protección esencial. Si el juego reutiliza o
reescribe una lista mientras Vita la lee, NativeRes detiene el walk en vez de
fabricar una escena dudosa.

## Estado GE

Archivo: core/src/ge_state.rs
SHA: fb30d1e4ffbfcb91636f10a90c02a1f432386f5d

GeState mantiene:

- 256 registros GE;
- flags de categorías de estado;
- matrices de huesos, mundo, vista, proyección y textura;
- generaciones de matrices;
- iluminación;
- vertex format/layout;
- viewport y scissor;
- textura, CLUT y formato;
- framebuffer, stride y pixel format;
- depth buffer;
- blending, alpha, stencil, dither y color test;
- offset y dirección relativa;
- context save/restore.

El estado se modifica por comandos GE y puede reconstruirse también mediante
EVENT_GE_STATE. La separación entre estado persistente y draw es reutilizable
como modelo interno de PSP2XVita.

## Memoria PSP

Archivo: core/src/memory.rs
SHA: 24213cb55e9fba2fdaed7462a68cd5c671f8bf90

El contrato reconoce:

- RAM PSP: 0x08000000–0x0C000000;
- VRAM PSP: 0x04000000–0x04200000;
- scratchpad;
- mirrors/cache bits;
- conversión a dirección física;
- lecturas de u8/u16/u32/f32;
- lectura por palabras;
- muestras;
- escritura GE;
- redirección de transferencias.

place_read() comprueba que un rango sea legible antes de usarlo. Esto evita que
un puntero corrupto del juego se convierta en una lectura indefinida.

## Construcción de frame

Archivo: core/src/frame_builder.rs
SHA: 2189fc16f74884b49a49310cd30ca68e58d9c845

FrameBuilder usa arenas fijas y estructuras reutilizables para:

- índices;
- vértices;
- segmentos;
- texturas;
- draw order;
- listas directas;
- cachés;
- estadísticas de overflow;
- fallback de segmentos.

Límites visibles:

- 65.536 vértices base de Vita;
- hasta 4 veces con large-frame;
- 8.192 draws;
- 512 texturas;
- 16.384 palabras de índices;
- arena de listas directas con assert de tamaño.

El sistema no debe tratar un overflow como un frame válido. PSP2XVita deberá
exponer estos límites en logs y activar fallback si se superan.

## VRAM requests

Archivo: core/src/vram_requests.rs
SHA: 3de934277fe337dee59fec2660ad46cd877ba1bb

Parámetros relevantes:

- VRAM de 2 MiB;
- 32 rangos máximos;
- bloques de 1 KiB;
- 120 frames de conservación;
- 2 frames recientes;
- lookahead de 128 bloques;
- stale después de 16 frames;
- distrust durante 3 frames;
- refresco progresivo;
- hasta 128 spans;
- spans de hasta 1 KiB.

El plan combina:

1. rangos de texturas;
2. bloques de display lists/recursos;
3. palette pool;
4. bloques de refresco.

Una generación nueva queda pendiente hasta que el PSP confirme
copied_generation. Los bloques pueden quedar listos, pendientes, stale o
distrusted. La política evita copiar toda la VRAM por frame.

## Quirks por juego

Archivo: core/src/game_quirks.rs
SHA: 37fb0b83b37dfcae846ed7a4d55b1c6fbf9f8ad4

NativeRes ya usa funciones por Title ID para activar decisiones específicas:

- vram_direct;
- near_cut;
- narrow_targets;
- screen_in_cdram;
- repeated_lists;
- palette_pool;
- exact_blends;
- ge_positions;
- texel_shift.

No son parches arbitrarios: cada lista debe estar respaldada por pruebas,
mediciones o comparación con la imagen original.

## MTX Mototrax — primer perfil

Title ID: ULES00581

Evidencia documentada por NativeRes:

- reescribe dos bloques de display lists por frame;
- no necesita hold VRAM;
- el walk de carrera se midió alrededor de 30 FPS;
- la copia VRAM queda alrededor de 12 ms por frame en la medición citada;
- es un caso apropiado para validar captura, sincronización y rendimiento.

Esta evidencia no sustituye una prueba nuestra. El perfil inicial queda
disabled/experimental y no cambia el comportamiento común.

## Qué reutilizar

- walker de display lists;
- GeState;
- memoria PSP;
- FrameBuilder;
- VramRequests;
- game_quirks como fuente de perfiles;
- límites, estados de salida y fallback.

## Qué agregar desde PSP2XVita

- eventos de overflow con contexto de frame;
- códigos de fallback por motivo;
- dump del estado GE al fallar;
- perfil ULES00581;
- métricas separadas de walk, VRAM, build, textura y GXM;
- comparación contra framebuffer original;
- promoción de perfiles solo con evidencia reproducible.

## Riesgos

- un frame puede ser visualmente incorrecto aunque el walker termine;
- un juego puede modificar memoria después de una lectura válida;
- el límite de arenas depende de large-frame;
- VRAM stale puede parecer un error de textura;
- un quirk de Title ID no debe generalizarse;
- el perfil de NativeRes puede depender de una versión concreta de Adrenaline.

## Siguiente paso

Auditar el Grupo C: captura Vita, frame loop, display hooks, memoria GPU, GXM,
texturas, shaders, logs y estadísticas.
