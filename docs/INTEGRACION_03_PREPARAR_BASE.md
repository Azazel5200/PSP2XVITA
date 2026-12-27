# Integración 03 — preparación reproducible de la base NativeRes

**Fecha:** 2026-12-27  
**Commit NativeRes:** `944e556cea317bf112043ba3bf8bc06460647f9b`

## Propósito

`scripts/prepare-nativeres-base.sh` prepara una copia exacta de NativeRes dentro de:

```text
integrations/nativeres/
```

La copia queda separada del `core/` experimental actual. Esto permite revisar y compilar la base funcional sin perder los contratos que ya desarrollamos.

## Uso en la laptop

Desde la raíz de PSP2XVita:

```bash
sh scripts/prepare-nativeres-base.sh
sh scripts/verify-nativeres-base.sh
```

El primer script:

1. crea un checkout temporal;
2. descarga únicamente el commit congelado;
3. verifica ese commit mediante checkout;
4. extrae el árbol completo en `integrations/nativeres/`;
5. genera `integrations/nativeres/SOURCE_COMMIT`;
6. elimina el checkout temporal al terminar.

El segundo script comprueba:

- que `SOURCE_COMMIT` existe;
- que contiene el commit esperado;
- que están presentes los manifests;
- que existen los puntos de entrada de core, PSP, Vita, plugin, replay y shadercompiler.

Si ya existe la carpeta, el importador se detiene para no sobrescribirla:

```bash
sh scripts/prepare-nativeres-base.sh --replace
```

`--replace` requiere una decisión explícita porque reemplaza solamente la carpeta exacta `integrations/nativeres/`.

## Qué no hace

El importador no:

- modifica el workspace principal;
- reemplaza `core/`;
- activa plugins;
- compila;
- instala nada en Vita;
- ejecuta GitHub Actions;
- activa filtros;
- cambia el comportamiento de NativeRes.

## Siguiente paso después del import

Con la copia preparada y verificada:

1. revisar licencia y README de la copia;
2. probar el workspace NativeRes desde `integrations/nativeres/`;
3. ejecutar core/replay en PC;
4. documentar cualquier adaptación de rutas;
5. integrar solo después PSP/Vita en el workspace PSP2XVita.

## Regla de coexistencia

Durante la primera validación, `core/` y `integrations/nativeres/` permanecen separados:

- `core/`: laboratorio portátil PSP2XVita;
- `integrations/nativeres/`: base funcional auditada.

No se mezclan archivos hasta tener una prueba de equivalencia o una razón técnica documentada.
