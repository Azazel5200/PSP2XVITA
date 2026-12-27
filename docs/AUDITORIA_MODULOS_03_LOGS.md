# Auditoría de módulos 03 — logs, métricas y transferencia de frames

## Objetivo

Definir cómo debe observar PSP2XVita sus fallos sin saturar el hilo de presentación ni alterar la ejecución PSP.

## Lecciones de NativeRes

### Dos tipos de registro

NativeRes separa el registro de arranque del registro de renderizado:

- log de arranque persistente, pequeño y escrito fuera del loop de frames;
- log de renderizado circular en RAM, consultable sin escribir continuamente al almacenamiento.

Esta separación es correcta para Vita. Escribir al archivo durante cada frame puede bloquear la presentación; NativeRes documenta casos donde una escritura tardaba aproximadamente 10 ms y provocaba una pausa visible.

### Log de arranque

El log de arranque:

- se reescribe en cada inicio;
- tiene capacidad aproximada de 2048 bytes;
- registra si el plugin cargó;
- registra si encontró Adrenaline;
- registra instalación del lado PSP;
- registra hooks fallidos;
- deja de escribir cuando comienza el juego.

Para PSP2XVita debe conservarse la idea, pero añadir:

- versión del protocolo;
- commit de la base;
- firmware detectado;
- versión de Adrenaline;
- modo activo: observación, renderer o fallback;
- resultado de cada hook;
- motivo de desactivación automática.

### Log de renderizado

NativeRes utiliza un anillo en memoria de aproximadamente 40 KiB y limita cada línea a 255 bytes. El anillo conserva los mensajes más recientes sin abrir archivos durante la presentación.

La regla para PSP2XVita será:

- INFO: eventos de inicio, modo y cambio de juego;
- FRAME: una línea resumida por frame;
- WARN: pérdida, atraso, fallback o recurso incompleto;
- ERROR: hook, protocolo, memoria o GXM;
- TRACE: comandos, rangos y detalles de una escena; desactivado normalmente.

## Formato propuesto

Formato de texto legible, estable y fácil de convertir después a JSON:

~~~text
[t=123456][lvl=INFO][mod=boot] adrenaline=8.1 proto=7 mode=observe
[t=123900][lvl=HOOK][mod=psp] name=sceGeListEnQueue result=ok nid=ab49e76a
[t=124100][lvl=FRAME][id=42] events=18 lists=3 draws=121 tex=14
[t=124210][lvl=VRAM][frame=42] gen=77 ranges=8 bytes=65536 wait_us=420
[t=124500][lvl=RENDER][frame=42] parse_us=810 build_us=390 gpu_us=620
[t=124900][lvl=WARN][frame=42] fallback=missing_texture address=04155000
~~~

Campos mínimos:

| Campo | Propósito |
|---|---|
| t | tiempo monotónico en microsegundos |
| lvl | severidad |
| mod | módulo que origina el mensaje |
| frame | frame PSP lógico |
| seq | secuencia del ring |
| game | Title ID, cuando esté disponible |
| mode | observación, nativo, original o fallback |
| reason | causa normalizada del evento |

## Identidad de frame

No debemos usar solamente el contador de presentación de Vita. Cada frame debe poder relacionarse mediante:

1. secuencia del último EVENT_FRAMEBUFFER_FLIP;
2. contador de captura;
3. número de frame publicado al triple buffer;
4. número de frame consumido por el display thread;
5. número de frame presentado;
6. motivo de descarte o fallback.

Ejemplo conceptual:

~~~text
psp_seq=1842 capture_frame=91 published=90 displayed=89 presented=89 fallback=no
~~~

Esto permitirá distinguir:

- el juego no generó un frame;
- el ring perdió eventos;
- la captura quedó atrás;
- faltó VRAM;
- el renderer tardó demasiado;
- el frame se descartó intencionalmente;
- se presentó el framebuffer original.

## Métricas obligatorias

### Captura

