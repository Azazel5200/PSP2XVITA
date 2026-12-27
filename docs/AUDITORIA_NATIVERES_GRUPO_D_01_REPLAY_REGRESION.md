# Auditoría NativeRes Grupo D — replay, dumps y regresión

Fecha: 2026-12-27
Referencia: Divi-0/adrenaline-native-res, rama main

## Conclusión

NativeRes tiene una ruta de pruebas PC que permite separar tres tipos de error:

1. error en captura/core;
2. error específico del renderer Vita/GXM;
3. error visual o de compatibilidad introducido por una modificación.

La herramienta replay ejecuta el mismo nativeres-core que usa Vita, pero
rasteriza en PC. Esto permite validar la lógica sin instalar todavía un plugin
en la Vita.

## Formato de dump

Archivo: replay/src/dump_file.rs
SHA: c9ad5f4629da856a1def27b97676f6173b325df6

Un dump contiene:

- snapshot del estado de captura;
- eventos del ring;
- bloques de memoria PSP usados por el frame;
- VRAM requerida;
- framebuffer original opcional;
- metadata compatible con nativeres-core::dump.

DumpMemory se comporta como memoria parcial:

- solo existen bloques realmente registrados;
- una lectura no registrada devuelve error;
- VRAM puede envolver desde el final hacia el inicio;
- el framebuffer original se reconstruye según stride, formato y tamaño;
- la memoria puede entregarse a un DeferredReader/Copier como en Vita.

Esto evita que el replay oculte dependencias: si el frame necesita memoria que
no fue dumpeada, el resultado debe informar el hueco.

## Replay PC

Archivo: replay/src/main.rs
SHA: 8fb89a7915a1571ddcfe42bdfba18f81cf7c647f

La herramienta:

1. lee el dump;
2. restaura el estado inicial;
3. alimenta los eventos a Capture;
4. usa nativeres-core para reconstruir el frame;
5. rasteriza a 960x544;
6. puede usar ruta CPU o raw/vertex-cache;
7. genera PNG;
8. imprime hash, resumen y métricas;
9. compara contra el framebuffer original si existe.

Opciones importantes observadas:

- --trace;
- --bench;
- --cpu-transform;
- --raw;
- --twice;
- --gather;
- --reference-vram;
- --box;
- --ge-filter;
- numerosos flags experimentales para aislar una optimización.

La existencia de estos modos permite comparar una sola variable sin cambiar todo
el renderer.

## Comparación visual

Archivo: replay/src/compare.rs
SHA: f7abc261ae96339545b14f6ff7ed27c01246cc0f

La comparación:

- amplía la imagen PSP con nearest neighbour 2x;
- genera una imagen difference;
- calcula diferencia media por regiones 6x4;
- calcula diferencia total;
- permite estudiar una caja en resolución PSP;
- calcula sesgo por canal;
- calcula grain para detectar ruido/afterimages.

El criterio no es únicamente “se ve bonito”. Se compara contra la imagen que
Sony produjo para el mismo frame.

## Rasterizador software

Archivo: replay/src/raster.rs
SHA: c39fd989c0193a6b55ab3d2f2f3649a4023aea5b

El rasterizador PC usa:

- WIDTH 960;
- HEIGHT 544;
- transforms;
- texturas;
- blend;
- depth;
- stencil;
- framebuffer reads;
- primitivas y líneas;
- filtros medidos;
- comportamiento equivalente a la ruta Vita cuando es posible.

La propia documentación de main.rs define el diagnóstico:

- si falla el replay y la Vita, probablemente el problema está en core;
- si replay coincide pero Vita difiere, el problema está en código Vita/GXM;
- si ambos coinciden entre sí pero no con Sony, falta semántica GE o memoria.

## Regresión automatizada

Archivo: replay/tests/regression.rs
SHA: 5e9f2706b85db0d458b9c996bb442ffa37897760

La prueba busca dumps privados en:

- tests/dumps/<game>/<scene>.bin;
- o la ruta de NATIVERES_TESTS.

Cada escena tiene un baseline expected.txt con:

- hash de la descripción del frame;
- diferencia media contra la imagen original.

Cada dump se reproduce dos veces:

1. ruta CPU/base;
2. ruta raw/vertex-cache equivalente a Vita.

La prueba falla cuando:

- cambia el hash sin baseline actualizado;
- cambia la imagen manteniendo el hash;
- la diferencia empeora;
- hay dump gaps no autorizados;
- falta una textura/paleta necesaria;
- el frame excede los límites de Vita;
- falta un dump que el baseline esperaba.

El margen visual observado es DIFF_TOLERANCE = 0.05.

Los PNG de regresión incluyen:

- imagen renderizada;
- imagen original ampliada;
- diferencia amplificada.

## Privacidad de dumps

Los dumps de juegos comerciales no se publican. Se mantienen en un directorio
privado y la prueba pasa sin ellos indicando que no hay escenas para reproducir.

PSP2XVita debe conservar esta regla:

- nunca subir ISOs, dumps comerciales ni framebuffer capturado del usuario;
- el repo puede contener fixtures sintéticos;
- los dumps reales se guardan localmente;
- los logs pueden anonimizar Title ID si el usuario lo pide;
- los baselines privados se regeneran solo con autorización del desarrollador.

## Pruebas reutilizables

El directorio replay/tests contiene pruebas enfocadas en:

- accuracy pins;
- black texels;
- copy back;
- covered tiles;
- curvas;
- gaps de dump;
- posiciones GE;
- profundidad God of War;
- hidden draws;
- late sky;
- texturas excluidas;
- magnificación;
- marked tiles;
- plane depth;
- slope mip;
- stencil;
- texel grid;
- tie levels;
- top rows;
- rutas sin textura;
- zero alpha.

Esto demuestra una estrategia útil: cada corrección gráfica debe tener una
prueba aislada, no solo una prueba global.

## Qué llevar a PSP2XVita

### Desde el primer día

- replay PC;
- parser de dump;
- hash de descripción de frame;
- diferencia visual;
- baseline por escena;
- modo trace;
- detección de dump gaps;
- separación entre fallo core y fallo Vita.

### Después de la primera integración

- exportar dumps desde Vita bajo una opción explícita;
- asociar dump con Title ID, versión y sesión;
- exportar métricas de captura/VRAM/GXM;
- generar comparación automática;
- guardar fallback reason y frame number.

### No activar todavía

- filtros nuevos;
- cambios experimentales de shaders;
- modificaciones de rasterizador;
- optimizaciones raw;
- benchmark sin baseline.

## Primera prueba propuesta

Antes de ejecutar el plugin en Vita:

1. reproducir el core/replay de NativeRes en PC;
2. ejecutar la regresión sin dumps para validar el harness;
3. obtener un dump privado de MTX Mototrax;
4. reproducirlo en ambas rutas;
5. generar PNG original/render/diff;
6. verificar que no existan gaps;
7. registrar hash y diferencia base;
8. solo entonces compilar el plugin para Vita.

## Limitación actual

El entorno de trabajo usado para PSP2XVita no contiene Cargo/Rust, VitaSDK ni
los dumps privados. Por eso la auditoría estática no equivale todavía a una
regresión ejecutada.

## Resultado

El replay PC es el puente correcto entre investigación y hardware. Reduce el
riesgo, permite comparar cada cambio y nos dice si el problema está en la
captura común o en la integración GXM.

El siguiente trabajo será convertir esta cadena en el plan de pruebas formal de
PSP2XVita y mapear el Grupo E: build reproducible, toolchain y orden de
validación sin GitHub Actions automáticas.
