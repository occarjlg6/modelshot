---
title: Instalar o Modelshot
description: Um só comando instala o Modelshot no Linux, no macOS e no Windows, sem privilégios de administrador.
---

O Modelshot é um aplicativo para computador e um comando, `modelshot`. Os dois vêm no mesmo pacote e usam os mesmos arquivos. Você não precisa de conta nem de privilégios de administrador.

## Instalar com um comando

No Linux e no macOS, cole isto em um terminal:

```sh
curl -fsSL {site}/install.sh | sh
```

No Windows, cole isto no PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

Depois, abra o **Modelshot** no menu do seu sistema e escolha **Run offline example** (executar o exemplo offline). Por enquanto, o aplicativo está em inglês. O exemplo não precisa de chave nem de rede. Veja [Seus primeiros cinco minutos](#your-first-five-minutes).

Cada sistema tem sua própria página, com o que o instalador altera e como instalar manualmente: [Linux](page:setup-linux), [macOS](page:setup-macos) e [Windows](page:setup-windows).

## O que o instalador faz

1. Procura a versão mais recente no GitHub e baixa o pacote para o seu sistema.
2. Compara o pacote com o SHA-256 dele. Se forem diferentes, a instalação é interrompida e nada é aberto.
3. Inicia o novo programa uma vez para verificar se ele funciona neste computador.
4. Coloca o aplicativo em uma pasta do seu usuário (no Mac, na pasta Aplicativos), adiciona-o ao menu e deixa o comando `modelshot` disponível em novos terminais.

Se alguma etapa falhar, nada muda, e uma cópia que já estava instalada continua funcionando. Execute o mesmo comando de novo para [atualizar](page:setup-update).

Você pode ler o script antes de executá-lo: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> O SHA-256 mostra que o download está completo e não foi alterado desde a publicação. Ele não prova quem publicou o pacote. Os pacotes ainda não têm uma assinatura verificada de quem os publica.

## O que seu computador precisa ter

| Sistema | Requisitos |
| --- | --- |
| Linux | Um processador Intel ou AMD de 64 bits (x86-64), glibc 2.35 ou mais recente, como no Ubuntu 22.04, e X11 ou Wayland com OpenGL para a janela |
| macOS | Apple Silicon ou Intel. Os pacotes são compilados e testados no macOS 26 para Apple Silicon e no macOS 15 para Intel |
| Windows | Windows de 64 bits com Direct3D 12. O pacote é testado no Windows Server 2025 |

O programa ocupa cerca de 50 MB. O comando funciona sem uma tela, por exemplo em um servidor. O Docker só é necessário para [executar programas em Rust escritos por um modelo](#code-execution).

Para fazer perguntas a um modelo real, você também precisa de uma conta em um provedor ou de um servidor de modelos no seu computador. Veja [Provedor](#provider).

## Outras formas de instalar

- **Manualmente.** Baixe um pacote na [página de versões]({repo}/releases), compare a soma de verificação e extraia o pacote. A página de cada sistema explica como.
- **A partir do código-fonte.** Para outros processadores e sistemas mais antigos. Veja [Compilar a partir do código-fonte](page:setup-from-source).
- **Em um computador sem internet.** Baixe o pacote em outro computador e copie-o para o computador sem internet. Depois disso, o Modelshot só precisa da rede para fazer perguntas a um provedor na nuvem ou para abrir o marketplace.
