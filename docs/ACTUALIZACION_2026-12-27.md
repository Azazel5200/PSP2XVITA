# Actualización técnica — 27/12/2026

## Resultado de la revisión

Se revisaron los commits recientes de los repositorios principales antes de iniciar la auditoría del código de `PSP2XVita`.

### NativeRes

La base funcional continúa siendo:

- Repositorio: `Divi-0/adrenaline-native-res`
- Commit congelado: `944e556cea317bf112043ba3bf8bc06460647f9b`
- Fecha del commit: 25/12/2026

Después de esa base aparecieron principalmente cambios de optimización y fidelidad visual:

- ajuste del filtrado de texturas para Phantasy Star Portable;
- optimización del umbral de descarte de frames;
- agrupación de tiras 2D sin textura;
- optimización de colas GPU en pases tardíos;
- actualización de documentación y comparación con GePatch.

Estos cambios son interesantes para una etapa posterior, pero no justifican mover todavía la base del proyecto. Primero debemos poder compilar, ejecutar y medir la base congelada.

### Adrenaline

Adrenaline recibió cambios recientes relevantes para la integración, aunque no se observó una modificación directa de los hooks GE que utiliza NativeRes:

- corrección de salida de `PspEmu` hacia LiveArea para evitar bloqueos en el siguiente lanzamiento;
- espera explícita a que termine el render antes de liberar texturas de savestates;
- correcciones de fugas de render targets y depth buffers;
- correcciones de thumbnails de savestates;
- ajustes de sincronización de vídeo entrelazado;
- restauración del reloj Venezia al salir.

Conclusión: estos cambios no invalidan automáticamente la arquitectura NativeRes, pero hacen obligatorio probar el ciclo completo de creación, uso, liberación y salida de recursos GXM. No se debe asumir que una integración gráfica funciona solo porque los hooks GE siguen siendo compatibles.

### GePatch y GePatch Ultra

No presentan una actualización reciente que cambie la decisión técnica. Se mantienen como referencias para estudiar técnicas de sustitución/intercepción de comandos GE, pero no como base directa del proyecto.

## Decisión de trabajo

1. Mantener `944e556...` como base de auditoría reproducible.
2. No mezclar todavía optimizaciones posteriores de NativeRes.
3. Auditar estáticamente módulos, dependencias, hooks, direcciones compartidas y ciclo de vida GXM.
4. Añadir observación y logs antes de activar resolución nativa de forma permanente.
5. Validar salida, reinicio y liberación de recursos como parte de la primera prueba de regresión.
6. No crear GitHub Actions durante esta etapa.

## Estado de esta actualización

La revisión de novedades está cerrada. El siguiente trabajo es la auditoría estática de la base congelada y la preparación de una lista verificable de riesgos, sin afirmar compilación hasta disponer de VitaSDK y el toolchain correspondiente.

## Referencias

- NativeRes: https://github.com/Divi-0/adrenaline-native-res/commit/944e556cea317bf112043ba3bf8bc06460647f9b
- Adrenaline: https://github.com/isage/Adrenaline/commits/master/
- GePatch: https://github.com/TheOfficialFloW/GePatch
- GePatch Ultra: https://github.com/alangrewco/GePatchUltra
