---
title: Problemas de instalación
description: Mensajes del instalador, errores de compilación y del PATH, avisos del sistema y fallos de la interfaz gráfica, con sus soluciones.
---

El instalador no hace ningún cambio hasta que se superan todas las comprobaciones, así que puedes ejecutarlo otra vez sin riesgo.

## Mensajes del instalador

### There is no public release yet

Todavía no hay paquetes publicados. [Compila desde el código fuente](page:setup-from-source).

### GitHub did not answer

El instalador descarga los paquetes de `github.com`. Comprueba la conexión y si un proxy o un cortafuegos la bloquea. En Linux y macOS, el instalador usa el proxy de la variable `https_proxy`. PowerShell usa la configuración de proxy de Windows.

### The package differs from its SHA-256

El archivo descargado no coincide con la suma publicada, por lo que no se ha abierto. Ejecuta otra vez el instalador. Si el mensaje se repite, no instales el paquete. Comprueba si un proxy modifica las descargas e [informa del problema]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

Incluye los mensajes “There is no Linux package for the processor … yet”, “There is no package for a Mac with the processor …” y “Modelshot needs a 64-bit Windows”. Hay paquetes para x86-64 en Linux y Windows, y para Apple Silicon e Intel en macOS. Para otros procesadores, [compila desde el código fuente](page:setup-from-source).

### The package needs glibc

Si el mensaje indica **2.35 or newer**, la versión instalada de glibc es demasiado antigua. Actualiza la distribución o [compila desde el código fuente](page:setup-from-source). Si indica que tu sistema **does not use** glibc, como ocurre en Alpine Linux, compila desde el código fuente.

### Install the program unzip first

El mensaje indica el programa que falta. El instalador requiere `curl` o `wget`; `sha256sum`, `shasum` u `openssl`; y `unzip` o `python3`. En Debian y Ubuntu, ejecuta `sudo apt-get install curl coreutils unzip` y después el instalador.

### … is not a version

Escribe la versión como aparece en la [página de versiones]({repo}/releases), por ejemplo `0.3.0-alpha.1`.

### … could not be downloaded from the release

Si pediste una versión concreta, comprueba que exista en la [página de versiones]({repo}/releases). Los paquetes de una versión nueva pueden tardar unos minutos en aparecer.

### The package does not have the expected files

El paquete está incompleto y el instalador no ha hecho ningún cambio. [Informa del problema]({repo}/issues/new?template=bug_report.yml) e indica la versión.

### The program does not start on this system

