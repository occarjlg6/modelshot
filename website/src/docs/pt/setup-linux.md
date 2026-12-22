---
title: Modelshot no Linux
description: Instale o Modelshot no Linux com um comando ou com o pacote e veja quais bibliotecas a janela exige.
---

O pacote é para processadores Intel e AMD de 64 bits (x86-64) com glibc 2.35 ou mais recente. O Ubuntu 22.04, o Debian 12, o Fedora 36 e as versões posteriores têm essa biblioteca.

## Instalar com um comando

```sh
curl -fsSL {site}/install.sh | sh
```

O instalador precisa de `curl` ou `wget`, e de `unzip` ou `python3` para abrir o pacote. Depois, abra um novo terminal para usar o comando `modelshot`.

Tudo o que ele grava fica dentro da sua pasta pessoal:

| Local | O que é |
| --- | --- |
| `~/.local/lib/modelshot` | Os programas, os guias e as licenças |
| `~/.local/bin/modelshot` e `modelshot-desktop` | Links para os dois programas |
| `~/.local/share/applications` | O item no menu |
| `~/.local/share/icons` | O ícone |
| O perfil do seu shell | Uma linha que adiciona `~/.local/bin` ao `PATH`, só se essa pasta ainda não estiver nele |

Adicione opções depois de `sh -s --`:

```sh
# Uma versão específica em vez da mais recente
curl -fsSL {site}/install.sh | sh -s -- --version 0.3.0

# Não alterar o perfil do shell
curl -fsSL {site}/install.sh | sh -s -- --no-path
```

## Bibliotecas para a janela

A maioria dos ambientes gráficos já tem essas bibliotecas. O instalador avisa se alguma estiver faltando. No Debian e no Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Em outras distribuições, procure os pacotes que contêm `libxkbcommon-x11.so.0`, `libEGL.so.1` e `libGL.so.1`. O comando `modelshot` não precisa de nenhuma dessas bibliotecas.

## Instalar manualmente

1. Baixe na [página de versões]({repo}/releases) o arquivo que termina em `x86_64-unknown-linux-gnu.zip` e o arquivo `.sha256` que está ao lado dele.
2. Compare os dois na pasta do download. A resposta precisa terminar em `OK`, ou em `SUCESSO` se o sistema estiver em português:

   ```sh
   sha256sum -c modelshot-*-x86_64-unknown-linux-gnu.zip.sha256
   ```

3. Extraia o pacote e inicie o aplicativo:

   ```sh
   unzip modelshot-*-x86_64-unknown-linux-gnu.zip
   cd modelshot-*-x86_64-unknown-linux-gnu
   ./modelshot-desktop
   ```

Os programas funcionam em qualquer pasta. Se o terminal responder `Permission denied` ou `Permissão negada`, execute antes `chmod u+x modelshot modelshot-desktop`.

## Subsistema do Windows para Linux

Use o mesmo comando dentro da distribuição Linux. A janela precisa do WSLg, que vem com o Windows 11 e com as versões atuais do WSL. Em uma das primeiras versões prévias, a janela fechava ao ser redimensionada no WSLg. Ninguém verificou ainda se isso continua acontecendo. Se acontecer, use o [pacote do Windows](page:setup-windows).

## Próximos passos

- [Seus primeiros cinco minutos](#your-first-five-minutes)
- [Atualizar](page:setup-update) ou [remover](page:setup-uninstall) o Modelshot
- [Problemas de instalação](page:setup-problems)
