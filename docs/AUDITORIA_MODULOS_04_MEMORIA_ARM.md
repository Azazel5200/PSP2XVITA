# Auditoría de módulos 04 — memoria, VRAM y uso del CPU ARM

## Pregunta

Determinar qué trabajo puede asumir el CPU ARM de PS Vita para ayudar con RAM/VRAM y qué trabajo debe permanecer en la ruta PSP o en la GPU Vita.

## Lo que NativeRes demuestra

NativeRes separa la memoria en varias funciones:

1. memoria PSP que contiene display lists, vértices y datos del juego;
2. VRAM PSP que el lado Vita no puede leer directamente como si fuera RAM común;
3. área compartida para eventos y solicitudes;
4. área de copia donde el plugin PSP deja los rangos que Vita necesita;
5. memoria Vita para frames, texturas, targets y estructuras del renderer.

La consecuencia es importante: el ARM no “abre” mágicamente toda la RAM PSP. Administra una ruta de transferencia controlada.

## Trabajo que sí puede hacer el ARM

### 1. Coordinación

- leer el ring de eventos;
- detectar pérdida de secuencias;
- asignar generaciones de VRAM;
- decidir qué rangos solicitar;
- coordinar capture, copy y display;
- registrar estados y errores.

### 2. Copias selectivas

- copiar rangos que ya estén expuestos;
- reorganizar datos para el renderer;
- evitar copias repetidas mediante generaciones y hashes;
- mantener datos recientes para framebuffer-as-texture;
- conservar un último frame válido para fallback.

### 3. Conversión

- convertir paletas PSP a formatos adecuados para GXM;
- preparar texturas indexadas;
- convertir formatos de pixel cuando sea necesario;
- reordenar vértices o índices;
- preparar buffers alineados para la GPU.

### 4. Preparación del renderer

- decodificar display lists;
- construir comandos internos;
- preparar descriptores de textura;
- agrupar draw calls compatibles;
- generar metadatos de depth, blend, scissor y viewport.

### 5. Diagnóstico

- medir latencias;
- guardar estadísticas;
- detectar punteros fuera de rango;
- identificar comandos desconocidos;
- producir dumps para replay.

## Trabajo que no conviene mover inicialmente al ARM

- reemplazar la ejecución del GE PSP;
- modificar toda la RAM del juego en tiempo real;
- copiar la VRAM completa en cada frame;
- hacer filtros complejos antes de demostrar que sobra presupuesto;
- esperar indefinidamente a la GPU;
- introducir una segunda emulación completa sin mediciones.

El ARM debe comenzar como coordinador y preparador. Solo se le asignarán tareas adicionales si los logs demuestran que existe margen real.

## Presupuesto de transferencia

Un framebuffer RGBA de 960x544 ocupa:

- 960 × 544 × 4 = 2 088 960 bytes;
- aproximadamente 1,99 MiB por imagen;
- aproximadamente 125 MiB/s a 60 FPS para una escritura lineal.

Ese cálculo no incluye:

- lectura del origen;
- doble o triple buffering;
- texturas;
- depth;
- conversiones;
- invalidación de cachés;
- sincronización;
- trabajo de GPU.

Por eso una copia final puede ser razonable, pero varias copias grandes más conversiones pueden consumir el margen disponible. La arquitectura debe transportar solo rangos necesarios.

## Modelo de propiedad

Cada buffer debe declarar:

| Propiedad | Pregunta |
|---|---|
| origen | ¿PSP RAM, PSP VRAM, Vita RAM o CDRAM? |
| propietario | ¿juego, plugin PSP, ARM, GPU o presentación? |
| formato | ¿pixel, textura, paleta, depth o comandos? |
| generación | ¿qué versión de los datos representa? |
| validez | ¿completo, parcial, stale o desconocido? |
| sincronización | ¿qué evento/fence permite leerlo? |
| fallback | ¿qué dato usar si no llega? |

No se debe pasar un puntero desnudo entre módulos esperando que todos conozcan su estado. El descriptor debe acompañar al buffer.

## Caché y coherencia

La visibilidad de datos requiere una política explícita:

- buffers CPU-only: memoria normal;
- comunicación PSP/ARM: región no cacheada o barreras;
- buffers escritos por ARM y leídos por GPU: flush/writeback antes de usar;
- buffers escritos por GPU y leídos por ARM: espera/fence e invalidate;
- texturas: formato, dirección, generación y propiedad;
- framebuffer: sincronización con el punto de presentación.

Una bandera compartida sin barrera no es suficiente para afirmar que el contenido ya está visible.

## Reparto recomendado por módulos

### Lado PSP

Debe continuar haciendo lo mínimo y crítico:

- llamar siempre a la función GE original;
- registrar los hooks;
- observar listas y stall;
- copiar los rangos PSP que Vita no puede leer;
- publicar secuencias y generaciones;
- aplicar esperas acotadas para proteger memoria reutilizada.

### CPU ARM / Vita

Debe encargarse de:

- leer eventos;
- mantener el estado de captura;
- solicitar VRAM;
- parsear listas;
- construir frames;
- preparar texturas y buffers;
- alimentar GXM;
- guardar estadísticas;
- seleccionar fallback.

### GPU Vita

Debe encargarse de:

- rasterizar la escena reconstruida;
- aplicar depth, blend y textura;
- renderizar a 960x544;
- ejecutar filtros posteriores;
- componer la presentación.

## Orden de activación

El reparto se debe activar progresivamente:

1. observación sin modificar imagen;
2. captura y replay sin presentación;
3. presentación de framebuffer original con logs;
4. reconstrucción simple de geometría;
5. resolución 2x sin filtros;
6. perfiles de texturas y framebuffer;
7. filtros de bajo costo;
8. filtros avanzados por opción.

Cada etapa debe tener un interruptor reversible y fallback.

## Cuellos de botella que deben medirse

- tiempo esperando VRAM;
- bytes transferidos por frame;
- número de conversiones;
- tiempo de parseo;
- tiempo de construcción;
- memoria usada por triple buffer;
- espera de GPU;
- tiempo de presentación;
- frames retenidos;
- frecuencia de fallback.

## Decisión

El CPU ARM sí puede ayudar de forma importante con el acceso indirecto a RAM/VRAM, pero como administrador de datos y preparación del trabajo. No debe intentar reemplazar el GE PSP ni convertirse en una segunda GPU por software.

La solución más viable sigue siendo:

- PSPemu y GE PSP conservados;
- plugin PSP para observación y copias selectivas;
- ARM Vita para captura, memoria, conversión y coordinación;
- GPU Vita para reconstrucción y renderizado a 960x544;
- fallback por frame cuando falte información.

Esta división respeta el principio del proyecto: tocar solo lo necesario y dejar intacta la ruta que ya funciona.
