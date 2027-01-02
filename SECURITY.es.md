# Política de seguridad

> English version: [SECURITY.md](SECURITY.md). Las dos versiones dicen lo mismo.

## Cómo avisar de una vulnerabilidad

Por favor, **no abras una incidencia pública** para un problema de seguridad.

Avisa en privado con los **avisos de seguridad de GitHub** de este repositorio: abre la pestaña **Security** y elige
**Report a vulnerability**. Eso crea una conversación privada con quienes mantienen el proyecto para hablar del
problema, preparar el arreglo y acordar cuándo se hace público.

Incluye, si puedes:

- la versión de Enye (o el commit) y la de Windows;
- los pasos para reproducirlo, con la entrada más pequeña que lo provoque;
- qué esperabas y qué pasó;
- el efecto que crees que tiene (por ejemplo teclas que llegan a otra ventana, teclas que se guardan o código que
  corre con más permisos que el usuario).

No incluyas datos personales reales ni rutas privadas. Usa marcadores como `%USERPROFILE%`.

## Qué esperar

Es trabajo voluntario. El objetivo es responder en una semana y publicar el arreglo de un problema confirmado en la
siguiente versión de parche; si no se puede, se te dirá.

## Versiones con soporte

Solo la última versión publicada recibe arreglos.

## Lo que Enye promete

- El programa residente (`enye.exe`) nunca usa la red, nunca pide elevación y no guarda ni registra las teclas pulsadas.
- Abierto como administrador por el usuario, no le presta esos permisos a nadie. Un programa del mismo usuario sin
  esos permisos no puede, a través de Enye: ejecutar código con ellos, hacer que Enye escriba, borre o lea un fichero
  por él, hacer que Enye teclee un texto elegido por él en una ventana, ni conseguir una ventana de configuración con
  esos permisos. Para eso solo atiende a las teclas del teclado, lee su configuración con los permisos del
  escritorio, no escribe nada y solo arranca desde una carpeta de Archivos de programa que nadie más que los
  administradores puede cambiar. El detalle está en la página «Enye como administrador» de la guía.
- Lo que Enye teclea va a la ventana en la que se hizo el gesto, o a ninguna.
- Solo abre otros procesos para leer la ruta de su ejecutable; como administrador, también el proceso que dibuja el
  escritorio (para tomar prestados sus permisos) y el de otro Enye en marcha (para saber qué permisos tiene).
- Con un juego reconocido o una aplicación excluida en primer plano, retira su gancho de teclado. En cualquier otro
  programa en pantalla completa exclusiva el gancho sigue y la barra no se abre.

Un comportamiento que rompa alguno de estos puntos es un problema de seguridad y se agradece el aviso.
