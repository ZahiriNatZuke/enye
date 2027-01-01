# Modo juego

> In English: [Game mode](Game-mode)

En un juego, una letra más Espacio suele ser «moverse y saltar», no «escribir un acento». Con **No activar en juegos**
encendido, Enye se aparta mientras hay un juego delante.

## Cómo lo sabe Enye

Cada vez que cambia la ventana en primer plano, Enye mira a qué programa pertenece:

| Señal | Qué cuenta | Efecto |
| --- | --- | --- |
| Aplicaciones excluidas | Un programa cuyo nombre de fichero contiene una de tus entradas | Se retira la escucha del teclado. Funciona aunque el modo juego esté apagado |
| Juegos que Windows reconoce | Programas de la lista de juegos de Windows (Xbox Game Bar) | Se retira la escucha del teclado |
| Bibliotecas de juegos | Todo lo que esté en las carpetas de Steam, Epic, GOG, Xbox, Riot, Ubisoft, EA o Battle.net, y en las carpetas que añadas | Se retira la escucha del teclado |
| Pantalla completa exclusiva | Cualquier programa en pantalla completa exclusiva de Direct3D | El gesto se rechaza cuando lo intentas |

«Se retira la escucha del teclado» es literal: mientras el juego está delante, Enye no recibe ninguna tecla. Vuelve
cuando cambias a otra ventana.

## Cuando un juego no se detecta

Un juego que Windows no conoce, instalado fuera de las bibliotecas habituales y en ventana sin bordes, se parece a
cualquier otro programa. Hay dos arreglos, los dos en **Configuración → Juegos y aplicaciones**:

- **Aplicaciones excluidas → Elegir de las abiertas**: con el juego abierto, elígelo de la lista.
- **Otras carpetas de juegos**: añade la carpeta donde guardas tus juegos.

Para ver cómo trataría Enye a un programa:

```powershell
enye.exe --check-game "D:\Juegos\MiJuego\juego.exe"
```

Responde `allow`, `excluded`, `windows-game` o `game-folder`.

## Sistemas antitrampas

Enye no lee ni escribe la memoria de ningún programa y solo abre otros procesos para leer la ruta de su ejecutable. Aun
así, es un programa con una escucha global del teclado, y cada sistema antitrampas decide por su cuenta qué tolera. Es
una razón más para que Enye retire la escucha en los juegos. Si un juego es estricto, añádelo a las aplicaciones
excluidas o sal de Enye mientras juegas.
