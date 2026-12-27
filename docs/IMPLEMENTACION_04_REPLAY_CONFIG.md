# Implementación 04 — replay determinista y configuración

## Componentes

- serialización de ReplayFrame;
- configuración portátil;
- validación de renderer desactivado por defecto;
- niveles de log;
- cantidad temporal de frames TRACE;
- frecuencia ARM permitida.

## Replay

ReplayFrame ahora puede escribir un dump fijo mediante Writer.

El formato inicial contiene:

1. magia;
2. versión mayor y menor;
3. identidad del frame;
4. secuencias inicial/final;
5. estado de captura;
6. flags de integridad;
7. fallback;
8. cantidad de saltos de secuencia detectados;
9. cantidad de eventos;
10. eventos con argumentos y timestamp.

Un salto de secuencia marca el frame como `FRAME_LOST_EVENTS`, elimina
`FLAG_NO_LOST_EVENTS` y evita que `mark_complete()` lo presente como una
captura íntegra. El formato todavía no tiene lector ni checksum. La salida es
little-endian y no depende de heap.

## Configuración

Options acepta líneas name=value y comentarios con #.

Opciones iniciales:

- renderer: 0 o 1;
- log_level;
- trace_frames;
- arm_clock_mhz: 111, 166, 222, 266, 333 o 444.

El renderer queda desactivado por defecto. Una configuración inválida conserva el valor seguro.

## Pruebas

Se añadieron pruebas para:

- header de replay;
- renderer desactivado por defecto;
- espacios y comentarios;
- niveles y frames de trace;
- frecuencias ARM permitidas;
- rechazo de valores inválidos;
- detección de saltos de secuencia.

## Importancia

La configuración común podrá ser usada por PC, Vita y futuras pruebas sin que cada plataforma invente su propio parser. La activación del renderer quedará separada de la carga del plugin.

## Limitación

El entorno todavía no contiene Cargo/Rust, por lo que la compilación queda pendiente. No se incorpora aún ninguna llamada real a Adrenaline, PSPemu o GXM.
