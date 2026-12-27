# MVP 01 — primer juego a resolución nativa

## Objetivo

Conseguir el primer resultado verificable de PSP2XVita:

- juego real;
- resolución efectiva de 960x544;
- FPS nativos del juego;
- sin filtros al inicio;
- fallback intacto;
- logs y replay disponibles;
- salida y relanzamiento seguros.

## Juego objetivo inicial

### MTX Mototrax

- Title ID de referencia: ULES00581;
- región auditada: Europa;
- tasa objetivo: 30 FPS;
- resultado de NativeRes auditado: 30/30 FPS;
- estado de NativeRes: probado;
- escenas auditadas: menús y carreras.

## Por qué empieza este juego

MTX Mototrax es un buen primer objetivo porque:

- ya existe evidencia de resolución nativa funcional;
- mantiene 30/30 FPS en la referencia;
- no arranca con una caída extrema como God of War;
- obliga a validar display lists que se reescriben durante cada frame;
- prueba la coherencia de VRAM y generaciones;
- permite medir rendimiento antes de añadir filtros;
- no depende inicialmente de una solución visual excepcional como Persona 2.

No se considera garantizado para PSP2XVita: el resultado debe reproducirse en nuestra propia integración.

## Criterio de éxito

El MVP se considera logrado si:

1. Adrenaline inicia el juego normalmente.
2. El juego conserva su ejecución PSP.
3. El renderer PSP2XVita presenta una escena reconstruida a 960x544.
4. El contador del juego permanece en 30 FPS en la escena de prueba.
5. No hay eventos perdidos.
6. No hay VRAM pendiente consumida como válida.
7. No hay textura o depth incorrecto.
8. No se activa fallback durante la escena estable.
9. El log registra captura, VRAM, frame builder, GPU y presentación.
10. Salir y volver a lanzar el juego no deja recursos bloqueados.

## Escenas obligatorias

### Escena A — menú

Validar:

- texto 2D;
- sprites;
- filtros de textura;
- cambios de pantalla;
- presentación.

### Escena B — inicio de carrera

Validar:

- carga de recursos;
- texturas nuevas;
- primera generación VRAM;
- profundidad;
- cámara;
- vehículos y pista;
- latencia de presentación.

### Escena C — carrera estable

Validar:

- display lists reescritas;
- datos que cambian cada frame;
- geometría;
- texturas;
- partículas;
- HUD;
- FPS sostenidos.

### Escena D — salida y relanzamiento

Validar:

- salida al menú;
- salida al LiveArea;
- cierre de threads;
- liberación de targets y depth;
- segundo lanzamiento;
- nuevo frame limpio.

## Modos de prueba

### Modo 0 — Adrenaline original

Renderer PSP2XVita desactivado. Sirve como referencia de:

- imagen;
- FPS;
- tiempos;
- memoria;
- comportamiento de salida.

### Modo 1 — observación

Hooks y logs activos, sin reemplazar la imagen.

### Modo 2 — captura/replay

Captura activa y frame exportable. Presentación original.

### Modo 3 — renderer nativo sin filtros

Escena reconstruida a 960x544. Sin sharpen, bloom ni filtros adicionales.

### Modo 4 — optimización controlada

Se activan workers, cache y ajustes medidos.

### Modo 5 — filtros

Solo después de validar el modo 3 y el modo 4.

## Logs mínimos del MVP

- Title ID y región;
- versión de Adrenaline;
- versión del protocolo;
- resultado de hooks;
- secuencias del ring;
- eventos perdidos;
- rangos y generaciones VRAM;
- bytes copiados;
- comandos y listas;
- vertices, índices y draws;
- texturas pendientes;
- tiempo de CPU ARM;
- tiempo GPU;
- resolución efectiva;
- FPS;
- fallback;
- resultado de salida y relanzamiento.

## Reglas de optimización

Para MTX no se debe comenzar con filtros. Primero se debe observar:

- cuánto cuesta copiar las listas cambiantes;
- cuánto cuesta leer VRAM;
- si el copy thread llega a tiempo;
- si el recorder thread atrasa la captura;
- si las texturas se invalidan correctamente;
- si la GPU termina antes de la siguiente presentación.

Una optimización solo se acepta si mantiene:

- 30 FPS;
- imagen correcta;
- cero eventos perdidos;
- cero datos stale visibles;
- salida segura.

## Fallback

Si el frame nativo no está completo:

1. mantener el último frame nativo válido si está disponible;
2. si no, mostrar el framebuffer original de Adrenaline;
3. registrar el motivo;
4. recuperar automáticamente en el siguiente frame válido.

## Resultado esperado

El primer juego no será la solución universal, pero demostrará que la arquitectura puede:

- conservar PSPemu;
- capturar una escena real;
- reconstruirla en Vita;
- usar el ARM para preparar datos;
- renderizar a 960x544;
- mantener FPS nativos;
- diagnosticar fallos;
- volver a la ruta original sin romper Adrenaline.

