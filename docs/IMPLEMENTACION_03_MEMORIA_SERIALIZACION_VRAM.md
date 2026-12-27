# Implementación 03 — memoria, serialización y generaciones VRAM

## Componentes añadidos

- core/src/serialization.rs
- core/src/memory.rs
- core/src/vram.rs

También se exportaron desde core/src/lib.rs.

## Serialización

Writer es un escritor fijo sin heap que genera bytes little-endian.

Incluye:

- u16;
- u32;
- u64;
- bloques de bytes;
- posición actual;
- error explícito por falta de capacidad.

La serialización determinista será la base de:

- replay;
- dumps;
- comparación entre versiones;
- diagnóstico fuera de Vita.

Todavía no se ha fijado el formato final de archivo. Falta añadir encabezado de replay, versión, checksum y lector compatible.

## Memoria PSP

PspMemory separa el parser de la implementación real de memoria.

La integración futura podrá implementar el trait con:

- memoria PSP visible;
- memoria compartida;
- copia VRAM;
- mock de pruebas;
- replay.

SliceMemory permite probar lecturas sobre una región fija, validar rangos y comprobar endianess sin usar direcciones físicas.

La memoria fuera de rango devuelve None o false. Nunca se debe leer fuera del buffer para “intentar continuar”.

## Generaciones VRAM

Generation mantiene:

- número de generación;
- estado;
- rangos;
- cantidad de rangos;
- comprobación de cobertura.

Estados iniciales:

- Empty;
- Requested;
- Copying;
- Ready;
- Failed;
- TimedOut.

Una lectura solo se considera válida cuando:

1. la generación coincide;
2. el estado es Ready;
3. un rango cubre completamente el offset y tamaño solicitado.

Esto evita consumir una textura o display list parcialmente copiada.

## Pruebas añadidas

- serialización little-endian;
- error de capacidad;
- lectura de palabra alineada;
- rechazo de memoria fuera de rango;
- lectura de bytes;
- contención de rangos;
- overflow de rangos;
- generación no lista;
- generación lista;
- exceso de rangos.

## Limitación actual

No se ejecutaron pruebas porque el entorno actual no dispone de Cargo/Rust. El código se mantiene separado de PSPemu y VitaSDK para que la primera compilación sea una validación limpia del núcleo.

## Próximo paso

- añadir encode de ReplayFrame con Writer;
- crear formato de encabezado replay;
- añadir lector de replay;
- incorporar memoria VRAM al replay;
- crear escena sintética MTX Mototrax;
- ejecutar pruebas cuando esté disponible el toolchain.
