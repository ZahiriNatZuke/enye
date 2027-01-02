# Enye como administrador

> In English: [As administrator](As-administrator)

Windows no deja que un programa normal vea las teclas que escribes en una ventana que corre como administrador (un
terminal elevado, el Administrador de tareas, un instalador). Para tener acentos ahí, Enye tiene que correr también
como administrador. Desde la versión 0.3.0 puede hacerlo sin prestarle esos permisos a nadie.

No lo necesitas para el uso normal. Si no escribes dentro de ventanas de administrador, deja Enye como está.

## La idea

Un programa con permisos de administrador es un objetivo: cualquier otro programa de tu sesión, sin permisos, puede
intentar usarlo para hacer lo que él solo no puede. Enye, como administrador, no confía en nada que un programa así
pueda tocar. No comprueba si un dato es bueno: deja de usarlo.

## Qué cambia cuando Enye corre como administrador

- **Solo cuentan las teclas del teclado.** Las teclas que envía un programa pasan de largo, sin tocar, y no abren la
  barra. Por eso en este modo Enye no responde al teclado en pantalla, al dictado, a las herramientas de control
  remoto ni a las que reasignan teclas (Keyboard Manager de PowerToys, AutoHotkey): para Windows, esas teclas las
  escribe un programa. Enye tampoco le pregunta a Windows qué teclas están pulsadas, porque esa respuesta también se
  puede falsear: lleva su propia cuenta con lo que vio llegar del teclado.
- **Lo que Enye escribe llega a la ventana donde escribías, o a ninguna.** Antes de enviar cada grupo de teclas mira
  qué ventana está delante. Si ya no es la del gesto, no envía nada. Esto vale también para el Enye normal.
- **«Mis caracteres» admite solo letras sueltas.** De lo que añadiste a mano se usan las entradas de una sola letra no
  inglesa (como `ṅ` o `ǹ`). Los textos de varias letras, los símbolos y las letras del teclado inglés se ignoran en
  este modo, porque un programa sin permisos puede escribir en ese fichero. Los conjuntos que trae Enye no cambian.
- **La configuración se lee con los permisos del escritorio, no con los de administrador.** Enye toma prestados, solo
  para abrir y leer ese fichero, los permisos normales del programa que dibuja tu escritorio. Un fichero que tú no
  podrías leer sin ser administrador, Enye tampoco lo lee. Solo lee de un disco fijo del equipo, con límite de tamaño
  y de tiempo.
- **No escribe nada en disco.** El orden por uso empieza vacío y vive en memoria hasta que cierras Enye. Un fichero de
  configuración dañado se queda como está.
- **La barra sigue al cursor solo por Windows.** No pregunta la posición por accesibilidad, que sería aceptar datos
  de otro programa. Donde el programa no le dice a Windows dónde está su cursor, la barra sale en su posición fija.
- **La ventana de configuración se abre sin permisos de administrador**, con un entorno limpio. Si la abres tú como
  administrador, se vuelve a abrir sola sin ellos. Si no se puede, Enye te lo dice y no abre nada.
- **Los demás programas pueden pedirle lo mismo que a cualquier Enye:** leer otra vez la configuración, pausar,
  reanudar, abrir la configuración y cerrarse.
- **La barra se cierra sola a los 15 segundos** sin escribir nada, y Enye olvida las teclas que creía pulsadas si el
  teclado lleva 10 segundos callado. Así no se queda esperando una tecla que se soltó donde no podía verla (por
  ejemplo, en el aviso de permisos de Windows).
- **Lo dice.** `enye.exe --state` muestra `as administrator yes` y la primera página de la configuración lo avisa.

Si elevas con **otra cuenta** (un usuario estándar que escribe la contraseña de un administrador), Enye corre con la
configuración de fábrica y no puede abrir su ventana de configuración: no lee los ficheros de una cuenta con los
permisos de otra.

## Por qué importa la carpeta

Al abrir un programa como administrador, Windows eleva lo que haya en ese fichero en ese momento. Si `enye.exe` está
en tu carpeta de usuario, cualquier programa puede cambiarlo por otro y esperar a que lo abras.

Por eso, como administrador, Enye **solo arranca** si está dentro de Archivos de programa y nadie que no sea
administrador puede cambiar el fichero ni ninguna carpeta por encima de él. Desde otro sitio muestra un aviso y se
cierra. `enye.exe --check-folder` te dice si una copia cumple.

## Instalarlo en Archivos de programa

Antes, lo que esta receta puede y no puede hacer. Si en tu sesión ya corre un programa malicioso, ninguna receta
vuelve seguro el momento de pedir permisos de administrador: ese programa puede cambiar lo que copias, lo que pegas o
lo que descargas. Eso no lo arregla Enye ni ningún otro programa. Lo que sigue evita que la instalación misma sea la
puerta: nada del usuario corre antes de limpiar el entorno, todo se baja directamente a una carpeta protegida y lo
que se ejecuta va firmado.

