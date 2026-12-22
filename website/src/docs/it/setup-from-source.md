---
title: Compila dal codice sorgente
description: Compila e installa Modelshot con Cargo, per processori e sistemi senza pacchetto.
---

Per compilare Modelshot servono la versione stabile attuale di Rust, un compilatore C e Git.

## Prerequisiti

Installa Rust con [rustup](https://rustup.rs/), poi le dipendenze per il tuo sistema:

| Sistema operativo | Dipendenze |
| --- | --- |
| Debian o Ubuntu | `sudo apt-get install build-essential pkg-config` e le [librerie per l’interfaccia grafica](page:setup-linux#desktop-app-dependencies) |
| macOS | `xcode-select --install` |
| Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con il carico di lavoro **Sviluppo di applicazioni desktop con C++** e la [toolchain MSVC](page:setup-from-source#windows-toolchain) |

### Toolchain su Windows

Usa la toolchain MSVC, quella predefinita di rustup su Windows. La toolchain GNU richiede MinGW-w64 e non viene testata con Modelshot. Controlla quale è attiva:

```powershell
rustc -vV
```

La riga `host` deve terminare con `windows-msvc`. Se termina con `windows-gnu`, cambia toolchain:

```powershell
rustup default stable-msvc
```

`rustup default` vale per tutti i tuoi progetti. Per cambiare toolchain solo nella cartella del repository, esegui al suo interno `rustup override set stable-msvc` dopo averlo clonato.

## Compila e installa

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` scarica le dipendenze. I due comandi `cargo install` funzionano offline. Ometti l’ultimo per installare solo la riga di comando.

Cargo installa i due programmi in `~/.cargo/bin` o, su Windows, in `%USERPROFILE%\.cargo\bin`. Di norma rustup aggiunge questa cartella al `PATH`.

Se la compilazione non riesce su Windows, consulta [Errori di compilazione su Windows](page:setup-problems#build-errors-on-windows).

## Verifica l’installazione

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crea offline un esempio simulato e mostra il confronto.

## Aggiorna o disinstalla

Su Windows, chiudi prima Modelshot. Cargo non può sostituire né eliminare un programma in esecuzione e si interrompe con [`Access is denied. (os error 5)`](page:setup-problems#access-is-denied-os-error-5).

Per aggiornare, esegui nella cartella del repository:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Per disinstallare i programmi e conservare i dati:

```sh
cargo uninstall modelshot modelshot-desktop
```

Se Modelshot è installato anche da un pacchetto, la shell esegue la copia che compare per prima nel `PATH`.
