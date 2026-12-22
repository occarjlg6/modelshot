---
title: Compila dal codice sorgente
description: Compila e installa Modelshot con Rust, per i processori e i sistemi che non hanno un pacchetto.
---

Compila tu Modelshot se non esiste un pacchetto per il tuo sistema o se prima vuoi leggere il codice. Servono qualche minuto e la versione stabile attuale di Rust.

## Prepara il sistema

Installa Rust con [rustup](https://rustup.rs/). Ti serve anche un compilatore C, perché l’indice della cronologia usa SQLite.

| Sistema | Da installare prima |
| --- | --- |
| Debian o Ubuntu | `sudo apt-get install build-essential pkg-config` e le [librerie per la finestra](page:setup-linux#libraries-for-the-window) |
| macOS | `xcode-select --install` |
| Windows | Visual Studio C++ Build Tools e un Windows SDK, con la toolchain MSVC di Rust |

## Compila e installa

```sh
git clone {repo}.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
cargo install --path crates/modelshot-desktop --frozen
```

`cargo fetch` scarica le dipendenze, e i due comandi successivi non hanno bisogno della rete. Ometti l’ultimo se vuoi solo il comando.

Cargo mette entrambi i programmi in `~/.cargo/bin`, oppure in `%USERPROFILE%\.cargo\bin` su Windows. Quella cartella deve essere nel tuo `PATH`, e di solito se ne occupa rustup.

## Verifica che funzioni

```sh
modelshot --version
modelshot demo
modelshot-desktop
```

`modelshot demo` esegue un esempio simulato senza rete e mostra nel terminale come leggerlo.

## Aggiorna e rimuovi

Per aggiornare, esegui questi comandi nella cartella del codice sorgente:

```sh
git pull
cargo install --path crates/modelshot-cli --locked
cargo install --path crates/modelshot-desktop --locked
```

Per rimuovere i programmi e conservare i tuoi dati:

```sh
cargo uninstall modelshot modelshot-desktop
```

Se usi anche il programma di installazione di questo sito, esistono due copie. Risponde quella che viene prima nel tuo `PATH`.