**1. Abre un símbolo del sistema como administrador.** Pulsa **Win+R**, escribe `C:\Windows\System32\cmd.exe /d` y
pulsa **Ctrl+Mayús+Intro**. La ruta completa y `/d` hacen que no arranque nada configurado en tu usuario. Es `cmd` y
no PowerShell porque un PowerShell abierto a mano carga módulos de tu carpeta de Documentos, que cualquier programa
puede escribir, antes de que puedas teclear nada.

**2. Baja los ficheros a una carpeta protegida.** Pega esto:

```bat
set COR_ENABLE_PROFILING=
set COR_PROFILER=
set COR_PROFILER_PATH=
set "PSModulePath=C:\Windows\System32\WindowsPowerShell\v1.0\Modules"
set "V=0.3.0"
set "D=C:\Program Files\Enye-download"
mkdir "%D%"
C:\Windows\System32\curl.exe -fsSL -o "%D%\Enye.zip" https://github.com/ZahiriNatZuke/enye/releases/download/v%V%/Enye-%V%-portable-x64.zip
C:\Windows\System32\curl.exe -fsSL -o "%D%\install.ps1" https://github.com/ZahiriNatZuke/enye/releases/download/v%V%/install.ps1
C:\Windows\System32\curl.exe -fsSL -o "%D%\SHA256SUMS" https://github.com/ZahiriNatZuke/enye/releases/download/v%V%/SHA256SUMS
C:\Windows\System32\icacls.exe "%D%" /setowner *S-1-5-32-544 /T /Q
```

Las tres primeras líneas quitan variables que harían cargar código ajeno en PowerShell. La carpeta está dentro de
Archivos de programa: los demás programas pueden leerla, pero no cambiar nada en ella.

**3. Comprueba la firma.** En una ventana de terminal **normal**, no en la de administrador (la herramienta de
GitHub toma su configuración de tu carpeta de usuario), con la [CLI de GitHub](https://cli.github.com) con sesión
iniciada:

```powershell
gh attestation verify "C:\Program Files\Enye-download\Enye.zip" --repo ZahiriNatZuke/enye
gh attestation verify "C:\Program Files\Enye-download\install.ps1" --repo ZahiriNatZuke/enye
```

Las dos deben terminar en «Verification succeeded». Dice que el zip y el instalador salieron del flujo de
publicación de este repositorio, y no depende de por dónde llegaron. Sin la CLI, puedes leer el instalador con
`notepad "C:\Program Files\Enye-download\install.ps1"`; la lista `SHA256SUMS` sola protege de una descarga dañada,
no de alguien que manipule tu conexión, porque llega por el mismo camino. Más detalle en
[Verificar una descarga](Verificar-una-descarga).

**4. Instala.** De vuelta en la ventana de administrador:

```bat
for /f %H in ('C:\Windows\System32\findstr.exe /c:"portable-x64.zip" "%D%\SHA256SUMS"') do set "SUM=%H"
C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "%D%\install.ps1" -AllUsers -Zip "%D%\Enye.zip" -Sha256 %SUM% -LogonTask
rmdir /s /q "%D%"
```

Qué hace el instalador: solo acepta un zip que ya esté en una carpeta de Archivos de programa que nadie más que un
administrador pueda cambiar. Lo lee una vez, comprueba en memoria su SHA-256 contra el valor que le das, y solo
entonces lo descomprime y deja los dos programas en `C:\Program Files\Enye`, con una entrada en el menú Inicio para
todos los usuarios. No ejecuta nada de la descarga, no toca ningún perfil de usuario, no guarda la versión anterior y
no arranca Enye. Si algo falla a medias, lo que había se queda como estaba.

`-LogonTask` añade una tarea programada que abre Enye como administrador, sin aviso, cuando inicias sesión. Quítalo
de la línea si prefieres abrirlo a mano.

Si Windows no está en `C:`, cambia `C:\Windows` y `C:\Program Files` por los tuyos. Para actualizar, repite los
mismos pasos con la versión nueva.

Si ya tenías Enye instalado solo para ti (en tu carpeta de usuario), quítalo: su entrada del menú Inicio se llama
igual y apunta a una copia que cualquier programa puede cambiar. Sal de Enye, apaga **Iniciar con Windows** y borra
su carpeta, como explica [Instalación](Instalación).

## Abrirlo

- **A mano:** en el menú Inicio, clic derecho sobre Enye → **Ejecutar como administrador**.
- **Al iniciar sesión:** con la tarea que añade `-LogonTask`. Apaga **General → Iniciar con Windows** en la
  configuración: ese interruptor abre Enye sin permisos de administrador, y tendrías dos arranques.

Si abres Enye como administrador mientras hay otro Enye en marcha sin esos permisos, te lo dice y te pregunta si lo
cierra para ocupar su lugar. Nunca se cierra en silencio dejándote creer que el modo administrador está activo.

## Quitarlo

Sal de Enye y, en un símbolo del sistema de administrador abierto como antes:

```bat
C:\Windows\System32\schtasks.exe /Delete /TN "Enye (administrator)" /F
rmdir /s /q "C:\Program Files\Enye"
del "C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Enye.lnk"
```

La configuración de cada usuario se queda en su perfil (`%APPDATA%\Enye`).
