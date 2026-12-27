# Plan de implementación 01 — de auditoría a código

## Objetivo

Convertir la investigación en una secuencia de trabajo modular, reversible y medible.

## Fase 0 — documentación y contratos

Estado: completada en la primera iteración.

Incluye:

- ruta técnica;
- auditoría de NativeRes;
- logs;
- memoria y ARM;
- benchmarks;
- perfiles por juego;
- protocolo PSP–Vita;
- fallback;
- criterios de modularidad.

## Fase 1 — espejo de la base

Objetivo:

- conservar una copia identificable de NativeRes;
- registrar commit y licencia;
- separar módulos propios de módulos heredados;
- no cambiar comportamiento.

Resultado:

- árbol de referencia;
- inventario de dependencias;
- lista de archivos heredados;
- mapa de interfaces.

Criterio de salida:

- la base puede compararse con el upstream;
- toda modificación futura queda localizada.

## Fase 2 — build local reproducible

Objetivo:

- preparar VitaSDK, PSPSDK, Rust y herramientas;
- compilar la base sin cambios;
- guardar logs de compilación;
- registrar firmware y versión de Adrenaline del dispositivo de prueba.

No se considera válido:

- compilar solamente un módulo;
- usar un binario de otra versión;
- ocultar warnings o errores;
- activar automatización sin necesidad.

Criterio de salida:

- build base repetible;
- artefactos identificados;
- procedimiento documentado.

## Fase 3 — observación segura

Objetivo:

- cargar el plugin;
- detectar AdrenalineUser y PSPemu;
- instalar hooks;
- registrar eventos;
- mantener renderer nuevo desactivado.

Pruebas:

- inicio normal;
- menú;
- lanzamiento de juego;
- pausa;
- salida al LiveArea;
- relanzamiento;
- savestate;
- apagado del plugin.

Criterio de salida:

- PSPemu se comporta igual con el plugin desactivado visualmente;
- logs explican cada hook;
- no hay bloqueo ni pérdida de control.

## Fase 4 — captura y replay

Objetivo:

- recibir ring;
- copiar VRAM solicitada;
- capturar display lists;
- cerrar frames;
- exportar replay;
- reproducir en PC.

Criterio de salida:

- frame completo y frame parcial reproducibles;
- pérdidas y fallbacks visibles;
- replay no depende de ejecutar nuevamente el juego.

## Fase 5 — presentación controlada

Objetivo:

- mostrar framebuffer original o último frame válido;
- probar frame queue;
- confirmar ownership y fences;
- mantener resolución nativa desactivada por defecto.

Criterio de salida:

- presentación y salida seguras;
- recursos liberados;
- relanzamiento limpio.

## Fase 6 — renderer nativo mínimo

Objetivo:

- reconstruir una escena 2D controlada;
- renderizar sin filtros a 960x544;
- comparar con el framebuffer original;
- medir CPU, GPU y latencia.

Escenas:

- limpieza;
- triángulo;
- quad;
- textura RGB565;
- CLUT;
- depth;
- alpha;
- framebuffer-as-texture.

Criterio de salida:

- patrón sintético correcto;
- fallback ante cualquier dato incompleto;
- sin afectar juegos cuando está apagado.

## Fase 7 — compatibilidad progresiva

Objetivo:

- probar juegos comerciales uno por uno;
- guardar logs y replay;
- clasificar problemas;
- crear perfiles solo cuando exista evidencia.

Clasificación:

- compatible común;
- compatible con perfil;
- fallback parcial;
- no compatible todavía;
- regresión.

## Fase 8 — optimización

Objetivo:

- reducir CPU, copias, memoria y GPU;
- medir workers;
- ajustar prioridades y afinidad;
- mejorar cache y batching;
- comparar antes/después.

Regla:

Ninguna optimización entra al núcleo si solo mejora un juego sin demostrar que no rompe los demás.

## Fase 9 — filtros

Orden:

1. bilinear controlado;
2. sharpen de bajo costo;
3. filtros de textura;
4. postprocesado;
5. filtros específicos por juego.

Los filtros permanecen apagados hasta estabilizar la resolución nativa.

## Fase 10 — perfiles de juegos

Los perfiles se agregan en paralelo a compatibilidad, pero separados del núcleo:

- Title ID;
- problema;
- evidencia;
- solución;
- costo;
- benchmark;
- logs;
- fallback;
- estado.

## Regla de bloqueo

Se detiene la promoción de una fase si aparece:

- bloqueo de PSPemu;
- pérdida de memoria;
- salida al LiveArea rota;
- recurso GXM liberado prematuramente;
- frame incorrecto sin fallback;
- pérdida de eventos no diagnosticada;
- regresión no explicada.

## Resultado final esperado

Un sistema donde:

- la ejecución PSP estable permanece intacta;
- el renderer nativo es modular y reversible;
- el ARM ayuda en tareas medibles;
- cada frame tiene trazabilidad;
- los juegos problemáticos tienen soluciones separadas;
- los filtros son opcionales;
- las regresiones pueden localizarse y revertirse.
