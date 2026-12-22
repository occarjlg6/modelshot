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
| Windows | Visual Studio C++ Build Tools e un SDK di Windows, con la toolchain MSVC di Rust |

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

## Verifica l’installazione

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` crea offline un esempio simulato e mostra il confronto.

## Aggiorna o disinstalla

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
