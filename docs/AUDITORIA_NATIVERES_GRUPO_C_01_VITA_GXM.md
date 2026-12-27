# Auditoría NativeRes Grupo C — Vita, GXM, memoria y diagnóstico

Fecha: 2026-12-27
Referencia: Divi-0/adrenaline-native-res, rama main

## Conclusión

El lado Vita de NativeRes ya separa correctamente:

- arranque e integración con Adrenaline;
- captura;
- handoff de frames;
- renderizado;
- presentación;
- memoria GPU;
- texturas;
- logs;
- estadísticas.

La primera integración de PSP2XVita debe conservar esa separación. Las mejoras
propias deben entrar como perfiles, observabilidad y fallback, no dentro del
renderer base desde el primer día.

## Arranque del plugin

Archivo: vita/src/plugin.rs
SHA: 8d1762cddb1503c29ffcd74c88f8e0d9883bfa60

El hilo de inicio:

1. espera y localiza AdrenalineUser;
2. comprueba que ScePspemu esté cargado;
3. verifica configuración y ubicación del Memory Stick;
4. instala hooks de display e IO;
5. instala el plugin PSP dentro de Adrenaline;
6. espera el arranque de las hebras de Adrenaline hasta 10 segundos;
7. registra resultado de hooks y tiempos;
8. inicia captura.

La carga tiene diagnósticos explícitos para:

- Adrenaline no encontrado;
- PSPemu no cargado;
- configuración incompatible;
- hooks incompletos;
- arranque de Adrenaline no observado.

Esto debe convertirse en la primera capa de logs de PSP2XVita, conservando
códigos y estados en vez de mensajes ambiguos.

## Captura Vita

Archivo: vita/src/capture.rs
SHA: 19233033df050a2c6f06f9b56c115c6ebeea7f85

El módulo concentra:

- hilo de captura;
- lectura de RAM PSP;
- solicitudes y spans VRAM;
- medición de copias;
- hashes de frame/draw/input;
- detección de datos stale;
- observación de RAM modificada;
- arenas de vértices, índices y listas;
- opciones de diagnóstico;
- sincronización con el plugin PSP.

Hay instrumentación para observar:

- frame capturado;
- frame completado;
- flips repetidos;
- líneas copiadas;
- cambios de VRAM;
- hashes dibujados;
- partes del frame;
- inputs;
- lecturas modificadas;
- RAM stale;
- tiempos de copia.

Es una base excelente para los logs abundantes que requiere PSP2XVita.

## Frame loop

Archivo: vita/src/frame_loop.rs
SHA: f4fd13d52d4ef27366dcbbe813352361b7af872f

El frame loop utiliza escala 2.0 y trabaja a partir de frames ya capturados.

Secuencia simplificada:

1. espera brevemente un frame nuevo si está por llegar;
2. asegura que la GPU haya terminado el frame anterior;
3. adquiere el frame más reciente;
4. informa qué memoria sigue usando la pantalla/GPU;
5. verifica si el framebuffer fue producido por el GE;
6. rechaza la ruta nativa para imágenes escritas por CPU/movies;
7. espera memoria de índices y texturas;
8. prepara targets, feedback y offscreen buffers;
9. dibuja el frame con GXM;
10. publica el target como imagen mostrable.

Decisiones de fallback observadas:

- renderer desactivado: conserva la ruta original;
- framebuffer escrito por CPU: se usa la imagen de Sony escalada;
- memoria GPU insuficiente: no se fuerza un frame inválido;
- texturas tardías: conserva la última imagen válida;
- frame demasiado tarde: puede mantener el último frame en vez de mostrar un
  cambio brusco;
- juego recién iniciado o después de salir: evita mostrar la imagen del juego
  anterior;
- frame incompleto: no se presenta como render nativo completo.

Esta política debe conservarse sin cambios en el primer port.

## Presentación y hooks de display

Archivo: vita/src/display_hooks.rs
SHA: f581fa16bbbec2bd0a4aedbbdff01d3d9e982b9f

El módulo integra NativeRes en el ciclo de presentación de Adrenaline.

Controla:

- instalación de hooks de display;
- contexto Vita;
- buffer en cola;
- swaps;
- si se está mostrando NativeRes o Sony;
- estado de arranque de Adrenaline;
- timing de LCD sync;
- perfil de dibujo;
- publicación de estadísticas;
- protección de frames tardíos;
- copia temprana de la imagen Sony cuando hace falta.

La presentación no se decide solo por “hay un frame”. También depende de que
el frame pueda conservarse, que la GPU termine y que no se rompa la transición
entre juegos, menú, movies y suspensión.

## Memoria GPU y CDRAM

Archivo: vita/src/gpu_memory.rs
SHA: a030c63065c7dee9767146d368093ec1fadcfe97

NativeRes separa:

- memoria no cacheada para buffers que GPU escribe;
- memoria cacheada para datos que CPU llena una vez y GPU lee;
- CDRAM para targets offscreen;
- mapeo explícito mediante sceGxmMapMemory.

El valor crítico es:

- CDRAM_RESERVE: 2 MiB reservados para Sony/PSPemu y movies;
- CDRAM_UNIT: 256 KiB.

