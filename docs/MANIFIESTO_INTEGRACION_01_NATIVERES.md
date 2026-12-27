# Manifiesto de integración 01 — NativeRes congelado

**Fecha:** 2026-12-27  
**Repositorio origen:** [Divi-0/adrenaline-native-res](https://github.com/Divi-0/adrenaline-native-res)  
**Commit base:** `944e556cea317bf112043ba3bf8bc06460647f9b`

Este manifiesto fija los archivos que se deben auditar o importar primero. Los SHA son de los blobs del commit base; no se debe sustituir silenciosamente un archivo por otro de `main`.

## Toolchain y build

| Archivo | SHA | Función |
|---|---|---|
| `Cargo.toml` | `299035571abdc7baaaf74b41173d93b4bf658631` | Workspace y crates |
| `docker/Dockerfile` | `534b4cde3d42e97218702ed270ca68567cca68a3` | Imagen VitaSDK/PSPDev/Rust |
| `.cargo/config.toml` | `7120f81ff14804a37afcd6341a54d289fe2edf0b` | Configuración de Cargo y pila |
| `scripts/env.sh` | `ddac82cbf129a90c750a07b45e365f2903ec079e` | Targets y entorno |
| `scripts/build.sh` | `c35b38f25ed4560ac711cf9a86ee81d13fabb21c` | Pruebas y build principal |
| `scripts/build-plugin.sh` | `3f505fb7a00ecf9d9a846ee36c1af854b476b8cf` | Build conjunto PSP/Vita |
| `scripts/build-psp-plugin.sh` | `84ea4c6c3d564fc6ba31827cf1dfc501bc71f3ab` | Build del plugin PSP |

## Core de captura

| Archivo | SHA | Función |
|---|---|---|
| `core/src/event_ring.rs` | `5b041c378c67f5afec9a8519c067cb94d79ff843` | Ring y eventos PSP–Vita |
| `core/src/psp_link.rs` | `7a0a1bbe568e4c2de4f763d64bc07f94b9f701e6` | Contrato de memoria compartida |
| `core/src/display_list.rs` | `d80f21ce8594e5a2e34c1358661a722025fc38cb` | Recorrido de display lists |
| `core/src/ge_state.rs` | `fb30d1e4ffbfcb91636f10a90c02a1f432386f5d` | Estado de la GE |
| `core/src/memory.rs` | `24213cb55e9fba2fdaed7462a68df5c671f8bf90` | RAM, VRAM y mirrors PSP |
| `core/src/frame_builder.rs` | `2189fc16f74884b49a49310cd30ca68e58d9c845` | Construcción de frames |
| `core/src/vram_requests.rs` | `3de934277fe337dee59fec2660ad46cd877ba1bb` | Solicitudes y retención de VRAM |
| `core/src/game_quirks.rs` | `37fb0b83b37dfcae846ed7a4d55b1c6fbf9f8ad4` | Quirks por Title ID |

## Lado PSP

| Archivo | SHA | Función |
|---|---|---|
| `psp/src/main.rs` | `a452fb876811d684025051f674faba456abb3d6e` | Hooks GE y publicación de eventos |
| `psp/src/copy.rs` | `3efbeeb9e09b0569e053ef46b972a8ad18d6cb6d` | Copia/probes de VRAM |

## Lado Vita/GXM

| Archivo | SHA | Función |
|---|---|---|
| `vita/src/plugin.rs` | `8d1762cddb1503c29ffcd74c88f8e0d9883bfa60` | Entrada del plugin e integración Adrenaline |
| `vita/src/capture.rs` | `19233033df050a2c6f06f9b56c115c6ebeea7f85` | Captura y métricas |
| `vita/src/frame_loop.rs` | `f4fd13d52d4ef27366dcbbe813352361b7af872f` | Adquisición y fallback de frames |
| `vita/src/display_hooks.rs` | `f581fa16bbbec2bd0a4aedbbdff01d3d9e982b9f` | Presentación y sincronización |
| `vita/src/gpu_memory.rs` | `a030c63065c7dee9767146d368093ec1fadcfe97` | Memoria GPU/CDRAM |
| `vita/src/gpu_textures.rs` | `d1dac272812851934324732a0c35d5ab678fbde9` | Arena y texturas |
| `vita/src/gxm.rs` | `e25367bf64c8a4c9276ec680123a234eab36c355` | Tipos y configuración GXM |
| `vita/src/programs.rs` | `9450df9282c512dbb79dfc12ade7e767ee4ef5c9` | Programas y variantes |
| `vita/src/log.rs` | `5458cbc010c0a59c238e6bdf7c374dbdc56c7716` | Writer y log base |
| `vita/src/render_log.rs` | `c04e23ca55f962087c4897a85debe15164cfeefa` | Log de render |
| `vita/src/render_stats.rs` | `78d89dd3abc11cf1a53b8ef157749a5c52b9b12e` | Estadísticas |
| `vita/src/threads.rs` | `fb2c2c01414c44297359c7afdcd6f14ff767f8b0` | Hilos y afinidad |

## Replay y regresión

| Archivo | SHA | Función |
|---|---|---|
| `replay/src/dump_file.rs` | `c9ad5f4629da856a1def27b97676f6173b325df6` | Lectura de dumps |
| `replay/src/main.rs` | `8fb89a7915a1571ddcfe42bdfba18f81cf7c647f` | Replay y opciones de diagnóstico |
| `replay/src/compare.rs` | `f7abc261ae96339545b14f6ff7ed27c01246cc0f` | Comparación y diff |
| `replay/src/raster.rs` | `c39fd989c0193a6b55ab3d2f2f3649a4023aea5b` | Rasterizador PC |
| `replay/tests/regression.rs` | `5e9f2706b85db0d458b9c996bb442ffa37897760` | Regresión reproducible |

## Orden de importación recomendado

1. Workspace, Docker y scripts de build.
2. `core` de NativeRes y sus pruebas.
3. `replay` para tener validación PC.
4. `psp` y su copia VRAM.
5. `vita` en modo fallback, sin filtros.
6. Perfiles y capa PSP2XVita.
7. Shadercompiler solo si se modifican shaders.

## Regla de control

Cada archivo importado debe conservar:

- ruta de origen;
- commit de origen;
- SHA del blob;
- licencia y avisos;
- cambios realizados;
- prueba ejecutada;
- comportamiento esperado;
- fallback si falla.

## Estado

El manifiesto está preparado. Todavía no se ha importado código de NativeRes al árbol de PSP2XVita ni se ha ejecutado una compilación, porque el entorno actual no dispone del toolchain.
