# Modo juego

> In English: [Game mode](Game-mode)

En un juego, una letra más Espacio suele ser «moverse y saltar», no «escribir un acento». Con **No activar en juegos**
encendido, Enye se aparta mientras hay un juego delante.

## Cómo lo sabe Enye

Cada vez que cambia la ventana en primer plano, Enye mira a qué programa pertenece. Lo vuelve a mirar cada 5
segundos mientras estás usando el equipo, por si Windows no avisó del cambio:

| Señal | Qué cuenta | Efecto |
| --- | --- | --- |
| Aplicaciones excluidas | Un programa que coincide con una de tus entradas (abajo se explica cómo) | Se retira la escucha del teclado. Funciona aunque el modo juego esté apagado |
| Juegos que Windows reconoce | Programas de la lista de juegos de Windows (Xbox Game Bar) | Se retira la escucha del teclado |
| Bibliotecas de juegos | Todo lo que esté en las carpetas de biblioteca de Steam, Epic, GOG, Xbox, Riot, Ubisoft o EA, y en las carpetas que añadas | Se retira la escucha del teclado |
| Pantalla completa exclusiva | Cualquier programa en pantalla completa exclusiva de Direct3D | La escucha sigue, pero la barra no se abre |

«Se retira la escucha del teclado» es literal: mientras el juego está delante, Enye no recibe ninguna tecla. Vuelve
cuando cambias a otra ventana.

La ventana de configuración dice, en su primera página, en qué programa se quedó quieto Enye la última vez y por cuál
de estas señales. `enye.exe --state` dice lo mismo en una consola.

## Cómo se escribe una aplicación excluida

- **Con `.exe` al final** (`word.exe`): solo ese programa.
- **Sin `.exe`** (`word`): todos los programas que lleven ese texto en el nombre, como hace PowerToys. Sirve para un
  juego con varios ejecutables, pero `word` también alcanza a `1password.exe`: después de añadir una entrada, la
  ventana dice con qué programas abiertos coincide.
- **Con una barra** (`juegos\viejos`): cualquier programa que tenga ese trozo en su ruta.

Las aplicaciones de la Tienda se reconocen por su propio programa, no por el marco que Windows les pone a todas.

## Cuando un juego no se detecta

Un juego que Windows no conoce, instalado fuera de las bibliotecas habituales y en ventana sin bordes, se parece a
cualquier otro programa. El caso típico son los juegos de Battle.net, que se instalan directamente en `Program Files`
y no en una carpeta de biblioteca. Hay dos arreglos, los dos en **Configuración → Juegos y aplicaciones**:

- **Aplicaciones excluidas → Elegir de las abiertas**: con el juego abierto, elígelo de la lista.
- **Otras carpetas de juegos**: añade la carpeta donde guardas tus juegos.

Para ver cómo trataría Enye a un programa:

```powershell
.\enye.exe --check-game "D:\Juegos\MiJuego\juego.exe" | Out-Host
```

Responde `allow`, `excluded`, `windows-game` o `game-folder`. (`| Out-Host` hace que PowerShell espere la respuesta:
Enye es un programa de ventana, y una terminal no espera a esos.)

## Cuando algo que no es un juego se trata como juego

Un programa que vive en una carpeta de biblioteca y no es un juego, como una herramienta instalada desde Steam, o uno
que Windows apuntó por error en su lista de juegos, se queda sin acentos. El lanzador de Epic Games y el editor de
Unreal ya quedan fuera; para los demás está la lista **Nunca son juegos**:

- cuando te pase, abre la configuración: la primera página nombra el programa y ofrece **No es un juego**, que lo
  añade de un clic;
- o añádelo a mano en **Juegos y aplicaciones → Nunca son juegos**.

Un programa de esa lista deja de contar como juego por la lista de Windows y por las carpetas. Una aplicación
excluida sigue excluida: esa lista es tu palabra.

Las carpetas de juegos tienen que ser la ruta completa de una carpeta (`D:\Juegos`). Un disco entero (`C:\`) no se
acepta, porque apagaría Enye en todos los programas de ese disco.

## Sistemas antitrampas

Enye no lee ni escribe la memoria de ningún programa y solo abre otros procesos para leer la ruta de su ejecutable. Aun
así, es un programa con una escucha global del teclado, y cada sistema antitrampas decide por su cuenta qué tolera. Es
una razón más para que Enye retire la escucha en los juegos. Si un juego es estricto, añádelo a las aplicaciones
excluidas o sal de Enye mientras juegas.
