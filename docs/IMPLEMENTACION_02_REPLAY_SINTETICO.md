# Implementación 02 — replay sintético

## Estado

Se añadió el módulo portátil de replay:

- core/src/replay.rs;
- exportación desde core/src/lib.rs.

## Función

ReplayFrame conserva:

- estado del frame;
- eventos en orden;
- primera secuencia;
- última secuencia;
- cantidad de eventos;
- fallback;
- flags de integridad.

El módulo puede representar:

- frame vacío;
- frame capturándose;
- frame completo;
- frame parcial;
- capacidad agotada;
- secuencia inválida;
- evento de otro frame.

## Por qué es importante

Antes de integrar PSPemu, el proyecto puede comprobar:

- que los eventos se mantengan en orden;
- que un evento de otro frame sea rechazado;
- que una secuencia regresiva sea detectada;
- que la capacidad produzca un error explícito;
- que un frame incompleto llegue al fallback;
- que un frame completo requiera flags de integridad.

Esto permite probar el comportamiento de diagnóstico sin hardware.

## Limitación

El replay todavía vive en memoria fija y no serializa archivos. La serialización se añadirá después de estabilizar el contrato y definir endianess, tamaño y versión del formato.

## Siguiente paso

- añadir serialización determinista;
- crear un replay de prueba para MTX Mototrax;
- conectar logs de replay;
- añadir validación de generaciones VRAM;
- preparar el trait de memoria PSP.
