# PSP2XVita

Proyecto para llevar los juegos de PSP a la resolución nativa de PS Vita (960x544), aprovechando Adrenaline, el hardware PSP integrado y la GPU de Vita.

## Objetivo

Construir una capa gráfica modular que conserve la ejecución PSP existente y permita reconstruir/renderizar la escena en la GPU Vita, con compatibilidad progresiva, registros abundantes y fallback seguro.

La meta inicial no es reemplazar Adrenaline ni portar PPSSPP completo. La meta es observar, capturar, reproducir y mejorar gradualmente la ruta gráfica.

## Estado actual

**Fase 0 — Investigación, auditoría y laboratorio portátil**

- Investigación técnica base completada.
- NativeRes seleccionado como base funcional de referencia.
- Adrenaline 8.1 definido como objetivo de compatibilidad.
- Auditorías de NativeRes completadas: protocolo, captura, Vita/GXM, replay y toolchain.
- Núcleo portátil inicial creado para protocolo, memoria, VRAM, logs y replay sintético.
- Perfiles y matriz de compatibilidad preparados.
- Importador reproducible de NativeRes preparado, pero todavía no ejecutado en la laptop.
- Sin integración PSPemu/GXM en este repositorio todavía.
- Sin plugin PSP/Vita ejecutable de PSP2XVita todavía.
- Sin GitHub Actions por ahora: el trabajo inicial será local y reproducible.

La diferencia entre documentación, laboratorio portátil e integración real está registrada en [Auditoría de integración — estado real](docs/AUDITORIA_INTEGRACION_01_ESTADO_REAL.md).

## Primer objetivo verificable

El primer objetivo práctico es `MTX Mototrax` (`ULES00581`): reconstruir una escena real a 960x544 manteniendo sus 30 FPS nativos, con logs, replay y fallback. Se eligió porque NativeRes ya lo probó a 30/30 FPS y porque sus display lists cambian durante cada frame, lo que permite validar captura y VRAM de forma exigente.

Más detalles: [MVP 01 — primer juego a resolución nativa](docs/MVP_01_PRIMER_JUEGO.md).

## Ruta de desarrollo

1. Auditar y congelar una base funcional de NativeRes.
2. Preparar localmente el snapshot exacto dentro de `integrations/nativeres/`.
3. Confirmar compilación local y funcionamiento sin modificaciones.
4. Integrar gradualmente los plugins PSP/Vita y revalidar hooks contra Adrenaline 8.1.
5. Crear modo de observación segura y logs.
6. Crear un homebrew PSP de pruebas para comandos GE controlados.
7. Implementar captura y replay.
8. Mejorar progresivamente el renderer GXM.
9. Añadir perfiles por juego y fallback automático.
10. Incorporar filtros después de estabilizar la resolución nativa.

La secuencia de build y validación está documentada en [Grupo E — build reproducible y toolchain](docs/AUDITORIA_NATIVERES_GRUPO_E_01_BUILD_TOOLCHAIN.md), y el primer build local en [Integración 04](docs/INTEGRACION_04_PRIMER_BUILD_LOCAL.md).

## Documentación técnica destacada

- [Auditoría de integración — estado real](docs/AUDITORIA_INTEGRACION_01_ESTADO_REAL.md)
- [Dependencias y perfiles de build](docs/AUDITORIA_INTEGRACION_02_DEPENDENCIAS_BUILD.md)
- [Preparación reproducible de NativeRes](docs/INTEGRACION_03_PREPARAR_BASE.md)
- [Primer build local](docs/INTEGRACION_04_PRIMER_BUILD_LOCAL.md)
- [Manifiesto de archivos NativeRes congelados](docs/MANIFIESTO_INTEGRACION_01_NATIVERES.md)
- [Decisión de usar NativeRes como base funcional](docs/DECISION_02_BASE_FUNCIONAL_NATIVERES.md)
- [Matriz inicial de compatibilidad](docs/MATRIZ_COMPATIBILIDAD_01_NATIVERES.md)

## Principios

- No tocar lo que ya funciona sin una prueba de regresión.
- Mantener PSPemu y Adrenaline como ruta principal de ejecución.
- Separar captura, parser, recursos, renderer, filtros y perfiles.
- Registrar suficiente información para explicar cada fallo.
- Validar primero con pruebas controladas y después con juegos comerciales.
- Usar GitHub Actions solo cuando aporte valor real; la compilación principal será local.

## Estructura actual y prevista

```text
core/                    Núcleo portátil de contratos y replay sintético
integrations/nativeres/  Snapshot NativeRes auditado, separado durante la validación
psp/                     Previsto: hooks y captura dentro de PSPemu
vita/                    Previsto: renderer GXM y presentación
replay/                  Previsto: capturas y reproducción de frames
game_profiles/           Reglas específicas por juego
filters/                 Previsto: postprocesado opcional
tests/                   Previsto: pruebas unitarias y escenas controladas
tools/                   Previsto: decodificación de logs y métricas
docs/                    Arquitectura, decisiones, auditorías y compatibilidad
```

## Licencia

GPL-3.0-or-later. Las partes tomadas de otros proyectos conservarán sus avisos y se revisarán antes de incorporarse.

## Estado del proyecto

La investigación inicial, la revisión de actualizaciones y la auditoría de la base NativeRes están documentadas. El laboratorio portátil ya comenzó y el importador reproducible está preparado. Todavía no se afirma que exista una integración Vita funcional; el siguiente paso es preparar y compilar localmente el snapshot auditado, conservando su comportamiento antes de añadir PSP2XVita por capas.
