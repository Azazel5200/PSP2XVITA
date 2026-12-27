# Auditoría de módulos 05 — madurez reutilizable y presupuesto ARM

## Objetivo

Separar lo que ya está resuelto en NativeRes de lo que todavía requiere adaptación para PSP2XVita.

## Matriz de madurez

| Módulo | Estado observado | Decisión |
|---|---|---|
| Protocolo de eventos | funcional y probado con secuencias | reutilizar como base, revisar direcciones |
| Ring de eventos | detección de pérdida y sobreescritura | reutilizar con logs PSP2XVita |
| Hooks GE PSP | implementados y conservan llamada original | reutilizar, validar ABI con Adrenaline objetivo |
| Solicitudes VRAM | generaciones, rangos y bloques | reutilizar, instrumentar mejor |
| Parser de display lists | CALL/RET, SIGNAL, FINISH y stall | reutilizar como núcleo |
| Captura de frames | estados, espera VRAM y estadísticas | reutilizar por etapas |
| Frame builder | representación de vertices, índices y recursos | reutilizar, revisar límites |
| Triple buffer | transferencia sin locks, gana el frame reciente | reutilizar |
| Copia de vértices | hilo dedicado y fallback al capturador | reutilizar con medición |
| Recorder thread | decodificación/transforms fuera de captura | reutilizar, revisar afinidad |
| Texture cache | staging, worker y espera de VRAM | reutilizar después del MVP |
| Renderer GXM | segunda pasada a 2x y fallback | integrar después de observación |
| Presentación Adrenaline | hooks sobre display loop | adaptar con cuidado por cambios recientes |
| Filtros | existentes, pero costosos y específicos | dejar para etapa posterior |
| Replay PC | arquitectura ya separada | priorizar para pruebas |
| Logs | separados en arranque y ring en RAM | reutilizar concepto y ampliar formato |

## Piezas que ya funcionan conceptualmente

### Copia de vértices fuera del hilo de captura

NativeRes documenta que leer RAM PSP desde el CPU Vita es lento. En una medición de referencia, la captura podía gastar alrededor de 9,5 ms copiando miles de fragmentos por frame. Por eso separa la copia en un hilo dedicado y deja que la captura haga el trabajo directamente solo cuando el hilo auxiliar se atrasa.

Esto es exactamente el tipo de optimización que PSP2XVita debe conservar:

- no mover toda la lógica al ARM sin control;
- separar trabajos paralelizables;
- conservar fallback cuando el trabajador no llega;
- medir tiempo ocupado, trabajos, despertares y desacuerdos.

### Recorder thread

El recorder thread decodifica, transforma y almacena vértices mientras la captura sigue recorriendo la escena. La base usa afinidad configurable y registra:

- tiempo de CPU;
- esperas del productor;
- tiempo ocupado del consumidor;
- despertares;
- trabajos pendientes;
- retraso del copiador.

Es una solución modular madura, porque el parser no necesita conocer los detalles del thread.

### Texture worker

El worker de texturas revalida texturas grandes fuera del hilo de presentación cuando puede. Si no hay memoria o no se puede iniciar, el sistema conserva una ruta de trabajo en el display thread.

La propiedad importante es el fallback interno: el worker acelera, pero no es una dependencia única que vuelva inválido todo el renderer.

### Triple buffer

La captura y la presentación comparten tres frames sin locks. El sistema publica el frame terminado y la pantalla consume el más reciente válido. Esto reduce bloqueo entre threads, pero obliga a respetar estrictamente el lifetime de los recursos.

## Estado real del CPU ARM

La base observada confirma que Vita tiene soporte para:

- crear threads con prioridad y stack definidos;
- consultar tiempo de ejecución por thread;
- cambiar afinidad de CPU;
- consultar afinidad actual y último core ejecutado;
- usar semáforos y sleeps cortos;
- medir tiempo monotónico.

También confirma una restricción práctica:

- los threads de usuario normalmente trabajan en cores 0–2;
- core 3 es rechazado por el kernel para una aplicación normal;
- una extensión puede ofrecer una ruta especial para habilitarlo;
- el renderer no debe asumir que tiene cuatro cores disponibles.

