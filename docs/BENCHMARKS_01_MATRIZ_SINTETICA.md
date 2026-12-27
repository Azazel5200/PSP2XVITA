# Matriz de benchmarks 01 — pruebas sintéticas y medición

## Objetivo

Medir cada módulo por separado antes de optimizar juegos reales. Ninguna optimización se acepta si no demuestra una mejora sin aumentar pérdidas, fallbacks o errores visuales.

## Reglas

- Cada prueba debe ser reproducible.
- La escena debe tener una versión mínima y una versión de estrés.
- Se miden CPU, GPU, memoria, latencia, frames completos y fallbacks.
- Se compara antes/después usando el mismo escenario.
- No se activa una optimización global por mejorar un solo caso sin revisar regresiones.

## Benchmarks

| ID | Módulo | Prueba principal | Métricas |
|---|---|---|---|
| B01 | ring | saturación, pérdida y wraparound | secuencias, eventos perdidos, recuperación |
| B02 | display lists | stall, CALL/RET, SIGNAL/FINISH y límites | comandos, stack, tiempo, truncamiento |
| B03 | VRAM | rangos, generaciones y copia incompleta | bytes, espera, stale, frames retenidos |
| B04 | frame builder | geometría, texturas, depth y límites | vertices, índices, draws, memoria |
| B05 | workers ARM | recorder, copier, texture worker y colas | CPU, afinidad, prioridad, espera |
| B06 | texture cache | hits, misses, invalidación y paletas | decodificación, staging, pendientes |
| B07 | renderer GXM | escenas 2D, 3D, depth y aliasing | draw calls, GPU, targets, resolución |
| B08 | fallback | ring ausente, VRAM atrasada y GPU tardía | recuperación, modo mostrado, errores |
| B09 | optimización | comparación antes/después | mejora, costo, regresiones |

## Aceptación común

- ningún acceso fuera de rango;
- ningún dato incompleto consumido como válido;
- fallback explícito;
- métricas reproducibles;
- replay o escena sintética;
- comparación antes/después;
- posibilidad de desactivar la optimización.

## Resultado esperado

La matriz debe identificar si el cuello de botella está en lectura de RAM, copia de VRAM, parseo, construcción, texturas, CPU ARM, GPU Vita, sincronización o presentación. Sin esa separación, optimizar solo mueve el problema.
