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

Pulsa **Win+R**, escribe `powershell -NoProfile` y pulsa **Ctrl+Mayús+Intro** para abrirlo como administrador. Con
`-NoProfile` ese PowerShell no carga tu perfil, que es un fichero que cualquier programa tuyo puede cambiar. Pega
esto. Baja el zip y el instalador directamente a una carpeta protegida, donde ningún otro programa puede cambiarlos
ni leerlos antes que tú, y solo entonces comprueba el zip e instala:

```powershell
$ErrorActionPreference = 'Stop'
$env:PSModulePath = $PSHOME + '\Modules'
$version = '0.3.0'
$stage = [Environment]::GetFolderPath('ProgramFiles') + '\Enye-download'
New-Item -ItemType Directory -Path $stage | Out-Null
$release = "https://github.com/ZahiriNatZuke/enye/releases/download/v$version"
Invoke-WebRequest "$release/Enye-$version-portable-x64.zip" -OutFile "$stage\Enye.zip"
Invoke-WebRequest "$release/SHA256SUMS" -OutFile "$stage\SHA256SUMS"
Invoke-WebRequest "https://raw.githubusercontent.com/ZahiriNatZuke/enye/v$version/scripts/install.ps1" -OutFile "$stage\install.ps1"
icacls $stage /setowner '*S-1-5-32-544' /T /Q | Out-Null
$sum = (Get-Content "$stage\SHA256SUMS" | Select-Object -First 1).Split(' ')[0]
powershell -NoProfile -ExecutionPolicy Bypass -File "$stage\install.ps1" -AllUsers -Zip "$stage\Enye.zip" -Sha256 $sum
Remove-Item $stage -Recurse
```

Qué hace el instalador: solo acepta un zip que ya esté en una carpeta de Archivos de programa que nadie más que un
administrador pueda cambiar. Lo lee una vez, comprueba en memoria su SHA-256 contra el valor que le das, y solo
entonces lo descomprime y deja los dos programas en `C:\Program Files\Enye`, con una entrada en el menú Inicio para
todos los usuarios. No ejecuta nada de la descarga, no toca ningún perfil de usuario, no guarda la versión anterior y
no arranca Enye. Si algo falla a medias, lo que había se queda como estaba.

Si quieres la comprobación fuerte, antes de la línea que instala verifica la firma del zip como explica
[Verificar una descarga](Verificar-una-descarga). El instalador es un fichero de texto: puedes leerlo antes de
ejecutarlo con `notepad "$stage\install.ps1"`.

Para actualizar, repite los mismos pasos con la versión nueva.

Si ya tenías Enye instalado solo para ti (en tu carpeta de usuario), quítalo: su entrada del menú Inicio se llama
igual y apunta a una copia que cualquier programa puede cambiar. Sal de Enye, apaga **Iniciar con Windows** y borra
su carpeta, como explica [Instalación](Instalación).

## Abrirlo

- **A mano:** en el menú Inicio, clic derecho sobre Enye → **Ejecutar como administrador**.
- **Al iniciar sesión:** una tarea programada que lo abre con los permisos más altos, sin aviso. En el mismo
  PowerShell de administrador:

```powershell
$exe = Join-Path ([Environment]::GetFolderPath('ProgramFiles')) 'Enye\enye.exe'
$me = "$env:USERDOMAIN\$env:USERNAME"
Register-ScheduledTask -TaskName 'Enye (administrator)' `
  -Action (New-ScheduledTaskAction -Execute $exe) `
  -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $me) `
  -Principal (New-ScheduledTaskPrincipal -UserId $me -LogonType Interactive -RunLevel Highest) `
  -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit ([TimeSpan]::Zero))
```

  Apaga **General → Iniciar con Windows** en la configuración: ese interruptor abre Enye sin permisos de
  administrador, y tendrías dos arranques.

Si abres Enye como administrador mientras hay otro Enye en marcha sin esos permisos, te lo dice y te pregunta si lo
cierra para ocupar su lugar. Nunca se cierra en silencio dejándote creer que el modo administrador está activo.

## Quitarlo

En un PowerShell de administrador abierto igual que antes:

```powershell
$env:PSModulePath = $PSHOME + '\Modules'
Unregister-ScheduledTask -TaskName 'Enye (administrator)' -Confirm:$false
$stage = [Environment]::GetFolderPath('ProgramFiles') + '\Enye-download'
New-Item -ItemType Directory -Path $stage | Out-Null
Invoke-WebRequest 'https://raw.githubusercontent.com/ZahiriNatZuke/enye/v0.3.0/scripts/install.ps1' -OutFile "$stage\install.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "$stage\install.ps1" -AllUsers -Uninstall
Remove-Item $stage -Recurse
```

La configuración de cada usuario se queda en su perfil (`%APPDATA%\Enye`).
