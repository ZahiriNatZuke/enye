# Instalación

> In English: [Installation](Installation)

## Requisitos

- Windows 10 (versión 1809 o posterior) o Windows 11, de 64 bits. Enye está probado en Windows 11.
- La ventana de configuración necesita el runtime de Microsoft Edge WebView2. Windows 11 lo incluye; en Windows 10
  suele llegar con Microsoft Edge.
- No hacen falta permisos de administrador. Solo si quieres acentos dentro de ventanas que corren como
  administrador: mira [Enye como administrador](Como-administrador).

## Descargar y ejecutar

1. Baja `Enye-<versión>-portable-x64.zip` de la
   [última versión](https://github.com/ZahiriNatZuke/enye/releases/latest).
2. Si quieres, [verifica la descarga](Verificar-una-descarga).
3. Descomprímelo en una carpeta que vayas a conservar, por ejemplo `Documentos\Enye`.
4. Ejecuta `enye.exe`. Aparece un icono con una **ñ** en el área de notificación. Si Enye ya está en marcha,
   ejecutarlo otra vez abre su configuración.

SmartScreen puede avisar la primera vez porque los programas no llevan un certificado de firma de pago. Si la descarga
se verificó, elige **Más información → Ejecutar de todas formas**.

## Modo portable

El zip es portable. Trae un fichero vacío llamado `portable`; mientras ese fichero esté junto a `enye.exe`, Enye guarda
su configuración en una carpeta `data` en ese mismo sitio, junto con la caché de la ventana de configuración
(`data\webview`, que se puede borrar). Puedes llevar la carpeta entera en un USB y no se escribe nada en el perfil del
equipo.

Ten la carpeta en un sitio donde solo tú puedas escribir, como tu perfil o tu propia unidad: quien pueda cambiar
`enye.exe` ahí decide qué se ejecuta.

Borra el fichero `portable` si prefieres la configuración en tu perfil de Windows (`%APPDATA%\Enye`). La configuración
no se mueve sola: copia `config.json` de una carpeta a la otra si cambias.

## Arrancar con Windows

Abre **Configuración** desde el icono de la bandeja y activa **General → Iniciar con Windows**. Añade una entrada solo
para tu usuario (`HKCU\...\Run`, valor `Enye`) que apunta a la carpeta donde está ahora `enye.exe`. Si mueves la
carpeta, el interruptor vuelve a salir apagado: actívalo desde el sitio nuevo. Desde una unidad extraíble o de red el
interruptor no está disponible, porque esa ruta podría contener más adelante otro programa.

## Actualizar

Desde la 0.4.0, **Acerca de → Buscar actualizaciones** descarga la versión nueva, comprueba su firma, la pone en el lugar
de la que tienes y la abre. La configuración se conserva y la versión anterior se borra. Una copia instalada para todos
los usuarios la actualiza un administrador, con el instalador.

A mano: sal de Enye desde el icono de la bandeja (o con **Cerrar Enye** en la configuración, si ocultaste el icono), sustituye
`enye.exe` y `enye-settings.exe` por los nuevos y vuelve a arrancarlo. La configuración se conserva.

Si la ventana de configuración avisa de que el Enye en marcha es de una versión anterior, pulsa **Reiniciar Enye**.

## Desinstalar

1. Apaga **Iniciar con Windows**.
2. Sal desde el icono de la bandeja, o con **Cerrar Enye** en la configuración.
3. Borra la carpeta del programa. Si no estabas en modo portable, borra también `%APPDATA%\Enye`.

## Si vienes de Quick Accent de PowerToys

Las dos herramientas reaccionan al mismo gesto, así que deja activa solo una. **Configuración → Acerca de → Importar de
PowerToys** copia la tecla de activación, los retardos, la posición de la barra, los conjuntos de caracteres y las
aplicaciones excluidas.
