# Privacidad y seguridad

> In English: [Privacy and security](Privacy-and-security)

Un programa que escucha el teclado merece una explicación clara de lo que hace.

## Qué ve y qué guarda Enye

- **Teclas.** El programa residente (`enye.exe`) ve todas las teclas mientras su escucha está activa, como cualquier
  herramienta de este tipo. Las usa solo para seguir el gesto. **No** las guarda, no las registra y no las envía.
- **Contadores de uso.** Con **Ordenar por uso** activado, Enye recuerda cuántas veces elegiste cada carácter de la
  barra y cuál elegiste más recientemente, en `usage.json`. Sin fechas ni horas. Esto también ocurre si eliges un
  carácter en un campo de contraseña. Al apagar la opción, los contadores se borran, también si la apagas con Enye
  cerrado: lo comprueba al arrancar.
- **El programa en primer plano.** Para saber si hay un juego delante, Enye lee la ruta del programa dueño de la
  ventana activa. No se guarda nada en disco.
- **Su estado.** Enye publica qué está haciendo para que la ventana de configuración y `enye.exe --state` lo puedan
  mostrar: si está en pausa, si escucha el teclado, el nombre del último programa en el que se quedó quieto (un juego,
  una aplicación excluida) y cinco contadores desde que arrancó. Lo tiene en memoria, lo pueden leer los programas de
  tu propia sesión y se pierde al cerrar Enye. Nunca incluye teclas ni texto.
- **Dónde está el cursor de texto.** Solo con **Barra junto al cursor de texto** encendida, Enye pregunta la posición
  del cursor al programa en el que escribes, por Windows o por accesibilidad. Pide la posición, nunca el texto.
- **Configuración.** `config.json` y `usage.json`, en `%APPDATA%\Enye` o en la carpeta `data` en modo portable.

## Lo que Enye nunca hace

- `enye.exe` **no tiene código de red**: no puede conectarse a ningún sitio. Si lo guardas en una unidad de red, es
  Windows quien usa la red para leer sus ficheros.
- Nunca pide permisos de administrador por su cuenta. Sin ellos no funciona dentro de ventanas que corren como
  administrador. Si quieres acentos ahí, puedes abrirlo tú como administrador: desde la 0.3.0, un Enye que corre así
  no le presta sus permisos a nadie. Solo atiende a las teclas del teclado, lee su configuración con los permisos
  normales del escritorio, no escribe nada en disco y solo arranca desde una carpeta que nadie más que un
  administrador puede cambiar. Todo el detalle está en [Enye como administrador](Como-administrador).
- Solo abre otros procesos con el permiso de leer la ruta de su ejecutable, nunca su memoria. Como administrador abre
  además el proceso que dibuja el escritorio, para tomar prestados sus permisos normales, y el de otro Enye en marcha,
  para saber si tiene permisos de administrador.
- No tiene telemetría, ni informes de fallos, y nada se instala sin que pulses **Actualizar**.

La ventana de configuración (`enye-settings.exe`) es un programa aparte que solo corre mientras está abierta. Está
hecha con Tauri y el runtime WebView2 de Windows, carga solo sus propios ficheros y hace un solo
tipo de petición: al abrirse, o cuando pulsas **Buscar actualizaciones**, le pregunta a GitHub cuál es la última
versión, con el `curl.exe` de Windows y sin nada sobre ti ni tu PC. Se apaga en **Acerca de → Buscar al abrir esta
ventana**. Una actualización solo se usa si lleva la firma de las versiones publicadas para esa versión y ese fichero.
WebView2 es el motor de navegador de Microsoft y puede hacer conexiones por su cuenta (por
ejemplo para actualizar sus componentes); Enye lo arranca con la red de fondo apagada, pero no puede prometer por él.

## Cómo se construye

- Las dependencias están fijadas a versiones exactas y se revisan en cada cambio (licencias, avisos, orígenes).
- La compilación activa la protección de flujo de control y la aleatorización de direcciones, enlaza el runtime de C de
  forma estática y carga las bibliotecas del sistema solo desde la carpeta de Windows.
- Las versiones las construye y firma un flujo público; mira [Verificar una descarga](Verificar-una-descarga).

## Avisar de un problema

Mira la [política de seguridad](https://github.com/ZahiriNatZuke/enye/blob/main/SECURITY.es.md). Por favor, no abras
una incidencia pública para una vulnerabilidad.
