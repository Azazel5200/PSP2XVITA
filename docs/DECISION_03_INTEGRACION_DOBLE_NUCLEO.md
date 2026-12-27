# Decisión 03 — integración de doble núcleo

**Fecha:** 2026-12-27  
**Proyecto:** PSP2XVita

## Decisión

PSP2XVita conservará su núcleo portátil experimental y utilizará NativeRes como base funcional de ejecución PSP/Vita. No se descartará ninguno de los dos.

La integración será progresiva:

- NativeRes aporta la ruta que ya conoce Adrenaline, sus hooks PSP, transporte, captura, renderer GXM, fallback y empaquetado.
- PSP2XVita aporta contratos más claros, diagnóstico, logs abundantes, replay, perfiles por juego, códigos de fallback y una capa para filtros/optimizaciones.

## Por qué se mantienen separados al inicio

El núcleo actual de PSP2XVita todavía no está conectado a PSPemu ni a GXM, pero sirve para probar:

- protocolo;
- memoria y VRAM;
- serialización;
- logging;
- replay sintético;
- estados de error;
- contratos entre módulos.

NativeRes, en cambio, contiene el camino funcional de hardware. Mezclarlos antes de compilar y medir cada uno ocultaría el origen de los fallos.

## Ruta de combinación

### Etapa 1 — NativeRes intacto

- importar el commit congelado;
- compilar core/replay;
- construir PSP/Vita;
- probar fallback;
- registrar el comportamiento base.

### Etapa 2 — comparación de contratos

Comparar módulo por módulo:

| Área | NativeRes | PSP2XVita |
|---|---|---|
| Transporte PSP–Vita | funcional | contrato experimental |
| Display lists | parser funcional | representación prevista |
| VRAM | solicitudes y retención | modelo diagnóstico |
| Logs | logs Vita y render stats | logging estructurado y replay |
| Fallback | ruta Sony/último frame | códigos y estados explícitos |
| Perfiles | quirks internos | perfiles declarativos por Title ID |
| Replay | dumps reales | replay sintético/diagnóstico |

### Etapa 3 — integración selectiva

Se conservará la implementación que tenga mejor evidencia para cada responsabilidad:

- si NativeRes tiene una pieza funcional y medida, se conserva;
- si PSP2XVita tiene mejores logs, contratos o pruebas, se incorpora alrededor;
- si ambas resuelven lo mismo, se comparan con pruebas antes de elegir;
- si una mejora cambia el renderer, debe probarse contra la salida base;
- ninguna optimización se aplicará globalmente sin regresión.

### Etapa 4 — núcleo combinado

El resultado esperado no será una copia de NativeRes ni un renderer escrito desde cero:

```text
Adrenaline / PSPemu
        |
NativeRes hooks + transporte + captura
        |
Capa PSP2XVita: contratos + logs + replay + perfiles
        |
NativeRes GXM + fallback
        |
Presentación 960x544
```

## Regla de compatibilidad

NativeRes será la ruta de referencia funcional. El núcleo PSP2XVita será la ruta de observación, diagnóstico y extensión hasta que una sustitución concreta demuestre equivalencia o mejora.

## CPU ARM

El CPU ARM de Vita se utilizará después de medir la ruta base, principalmente para:

- recorrer display lists y preparar frames;
- copiar/organizar recursos;
- ejecutar workers de diagnóstico;
- preparar filtros opcionales;
- reducir esperas del renderer.

No se asumirá que el cuarto núcleo está libre ni se moverán tareas críticas sin medir afinidad, sincronización y frame time.

## Resultado

La arquitectura combinada permite aprovechar el trabajo funcional ya existente y, al mismo tiempo, mejorar mantenimiento, compatibilidad y diagnóstico. El objetivo sigue siendo conseguir primero un frame 960x544 estable con FPS originales; después se optimizarán los casos problemáticos y se añadirán filtros.
