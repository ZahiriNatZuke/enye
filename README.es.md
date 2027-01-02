# Enye

**Un selector de acentos para Windows que no estorba.** Mantén una letra, pulsa Espacio y elige el carácter.

> English version: [README.md](README.md)

Enye hace una sola cosa: escribir letras acentuadas y símbolos con un gesto, como la pulsación larga del teclado de un
teléfono. Es un programa pequeño, escrito desde cero en Rust. Vive en el área de notificación con unos 2 MB de memoria
y sin gastar procesador en reposo, y se aparta solo cuando hay un juego en primer plano.

![La barra de acentos, tema claro](docs/images/bar-light.png) &nbsp; ![La barra de acentos, tema oscuro](docs/images/bar-dark.png)

## Qué hace

- **Mantén una letra y pulsa Espacio** (o las flechas, o sigue manteniéndola): sale una barra con las variantes.
  Muévete con Espacio o las flechas y suelta la letra para escribir la elegida. `Esc` cancela.
- **Teclear rápido no da sorpresas.** Si solo estabas escribiendo «n» y un espacio, sale exactamente eso y en ese orden.
- **La barra donde la quieras.** En uno de nueve sitios de la pantalla o, si lo prefieres, justo encima de la línea en
  la que escribes.
- **Un modo juego que funciona.** Mientras hay un juego delante, Enye retira del todo su escucha del teclado. Reconoce
  los juegos que conoce Windows, lo instalado en las bibliotecas habituales (Steam, Epic, GOG, Xbox, Riot, Ubisoft, EA)
  y las aplicaciones y carpetas que añadas. En cualquier otro programa que tome la pantalla completa exclusiva, la
  barra simplemente no se abre.
- **Tus propios caracteres.** Ocho conjuntos incluidos (español, portugués, francés, alemán, italiano, catalán, monedas
  y símbolos) y cualquier carácter que quieras añadir a cualquier tecla.
- **Una ventana de configuración con el aspecto de Windows 11**, en español e inglés, clara y oscura. Dice qué está
  haciendo Enye y, cuando no funciona en un programa, por qué.
- **Con icono o sin él.** El icono junto al reloj pausa, configura y cierra; si lo ocultas, Enye sigue funcionando y
  abrirlo otra vez muestra la configuración.
- **Privado por diseño.** El programa residente no usa la red, no necesita permisos de administrador y no registra lo que escribes.
- **También dentro de ventanas de administrador, sin riesgo.** Windows esconde a los programas normales las teclas de
  las ventanas elevadas. Enye puede correr como administrador para esas, y entonces no le presta sus permisos a
  nadie: solo teclas del teclado, nada escrito en disco y solo desde Archivos de programa. Mira
  [Enye como administrador](https://github.com/ZahiriNatZuke/enye/wiki/Como-administrador).

## Cómo se ve

| | |
| --- | --- |
| ![Configuración general](docs/images/settings-general.es.png) | ![Conjuntos de caracteres](docs/images/settings-characters.es.png) |
| ![Modo juego](docs/images/settings-games.es.png) | ![Tema oscuro](docs/images/settings-dark.es.png) |

## Documentación

La guía está en la [wiki](https://github.com/ZahiriNatZuke/enye/wiki/Inicio), en español e inglés:
[instalación](https://github.com/ZahiriNatZuke/enye/wiki/Instalación),
[uso](https://github.com/ZahiriNatZuke/enye/wiki/Uso),
[configuración](https://github.com/ZahiriNatZuke/enye/wiki/Configuración),
[modo juego](https://github.com/ZahiriNatZuke/enye/wiki/Modo-juego),
[privacidad y seguridad](https://github.com/ZahiriNatZuke/enye/wiki/Privacidad-y-seguridad) y
[solución de problemas](https://github.com/ZahiriNatZuke/enye/wiki/Solución-de-problemas). Las mismas páginas están en
[`docs/wiki`](docs/wiki).

## Descarga

Baja `Enye-<versión>-portable-x64.zip` de la [última versión](https://github.com/ZahiriNatZuke/enye/releases/latest),
descomprímelo donde quieras y ejecuta `enye.exe`. No se instala nada ni hacen falta permisos de administrador. El zip
es **portable**: su configuración se queda en una carpeta `data` junto al programa, así que puede vivir en un USB;
borra el fichero llamado `portable` para guardarla en tu perfil de Windows. Para que
arranque con Windows, activa el interruptor en **Configuración → General**.

Requisitos: Windows 10 (1809 o posterior) o Windows 11, de 64 bits. La ventana de configuración usa el runtime de
WebView2 que Windows 11 ya incluye.

Cada versión se firma sin clave privada: el zip lleva una atestación de procedencia emitida por el flujo de publicación
de este repositorio. Para comprobar una descarga:

```powershell
$v = '0.1.1'   # la versión que descargaste
(Get-FileHash "Enye-$v-portable-x64.zip" -Algorithm SHA256).Hash.ToLower()   # compáralo con SHA256SUMS
# Con GitHub CLI y la sesión iniciada: construido por el flujo de publicación de este repositorio, desde ese tag
gh attestation verify "Enye-$v-portable-x64.zip" --repo ZahiriNatZuke/enye `
  --signer-workflow ZahiriNatZuke/enye/.github/workflows/release.yml --source-ref "refs/tags/v$v"
```

Los ejecutables no llevan firma Authenticode, así que SmartScreen puede avisar la primera vez. Más en
[docs/signing.es.md](docs/signing.es.md).

## Compilar desde el código

```powershell
cargo test --workspace --locked
cargo build --release --locked      # target\release\enye.exe y enye-settings.exe
pwsh scripts\package.ps1            # los reúne en dist\Enye
pwsh scripts\install.ps1            # los copia a %LOCALAPPDATA%\Programs\Enye, añade Enye al menú Inicio y lo arranca
```

Hace falta la versión de Rust indicada en `rust-toolchain.toml` y las herramientas de compilación de C++ de Visual
Studio con un SDK de Windows. Detalles en
[Compilar desde el código](https://github.com/ZahiriNatZuke/enye/wiki/Compilar-desde-el-código).

El código tiene tres partes: `crates/core` (la máquina de estados del gesto, las tablas, la configuración y la
detección de juegos, con las pruebas), `crates/agent` (`enye.exe`, el programa residente, con las llamadas a Win32
declaradas a mano y sin más dependencias que el núcleo) y `crates/settings` (`enye-settings.exe`, una ventana Tauri con
HTML, CSS y JavaScript sin paquetes, que solo vive mientras está abierta).

## Estado

Enye está en sus primeras versiones públicas. Está probada en Windows 11. Cada cambio se corre además de forma
automática en Windows Server 2022, que es de la generación de Windows 10; en un Windows 10 de escritorio no se ha
probado. Las actualizaciones se ofrecen en la ventana de configuración y solo se instalan si tú quieres. Los límites conocidos están en
[Solución de problemas](https://github.com/ZahiriNatZuke/enye/wiki/Solución-de-problemas).

## Contribuir y seguridad

Los errores y las ideas son bienvenidos en las [incidencias](https://github.com/ZahiriNatZuke/enye/issues). Para un
problema de seguridad sigue [SECURITY.es.md](SECURITY.es.md) y no abras una incidencia pública.

## Licencia

[MIT](LICENSE).
