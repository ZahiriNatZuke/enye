# Uso

> In English: [Usage](Usage)

## El gesto

1. **Mantén pulsada una letra**, por ejemplo `N`. La letra se escribe como siempre.
2. **Sin soltarla, pulsa `Espacio`.** Tras un retardo corto aparece la barra con las variantes de esa letra y la
   primera seleccionada.
3. **Muévete** con `Espacio` (siguiente), `Mayús+Espacio` (anterior) o las flechas izquierda y derecha.
4. **Suelta la letra.** La letra normal se sustituye por el carácter elegido.

`Esc` cierra la barra y deja la letra normal. Cualquier otra tecla escribe primero el carácter elegido y después esa
tecla.

Mantén `Mayús` o activa Bloq Mayús antes de la letra para obtener las variantes en mayúscula.

## Otras formas de activarlo

En **Configuración → Activación** puedes elegir:

- **Espacio** (por defecto).
- **Flechas izquierda o derecha**: mantén la letra y pulsa una flecha.
- **Espacio o flechas**: cualquiera de las dos.
- **Solo mantener la letra**: la barra aparece tras mantener la letra sola un rato. La letra no se repite mientras la
  mantienes, y no se escribe nada si no eliges un carácter.

## Teclear rápido

Si sueltas la letra antes de que aparezca la barra, Enye lo toma como tecleo normal: el espacio (o la flecha) se
escribe como si Enye no estuviera, y en su orden. Si la barra sale cuando no la quieres, sube el **Retardo de la
barra**.

## El icono de la bandeja

Clic derecho en el icono de la **ñ**: **Configuración**, **En pausa** (apaga Enye hasta que vuelvas a pulsarlo) y
**Salir**. El doble clic abre la configuración.

## Línea de comandos

| Opción | Qué hace |
| --- | --- |
| `enye.exe --reload` | Le dice al Enye en ejecución que vuelva a leer su configuración |
| `enye.exe --quit` | Le pide al Enye en ejecución que salga |
| `enye.exe --check-game <ruta de un exe>` | Dice si ese programa contaría como juego o como aplicación excluida |
| `enye.exe --version` | Muestra la versión |
| `enye.exe --selftest [space\|arrows]` | Para desarrollo: teclea en una ventanita propia y comprueba el resultado |

Enye es un programa de ventana, así que una terminal no lo espera. En PowerShell, añade `| Out-Host` a las opciones
que muestran algo (`.\enye.exe --version | Out-Host`) para que la respuesta llegue antes de que vuelva el prompt.
