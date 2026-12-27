# Auditoría de módulos 01 — base NativeRes

## Alcance

Auditoría estática de la base congelada de NativeRes:

- Repositorio: `Divi-0/adrenaline-native-res`
- Commit: `944e556cea317bf112043ba3bf8bc06460647f9b`
- No se ejecutó compilación en esta etapa: el entorno actual no contiene VitaSDK, Rust PSP ni el toolchain de Vita.
- No se modificó la lógica de NativeRes.

## Hallazgo principal

NativeRes no sustituye el procesador PSP ni intenta convertir el juego en un programa de Vita. La ruta observada es:

1. El juego PSP llama a las funciones GE normales.
2. El módulo PSP intercepta funciones seleccionadas.
3. Cada hook llama a la función original para conservar la ejecución normal.
4. El módulo registra display lists, sincronización y cambios de framebuffer.
5. El lado Vita lee los eventos, copia la VRAM solicitada y reconstruye la escena.
6. El renderer GXM presenta la escena reconstruida en la pantalla de Vita.
7. Si la captura o la reconstrucción no están listas, existe una ruta de espera/fallback para no presentar datos inválidos.

Esta arquitectura coincide con el objetivo modular de PSP2XVita: conservar lo que ya funciona y actuar solamente sobre la ruta gráfica reconstruida.

## Módulos auditados

| Módulo | Función | Riesgo inicial |
|---|---|---|
| `core` | Estado GE, display lists, recursos, frame builder y protocolo compartido | Alto: cualquier cambio afecta PSP y Vita |
| `psp` | Hooks GE, sincronización y copia de VRAM | Muy alto: errores pueden colgar el juego |
| `vita` | Captura, parser, texturas, renderer GXM y presentación | Alto: errores aparecen como corrupción, stutter o pantalla negra |
| `plugin` | Carga e integración con taiHEN/Adrenaline | Alto: dependencias de módulos y ciclo de vida |
| `replay` | Reproducción de capturas fuera de Vita | Bajo para ejecución; crítico para depuración |
| `shadercompiler` | Preparación de shaders | Medio: requisito de generación, no lógica del juego |

## Hooks PSP identificados

En `psp/src/main.rs`, la base utiliza NIDs del firmware PSP 6.61 para:

- `sceGeListEnQueue`;
- `sceGeListEnQueueHead`;
- `sceGeListUpdateStallAddr`;
- `sceDisplaySetFrameBuf`;
- `sceGeDrawSync`;
- `sceGeListSync`;
- `sceGeSaveContext`;
- `sceGeRestoreContext`.

También obtiene sin hook directo:

- `sceGeGetCmd`;
- `sceGeGetMtx`.

Los hooks se instalan buscando la función por NID y redirigiendo la llamada del sistema. La primera prueba del proyecto debe confirmar que cada hook:

- se instala;
- conserva la firma;
- llama a la función original;
- produce un log identificable;
- no altera el juego cuando el renderer Vita está desactivado.

## Protocolo de memoria compartida

El protocolo usa una zona compartida dentro del área de Adrenaline:

- anillo de eventos: `0xABCD_F000`;
- tabla de solicitudes VRAM: `0xABCD_FD00`;
- destino de copia VRAM: `0xABE0_0000`;
- VRAM PSP cacheada: `0x0400_0000`;
- VRAM PSP no cacheada: `0x4400_0000`;
- versión del anillo observada: `7`.

Estas direcciones no deben convertirse en constantes “sagradas” de PSP2XVita sin una prueba en Adrenaline 8.1. Debemos comprobar:

1. que la zona siga libre;
2. que el tamaño y alineamiento sigan siendo válidos;
3. que el área tenga la misma visibilidad para PSPemu y Vita;
4. que no exista una carrera entre escritura del plugin, lectura de captura y copia de VRAM;
5. que el protocolo pueda rechazar una versión incompatible.

## Hooks Vita / AdrenalineUser

`vita/src/display_hooks.rs` intercepta imports de `AdrenalineUser` para observar el ciclo gráfico:

