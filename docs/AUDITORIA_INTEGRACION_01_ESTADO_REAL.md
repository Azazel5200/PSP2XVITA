# Auditoría de integración 01 — estado real de PSP2XVita frente a NativeRes

**Fecha:** 2026-12-27  
**Repositorio:** [Azazel5200/PSP2XVITA](https://github.com/Azazel5200/PSP2XVITA)  
**Referencia funcional:** [Divi-0/adrenaline-native-res](https://github.com/Divi-0/adrenaline-native-res)

## Hallazgo principal

La documentación de PSP2XVita ya contiene contratos, mapas de reutilización, perfiles y planes de integración, pero el código actual todavía es un núcleo portátil experimental. No existe aún un plugin PSP/Vita ejecutable dentro de PSP2XVita.

Esto es correcto para la fase de investigación, pero debe quedar diferenciado de una implementación funcional.

## Estado comprobado del repositorio

### Workspace actual

`Cargo.toml` declara un único miembro:

```toml
[workspace]
resolver = "2"
members = ["core"]
```

### Core actual

`core/src/lib.rs` expone únicamente:

- `config`
- `logging`
- `memory`
- `protocol`
- `replay`
- `serialization`
- `vram`

Este core sirve como laboratorio de contratos, memoria, protocolo, logs y replay sintético. No contiene todavía el parser GE completo ni el renderer GXM.

### Componentes que todavía no existen en PSP2XVita

No aparecen en el árbol actual:

- crate/plugin PSP;
- crate/plugin Vita;
- integración taiHEN;
- hooks reales de Adrenaline;
- captura PSP conectada al hardware;
- renderer GXM;
- shaders Vita;
- copia real de VRAM;
- replay basado en dumps NativeRes;
- Dockerfile y VitaSDK;
- scripts de build para PSP/Vita;
- shadercompiler.

### Componentes documentales ya presentes

Sí existen:

- contratos de arquitectura modular;
- auditorías de NativeRes;
- mapa de reutilización;
- matriz de compatibilidad;
- decisión de usar NativeRes como base funcional;
- plan de implementación;
- perfiles de juegos;
- perfil experimental de MTX Mototrax;
- core y pruebas sintéticas portátiles.

## Diferencia entre plan y código

| Área | Estado actual | Consecuencia |
|---|---|---|
| Protocolo y logs | Prototipo portátil | Se pueden seguir probando en PC |
| Memoria/VRAM | Modelo experimental | No representa aún los mapas reales de Adrenaline |
| Display lists | Documentado, no integrado | No captura listas reales |
| Hooks PSP | Ausentes | No hay comunicación con PSPemu |
| Captura Vita | Ausente | No hay frame reconstruido |
| GXM | Ausente | No hay renderizado 960x544 |
| Perfiles | Plantilla + MTX desactivado | No pueden corregir todavía un juego real |
| Replay | Sintético | Falta consumir dumps reales NativeRes |
| Build Vita/PSP | Ausente | No se puede generar un plugin PSP2XVita desde este repo |

## Decisión de integración

No se debe seguir ampliando el core portátil como si fuera a convertirse por sí solo en el plugin final. La ruta correcta es conservarlo como capa de contratos y diagnóstico e integrar, por etapas, los módulos funcionales de NativeRes.

La integración debe mantener dos niveles:

1. **Base funcional NativeRes:** código que ya contiene hooks, captura, transporte PSP–Vita, renderer GXM, fallback y build de Vita.
2. **Capa PSP2XVita:** perfiles, logs estructurados, replay/dumps, métricas, fallbacks explicables, filtros opt-in y soluciones específicas por juego.

El core portátil no debe reemplazar prematuramente el transporte NativeRes. Solo se usará para validar contratos o sustituir una pieza cuando exista una prueba de equivalencia.

## Próxima secuencia real

### F1 — Congelar la referencia

- Mantener NativeRes en el commit funcional auditado `944e556cea317bf112043ba3bf8bc06460647f9b`.
- Registrar cada archivo importado con SHA de origen.
- Conservar licencia, copyright y avisos de modificación.
- Separar cualquier código de otro proyecto hasta auditar licencia y compatibilidad.

### F2 — Integrar la estructura de compilación

- Incorporar Dockerfile, targets y scripts mínimos de NativeRes.
- Compilar primero `nativeres-core` y `nativeres-replay`.
- No activar todavía el plugin PSP/Vita en la configuración de PSP2XVita.
- Mantener el core portátil en un crate separado mientras se comparan contratos.

### F3 — Traer la ruta PSP/Vita sin cambios funcionales

- Añadir hooks PSP y copia VRAM.
- Añadir ring y captura Vita.
- Añadir renderer GXM y fallback.
- Construir sin filtros y con configuración neutral.
- Registrar logs de arranque y frame.

### F4 — Conectar PSP2XVita

- Añadir Title ID y perfiles encima de la ruta base.
- Conservar NativeRes como fallback funcional.
- Conectar logs estructurados y exportación de dumps.
- Activar solo MTX Mototrax y únicamente mediante perfil experimental.

### F5 — Medir antes de optimizar

- Comparar 480x272 original, 960x544 NativeRes y 960x544 PSP2XVita.
- Medir FPS, frame time, GPU late, memoria, CDRAM, VRAM, texturas y fallback.
- Recién después estudiar CPU ARM, workers, filtros y soluciones específicas.

## Regla para el siguiente commit

El siguiente commit de integración no debe modificar todavía:

- la semántica del GE;
- el comportamiento del juego PSP;
- los hooks originales;
- el renderer de NativeRes;
- las reglas de títulos;
- los filtros.

Debe demostrar solamente que la base funcional puede compilarse dentro del repositorio y que el core portátil puede coexistir sin interferir.

## Conclusión

PSP2XVita está bien encaminado como documentación y laboratorio, pero todavía no está en la fase de optimización real. El próximo avance importante no es escribir más abstracciones: es traer la base NativeRes compilable, preservar su funcionamiento y colocar encima la modularidad de PSP2XVita.
