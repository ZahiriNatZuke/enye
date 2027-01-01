# Configuración

> In English: [Settings](Settings)

Abre la configuración desde el icono de la bandeja. Cada cambio se guarda al momento y se aplica sin reiniciar Enye.

## General

| Opción | Qué hace |
| --- | --- |
| Activar Enye | Interruptor general. Apagado retira la escucha del teclado |
| Iniciar con Windows | Arranca Enye al iniciar sesión, solo para tu usuario |
| Idioma | Español, inglés o el de Windows |
| Tema | Claro, oscuro o el que use Windows. También se aplica a la barra |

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
  antes que los de los conjuntos. Cada entrada admite hasta 8 caracteres, así que también sirven secuencias cortas, y
  cada tecla admite hasta 24 entradas.

Las teclas de puntuación se nombran por su posición en un teclado de EE. UU.

## Barra

| Opción | Qué hace |
| --- | --- |
| Posición de la barra | Uno de nueve sitios en el monitor de la ventana en la que escribes |
| Ordenar por uso | Ofrece primero los caracteres que más eliges |
| Empezar por la izquierda | Al abrir la barra con una flecha, la selección empieza en el primer carácter en vez de en el centro. Solo cuenta cuando la tecla de activación incluye las flechas |
| Mostrar el código Unicode | Muestra el código del carácter seleccionado debajo de la barra |

## Juegos y aplicaciones

La detección de juegos, tus propias carpetas de juegos y las aplicaciones en las que Enye nunca se activa. Mira
[Modo juego](Modo-juego).

## Acerca de

La versión, la carpeta donde se guarda la configuración e **Importar de PowerToys**, que aparece cuando en el equipo
hay una configuración de Quick Accent. Importar reemplaza la tecla, los retardos, la posición, los conjuntos, las
aplicaciones excluidas y las opciones de la barra y de juegos que tengas, así que pregunta antes de hacerlo, y
**Deshacer** las devuelve mientras sigas en la página.

Quitar una entrada de una lista (una aplicación excluida, una carpeta de juegos, uno de tus caracteres) también se
puede deshacer ahí mismo.

## El fichero de configuración

La configuración está en `config.json`, en `%APPDATA%\Enye` o en la carpeta `data` junto al programa en
[modo portable](Instalación#modo-portable). Puedes editarlo a mano y ejecutar `enye.exe --reload`. Un fichero que no se
puede leer se aparta como `config.json.bad` y se usan los valores por defecto.
