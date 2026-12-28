---
title: Desinstalar Modelshot
description: Desinstala Modelshot y, si quieres, elimina sus datos.
---

Al desinstalar Modelshot no se eliminan las comprobaciones, las colecciones de preguntas ni los ajustes.

## Desinstalar los programas

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Se eliminan los programas, la entrada del menú y la línea añadida al perfil de tu shell.

En Windows, abre **Configuración → Aplicaciones → Aplicaciones instaladas**, busca **Modelshot** y selecciona **Desinstalar**.

Si hiciste una instalación manual, elimina la carpeta extraída. Si usaste Cargo, consulta [Compilar desde el código fuente](page:setup-from-source#update-or-uninstall).

## Eliminar los datos

Este paso elimina de forma permanente todas las comprobaciones, las colecciones de preguntas y los informes de la carpeta de datos. [Haz antes una copia de seguridad](#back-up-or-move-your-data) si puedes necesitarlos.

1. Localiza la carpeta de datos: `~/.local/share/modelshot` en Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` en macOS o `%LOCALAPPDATA%\Modelshot\data` en Windows. Si has definido `MODELSHOT_HOME`, los datos están en esa carpeta.
2. Copia los archivos que quieras conservar.
3. Elimina la carpeta.

Si elegiste recordar una [clave de API](#api-key), está en el almacén de contraseñas del sistema y no en esta carpeta. Elimínala en la aplicación antes de desinstalar, o después, borrando la entrada **Modelshot** en **Administrador de credenciales** en Windows o en **Contraseñas y claves** en Linux. En macOS, Modelshot no guarda claves de API.
