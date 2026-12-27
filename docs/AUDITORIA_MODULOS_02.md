# Auditoría de módulos 02 — sincronización, captura y presentación

## Base analizada

- NativeRes: `944e556cea317bf112043ba3bf8bc06460647f9b`
- Archivos revisados: `event_ring.rs`, `capture.rs`, `frame_loop.rs`, `psp_link.rs`
- Tipo de revisión: estática, sin compilar ni ejecutar en Vita.

## Resultados confirmados

### Anillo de eventos

El anillo compartido usa:

- magia: `0x50534E52` (“RNSP”);
- versión: `7`;
- capacidad: `100` eventos;
- dirección PSP no cacheada: `0xABCD_F000`;
- evento de 32 bytes;
- encabezado de 64 bytes.

Cada evento lleva un número de secuencia. El lector puede detectar:

- evento normal;
- evento sobrescrito por retraso del lector;
- pérdida de eventos;
- reinicio de sesión.

Esto es mejor que confiar solamente en un contador de frames. Para PSP2XVita, el log debe registrar la secuencia esperada, la recibida y el motivo de cualquier pérdida.

### Sincronización GE

La versión auditada incluye:

- `sceGeDrawSync`;
- `sceGeListSync`;
- espera opcional para que Vita termine de leer listas;
- timeout de sincronización de `50 000 us`.

La espera protege la memoria de display lists que el juego podría reutilizar. Es una protección necesaria, pero también puede convertirse en stutter o bloqueo perceptible. Debemos medirla, no eliminarla a ciegas.

### Captura y parser

La captura mantiene estados explícitos para:

- inicio de sesión;
- estado GE;
- display lists en cola;
- listas pausadas;
- VRAM pendiente;
- final de frame;
- resampleo después de una pausa o sincronización.

Límites relevantes:

- cola interna de listas: `64`;
- máximo de comandos por recorrido: `500 000`;
- espera de VRAM con posibilidad de continuar;
- posibilidad de abandonar la espera y terminar el recorrido con datos incompletos.

El abandono de una espera no debe interpretarse automáticamente como error fatal: puede ser un frame incompleto que requiere fallback. El motivo debe quedar registrado.

### VRAM

La captura puede detener el recorrido cuando necesita una dirección de VRAM aún no copiada. Tiene dos resultados distintos:

- copia disponible: continúa desde el punto detenido;
- copia no disponible: abandona esa parte del recorrido y contabiliza la espera.

Esto confirma que el acceso a RAM/VRAM es uno de los puntos centrales del proyecto. El CPU ARM de Vita puede ayudar en la preparación, comprobación, copia y decodificación, pero no elimina la necesidad del protocolo PSP-Vita ni de respetar el tiempo de vida de la memoria PSP.

### Presentación y escala

El bucle de frames contiene una escala global de `2.0`, coherente con pasar de 480x272 a 960x544. La escala no es un simple estiramiento de la imagen final: se aplica al renderer reconstruido, con targets, texturas, depth y escenas GXM.

El bucle también controla:

- espera limitada por frame;
- frames retenidos por texturas;
- fallback cuando una textura no llega a tiempo;
- descarte de frames;
- uso de targets como texturas;
- escenas divididas;
- espera de GPU;
- medición de tiempos de CPU y GPU.

Por tanto, el “reescalado” real depende de que la escena sea reconstruible y que sus recursos hayan llegado a tiempo. En juegos con recursos tardíos, la resolución nativa no puede considerarse correcta si la escena usa texturas equivocadas o incompletas.

## Implicaciones para PSP2XVita

1. El CPU ARM debe usarse primero para trabajo auxiliar medible: copias, validación de rangos, preparación de recursos, compresión/descompresión y logs.
2. No debemos mover el parser GE al ARM hasta demostrar que el protocolo y la sincronización se mantienen estables.
3. El primer modo experimental debe poder cambiar entre:
   - renderer NativeRes;
   - framebuffer original de Adrenaline;
   - fallback por frame;
   - captura sin presentación.
4. Los tiempos deben separarse en captura PSP, copia VRAM, parseo, construcción, preparación de texturas, GPU y presentación.
5. Un frame “presentado a 960x544” no es válido si hubo pérdida de display list, textura pendiente o fallback no registrado.

## Riesgos que pasan a la siguiente etapa

| Prioridad | Riesgo | Prueba necesaria |
|---|---|---|
| Muy alta | pérdida o sobreescritura del anillo | saturar eventos y comprobar secuencias |
| Muy alta | reutilización prematura de display lists | medir espera GE y resultado visual |
| Muy alta | VRAM incompleta | provocar textura pendiente y comprobar fallback |
| Alta | cola de 64 listas | ejecutar CALL/RET y listas largas |
| Alta | límite de 500 000 comandos | escena controlada con recorrido grande |
| Alta | recursos GXM liberados mientras se usan | savestate, salida y relanzamiento |
| Media | frame retenido por texturas | medir latencia y frames descartados |
| Media | escena dividida y espera GPU | comparar imagen y tiempo con una escena |
| Media | escala 2x en coordenadas y targets | patrón de prueba 480x272 contra 960x544 |

## Próximo entregable

El siguiente documento será la especificación del modo de observación de PSP2XVita: formato de logs, niveles de verbosidad, identificadores de frame y reglas para activar/desactivar el renderer sin modificar la ejecución PSP.
