# Manual do Modelshot

Pressione F1 ou clique em um ponto de interrogação do aplicativo para consultar a ajuda do controle correspondente. Os atalhos são indicados com Ctrl. No macOS, use Command.

## Para começar

### Visão geral

O Modelshot executa um benchmark com um modelo de linguagem e salva as perguntas, as respostas e as pontuações em um snapshot. Repita o teste para verificar se a pontuação muda com o tempo.

As perguntas **Repetidas** são idênticas a cada novo teste. Para as **Novas**, o Modelshot usa outra amostra a cada execução. Benchmarks fixos só incluem perguntas repetidas.

Uma pontuação menor não prova que o modelo mudou. A amostragem, as configurações e as respostas ausentes também influenciam. Consulte [Como interpretar as diferenças de pontuação](#interpreting-score-changes).

Os snapshots ficam neste computador. As perguntas só são enviadas a outros computadores se você usar um modelo na nuvem ou um servidor local que as encaminha. Consulte [Dados enviados aos provedores](#data-sent-to-providers).

### Início rápido

Compare dois snapshots simulados. O exemplo funciona offline, sem conta nem chave de API.

1. Abra **Ferramentas** e selecione **Executar exemplo offline**.
2. Selecione **Ver 10 respostas que mudaram** para comparar cada resposta com a anterior.

O benchmark tem 25 perguntas sobre as mensagens de uma loja online. A pontuação cai de 91,7% para 73,4%: 8 respostas tiveram nota menor e 2, nota maior. Oito deixaram de atingir a nota máxima e uma passou a atingi-la. O resultado do teste exato é **Mudança detectada** (p = 0,039).

Para testar um modelo real, escolha um [provedor](#provider) e [revise as solicitações](#review-requests). As execuções na nuvem podem ser cobradas.

No terminal: `modelshot demo`.

### Tour guiado

O tour apresenta uma comparação simulada em oito etapas, sem enviar solicitações.

Inicie na página de boas-vindas, em **Ferramentas** ou na [página Configurações](#settings-page). Avance com as teclas de seta e saia com Esc. Ao final, o snapshot aberto, o formulário e a [referência](#earlier-check) são restaurados.

Os dois arquivos de exemplo são salvos em `examples`, na [pasta de dados](#data-folder), e não aparecem na lista de snapshots.

No terminal: `modelshot demo` cria o mesmo exemplo.

### Primeiros passos

A página Snapshots lista quatro tarefas. Faça o tour, crie um snapshot, repita o teste e crie um benchmark.

A lista desaparece quando você conclui as quatro tarefas ou quando você salva o sexto snapshot. Para ocultá-la antes, selecione **Ocultar**. Para exibi-la de novo, ative **Primeiros passos** na [página Configurações](#settings-page).

No terminal: `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### Visão geral da interface

A barra lateral dá acesso a todas as páginas e mostra os snapshots mais recentes. Um marcador indica a referência.

- **Agendamento** mostra **Ativo** enquanto um agendamento aguarda, e uma contagem como **3/12** durante uma execução.
- Em janelas estreitas, a [barra lateral](#sidebar) se reduz a ícones. Passe o mouse sobre um ícone para ver o nome.
- Durante uma execução iniciada por você, só o manual e o botão de recolher ficam disponíveis. As execuções agendadas não bloqueiam o aplicativo.
- Depois de salvar um arquivo, selecione **Mostrar na pasta** para abrir a pasta que o contém.

No terminal: `modelshot --help` lista os comandos. O aplicativo e o terminal usam os mesmos arquivos.

### Voltar e avançar

O histórico guarda os últimos 50 itens acessados na sessão, entre páginas, snapshots, abas e seções do manual. Formulários e filtros são restaurados.

Use as setas ao lado de Modelshot, Alt+Esquerda e Alt+Direita, ou os botões laterais do mouse. No macOS, as teclas são Command+Esquerda e Command+Direita. Em um campo de texto, elas movem o cursor.

Voltar nunca inicia uma execução nem restaura uma autorização. A navegação fica desativada durante uma execução iniciada por você e enquanto houver uma caixa de diálogo aberta.

### Pesquisa

Encontra páginas, configurações, snapshots, modelos, benchmarks, seções do manual e as respostas do snapshot aberto. Funciona offline.

Pressione Ctrl+K ou Ctrl+F, digite parte do nome e pressione Enter. Ao selecionar uma configuração, você a abre sem alterá-la. Ao selecionar uma ação, você a executa. A pesquisa nunca envia perguntas nem autoriza uma execução.

As respostas são pesquisadas só no snapshot aberto, a partir de duas letras e com até 50 resultados.

No terminal: `modelshot find SNAPSHOT WORDS` para respostas, `modelshot history --search WORDS` para snapshots, `modelshot manual WORDS` para a ajuda.

### Ajuda contextual

Abre o manual na seção do controle selecionado, sem acioná-lo.

- Passe o mouse sobre um ponto de interrogação para ver um resumo ou clique nele para abrir a seção.
- Mantenha Ctrl pressionada para destacar todos os controles que têm ajuda e clique em um deles.
- Pressione F1 para o controle em foco ou a página atual.

O manual abre ao lado da página, ou sobre ela em janelas com menos de cerca de 1.160 pontos de largura. Selecione **Ler o manual inteiro** para abri-lo em uma página própria ou **Salvar como PDF…** para exportá-lo.

No terminal: `modelshot manual WORDS`, ou `--help` depois de qualquer comando.

### Fechar o Modelshot

O Modelshot pede confirmação se fechar o aplicativo puder interromper uma execução ou um agendamento ou causar a perda de texto não salvo.

Durante uma execução, o Modelshot aguarda a solicitação em andamento e salva a resposta. **Fechar agora** fecha o aplicativo imediatamente. As respostas recebidas antes podem ser [recuperadas](#interrupted-damaged-and-duplicate-files) na próxima inicialização.

> Uma solicitação já enviada a um provedor na nuvem ainda pode ser concluída e cobrada.

Fechar encerra o [agendamento](#schedule) e apaga da memória as [chaves de API](#api-key) não salvas. O formulário de um snapshot só é mantido com [Salvar como padrão](#save-defaults).

No macOS, Command+Q e o encerramento da sessão fecham o aplicativo sem confirmação. Um benchmark não salvo é restaurado na próxima inicialização, mas revisões, avaliações e denúncias não são.

No terminal: pressione Ctrl+C uma vez para concluir a solicitação em andamento e salvar as respostas. Pressione duas vezes para sair imediatamente.

### Glossário

Termos com um significado específico no Modelshot.

| Termo | Significado |
| --- | --- |
| Snapshot | Uma execução salva: perguntas, respostas, configurações e notas |
| [Referência](#earlier-check) | O snapshot fixado com o qual os outros são comparados |
| [Novo teste](#check-again) | Uma nova execução com as perguntas repetidas de um snapshot salvo |
| [Repetidas](#replay-score) | Perguntas repetidas palavra por palavra em todos os testes |
| [Novas](#fresh-score) | Perguntas geradas ou escolhidas de novo a cada execução |
| Nota máxima | Todos os pontos de uma pergunta |
| [Cobertura](#graded-coverage) | Proporção das respostas previstas que têm nota |
| [Só formato](#format-only-answers) | Conteúdo certo no formato errado, contado como erro |
| [Teste exato, p](#interpreting-score-changes) | Probabilidade de observar uma diferença pelo menos tão grande quanto a registrada se ganhos e perdas fossem igualmente prováveis |
| [Tentativa](#attempts-per-task) | Uma resposta a uma pergunta |
| [Modelo juiz](#ai-judge) | Um modelo que avalia respostas em texto livre |
| [Recalcular notas](#regrade-offline) | Aplicar de novo as regras automáticas às respostas salvas |
| [Seed](#seed) | Número que determina as perguntas geradas |
| [Variante de uma pergunta](#question-versions) | Uma das versões de um mesmo problema |

## Snapshots salvos

### Página Snapshots

Lista os snapshots salvos com as pontuações das repetidas e das novas. A referência aparece primeiro, seguida dos mais recentes.

- Uma pontuação com uma etiqueta como **4/6 com nota** está incompleta e considera só as respostas com nota. Um traço indica que não há perguntas desse grupo.
- O marcador fixa uma [referência](#earlier-check). As outras linhas passam a oferecer **Comparar com a referência**.
- O ícone de pasta [abre um arquivo](#open-a-check-file) de outra pasta.

Para excluir um snapshot, exclua o arquivo dele. **Detalhes** mostra o caminho em **Arquivo**. O Modelshot não pode restaurar arquivos excluídos.

No terminal: `modelshot history` lista os snapshots e `modelshot inspect SNAPSHOT` mostra um.

### Abrir arquivo de snapshot

Abre um snapshot de qualquer pasta. O arquivo é verificado antes e nunca é modificado.

Pressione Ctrl+O, arraste o arquivo para a janela ou passe o caminho dele a `modelshot-desktop`. No Linux com Wayland, não é possível arrastar arquivos. O limite é de 64 MiB.

Arquivos abertos não entram na lista. Para incluir um, copie-o para `snapshots`, na [pasta de dados](#data-folder).

A verificação detecta mudanças no conteúdo e recalcula as notas automáticas. Ela não prova quem criou o arquivo nem que as respostas são de um modelo. Consulte [Um arquivo não abre](#a-file-does-not-open).

No terminal: `modelshot inspect FILE`.

### Histórico de pontuações

Mostra em um gráfico as pontuações das repetidas e das novas ao longo do tempo. São necessários pelo menos dois snapshots completos e comparáveis.

Em uma mesma série, o provedor, o modelo, as configurações, o benchmark, o número de tentativas e as regras de pontuação são os mesmos. Mudar o tempo limite ou o máximo de solicitações inicia outra série. Snapshots parciais, recuperados, revisados ou com notas recalculadas ficam de fora.

Os pontos seguem a ordem das execuções com espaçamento uniforme, sem refletir o tempo decorrido. Selecione um ponto para abrir o snapshot.

No terminal: `modelshot trend`, ou `modelshot trend SNAPSHOT` para outra série.

### Referência

Este snapshot serve de referência para as comparações e é a opção padrão nos novos agendamentos. Fixá-lo não altera o arquivo.

Selecione o marcador em **Snapshots** ou acima de um snapshot aberto. [Testar de novo](#check-again) um snapshot também o fixa. Um agendamento ativo mantém a referência com que começou.

- Uma referência parcial pode enviesar todas as comparações. Prefira uma completa.
- Um arquivo fora da pasta de dados só fica fixado até você fechar o Modelshot.
- Se o arquivo for movido, alterado ou excluído, deixa de haver referência.

No terminal: `modelshot baseline SNAPSHOT` fixa, `modelshot baseline` mostra e `modelshot baseline --clear` desafixa.

### Etiquetas Simulação e Parcial

As etiquetas ao lado do nome do modelo indicam a origem das respostas e se falta alguma nota.

| Etiqueta | Significado |
| --- | --- |
| **Simulação** | Respostas preparadas, não de um modelo real. Não pode ser comparado com execuções reais. |
| **Parcial** | Pelo menos uma resposta prevista está sem nota. A pontuação considera apenas as respostas com nota e pode ficar acima ou abaixo do valor real. |
| **Recuperado** | Salvo de uma execução interrompida, com todas as respostas com nota. |

Para encontrar o que falta, abra **Respostas** e selecione **Sem nota**. O Modelshot não pode repetir só essas perguntas. Corrija a causa e crie um novo snapshot.

No terminal: as etiquetas são `SIMULATED` e `PARTIAL`.

### Arquivos interrompidos, danificados e duplicados

A página Snapshots avisa sobre execuções não concluídas, arquivos que não passam na verificação e cópias do mesmo snapshot.

- **Uma execução foi interrompida**: as respostas recebidas estão em um arquivo `.pending`. Selecione **Recuperar offline** para salvá-las em um snapshot sem enviar nada. A primeira solicitação sem resposta pode ter sido cobrada.
- **Snapshot inválido**: o arquivo está danificado, foi editado, passa de 64 MiB ou vem de uma versão mais nova. Ele continua no disco, mas não na lista. [Abra o arquivo](#a-file-does-not-open) para ver o erro exato.
- **Arquivos duplicados contados uma só vez**: abra a linha para ver os caminhos.

Se a execução ainda estiver ativa em outra janela ou terminal, aguarde ou encerre-a por lá antes de recuperá-la.

No terminal: `modelshot history` lista esses arquivos e `modelshot recover FILE` recupera uma execução.

## Criar um snapshot

### Novo snapshot

Executa um benchmark com um modelo e salva o resultado. Por padrão, usa uma simulação offline e gratuita.

1. Escolha um [provedor](#provider) e um [modelo](#model-identifier).
2. Escolha um [benchmark](#question-set-size).
3. Ajuste as [configurações avançadas](#advanced-settings), se necessário.
4. Selecione **Revisar snapshot**, confira os [limites](#review-requests) e inicie. As simulações começam direto com **Criar snapshot**.

No primeiro teste de um modelo na nuvem, defina [Máx. de solicitações](#max-requests) como 2. A execução envia no máximo duas solicitações, que podem ser cobradas, e o snapshot fica **Parcial**.

Para comparar com um resultado anterior, use [Testar de novo](#check-again). Se você criar um novo snapshot, as perguntas mudam.

No terminal: `modelshot snapshot`.

### Provedor

O serviço ou programa que executa o modelo. Ele determina para onde as perguntas são enviadas e quem pode cobrar por elas.

| Provedor | Onde é executado | Requisitos |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | Nuvem | [Chave de API](#api-key) |
| **OpenRouter** | Nuvem, em servidores de outros provedores | [Chave de API](#api-key) |
| **Ollama** | Este computador | Servidor em execução e um modelo instalado |
| **Servidor local** | Este computador | Servidor com API compatível com a OpenAI que aceite solicitações sem chave |
| **Simulação** | Este computador | Nenhum. As respostas são [preparadas](#simulated-responses). |
| **Importação de respostas** | Qualquer lugar | [Respostas coletadas por você](#manual-import) |

Se você trocar de provedor, o Modelshot revoga a autorização e mantém o benchmark e as configurações das solicitações. Só o OpenRouter informa o custo de cada solicitação.

O OpenRouter foi testado com modelos reais. As conexões diretas com Anthropic, OpenAI e Google Gemini foram testadas apenas com respostas preparadas.

No terminal: `modelshot snapshot --provider NAME`, com `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` ou `mock`.

### Chave de API

Autentica as solicitações a um provedor na nuvem. O Modelshot envia a chave só para esse provedor e nunca a grava nos próprios arquivos.

Para definir uma chave, selecione **Obter chave**, crie uma no site do provedor e cole-a no campo. A assinatura de um chat pode não incluir acesso à API. A chave fica na memória até você selecionar **Remover chave** ou fechar o Modelshot, a menos que você a [salve](#remember-a-key).

A chave também pode vir de uma variável de ambiente: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` ou `OPENROUTER_API_KEY`. A chave do campo tem prioridade. Arquivos `.env` não são lidos.

**Chave pronta** significa que há uma chave. **Chave aceita** significa que o provedor devolveu a lista de modelos com ela.

> Não digite uma chave em nenhum outro campo. Nomes de modelos e prompts do sistema são salvos no snapshot, e o Modelshot não reconhece todas as chaves.

No terminal: `modelshot snapshot --key-from ask` pede a chave. Sem essa opção, a variável de ambiente é usada primeiro e depois a chave salva.

### Salvar uma chave

Guarda a chave no cofre de senhas do sistema operacional. Sem isso, ela é descartada ao fechar o Modelshot.

| Sistema | Cofre |
| --- | --- |
| Windows | Gerenciador de Credenciais do Windows |
| Linux | GNOME Keyring, protegido com senha |
| macOS | Não compatível. Use uma variável de ambiente. |

Selecione **Salvar esta chave com segurança no …** abaixo da chave. No aplicativo, uma chave salva tem prioridade sobre uma variável de ambiente. Desmarque a caixa para excluir a cópia salva.

> Programas executados na sua conta podem ter acesso ao cofre. Não salve chaves em uma conta compartilhada.

No Linux, o Modelshot verifica se o arquivo do cofre está criptografado antes de salvar. Se o cofre estiver bloqueado, selecione **Desbloquear**. Se não tiver senha ou não estiver disponível, a chave vale só para esta sessão.

No terminal: `modelshot key save PROVIDER`, `modelshot key list` e `modelshot key forget PROVIDER`.

### Identificador do modelo

O nome exato do modelo na API do provedor. Pode ser diferente do nome exibido em um aplicativo de chat.

- **OpenRouter** usa `VENDOR/MODEL`.
- **Google Gemini** usa o nome sem `models/`.
- **Ollama** e **Servidor local** usam o nome do modelo instalado.

Selecione **Carregar modelos** para escolher um modelo na [lista](#model-list). Se o nome não estiver na lista, o Modelshot o envia como foi digitado. Um nome incorreto gera o aviso **Erro do provedor**.

Um apelido pode apontar depois para um modelo mais novo. O snapshot também registra o modelo e a versão informados pelo provedor.

Tamanho: de 1 a 256 bytes.

No terminal: `modelshot snapshot --provider ollama --model llama3.2`.

### Lista de modelos

Solicita ao provedor a lista de modelos. Se o provedor estiver na nuvem, envia a chave de API. Não envia perguntas do benchmark.

Selecione **Carregar modelos**, digite para filtrar e pressione Enter. A lista fica na memória até a chave ou o endereço mudar.

- **Obsoleto** e **Desativação** indicam modelos que podem deixar de responder. Passe o mouse para ver a data.
- **Outros usos (imagens, áudio, lotes)** reúne modelos que podem ser inadequados para o benchmark.
- Uma chave pode ter acesso a um modelo sem ter acesso à lista. Nesse caso, digite o identificador.

Essa solicitação não conta para [Máx. de solicitações](#max-requests). Os provedores não informam se ela é gratuita.

No terminal: `modelshot models --provider PROVIDER`, com `--allow-remote` para um provedor na nuvem.

### Modelos salvos

Para cada modelo, o Modelshot salva o provedor, o identificador e o endereço do servidor. As chaves de API ficam de fora.

Selecione **Salvar este modelo** abaixo do identificador e **Escolha um modelo salvo** acima dos provedores. **Gerenciar…** abre a lista para renomear ou excluir itens. Os snapshots existentes não mudam.

A lista comporta até 200 modelos e fica em `saved.json`, na [pasta de dados](#data-folder), como texto sem criptografia.

No terminal: `modelshot saved model list` e `modelshot snapshot --saved-model NAME`.

### Respostas simuladas

Respostas preparadas que mostram como a pontuação funciona sem usar um modelo.

| Opção | Resultado | Nome no terminal |
| --- | --- | --- |
| **Todas corretas** | Todas as respostas recebem a nota máxima | `mock:perfect` |
| **Algumas incorretas** | Duas de cada seis respostas estão erradas | `mock:regressed` |
| **Algumas ausentes** | Duas de cada seis respostas estão ausentes, e o snapshot fica **Parcial** | `mock:flaky` |

Ao testar de novo o exemplo offline, também aparece **Modelo de exemplo**, que repete as respostas preparadas do exemplo.

No terminal: `modelshot snapshot --model mock:regressed`.

### Tamanho do benchmark

Com mais perguntas, é possível detectar variações menores. O teste leva mais tempo e pode custar mais.

| Tamanho | Repetidas e novas | Entrada aproximada |
| --- | --- | --- |
| **Rápido** | 6 e 6 | 14.000 tokens |
| **Normal** | 25 e 25 | 95.000 tokens |
| **Aprofundado** | 50 e 50 | 240.000 tokens |

Use **Rápido** para testar a conexão. Com as seis perguntas de cada conjunto padrão, nenhuma das pontuações tem intervalo de 95%. O teste exato só atinge o limiar se as seis respostas às perguntas repetidas passarem a receber a nota máxima ou se todas deixarem de recebê-la.

As perguntas abrangem programação, matemática, raciocínio, cumprimento de instruções e contexto, e são geradas neste computador a partir de uma [seed](#seed).

Selecione **Seu próprio** para usar um benchmark da [sua biblioteca](#your-library) ou de um arquivo. Um novo teste mantém o tamanho da execução original.

No terminal: `modelshot snapshot --preset standard`, ou `--pack NAME` para um benchmark próprio.

### Configurações avançadas

Limites das solicitações, parâmetros de geração e opções das perguntas. A lista depende do provedor e do benchmark.

[Perguntas extras](#extra-tasks) e [Dificuldade](#difficulty) valem para os benchmarks incluídos no aplicativo. [Esforço de raciocínio](#reasoning-effort) vale para todas as conexões, exceto Google Gemini. Novos testes e agendamentos mantêm as perguntas e, por isso, só mostram as configurações das solicitações.

Um contorno vermelho indica um valor inválido. Use ponto ou vírgula como separador decimal.

No terminal: `modelshot snapshot --help` lista todas as configurações.

### Perguntas extras

Acrescenta a um benchmark incluído no aplicativo uma pergunta repetida e uma nova de outro tipo.

| Pergunta | O modelo precisa | Avaliação |
| --- | --- | --- |
| **Texto avaliado por critérios** | Explicar uma norma em texto livre | [Uma pessoa ou um modelo juiz](#review-an-answer) |
| **Programa em Rust** | Escrever um programa em Rust | Testes em um [contêiner](#code-execution) |
| **Reparo em vários arquivos** | Corrigir dois erros em três arquivos | Regra automática, sem executar código |

Uma resposta sem nota faz com que o snapshot seja marcado como **Parcial**. Cada pergunta extra forma um grupo de uma única pergunta. Se esse grupo entrar na [comparação das perguntas novas](#fresh-score), não haverá intervalo.

No terminal: acrescente `--writing`, `--code` ou `--repository` a `modelshot snapshot`.

### Dificuldade

Os níveis mais altos usam listas maiores, mais regras e documentos mais longos.

**Mista** combina os três níveis. Se a pontuação ficar perto de 0% ou 100%, escolha outro nível para facilitar a detecção de variações. Uma única pergunta de nível 3 pode ter 32.000 tokens de entrada. Com o nível 3, **Rápido** tem cerca de 64.000 em vez de 14.000.

Padrão: **Mista**. Valores: **Mista**, 1, 2 ou 3. Só é possível comparar snapshots com a mesma dificuldade.

No terminal: `modelshot snapshot --difficulty 2`.

### Tentativas por pergunta

Faz cada pergunta várias vezes, em solicitações separadas. A pontuação da pergunta é a média das tentativas com nota.

As tentativas mostram quanto as respostas variam com configurações idênticas. Elas multiplicam as solicitações: com 3 tentativas, **Rápido** envia 36 em vez de 12. O teste exato só está disponível com uma tentativa.

Padrão: 1. Intervalo: de 1 a 10.

No terminal: `modelshot snapshot --repeats 3`.

### Seed

Determina as perguntas geradas. A seed não é enviada ao modelo nem torna as respostas reproduzíveis.

Deixe o campo vazio para gerar a seed com base no horário do sistema. A mesma seed gera as mesmas perguntas se o tamanho, a dificuldade, as perguntas extras e o gerador do Modelshot forem os mesmos.

Em um novo teste, **Seed das novas** só afeta as perguntas novas. Se a seed gerar perguntas já usadas, o Modelshot usa outra seed e registra as duas.

Padrão: **Automática**. Intervalo: números inteiros de 0 a 18446744073709551615.

No terminal: `modelshot snapshot --seed 42`.

### Perfis de configurações

Salve as configurações das solicitações em um perfil para reutilizá-las com outros modelos.

Um perfil contém [Limite de tokens de saída](#output-token-cap), [Máx. de solicitações](#max-requests), [Reenvios](#retries), [Tempo limite](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Esforço de raciocínio](#reasoning-effort) e, opcionalmente, o [prompt do sistema](#system-prompt). Ele não contém o modelo, o benchmark, o valor de interrupção em USD nem chaves de API.

Selecione **Salvar como perfil…** para guardar as configurações atuais. Quando você aplica um perfil, o Modelshot revoga a autorização e restaura os valores padrão das configurações omitidas, exceto o prompt do sistema.

> Se um perfil incluir instruções para o modelo, elas são enviadas em cada solicitação e salvas em cada snapshot.

O aplicativo e o terminal compartilham até 200 perfis em `saved.json`.

No terminal: `modelshot saved profile list` e `modelshot snapshot --saved-profile NAME`.

### Endereço do servidor

O endereço do Ollama ou do seu servidor local. Ele precisa estar neste computador.

Só `http` é aceito. Padrões: `http://127.0.0.1:11434` para o Ollama e `http://127.0.0.1:8080` para o servidor local. Indique outra porta como em `http://127.0.0.1:1234`, sem um caminho como `/v1`. `localhost` e `[::1]` também funcionam.

Selecione **Carregar modelos** para testar a conexão.

No terminal: `modelshot snapshot --endpoint URL`.

### Limite de tokens de saída

O tamanho máximo de uma resposta, em tokens. Uma resposta que atinge o limite é truncada e fica sem nota.

Alguns provedores contam o raciocínio oculto como saída. Com um limite baixo, as respostas de um modelo que raciocina podem vir truncadas ou vazias. Um limite maior pode aumentar o custo de cada solicitação. Com o Ollama, também exige mais memória, porque a resposta inteira precisa caber no contexto.

Padrão: 4.096. Intervalo: de 1 a 32.768.

No terminal: `modelshot snapshot --max-output-tokens 8192`.

### Reenvios

Repete uma solicitação após falha de conexão, tempo esgotado, limite do provedor ou erro do servidor. Uma resposta errada nunca gera um reenvio.

> Cada reenvio pode ser cobrado e conta para [Máx. de solicitações](#max-requests).

O Modelshot aguarda 0,5, 1 e 2 segundos, ou mais se o provedor pedir. Se ele pedir mais de 30 segundos ou mais que o [tempo limite](#timeout), a execução é encerrada. [Parar após gasto informado (USD)](#stop-after-reported-usd) desativa os reenvios.

Padrão: 0. Intervalo: de 0 a 3.

No terminal: `modelshot snapshot --retries 2`.

### Tempo limite

A espera máxima por uma resposta, em segundos. Uma solicitação que passa desse tempo fica sem resposta e sem nota.

Aumente para modelos de raciocínio lentos ou para um modelo local que precise ser carregado. O provedor ainda pode concluir e cobrar uma solicitação mesmo depois que o tempo limite se esgota no Modelshot.

Padrão: 90. Intervalo: de 1 a 900.

No terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controla quanto as respostas variam. Valores baixos reduzem a variação, mas 0 não garante respostas idênticas.

Deixe o campo vazio para usar o padrão do provedor. Alguns modelos rejeitam essa configuração. Mantenha o mesmo valor entre snapshots, porque ele pode mudar a pontuação.

Padrão: não enviada. Intervalo: de 0 a 2, ou de 0 a 1 na Anthropic.

No terminal: `modelshot snapshot --temperature 0`.

### Top p

O modelo considera os tokens em ordem decrescente de probabilidade até que a soma atinja ou ultrapasse o limite. Só esses tokens entram na amostragem.

Deixe o campo vazio para usar o padrão do provedor. Alguns modelos rejeitam essa configuração ou a combinação dela com a [temperatura](#temperature).

Padrão: não enviado. Intervalo: de 0 a 1.

No terminal: `modelshot snapshot --top-p 0.9`.

### Esforço de raciocínio

Define o esforço de raciocínio do modelo antes da resposta. Níveis mais altos demoram mais e podem aumentar o número de tokens cobrados.

**none** pede uma resposta sem raciocínio. Ela é mais rápida e barata, e a pontuação costuma deixar mais margem para mostrar uma mudança. Uma execução sem raciocínio não pode mostrar uma mudança que afete só o raciocínio.

OpenAI, OpenRouter e o servidor local aceitam todos os níveis. Ollama e Anthropic aceitam só **none**, e o Google Gemini não aceita nenhum. Um modelo pode rejeitar um nível ou ignorá-lo sem avisar. Se as respostas vierem truncadas, aumente o [limite de tokens de saída](#output-token-cap).

Padrão: não enviado. Valores: **none**, **minimal**, **low**, **medium**, **high** e **xhigh**.

No terminal: `modelshot snapshot --reasoning-effort none`.

### Prompt do sistema

Define as instruções enviadas antes de cada pergunta. Use as da sua aplicação para testar o modelo nas mesmas condições.

As instruções podem mudar a pontuação. Um prompt como “sempre explique sua resposta” entra em conflito com perguntas que pedem só um número. O prompt também acrescenta tokens de entrada a cada solicitação.

> O prompt é salvo por inteiro no snapshot. Não inclua chaves nem dados privados.

Ao trocar de provedor, essa configuração só é enviada depois que você seleciona **Enviar aqui também**.

Padrão: vazio. Limite: 16 KiB.

No terminal: `modelshot snapshot --system TEXT` ou `--system-file FILE`.

### Salvar como padrão

Guarda as escolhas atuais como padrão dos novos snapshots, no aplicativo e no terminal.

São salvos: provedor, modelo, endereço do servidor, tamanho do benchmark, perguntas extras, tentativas e limite de tokens de saída.

Essa opção não salva chaves de API, autorizações nem as demais configurações. Para reutilizar outras configurações das solicitações, use um [perfil](#settings-profiles).

No terminal: `modelshot config --provider PROVIDER --model MODEL` salva os padrões e `modelshot config` os mostra.

### Perguntas de uma execução

Cada solicitação contém uma só pergunta, sem as respostas anteriores. As repetidas são enviadas primeiro, e depois as novas.

| Habilidade | Tarefa |
| --- | --- |
| **Iteradores em Rust** | Indicar a saída de um programa |
| **Raciocínio com inteiros** | Calcular um número |
| **Precedência** | Ordenar letras a partir de pistas |
| **Restrições em JSON** | Devolver em JSON uma lista filtrada e ordenada |
| **Busca em duas etapas** | Encontrar um valor passando por duas tabelas |
| **Norma fictícia** | Aplicar regras inventadas a um caso |

**Revisar perguntas** mostra os prompts exatos antes da execução. As respostas esperadas ficam ocultas. Um agendamento só pode mostrar as repetidas, porque as novas são escolhidas a cada execução.

No terminal: `modelshot snapshot --dry-run --show-questions`.

### Dados enviados aos provedores

Mostra para onde vão as perguntas. Provedores na nuvem só as recebem depois que você autoriza uma execução.

| Destino | O que acontece |
| --- | --- |
| **Fica neste computador** | Simulação. Nada é enviado. |
| **Você coleta as respostas** | Importação de respostas. O Modelshot não envia nada. |
| **Vai para um servidor neste computador** | Ollama ou servidor local. O servidor pode encaminhar as perguntas a um serviço na nuvem sem que o Modelshot detecte o encaminhamento. |
| **Vai para o provedor Anthropic** ou outro provedor | Conexão criptografada com o provedor. O OpenRouter repassa as perguntas a outro servidor. |

Uma solicitação contém o identificador do modelo, uma pergunta, o prompt do sistema e os parâmetros de geração. As respostas esperadas, as regras da nota e as seeds nunca são enviadas ao modelo testado. O [modelo juiz](#ai-judge), por sua vez, recebe a resposta esperada e os critérios.

Nenhum servidor do Modelshot recebe perguntas, respostas ou chaves de uma execução. Para outras conexões, consulte [Informações privadas](#private-information).

No terminal: a linha que começa com `Goes to` em `modelshot snapshot --dry-run`.

### Execução de código

Para atribuir notas, o Modelshot executa cada programa em Rust escrito pelo modelo em um contêiner do Docker sem acesso à rede nem aos seus arquivos.

> Os contêineres compartilham o kernel do sistema e não garantem isolamento completo. Deixe esta opção desativada se não aceitar esse risco.

Requer o Docker neste computador, com contêineres Linux. O Modelshot não baixa a imagem. No Linux ou no macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

No Windows, escreva o digest logo depois de `sha256:`.

Selecione **Executar programas em Rust só com limites do Docker verificados** antes de cada execução. A permissão nunca é salva. Sem ela, os programas são salvos sem nota e não podem ser executados depois.

Limites: 1 processador, 768 MiB de memória, 15 segundos para compilar e 3 segundos para executar. Erros do programa valem zero. Tempo esgotado ou falha do Docker deixam a resposta sem nota.

No terminal: `modelshot sandbox` verifica o Docker e `modelshot snapshot --execute-code` permite o uso em uma execução.

### Importação de respostas

Dá nota a respostas que você coleta em outro lugar, por exemplo em um aplicativo de chat.

1. Escolha **Importação de respostas** e um benchmark, e selecione **Preparar folha de respostas…**.
2. Envie cada `prompt` da folha em uma conversa nova.
3. Substitua `null` em `answer` pela resposta, como string JSON: `\n` para quebra de linha, `\"` para aspas e `\\` para barra invertida.
4. Digite um **Nome do modelo**, selecione **Importar respostas…** e escolha a folha.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Mantenha o arquivo `.private.json` na mesma pasta da folha. Ele contém as respostas esperadas, portanto não o envie ao modelo.

Se você mantiver o valor `null`, a resposta fica marcada como **Ausente** e sem nota. Uma string vazia conta como errada. Não altere outros campos nem a ordem. O limite é de 32 KiB por resposta.

Respostas importadas não podem ser agendadas. [Testar de novo](#check-again) prepara uma folha nova.

No terminal: `modelshot prepare --out FILE` e `modelshot import FILE --model NAME`.

## Revisar e executar

### Revisar solicitações

Antes de enviar as perguntas, confira o número máximo de solicitações e de tokens de saída por execução e a estimativa de tokens de entrada.

- **Solicitações**: perguntas × tentativas × (1 + reenvios), até o valor de [Máx. de solicitações](#max-requests).
- **Tokens de saída**: solicitações × [limite de tokens de saída](#output-token-cap).
- **Tokens de entrada**: estimativa do plano completo com todos os reenvios. Limitar as solicitações não a reduz.

No agendamento, o total de solicitações abrange todas as execuções, mas a contagem de tokens corresponde a uma só. Aplique separadamente as tarifas de entrada e saída do provedor. Multiplique o custo estimado por execução pelo número de execuções.

**Detalhes da solicitação e perguntas** mostra as configurações que serão enviadas e os prompts completos. **Não definidas** indica as configurações deixadas a cargo do provedor, cujos padrões podem mudar.

No terminal: acrescente `--dry-run` a `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. Com `--show-questions`, os prompts também aparecem.

### Máx. de solicitações

O número máximo de solicitações de uma execução, incluindo os reenvios. Não limita o custo.

As perguntas além do máximo ficam como **Limite da execução**, e o snapshot, como **Parcial**. As repetidas são enviadas primeiro, e por isso um limite baixo pode excluir todas as novas. Em um agendamento, o limite vale para cada execução.

Novos testes e agendamentos mantêm o limite. Remova-o depois de um teste inicial.

Padrão: vazio, o plano completo. Intervalo: números inteiros a partir de 1.

No terminal: `modelshot snapshot --max-requests 20`.

### Parar após gasto informado (USD)

Encerra a execução quando as cobranças informadas pelo OpenRouter atingem este valor. A última solicitação pode ultrapassá-lo.

> Este não é um limite garantido. Defina um limite de gasto na sua conta do provedor.

O Modelshot encerra a execução se o OpenRouter não informar o valor ou indicar cobrança separada em uma conta vinculada. Uma solicitação pode ser cobrada mesmo se falhar. Definir esse valor desativa os [reenvios](#retries).

O valor se aplica a todo o agendamento. Ao repetir um teste, o Modelshot usa o valor da execução original. Se ela foi agendada, usa o saldo disponível no início daquela execução.

Padrão: vazio, sem parada. Intervalo: mais de 0, com até 18 casas decimais.

No terminal: `modelshot snapshot --stop-at 0.50`.

### Autorizar uma execução

Autoriza o envio das perguntas a um provedor na nuvem e a cobrança pela execução. A permissão nunca é salva.

Informe uma [chave de API](#api-key) e marque a caixa. Em um agendamento, uma autorização vale para todas as execuções. Se você mudar um limite ou a chave ou sair da página, o Modelshot revoga a autorização.

> O Modelshot não pode garantir quanto uma execução vai custar. Defina um limite de gasto na sua conta do provedor antes de começar.

Só o OpenRouter informa o custo de cada solicitação, e a informação pode estar incompleta. Nos outros provedores, consulte sua conta.

Servidores locais e simulações não precisam de autorização.

No terminal: `--allow-remote` autoriza um `modelshot snapshot`, ou o agendamento inteiro em `modelshot watch`.

### Andamento da execução

As solicitações são enviadas uma a uma. Você pode encerrar uma execução e manter as respostas recebidas.

**Parar após esta solicitação** aguarda a solicitação em andamento, que pode ser cobrada, e marca as demais como **Cancelada**.

Uma execução é encerrada automaticamente quando:

- três solicitações seguidas falham da mesma forma, incluindo os reenvios
- o provedor rejeita a chave, ou uma resposta contém a chave
- o provedor pede uma espera maior que a permitida em [Reenvios](#retries)
- atinge [Máx. de solicitações](#max-requests) ou [Parar após gasto informado (USD)](#stop-after-reported-usd)

Cada resposta de um modelo real é gravada no disco assim que chega, e uma execução interrompida pode ser [recuperada](#interrupted-damaged-and-duplicate-files).

No terminal: Ctrl+C encerra a execução depois da solicitação em andamento.

## Repetir e agendar

### Testar de novo

Executa de novo o benchmark de um snapshot e compara os dois resultados. As perguntas repetidas são idênticas, e as novas mudam.

1. Abra o snapshot e selecione **Testar de novo**.
2. Para comparar modelos, selecione **Trocar modelo**. Caso contrário, mantenha o modelo e as configurações.
3. Confira os limites herdados e inicie a execução. Execuções na nuvem precisam de uma nova autorização.

O snapshot original passa a ser a [referência](#earlier-check). Para permitir a comparação, o Modelshot mantém o benchmark, a dificuldade, as perguntas extras e o número de tentativas.

Uma execução real não pode ser comparada com uma simulação.

No terminal: `modelshot recheck SNAPSHOT`.

### Agendamento

Repete um snapshot em intervalos fixos enquanto o Modelshot está aberto. Cada execução salva um snapshot.

1. Em **Snapshot a repetir**, escolha a referência.
2. Defina o [intervalo](#interval), o [número de execuções](#number-of-checks) e a [primeira execução](#first-check).
3. Selecione **Revisar agendamento**, confira os limites e selecione **Iniciar agendamento**.

Uma autorização vale para todas as execuções. A chave fica na memória até o fim do agendamento.

> O agendamento termina quando você fecha o Modelshot. O aplicativo não pode impedir a suspensão do computador nem reativá-lo.

Respostas simuladas e reais não podem ser misturadas. Para agendar um modelo real a partir de uma referência simulada, selecione antes **Criar esse snapshot**. Respostas importadas não podem ser agendadas.

No terminal: `modelshot watch SNAPSHOT --every 6h`.

### Intervalo

O tempo entre o início de duas execuções. As execuções nunca se sobrepõem.

Escolha um valor predefinido ou digite um número inteiro com a unidade: `s`, `m`, `h`, `d` ou `w` (semanas), por exemplo `90m`. Se a execução anterior ainda estiver em andamento no horário previsto, o Modelshot pula a próxima. Quando o computador sai da suspensão, o Modelshot inicia apenas uma das execuções em atraso.

Padrão: `24h`. Intervalo: de 1 segundo a 365 dias.

No terminal: `modelshot watch SNAPSHOT --every 6h`.

### Número de execuções

Total de execuções agendadas, incluindo a primeira se ela começar imediatamente.

Sete execuções de **Rápido** enviam até 84 solicitações sem reenvios. A página de revisão mostra o total.

Padrão: 7. Intervalo: de 1 a 100.000.

No terminal: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primeira execução

Inicia a primeira execução imediatamente, em vez de aguardar um intervalo.

Os horários das próximas execuções são calculados a partir do início do agendamento.

Padrão: desativado.

No terminal: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Agendamento ativo

Mostra o andamento do agendamento e o horário da próxima execução. O restante do aplicativo continua disponível.

Cada execução repete a referência e é comparada com ela, não com a execução anterior. Assim, uma queda lenta se acumula.

Uma execução agendada aguarda a que você iniciou. Só pode haver um agendamento ativo. **Parar agendamento** conclui a solicitação em andamento e salva a resposta.

O agendamento termina se uma execução não receber nenhuma resposta completa ou se alguma resposta tiver o status **Não enviada** ou **Descartada**. Também termina se o gasto informado atingir o [valor definido em USD](#stop-after-reported-usd) ou se não for possível verificar o gasto. Atingir [Máx. de solicitações](#max-requests) por si só não encerra o agendamento.

No terminal: `modelshot watch` mostra o próximo início. Ctrl+C o encerra.

## Resultados

### Página de resultados

Mostra um snapshot ou a comparação de dois. O cabeçalho informa o modelo, o provedor e o horário em UTC.

- **Visão geral** (tecla 1): pontuações, mapa de respostas e ressalvas.
- **Respostas** (tecla 2): cada pergunta com a resposta e a nota.
- **Detalhes** ou **Análise** (tecla 3): configurações e pontuações por grupo.

Alterne entre **Este snapshot** e **Comparar** no alto da página. O marcador fixa o snapshot aberto como [referência](#earlier-check). **Compartilhar** cria uma [imagem](#share-an-image) e **Exportar relatório**, um [arquivo](#export-a-report).

No terminal: `modelshot inspect SNAPSHOT` ou `modelshot compare BASELINE LATEST`.

### Comparar dois snapshots

Compara um snapshot com um anterior do mesmo benchmark. O modelo e as configurações das solicitações podem ser diferentes.

Selecione **Comparar** e escolha os snapshots em **Referência** e **Este snapshot**. A referência escolhida aqui fica fixada. O horário dos dois aparece abaixo do nome do modelo. Ao fim de um [novo teste](#check-again), a comparação é exibida automaticamente.

Se os dois não puderem ser comparados, uma tabela marca com **Diferente** o que não coincide:

| Linha | O que precisa coincidir |
| --- | --- |
| **Respostas** | Todas simuladas ou todas reais |
| **Benchmark** | Benchmark e versão, tamanho, dificuldade e perguntas extras |
| **Seed das repetidas** | A seed das perguntas repetidas |
| **Tentativas** | O número de tentativas por pergunta |
| **Regras da nota** | A versão das regras da nota |

Para obter um par válido, abra o snapshot anterior e selecione **Testar de novo**.

Snapshots no primeiro formato de arquivo só podem ser comparados entre si, com **Exportar relatório**, e não podem ser testados de novo.

No terminal: `modelshot compare baseline latest`.

### Pontuação das perguntas repetidas

A pontuação média das perguntas idênticas em todos os testes. É a que deve ser acompanhada ao longo do tempo.

Para cada tentativa com nota, o Modelshot divide os pontos obtidos pelo máximo possível. A pontuação da pergunta é a média dessas proporções. Todas as perguntas com nota têm o mesmo peso. As que estão sem nota ficam de fora, portanto leia a pontuação junto com a [cobertura](#graded-coverage).

Uma comparação só usa tentativas avaliadas pelo mesmo método nas duas execuções. **Todas as respostas com nota:** mostra a pontuação de cada execução isolada, se for diferente.

A diferença é expressa em pontos percentuais (**pp**). Se uma de seis perguntas de mesmo peso passar da nota máxima para zero e as outras notas não mudarem, a pontuação cai 16,7 pp.

No terminal: `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST`.

### Pontuação das perguntas novas

Mede o desempenho em outra amostra. A cada novo teste, o Modelshot exclui da seleção de perguntas novas os enunciados do snapshot de origem. Outras execuções podem ter enunciados em comum.

O Modelshot calcula a média das tentativas com nota de cada pergunta e agrupa as perguntas por categoria, habilidade e dificuldade. Só entram na comparação os grupos com notas nas duas execuções, todas atribuídas pelo mesmo método. O peso da média de cada grupo é o número de perguntas previstas para o grupo.

Não há teste exato para as perguntas novas. O Modelshot faz a reamostragem das perguntas de forma independente em cada grupo e em cada execução.

O intervalo de 95% exige pelo menos 12 perguntas com nota por execução no conjunto dos grupos incluídos, com no mínimo duas por grupo. É preciso haver variação suficiente dentro dos grupos. Não há intervalo para cópias com notas recalculadas nem quando o enunciado de uma pergunta nova da última execução já constava no snapshot de referência.

Com todas as perguntas avaliadas e sem perguntas extras, **Aprofundado** tem o tamanho de amostra necessário. Em **Normal**, é preciso fixar a [dificuldade](#difficulty).

No terminal: `modelshot compare BASELINE LATEST --fresh` inclui as respostas às perguntas novas da última execução.

### Cobertura das notas

A proporção das respostas previstas que têm nota. Respostas sem nota não contam como erradas.

Se aparecer **4/6 com nota**, uma pontuação de 100,0% se refere a apenas quatro respostas. O resultado das outras duas é desconhecido. Em geral, a cobertura parcial pode levar a uma pontuação superestimada ou subestimada.

As causas mais comuns são [solicitações que falharam](#response-statuses), respostas em texto livre que aguardam uma [revisão](#review-an-answer) e programas que [não foram executados](#code-execution).

No terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Erros só de formato

Conta as respostas com conteúdo correto em um formato diferente do exigido. Para o cálculo da pontuação, elas contam como erros.

Em **Texto exato** e **Campos JSON**, o Modelshot extrai a resposta final de um trecho em negrito, de um bloco de código ou da última linha, por exemplo. Só depois da extração o Modelshot consulta a resposta esperada e compara as duas.

- **Só formato**: a resposta extraída coincide com a esperada.
- **Pouco clara**: não foi possível extrair uma única resposta final, como em “42 ou 43”.

Se a contagem aumentar entre duas execuções, examine essas respostas antes de interpretar a queda como perda de capacidade. Uma comparação informa quantas perguntas tiveram pontuação menor só pelo formato e quantas respostas têm o conteúdo certo em qualquer formato. A pontuação não muda.

No terminal: `modelshot inspect SNAPSHOT` mostra as contagens e `--skills` as detalha por habilidade.

### Como interpretar as diferenças de pontuação

Nas perguntas repetidas, o teste exato compara quantas respostas passaram a receber a nota máxima e quantas deixaram de recebê-la. O intervalo exploratório de 95% estima a variação da pontuação média e inclui as notas parciais.

**Teste exato.** O teste de McNemar só considera os pares em que apenas uma resposta recebeu a nota máxima. Uma queda de 100% para 75% conta como uma perda. Uma queda de 75% para 50% não conta.

Para um número fixo desses pares, o valor p é a probabilidade de uma distribuição de ganhos e perdas tão desigual quanto a observada ou mais, em qualquer direção, supondo pares independentes e ganhos e perdas igualmente prováveis.

| Resultado | Significado |
| --- | --- |
| **Mudança detectada** | p é menor ou igual ao **Limiar de 5%**. A diferença é maior do que uma variação aleatória costuma explicar. |
| **Sem mudança clara** | O valor p é maior que 0,05. A diferença pode ser uma variação aleatória. Isso não prova que nada mudou, porque um benchmark pequeno pode deixar de detectar uma diferença real. |
| **Nada a testar** | Nenhuma resposta passou a receber ou deixou de receber a nota máxima. As notas parciais podem ter mudado. |
| **Sem teste exato** | Várias tentativas por pergunta, nenhuma resposta comparável ou uma cópia da mesma execução com notas recalculadas. |

Sem ganhos, cinco perdas resultam em p = 0,0625 e seis em p = 0,03125. Inverter os ganhos e as perdas não altera o valor p.

**Intervalo exploratório de 95%.** O Modelshot calcula a diferença de pontuação por pergunta. Com esses valores, gera 4.000 amostras bootstrap com reposição e calcula a média de cada uma. Se o intervalo incluir zero, a direção da mudança é incerta. Não há intervalo para cópias com notas recalculadas, com menos de 12 perguntas comparáveis ou quando as diferenças por pergunta variam muito pouco.

- p não é a probabilidade de que nada tenha mudado, e um p pequeno não prova que o modelo mudou. As configurações e o roteamento também afetam as respostas.
- O limiar de 5% vale para uma única comparação. Repetir o teste pode aumentar a probabilidade de obter pelo menos um falso positivo. Isso inclui as execuções de um [agendamento](#schedule).
- Erros correlacionados em perguntas semelhantes podem fazer o resultado parecer mais convincente do que é.
- Se mais de 85% das respostas de uma execução estiverem certas, seja qual for o formato, o Modelshot avisa. Um modelo mais fraco poderia ter a mesma pontuação, então uma mudança pode passar despercebida. Use uma [dificuldade](#difficulty) maior ou, se o modelo aceitar, o [esforço de raciocínio](#reasoning-effort) **none**.

No terminal: `modelshot compare BASELINE LATEST` mostra o resultado e, quando disponíveis, as contagens e o valor p.

### Mapa de respostas

Cada símbolo representa uma resposta e cada linha, uma categoria. Selecione um símbolo para abrir a resposta.

Com um único snapshot, o mapa se chama **Todas as respostas**. Em uma comparação, ele se chama **Mudanças por pergunta**, e as setas indicam como cada nota deste snapshot difere da referência.

| Símbolo | Significado |
| --- | --- |
| Vermelho com seta para baixo | **Nota menor** que na referência |
| Verde com seta para cima | **Nota maior** |
| Âmbar com traço | **Perdeu a nota** |
| Cinza com sinal de mais | **Agora com nota** |
| Cinza com duas setas | **Método de avaliação mudou**, e as pontuações não são comparadas |
| Verde-claro com sinal de visto | **Nota máxima** |
| Vermelho-claro com cruz | **Abaixo da nota máxima** |
| Contorno vermelho com linhas | [Só formato](#format-only-answers) |
| Contorno tracejado | **Sem nota** |

A legenda conta tentativas e o resumo conta perguntas, portanto os números podem ser diferentes. No teclado, use Tab, as teclas de seta e Enter.

No terminal: `modelshot inspect SNAPSHOT --list`.

### Respostas

Lista as respostas de um snapshot, ou as repetidas de uma comparação, com filtros por resultado.

O filtro **Mudaram** mostra as respostas com mudança na pontuação, na nota ou no método de avaliação. Use **Pesquisar respostas** para filtrar por ID, categoria ou habilidade. Para pesquisar no texto das respostas, use a [pesquisa](#search).

Navegue com as setas para cima e para baixo, ou com K e J. Arraste o divisor para redimensionar a lista.

No terminal: `modelshot inspect SNAPSHOT --list`, com `--only below` ou `--only ungraded`.

### Detalhes de uma resposta

A pergunta, a resposta esperada, a resposta recebida e o motivo de cada ponto perdido.

Em uma comparação, **Antes** e **Depois** destacam as diferenças. **Motivo da nota** lista os pontos por regra. Em **Texto exato** e **Campos JSON**, separa **Conteúdo** de **Formato**, e **Lida como** mostra a resposta extraída.

- **Metadados da resposta**: status, modelo informado, latência, tokens e custo.
- **Testes e diagnósticos**: os casos de teste de um programa e os erros da sandbox.
- **Nota original e histórico de revisões**: as notas anteriores.

Uma resposta completa sem pontuação aguarda uma [revisão](#review-an-answer), ou o programa dela não foi [executado](#code-execution).

No terminal: `modelshot inspect SNAPSHOT --task ID`, com `--text` para os textos completos.

### Status das respostas

O status indica o resultado da solicitação. Só respostas completas podem receber nota. Falhas nas solicitações não contam como respostas erradas.

| Status | Causa |
| --- | --- |
| **Completa** | A resposta inteira chegou. |
| **Ausente** | A folha de respostas não tinha essa resposta. |
| **Tempo esgotado** | Nenhuma resposta dentro do [tempo limite](#timeout). |
| **Limite do provedor** | O provedor limita as solicitações. |
| **Erro de conexão** | A conexão falhou. |
| **Erro do provedor** | O provedor devolveu um erro. |
| **Recusa em responder** | O provedor informou uma recusa ou um filtro. |
| **Truncada** | O [limite de tokens de saída](#output-token-cap) ou o limite da janela de contexto do modelo foi atingido. |
| **Limite da execução** | A execução atingiu o [máximo de solicitações](#max-requests) ou o [valor definido em USD](#stop-after-reported-usd). |
| **Cancelada** | Você encerrou a execução antes desta pergunta. |
| **Interrompida** | A execução terminou antes de a resposta ser salva. |
| **Não enviada** | A execução foi encerrada após falhas anteriores. |
| **Descartada** | A resposta continha sua chave de API. |
| **Não confirmada** | O servidor não confirmou que a resposta estava completa. |
| **Resposta inválida** | A resposta não pôde ser lida ou passou de 32 KiB. |

> Uma solicitação que falhou pode ter sido cobrada, principalmente após **Tempo esgotado** ou **Interrompida**.

Para as soluções, consulte [As solicitações falham](#requests-fail).

No terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Regras da nota

O Modelshot aplica regras automáticas à maioria das respostas. Nas respostas em texto livre, uma pessoa ou um modelo juiz atribui a nota.

| Regra | Pontos |
| --- | --- |
| **Texto exato** | 1 se todos os caracteres coincidirem |
| **Campos JSON** | 1 pelo conjunto de chaves e 1 por valor correto |
| **Resposta curta** | 1 se a resposta final coincidir |
| **Texto livre** | 1 por critério atendido |
| **Programa em Rust** | 1 se o programa terminar sem erros e gerar uma linha por teste, mais 1 por teste aprovado entre os 30 |

As perguntas de JSON e de normas incluídas no aplicativo usam **Campos JSON**, e as demais, **Texto exato**. As regras são detalhadas em [Método de avaliação](#grading-method).

**Resposta curta (BBEH v1)** é uma regra mais antiga, mantida para que os benchmarks existentes continuem comparáveis. Ela só aceita uma resposta sozinha na primeira linha, ou depois das palavras exatas `The answer is` ou `The final answer is`, sem negrito.

No terminal: `modelshot inspect SNAPSHOT --task ID` mostra os pontos por regra.

### Revisar uma resposta

Dá nota a uma resposta em texto livre ou substitui uma nota automática. A revisão é salva como um novo snapshot, e o original não muda.

1. Selecione em **Respostas** uma resposta **Completa**.
2. Selecione **Revisar esta resposta**, ou **Revisar resposta** se ela já tiver nota.
3. Digite seu nome e, para cada critério, selecione **Atende** ou **Não atende** e justifique a escolha.
4. Selecione **Salvar revisão**.

Uma resposta sem critérios recebe a nota máxima ou zero. Em uma comparação, revise a mesma pergunta nas duas execuções, porque notas de métodos diferentes não são comparadas.

> Seu nome e suas justificativas são salvos no snapshot e aparecem nos relatórios completos.

No terminal: `modelshot review SNAPSHOT` lista as respostas pendentes e `--task ID` abre uma.

### Dados do arquivo

A origem do snapshot, o custo informado e a verificação do arquivo.

- **Criado**: quando foi criado, revisado ou teve as notas recalculadas, em UTC.
- **Plano**: perguntas por grupo e dificuldade. **6 repetidas (2/2/2)** tem duas de cada nível.
- **Gasto**: o custo informado. Se não estiver disponível ou estiver incompleto, consulte sua conta do provedor.
- **Tipo**: primeira execução, novo teste, revisão, notas recalculadas ou recuperação.
- **Integridade**: **SHA-256 verificado** significa que o conteúdo corresponde à soma de verificação. Não mostra quem criou o arquivo.

No terminal: `modelshot inspect SNAPSHOT` mostra esses dados e `modelshot verify SNAPSHOT` verifica o arquivo.

### Recalcular notas offline

Aplica de novo as regras automáticas às respostas salvas. Não envia solicitações nem executa código.

Um novo snapshot só é salvo se alguma nota mudar. As revisões são mantidas, e as respostas ausentes continuam sem nota.

No terminal: `modelshot regrade SNAPSHOT`.

### Modelo juiz

Um segundo modelo que avalia respostas em texto livre. É usado no terminal, e o aplicativo mostra os vereditos e o custo.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> O modelo juiz recebe a pergunta, a resposta esperada, os critérios e a resposta do modelo. Se o modelo juiz estiver na nuvem, é necessário usar `--allow-remote` e o provedor pode cobrar por cada solicitação.

Uma resposta pode induzir o modelo juiz ao erro. Confira a justificativa em **Motivo da nota**. Se o veredito não puder ser usado, a nota permanece inalterada.

O custo do modelo juiz aparece separado do custo da execução. O novo snapshot inclui os vereditos anteriores e as respectivas cobranças. Ao somar os totais das cópias, você conta esses valores mais de uma vez.

No terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Pontuação por habilidade

A pontuação e a cobertura de cada habilidade em um snapshot.

**Amplitude por pergunta** é a diferença média entre a melhor e a pior tentativa de uma pergunta. Exige várias [tentativas](#attempts-per-task).

Em **Rápido**, cada linha é uma única pergunta. Não tire conclusões sobre uma habilidade a partir dela.

**Possível teto · tudo com nota máxima** e **Possível piso · tudo zero** indicam habilidades com pelo menos 12 perguntas em que não seria possível ver uma mudança em uma das direções.

No terminal: `modelshot inspect SNAPSHOT --skills`.

### Modelo e configuração

Mostra os parâmetros enviados ao provedor e os dados que ele retornou.

**Solicitação** lista as configurações da execução. **Não definidas** indica as que ficaram a cargo do provedor.

**Resposta** lista o modelo, a versão, o servidor e a contagem de tokens informados pelo provedor. No Ollama, inclui o digest e a quantização do arquivo do modelo. **Latência** é medida pelo Modelshot e inclui os reenvios. **Não informados** não significa zero nem desativado.

Nomes e versões idênticos não provam que o mesmo modelo atendeu às duas execuções.

No terminal: `modelshot inspect SNAPSHOT`.

### Variações por tipo de pergunta

Compara cada categoria dos dois snapshots, com a variação, o intervalo de confiança e o teste exato.

Uma categoria só conta respostas comparáveis, portanto a pontuação pode ser diferente da obtida em cada execução. Um ponto vazado não tem intervalo. Passe o mouse sobre ele para ver o motivo.

Use p para **Repetidas, todas**. Para uma só categoria, use o valor em **Holm**, que leva em conta os testes simultâneos de várias categorias. Essa correção não se aplica a testes repetidos ao longo do tempo.

No terminal: `modelshot compare BASELINE LATEST --details`.

### Limitações de uma comparação

Lista o que pode enviesar uma comparação: notas ausentes, configurações diferentes e perguntas do grupo de novas presentes nos dois snapshots.

Antes de relatar uma mudança, confira a cobertura, as configurações diferentes e as respostas que mudaram. Depois, [teste de novo](#check-again) em outro momento para ver se ela persiste.

| Aviso | Significado |
| --- | --- |
| **SIMULAÇÃO** | Respostas preparadas, não de um modelo real. |
| **PARCIAL** | Respostas com nota na referência agora estão sem nota. |
| **de fora** | Número de respostas que não puderam ser comparadas. |
| **Ordem invertida** | A referência e o snapshot mais recente estão trocados. |
| **A segunda execução não deriva diretamente** | O mais recente não é um novo teste desta referência. Mesmo assim, as perguntas coincidem. |
| **Os dois snapshots contêm as mesmas respostas** | Um deles é uma cópia revisada ou com notas recalculadas, portanto não há teste nem intervalo. |
| **O modelo juiz ou as configurações dele não são os mesmos** | Modelos juízes diferentes podem dar notas diferentes à mesma resposta. |
| **As duas execuções não foram revisadas pela mesma pessoa** | Pessoas diferentes podem dar notas diferentes à mesma resposta. |
| **Há prompts em comum nas perguntas novas** | Um enunciado do grupo de perguntas novas da última execução já constava no snapshot de referência. As pontuações desse grupo são apenas descritivas. |
| **As quantidades de cada operação nas perguntas novas são diferentes** | A composição das perguntas novas mudou. Baseie-se nas repetidas. |
| **As pontuações das repetidas e das novas se afastaram mais** | A diferença cresceu pelo menos 5 pontos percentuais. Isso, por si só, não mostra que o modelo já conhecia as perguntas. |

**Configurações diferentes** mostra os valores das duas execuções. **Operações das novas por nível de dificuldade** conta os tipos de perguntas novas em cada uma.

No terminal: `modelshot compare BASELINE LATEST --details`. A opção `--method` compara só um método de avaliação.

### Exportar um relatório

Exporte um snapshot ou uma comparação para um arquivo HTML. Para consultá-lo offline, abra o arquivo em um navegador com JavaScript ativado.

| Opção | Conteúdo |
| --- | --- |
| **Dados completos** | Perguntas, respostas, configurações, custos e revisões |
| **Só dados agregados** | Pontuações, cobertura e avisos, sem textos nem nomes |

> Um relatório completo contém tudo o que está no snapshot. Verifique se há dados privados antes de compartilhar. As pontuações de um relatório agregado ainda podem identificar uma execução.

**Incluir histórico** acrescenta as pontuações de snapshots anteriores comparáveis. Não é possível testar de novo a partir de um relatório, portanto guarde o snapshot.

No terminal: `modelshot export SNAPSHOT`, com `--redact` para o relatório agregado.

### Compartilhar uma imagem

Cria um PNG do resultado, sem perguntas nem respostas. Nada é enviado pela internet.

Selecione **Compartilhar** e depois **Copiar imagem**, **Salvar imagem…** ou **Copiar texto**. A imagem mostra as pontuações, o número de perguntas, o modelo, as configurações, o horário e, se disponível, o intervalo de confiança. Ela está sempre em inglês.

- Um resultado simulado traz a marca **SIMULATED, NO REAL MODEL**.
- O nome de um benchmark próprio fica oculto, a menos que você selecione **Mostrar o nome do benchmark**.
- O endereço do servidor, os custos e os nomes de quem revisou ficam de fora.

No Linux, cole a imagem antes de fechar o Modelshot.

No terminal: `modelshot share SNAPSHOT`, com `--baseline BASELINE` para uma comparação e `--copy` para a área de transferência.

## Benchmarks

### Página Benchmarks

Mostra os tamanhos disponíveis dos benchmarks incluídos no aplicativo, sua biblioteca e um exemplo público.

Selecione um benchmark para ver as perguntas. **Novo benchmark** abre o [editor](#new-question-set), **Importar benchmark…** abre um [arquivo](#import-a-question-set) e **Explorar o marketplace** lista os [benchmarks compartilhados](#marketplace-page).

No terminal: `modelshot benchmark list`.

### Sua biblioteca

Os benchmarks salvos neste computador, com um item por versão.

Selecione um benchmark para ver a prévia, executar, editar ou exportar. Para removê-lo da biblioteca, exclua o arquivo `.modelshot-pack` de `benchmarks`, na [pasta de dados](#data-folder). Os snapshots mantêm uma cópia própria das perguntas.

No terminal: `modelshot benchmark list` e `modelshot benchmark add FILE`.

### Importar um benchmark

Abre um arquivo de benchmark ou uma tabela de perguntas. O Modelshot verifica o arquivo antes de abri-lo e não executa o código que ele contém.

| Arquivo | Resultado |
| --- | --- |
| `.modelshot-pack` | Abre uma [prévia](#preview-a-question-set). **Adicionar à biblioteca** salva uma cópia. Limite: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importa as linhas](#import-from-a-spreadsheet) como perguntas. Limite: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | Não compatíveis. Salve antes a tabela como CSV. |

Se o Modelshot recusar o arquivo, ele informa o motivo. A mensagem **o SHA-256 do benchmark da comunidade não confere** indica que o arquivo mudou depois de salvo. Atualize o Modelshot se aparecer a mensagem **este benchmark exige uma versão mais nova do Modelshot.**

Uma soma de verificação válida não mostra quem escreveu as perguntas, se as respostas estão certas nem se você pode compartilhá-las.

No terminal: `modelshot benchmark add FILE`.

### Exemplo público

30 perguntas de raciocínio publicadas no BIG-Bench Extra Hard: aritmética em várias etapas, raciocínio espacial e ordem de eventos.

São mais difíceis que as perguntas incluídas no aplicativo. Uma execução usa de 32.000 a 36.000 tokens de entrada, aproximadamente. As perguntas não mudam, portanto não há pontuação das novas.

- A nota segue a regra [Resposta curta (BBEH v1)](#grading). Acrescente um [prompt do sistema](#system-prompt) como `End your reply with one line in this form: The answer is: …` e mantenha-o em todas as execuções.
- Os modelos podem ter visto estas perguntas no treinamento. A seleção não é oficial e é pequena, portanto as pontuações não são comparáveis com as publicadas.

Licença: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). As perguntas espaciais incluem texto do [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, sob a [licença MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Mantenha os dois avisos se compartilhar as perguntas.

No terminal: `modelshot snapshot --pack example`.

### Prévia de um benchmark

Mostra as perguntas, as respostas esperadas, os métodos de avaliação e os créditos. Nada é enviado.

**Usar em novo snapshot** escolhe o benchmark para uma execução e **Editar** abre uma cópia no [editor](#question-set-editor). **Fonte e verificação** mostra a origem e a soma de verificação.

Para executar só algumas perguntas, selecione **Editar**, desmarque as demais e selecione **Salvar nova versão**.

No terminal: `modelshot benchmark show NAME --questions`.

### Exportar um benchmark

Salva um benchmark como arquivo para usar em outro computador. Nada é enviado pela internet.

Abra a prévia e selecione **Compartilhar uma cópia** › **Exportar benchmark…**. A outra pessoa seleciona **Importar benchmark…**.

> O arquivo contém todas as perguntas e respostas esperadas como texto sem criptografia. Verifique se há dados privados. Perguntas que se tornam públicas podem entrar nos dados de treinamento de modelos.

No terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página Marketplace

Lista benchmarks compartilhados por outras pessoas. Consultar e baixar é gratuito e não exige conta.

Selecione uma linha para ver os detalhes. **Downloads** mostra um gráfico dos últimos 30 dias. A média aparece a partir de cinco avaliações. Nem o número de downloads nem a média garantem que as respostas estejam corretas.

> O servidor `api.modelshot.dev` recebe seu endereço de rede e os pedidos de listas e arquivos. Ele conta os downloads por dia sem registrar quem os fez. O Modelshot não envia suas chaves de API, seus snapshots nem seus benchmarks.

O aplicativo mantém uma cópia da lista para uso offline e a atualiza se ela tiver mais de um dia. Para recarregar a lista imediatamente, selecione **Atualizar**. Nada é solicitado até você abrir esta página.

Para usar outra lista, defina `MODELSHOT_MARKETPLACE` como uma pasta ou um endereço `https` antes de iniciar o Modelshot. Consulte [Comandos do marketplace](#marketplace-commands).

No terminal: `modelshot marketplace list`.

### Encontrar um benchmark compartilhado

Filtra a lista por texto, idioma e assunto, neste computador.

A pesquisa abrange título, descrição, autor, assuntos e habilidades, mas não as perguntas. Todas as palavras precisam coincidir, e os acentos não importam. A lista pode ser ordenada por data, downloads ou avaliação.

No terminal: `modelshot marketplace list --search WORDS`, com `--topic NAME`, `--language en` ou `--sort recent-downloads`.

### Detalhes do benchmark

O autor, a licença, as habilidades e um exemplo de pergunta de um benchmark compartilhado.

- **Autor** é o nome informado por quem publicou. **Publicado por** é a conta do GitHub.
- **Ver todas as perguntas** mostra as perguntas com as respostas esperadas. Leia-as antes de confiar em uma pontuação.
- **Autor anterior** indica a origem de um benchmark adaptado, cuja licença continua valendo.

No terminal: `modelshot marketplace show NAME`.

### Baixar um benchmark compartilhado

Compara o arquivo com a lista e o salva na sua biblioteca.

Selecione **Baixar** e depois **Usar em novo snapshot**. A partir daí, o benchmark também funciona offline. Uma versão nova é salva ao lado da anterior. Só é possível comparar snapshots da mesma versão.

Se o arquivo for diferente do que consta na lista, nada é salvo. Selecione **Atualizar** e tente de novo. Se continuar diferente, [denuncie o benchmark](#report-a-shared-question-set).

No terminal: `modelshot marketplace get NAME`.

## Publicar e avaliar benchmarks

### Entrar em um marketplace

Entre com sua conta do GitHub para publicar e avaliar benchmarks. O Modelshot nunca tem acesso à sua senha.

1. Selecione **Marketplace** › **Entrar** › **Continuar com o GitHub**.
2. Selecione **Copiar código e abrir o GitHub** e cole o código em `https://github.com/login/device`.
3. Aprove **Modelshot Marketplace** e volte ao aplicativo.

> Digite apenas o código que você solicitou. Se digitar um código solicitado por outra pessoa, ela poderá acessar o marketplace em seu nome.

O marketplace recebe seu nome no GitHub, o número da conta e a data de criação. O aplicativo e o terminal compartilham a sessão, que dura 90 dias. **Sair em todos os computadores** encerra todas as sessões.

No terminal: `modelshot marketplace login` e `modelshot marketplace logout`.

### Conta do marketplace

Mostra o status dos benchmarks que você publicou, das suas avaliações e das denúncias que você enviou em seu nome.

- **Retirar…** impede novos downloads de uma versão. As cópias já baixadas permanecem, e o número da versão não pode ser reutilizado.
- **Excluir sua conta** remove de forma definitiva seu nome, suas avaliações e seus benchmarks publicados. Os nomes de benchmarks que já foram públicos ficam reservados. Os arquivos deste computador não são afetados.

No terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Publicar benchmark

Torna um benchmark público, com todas as perguntas e respostas esperadas. Ele só é enviado quando você seleciona o botão de publicar.

> Remova antes os dados pessoais e confidenciais. Retirar uma versão não remove as cópias que outras pessoas baixaram.

1. Salve o benchmark na [sua biblioteca](#your-library).
2. Abra a prévia e selecione **Compartilhar uma cópia** › **Publicar no marketplace…**.
3. Preencha título, descrição, assuntos e licença, e marque as duas caixas.
4. Selecione **Publicar**.

| Licença | Condições |
| --- | --- |
| `CC-BY-4.0` | Atribuição. É a opção padrão. |
| `CC0-1.0` | Nenhuma. |
| `CC-BY-SA-4.0` | Atribuição e a mesma licença nas adaptações. |
| `MIT` | Manter o aviso de copyright e de licença. |
| `Apache-2.0` | Manter os avisos. Inclui uma concessão de patentes. |

Publique só o que você tem o direito de compartilhar. Os autores e as condições anteriores permanecem no arquivo.

Suas primeiras versões aguardam a aprovação de um moderador. Uma versão publicada não pode ser alterada. Para corrigi-la, publique uma versão com um número maior. Limites: 1 MB por arquivo, 10 MB por conta e 10 versões por dia.

No terminal: `modelshot marketplace prepare` cria o arquivo e `modelshot marketplace publish` o envia.

### Avaliar um benchmark compartilhado

Dê de uma a cinco estrelas e, se quiser, deixe um comentário. A avaliação e o comentário são públicos e exibem seu nome do GitHub.

Sua conta do GitHub precisa ter pelo menos 30 dias, e você não pode avaliar o próprio trabalho. A avaliação pode ser alterada ou excluída depois. Novas avaliações podem levar cerca de dez minutos para aparecer.

No terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Denunciar um benchmark compartilhado

Avisa os moderadores sobre respostas erradas, trabalho copiado, dados privados ou conteúdo nocivo. Não é preciso ter conta.

Selecione **Denunciar problema**, escolha um motivo e indique a pergunta. Quem publicou não vê quem enviou a denúncia. Se você tiver feito login, desmarque **Enviar com meu nome no GitHub** para não informar seu nome. Denúncias sem nome não podem ser excluídas depois.

No terminal: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Página Moderação

Serve para aprovar novos benchmarks e tratar denúncias. Só moderadores têm acesso.

- **Aguardando aprovação**: leia todas as perguntas para ativar **Aprovar**. A aprovação vale só para o arquivo que você leu.
- **Denúncias**: **Ocultar…** remove a versão e encerra as denúncias dela. **Encerrar denúncias** a mantém pública.
- **Encerrar conta…** oculta tudo o que a conta publicou e a bloqueia.

> Essas decisões não podem ser desfeitas. A pessoa afetada vê o motivo que você escrever.

No terminal: `modelshot marketplace moderate`.

## Criar um benchmark

### Novo benchmark

Escolha como atribuir a nota à primeira pergunta. Depois, você pode mudar o método de cada pergunta.

| Opção | Para |
| --- | --- |
| **Respostas curtas** | Palavras, números ou alternativas, como `Paris`, `85` ou `B` |
| **Respostas em texto livre** | Texto livre avaliado por uma pessoa ou um modelo juiz |
| **Respostas em JSON** | Vários valores de uma vez |

**Colar perguntas de uma planilha** importa uma [tabela](#import-from-a-spreadsheet). **Editar um exemplo** abre três perguntas prontas.

No terminal: `modelshot benchmark new --out quiz.json`.

### Editor de benchmarks

Permite escrever e alterar perguntas neste computador. Um benchmark comporta até 50.

1. Digite um **Nome** com letras de A a Z, algarismos, hifens, sublinhados ou pontos.
2. Escreva cada [pergunta com a resposta](#question-and-answer) e escolha um [método de avaliação](#grading-method).
3. Confira respostas de exemplo em [Testar uma resposta](#test-an-answer).
4. Selecione [Salvar benchmark](#save-a-question-set).

O [teste exato](#interpreting-score-changes) só pode atingir o limiar com pelo menos seis perguntas repetidas comparáveis. Para o intervalo são necessárias pelo menos 12. As quantidades mínimas, por si sós, não bastam.

Você pode mudar de página sem perder o rascunho. Para guardá-lo, salve-o. Perguntas desmarcadas ficam de fora da versão salva.

No terminal: `modelshot benchmark edit NAME --out quiz.json` e depois `modelshot benchmark save quiz.json`.

### Pergunta e resposta

O texto enviado ao modelo e a resposta usada para dar a nota.

O modelo vê só a pergunta e o [prompt do sistema](#system-prompt). Inclua todos os dados, a unidade, o arredondamento e a forma da resposta.

| Incompleta | Completa |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Explicação (opcional)** aparece nos resultados abaixo da resposta esperada.

> Qualquer pessoa que tenha o benchmark, um snapshot ou um relatório completo pode ler as respostas e as explicações.

Limites: 96 KiB por pergunta, 8 KiB por resposta e 4 KiB por explicação.

No terminal: os campos `question`, `answer` e `explanation` da folha. Consulte [Comandos de benchmarks](#benchmark-commands).

### Método de avaliação

Escolha como avaliar cada pergunta. Antes de calcular a média, o Modelshot divide os pontos obtidos em cada pergunta pelo máximo possível.

Com **Resposta curta**, o Modelshot extrai a resposta final e a compara com a esperada. Reconhece `The answer is: 42`, `Answer: 42`, `\boxed{42}` e expressões equivalentes em espanhol, francês, alemão, português e italiano. Sem essas indicações, escreva apenas a resposta na primeira ou na última linha ou retome os termos da pergunta, como em `The capital of France is Paris.`

| Esperada | Resposta | Pontua? |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Sim |
| `Paris` | `The answer is: Paris, France` | Não, uma palavra a mais |
| `Velázquez` | `The answer is: Velazquez` | Não, falta o acento |
| `42` | `The answer is: 42 or 43` | Não, duas respostas |
| `42` | `The answer is: 42. No, wait: 41` | Não, voltou atrás |
| `1000` | `The answer is: 1,000` | Sim |
| `0.25` | `The answer is: 1/4` | Sim, mesmo valor |
| `85` | `The answer is: $85` | Sim, a menos que a pergunta use outra moeda |
| `08:30` | `The answer is: 8:30 AM` | Sim |
| `85 minutes` | `85` | Não, a menos que a pergunta informe a unidade |
| `85 minutes` | `1 hour 25 minutes` | Sim, a menos que a pergunta peça minutos |
| `B` em `A) Shark B) Dolphin` | `Dolphin` | Sim |
| `B` em `A) Shark B) Dolphin` | `A) Dolphin` | Não, a letra não corresponde ao texto |
| `Yes` em `What does print("Yes") show?` | `yes` | Não, neste caso a maiúscula importa |
| `1/3` | `0.33` | Não, valor arredondado |
| `3.10` como versão | `3.1` | Não |

Em respostas curtas, o Modelshot geralmente ignora diferenças entre maiúsculas e minúsculas, o negrito e o ponto final. A pergunta pode exigir um formato como `YYYY-MM-DD`. Na resposta esperada, omita o separador de milhar e use o ponto decimal. Na resposta do modelo, `1,234` pode corresponder a `1234` ou a `1.234`.

**Pedir que o modelo termine com “The answer is: …”** acrescenta essa instrução à pergunta, em inglês. Desmarque se a pergunta já indicar como terminar.

Com **Texto exato**, todos os caracteres devem coincidir, inclusive espaços e quebras de linha. Peça ao modelo que forneça o texto exato sem comentários.

Com **Campos JSON**, a resposta deve conter um único objeto JSON, sem texto adicional nem marcação de bloco de código. Defina de 1 a 12 chaves. A resposta ganha um ponto se contiver exatamente essas chaves, em qualquer ordem. Cada valor correto vale um ponto, mesmo que faltem ou sobrem chaves. `135`, `135.0` e `"135"` são valores distintos.

Em **Texto livre**, defina de 1 a 12 critérios que possam ser avaliados com sim ou não, como `Names the two causes`. A resposta fica sem nota até que uma [pessoa](#review-an-answer) ou um [modelo juiz](#ai-judge) aplique os critérios.

No terminal: o campo `rule` da folha, com `short`, `exact`, `json` ou `written`.

### Testar uma resposta

Dá nota a uma resposta de exemplo com a regra da pergunta. O exemplo não é enviado nem salvo.

Teste várias formas de escrever a resposta correta e algumas respostas erradas, mas plausíveis. Se uma resposta correta for rejeitada, deixe a pergunta mais precisa ou mude o [método de avaliação](#grading-method).

Não está disponível para **Texto livre**. Em uma pergunta com variantes, testa a **Variante 1**.

No terminal: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Assunto, nível e ID

Etiquetas que agrupam as perguntas nos resultados. Não são enviadas ao modelo nem afetam a nota.

| Campo | Uso | Padrão |
| --- | --- | --- |
| **Assunto** | Agrupa as pontuações por matéria | `general` |
| **Habilidade** | Subdivide um assunto | `general` |
| **Nível** | Sua estimativa: 1 fácil, 2 médio, 3 difícil | 2 |
| **ID** | Identifica a pergunta em arquivos e comandos | `question-1` |

No terminal: os campos `topic`, `skill`, `level` e `id` da folha.

### Importar de uma planilha

Importa perguntas e respostas de duas colunas consecutivas de uma tabela, nessa ordem.

1. Selecione **Colar de uma planilha** e cole as duas colunas, ou selecione **Escolher arquivo CSV…**.
2. Confira a prévia e selecione **Adicionar**.

A terceira coluna é salva como explicação, qualquer que seja o cabeçalho. Ela não é enviada ao modelo, portanto as alternativas precisam fazer parte da pergunta.

- Arquivos do Excel, do Numbers e do OpenDocument precisam ser salvos antes como CSV em UTF-8.
- Cabeçalhos como `Question` e `Answer`, ou `Pregunta` e `Respuesta`, são reconhecidos. Uma coluna com números de linha é ignorada.
- Coloque uma célula entre aspas duplas se ela contiver um separador ou uma quebra de linha.
- Linhas sem pergunta ou sem resposta são ignoradas e contadas.

Em **Texto livre**, a segunda coluna contém os critérios. Em **Campos JSON**, contém o objeto JSON.

No terminal: `modelshot benchmark new --from FILE`.

### Variantes de uma pergunta

Diversas variantes de cada pergunta, para que um novo teste também possa fazer perguntas novas.

Ative em **Mais opções** › **Escrever variantes de cada pergunta**. A opção vale para o benchmark inteiro. Uma variante se repete em todas as execuções e outra muda e conta como [nova](#fresh-score), portanto cada execução envia o dobro de solicitações.

Escreva de 3 a 128 variantes com o mesmo nível de dificuldade, mudando apenas os dados. Com três, as duas novas se alternam.

No terminal: `modelshot benchmark new --rotating --out quiz.json`.

### Versão e créditos

O número da versão e o autor, a fonte, a licença e o método de seleção do benchmark.

Cada alteração salva precisa de uma nova **Versão**, e o editor sugere a próxima. Snapshots de versões diferentes não podem ser comparados, mesmo que só os créditos tenham mudado.

Preencha os créditos antes de compartilhar o benchmark. Se você adaptou perguntas, cite o autor original e verifique se a licença permite.

No terminal: os campos `version`, `author`, `source`, `license` e `selection` da folha.

### Salvar um benchmark

Verifica o rascunho e o salva como uma nova versão na sua biblioteca.

Se faltar algo, o editor marca o campo que precisa ser preenchido. Selecione **Ir para o problema** para acessar esse campo. Versões salvas nunca são sobrescritas.

- **A vírgula pode indicar milhares ou decimais. Escreva o número sem vírgula, ou com um ponto para os decimais.** Escreva `1234` ou `1.234` em vez de `1,234`.
- **Não é possível verificar isto como resposta curta.** Use uma só linha ou mude o [método de avaliação](#grading-method).
- **Um benchmark pode ter até 50 perguntas. Remova algumas.** Divida as perguntas em vários benchmarks.

O Modelshot verifica apenas o formato das respostas. Confira se estão corretas antes de começar uma série, porque uma nova versão inicia outra.

No terminal: `modelshot benchmark check FILE` e `modelshot benchmark save FILE`.

## Configurações e ferramentas

### Página Configurações

Idioma, aparência e inicialização do aplicativo. As alterações entram em vigor imediatamente e não afetam snapshots nem solicitações.

As configurações de uma execução ficam em [Novo snapshot](#new-check). Para mantê-las, use [Salvar como padrão](#save-defaults).

No terminal: `modelshot config` contém os padrões de uma execução. As configurações desta página valem só para o aplicativo.

### Idioma

O idioma do aplicativo e do manual. O padrão é o inglês, qualquer que seja o idioma do sistema.

Perguntas e respostas continuam no idioma em que foram escritas. Os arquivos salvos, os relatórios e o terminal usam o inglês. As perguntas enviadas a um modelo não mudam com esta configuração.

### Tamanho do texto

Aumenta ou diminui o texto e os controles, de 80% a 200%. O padrão é 110%.

Use Ctrl com `+`, `-` ou a roda do mouse, e Ctrl+`0` para restaurar. **Automático** escolhe um tamanho de acordo com a altura da tela.

### Tema

Modo claro, modo escuro ou o tema do sistema. No Linux, esta última opção sempre usa cores claras.

### Barra lateral

Mostra os nomes ao lado dos ícones se houver espaço, ou só os ícones. Ctrl+B alterna entre as duas opções.

Se os nomes não voltarem, alargue a janela, reduza o [tamanho do texto](#text-size) ou feche o manual.

### Reduzir movimento

Ative esta opção para desabilitar as animações. Por padrão, as animações ficam ativas, independentemente da configuração do sistema.

### Página inicial

A página que abre ao iniciar o Modelshot. Por padrão, é a lista de snapshots.

### Restaurar tamanho da janela

Abre a janela com o último tamanho usado. Se estiver desativada, o aplicativo usa um tamanho padrão para a tela.

### Restaurar padrões

Restaura de uma vez todas as configurações desta página, sem confirmação.

Snapshots, benchmarks, chaves, a referência, modelos e perfis salvos são mantidos, assim como os padrões de uma execução.

No terminal: `modelshot config --reset` restaura, por sua vez, os padrões de uma execução.

### Menu Ferramentas

Abre arquivos, inicia o tour e o exemplo offline, reconstrói o índice e mostra a versão e a licença.

**Executar exemplo offline** compara dois snapshots simulados. Eles são salvos em `examples`, na [pasta de dados](#data-folder), e podem ser excluídos.

No terminal: `modelshot demo`, `modelshot history --rebuild` e `modelshot --version`.

### Atalhos de teclado

Os atalhos usam o caractere produzido pela tecla, portanto funcionam com qualquer layout de teclado. Nenhum deles inicia uma execução.

| Ação | Teclas |
| --- | --- |
| Novo snapshot | Ctrl+N |
| Pesquisar | Ctrl+K ou Ctrl+F |
| Snapshots, Benchmarks, Agendamento, Marketplace | Ctrl+1 a Ctrl+4 |
| Abrir um arquivo | Ctrl+O |
| Configurações | Ctrl+, |
| Voltar e avançar | Alt+Esquerda e Alt+Direita |
| Abas de um resultado | 1, 2 e 3 |
| Próxima resposta e resposta anterior | Para baixo ou J, para cima ou K |
| Barra lateral | Ctrl+B |
| Tamanho do texto | Ctrl+`+`, Ctrl+`-` e Ctrl+`0` |
| Ajuda do controle em foco | F1 |
| Lista de atalhos | Ctrl+/ |

No macOS, use Command, inclusive para voltar e avançar. Em um layout sem tecla para `/`, digite o caractere como de costume: em um teclado espanhol, o último atalho é Ctrl+Shift+7.

### Reconstruir índice

Lê de novo todos os arquivos de snapshots e reconstrói a lista. Os arquivos não são alterados.

Use se faltar um snapshot na lista ou se o aplicativo mostrar **Índice indisponível. Lendo os arquivos locais diretamente.** Só aparecem os arquivos `.modelshot` que estão diretamente em `snapshots`.

No terminal: `modelshot history --rebuild`.

## Arquivos e privacidade

### Pasta de dados

O Modelshot salva nesta pasta os snapshots, os benchmarks e as configurações. A pasta permanece no computador após a desinstalação.

| Sistema | Local |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, ou em `XDG_DATA_HOME` |

| Nome | Conteúdo |
| --- | --- |
| `snapshots` | Um arquivo por snapshot |
| `benchmarks` | Sua biblioteca |
| `exports` | Relatórios, imagens e folhas de respostas |
| `examples`, `recovered` | Exemplos simulados e arquivos de execuções recuperadas |
| `marketplace` | Cópia local da lista e dados da sessão |
| `preferences.json`, `saved.json`, `interface.json` | Padrões, modelos e perfis salvos, e configurações do aplicativo |
| `history.sqlite3` | Índice da lista, que pode ser reconstruído |

Para usar outra pasta, defina `MODELSHOT_HOME` com um caminho completo antes de iniciar o aplicativo ou um comando:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

No PowerShell, use `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

No terminal: `modelshot paths`.

### Fazer backup ou mover os dados

Copie a pasta de dados com o Modelshot fechado. Não há backup automático.

Para mudar de computador, instale a mesma versão ou uma mais nova, inicie-a uma vez, feche-a e copie os arquivos para a pasta de dados dela.

- Não copie `marketplace`, pois o arquivo de sessão dá acesso à sua conta. Também não copie `history.sqlite3`, que é reconstruído.
- As chaves de API salvas ficam no cofre de senhas do sistema. Informe-as de novo no outro computador.
- Mantenha a pasta em um disco local. Algumas unidades de rede não oferecem o bloqueio de arquivos necessário para executar o teste.

> Os arquivos não são criptografados. Quem puder ler a cópia pode ler as perguntas e as respostas.

No terminal: `modelshot verify FILE` verifica um snapshot copiado.

### Informações privadas

O Modelshot não coleta dados de uso. Seus dados ficam neste computador, exceto nas conexões listadas aqui.

| Ação | O que é enviado |
| --- | --- |
| Execução na nuvem | O provedor recebe as perguntas, o prompt do sistema, as configurações e a chave de API. |
| Consulta de custo no OpenRouter | Se a resposta incluir o ID da solicitação sem informar o custo, o Modelshot enviará esse ID e a chave de API ao OpenRouter. |
| Servidor local | Perguntas, prompt do sistema e configurações. O servidor pode encaminhá-los. |
| **Carregar modelos** | Um pedido da lista, com a chave de um provedor na nuvem |
| [Modelo juiz](#ai-judge) | Pergunta, resposta esperada, critérios e resposta, ao provedor do modelo juiz |
| **Marketplace** | Pedidos de listas e arquivos, e o que você publicar, avaliar ou denunciar |

Snapshots, relatórios e benchmarks são arquivos sem criptografia. Um snapshot contém as perguntas, as respostas, o prompt do sistema, as configurações e os custos. Só um [relatório agregado](#export-a-report) os omite.

O Modelshot não salva nem envia textos em que reconhece uma das suas chaves de API, e descarta respostas que contenham uma. Ele só reconhece chaves completas, portanto revogue qualquer chave que possa ter sido exposta.

Comunique vulnerabilidades em privado pela [página de segurança](https://github.com/occarjlg6/modelshot/security).

### Preferências danificadas

Se um arquivo de configurações não puder ser lido, o Modelshot preserva o arquivo e usa os valores padrão. Os snapshots não são afetados.

Para `preferences.json`, selecione **Manter arquivo antigo e restaurar padrões**. Para `saved.json`, selecione **Detalhes** › **Manter arquivo antigo e recomeçar**. O arquivo antigo vai para uma pasta dentro da [pasta de dados](#data-folder), onde você pode abri-lo em um editor de texto. Um `interface.json` danificado é substituído sem aviso.

No terminal: `modelshot config --reset` e `modelshot saved reset`.

## Linha de comando

### Noções básicas da linha de comando

O comando modelshot executa benchmarks e lê os mesmos arquivos que o aplicativo. Ele não precisa de ambiente gráfico.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` explica todas as opções de um comando. O mesmo texto está na [referência de comandos](https://modelshot.dev/docs/command-line/reference/), em inglês.

**Nomes de snapshots.** Em `SNAPSHOT`, informe um caminho, um prefixo único do ID com pelo menos quatro caracteres, `latest` ou `baseline`. Um arquivo com o mesmo nome no diretório atual tem prioridade.

**Permissão.** Provedores na nuvem exigem `--allow-remote`. Os comandos não pedem confirmação. Use `--dry-run` para ver as solicitações antes.

**Arquivos.** Arquivos existentes nunca são sobrescritos. Sem `--out`, os snapshots são salvos na [pasta de dados](#data-folder).

**Códigos de saída**

| Código | Significado |
| --- | --- |
| 0 | Sucesso. Uma execução é bem-sucedida se pelo menos uma resposta estiver completa. |
| 1 | O comando ou uma verificação solicitada falhou. |
| 2 | Argumentos inválidos. |
| 130 | Encerrado com Ctrl+C, ou o programa que lia a saída foi fechado. |

Os resultados vão para a saída padrão, e os erros e o andamento, para a saída de erro.

**Variáveis de ambiente**

| Variável | Uso |
| --- | --- |
| `MODELSHOT_HOME` | Caminho completo da [pasta de dados](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Pasta ou endereço `https` de outro [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [Chaves de API](#api-key) |

### Comandos de configuração inicial

Preparam a pasta de dados, definem os padrões dos novos snapshots e mostram o manual.

| Comando | Uso |
| --- | --- |
| `init` | Cria a pasta de dados e mostra o caminho dela |
| `paths` | Mostra onde ficam os arquivos. `--only snapshots` mostra um só caminho. |
| `config` | Mostra ou altera os [padrões](#save-defaults). `--reset` os restaura. |
| `demo` | Cria e compara dois snapshots simulados |
| `manual` | Mostra uma seção, pesquisa no manual ou o salva com `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Comandos para criar e repetir snapshots

Executam um benchmark, repetem o teste de um snapshot ou agendam testes periódicos.

| Comando | Uso |
| --- | --- |
| `snapshot` | Executa um benchmark e salva o resultado |
| `recheck SNAPSHOT` | Executa de novo e mostra a comparação |
| `watch SNAPSHOT` | Repete em intervalos enquanto o terminal estiver aberto |
| `prepare` | Cria uma folha de respostas para a [importação](#manual-import) |
| `import` | Dá nota a uma folha preenchida |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` permite enviar as perguntas a um provedor na nuvem, que pode cobrar por elas. Em `watch`, vale para todas as execuções.

`recheck` e `watch` herdam as configurações e os limites do snapshot. `--unset NAME` remove a configuração ou o limite indicado. Ao trocar de provedor, informe também `--model`. O prompt do sistema é descartado, a menos que você acrescente `--keep-system-prompt`.

`watch` exige `--runs` com um provedor na nuvem. O comando termina após a última execução, quando `--stop-at` é atingido ou quando uma execução falha.

`prepare --baseline SNAPSHOT` reutiliza as perguntas repetidas de um snapshot. Mantenha o arquivo `.private.json` na mesma pasta da folha.

### Comandos de leitura

Mostram, comparam, pesquisam e verificam snapshots. Funcionam offline e não alteram nada.

| Comando | Uso |
| --- | --- |
| `inspect SNAPSHOT` | Configurações, pontuações e respostas |
| `compare BASELINE LATEST` | O que mudou, com o teste exato |
| `find` | Pesquisa em perguntas e respostas |
| `verify` | Confere a soma de verificação, as perguntas e as notas automáticas |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

Para snapshots no formato atual, `compare --fail-on-regression` retorna 1 se o [teste exato](#interpreting-score-changes) detectar uma queda: p é menor ou igual a 0,05 e mais respostas perderam a nota máxima do que a ganharam. Também retorna 1 se o teste não for possível: várias tentativas por pergunta, menos de seis perguntas repetidas comparáveis, o mesmo snapshot duas vezes ou uma cópia com notas recalculadas. Uma pontuação menor não basta. Sem essa opção, uma comparação bem-sucedida retorna 0 mesmo que a pontuação caia.

`--threshold` marca as mudanças de pontuação que atingem esse tamanho. Não afeta o teste exato nem o código de saída. O padrão é 0.05, ou seja, 5 pontos percentuais.

### Comandos de notas e revisão

Permitem atribuir novas notas às respostas salvas por meio de regras automáticas, revisão humana ou um modelo juiz. O resultado é um novo snapshot.

| Comando | Uso |
| --- | --- |
| `regrade` | Aplica de novo as regras automáticas, offline |
| `review SNAPSHOT` | Lista as respostas que aguardam revisão e permite consultar e dar nota a cada uma |
| `judge` | Envia uma resposta em texto livre a um [modelo juiz](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Informe um `--mark` por critério, na ordem. `--verdict FILE` os lê de um arquivo JSON.

> `judge` envia a pergunta, a resposta esperada, os critérios e a resposta do modelo. Se o modelo juiz estiver na nuvem, é necessário usar `--allow-remote` e o provedor pode cobrar pela solicitação.

Se o veredito do modelo juiz não puder ser usado, a resposta dele é salva, a nota não muda e o código de saída é 1.

### Comandos de exportação e histórico

Criam relatórios e imagens, listam snapshots e recuperam execuções interrompidas.

| Comando | Uso |
| --- | --- |
| `export SNAPSHOT` | Cria um [relatório](#export-a-report) em HTML ou JSON. `--redact` omite textos e nomes. |
| `share SNAPSHOT` | Cria uma [imagem](#share-an-image). `--copy` a coloca na área de transferência. |
| `history` | Lista os snapshots. `--json` mostra os IDs e caminhos completos. |
| `baseline` | Fixa a [referência](#earlier-check) |
| `trend` | Mostra como a pontuação de uma série evoluiu |
| `recover` | Salva as respostas de uma [execução interrompida](#interrupted-damaged-and-duplicate-files), sem enviar nada |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

`trend` precisa de pelo menos três execuções para descrever uma tendência. O comando informa a inclinação por execução, o maior salto e a maior queda em relação a um pico anterior, em pontos percentuais. Essas estatísticas descritivas não constituem um teste de hipótese.

### Comandos de benchmarks

Criam, verificam e guardam benchmarks. Todos funcionam offline.

| Comando | Uso |
| --- | --- |
| `benchmark list` | Lista a biblioteca, os tamanhos incluídos no aplicativo e o exemplo público |
| `benchmark show NAME` | Descreve um benchmark. `--questions` mostra as perguntas. |
| `benchmark new` | Cria uma folha, ou importa uma tabela com `--from FILE` |
| `benchmark edit NAME` | Começa uma nova versão |
| `benchmark check FILE` | Lista o que falta |
| `benchmark try FILE` | Dá nota a uma resposta de exemplo |
| `benchmark save FILE` | Salva uma folha na biblioteca |
| `benchmark add FILE` | Adiciona à biblioteca um benchmark pronto |
| `benchmark export NAME` | Cria uma cópia para compartilhar |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Cada item da folha JSON exige `question` e `answer`. Com `"rule": "written"`, informe `criteria` no lugar da resposta. A resposta de referência é opcional. Para perguntas com várias versões, inclua `question`, `answer` e, se houver, `explanation` em cada item de `versions`. Os campos `topic`, `skill`, `level` e `id` são opcionais.

`NAME` se refere à versão mais recente. Para outra, escreva `Quiz@2`.

### Comandos do marketplace

Servem para encontrar, baixar, publicar e avaliar benchmarks compartilhados, ou manter uma lista para uma equipe.

| Comando | Uso |
| --- | --- |
| `marketplace list`, `show`, `get` | Consultar a lista, ler os detalhes e [baixar](#download-a-shared-question-set). Não é preciso ter conta. |
| `marketplace login`, `logout`, `account` | [Entrar](#sign-in-to-a-marketplace), sair e ver sua conta |
| `marketplace prepare`, `publish`, `withdraw` | [Publicar](#publish-a-question-set) uma versão ou retirá-la |
| `marketplace ratings`, `rate`, `unrate` | Ler, enviar e excluir [avaliações](#rate-a-shared-question-set) |
| `marketplace report`, `unreport` | Enviar e excluir uma [denúncia](#report-a-shared-question-set) |
| `marketplace delete-account` | Exclui a conta e tudo o que ela publicou |
| `marketplace accept`, `index` | Mantêm uma lista em uma pasta |
| `marketplace moderate` | Para moderadores: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account` |

Para publicar, prepare um arquivo e envie-o. O primeiro `publish` mostra o endereço e a data dos termos e não envia nada. Repita com `--accept-terms DATE` para aceitá-los e publicar.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` e `moderate hide-rating` agem imediatamente e não podem ser desfeitos. `withdraw`, `delete-account` e `moderate close-account` só mostram o que fariam até você acrescentar `--yes`.

**Uma lista para uma equipe.** Um marketplace pode ser uma pasta em uma unidade compartilhada ou em um servidor web. Adicione a ela arquivos preparados e defina `MODELSHOT_MARKETPLACE` com o caminho ou o endereço `https` em cada computador.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Comandos de chaves e modelos

Gerenciam chaves, modelos e perfis no terminal.

| Comando | Uso |
| --- | --- |
| `key list` | Indica qual chave o Modelshot usaria para cada provedor |
| `key save PROVIDER` | Salva uma chave no [cofre de senhas](#remember-a-key) |
| `key check PROVIDER` | Pergunta ao provedor se ele aceita a chave |
| `key unlock` | Desbloqueia o cofre de senhas |
| `key forget PROVIDER` | Exclui a chave salva. Se ela foi exposta, revogue-a no site do provedor. |
| `models --provider PROVIDER` | Lista os modelos de um provedor |
| `saved model` | `list`, `add`, `edit` e `delete` para os [modelos salvos](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` e `delete` para os [perfis de configurações](#settings-profiles) |
| `saved reset` | Move o arquivo `saved.json` danificado |

`--key-from` escolhe a chave de uma execução: `auto` (a variável de ambiente e depois a chave salva), `env`, `saved`, `ask` (digitação oculta) ou `stdin`.

Não escreva uma chave como argumento, porque o shell a guarda no histórico.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Comandos de planejamento de estudos

Ajudam a planejar o número de perguntas e a verificar os níveis de dificuldade.

| Comando | Uso |
| --- | --- |
| `calibrate` | Pontuações das novas por habilidade e nível, para ver se os níveis mais altos foram mais difíceis |
| `power` | Com que frequência uma comparação deste tamanho detectaria uma mudança real |
| `sandbox` | Verifica se o Docker pode executar [programas em Rust](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Com 50 perguntas, 30% de respostas que passam a ter ou deixam de ter nota máxima e uma diferença de 15 pontos percentuais entre perdas e ganhos, o poder estatístico é de 40,67%. Um estudo deste tamanho deixaria de detectar a mudança em mais da metade das vezes. O cálculo supõe perguntas independentes com uma tentativa cada.

## Solução de problemas

### O aplicativo não inicia

Inicie o aplicativo em um terminal e leia a última linha, que informa a causa.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Mensagem | Solução |
| --- | --- |
| **A graphical session is required.** | Inicie em uma sessão gráfica ou use a [linha de comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instale os pacotes indicados abaixo. |
| **MODELSHOT_HOME must be an absolute path** | Defina um caminho absoluto ou remova a variável. |
| **cannot save a file in the folder** | Verifique as permissões e o espaço livre. |
| **winit** ou **glutin** | Atualize o driver de vídeo. No Linux, instale também os pacotes indicados abaixo. |

No Debian ou no Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

O Windows requer Direct3D 12. Sem placa de vídeo, por exemplo em uma máquina virtual, a janela responde devagar.

Os pacotes não são assinados. Se o sistema avisar sobre software danificado ou nocivo, não ignore o aviso. Compare a soma de verificação com a da [página de versões](https://github.com/occarjlg6/modelshot/releases).

### Uma execução não começa

A mensagem abaixo do botão ou no terminal informa o que falta. Nenhuma pergunta foi enviada.

| Mensagem | Solução |
| --- | --- |
| **Seu servidor local pede uma chave, mas o Modelshot não envia chaves a servidores locais.** | Desative a chave do servidor local. |
| **Não foi possível acessar o provedor OpenAI. Verifique a conexão com a internet e tente de novo.** | Se você usa um proxy, defina `HTTPS_PROXY`, por exemplo como `http://proxy.example:8080`. Scripts de proxy não são compatíveis. |
| **Os arquivos deste disco não podem ser bloqueados, por isso dois programas poderiam alterar o mesmo arquivo ao mesmo tempo.** | Mova a [pasta de dados](#data-folder) para um disco local. |
| **Dados que contêm uma credencial de provedor** | Remova a chave de API da pergunta, do nome ou do prompt do sistema. |
| **A referência e o modelo precisam ser ambos reais ou ambos simulados.** | Escolha outro modelo ou outra [referência](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Corrija ou remova a variável. Nenhuma outra chave é tentada. |
| **remote access requires explicit --allow-remote** | Acrescente `--allow-remote` para autorizar as solicitações e o custo. |
| **a simulation sends no requests** | Escolha um modelo real ou remova a configuração. |

Se não for possível salvar uma chave, consulte [Salvar uma chave](#remember-a-key).

### As solicitações falham

Uma solicitação que falha deixa a pergunta sem nota. Abra uma resposta sem nota para ver o status e o código HTTP.

| Código ou status | Causa e solução |
| --- | --- |
| HTTP 400 | O modelo rejeita uma configuração ou o nome dele está errado. Confira o [identificador](#model-identifier) e limpe [temperatura](#temperature), [top p](#top-p) e [esforço de raciocínio](#reasoning-effort). |
| HTTP 401 ou 403 | A chave está errada, foi revogada ou não tem acesso ao modelo. Um servidor local precisa aceitar solicitações sem chave. |
| HTTP 404 | O modelo ou o endereço não existe. |
| HTTP 429, **Limite do provedor** | Aguarde, ou confira a cota e o saldo da sua conta. |
| HTTP 5xx | Erro no provedor. Tente mais tarde ou leia o log do servidor local. |
| **Tempo esgotado** | Aumente o [tempo limite](#timeout). |
| **Erro de conexão** | Verifique a conexão, ou se o servidor local está em execução no [endereço do servidor](#server-address). |
| **Truncada** | Aumente o [limite de tokens de saída](#output-token-cap). Se o contexto se esgotar, escolha um modelo com uma janela de contexto maior: até 12.000 tokens para **Rápido** e 40.000 para os outros tamanhos e para o nível 3. |
| **Descartada** | A resposta continha sua chave. Substitua a chave e verifique o servidor. |

A execução é encerrada após três falhas iguais seguidas, e imediatamente se a chave for rejeitada. As respostas recebidas são mantidas. Depois de resolver o problema, [teste de novo](#check-again) ou crie um novo snapshot.

> Solicitações encerradas ou com tempo esgotado podem ter sido cobradas. Consulte sua conta antes de repetir uma execução.

### Um arquivo não abre

O arquivo não pôde ser lido ou não passou na verificação. O Modelshot não o altera nem pode repará-lo.

| Mensagem | Causa e solução |
| --- | --- |
| **O SHA-256 do snapshot não confere.** | O conteúdo mudou depois de ser salvo. Copie o original de novo. |
| **O arquivo não é um snapshot ou está danificado.** | Outro tipo de arquivo ou uma cópia incompleta. |
| **Este arquivo é de uma versão mais nova do Modelshot. Atualize o Modelshot.** | Instale a versão atual. |
| **Dados, casos de execução, configuração ou notas inconsistentes.** | As notas não correspondem às respostas. Não confie nas pontuações. |
| **As perguntas salvas são diferentes das que o gerador produz.** | As perguntas não correspondem à seed. Não confie nas pontuações. |
| **Falha ao ler ou gravar o snapshot** | Verifique o disco e as permissões de acesso. A mensagem informa a causa. |
| **Dados que contêm uma credencial de provedor** | O arquivo contém uma das suas chaves de API. Revogue-a no site do provedor. |

Em uma folha de respostas, mantenha o arquivo que termina em `.private.json` na mesma pasta e com o nome original. Se um item não coincidir, restaure a pergunta e a ordem originais.
