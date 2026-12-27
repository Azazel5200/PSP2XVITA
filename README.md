# PSP2XVita

Proyecto para llevar los juegos de PSP a la resolución nativa de PS Vita (960x544), aprovechando Adrenaline, el hardware PSP integrado y la GPU de Vita.

## Objetivo

Construir una capa gráfica modular que conserve la ejecución PSP existente y permita reconstruir/renderizar la escena en la GPU Vita, con compatibilidad progresiva, registros abundantes y fallback seguro.

La meta inicial no es reemplazar Adrenaline ni portar PPSSPP completo. La meta es observar, capturar, reproducir y mejorar gradualmente la ruta gráfica.

## Estado actual

**Fase 0 — Preparación y auditoría**

- Investigación técnica base completada.
- NativeRes seleccionado como base funcional de referencia.
- Adrenaline 8.1 definido como objetivo de compatibilidad.
- Repositorio creado.
- Revisión de actualizaciones de NativeRes, Adrenaline, GePatch y GePatch Ultra registrada.
- Auditoría estática de la base congelada en preparación.
- Núcleo portátil inicial creado: protocolo PSP-Vita y ring de logs.
- Sin integración PSPemu/GXM todavía.
- Sin GitHub Actions por ahora: el trabajo inicial será local y reproducible.

## Primer objetivo verificable

El primer objetivo práctico es `MTX Mototrax` (`ULES00581`): reconstruir una escena real a 960x544 manteniendo sus 30 FPS nativos, con logs, replay y fallback. Se eligió porque NativeRes ya lo probó a 30/30 FPS y porque sus display lists cambian durante cada frame, lo que permite validar captura y VRAM de forma exigente.

Más detalles: [MVP 01 — primer juego a resolución nativa](docs/MVP_01_PRIMER_JUEGO.md).

## Ruta de desarrollo

1. Auditar y congelar una base funcional de NativeRes.
2. Confirmar compilación local y funcionamiento sin modificaciones.
3. Revalidar hooks contra Adrenaline 8.1.
4. Crear modo de observación segura y logs.
5. Crear un homebrew PSP de pruebas para comandos GE controlados.
6. Implementar captura y replay.
7. Mejorar progresivamente el renderer GXM.
8. Añadir perfiles por juego y fallback automático.
9. Incorporar filtros después de estabilizar la resolución nativa.

## Principios

- No tocar lo que ya funciona sin una prueba de regresión.
- Mantener PSPemu y Adrenaline como ruta principal de ejecución.
- Separar captura, parser, recursos, renderer, filtros y perfiles.
- Registrar suficiente información para explicar cada fallo.
- Validar primero con pruebas controladas y después con juegos comerciales.
- Usar GitHub Actions solo cuando aporte valor real; la compilación principal será local.

## Estructura prevista

~~~text
core/          Parser GE, estado, recursos y construcción de frames
psp/           Hooks y captura dentro de PSPemu
vita/          Renderer GXM y presentación
replay/        Capturas y reproducción de frames
game_profiles/ Reglas específicas por juego
filters/       Postprocesado opcional
tests/         Pruebas unitarias y escenas controladas
tools/         Decodificación de logs y métricas
docs/          Arquitectura, decisiones y compatibilidad
~~~

## Licencia

GPL-3.0-or-later. Las partes tomadas de otros proyectos conservarán sus avisos y se revisarán antes de incorporarse.

## Estado del proyecto

La investigación inicial y la revisión de actualizaciones están documentadas. La implementación inicial del núcleo portátil ya comenzó. El siguiente paso es validar sus estructuras y preparar la integración de captura sin activar todavía el renderer GXM.