- eventos leídos;
- eventos perdidos;
- listas en cola;
- sublistas;
- comandos recorridos;
- comandos inválidos;
- pausas por stall;
- tiempo de recorrido.

### Memoria y VRAM

- generación solicitada;
- generación copiada;
- rangos solicitados;
- bytes copiados;
- bloques nuevos;
- bloques stale;
- esperas;
- abandonos;
- dirección del primer dato faltante.

### CPU ARM

- tiempo de captura;
- tiempo de parseo;
- tiempo de construcción del frame;
- tiempo de copia;
- tiempo de conversión;
- tiempo de logs;
- carga de trabajo por hilo;
- cola pendiente.

### GPU Vita

- tiempo de preparación GXM;
- tiempo de escenas;
- tiempo de texturas;
- tiempo de espera GPU;
- draw calls;
- targets utilizados;
- frames retenidos;
- frames descartados.

### Resultado visual

- modo presentado;
- resolución efectiva;
- fallback activo;
- textura ausente;
- depth ausente;
- framebuffer aliasado;
- filtro aplicado;
- perfil de juego.

## Fallback normalizado

Los fallbacks deben tener códigos estables:

| Código | Significado |
|---|---|
| F_NONE | frame reconstruido completamente |
| F_NO_RING | el ring no está disponible |
| F_LOST_EVENTS | se perdió una secuencia |
| F_VRAM_WAIT | VRAM todavía no copiada |
| F_VRAM_TIMEOUT | VRAM no llegó a tiempo |
| F_LIST_LIMIT | límite de comandos o listas |
| F_BAD_POINTER | puntero fuera de rango |
| F_BAD_OPCODE | opcode no reconocido o inválido |
| F_TEXTURE_MISSING | textura no disponible |
| F_GXM_RESOURCE | recurso GXM no disponible |
| F_GPU_LATE | GPU no terminó a tiempo |
| F_DISABLED | renderer desactivado por configuración |

Cada fallback debe indicar si:

- se mostró el framebuffer original;
- se mostró el último frame nativo válido;
- se descartó el frame;
- se desactivó el renderer;
- se recuperó automáticamente en el frame siguiente.

## Niveles de registro

### Modo normal

Solo INFO, WARN, ERROR y un resumen FRAME configurable. No debe escribir archivos durante el loop.

### Modo diagnóstico

Añade métricas por frame, rangos VRAM, secuencias y tiempos por módulo. Se mantiene en RAM.

### Modo traza

Registra opcodes, sublistas, estado GE y cambios de textura. Debe activarse:

- por juego;
- por número limitado de frames;
- por rango de tiempo;
- bajo solicitud del usuario.

Nunca debe quedar permanente en todos los juegos porque puede alterar el rendimiento y ocultar la causa real.

## Implementación inicial propuesta

La primera versión de PSP2XVita debe tener módulos separados:

- logging/core: niveles, timestamps y códigos;
- logging/ring: anillo de memoria;
- logging/boot: log de arranque;
- logging/frame: resumen por frame;
- logging/dump: exportación manual;
- logging/reasons: códigos de fallback;
- logging/config: nivel y límites.

El renderer no debe llamar directamente a la API de archivos. Solo debe escribir eventos al anillo. Un hilo de baja prioridad podrá exportar el anillo cuando el usuario lo solicite.

## Pruebas que no requieren Actions

Se pueden preparar localmente y luego ejecutar en el entorno Vita:

1. llenar el anillo y comprobar que conserva el tramo más reciente;
2. forzar intercalación de escritores;
3. verificar que una línea nunca exceda 255 bytes;
4. comprobar que frame, seq y fallback se puedan correlacionar;
5. generar un log sintético y parsearlo en PC;
6. verificar que el modo normal no escriba almacenamiento;
7. confirmar que TRACE se desactive automáticamente;
8. comprobar que un error de log no detenga el renderer.

## Decisión

PSP2XVita debe implementar primero observabilidad, no filtros. El log será parte de la arquitectura y no una función añadida al final. Un frame sin explicación de sus tiempos, recursos y fallback no cuenta como una validación útil.
