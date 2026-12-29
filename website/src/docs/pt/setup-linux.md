---
title: Instalar no Linux
description: Instale o Modelshot no Linux com o script ou a partir do pacote, com as bibliotecas da interface gráfica.
---

O pacote é compatível com processadores Intel e AMD de 64 bits (x86-64) e glibc 2.35 ou posterior, como no Ubuntu 22.04, no Debian 12, no Fedora 36 e em versões posteriores.

## Script de instalação

```sh
curl -fsSL {site}/install.sh | sh
```

O script requer `curl` ou `wget`, e `unzip` ou `python3`. Após a instalação, abra um novo terminal para usar o comando `modelshot`.

Ele grava estes arquivos, todos na sua pasta pessoal:

| Caminho | Conteúdo |
| --- | --- |
| `~/.local/lib/modelshot` | Programas, documentação e licenças |
| `~/.local/bin/modelshot` e `modelshot-desktop` | Links para os dois programas |
| `~/.local/share/applications` | Entrada do menu |
| `~/.local/share/icons` | Ícone |
| Perfil do seu shell | Uma linha que adiciona `~/.local/bin` ao `PATH`, só se estiver ausente. Com o Bash, a linha também é adicionada a um perfil de login que não carrega `~/.bashrc` |

As opções são passadas depois de `sh -s --`:

```sh
# Instalar uma versão específica
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0-alpha.1

# Não modificar o perfil do shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliotecas da interface gráfica

A maioria dos ambientes de desktop já inclui estas bibliotecas. O script informa as que faltam. No Debian e no Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Em outras distribuições, instale os pacotes que fornecem `libxkbcommon-x11.so.0`, `libEGL.so.1` e `libGL.so.1`. O comando `modelshot` não precisa de nenhuma delas.

## Instalação manual

1. Na [página de versões]({repo}/releases), baixe o arquivo que termina em `x86_64-unknown-linux-gnu.zip` e o arquivo `.sha256` correspondente.
2. Verifique a soma na pasta do download. A saída deve terminar em `OK`:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extraia o pacote e inicie o aplicativo:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Os programas funcionam em qualquer pasta. Se o shell mostrar `Permission denied`, execute antes `chmod u+x modelshot modelshot-desktop`.

## Windows Subsystem for Linux

Execute o script de instalação dentro da distribuição Linux. O aplicativo para desktop requer o WSLg, incluído no Windows 11 e nas versões atuais do WSL.

Em uma versão prévia, o aplicativo fechava quando a janela era redimensionada no WSLg. Esse caso não foi testado de novo. Se ocorrer, use o [pacote para Windows](page:setup-windows).

## Próximas etapas

- [Início rápido](#quickstart)
- [Atualizar](page:setup-update) ou [desinstalar](page:setup-uninstall)
- [Problemas de instalação](page:setup-problems)
