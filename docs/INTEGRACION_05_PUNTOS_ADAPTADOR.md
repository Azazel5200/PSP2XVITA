# Integración 05 — puntos concretos del adaptador PSP2XVita

**Fecha:** 2026-12-27  
**Referencia:** NativeRes `944e556cea317bf112043ba3bf8bc06460647f9b`

## Objetivo

Ubicar los puntos donde la capa PSP2XVita puede observar NativeRes sin duplicar hooks ni alterar el renderer durante el baseline.

## Punto 1 — contrato compartido

Archivo NativeRes: `core/src/event_ring.rs`

Elementos utilizables:

- `RawEvent`: evento PSP de 32 bytes;
- `RingHeader`: cabecera de 64 bytes;
- `RingSource`: interfaz de lectura;
- `session`: cambia al arrancar una sesión;
- `write_count`, `vita_handled`, `sync_timeouts`;
- `title_id`;
- eventos de listas, stall, framebuffer flip, sync, contexto, GE state y called lists.

El adaptador debe consumir una vista de estos datos, no punteros internos ni estructuras privadas del renderer.

## Punto 2 — lado PSP

Archivo: `psp/src/main.rs`

NativeRes expone:

- `ring()`: dirección del ring compartido;
- `table()`: dirección de la tabla VRAM;
- lecturas/escrituras volátiles;
- hooks de enqueue, stall, framebuffer, sync y contexto;
- llamada a la función original en cada hook.

Regla: PSP2XVita no instalará hooks duplicados en esas mismas funciones durante el primer MVP. Observará el ring producido por NativeRes y conservará la ejecución original.

## Punto 3 — captura Vita

Archivo: `vita/src/capture.rs`

La captura utiliza `RingReader` y convierte los eventos mediante `Event::from_ring`.

Puntos de observación seguros:

- después de decodificar un evento;
- al detectar `EVENT_FRAMEBUFFER_FLIP`;
- al cerrar o marcar una lista;
- al registrar pérdidas de secuencia;
- al actualizar solicitudes VRAM;
- al publicar estadísticas de captura.

No se debe añadir formateo pesado dentro del lector ni bloquear el hilo de captura.

## Punto 4 — correlación de frame

`EVENT_FRAMEBUFFER_FLIP` es la primera frontera útil para PSP2XVita:

- incrementa el frame lógico del adaptador;
- relaciona eventos PSP con la salida de captura;
- permite contar pérdidas y timeouts por frame;
- permite comparar el frame NativeRes con el replay posterior.

El contador del adaptador no sustituye al número interno de NativeRes; ambos se registrarán hasta demostrar equivalencia.

## Punto 5 — arranque

Archivo: `vita/src/plugin.rs`

NativeRes:

1. espera AdrenalineUser;
2. instala hooks de display/IO;
3. instala el plugin PSP;
4. espera el arranque de Adrenaline;
5. inicia captura y opciones.

El adaptador se inicializará después de que NativeRes confirme sus hooks y antes de que la captura publique el primer frame, pero debe poder desactivarse sin impedir el arranque.

## Punto 6 — frame loop y fallback

Archivos:

- `vita/src/frame_loop.rs`;
- `vita/src/display_hooks.rs`;
- `vita/src/render_stats.rs`.

El adaptador solo observará:

- frame válido publicado;
- frame retenido;
- GPU tardía;
- espera de texturas;
- fallback a imagen Sony;
- frame mostrado y terminado.

No decidirá el fallback durante el baseline. NativeRes seguirá siendo la autoridad de presentación.

## Datos mínimos del puente

Por sesión:

- Title ID;
- sesión NativeRes;
- versión/commit;
- configuración activa.

Por frame:

- contador de flip;
- eventos observados;
- secuencias perdidas;
- listas recorridas;
- VRAM pendiente/lista;
- tiempos de captura;
- tiempo GPU;
- resultado de presentación;
- razón de fallback.

## Primer módulo previsto

```text
psp2xvita_bridge/
  snapshot.rs       vista estable sin punteros
  observer.rs       consume eventos y estadísticas
  diagnostics.rs    códigos de log
  profile_gate.rs   decide si un perfil puede activarse
```

El módulo no llamará directamente a GXM ni instalará hooks en su primera versión.

## Pruebas antes de hardware

1. Ring sintético con eventos normales.
2. Ring con secuencia perdida.
3. Cambio de sesión.
4. Title ID válido e inválido.
5. Framebuffer flip y correlación de frame.
6. VRAM pendiente y timeout.
7. Fallback observado.
8. Adaptador desactivado sin alterar el resultado.

## Resultado

El puente comienza como observador del ring, captura y estadísticas NativeRes. Solo después de demostrar correlación y estabilidad podrá emitir decisiones opt-in.
