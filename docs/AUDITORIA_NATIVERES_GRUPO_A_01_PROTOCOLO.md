# Auditoría NativeRes Grupo A — protocolo PSP, hooks y VRAM

Fecha: 2026-12-27
Referencia: Divi-0/adrenaline-native-res, rama main

## Conclusión

El Grupo A es funcional y reutilizable. No debemos reemplazarlo con el
protocolo experimental de PSP2XVita durante la primera integración.

La arquitectura real es:

- un escritor PSP;
- un lector Vita;
- memoria compartida no cacheada;
- eventos con secuencia;
- solicitudes VRAM por generaciones;
- espera opcional del PSP para evitar que el juego reutilice memoria antes de
  que Vita termine de leerla.

## Event ring

Archivo auditado: core/src/event_ring.rs
SHA: 5b041c378c67f5afec9a8519c067cb94d79ff843

Constantes confirmadas:

- MAGIC: 0x50534E52;
- VERSION: 7;
- CAPACITY: 100 eventos;
- RING_ADDRESS: 0xABCD_F000;
- RawEvent: 32 bytes;
- RingHeader: 64 bytes.

El ring implementa un patrón single-writer/single-reader:

1. PSP escribe el evento en events[write_count % CAPACITY].
2. El evento contiene la secuencia write_count.
3. PSP incrementa write_count después de escribir.
4. Vita conserva vita_handled y procesa en orden.
5. Si Vita queda más de 100 eventos atrás, se detecta pérdida por secuencia o
   por distancia entre contadores.

Eventos principales:

- LIST_ENQUEUE;
- LIST_ENQUEUE_HEAD;
- STALL_UPDATE;
- FRAMEBUFFER_FLIP;
- GE_SYNC;
- GE_SAVE_CONTEXT;
- GE_RESTORE_CONTEXT;
- GE_STATE;
- CALLED_LIST.

El protocolo incluye más que llamadas de dibujo. También transporta estado GE,
matrices, contexto, Title ID y sincronización.

### Hallazgo importante

El evento GE_STATE se solicita después de una nueva sesión y después de una
captura incompleta. Esto permite recuperar registros/matrices que un savestate
puede restaurar en RAM sin que el juego vuelva a enviarlos.

### StallMerge

NativeRes no registra indefinidamente cada cambio de stall cuando Vita está
atrasada. Con MERGE_BEHIND = 8 conserva el último stall relevante de una lista,
porque los anteriores quedan superados por la nueva frontera.

Esto evita que juegos con muchos stall updates saturen el ring. No debe
eliminarse sin una medición equivalente.

## Hooks PSP

Archivo auditado: psp/src/main.rs
SHA: a452fb876811d684025051f674faba456abb3d6e

Hooks observados:

- sceGeListEnQueue;
- sceGeListEnQueueHead;
- sceGeListUpdateStallAddr;
- sceDisplaySetFrameBuf;
- sceGeDrawSync;
- sceGeListSync;
- sceGeSaveContext;
- sceGeRestoreContext.

También localiza sceGeGetCmd y sceGeGetMtx para responder solicitudes de
estado GE.

Regla de seguridad central:

- cada hook llama primero a la función original;
- registra el evento después;
- no reescribe la display list en el lado PSP;
- el juego conserva la ruta de renderizado original.

El PSP plugin también:

- obtiene el Title ID desde UMD_DATA.BIN o PARAM.SFO;
- usa accesos volatile a las estructuras compartidas;
- puede esperar a Vita después de un sync GE;
- tiene timeout para no bloquear indefinidamente al juego;
- limpia cachés al instalar hooks;
- tiene panic handler que publica un código de error.

Los NID observados están dirigidos a firmware PSP 6.61. No deben suponerse
universales fuera de esa configuración.

## Enlace VRAM

Archivo auditado: core/src/psp_link.rs
SHA: 7a0a1bbe568e4c2de4f763d64bc07f94b9f701e6

Direcciones compartidas observadas:

- VRAM_REQUESTS_ADDRESS: 0xABCD_FD00;
- VRAM_COPY_ADDRESS: 0xABE0_0000;
- VRAM_COPY_CACHED_ADDRESS: 0x0BE0_0000;
- VRAM_UNCACHED: 0x4400_0000;
- VRAM_CACHED: 0x0400_0000.

La tabla compartida separa claramente responsabilidades:

Vita escribe:

- range_count;
- generation;
- ranges;
- recent_mask;
- spans y opciones de copia.

PSP escribe:

- copied_generation;
- last_copy_us;
- copy_method;
- errores;
- cambios encontrados;
- resultados de probes;
- estado de hold;
- frame que todavía está leyendo el copy.

La regla de consumo es correcta: Vita no decodifica una nueva generación VRAM
hasta que copied_generation confirma que el PSP terminó las copias.

## Copias VRAM

Archivo auditado: psp/src/copy.rs
SHA: 3efbeeb9e09b0569e053ef46b972a8ad18d6cb6d

La copia no es un memcpy único. Incluye:

- copia completa de rangos nuevos;
- comprobación de bloques modificados;
- refresco progresivo;
- métodos alternativos DMA, palabras, cacheada, unrolled, VFPU y memcpy;
- probes de corrección/rendimiento;
- copias al enqueue, stall y sync;
- timeout y verificación opcional;
- hold cuando la GPU Vita todavía usa datos del copy.

Esto es especialmente importante porque el PSP emulator no expone a Vita
directamente toda la VRAM PSP. El PSP puede leerla y la copia al área compartida.

## Riesgos de integración

1. Cambiar MAGIC, VERSION, tamaños o direcciones rompe PSP/Vita.
2. Cambiar el orden de escritura del ring puede producir eventos corruptos.
3. Eliminar volatile o writeback puede dejar datos invisibles por caché.
4. Quitar el wait_for_vita permite que el juego sobrescriba listas antes de
   que Vita las camine.
5. Quitar el hold VRAM permite que una copia cambie mientras la GPU todavía
   dibuja un frame anterior.
6. Cambiar NIDs requiere revisar firmware y Adrenaline objetivo.
7. Añadir perfiles al ring sin ampliar su capacidad debe hacerse sin afectar el
   layout binario.

## Qué reutilizar directamente

Para la primera integración:

- event_ring.rs;
- psp_link.rs;
- psp/src/main.rs;
- psp/src/copy.rs;
- core/src/vram_requests.rs;
- las primitivas de sincronización y hold.

## Qué añadir alrededor

PSP2XVita puede agregar sin romper el protocolo:

- un perfil por Title ID en la capa Vita;
- códigos de fallback en logs;
- exportación de métricas;
- dumps de eventos y frame;
- contador de pérdidas separado;
- selección de renderer/filtros desde opciones;
- diagnóstico del tiempo de captura, copia y render.

## Qué no tocar todavía

- direcciones compartidas;
- tamaños de structs;
- secuencias del ring;
- algoritmo de StallMerge;
- wait_for_vita;
- hold de VRAM;
- NIDs;
- orden de hooks;
- renderer GXM.

## Próxima auditoría

El siguiente grupo es el B:

1. core/src/capture.rs;
2. display_list.rs;
3. ge_state.rs;
4. memory.rs;
5. frame_builder.rs;
6. vram_requests.rs;
7. game_quirks.rs.

Ahí se comprobará cómo el evento se convierte en una escena renderizable y
dónde insertar perfiles sin modificar la captura base.
