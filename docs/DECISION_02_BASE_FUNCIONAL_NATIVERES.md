# Decisión 02 — Base funcional NativeRes

Fecha: 2026-12-27

## Decisión

PSP2XVita reutilizará NativeRes como base funcional para la primera
integración real con Adrenaline.

NativeRes no se copiará de forma ciega ni se tratará como una solución
universal terminada. Se tomará su implementación funcional como punto de
partida y se añadirá encima la arquitectura modular, los perfiles de juegos,
los logs y el fallback definidos en PSP2XVita.

## Por qué es viable

NativeRes ya contiene piezas que todavía no existen en PSP2XVita:

- plugin taiHEN para Adrenaline;
- plugin PSP que engancha las funciones del GE;
- captura de display lists sin reescribirlas;
- anillo PSP–Vita con secuencias;
- solicitudes y copias selectivas de VRAM;
- hilo de captura;
- renderer Vita basado en GXM;
- shaders compilados;
- presentación a 960x544;
- replay y pruebas de regresión en PC;
- instalación y logs en Vita.

El README del proyecto describe una ruta funcional: PSPemu continúa dibujando
la escena original, la captura lee las display lists y la GPU Vita las vuelve a
dibujar a 960x544.

## Qué no significa esta decisión

No significa que NativeRes garantice todos los juegos ni FPS originales.
El propio proyecto reporta:

- imágenes incorrectas en algunos juegos;
- caídas de rendimiento en escenas 3D pesadas;
- problemas que deben resolverse por título;
- películas y otros frames 2D que continúan usando la imagen de Sony escalada.

Tampoco significa que se incorporen todos los módulos sin auditoría. Cada
módulo debe compilar, probarse y conservar su comportamiento antes de añadir
cambios propios.

## Mapa de reutilización

### Conservar como base funcional

- psp/: hooks del lado PSP y copia de rangos solicitados.
- vita/capture/: captura, lectura del ring y solicitudes VRAM.
- vita/frame_loop/: entrega de frames al hilo de presentación.
- vita/gxm/, vita/draw/, vita/programs/ y shaders: renderer real.
- core/: parser de display lists, estado GE, texturas, vértices y geometría.
- replay/: pruebas de frames capturados en PC.
- shadercompiler/: generación de variantes GXM.

### Añadir o adaptar desde PSP2XVita

- perfiles por Title ID;
- matriz de compatibilidad;
- fallback por frame y por juego;
- logging diagnóstico más estructurado;
- códigos de error y estados de captura;
- exportación de dumps reproducibles;
- documentación de modificaciones;
- pruebas específicas para MTX Mototrax.

### No mezclar todavía

- nuestro protocolo portátil experimental con el ring ya probado de NativeRes;
- filtros PPSSPP;
- cambios de resolución invasivos tipo GePatch;
- parches específicos antes de contar con logs del juego;
- optimizaciones de CPU ARM sin mediciones.

Primero se debe aprovechar el transporte y renderer que ya funcionan. Después
se compararán los contratos y se añadirá una capa de compatibilidad solo donde
aporte una capacidad que NativeRes no tenga.

## Licencia

El repositorio NativeRes incluye un archivo de licencia con el texto GPLv3 y
sus Cargo.toml auditados declaran GPL-3.0-or-later para core, psp, vita,
plugin, replay y shadercompiler. PSP2XVita también declara GPL-3.0-or-later.

Si PSP2XVita incorpora código derivado de NativeRes, deben conservarse los
avisos de copyright, la licencia, los avisos de modificación y la oferta de
código fuente correspondiente. Antes de distribuir una versión combinada se
revisarán también las dependencias externas y los avisos de cada módulo.

Esta nota es una decisión técnica de cumplimiento básico, no asesoría legal.

## Ruta inmediata

1. Auditar el commit base de NativeRes y congelar la referencia.
2. Crear un mapa de módulos y dependencias antes de copiar archivos.
3. Preparar la compilación PC del core y replay.
4. Ejecutar pruebas de regresión sin Vita.
5. Construir el plugin con VitaSDK en la máquina que tenga el toolchain.
6. Probar primero con renderer/fallback controlado y logs.
7. Activar MTX Mototrax como primer perfil.
8. Medir resolución, FPS, frame time, pérdidas de eventos y errores VRAM.
9. Resolver excepciones mediante perfiles separados.

## Resultado

La investigación deja de intentar reemplazar el trabajo funcional de NativeRes.
PSP2XVita será una adaptación modular y auditable de esa base, enfocada en:

- compatibilidad;
- diagnóstico;
- rendimiento;
- perfiles específicos;
- filtros opcionales;
- mantenimiento profesional.

La integración real todavía no comenzó. El siguiente paso es la auditoría de
módulos y dependencias de NativeRes, no escribir otro renderer desde cero.
