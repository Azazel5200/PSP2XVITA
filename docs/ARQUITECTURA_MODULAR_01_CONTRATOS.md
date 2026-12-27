# Arquitectura modular 01 — contratos de la primera implementación

## Objetivo

Definir fronteras estables entre captura, memoria, construcción, renderer, logs y fallback antes de escribir código de Vita.

## Regla central

Cada módulo debe tener una responsabilidad única y una salida verificable. Ningún módulo debe depender de detalles internos de otro mediante punteros globales sin un contrato explícito.

## Flujo

~~~text
PSP hooks
   -> EventRing
   -> Capture
   -> VramManager
   -> FrameBuilder
   -> FrameQueue
   -> RendererGxm
   -> Present/Fallback
   -> Logging
~~~

Logging observa todos los módulos, pero no debe controlar el flujo normal del renderer.

## Módulos

### psp_hooks

Responsabilidad:

- instalar hooks;
- llamar siempre a la función original;
- publicar eventos;
- exponer solicitudes de copia;
- aplicar esperas acotadas;
- registrar instalación y errores.

No debe:

- construir escenas Vita;
- llamar a GXM;
- escribir archivos en cada hook;
- bloquear indefinidamente al juego.

Salida:

- eventos con secuencia;
- datos de framebuffer;
- estado de sincronización;
- contadores de pérdida y timeout.

### event_ring

Responsabilidad:

- transportar eventos PSP-Vita;
- garantizar secuencias;
- detectar sobreescritura;
- validar magia y versión;
- publicar métricas de lectura.

Contrato mínimo:

- magic;
- version;
- write_count;
- read_count;
- event_sequence;
- event_type;
- args;
- lost_events.

### vram_manager

Responsabilidad:

- registrar rangos solicitados;
- asignar generaciones;
- saber qué bloques están listos;
- detectar stale;
- informar espera o timeout;
- entregar vistas válidas al parser y a las texturas.

Cada lectura debe responder:

- Ready;
- Pending;
- Invalid;
- TimedOut.

No debe devolver silenciosamente memoria incompleta.

### capture

Responsabilidad:

- consumir eventos;
- recorrer listas;
- mantener estado GE;
- procesar CALL, RET, JUMP, SIGNAL, FINISH y stall;
- solicitar VRAM;
- generar estadísticas;
- cerrar un frame.

No debe:

- llamar directamente a GXM;
- decidir qué filtro aplicar;
- escribir en almacenamiento;
- asumir que todo frame está completo.

Salida:

- frame parcial o completo;
- estado de integridad;
- lista de recursos;
- razones de fallback;
- métricas de captura.

### frame_builder

Responsabilidad:

- convertir estado GE capturado a una representación independiente;
- generar vértices, índices, draw descriptors, texturas y cámaras;
- respetar límites;
- marcar truncamiento;
- conservar datos necesarios para replay.

No debe:

- leer PSP directamente;
- esperar indefinidamente VRAM;
- presentar imagen;
- ocultar errores de capacidad.

### frame_queue

Responsabilidad:

- transferir frames entre captura y presentación;
- mantener triple buffer o equivalente;
- publicar el más reciente válido;
- informar frames retenidos y descartados;
- proteger el lifetime de recursos.

Regla:

Un frame publicado no se puede modificar hasta que el display thread confirme que terminó de usarlo.

### renderer_gxm

Responsabilidad:

- convertir descriptores a recursos GXM;
- preparar targets;
- ejecutar escenas;
- presentar a 960x544;
- informar tiempos y errores;
- liberar recursos solo después de la fence correspondiente.

No debe:

- modificar eventos PSP;
- reinterpretar silenciosamente un frame incompleto;
- activar filtros cuando el modo base está fallando.

### fallback

Responsabilidad:

- elegir la imagen segura;
- explicar el motivo;
- conservar el último frame válido;
- volver automáticamente al renderer cuando sea seguro.

Prioridad:

1. frame nativo reconstruido completo;
2. frame nativo anterior válido;
3. framebuffer original de Adrenaline;
4. presentación segura sin renderer.

Cada selección debe producir un código de fallback.

### logging

Responsabilidad:

- registrar eventos en RAM;
- mantener niveles;
- correlacionar frames;
- exportar bajo solicitud;
- no bloquear el hilo de presentación.

No debe:

- depender del almacenamiento;
- ejecutar formateo pesado en hooks críticos;
- detener el renderer por falta de espacio.

## Estado de frame

El frame debe pasar por estados explícitos:

~~~text
NEW
  -> CAPTURING
  -> WAITING_VRAM
  -> CAPTURED_PARTIAL
  -> CAPTURED_COMPLETE
  -> BUILDING
  -> READY
  -> RENDERING
  -> PRESENTED
  -> RETIRED
~~~

Errores posibles:

~~~text
CAPTURING -> LOST_EVENTS
WAITING_VRAM -> VRAM_TIMEOUT
BUILDING -> LIMIT_REACHED
RENDERING -> GPU_LATE
cualquier estado -> FALLBACK
~~~

El estado debe ser visible en logs y métricas.

## Contrato de integridad

Un frame solo puede marcarse COMPLETE si:

- no perdió eventos;
- todas las listas necesarias terminaron;
- los punteros fueron válidos;
- la VRAM requerida está lista;
- no se alcanzó un límite;
- el estado GE final es coherente;
- los recursos tienen generación válida.

Si falla una condición, el frame debe marcarse parcial y el fallback decidirá.

## Contrato de memoria

Todo recurso debe incluir:

- dirección de origen;
- tamaño;
- formato;
- generación;
- propietario;
- estado de caché;
- fence o evento de disponibilidad;
- frame que lo usa;
- frame que deja de usarlo.

## Contrato de error

Los errores no deben ser solamente textos. Cada error tendrá:

- código estable;
- módulo;
- frame;
- secuencia;
- dirección;
- contador;
- severidad;
- acción tomada;
- recuperación posible.

## Primer MVP

El primer MVP de código no será todavía el renderer final. Tendrá:

1. hooks PSP;
2. ring de eventos;
3. log en RAM;
4. captura mínima;
5. validación de rangos;
6. replay sintético;
7. fallback intacto;
8. renderer desactivado por defecto.

El segundo MVP añadirá:

1. framebuffer original observado;
2. frame queue;
3. reconstrucción simple;
4. renderer GXM opt-in;
5. métricas de CPU/GPU.

## Criterio de modularidad

Un cambio en renderer_gxm no debe modificar psp_hooks. Un cambio en vram_manager debe poder probarse con replay. Un cambio en logging no debe alterar el resultado gráfico. Un cambio en fallback debe tener pruebas de estados.

## Estado

Este documento define contratos de diseño. Todavía no representa una implementación compilada ni validada en hardware Vita.
