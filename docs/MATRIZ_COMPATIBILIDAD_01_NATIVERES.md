# Matriz de compatibilidad 01 — casos iniciales

## Fuente

Lista de juegos publicada por NativeRes en la base auditada:

- commit: 944e556cea317bf112043ba3bf8bc06460647f9b
- archivo: site/data.js

Estos datos describen el estado de NativeRes en esa base. No representan todavía resultados de PSP2XVita en Vita.

## Juegos con resultado positivo o cercano

| Juego | Title ID | Estado NativeRes | Dato útil | Prioridad PSP2XVita |
|---|---|---|---|---|
| Final Fantasy | ULES00986 | probado | 58/60 FPS, caídas breves al iniciar batalla | alta |
| MTX Mototrax | ULES00581 | probado | 30/30 FPS, carreras y menús | alta |
| Monster Hunter Freedom | ULES00318 | probado | 30/30 FPS, con límites de escena evaluados | alta |
| Need for Speed: Underground Rivals | ULES00025 | probado | 30/30 FPS en carreras | alta |
| Kenka Bancho: Badass Rumble | ULUS10442 | parcial | afterimages provocan ralentización temporal | alta |

Estos juegos sirven para validar que la ruta común no se rompa y para medir mejoras sin comenzar por los casos más extremos.

## Juegos problemáticos conocidos

| Juego | Estado | Síntoma registrado | Área probable |
|---|---|---|---|
| God of War: Chains of Olympus | roto | aproximadamente 6/30 FPS | GPU, escenas, targets y draw cost |
| Persona 2 | roto | flicker en cutscenes | vídeo, framebuffer o sincronización |
| Phantasy Star Portable 2 | roto | pantalla negra después de la apertura | framebuffer, textura o recursos |
| MediEvil Resurrection | roto | pantalla negra al iniciar juego | presentación, framebuffer o lista |
| Gran Turismo | roto | texto corrupto y imagen detenida en carreras | textura, framebuffer, timing |
| LocoRoco | roto | gran parte de la escena no se dibuja | parser, draw filtering o recursos |
| Darkstalkers Chronicle | roto | pantalla negra al comenzar una pelea | escena, framebuffer o textura |

Los síntomas son hipótesis de clasificación, no diagnóstico final. Cada uno necesita logs y replay antes de recibir un perfil.

## Categorías de prueba

### Compatibilidad común

Final Fantasy, MTX Mototrax, Monster Hunter Freedom y Need for Speed deben probarse con configuración neutral. Si fallan, el problema pertenece al núcleo, no a un perfil.

### Rendimiento

God of War es el caso prioritario para separar:

- costo de GPU;
- número de draws;
- targets;
- escenas;
- textura;
- espera de GPU;
- caída de frames.

No se debe “solucionar” simplemente descartando imagen sin medir calidad y fallback.

### Framebuffer y vídeo

Persona 2 requiere distinguir vídeo/cutscene de gameplay. El perfil no debe aplicar una regla de gameplay a escenas de vídeo.

### Pantalla negra

Phantasy Star Portable 2, MediEvil Resurrection y Darkstalkers requieren una captura de arranque que registre:

- primer framebuffer;
- primera lista;
- primer texture range;
- primer fallback;
- estado GXM;
- eventos perdidos.

### Parser y recursos

Gran Turismo y LocoRoco requieren verificar:

- listas completas;
- CALL/RET;
- geometría descartada;
- opcodes desconocidos;
- texturas y paletas;
- aliasing framebuffer-texture;
- límites alcanzados.

## Orden de validación

1. MTX Mototrax: escena estable y 30 FPS.
2. Final Fantasy: menú, campo y batalla.
3. Need for Speed: carreras y texturas dinámicas.
4. Monster Hunter Freedom: listas/VRAM pesadas.
5. Kenka Bancho: afterimages y framebuffers.
6. God of War: rendimiento extremo.
7. Pantallas negras: un juego por vez.
8. Vídeos y cutscenes: separados del gameplay.

## Regla de perfiles

No crear un perfil real solo por aparecer en la lista problemática. Primero se debe:

- reproducir con configuración común;
- guardar logs;
- guardar replay si es posible;
- identificar módulo;
- aplicar una única hipótesis;
- medir;
- documentar.

## Estado

Esta matriz es un mapa de pruebas basado en NativeRes. Los estados reales de PSP2XVita quedarán vacíos hasta la validación en hardware.
