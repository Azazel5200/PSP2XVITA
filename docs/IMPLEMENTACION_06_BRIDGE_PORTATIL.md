# Implementación 06 — adaptador portátil de observación

**Fecha:** 2026-12-27  
**Archivo:** `core/src/bridge.rs`

## Qué se implementó

Se añadió la primera pieza de código del puente PSP2XVita–NativeRes:

- `EventSnapshot`: evento sin punteros;
- `CaptureSnapshot`: estado de captura sin dependencias Vita;
- `DiagnosticCode`: códigos acotados;
- `BridgeAction`: acciones descriptivas;
- `BridgeObserver`: estado de sesión, frame, secuencias y pérdidas.

El módulo se expone desde `core/src/lib.rs` y conserva `#![no_std]`.

## Qué detecta

- eventos observados;
- cambio de sesión;
- salto de secuencia/ring gap;
- frontera de frame por `EVENT_FRAMEBUFFER_FLIP`;
- VRAM pendiente;
- fallback Sony;
- adaptador desactivado.

## Qué no hace

- no instala hooks;
- no llama a GXM;
- no accede a direcciones Vita;
- no modifica display lists;
- no altera el fallback;
- no asigna memoria dinámica;
- no bloquea el hilo de captura.

## Por qué es útil

Este módulo permite probar la lógica de diagnóstico con eventos sintéticos antes de conectarla a NativeRes. Si el adaptador falla, el problema queda aislado en el plano de control y no en la ejecución PSP/Vita.

## Pruebas incluidas

- eventos normales y conteo de frames;
- pérdida de secuencia;
- cambio de sesión;
- VRAM pendiente y fallback;
- observador desactivado.

Estas pruebas aún no se han ejecutado porque el entorno no tiene Cargo/Rust. El código se debe validar con `cargo test -p psp2xvita-core` cuando la laptop esté disponible.

## Siguiente adaptación

Después del baseline NativeRes, un lector específico convertirá:

- `RawEvent` → `EventSnapshot`;
- `RingHeader` → sesión/Title ID/contadores;
- `VramRequestTable` → `CaptureSnapshot`;
- estadísticas de frame loop → resultado de presentación.

La conversión se mantendrá separada del observador portátil.
