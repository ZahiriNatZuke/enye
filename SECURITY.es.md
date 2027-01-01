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

- El programa residente (`enye.exe`) nunca usa la red, nunca se eleva y no guarda ni registra las teclas pulsadas.
- Solo abre otros procesos para leer la ruta de su ejecutable.
- Con un juego reconocido o una aplicación excluida en primer plano, retira su gancho de teclado. En cualquier otro
  programa en pantalla completa exclusiva el gancho sigue y la barra no se abre.

Un comportamiento que rompa alguno de estos puntos es un problema de seguridad y se agradece el aviso.
