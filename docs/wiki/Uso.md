# Uso

> In English: [Usage](Usage)

## El gesto

1. **Mantén pulsada una letra**, por ejemplo `N`. La letra se escribe como siempre.
2. **Sin soltarla, pulsa `Espacio`.** Tras un retardo corto aparece la barra con las variantes de esa letra y la
   primera seleccionada.
3. **Muévete** con `Espacio` (siguiente), `Mayús+Espacio` (anterior) o las flechas izquierda y derecha.
4. **Suelta la letra.** La letra normal se sustituye por el carácter elegido.

`Esc` cierra la barra y deja la letra normal, también si lo pulsas antes de que la barra salga. Cualquier otra tecla
escribe primero el carácter elegido y después esa tecla.

Mantén `Mayús` o activa Bloq Mayús antes de la letra para obtener las variantes en mayúscula. Si pulsas `Mayús`
después de la letra, cuenta como «anterior» desde el primer paso.

No hace falta esperar a la barra para elegir: un segundo toque de `Espacio` (o de una flecha) antes de que salga ya
avanza a la segunda variante, y la barra se abre en ese momento. Y si mantuviste la letra un poco de más y se repitió
(`nnn`), Enye sustituye todas las copias por el carácter.

## Otras formas de activarlo

En **Configuración → Activación** puedes elegir:

- **Espacio** (por defecto).
- **Flechas izquierda o derecha**: mantén la letra y pulsa una flecha.
- **Espacio o flechas**: cualquiera de las dos.
- **Solo mantener la letra**: la barra aparece tras mantener la letra sola un rato. La letra no se repite mientras la
  mantienes. La primera variante ya sale elegida: suelta la letra para escribirla, o pulsa `Esc` para dejar la letra
  normal.

## Teclear rápido

Si sueltas la letra antes de que aparezca la barra, Enye lo toma como tecleo normal: el espacio (o la flecha) se
escribe como si Enye no estuviera, y en su orden. Si la barra sale cuando no la quieres, sube el **Retardo de la
barra**.

## El icono de la bandeja

Clic derecho en el icono de la **ñ**: **Configuración**, **Pausar** y **Salir**. El doble clic abre la configuración.

**Pausar** apaga Enye hasta que vuelvas a pulsarlo; mientras está en pausa la entrada dice **Pausado** y sale marcada,
y la ventana de configuración lo muestra con un botón **Reanudar**.

El icono se puede ocultar en **Configuración → General → Icono junto al reloj**. Enye sigue funcionando. Sin icono:

- para abrir la configuración, abre Enye otra vez (desde el menú Inicio o con doble clic en `enye.exe`): no arranca una
  segunda copia, le pide a la que ya está que abra su ventana;
- para cerrarlo, usa **Cerrar Enye** en la página General, o `enye.exe --quit`.

## Línea de comandos

| Opción | Qué hace |
| --- | --- |
| `enye.exe` | Arranca Enye. Si ya está en marcha, abre su configuración |
| `enye.exe --open` | Arranca Enye si hace falta y abre la configuración. Es lo que ejecuta la entrada del menú Inicio |
| `enye.exe --state` | Dice qué está haciendo el Enye en ejecución: estado, si escucha el teclado, dónde y por qué se quedó quieto la última vez, y sus contadores. Sale con código 1 si no hay ninguno |
| `enye.exe --pause`, `--resume` | Pausa y reanuda, como la entrada del menú |
| `enye.exe --reload` | Le dice al Enye en ejecución que vuelva a leer su configuración |
| `enye.exe --quit` | Le pide al Enye en ejecución que salga |
| `enye.exe --check-game <ruta de un exe>` | Dice si ese programa contaría como juego o como aplicación excluida |
| `enye.exe --version` | Muestra la versión |
| `enye.exe --selftest [space\|arrows]` | Para desarrollo: teclea en una ventanita propia y comprueba el resultado |

Enye es un programa de ventana, así que una terminal no lo espera. En PowerShell, añade `| Out-Host` a las opciones
que muestran algo (`.\enye.exe --version | Out-Host`) para que la respuesta llegue antes de que vuelva el prompt.