- `sceGxmBeginScene`;
- `sceGxmEndScene`;
- `sceGxmDraw`;
- `sceGxmSetFragmentTexture`;
- `sceGxmDisplayQueueAddEntry`;
- `sceDmacMemcpy`;
- `sceCompatLCDCSync`;
- creación de threads;
- `sceCompatInterrupt`;
- `sceDisplaySetFrameBuf` del lado ScePspemu.

Punto importante: los hooks están dirigidos a las llamadas que hace AdrenalineUser. Las llamadas GXM propias del plugin no deben volver a pasar por esos hooks; de lo contrario, el renderer podría observarse a sí mismo y producir recursión o métricas falsas.

## Riesgos prioritarios

### 1. Compatibilidad con Adrenaline actualizado

Los cambios recientes de Adrenaline corrigieron liberación de texturas, render targets, depth buffers y salida de PspEmu. Por tanto, la integración debe validar:

- creación y destrucción de recursos;
- savestate mientras el renderer está activo;
- retorno al LiveArea;
- reinicio de un juego después de salir;
- cambio entre menú y juego;
- cierre con un frame capturado pendiente.

### 2. Reutilización de memoria PSP

El juego puede reutilizar display lists o texturas después de `sceGeDrawSync`/`sceGeListSync`. NativeRes incorpora espera limitada para que Vita termine de leer. Debemos registrar:

- cuánto espera cada sincronización;
- cuántos timeouts ocurren;
- si el fallback presenta el framebuffer original;
- si la espera causa pérdida de frames o bloqueo.

### 3. Copia de VRAM

La Vita no puede asumir que la VRAM real del PSP está directamente disponible. El protocolo solicita rangos y el lado PSP los copia. Debemos verificar:

- rango solicitado;
- generación;
- bytes copiados;
- cambios detectados;
- tiempo de espera;
- dato faltante;
- frame que consumió la copia.

### 4. Framebuffer y sincronización de presentación

El framebuffer PSP y la cola GXM de Vita no ocurren necesariamente en el mismo instante. La auditoría debe separar:

- frame producido por el juego;
- frame capturado;
- frame reconstruido;
- frame presentado;
- frame descartado;
- frame original usado como fallback.

### 5. Direcciones y ABI

Los NIDs, firmas, estructuras y zonas compartidas son dependencias de plataforma. No se deben modificar por estilo ni “modernizar” hasta contar con:

- captura de referencia;
- prueba positiva;
- prueba negativa;
- log del resultado;
- fallback.

## Primera matriz de observabilidad

Los logs mínimos del primer plugin propio deberán incluir:

| Área | Datos |
|---|---|
| Inicio | versión, firmware, Adrenaline, protocolo, modo |
| Hooks | nombre, NID, módulo, resultado y dirección |
| Frame | secuencia, framebuffer, ancho, formato, sync |
| GE | enqueue, stall, draw sync, list sync, save/restore |
| VRAM | generación, rangos, bytes, cambios y timeout |
| Captura | eventos recibidos, display lists y opcodes inválidos |
| Renderer | tiempo de parseo, texturas, draw calls, GPU y presentación |
| Fallback | motivo, frame usado y duración |
| Salida | recursos liberados, threads detenidos y resultado de reinicio |

## Próxima acción técnica

La siguiente etapa queda definida como **auditoría estática 02**, todavía sin modificar el renderer:

1. revisar el flujo exacto de `event_ring`;
2. revisar `capture`, `frame_builder` y `vram_requests`;
3. identificar todos los puntos de timeout y fallback;
4. enumerar las estructuras compartidas y sus tamaños;
5. preparar el formato de log de PSP2XVita;
6. convertir estos puntos en pruebas controladas y replay.

## Criterio de avance

No se considerará iniciada la integración hasta que exista una respuesta documentada para cada riesgo prioritario. La primera implementación debe ser de observación y diagnóstico; la resolución nativa se habilitará después mediante una opción reversible.
