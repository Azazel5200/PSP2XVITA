# Integración 04 — primer build local de la base NativeRes

**Fecha:** 2026-12-27  
**Snapshot:** `944e556cea317bf112043ba3bf8bc06460647f9b`

## Secuencia

Los scripts resuelven la raíz del repositorio por su propia ubicación. Por eso se puede verificar desde la raíz y luego entrar al snapshot:

```bash
sh scripts/prepare-nativeres-base.sh
sh scripts/verify-nativeres-base.sh
cd integrations/nativeres
docker build -t nativeres-sdk docker
docker run --rm -v "$PWD:/src" -w /src nativeres-sdk bash -lc "sh scripts/build.sh"
```

En PowerShell:

```powershell
sh scripts/prepare-nativeres-base.sh
sh scripts/verify-nativeres-base.sh
Set-Location integrations/nativeres
docker build -t nativeres-sdk .\docker
docker run --rm -v "${PWD.Path}:/src" -w /src nativeres-sdk bash -lc "sh scripts/build.sh"
```

También se puede ejecutar el verificador desde cualquier subcarpeta usando su ruta, porque ya no depende del directorio actual.

## Qué debe ocurrir

El script original ejecuta, en este orden:

1. pruebas de `nativeres-core`;
2. compilación PC de `nativeres-replay`;
3. regresión de replay;
4. build del plugin PSP;
5. empaquetado del plugin Vita;
6. generación de `target/adrenaline-native-res.suprx`.

La primera ejecución sirve para saber si la base auditada compila sin modificaciones en la máquina real.

## Resultado que se debe registrar

Guardar en un informe:

- fecha y equipo;
- versión de Docker;
- imagen utilizada;
- salida completa del build;
- primer error, si existe;
- artefactos generados;
- hash del snapshot;
- si las pruebas PC se ejecutaron antes del fallo de Vita.

No se debe registrar simplemente “falló”. Hay que separar:

- fallo del entorno;
- fallo del toolchain;
- fallo de un crate;
- fallo del linker;
- fallo de empaquetado.

## Particularidad del snapshot

El importador usa `git archive` y deja la copia sin el historial `.git`. Por eso `scripts/build-plugin.sh` puede no obtener una etiqueta mediante `git describe` y registrar la versión como `unknown`.

Esto no cambia el commit de origen ni invalida el build. El archivo `SOURCE_COMMIT` es la identificación autoritativa durante esta primera integración.

Más adelante se puede adaptar el log para leer `SOURCE_COMMIT`, pero no se cambiará el build base antes de obtener la primera compilación de referencia.

## Regla

No instalar el plugin en la Vita después de una compilación aislada. Primero deben quedar documentados:

- core/replay;
- regresión;
- artefactos PSP/Vita;
- advertencias;
- fallos y correcciones.