NativeRes usa prioridades cercanas al display thread y advierte que elevar demasiado un worker puede hacer perder frames. El display thread de Adrenaline se considera de alta prioridad y tiene margen limitado. Por ello, el ARM disponible no es “CPU libre” sin condiciones: hay competencia entre display, captura, copias, texturas, PSPemu y sistema.

## Reparto observado

| Trabajo | Hilo/módulo | Riesgo |
|---|---|---|
| display/presentación | AdrenalineDraw | máximo |
| captura GE | capture thread | alto |
| decodificación de vértices | recorder thread | medio-alto |
| copia de memoria | copy thread | medio |
| revalidación de texturas | texture worker | medio |
| logs y exportación | ring + hilo auxiliar | bajo |
| replay | PC | fuera de Vita |

## Cómo optimizar sin romper

El orden correcto es:

1. medir cuánto tiempo ocupa cada thread;
2. identificar si el problema es CPU, VRAM, GPU, espera o memoria;
3. mover solo el trabajo independiente;
4. conservar una ruta directa si el worker se atrasa;
5. comparar frames completos y fallbacks;
6. ajustar afinidad y prioridad por perfil;
7. repetir en el mismo escenario.

No conviene:

- activar todos los workers a máxima prioridad;
- ocupar core 0 sin medir el impacto en captura;
- depender de core 3 sin una extensión validada;
- aumentar buffers sin medir memoria;
- optimizar filtros antes de estabilizar la escena;
- confundir más threads con más rendimiento.

## Oportunidades concretas para PSP2XVita

### Oportunidad A — reutilizar el pipeline de workers

Copiar la arquitectura de recorder/copy/texture worker, no necesariamente sus valores exactos:

- cada worker tiene una cola clara;
- tiene semáforo y estado de sueño;
- tiene contador de trabajo;
- tiene fallback;
- registra latencia.

### Oportunidad B — usar el ARM para preparar, no para reemplazar

El ARM debe preparar datos para la GPU Vita:

- descriptores;
- buffers;
- paletas;
- formatos;
- cachés;
- listas internas.

El GE PSP continúa siendo la referencia de ejecución.

### Oportunidad C — optimización por juego

Cuando un juego sea problemático, el perfil puede cambiar:

- rangos VRAM solicitados;
- lookahead;
- espera máxima;
- número de frames retenidos;
- uso del worker;
- afinidad;
- filtro;
- fallback;
- renderer alternativo.

El perfil no debe alterar el código común ni convertirse en una colección de parches sin logs.

## Perfiles específicos

Un perfil de juego debe contener solamente datos declarativos y opciones verificables:

~~~text
title_id
renderer_mode
vram_policy
texture_policy
frame_policy
worker_policy
filter_policy
fallback_policy
known_issues
test_scene
~~~

Cada regla debe indicar:

- por qué existe;
- qué síntoma resuelve;
- qué costo añade;
- cómo se desactiva;
- qué log confirma que se aplicó.

## Criterio de madurez

Se considera una pieza reutilizable cuando:

- tiene una responsabilidad clara;
- tiene pruebas o invariantes;
- tiene métricas;
- tiene fallback;
- no depende de una modificación simultánea en otro módulo;
- puede desactivarse sin dejar el sistema inconsistente.

## Veredicto

Sí, ya existen partes que trabajan suficientemente bien como para no reescribirlas:

- ring y protocolo;
- hooks PSP;
- parser/captura;
- solicitudes VRAM;
- frame builder;
- triple buffer;
- workers de copia, vértices y texturas;
- replay;
- estrategia de logs.

La optimización de PSP2XVita debe consistir primero en integrar y medir estas piezas, no en crear otro renderer desde cero. Las soluciones específicas por juego serán necesarias, pero deben agregarse como perfiles declarativos después de que el comportamiento común esté medido.

## Próximo bloque

Auditar los límites de rendimiento por módulo y definir una matriz de benchmarks sintéticos para:

- captura;
- copia PSP-RAM;
- VRAM;
- texturas;
- frame builder;
- renderer;
- presentación;
- fallback.
