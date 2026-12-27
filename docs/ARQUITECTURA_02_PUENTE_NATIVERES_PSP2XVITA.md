# Arquitectura 02 — puente entre NativeRes y PSP2XVita

**Fecha:** 2026-12-27  
**Proyecto:** PSP2XVita

## Idea central

La integración tendrá dos planos:

- **Plano de ejecución:** NativeRes, porque ya contiene la ruta PSP/Vita funcional.
- **Plano de control y diagnóstico:** PSP2XVita, porque allí viven los contratos, logs, replay, perfiles y decisiones de fallback.

Nuestro núcleo no intentará reemplazar inmediatamente el renderer ni los hooks de NativeRes. Primero observará y validará.

## Flujo

```text
Juego PSP
   |
Adrenaline / PSPemu
   |
NativeRes: hooks + event ring + captura + GXM
   |
Adaptador PSP2XVita
   |
logs + métricas + replay + perfiles + decisiones
   |
fallback/presentación
```

## Responsabilidades

### NativeRes

- enganchar las llamadas PSP necesarias;
- preservar la llamada original;
- capturar display lists y memoria;
- solicitar/copiar VRAM;
- reconstruir y dibujar la escena en GXM;
- presentar el frame;
- regresar al framebuffer Sony cuando sea necesario.

### Adaptador PSP2XVita

- leer eventos y estados sin alterar la ruta base;
- asignar un identificador de sesión y frame;
- convertir eventos NativeRes a códigos de diagnóstico propios;
- registrar pérdidas, esperas, memoria, GPU late y fallback;
- asociar Title ID y perfil;
- exportar replay/dump bajo opción explícita;
- decidir si una extensión PSP2XVita está habilitada.

### Núcleo portátil PSP2XVita

- probar contratos sin hardware;
- validar serialización;
- reproducir eventos sintéticos;
- comprobar estados de error;
- comparar resultados;
- servir como banco de pruebas del adaptador.

## Contrato inicial del adaptador

El adaptador no debe depender de punteros internos de NativeRes. Debe recibir una vista estable de:

- sesión;
- Title ID;
- número de frame;
- secuencia de eventos;
- tipo de evento;
- argumentos;
- estado de VRAM;
- estado de captura;
- razón de fallback;
- contadores de pérdida y timeout.

Salida mínima:

- `Observed`: evento registrado sin cambiar ejecución;
- `ProfileApplied`: perfil encontrado y aplicado;
- `ExtensionDisabled`: extensión no segura;
- `FallbackRequested`: se solicita ruta segura;
- `DiagnosticOnly`: dato reservado para logs/replay.

## Regla de seguridad

Durante el primer baseline, el adaptador debe ser de solo observación:

- no cambia display lists;
- no cambia registros GE;
- no modifica texturas;
- no altera resolución;
- no activa filtros;
- no bloquea al juego;
- no reemplaza el fallback NativeRes.

## Etapas

### Puente A — observación

NativeRes funciona sin cambios. PSP2XVita solo recibe eventos, genera logs y mide.

### Puente B — perfil informativo

Se identifica el Title ID y se cargan perfiles, pero estos solo producen diagnóstico. No cambian aún el renderer.

### Puente C — extensión controlada

Se habilita una única extensión opt-in, con fallback automático y comparación contra baseline.

### Puente D — optimización

Se aplican mejoras de CPU ARM, cachés, workers o filtros después de medir el coste y la calidad.

## Criterio de éxito del puente

El puente será válido si:

1. NativeRes mantiene su resultado base;
2. los logs pueden correlacionar sesión, frame y evento;
3. el replay reproduce la información capturada;
4. un fallo del adaptador no detiene Adrenaline;
5. el fallback sigue disponible;
6. la extensión puede apagarse por Title ID o globalmente.

## Decisión

PSP2XVita actuará primero como observador y controlador externo de la ruta NativeRes. Solo se convertirá en parte activa del render cuando exista una prueba que demuestre que la modificación mejora compatibilidad, rendimiento o calidad sin romper el baseline.
