# Perfiles de juego 02 — ciclo de activación y validación

## Objetivo

Definir el ciclo completo de un perfil específico para que las excepciones por juego sean seguras, reversibles y auditables.

## Fuentes de configuración

La configuración se resolverá en este orden:

1. valores internos seguros;
2. configuración común;
3. perfil del Title ID;
4. modo diagnóstico solicitado;
5. override temporal de prueba.

Un perfil nunca puede saltarse una validación del protocolo ni forzar un recurso inválido.

## Detección del juego

El perfil solo puede seleccionarse después de confirmar:

- Title ID;
- región cuando esté disponible;
- versión del ejecutable si se puede identificar;
- versión de Adrenaline;
- versión de PSP2XVita;
- protocolo compartido compatible.

Si el Title ID es desconocido, se usa configuración común.

## Estados del perfil

### disabled

Existe documentación, pero ninguna regla se aplica.

### experimental

Puede activarse para pruebas controladas. Debe aumentar el nivel mínimo de logs.

### validated

Fue probado en varias escenas y sesiones, con benchmark y fallback.

### regression

Una versión posterior cambió el resultado. El perfil no se aplica automáticamente hasta revisarlo.

### unsupported

Se conoce el problema, pero no existe una ruta segura documentada.

### retired

La solución fue reemplazada o dejó de ser necesaria.

## Carga segura

El cargador debe:

1. leer el Title ID;
2. buscar el registro;
3. validar la versión del perfil;
4. validar campos y rangos;
5. rechazar valores desconocidos;
6. registrar el resultado;
7. activar solo reglas permitidas;
8. conservar la configuración común como respaldo.

Un error de perfil no debe impedir iniciar el juego.

## Validación de reglas

Cada regla debe comprobar:

- módulo permitido;
- rango de valores;
- dependencia disponible;
- compatibilidad del protocolo;
- memoria requerida;
- fallback definido;
- log de activación.

Ejemplo de rechazo:

~~~text
profile=ULES00581 rule=narrow_targets status=rejected reason=missing_depth_validation
~~~

## Orden de aplicación

Las reglas se aplican en capas:

1. compatibilidad del protocolo;
2. memoria y VRAM;
3. captura/parser;
4. frame builder;
5. texturas;
6. renderer;
7. rendimiento;
8. filtros.

Una regla posterior no puede invalidar silenciosamente una regla anterior.

## Reglas en conflicto

Si dos reglas entran en conflicto:

- gana la regla con mayor prioridad documentada;
- el conflicto se escribe en logs;
- se elige fallback seguro;
- el perfil queda experimental;
- no se promueve automáticamente.

Nunca se deben combinar dos ajustes de textura o dos políticas de VRAM sin benchmark independiente.

## Fallback del perfil

Cada regla debe especificar su recuperación:

- volver a regla común;
- desactivar la regla;
- mantener último frame;
- presentar framebuffer original;
- desactivar renderer;
- continuar juego sin reconstrucción.

El perfil no puede dejar un estado intermedio sin dueño.

## Logs de perfil

Eventos mínimos:

- PROFILE_DETECTED;
- PROFILE_NOT_FOUND;
- PROFILE_VERSION_OK;
- PROFILE_VERSION_FAIL;
- PROFILE_RULE_ENABLED;
- PROFILE_RULE_DISABLED;
- PROFILE_RULE_REJECTED;
- PROFILE_CONFLICT;
- PROFILE_FALLBACK;
- PROFILE_PROMOTED;
- PROFILE_REGRESSION.

Cada línea debe incluir:

- Title ID;
- regla;
- estado anterior;
- estado nuevo;
- motivo;
- frame;
- benchmark asociado.

## Activación temporal

Para depurar un problema, una regla puede activarse:

- durante N frames;
- durante una escena;
- hasta el siguiente framebuffer flip;
- hasta salir del juego;
- mediante un archivo de configuración temporal.

Al terminar, debe volver a la configuración común y registrar el resultado.

## Promoción a validated

Un perfil solo pasa de experimental a validated si:

- inicia correctamente;
- funciona en más de una sesión;
- funciona en todas las escenas documentadas;
- mantiene el objetivo de FPS;
- no aumenta eventos perdidos;
- no genera datos stale;
- no rompe salida o relanzamiento;
- tiene replay o evidencia equivalente;
- tiene benchmark antes/después;
- conserva fallback.

## Revisión de regresión

Cada actualización del núcleo debe ejecutar la matriz de perfiles:

- perfil común;
- perfiles experimentales seleccionados;
- perfiles validated;
- perfiles regression.

Si un perfil validated falla, pasa a regression y no se oculta el cambio.

## Separación entre evidencia y configuración

La configuración activa debe ser pequeña. La explicación completa vive en evidence/TITLE_ID.md.

La evidencia debe registrar:

- por qué existe la regla;
- qué alternativa fue descartada;
- qué costo tiene;
- qué versión la introdujo;
- cómo reproducir el problema;
- cómo volver al comportamiento común.

## Ejemplo de decisión

~~~text
Title ID: ULES00025
Regla: near_cut
Estado: experimental
Motivo: geometría cercana faltante
Costo: lectura adicional de vertices
Benchmark: B02 + B07
Fallback: common_near_cut_off
Resultado: pendiente de Vita real
~~~

## Regla final

Un perfil no es una excusa para evitar corregir el núcleo. Si la misma regla funciona en varios juegos y no depende del Title ID, debe proponerse para el núcleo común después de demostrarlo.

