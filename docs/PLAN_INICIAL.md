# Plan inicial de PSP2XVita

## Fase 0: base y observación

### 0.1 Base de referencia

- Auditar el commit exacto de NativeRes elegido.
- Mantener una copia identificable de la base original.
- Compilar sin cambios.
- Registrar toolchain, firmware Vita y versión de Adrenaline.
- Guardar el resultado y los logs de referencia.

### 0.2 Observación segura

El primer plugin propio no modificará la escena. Solo registrará:

- inicio y final de frame;
- display lists y sublistas;
- opcodes GE;
- framebuffer, depth y texturas;
- stalls, señales y sincronización;
- tiempos de captura, parseo, copia y presentación;
- errores y fallback.

### 0.3 Aplicación PSP de pruebas

Antes de probar juegos comerciales, preparar escenas controladas:

1. limpieza de pantalla;
2. triángulo;
3. quad;
4. textura RGB565;
5. textura con CLUT;
6. depth;
7. alpha y blending;
8. framebuffer usado como textura;
9. varias display lists;
10. CALL, RET, SIGNAL y FINISH.

### 0.4 Replay

Cada captura deberá poder reproducirse fuera de Vita para depurar parser, estado GE, texturas y frame builder.

## Regla de avance

Cada cambio debe responder:

- qué problema corrige;
- qué módulo modifica;
- qué prueba lo demuestra;
- cómo se recupera el fallback;
- qué logs permiten diagnosticar una regresión.

## Compilación

No se crearán workflows de GitHub Actions durante la Fase 0. Se documentará primero el build local y solo se automatizará una tarea cuando sea repetible y útil.