La reserva no es opcional: el proyecto documenta que algunos juegos pueden
colgarse durante movies si NativeRes ocupa demasiada CDRAM.

Esto responde parcialmente a la idea de usar más memoria Vita: la memoria
disponible no es toda intercambiable; hay que reservar recursos para Adrenaline,
PSPemu, movies y suspend/resume.

## Texturas y targets

Archivo: vita/src/gpu_textures.rs
SHA: d1dac272812851934324732a0c35d5ab678fbde9

NativeRes evita depender de vita2d para las texturas principales porque:

- vita2d añadía buffers depth/stencil innecesarios;
- las texturas se filtraban/leakeaban con reemplazos;
- CDRAM se agotaba rápidamente;
- crear texturas era costoso.

Usa:

- memoria principal mapeada para GPU;
- textura/arena phycont de 6 MiB;
- bloques propios cuando la arena no alcanza;
- targets compartidos por tamaño;
- texturas de paleta con sus datos;
- render targets separados;
- liberación explícita.

La textura cache y los targets deben auditarse antes de añadir filtros, porque
un filtro puede multiplicar memoria y tiempo de creación.

## GXM y programas

Archivos:

- vita/src/gxm.rs, SHA e25367bf64c8a4c9276ec680123a234eab36c355;
- vita/src/programs.rs, SHA 9450df9282c512dbb79dfc12ade7e767ee4ef5c9.

GXM define:

- formatos de textura PSP;
- superficies de color y depth;
- render targets;
- blend;
- stencil;
- culling;
- atributos de vértice;
- programas de vértice/fragmento;
- variantes de lectura de framebuffer;
- programas para texturas, alpha, blend, magnificación y targets.

Los filtros tipo PPSSPP no deben añadirse aquí inmediatamente. Primero hay que
medir el coste de la ruta existente y añadir una variante de shader detrás de
una opción, con fallback si no se puede crear.

## CPU ARM y afinidad

Archivo: vita/src/threads.rs
SHA: fb2c2c01414c44297359c7afdcd6f14ff767f8b0

NativeRes mide el tiempo de CPU por hilo y puede cambiar la afinidad.

Hallazgo:

- los hilos del renderer permanecen normalmente en cores 0–2;
- el core 3 usa la máscara 0x80000;
- el kernel la rechaza para aplicaciones normales;
- solo una extensión puede ofrecer el core 3.

Por tanto, el ARM sí puede ayudar, pero no debemos asumir cuatro cores libres.
La medición debe separar:

- CPU de PSPemu;
- captura;
- walk de listas;
- copia VRAM;
- texturas;
- render/presentación;
- tiempo idle;
- GPU.

## Logs y métricas

Archivos:

- vita/src/log.rs, SHA 5458cbc010c0a59c238e6bdf7c374dbdc56c7716;
- vita/src/render_log.rs, SHA c04e23ca55f962087c4897a85debe15164cfeefa;
- vita/src/render_stats.rs, SHA 78d89dd3abc11cf1a53b8ef157749a5c52b9b12e2.

NativeRes posee:

- log de arranque y hooks;
- writer thread;
- flush por umbral de 16 KiB;
- render log circular de 40 KiB;
- estadísticas de captura y renderer;
- tiempos de GPU, captura, texturas y presentación;
- conteos de draws, texturas, fallos, targets, copias, waits y fallback.

Esto es suficiente para construir la primera matriz de diagnóstico. PSP2XVita
no necesita inventar un sistema de logs desde cero; debe añadir códigos de
problema, Title ID, perfil activo y dump asociable a cada sesión.

## Qué conservar intacto

- orden de arranque;
- separación capture/frame_loop/display_hooks;
- reserva de CDRAM;
- política de memoria GPU;
- handoff de frames;
- fallback de CPU/movie;
- espera de GPU;
- hold VRAM;
- logs de arranque;
- render stats;
- afinidad conservadora.

## Qué añadir alrededor

- modo diagnóstico PSP2XVita;
- identificador de sesión;
- perfil ULES00581;
- códigos de fallback normalizados;
- dump de frame cuando el usuario lo solicite;
- benchmark de FPS/frame time;
- comparación de imagen original y render dual;
- opción de filtros desactivada por defecto;
- reporte de recursos GPU/CPU.

## Riesgos

- tomar CDRAM usada por movies puede colgar el juego;
- crear texturas mediante la ruta equivocada puede agotar memoria;
- mostrar un frame recién capturado sin proteger sus buffers puede producir
  geometría corrupta;
- esperar demasiado mejora integridad pero puede reducir FPS;
- mover hilos a cores no permitidos no funciona;
- un filtro puede elevar el coste de fragmentos y memoria;
- presentar el frame incorrecto rompe transiciones y savestates.

## Resultado

El Grupo C confirma que NativeRes ya resolvió la mayor parte de la integración
Vita. PSP2XVita debe aprovecharla y concentrarse en:

1. perfiles;
2. diagnóstico;
3. fallback;
4. medición;
5. filtros opcionales;
6. soluciones por juego.

El siguiente paso es auditar el Grupo D: replay, dumps, comparación de imágenes
y pruebas de regresión en PC.
