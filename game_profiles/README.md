# Perfiles de juegos

Esta carpeta contiene soluciones específicas para juegos PSP que no funcionan correctamente con la configuración común.

## Regla

Un perfil no modifica directamente el núcleo. Solo puede activar opciones documentadas y debe estar respaldado por logs, replay o una prueba reproducible.

## Estructura

~~~text
game_profiles/
  registry.toml
  titles/
    PLANTILLA.toml
  evidence/
    PLANTILLA.md
~~~

## Flujo

1. Reproducir el problema con configuración común.
2. Guardar logs y replay.
3. Registrar el Title ID y la versión del juego.
4. Crear un perfil experimental.
5. Cambiar una sola opción.
6. Repetir el benchmark.
7. Registrar mejora y regresiones.
8. Promover, mantener experimental o retirar.

## Estados

- disabled
- experimental
- validated
- regression
- unsupported
- retired

## Prohibiciones

- No modificar memoria arbitrariamente.
- No saltar validaciones de VRAM.
- No ocultar un fallback como renderizado nativo completo.
- No copiar un perfil a otro juego sin evidencia.
- No añadir un hook nuevo sin auditoría de ABI.

## Prioridad

El núcleo común siempre se prueba primero. El perfil solo se carga después de comprobar que el problema realmente depende del juego o de una variante concreta.