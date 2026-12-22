---
title: Instalar o Modelshot
description: Instale o aplicativo para desktop e a linha de comando do Modelshot no Linux, no macOS e no Windows.
---

O pacote contém o aplicativo para desktop e o comando `modelshot`, que usam os mesmos arquivos. A instalação não exige conta nem privilégios de administrador.

## Script de instalação

No Linux e no macOS, execute em um terminal:

```sh
curl -fsSL {site}/install.sh | sh
```

No Windows, execute no PowerShell:

```powershell
irm {site}/install.ps1 | iex
```

O aplicativo começa em inglês. Para [mudar o idioma](#language), abra **Settings**.

Para verificar a instalação, abra o **Modelshot** e selecione **Ferramentas → Executar exemplo offline**. Uma comparação simulada é aberta, sem chave de API nem conexão de rede. Para criar seus próprios snapshots, siga o [Início rápido](#quickstart).

Os arquivos instalados, as opções e a instalação manual estão descritos nas páginas do [Linux](page:setup-linux), do [macOS](page:setup-macos) e do [Windows](page:setup-windows).

## Etapas da instalação

1. O script localiza a versão mais recente no GitHub e baixa o pacote para o seu sistema.
2. Compara a soma SHA-256 do pacote com o valor publicado. Se forem diferentes, a instalação é interrompida.
3. Executa a nova versão uma vez para verificar se ela inicia.
4. Instala o aplicativo para o usuário atual, adiciona uma entrada ao menu e disponibiliza o comando `modelshot` em novos terminais. No macOS, o aplicativo fica em Aplicativos.

Se uma etapa falhar, a instalação existente não é alterada. Para [atualizar](page:setup-update), execute o mesmo comando de novo.

O código dos dois scripts é público: [install.sh]({site}/install.sh) e [install.ps1]({site}/install.ps1).

> A soma de verificação confirma que o download corresponde ao arquivo publicado. Ela não identifica quem o publicou. Os pacotes ainda não têm uma assinatura verificada.

## Requisitos do sistema

O Modelshot ocupa cerca de 50 MB em disco. A linha de comando também funciona em servidores sem ambiente gráfico.

| Sistema operacional | Requisitos |
| --- | --- |
| Linux | Processador Intel ou AMD de 64 bits (x86-64) e glibc 2.35 ou posterior. O aplicativo para desktop também requer X11 ou Wayland com OpenGL |
| macOS | Processador Apple Silicon ou Intel |
| Windows | Windows de 64 bits em um processador Intel ou AMD. O aplicativo para desktop também requer Direct3D 12 |

### Configurações testadas

Os pacotes são compilados e testados no Ubuntu 22.04, no macOS 26 (Apple Silicon), no macOS 15 (Intel) e no Windows Server 2025.

### Dependências opcionais

- **Docker**, para [executar código em Rust gerado por um modelo](#code-execution).
- **Uma chave de API ou um servidor de modelos local**, para testar um modelo real. Consulte [Provedor](#provider).

O exemplo offline não precisa de nenhum dos dois.

## Outros métodos de instalação

- **Instalação manual.** Baixe um pacote da [página de versões]({repo}/releases), verifique a soma e extraia o pacote. A página de cada sistema lista as etapas.
- **Compilação a partir do código-fonte.** Para outros processadores e sistemas mais antigos. Consulte [Compilar a partir do código-fonte](page:setup-from-source).
- **Instalação offline.** Baixe o pacote em outro computador e copie-o. Depois da instalação, só os provedores na nuvem e o marketplace precisam de conexão de rede.
