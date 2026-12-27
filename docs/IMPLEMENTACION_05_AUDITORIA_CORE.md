# Implementación 05 — Auditoría de invariantes del núcleo

Fecha: 2026-12-27

## Objetivo

Auditar los módulos portátiles antes de conectarlos a PSPemu, Adrenaline o
GXM. Esta revisión busca evitar que un error del núcleo termine interpretado
como un problema de un juego o de la integración Vita.

## Correcciones aplicadas

### 1. Anillo de logs

Archivo: `core/src/logging.rs`

- `LogRing<0>` ahora se rechaza desde `new()`; se evita una división por
  cero en `push()` y `read()`.
- Se conserva el diseño fijo y sin heap.
- Cada registro mantiene una secuencia absoluta.
- Los registros sobrescritos incrementan `lost_records`.
- El módulo sigue sin escribir archivos: la capa Vita decidirá si exporta el
  anillo a una tarjeta, memoria compartida o dump.

Decisión: el núcleo registra hechos; la plataforma decide el destino.

### 2. Lecturas de memoria PSP

Archivo: `core/src/memory.rs`

- `read_bytes()` ya no utiliza `wrapping_add`.
- Una lectura cuyo rango cruza `u32::MAX` falla de forma segura.
- Se agregó una prueba con una memoria de prueba que detecta el overflow.
- `SliceMemory` continúa siendo solo un adaptador de pruebas; no representa
  todavía el mapa real de PSPemu.

Esto es importante para punteros corruptos, listas truncadas y direcciones
recibidas desde un display list. Un wrap-around podría leer otra zona y
producir un replay aparentemente válido.

### 3. Replay y pérdida de eventos

Archivo: `core/src/replay.rs`

- Se corrigió la ubicación de la prueba de serialización que estaba fuera del
  módulo de tests.
- `event(index)` ya no devuelve elementos del arreglo que todavía no forman
  parte del frame.
- Se añadió `sequence_gaps`.
- Un salto de secuencia se conserva para diagnóstico, pero marca el frame como
  `FRAME_LOST_EVENTS` y elimina `FLAG_NO_LOST_EVENTS`.
- `mark_complete()` no puede convertir un frame con eventos perdidos en
  `FRAME_COMPLETE`.
- El número de saltos se incluye en el dump determinista antes del conteo de
  eventos.

Decisión: no se descarta automáticamente el frame, porque puede servir para
diagnóstico; pero nunca se lo presenta como captura íntegra.

### 4. Generaciones VRAM

Archivo: `core/src/vram.rs`

- Una solicitud rechaza rangos de tamaño cero.
- Una solicitud rechaza rangos cuyo final desborda `u32`.
- Una solicitud inválida no modifica la generación anterior.
- `is_ready()` rechaza rangos solicitados de tamaño cero.
- La verificación sigue exigiendo que una sola región registrada cubra la
  solicitud completa. No se unen regiones adyacentes de forma implícita.

Decisión: la copia VRAM debe ser explícita y verificable; unir regiones será
una decisión posterior de la capa de captura, no una suposición del núcleo.

### 5. Lector little-endian

Archivo: `core/src/serialization.rs`

- Se añadió `Reader`, sin heap y con límites estrictos.
- `read_u16`, `read_u32` y `read_u64` leen little-endian.
- Una entrada truncada devuelve `DecodeError::Truncated` y no avanza la posición.
- Esto prepara la lectura de dumps de replay y exportaciones del anillo de logs.

### 6. Configuración

Archivo: `core/src/config.rs`

- La frecuencia ARM se analiza una sola vez por línea.
- Solo se aceptan 111, 166, 222, 266, 333 y 444 MHz.
- Los valores inválidos conservan el valor seguro por defecto.
- El renderer continúa apagado por defecto.

## Estado de validación

La revisión estática y las pruebas fueron añadidas al código, pero no se
ejecutaron localmente: el entorno disponible no contiene `cargo` ni
`rustc`. No se afirma compilación hasta disponer del toolchain.

La integración PSPemu/GXM todavía no fue tocada. El siguiente paso seguro es
crear un ejecutor de pruebas/replay en host o usar el toolchain VitaSDK en la
máquina de desarrollo, y recién después conectar captura real.

## Commits

- `ec787176d6e7a3c49bf9f48426bd5558531ae88bababf5c16b9bbb523b15901e` —
  endurecimiento de `logging.rs`.
- `d69a774f43dcda350a02e1a3c40425e775fc29fe7487e751b708e649ef836dd6` —
  lecturas de memoria sin wrap-around.
- `a61d34ba255c1371f3714f36c221cae8cd4ea79d00c8ccbf0b0d45dffb9acc3e` —
  validación de rangos VRAM.
- `710aaae85b57ccc91647972be2b94c46385629396212d621bc1f6f001d1af0b0` —
  replay con pérdida de eventos y pruebas corregidas.
- `1a3dcfb327cbe7adca073d6d70801efd5897fc841cdaf8e80acf597fb008dd7c` —
  simplificación segura del parser de configuración.
- `0c5a747f8955fe748ad6fcf1d3f05d8ebea5315bffc29c6d6b04ac108ad67f5a` —
  lector little-endian acotado.
