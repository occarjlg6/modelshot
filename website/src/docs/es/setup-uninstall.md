---
title: Desinstalar Modelshot
description: Desinstala el programa y elimina tus instantáneas solo si quieres.
---

Desinstalar el programa nunca elimina tus instantáneas, tus benchmarks ni tus ajustes. Eso es un paso aparte.

## Desinstalar el programa

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --uninstall
```

Este comando elimina los programas, la entrada del menú y la línea que el instalador añadió al perfil de tu shell.

En Windows, abre **Configuración → Aplicaciones → Aplicaciones instaladas**, busca **Modelshot** y elige **Desinstalar**.

Si extrajiste el paquete a mano, elimina su carpeta. Si lo compilaste con Cargo, consulta [Compilar desde el código fuente](page:setup-from-source#update-and-remove).

## Eliminar tus datos

Esto elimina todas las instantáneas, todos los benchmarks y todos los informes de la carpeta de datos, y no hay forma de recuperarlos. Si tienes dudas, [haz antes una copia de seguridad](#back-up-or-move-your-data).

1. Busca la carpeta. Es `~/.local/share/modelshot` en Linux, `~/Library/Application Support/io.github.occarjlg6.Modelshot` en macOS y `%LOCALAPPDATA%\Modelshot\data` en Windows. Si definiste `MODELSHOT_HOME`, es la carpeta que elegiste.
2. Mira dentro por si hay algo que quieras conservar.
3. Elimínala como cualquier otra carpeta.

Si marcaste la casilla para recordar una [clave de API](#api-key), la clave está en el almacén de contraseñas de tu sistema y no en esta carpeta. Elimínala en la aplicación antes de desinstalar. También puedes eliminarla después. Busca **Modelshot** en **Administrador de credenciales** en Windows, o en **Contraseñas y claves** en Linux. En macOS, Modelshot nunca guarda la clave.
