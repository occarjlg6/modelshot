---
title: Actualizar Modelshot
description: Actualiza Modelshot, consulta la versión instalada o instala una anterior.
---

Modelshot no busca ni instala actualizaciones automáticamente.

## Actualizar

Ejecuta otra vez el script de instalación. Sustituye los programas y conserva las instantáneas, los benchmarks y los ajustes.

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh
```

En Windows, cierra antes Modelshot:

```powershell
irm {site}/install.ps1 | iex
```

Si falla la descarga o la verificación, la versión instalada no se modifica.

Si hiciste una instalación manual, extrae el paquete nuevo en otra carpeta y elimina la antigua. Los datos se guardan aparte. Consulta [Carpeta de datos](#data-folder).

## Consultar la versión instalada

```sh
modelshot --version
```

En la aplicación, selecciona **Herramientas → Acerca de Modelshot**. Las novedades de cada versión están en la [página de versiones]({repo}/releases).

## Instalar una versión anterior

En Linux y macOS:

```sh
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0
```

En Windows:

```powershell
$env:MODELSHOT_VERSION = '0.3.0'
irm {site}/install.ps1 | iex
```

Es posible que una versión anterior no abra los archivos escritos por otra más reciente. En ningún caso los modifica. [Haz una copia de seguridad](#back-up-or-move-your-data) antes de instalar una versión anterior.
