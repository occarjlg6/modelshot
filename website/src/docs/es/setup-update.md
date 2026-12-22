---
title: Actualizar Modelshot
description: Cómo actualizar Modelshot, volver a una versión anterior y conservar tus instantáneas.
---

Modelshot nunca busca actualizaciones ni cambia por su cuenta. Tú decides cuándo.

## Actualizar

Ejecuta el comando que usaste para instalarlo. Sustituye el programa y conserva tus instantáneas, tus benchmarks y tus ajustes.

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

En Windows, después de cerrar Modelshot:

```powershell
irm {site}/install.ps1 | iex
```

Si falla la descarga o la verificación, la copia que tienes sigue en su sitio.

Si instalaste el paquete a mano, extrae el nuevo en una carpeta nueva y elimina la antigua. Tus datos están en otro sitio, así que no se pierde nada. Consulta [Carpeta de datos](#data-folder).

## Ver qué versión tienes

```sh
modelshot --version
```

En la aplicación, abre **Tools** (herramientas) y elige **About Modelshot**. Lo que ha cambiado en cada versión está en la [página de versiones]({repo}/releases).

## Volver a una versión anterior

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

En Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Una versión anterior puede rechazar archivos escritos por una más nueva. Nunca los cambia, así que vuelven a abrirse cuando actualizas. Para mayor seguridad, [haz una copia de seguridad](#back-up-or-move-your-data) antes de volver atrás.
