# Auditoría NativeRes — Grupo E: build reproducible y validación

**Fecha:** 2026-12-27  
**Proyecto:** PSP2XVita  
**Referencia auditada:** `Divi-0/adrenaline-native-res`

## Objetivo

Definir una ruta reproducible para compilar y validar la base NativeRes, separando las pruebas del core en PC de la compilación e instalación de los plugins PSP/Vita.

Esta auditoría no ejecuta GitHub Actions ni instala nada en una PS Vita.

## Toolchain confirmado

- `docker/Dockerfile` parte de `vitasdk/vitasdk:minimal`.
- Instala taiHEN, PSPDev, Rust estable y el nightly fijado `nightly-2026-10-01`, incluyendo `rust-src`.
- Targets declarados en `scripts/env.sh`:
  - Vita: `armv7-sony-vita-newlibeabihf`
  - PSP: `mipsel-sony-psp`
- `.cargo/config.toml` fija `RUST_MIN_STACK = "16777216"` para las pruebas del core.
- `scripts/build.sh` prueba `nativeres-core`, compila `nativeres-replay`, ejecuta la regresión y después construye el plugin.
- `scripts/build-plugin.sh` compila primero PSP, empaqueta sus programas, compila Vita con `-Z build-std=core,compiler_builtins` y enlaza con VitaSDK.
- El shadercompiler es opcional. Solo se requiere al modificar shaders y disponer de `ur0:data/libshacccg.suprx`.

## Comandos reproducibles

PowerShell:

```powershell
docker build -t nativeres-sdk .\docker
docker run --rm -v "${PWD.Path}:/src" -w /src nativeres-sdk bash -lc "sh scripts/build.sh"
```

Git Bash/Linux:

```bash
docker build -t nativeres-sdk docker
docker run --rm -v "$PWD:/src" -w /src nativeres-sdk bash -lc "sh scripts/build.sh"
```

El modo `all` se reserva para regenerar el shadercompiler. No se usará en la primera prueba base.

## Artefactos esperados

- `target/nativeres.prx`: plugin PSP.
- `target/adrenaline-native-res.suprx`: plugin Vita.
- Otros archivos de `target/` son intermedios y no deben confundirse con un plugin listo para instalar.

## GitHub Actions auditadas

### Release

Archivo: `.github/workflows/release.yml`  
SHA auditado: `f2ce8313`

Solo se activa:

- al subir un tag `v*`; o
- manualmente con `workflow_dispatch`.

Construye la imagen Docker, ejecuta `scripts/build.sh`, sube el plugin como artifact y publica una release únicamente si el evento fue un tag.

Conclusión: no es una CI obligatoria para cada commit. PSP2XVita puede avanzar con compilación local.

### Pages

Archivo: `.github/workflows/pages.yml`  
SHA auditado: `9695c95b`

Solo publica `site/` en GitHub Pages. No compila el core ni los plugins y no afecta la validación técnica.

## Orden de validación

### G0 — Auditoría estática

- Confirmar cambios, SHA, licencia y dependencias.
- Proteger hooks, handoff, fallback, CDRAM, hold VRAM y límites de memoria.
- Toda modificación debe tener hipótesis, log y prueba asociada.

### G1 — Core y replay en PC

- Ejecutar pruebas de `nativeres-core`.
- Compilar `nativeres-replay`.
- Ejecutar el harness de regresión.
- Si no existen dumps, registrar explícitamente que la regresión quedó omitida por falta de fixtures.

### G2 — Dump privado de MTX Mototrax

- Capturar una escena real sin publicar ISO ni dump.
- Reproducir por CPU y por raw/vertex-cache.
- Exportar PNG original, render y diff.
- Registrar hash, diferencia media, gaps y límites.

### G3 — Compilación PSP/Vita

- Compilar dentro de la imagen fijada.
- Comprobar la generación de `nativeres.prx` y `adrenaline-native-res.suprx`.
- No instalar en Vita mientras G1 y G2 no estén documentadas.

### G4 — Smoke test en Vita

- Instalar de forma reversible.
- Arrancar Adrenaline con fallback Sony disponible.
- Recoger logs de arranque, Title ID, hooks, captura, GPU, texturas, waits, fallback y errores.
- Probar primero menú y una escena sencilla.

### G5 — Baseline NativeRes

- Probar MTX Mototrax a 960x544.
- Conservar el FPS original como objetivo; no declarar éxito solo por alcanzar la resolución.
- Medir frame time, FPS, memoria, CDRAM, draws, texturas y fallbacks.
- Comparar contra la salida Sony 480x272 escalada.

### G6 — PSP2XVita

- Integrar perfiles por Title ID sin modificar la ruta general.
- Activar quirks solo con evidencia de dump o telemetría.
- Añadir filtros como módulos opt-in después de estabilizar la ruta base.
- Registrar soluciones específicas en `game_profiles/`, nunca como parches globales sin prueba.

## Estado y siguiente paso

La auditoría estática del toolchain terminó. El entorno actual no tiene Cargo/Rust, VitaSDK, PSPDev ni Docker, por lo que no se afirma que el build haya sido ejecutado.

El siguiente paso técnico es preparar el primer caso reproducible de G1/G2 y, cuando la laptop esté disponible, ejecutar localmente el Docker build. GitHub Actions queda reservado para una futura release o para una necesidad concreta.
