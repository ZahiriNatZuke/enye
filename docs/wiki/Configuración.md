# Configuración

> In English: [Settings](Settings)

Abre la configuración desde el icono de la bandeja, o abriendo Enye otra vez desde el menú Inicio. Cada cambio se
guarda al momento y se aplica sin reiniciar Enye.

Solo hay una ventana de configuración: si ya está abierta, abrirla de nuevo la trae al frente. Al **minimizarla** se
cierra y queda el icono de la bandeja, siempre que Enye esté en marcha con su icono visible y no haya nada a medias
(un cambio sin guardar, un texto a medio escribir, un «Deshacer» pendiente). Si no, se queda minimizada.

## General

Arriba del todo la página dice **qué está haciendo Enye**: en marcha, en pausa (con **Reanudar**), detenido (con
**Iniciar**), o que el Enye en marcha es de una versión anterior o es otra copia distinta de la de esta carpeta. Si
Enye se quedó quieto en algún programa, dice en cuál fue la última vez y por qué, con la salida al lado.

| Opción | Qué hace |
| --- | --- |
| Activar Enye | Interruptor general. Apagado retira la escucha del teclado |
| Iniciar con Windows | Arranca Enye al iniciar sesión, solo para tu usuario. Si Windows lo tiene desactivado en su lista de aplicaciones de inicio, la página lo dice y activarlo aquí lo vuelve a poner |
| Icono junto al reloj | Muestra u oculta el icono de la bandeja. Sin icono Enye sigue funcionando: para volver a esta ventana abre Enye otra vez, y para cerrarlo usa **Cerrar Enye**, que aparece justo debajo |
| Idioma | Español, inglés o el de Windows |
| Tema | Claro, oscuro o el que use Windows. También se aplica a la barra |

**Ajustes frecuentes** repite aquí dos opciones que viven en otras páginas, porque son las que más se buscan: **Solo
mantener la letra** (una de las teclas de activación) y **Ordenar por uso**.

## Activación

| Opción | Qué hace |
| --- | --- |
| Tecla de activación | Espacio, flechas, ambas, o solo mantener la letra |
| Retardo de la barra | Cuánto hay que mantener la letra y la tecla antes de que salga la barra (de 100 a 1000 ms, 300 por defecto) |
| Tiempo de pulsación | Solo para «solo mantener la letra»: cuánto hay que mantenerla (de 200 a 2000 ms, 500 por defecto) |

## Caracteres

- **Conjuntos de caracteres**: activa los idiomas y grupos de símbolos que usas. Los activos salen primero y la barra
  sigue su orden: mueve un conjunto con sus flechas de subir y bajar. Con **Ordenar por uso** activado, los caracteres
  que más eliges pasan delante.
- **Mis caracteres**: elige una tecla, escribe uno o más caracteres separados por espacios y pulsa **Añadir**. Salen
  antes que los de los conjuntos, hasta que «Ordenar por uso» ponga delante los que más eliges. Cada entrada admite
  hasta 8 caracteres, así que también sirven secuencias cortas, y cada tecla admite hasta 24 entradas.

Las teclas de signos se muestran con lo que escriben en tu teclado. En el fichero de configuración se llaman por su
posición en un teclado de EE. UU. (`comma`, `period`, `semicolon`…).

## Barra

| Opción | Qué hace |
| --- | --- |
| Barra junto al cursor de texto | La barra sale justo encima de la línea en la que escribes, o debajo si arriba no cabe. Apagada por defecto. En la búsqueda de Windows sale pegada al panel, lo más cerca posible de la línea. En los programas que no dicen dónde está el cursor sale en la posición fija |
| Posición de la barra | Uno de nueve sitios en el monitor de la ventana en la que escribes. Con la opción anterior encendida es la posición de reserva |
| Tamaño de la barra | Pequeña, mediana o grande. La mediana es la de siempre; la pequeña estorba menos y la grande se lee mejor |
| Ordenar por uso | Ofrece primero los caracteres que más eliges. Al desactivarlo se borra lo aprendido |
| Empezar por la izquierda | Al abrir la barra con una flecha, la selección empieza en el primer carácter en vez de en el centro. Solo cuenta cuando la tecla de activación incluye las flechas |
| Mostrar el código Unicode | Muestra el código del carácter seleccionado debajo de la barra |

Para saber dónde está el cursor, Enye primero le pregunta a Windows, que responde al instante en los programas
clásicos. Los navegadores, el Explorador de archivos, la búsqueda de Windows, Telegram o WhatsApp dibujan su propio
cursor: a esos les pregunta por accesibilidad desde un segundo hilo, mientras la barra ya está en pantalla en su posición fija, y la mueve si la
respuesta llega a tiempo. Ninguna tecla espera por esa respuesta.

## Juegos y aplicaciones

La detección de juegos, tus propias carpetas de juegos, los programas que nunca son juegos y las aplicaciones en las
que Enye nunca se activa. Mira [Modo juego](Modo-juego).

## Acerca de

La versión, la carpeta donde se guarda la configuración e **Importar de PowerToys**, que aparece cuando en el equipo
hay una configuración de Quick Accent. Importar reemplaza la tecla, los retardos, la posición, los conjuntos, las
aplicaciones excluidas y las opciones de la barra y de juegos que tengas, así que pregunta antes de hacerlo.
**Deshacer** las devuelve, también después de ir a mirar otra página, hasta que hagas otro cambio.

Quitar una entrada de una lista (una aplicación excluida, una carpeta de juegos, uno de tus caracteres) también se
puede deshacer.

**Diagnóstico** dice el estado de Enye, dónde y por qué se quedó quieto la última vez, y cuántas veces pasó cada cosa
desde que arrancó: activaciones, barras mostradas, caracteres insertados, gestos cancelados por un cambio de ventana y
rechazos a pantalla completa. Son solo contadores, nunca teclas ni texto. Sirven para contar qué pasa cuando algo no
funciona: mira [Solución de problemas](Solución-de-problemas).

## El fichero de configuración

La configuración está en `config.json`, en `%APPDATA%\Enye` o en la carpeta `data` junto al programa en
[modo portable](Instalación#modo-portable). Puedes editarlo a mano y ejecutar `enye.exe --reload`.

- Un valor que Enye no entiende toma su valor de fábrica; el resto del fichero se respeta.
- Un fichero que no es una configuración se aparta como `config.json.bad` y se usan los valores de fábrica.
- Un fichero que está ahí pero no se puede leer en ese momento (otro programa lo tiene abierto) no se toca: Enye sigue
  con lo que tenía y la ventana pide reintentar en vez de enseñar valores que no son los tuyos.
- Si el fichero cambia mientras la ventana está abierta, la ventana lo vuelve a leer; nunca escribe encima.
