# Auditoría de integración 02 — dependencias y perfiles de build

**Fecha:** 2026-12-27  
**Repositorio origen:** [Divi-0/adrenaline-native-res](https://github.com/Divi-0/adrenaline-native-res)  
**Commit auditado:** `944e556cea317bf112043ba3bf8bc06460647f9b`

## Hallazgo

NativeRes no depende de un emulador PSP nuevo ni de un framework grande. Su workspace separa explícitamente el código de PC, PSP, Vita, plugin y shadercompiler. Esto confirma que la integración debe conservar esa separación.

## Workspace original

```toml
members = ["core", "vita", "plugin", "psp", "replay", "shadercompiler"]
```

El perfil de desarrollo y release usa:

- `panic = "abort"`;
- `opt-level = 2` en release;
- `lto = true`;
- `codegen-units = 1`.

La razón es crítica para Vita: no existe unwinder utilizable y el enlazador debe eliminar código no usado para no inflar el plugin.

## Crates y responsabilidades

| Crate | Target | Dependencias | Papel |
|---|---|---|---|
| `nativeres-core` | PC/PSP/Vita | `miniz_oxide` solo en dev | GE, display lists, estado, memoria y frame |
| `nativeres-psp` | `mipsel-sony-psp` | `nativeres-core` | hooks PSP y copias VRAM |
| `nativeres-vita` | Vita | core + `miniz_oxide` sin defaults | renderer GXM y captura |
| `nativeres-plugin` | Vita | `nativeres-vita` | staticlib enlazada a taiHEN |
| `nativeres-replay` | PC | core con `instrument` + `large-frame` | replay, PNG, diff y regresión |
| `nativeres-shadercompiler` | Vita | core | aplicación de desarrollo opcional |

La única dependencia Rust externa explícita de estos manifests es `miniz_oxide`. El resto del build depende de VitaSDK, PSPDev, herramientas de enlace, taiHEN y los stubs Sony.

## Features importantes del core

- `instrument`: activa mediciones de hot paths; está apagado en la build normal.
- `debug-hooks`: puntos de diagnóstico del plugin; está apagado en release.
- `large-frame`: aumenta capacidad para replay PC; no debe activarse automáticamente en el plugin Vita.
- `replay` usa `instrument + large-frame` para medir y reproducir, por lo que sus resultados no deben confundirse con el binario final.

## Lado PSP

El crate PSP:

- solo se construye para MIPS PSP;
- no tiene tests ni benches;
- desactiva optimizaciones GP relativas porque los hooks corren dentro de llamadas del juego;
- comprueba que no queden relocaciones GP-relative;
- comprueba que no se enlace una ruta de panic;
- comprueba que exista `sceModuleInfo`;
- ejecuta `psp-fixup-imports` y `psp-prxgen`.

Conclusión: no se puede reemplazar este build por un `cargo build` normal de PC.

## Lado Vita

El plugin no es simplemente una librería Rust. El script:

1. compila PSP;
2. empaqueta el programa PSP;
3. compila Vita con `-Z build-std=core,compiler_builtins`;
4. ordena el archivo estático con `hot-order.py`;
5. enlaza con `arm-vita-eabi-gcc` y stubs taiHEN/Sony;
6. crea VELF;
7. convierte a FSELF;
8. produce `target/adrenaline-native-res.suprx`.

El enlazado usa imports débiles para librerías que pueden no estar cargadas al inicio. Esta parte no debe modificarse en la primera integración.

## Shadercompiler

Es una aplicación de desarrollo, no un requisito del primer plugin. Se compila solo cuando se modifican shaders y requiere el runtime Sony `ur0:data/libshacccg.suprx`.

Decisión: excluirlo del primer MVP de PSP2XVita y reutilizar shaders ya compilados mientras se estabiliza el renderer base.

## Diferencia con PSP2XVita actual

PSP2XVita declara actualmente un workspace de un solo crate portátil:

```text
core
```

Todavía no tiene:

- los seis miembros de NativeRes;
- la configuración de perfiles panic/LTO;
- targets PSP/Vita;
- Dockerfile;
- scripts de build;
- stubs ni exports;
- herramientas de empaquetado.

## Orden de integración derivado

1. Incorporar el workspace y los perfiles de build de NativeRes.
2. Incorporar `core` y ejecutar únicamente pruebas PC.
3. Incorporar `replay` y validar regresión sintética.
4. Incorporar PSP y validar las comprobaciones de relocaciones/panic.
5. Incorporar Vita/plugin y construir dentro de Docker.
6. Excluir shadercompiler del primer MVP.
7. Añadir la capa PSP2XVita después de comprobar que la base no modificada compila.

## Regla

No se añadirá una dependencia Rust nueva ni se cambiarán los perfiles de enlace durante la primera integración. Si el build falla, se documentará si el fallo pertenece a:

- Rust/nightly;
- VitaSDK;
- PSPDev;
- linker/stubs;
- código NativeRes;
- adaptación PSP2XVita.

Informe asociado:

`docs/AUDITORIA_INTEGRACION_02_DEPENDENCIAS_BUILD.md`.
