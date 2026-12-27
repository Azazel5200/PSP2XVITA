# Implementación 01 — núcleo portátil

## Estado

Se creó el primer código propio de PSP2XVita:

- workspace Rust;
- crate core portátil;
- contrato de protocolo;
- estructuras de eventos;
- solicitudes y resultados de VRAM;
- estado de frame;
- ring fijo de registros de diagnóstico;
- pruebas unitarias iniciales.

## Archivos

- Cargo.toml
- core/Cargo.toml
- core/src/lib.rs
- core/src/protocol.rs
- core/src/logging.rs

## Alcance

El núcleo no utiliza todavía:

- VitaSDK;
- PSPSDK;
- taiHEN;
- PSPemu;
- GXM;
- acceso a memoria física;
- threads de plataforma;
- llamadas de Adrenaline.

Esto es intencional. La primera base debe poder validarse de forma aislada antes de tocar la ejecución real.

## Protocolo inicial

El protocolo define:

- magia PSP2XVita;
- versión mayor y menor;
- encabezado del canal;
- secuencia de productor y consumidor;
- eventos GE;
- estados de VRAM;
- estados de frame;
- flags de integridad;
- validación de compatibilidad.

La función de integridad de frame impide marcar como completo un frame al que le falte un requisito.

## Logs iniciales

El ring de logs es de capacidad fija y no escribe archivos. Cada registro contiene:

- secuencia;
- timestamp;
- frame;
- nivel;
- módulo;
- código;
- dos valores auxiliares.

Cuando el productor supera la capacidad, el registro más antiguo puede quedar sobrescrito y el contador de pérdidas aumenta. El consumidor puede detectar que una secuencia ya no está disponible.

## Pruebas iniciales

Las pruebas cubren:

- compatibilidad del encabezado;
- rechazo de magia incorrecta;
- frame incompleto;
- detección de registros sobrescritos;
- conservación del registro reciente.

## Limitación actual

El entorno de trabajo todavía no contiene Cargo ni Rust, por lo que las pruebas no se han ejecutado localmente. El código quedó preparado para validarse cuando esté disponible el toolchain.

No se debe afirmar que el crate compila hasta ejecutar:

~~~text
cargo test -p psp2xvita-core
~~~

## Siguiente paso

1. revisar layout y tamaños con compilador;
2. añadir pruebas de serialización;
3. añadir replay sintético;
4. integrar configuración;
5. separar traits de memoria PSP;
6. preparar hooks como módulo independiente;
7. mantener renderer GXM apagado.

