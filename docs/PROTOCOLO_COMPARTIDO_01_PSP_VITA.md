# Protocolo compartido 01 — contrato PSP/Vita

## Objetivo

Definir una interfaz estable entre el hook PSP, la captura ARM, el gestor de VRAM y el renderer. El protocolo debe detectar incompatibilidades y nunca consumir datos incompletos como si fueran válidos.

## Regla de compatibilidad

Todo bloque compartido debe incluir:

- magia;
- versión mayor;
- versión menor;
- tamaño de estructura;
- secuencia;
- estado;
- checksum o validación equivalente cuando sea necesario.

Una versión desconocida debe activar fallback, no intentar interpretar la estructura a la fuerza.

## Bloques principales

### Encabezado del canal

~~~text
magic
protocol_major
protocol_minor
header_size
producer_sequence
consumer_sequence
feature_flags
error_flags
~~~

Funciones:

- identificar que el canal pertenece a PSP2XVita;
- rechazar memoria vieja;
- anunciar capacidades;
- indicar pérdida, timeout o desactivación.

### Evento PSP

~~~text
sequence
frame_id
event_type
flags
arg0
arg1
arg2
arg3
timestamp
~~~

Tipos iniciales:

- LIST_ENQUEUE;
- LIST_ENQUEUE_HEAD;
- STALL_UPDATE;
- FRAMEBUFFER_FLIP;
- GE_SYNC;
- GE_SAVE_CONTEXT;
- GE_RESTORE_CONTEXT;
- GE_STATE;
- CALLED_LIST;
- ERROR.

### Solicitud de VRAM

~~~text
sequence
generation
offset
size
flags
status
~~~

Estados:

- REQUESTED;
- COPYING;
- READY;
- STALE;
- FAILED;
- TIMEOUT.

La generación debe avanzar cuando cambia el conjunto de rangos o cuando se invalida una copia.

### Resultado de copia

~~~text
generation
range_count
bytes_copied
first_failed_address
copy_time_us
status
~~~

El lado Vita solo puede leer un rango como válido si la generación copiada cubre completamente la solicitud.

## Estado de frame

~~~text
frame_id
psp_sequence_first
psp_sequence_last
capture_state
resource_state
build_state
render_state
fallback_code
integrity_flags
~~~

Estados de captura:

- NEW;
- CAPTURING;
- WAITING_VRAM;
- CAPTURED_PARTIAL;
- CAPTURED_COMPLETE;
- LOST_EVENTS;
- INVALID.

Estados de construcción:

- NOT_STARTED;
- BUILDING;
- READY;
- LIMIT_REACHED;
- INVALID.

Estados de render:

- NOT_STARTED;
- WAITING_RESOURCES;
- RENDERING;
- PRESENTED;
- GPU_LATE;
- FALLBACK;
- RETIRED.

## Flags de integridad

- NO_LOST_EVENTS;
- ALL_LISTS_FINISHED;
- ALL_VRAM_READY;
- POINTERS_VALID;
- LIMITS_NOT_REACHED;
- GE_STATE_VALID;
- RESOURCES_GENERATION_MATCH;
- GXM_RESOURCES_VALID.

Un frame solo puede publicarse como completo si todos los flags requeridos están activos.

## Lectura segura

El productor debe:

1. marcar el bloque como WRITING;
2. escribir el contenido;
3. publicar tamaño y generación;
4. ejecutar la barrera necesaria;
5. marcar READY;
6. incrementar la secuencia.

El consumidor debe:

1. leer la secuencia;
2. rechazar estados WRITING;
3. validar tamaño;
4. validar generación;
5. leer el contenido;
6. volver a comprobar secuencia;
7. aceptar o marcar inconsistencia.

## Política de pérdida

Si se pierde un evento:

- registrar la primera y última secuencia perdida;
- asociar la pérdida al frame;
- impedir que el frame sea COMPLETE;
- intentar recuperar en el siguiente framebuffer flip;
- seleccionar fallback;
- conservar el contador global.

No se deben inventar eventos faltantes.

## Política de timeout

Cada timeout debe indicar:

- módulo que esperaba;
- frame;
- generación;
- dirección o recurso;
- tiempo esperado;
- tiempo real;
- acción tomada.

Acciones posibles:

- continuar parcialmente;
- usar último recurso válido;
- presentar framebuffer original;
- descartar frame;
- desactivar renderer.

## Feature flags

El protocolo debe anunciar capacidades, por ejemplo:

- EVENT_RING_V1;
- VRAM_RANGES;
- GE_STATE_CAPTURE;
- FRAME_REPLAY;
- TEXTURE_GENERATIONS;
- GXM_NATIVE_2X;
- FALLBACK_ORIGINAL;
- TRACE_LOGGING.

El consumidor solo habilita una función si el productor declara compatibilidad.

## Versionado

Cambios compatibles:

- añadir flags desconocidos;
- añadir contadores al final de una estructura;
- ampliar tipos de log si el tamaño se anuncia.

Cambios incompatibles:

- cambiar significado de un campo;
- cambiar unidades;
- mover campos sin cambiar versión;
- reutilizar un código de estado;
- reducir alineamiento requerido.

## Contrato con replay

Cada frame exportado para replay debe incluir:

- encabezado de protocolo;
- eventos;
- rangos VRAM;
- generaciones;
- estado GE;
- recursos;
- frame builder;
- métricas;
- fallback.

El replay debe poder reproducir también frames incompletos y errores. Reproducir solo frames perfectos ocultaría los problemas que buscamos resolver.

## Logs del protocolo

Eventos mínimos:

- PROTOCOL_INIT;
- PROTOCOL_VERSION_OK;
- PROTOCOL_VERSION_FAIL;
- EVENT_LOST;
- VRAM_REQUEST;
- VRAM_READY;
- VRAM_TIMEOUT;
- FRAME_PARTIAL;
- FRAME_COMPLETE;
- FRAME_PUBLISHED;
- FRAME_PRESENTED;
- FALLBACK_SELECTED;
- PROTOCOL_SHUTDOWN.

## Pruebas sintéticas

1. productor y consumidor con secuencia normal;
2. productor que se reinicia;
3. consumidor retrasado;
4. estructura con tamaño menor;
5. versión incompatible;
6. generación VRAM atrasada;
7. secuencia modificada durante lectura;
8. frame con evento perdido;
9. fallback y recuperación;
10. cierre y reinicio del canal.

## Resultado

El protocolo compartido queda separado de los módulos de renderer. Esto permite cambiar el parser, el worker ARM o GXM sin modificar la semántica de comunicación ni la detección de errores.
