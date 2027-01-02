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

- `enye.exe` **no tiene código de red**: no puede conectarse a ningún sitio.
- Nunca pide permisos de administrador. Por eso no funciona dentro de ventanas que corren como administrador.
  Desde la versión siguiente a la 0.2.0, si lo abres con «Ejecutar como administrador» lo dice y se cierra: sus
  programas y su configuración están en carpetas donde cualquier programa tuyo puede escribir, y un Enye con esos
  permisos se los prestaría.
- Solo abre otros procesos con el permiso de leer la ruta de su ejecutable, nunca su memoria.
- No tiene telemetría, ni informes de fallos, ni actualización automática.

La ventana de configuración (`enye-settings.exe`) es un programa aparte que solo corre mientras está abierta. Está
hecha con Tauri y el runtime WebView2 de Windows, carga solo sus propios ficheros y el código de Enye no hace
peticiones a internet. WebView2 es el motor de navegador de Microsoft y puede hacer conexiones por su cuenta (por
ejemplo para actualizar sus componentes); Enye lo arranca con la red de fondo apagada, pero no puede prometer por él.

## Cómo se construye

- Las dependencias están fijadas a versiones exactas y se revisan en cada cambio (licencias, avisos, orígenes).
- La compilación activa la protección de flujo de control y la aleatorización de direcciones, enlaza el runtime de C de
  forma estática y carga las bibliotecas del sistema solo desde la carpeta de Windows.
- Las versiones las construye y firma un flujo público; mira [Verificar una descarga](Verificar-una-descarga).

## Avisar de un problema

Mira la [política de seguridad](https://github.com/ZahiriNatZuke/enye/blob/main/SECURITY.es.md). Por favor, no abras
una incidencia pública para una vulnerabilidad.
