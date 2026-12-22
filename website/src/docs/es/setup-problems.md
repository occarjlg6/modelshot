---
title: Problemas de instalación
description: Qué significa cada mensaje del instalador y qué hacer cuando Modelshot no se abre.
---

Busca el mensaje que ves. El instalador no cambia nada hasta que ha superado todas las verificaciones, así que siempre puedes ejecutarlo otra vez.

## Mensajes del instalador

### There is no public release yet

Todavía no hay ninguna versión pública. Los paquetes no se han publicado. Mientras tanto, puedes [compilar Modelshot desde el código fuente](page:setup-from-source).

### GitHub did not answer

GitHub no ha respondido. El instalador lee los paquetes de `github.com`. Comprueba tu conexión. En la red de una empresa, puede que un proxy o un filtro la bloquee. El instalador para Linux y macOS usa el proxy de la variable `https_proxy`. PowerShell usa el proxy de Windows.

### The package differs from its SHA-256

El paquete no coincide con su SHA-256. El archivo ha cambiado por el camino, así que el instalador no lo ha abierto. Ejecuta el comando otra vez. Si el mensaje vuelve a aparecer, no instales el paquete. Averigua si tu red sustituye las descargas y [avísanos]({repo}/issues/new?template=bug_report.yml).

### There is no package for this processor

No hay ningún paquete para este procesador. Este apartado vale para los mensajes «There is no Linux package for the processor … yet», «There is no package for a Mac with the processor …» y «Modelshot needs a 64-bit Windows». Hay paquetes para x86-64 en Linux y Windows, y para el chip de Apple y los procesadores Intel en macOS. En otros procesadores, [compila Modelshot desde el código fuente](page:setup-from-source).

### The package needs glibc

El paquete necesita glibc. Este mensaje tiene dos formas. Si dice **2.35 or newer**, tu Linux es más antiguo que el sistema en el que se compiló el paquete. Actualiza el sistema o [compila Modelshot desde el código fuente](page:setup-from-source). Si dice que tu sistema **does not use** glibc, como ocurre en Alpine, tienes que compilarlo.

### Install the program unzip first

Primero hay que instalar un programa, y el mensaje dice cuál falta. El instalador necesita `curl` o `wget` para descargar, `sha256sum`, `shasum` u `openssl` para comparar y `unzip` o `python3` para abrir el paquete. En Debian y Ubuntu, ejecuta `sudo apt-get install curl coreutils unzip`. Después, ejecuta otra vez el instalador.

### … is not a version

Eso no es una versión. Escríbela como aparece en la [página de versiones]({repo}/releases), por ejemplo `0.3.0`.

### … could not be downloaded from the release

No se ha podido descargar un archivo de la versión. Si has pedido una versión concreta, comprueba su número en la [página de versiones]({repo}/releases). Cuando sale una versión nueva, el paquete para tu sistema también puede tardar unos minutos en aparecer.

### The package does not have the expected files

El paquete no contiene los archivos que debería, así que el instalador no ha cambiado nada. [Dinos]({repo}/issues/new?template=bug_report.yml) qué versión era.

### The program does not start on this system

El programa no se inicia en este sistema. El instalador inicia una vez el programa nuevo antes de cambiar nada. Aquí no se ha iniciado, y las líneas que hay encima del mensaje dicen por qué. Lo habitual es que falte una biblioteca del sistema o que sea demasiado antigua. Compara tu sistema con [lo que necesita Modelshot](page:setup-overview#what-your-computer-needs) y [avísanos]({repo}/issues/new?template=bug_report.yml) si debería funcionar.

### The folder … could not be written

No se ha podido escribir en una carpeta. Tu usuario no tiene permiso para escribir en la carpeta que indica el mensaje, o el disco está lleno. La copia que ya estaba instalada sigue en su sitio. Recupera el acceso a la carpeta o libera espacio, y ejecuta otra vez el instalador.

### modelshot exists and does not belong to this installer

Existe un `modelshot` que no es de este instalador. Ya estaba en `~/.local/bin`, puesto por otro medio. El instalador no sustituye lo que no ha escrito. Mueve ese archivo a otro sitio y ejecuta otra vez el instalador.

### The installed copy is in use

La copia instalada está en uso. Windows no puede sustituir un programa que se está ejecutando. Cierra Modelshot y todas las terminales que estén ejecutando `modelshot`, y después ejecuta otra vez el instalador.

## No se encuentra el comando

Si la terminal dice `modelshot: command not found`, `command not found: modelshot` o que no se reconoce el término:

1. Abre una terminal nueva. Una que ya estaba abierta conserva el `PATH` antiguo.
2. En Linux y macOS, mira tu `PATH` con `echo $PATH`. Si `.local/bin` no aparece, añade esta línea al perfil de tu shell, como `~/.zprofile` o `~/.profile`:

   ```sh
   export PATH="$HOME/.local/bin:$PATH"
   ```

3. En Linux, cierra la sesión y vuelve a iniciarla si la entrada del menú no inicia la aplicación.

Si se ejecuta una versión que no es la que esperas, tienes dos copias. Esto muestra dónde están:

```sh
type -a modelshot
```

En PowerShell, usa `Get-Command modelshot -All`.

## Tu sistema muestra un aviso

Los paquetes todavía no llevan una firma verificada de quien los publica, así que tu sistema puede bloquear un paquete que has descargado con un navegador. Con el [instalador](page:setup-overview) no aparece ese aviso, porque la marca que inicia esa verificación la pone el navegador. En su lugar, el instalador compara el SHA-256.

No desactives nunca la protección de tu sistema. Si un aviso dice que la aplicación está dañada o contiene software malicioso, elimina el paquete.

## La ventana no se abre

Inicia la aplicación desde una terminal para leer el motivo:

```sh
modelshot-desktop
```

- **En Linux**, instala las [bibliotecas para la ventana](page:setup-linux#libraries-for-the-window). Un error con **glutin** o **winit** apunta al controlador gráfico.
- **En Windows**, la ventana necesita Direct3D 12. Actualiza el controlador gráfico.
- **Sin pantalla**, por ejemplo en un servidor, usa el [comando](#command-line-basics).

El manual explica cada mensaje: [La aplicación no se inicia](#the-app-does-not-start).

## Si el problema continúa

[Informa del problema]({repo}/issues/new?template=bug_report.yml) e indica tu sistema, la versión de Modelshot y el mensaje exacto. No incluyas claves de API, instantáneas ni rutas de tus carpetas, porque lo que envíes será público. Si se trata de un problema de seguridad, usa la [página de seguridad]({repo}/security).
