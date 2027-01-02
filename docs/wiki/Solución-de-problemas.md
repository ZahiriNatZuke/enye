# Solución de problemas

> In English: [Troubleshooting](Troubleshooting)

## Lo primero: pregúntale a Enye

Abre la configuración. La primera página dice qué está haciendo Enye (en marcha, en pausa, apagado, detenido) y, si
se quedó quieto en algún programa, en cuál fue y por qué. **Acerca de → Diagnóstico** añade contadores de lo que ha
pasado desde que arrancó. Lo mismo sale en una consola, desde la carpeta de Enye:

```powershell
.\enye.exe --state | Out-Host
```

Haz el gesto un par de veces donde no te funciona y mira qué contador se mueve:

| Lo que ves | Lo que significa |
| --- | --- |
| **Activaciones** no sube | Enye no está viendo esas teclas. El programa corre como administrador, un antivirus protege el teclado en esa ventana, Enye está en pausa o apagado, o esa tecla no tiene caracteres |
| Suben las activaciones, pero no las **barras mostradas** | Soltaste la letra antes del retardo, o el programa está a pantalla completa exclusiva (sube «rechazadas a pantalla completa») |
| Suben las barras, pero no los **caracteres insertados** | La ventana cambió con la barra abierta (sube «canceladas por cambio de ventana») o cancelaste con `Esc` |
| Suben los caracteres insertados y el texto no queda bien | El programa trata la sustitución de forma rara: mira más abajo |
| «Última vez sin escuchar» nombra ese programa | Está excluido o cuenta como juego. Mira [Modo juego](Modo-juego) |

Son solo números: Enye no guarda qué teclas ni qué texto.

## La barra no aparece

- **¿Está Enye en ejecución?** Busca el icono de la **ñ** en el área de notificación (puede estar bajo la flecha `^`,
  o lo puedes haber ocultado en la configuración). La ventana de configuración lo dice bajo el nombre.
- **¿Está en pausa o apagado?** La ventana lo dice arriba, con **Reanudar**. En el menú de la bandeja la entrada dice
  **Pausado** mientras lo está.
- **¿Esa tecla tiene caracteres?** Solo reaccionan las teclas con caracteres en los conjuntos activos o en **Mis
  caracteres**.
- **¿La ventana corre como administrador?** Windows no deja que un programa normal vea las teclas escritas en
  ventanas elevadas. Pasa también si es el navegador o el Explorador el que se abrió como administrador: en el
  Administrador de tareas, pestaña Detalles, añade la columna «Con privilegios elevados». Para tener acentos ahí,
  Enye tiene que correr también como administrador, desde Archivos de programa:
  [Enye como administrador](Como-administrador) explica cómo y qué cambia.
- **¿Enye corre como administrador y no responde?** En ese modo solo atiende a las teclas del teclado: el teclado en
  pantalla, el dictado, el control remoto y las herramientas que reasignan teclas no abren la barra. Y de **Mis
  caracteres** solo usa las letras sueltas.
- **¿El programa está excluido o cuenta como juego?** La primera página de la configuración lo nombra. Para
  preguntarlo por un programa concreto: `.\enye.exe --check-game "<ruta del programa>" | Out-Host`.
- **¿Está activo Quick Accent de PowerToys?** Los dos reaccionan a las mismas teclas y se estorban. Deja solo uno.
- **¿Hay dos copias de Enye?** Si usas la portable y además tienes una instalada, la que está en marcha lee su propia
  configuración. La ventana avisa cuando el Enye en marcha no es el de su carpeta.

## Al guardar no cambia nada

Si la ventana dice «El cambio está guardado, pero Enye no se ha enterado», pulsa **Reiniciar Enye**. Pasa cuando el
Enye en marcha es de una versión anterior a la ventana.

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

Algunos programas tratan la sustitución de forma rara (ciertos escritorios remotos, consolas de máquinas virtuales y
juegos con su propia entrada de texto): si no aceptan texto Unicode escrito por otro programa, se pierden la letra y
el carácter anterior. Si te pasa, añade ese programa a las aplicaciones excluidas y cuéntalo en las
[incidencias](https://github.com/ZahiriNatZuke/enye/issues) con el nombre del programa, lo que quedó escrito y la
salida de `.\enye.exe --state | Out-Host`.

## Las teclas de signos en mi teclado

La coma, el punto, la barra y similares se identifican por su posición en un teclado de EE. UU., pero la ventana las
muestra con el signo que escriben en el teclado que tienes puesto. Las letras y los números no se ven afectados.

## La barra sale lejos de donde escribo

Enciende **Configuración → Barra → Barra junto al cursor de texto**. Hay programas que no dicen dónde está el cursor
(algunos juegos y aplicaciones con dibujo propio): en esos la barra sale en la posición fija.

En el menú Inicio y en la búsqueda de la barra de tareas la barra no puede ir encima de la línea: Windows dibuja esos
paneles y la barra de tareas por encima de cualquier ventana y la taparía. Sale pegada al panel, por el lado más
cercano al cursor.

## La ventana de configuración no abre

Necesita el runtime de Microsoft Edge WebView2. Windows 11 lo trae; en Windows 10 instálalo desde la web de Microsoft.
Enye sigue funcionando sin él, y `config.json` se puede editar a mano.

## Límites conocidos

- Probado en Windows 11; las comprobaciones automáticas corren además en Windows Server 2022, de la generación de
  Windows 10.
- Ocho conjuntos de caracteres incluidos; añade lo que falte en **Mis caracteres**.
- La descripción bajo la barra muestra el código Unicode, no el nombre del carácter.
- No hay actualización automática: se instala la versión nueva encima.
- Un clic del ratón en otro sitio con la barra abierta no se detecta; el gesto termina al soltar la letra.
- En un campo que ya está en su límite de caracteres cuando escribes la letra, la sustitución borra un carácter de más:
  el campo rechaza la copia extra de la letra. Vuelve a escribir el que falta.
- Si un campo sugiere también una terminación para la letra repetida (escribir «le» y pedir «é» con «leer…» en el
  historial de la barra de direcciones), queda una letra de más.
- Las teclas de signos se sustituyen con un solo Retroceso, así que en los campos que completan lo que escribes el
  signo original puede quedarse junto al nuevo.
- Un programa que no acepta texto Unicode escrito por otro programa pierde la letra y el carácter anterior.
