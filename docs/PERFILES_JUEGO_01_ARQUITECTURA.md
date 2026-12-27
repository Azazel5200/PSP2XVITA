# Sistema de perfiles por juego 01

## Objetivo

Permitir soluciones específicas para juegos problemáticos sin modificar el núcleo común ni ocultar excepciones dentro del renderer.

## Principio

La ruta general funciona con configuración neutral. Un perfil se activa únicamente cuando coincide el Title ID y existe evidencia documentada.

Cada regla debe indicar:

- síntoma observado;
- causa probable;
- solución;
- costo;
- log de confirmación;
- benchmark;
- fallback;
- forma de desactivación.

## Ubicación

~~~text
game_profiles/
  README.md
  registry.toml
  common.toml
  titles/
    TITLE_ID.toml
  evidence/
    TITLE_ID.md
~~~

Configuración, evidencia, capturas/replay y resultados deben permanecer separados.

## Datos previstos

~~~toml
title_id = "TITLE_ID"
name = "Juego de prueba"
enabled = false
status = "experimental"

[renderer]
mode = "native_2x"
scale = 2.0

[vram]
lookahead_blocks = 16
recent_frames = 2
wait_us = 5000

[textures]
filter = "original"
invalidate_on_write = true
framebuffer_aliasing = true

[workers]
recorder = true
copier = true
texture_worker = true
affinity_mask = 7

[fallback]
on_missing_vram = "original_framebuffer"
on_gpu_late = "last_valid_frame"
on_lost_events = "disable_renderer"

[logging]
level = "diagnostic"
trace_frames = 0
~~~

Los nombres definitivos se decidirán al auditar la configuración real.

## Estados

- disabled: perfil presente pero no activo;
- experimental: activo solo mediante opción;
- validated: probado en Vita con logs;
- regression: funcionó antes y una versión posterior lo rompió;
- unsupported: no existe ruta segura conocida;
- retired: reemplazado por otra solución.

## Problemas que pueden recibir perfil

- textura o lista en VRAM;
- generación atrasada;
- framebuffer usado como textura;
- depth reutilizado;
- formato o stride especial;
- CALL/RET o stall inusual;
- opcode desconocido;
- escena pesada;
- demasiados draws o texturas;
- vídeos entrelazados;
- savestate o salida al LiveArea problemática.

## Soluciones permitidas

- activar o desactivar workers;
- ajustar lookahead y ventanas de VRAM;
- cambiar estrategia de textura;
- habilitar framebuffer-as-texture;
- dividir escenas;
- retener un frame;
- seleccionar fallback;
- activar TRACE durante pocos frames;
- desactivar un filtro;
- seleccionar renderer alternativo.

No se permite saltarse validaciones ni modificar memoria arbitraria sin una prueba específica.

## Proceso

1. reproducir el problema con configuración neutral;
2. guardar logs y replay;
3. identificar el módulo responsable;
4. formular una hipótesis;
5. aplicar una sola opción;
6. repetir el benchmark;
7. comprobar imagen, rendimiento y fallback;
8. documentar la solución;
9. marcar el perfil experimental;
10. validarlo en varias sesiones;
11. promoverlo, marcarlo como regresión o retirarlo.

## Evidencia

Cada perfil debe documentar:

- juego, región y Title ID;
- firmware, Adrenaline y PSP2XVita;
- escena y pasos de reproducción;
- log relevante;
- frame/replay;
- solución y resultado;
- regresiones;
- estado.

## Primeros perfiles previstos

No se asignan juegos concretos hasta tener evidencia en Vita. La carpeta cubrirá:

- framebuffer-as-texture;
- listas extensas en VRAM;
- texturas que cambian cada frame;
- escenas pesadas;
- vídeos entrelazados;
- savestates y salida problemática.

## Resultado

Los juegos problemáticos tendrán un espacio independiente, trazable y reversible. El núcleo común permanecerá limpio.
