# Solución de problemas

> In English: [Troubleshooting](Troubleshooting)

## La barra no aparece

- **¿Está Enye en ejecución?** Busca el icono de la **ñ** en el área de notificación (puede estar bajo la flecha `^`).
  La ventana de configuración dice «En ejecución» o «Detenido» bajo el nombre.
- **¿Está en pausa o apagado?** Mira **En pausa** en el menú de la bandeja y **Configuración → General → Activar Enye**.
- **¿Esa tecla tiene caracteres?** Solo reaccionan las teclas con caracteres en los conjuntos activos o en **Mis
  caracteres**.
- **¿La ventana corre como administrador?** Enye no se eleva, así que Windows no le deja ver las teclas escritas en
  ventanas elevadas. Es a propósito.
- **¿El programa está excluido o cuenta como juego?** En PowerShell, desde la carpeta de Enye, ejecuta
  `.\enye.exe --check-game "<ruta del programa>" | Out-Host`.
- **¿Está activo Quick Accent de PowerToys?** Los dos reaccionan a las mismas teclas y se estorban. Deja solo uno.

## La barra sale cuando solo estoy escribiendo

Sube **Configuración → Activación → Retardo de la barra**. Con 300 ms hace falta una pausa deliberada; quien teclea
rápido y se apoya en la letra puede preferir 400 ms o más, o las flechas como tecla de activación.

## En un juego sigue saliendo la barra

Mira [Modo juego](Modo-juego#cuando-un-juego-no-se-detecta): añade el juego con **Elegir de las abiertas** o añade su
carpeta.

## El carácter sale en otro sitio, o la letra no se sustituye

La letra se escribe al pulsarla. Al soltar, Enye la sustituye: escribe la letra una vez más, borra las dos copias y
escribe el carácter elegido. La copia de más está por los campos que completan lo que escribes (la barra de direcciones
del navegador, el cuadro Ejecutar, una celda de una hoja de cálculo): dejan su sugerencia seleccionada detrás de la
letra, y un Retroceso solo quitaría la sugerencia y dejaría la letra. Antes de la 0.2.0 eso daba «nñ» en esos campos.

Algunos programas tratan la sustitución de forma rara (ciertos escritorios remotos y juegos con su propia entrada de
texto). Si te pasa, añade ese programa a las aplicaciones excluidas y cuéntalo en las
[incidencias](https://github.com/ZahiriNatZuke/enye/issues) con el nombre del programa y lo que quedó escrito.

## Las teclas de puntuación no hacen lo esperado en mi teclado

La coma, el punto, la barra y similares se identifican por su posición en un teclado de EE. UU. En otras distribuciones
el carácter impreso en la tecla puede ser distinto. Las letras y los números no se ven afectados.

## La ventana de configuración no abre

Necesita el runtime de Microsoft Edge WebView2. Windows 11 lo trae; en Windows 10 instálalo desde la web de Microsoft.
Enye sigue funcionando sin él, y `config.json` se puede editar a mano.

## Límites conocidos

- Probado en Windows 11; las comprobaciones automáticas corren además en Windows Server 2022, de la generación de
  Windows 10.
- Ocho conjuntos de caracteres incluidos; añade lo que falte en **Mis caracteres**.
- La descripción bajo la barra muestra el código Unicode, no el nombre del carácter.
- Todavía no hay instalador ni actualización automática.
- Un clic del ratón en otro sitio con la barra abierta no se detecta; el gesto termina al soltar la letra.
- En un campo que ya está en su límite de caracteres cuando escribes la letra, la sustitución borra un carácter de más:
  el campo rechaza la copia extra de la letra. Vuelve a escribir el que falta.
- Si un campo sugiere también una terminación para la letra repetida (una dirección que empieza por «aa», por
  ejemplo), la letra se queda junto al acento, como antes de la 0.2.0.