El instalador ejecuta una vez la versión nueva antes de cambiar nada. Las líneas anteriores al mensaje contienen el error, que suele ser una biblioteca del sistema ausente o antigua. Consulta los [requisitos del sistema](page:setup-overview#system-requirements). Si tu sistema los cumple, [informa del problema]({repo}/issues/new?template=bug_report.yml).

### The folder … could not be written

Tu usuario no tiene permiso de escritura en la carpeta o el disco está lleno. La instalación anterior no se ha modificado. Corrige los permisos o libera espacio y ejecuta otra vez el instalador.

### modelshot exists and does not belong to this installer

En `~/.local/bin` hay un archivo `modelshot` de otro origen y el instalador no lo sobrescribe. Mueve el archivo y ejecuta otra vez el instalador.

### The installed copy is in use

Windows no puede sustituir un programa en ejecución. Cierra Modelshot y las terminales que estén ejecutando `modelshot`, y vuelve a ejecutar el instalador.

## Errores de compilación en Windows

### `error calling dlltool 'dlltool.exe': program not found`

Rust está usando el toolchain GNU, que necesita el `dlltool.exe` de MinGW-w64. Cambia al [toolchain MSVC](page:setup-from-source#windows-toolchain) y vuelve a compilar:

```powershell
rustup default stable-msvc
```

Si `rustc -vV` sigue mostrando un `host` que termina en `windows-gnu`, otra copia de Rust aparece antes en el `PATH`. Ejecuta `where.exe rustc` para ver todas las copias y desinstala la otra o quítala del `PATH`. Si no se encuentra `rustup`, instala Rust con [rustup](https://rustup.rs/).

### `` linker `link.exe` not found ``

Faltan las herramientas de C++ de Visual Studio. Instala [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con la carga de trabajo **Desarrollo para el escritorio con C++**, que incluye el enlazador y el SDK de Windows, y vuelve a compilar.

## Errores al actualizar o desinstalar en Windows

### `Access is denied. (os error 5)`

Windows no permite sustituir ni eliminar un programa en ejecución. Con Modelshot abierto, `cargo install` se detiene con `failed to move` y `cargo uninstall`, con `failed to remove file`. Cierra Modelshot y las terminales que estén ejecutando `modelshot`, y vuelve a ejecutar el comando.

Si se desinstaló `modelshot` pero no `modelshot-desktop`, desinstala solo la aplicación de escritorio:

```powershell
cargo uninstall modelshot-desktop
```

Si el error continúa, finaliza `modelshot-desktop.exe` y `modelshot.exe` en la pestaña **Detalles** del Administrador de tareas. El texto que precede a `(os error 5)` depende del idioma de Windows.

## Comando no encontrado

Si la terminal muestra `modelshot: command not found`, `command not found: modelshot` o que no se reconoce el término:

1. Abre una terminal nueva. Las que ya estaban abiertas conservan el `PATH` anterior.
2. En Linux y macOS, ejecuta `echo $PATH`. Si no aparece `.local/bin`, añade esta línea al perfil de tu shell, como `~/.zprofile` en macOS o `~/.bashrc` en Linux:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. En Linux, si la entrada del menú no inicia la aplicación, cierra la sesión y vuelve a iniciarla.

Si se ejecuta una versión que no esperabas, hay dos copias instaladas. Este comando las muestra:

```sh
type -a modelshot
```

En PowerShell, usa `Get-Command modelshot -All`.

## Avisos de seguridad

Los paquetes todavía no llevan una firma verificada, por lo que el sistema puede bloquear un paquete descargado con el navegador. El [script de instalación](page:setup-overview) no activa esa comprobación, porque solo los navegadores marcan los archivos descargados. En su lugar, verifica la suma SHA-256.

En un Mac, el aviso de que Apple no ha podido verificar que «Modelshot» no contenga software malicioso significa que Apple no ha revisado la aplicación, no que haya encontrado algo. Después de verificar la suma, puedes [permitir la aplicación](page:setup-macos#manual-installation) en los ajustes del sistema. En Windows, consulta el [primer inicio](page:setup-windows#manual-installation).

No desactives las protecciones del sistema. Si un aviso indica que la aplicación está dañada o que dañará el ordenador, elimina el paquete.

## La aplicación de escritorio no se abre

Iníciala desde una terminal para ver el error:

```sh
modelshot-desktop
```

```powershell
modelshot-desktop 2>&1 | ForEach-Object { "$_" }
```

- **Linux:** instala las [dependencias de la interfaz gráfica](page:setup-linux#desktop-app-dependencies). Los errores que mencionan **glutin** o **winit** apuntan al controlador gráfico.
- **Windows:** la aplicación de escritorio requiere Direct3D 12. Actualiza el controlador gráfico.
- **Sin escritorio gráfico:** usa la [línea de comandos](#command-line-basics).

Los mensajes concretos se explican en [La aplicación no se inicia](#the-app-does-not-start).

## Informar de un problema

[Abre una incidencia]({repo}/issues/new?template=bug_report.yml) con el sistema operativo, la versión de Modelshot y el mensaje exacto. Las incidencias son públicas: no incluyas claves de API, comprobaciones guardadas ni rutas personales. Para las vulnerabilidades, usa la [página de seguridad]({repo}/security).
