# Auditoría de perfiles 01 — quirks existentes en NativeRes

## Fuente

Archivo auditado:

- Repositorio: Divi-0/adrenaline-native-res
- Commit: 944e556cea317bf112043ba3bf8bc06460647f9b
- Archivo: core/src/game_quirks.rs

También se contrastó con core/src/ge_grid.rs y core/src/options.rs.

## Hallazgo principal

NativeRes ya separa las decisiones específicas por juego del comportamiento general. Cada regla recibe un Title ID y cambia una sola parte del pipeline.

Esto confirma que game_profiles no es una idea adicional: es la forma correcta de mantener el núcleo común limpio.

## Reglas observadas

### VRAM directa

La función vram_direct decide si los vértices ubicados en VRAM se dibujan directamente desde la copia PSP o se copian de otra forma.

En la base auditada, la lista de exclusión está vacía, por lo que todos los juegos usan la ruta directa por defecto.

La documentación menciona mediciones concretas:

- Monster Hunter Freedom: muchos modelos en VRAM; una ruta optimizada redujo tiempo de recorrido y trabajo del copiador.
- MTX Mototrax: reescribe bloques de display lists cada frame; requiere tratar la memoria como cambiante.
- God of War, Final Fantasy y Kenka Bancho: no mostraron necesidad de una excepción para esta regla.

Conclusión para PSP2XVita:

- la ruta común debe ser directa;
- la excepción solo se añade cuando los logs demuestran espera, datos stale o pérdida de frames;
- el perfil debe registrar bytes, generaciones y tiempo de copia.

### Near cut

near_cut activa una revisión especial de triángulos cercanos a la cámara para que el recorte coincida con el comportamiento del GE.

Title IDs incluidos:

- ULES00025;
- ULUS10007;
- ULKS46004;
- ULJM05008;
- ULJM08003.

El caso probado es Need for Speed: Underground Rivals. La revisión recupera paredes, señales, barandas y elementos cercanos, pero leer todos los vértices puede ser caro.

En Monster Hunter Freedom se observó que aplicar una revisión similar sin necesitarla podía consumir frames sin cambiar píxeles. Esto es un ejemplo claro de por qué una optimización debe ser por juego y no global.

### Targets estrechos

Narrow targets se aplica a los mismos juegos de near cut. Reduce el formato de targets de pantalla cuando se comprobó que conserva los mismos píxeles y reduce el costo GPU.

Regla:

No activar por defecto. Debe validarse que:

- formato;
- blend;
- alpha;
- depth;
- framebuffer-as-texture

continúen siendo equivalentes.

### CDRAM para targets de pantalla

NativeRes contempla usar la reserva CDRAM asociada a películas para targets de pantalla, pero la lista de juegos está vacía en la base auditada.

God of War dibuja la pantalla en varias escenas y obtiene una mejora en una situación pausada, pero todavía no se activa porque puede afectar menú, botón PS y suspensión.

Esto es importante: una optimización prometedora no se habilita hasta validar el ciclo completo de Adrenaline.

### Listas repetidas

Need for Speed aparece como caso de listas llamadas varias veces por frame. El perfil evita repetir trabajo de recorrido cuando es seguro.

La regla no debe generalizarse a todos los juegos porque una lista repetida puede tener efectos distintos si el estado GE cambió.

### Pool de paletas

Para los juegos de near cut existe una política especial de reserva de VRAM para paletas. Es un caso de gestión de memoria, no solamente de textura.

El perfil debe registrar:

- tamaño reservado;
- dirección;
- paletas utilizadas;
- colisiones;
- fallbacks.

### Blending exacto

Persona 2: Eternal Punishment, Title ID ULJM06081, aparece como caso de blending exacto. La regla reproduce el cálculo del GE en targets de 8 bits para paneles oscuros y sombras.

Esto muestra que los problemas de color pueden requerir una solución específica aunque geometría y texturas funcionen.

### Posición de texel

La corrección texel_shift está activa para:

- ULES01218, Phantasy Star Portable;
- ULUS10442, Kenka Bancho: Badass Rumble.

La corrección desplaza coordenadas de textura una fracción pequeña para acercarse al muestreo del GE.

No se aplica a Need for Speed porque las mediciones mostraron que podía alejar la imagen en varias escenas.

## Reglas globales que no deben ser perfiles ciegos

ge_grid contiene opciones globales costosas:

- texel cut;
- nearest tie;
- centre texels;
- smooth;
- programas especializados.

Las mediciones muestran que centre texels podía mejorar fidelidad en Persona 2, pero añadir entre 7 y 10 ms de GPU en algunas escenas 3D. En Need for Speed, Monster Hunter y Mototrax el costo podía ser muy alto.

Conclusión:

- una mejora visual global puede ser peor que una aproximación selectiva;
- los shaders con costo alto deben activarse por draw o por juego;
- los logs deben registrar cuándo una regla fue aplicada.

## Traducción a PSP2XVita

Los perfiles deben tener dos tipos de reglas:

### Reglas de corrección

Cambian la imagen para igualar mejor al GE:

- posiciones de texel;
- blending;
- near cut;
- framebuffer-as-texture;
- depth;
- filtros concretos.

### Reglas de rendimiento

Reducen costo sin cambiar la semántica:

- targets estrechos;
- copy directo;
- cache;
- lookahead;
- worker;
- batching;
- división de escenas;
- uso de CDRAM cuando esté validado.

Cada regla debe declarar su tipo para que no se confunda una mejora visual con una optimización.

## Estructura recomendada de perfil

~~~toml
title_id = "TITLE_ID"
status = "experimental"

[[rules]]
name = "near_cut"
kind = "correction"
enabled = false
reason = "Recuperar geometría cercana"
cost = "lectura adicional de vértices"
benchmark = "B07"
fallback = "common"

[[rules]]
name = "narrow_targets"
kind = "performance"
enabled = false
reason = "Reducir costo GPU sin cambiar píxeles"
cost = "requiere validar blend/depth"
benchmark = "B07"
fallback = "wide_targets"

[[rules]]
name = "exact_blend"
kind = "correction"
enabled = false
reason = "Coincidir cálculo GE en target 8-bit"
cost = "más instrucciones"
benchmark = "B06"
fallback = "normal_blend"
~~~

## Perfiles candidatos basados en evidencia

| Juego | Title ID | Regla candidata | Tipo | Estado |
|---|---|---|---|---|
| Need for Speed: Underground Rivals | ULES00025 | near cut + narrow targets | corrección/rendimiento | experimental |
| Persona 2: Eternal Punishment | ULJM06081 | exact blend | corrección | experimental |
| Phantasy Star Portable | ULES01218 | texel shift | corrección | experimental |
| Kenka Bancho | ULUS10442 | texel shift | corrección | experimental |
| Monster Hunter Freedom | ULES00318 | medir VRAM directa | rendimiento | observación |
| MTX Mototrax | ULES00581 | medir listas cambiantes | rendimiento | observación |
| God of War | UCES00842 | medir escenas/CDRAM | rendimiento | observación |

Estos no son perfiles activados. Son candidatos que requieren validación propia.

## Veredicto

NativeRes confirma que la compatibilidad universal necesita una ruta común más excepciones declarativas. Las excepciones deben ser pequeñas, medibles y reversibles.

La arquitectura de PSP2XVita debe conservar:

- renderer común;
- registro de reglas por Title ID;
- evidencia independiente;
- benchmark por regla;
- fallback por regla;
- logs de activación;
- posibilidad de desactivar una regla sin desactivar todo el renderer.
