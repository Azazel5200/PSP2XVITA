# Auditoría de la base NativeRes

Fecha de auditoría: 2026-12-27

## Repositorio de referencia

- URL: https://github.com/Divi-0/adrenaline-native-res
- Commit auditado: 944e556cea317bf112043ba3bf8bc06460647f9b
- Último commit auditado: 2026-12-25 23:11:05 +0100
- Licencia declarada: GPL-3.0-or-later
- Adrenaline objetivo: Adrenaline 8 de isage

## Estructura encontrada

- core/: estado GE, display lists, frame builder, VRAM, texturas, shaders, cachés y lógica portable.
- psp/: captura y comunicación desde el lado PSP.
- vita/: renderer GXM, presentación, captura y sincronización del lado Vita.
- plugin/: empaquetado/carga del plugin.
- replay/: reproducción y pruebas fuera de Vita.
- docker/: imagen con VitaSDK, PSPDev y Rust.
- scripts/: compilación, empaquetado y shader compiler.
- .github/workflows/release.yml: publicación automática de releases; no se copiará al inicio.

## Decisión para PSP2XVita

NativeRes será la base funcional de referencia. No se copiará código de GePatchUltra o GePatch directamente. Sus técnicas se estudiarán y se reimplementarán cuando sean necesarias, respetando licencias y avisos.

La primera integración no añadirá filtros ni cambios agresivos al renderer. Se conservará el camino funcional y se trabajará por módulos:

1. baseline sin cambios;
2. compatibilidad dinámica con Adrenaline 8.1;
3. logs y observación;
4. pruebas PSP controladas;
5. replay;
6. mejoras de compatibilidad y rendimiento.

## Entorno comprobado

En el entorno actual:

- Git: disponible.
- Rust/Cargo: no disponible.
- Docker: no disponible.
- VitaSDK/PSPDev: no disponible.
- Herramientas de empaquetado Vita: no disponible.

Por lo tanto, todavía no se declara una compilación exitosa. La compilación deberá ejecutarse en el portátil o en un entorno que tenga Docker y permita construir la imagen nativeres-sdk.

## Comandos de referencia de NativeRes

~~~sh
docker build -t nativeres-sdk docker
docker run --rm -v "$PWD:/src" -w /src nativeres-sdk bash -lc "sh scripts/build.sh"
~~~

Estos comandos pertenecen a NativeRes y se documentan como referencia. Antes de ejecutarlos en PSP2XVita habrá que decidir si se conserva el contenedor, se adapta o se crea uno propio.

## Primer objetivo verificable

Obtener una compilación reproducible del baseline sin cambios y guardar:

- commit exacto;
- versión de VitaSDK, PSPDev y Rust;
- salida completa del build;
- tamaño y hash del archivo suprx;
- pruebas PC ejecutadas;
- firmware Vita y versión de Adrenaline usados para la prueba.

## Regla

No se considera iniciada la implementación gráfica hasta que el baseline compile y se pueda diferenciar un fallo de nuestro código de un fallo heredado de NativeRes.
