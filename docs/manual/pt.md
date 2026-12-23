# Manual do Modelshot

Referência de todas as telas, opções e comandos do Modelshot. Para abrir a seção de um controle no aplicativo, selecione o “?” ao lado dele ou segure Ctrl e clique no controle.

## Para começar

### Visão geral

O Modelshot executa um benchmark em um modelo de IA e salva as perguntas, as respostas e as pontuações em um snapshot. Execute o mesmo benchmark mais tarde para comparar os dois snapshots, resposta por resposta.

Um modelo pode responder à mesma pergunta de forma diferente em duas execuções, e um provedor pode mudar um modelo hospedado sem aviso. Os snapshots registram os dados necessários para comparar execuções.

1. **Criar um snapshot.** Selecione um modelo e um benchmark. O Modelshot envia as perguntas, dá nota às respostas e salva tudo em um arquivo. Veja [Novo snapshot](#new-snapshot).
2. **Testar de novo.** O Modelshot repete as perguntas do snapshot. A maioria dos benchmarks também acrescenta perguntas novas do mesmo tipo. Veja [Testar de novo](#recheck).
3. **Comparar.** Cada resposta que mudou aparece ao lado da anterior, com o motivo da nota. Veja [Página de resultados](#results-page).

Cada snapshot tem até duas pontuações. **Repetidas** corresponde às perguntas repetidas palavra por palavra, e por isso cada resposta pode ser pareada com uma anterior. **Novas** corresponde a perguntas novas do mesmo tipo. Benchmarks com perguntas fixas só têm a pontuação das repetidas. Nos arquivos exportados e na linha de comando, os dois grupos se chamam Replay e Fresh.

Limitações dos resultados:

- Uma pontuação menor não prova que o modelo mudou. Variação aleatória, configurações, respostas ausentes e mudanças no serviço do provedor também podem afetar uma pontuação. Veja [Como interpretar as diferenças de pontuação](#interpreting-score-changes).
- Uma pontuação vale para as perguntas daquele benchmark. Ela não é uma avaliação geral do modelo.

Você pode usar os benchmarks incluídos no aplicativo, [criar os seus](#new-benchmark) ou baixar um do [Marketplace](#marketplace-page).

Os arquivos ficam neste computador. As perguntas são enviadas somente ao provedor na nuvem que você autorizar para uma execução ou a um servidor local, que pode repassá-las. Veja [Dados enviados aos provedores](#data-sent-to-providers) e [Informações privadas](#private-information).

Este manual descreve o aplicativo para desktop. As linhas que começam com “No terminal” indicam o comando equivalente. Veja [Noções básicas da linha de comando](#command-line-basics).

### Início rápido

Crie dois snapshots simulados e compare-os. Não é necessário ter conta, chave de API nem conexão de rede, e nada é cobrado.

Enquanto nenhum snapshot foi salvo, a página **Snapshots** mostra estas opções:

| Opção | Resultado |
| --- | --- |
| **Fazer o tour** | Mostra as telas principais em um exemplo simulado. O texto muda para **Fazer o tour de novo** quando você conclui o tour. Veja [Tour guiado](#guided-tour). |
| **Novo snapshot** | Abre o formulário de um snapshot. |
| **Abrir arquivo de snapshot…** | Abre um arquivo existente. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Escrever suas próprias perguntas** | Cria um benchmark. Veja [Novo benchmark](#new-benchmark). |

Para criar e comparar dois snapshots:

1. Selecione **Novo snapshot**. Em uma instalação nova, **Simulação**, **Todas corretas** e **Rápido** já estão selecionados.
2. Selecione **Criar snapshot**. O resultado mostra **Todas as 12 respostas receberam nota máxima**.
3. Selecione **Testar de novo**, abra **Trocar modelo**, selecione **Algumas incorretas** e depois **Criar snapshot**. O Modelshot repete as perguntas, salva um segundo snapshot e abre a comparação.
4. Confira o resultado: **2 de 6 perguntas repetidas tiveram pontuação menor**. A pontuação **Repetidas** caiu de 100,0% para 66,7% nas mesmas perguntas. A pontuação **Novas** mostra os mesmos valores em perguntas diferentes. **6/6 com nota em cada execução** significa que não falta nenhuma resposta.
5. Confira **Teste exato**. O resultado é **Inconclusivo**, porque duas respostas perdidas são poucas para descartar uma variação aleatória.
6. Selecione **Ver 2 respostas que mudaram**. Cada resposta mostra a pergunta, a resposta esperada, as respostas **Antes** e **Depois** e o **Motivo da nota**. Pressione a seta para baixo para ir à próxima resposta.
7. Selecione **Análise** para ver as pontuações de cada grupo de perguntas.

Esses números são simulados e não medem um modelo real.

**Executar exemplo offline**, em **Ferramentas**, abre uma comparação parecida sem que você crie snapshots próprios. A cada vez, são salvos dois arquivos pequenos na pasta `examples` da [pasta de dados](#data-folder). Eles não aparecem em **Snapshots**.

Para testar um modelo real, selecione um [provedor](#provider). Uma página de revisão mostra o número máximo de solicitações antes de qualquer envio. Execuções na nuvem também exigem sua autorização, porque podem ser cobradas. Veja [Revisar solicitações](#review-requests).

No terminal, `modelshot demo` cria o exemplo e mostra a comparação.

### Tour guiado

Uma introdução em oito passos às partes principais do aplicativo, com um exemplo simulado. O tour não envia nenhuma solicitação, e nada é cobrado.

Para iniciar o tour, use uma destas opções:

- **Fazer o tour** na página de boas-vindas, em **Ferramentas** ou em [Configurações](#settings-page).
- O mesmo nome na lista de [primeiros passos](#first-steps).
- O mesmo nome na [pesquisa](#search).

Cada passo contorna uma parte da janela e escurece o resto. Um cartão ao lado traz a explicação e estes controles:

| Controle | Tecla | O que faz |
| --- | --- | --- |
| **Próximo** | Seta para a direita ou Enter | Avança um passo. |
| **Anterior** | Seta para a esquerda | Volta um passo. Não aparece no primeiro. |
| **Concluir** | Seta para a direita ou Enter | Encerra o tour no último passo. |
| O X, **Encerrar o tour** | Esc | Encerra o tour antes do fim. |

**1 de 8** mostra o passo atual. Cliques fora do cartão não têm efeito durante o tour. O ponto de interrogação do cartão, ou F1, abre este manual.

Os passos 1 a 4 explicam uma comparação: o resultado, as duas pontuações, o teste exato e o mapa de respostas. O passo 5 abre uma resposta. O passo 6 mostra **Testar de novo**. Os passos 7 e 8 mostram o formulário de um novo snapshot e o que ele informa antes de qualquer envio.

Depois de **Concluir**, o formulário de um novo snapshot fica aberto, com o que você já tinha preenchido. O exemplo é fechado, e o snapshot e a [referência](#baseline) anteriores voltam. Se você encerrar o tour antes do fim, volta à página em que estava. Se não havia nada aberto nem salvo, o exemplo continua aberto.

O tour não cria nenhum snapshot seu nem dá permissão para enviar perguntas a um modelo. Cada vez que começa, ele salva dois arquivos pequenos na pasta `examples` da [pasta de dados](#data-folder).

Se você encerrar o tour antes do fim e o formulário de um novo teste estava aberto, volta ao snapshot, e não ao formulário. O tour não pode começar enquanto uma execução iniciada por você está em andamento. Soltar um arquivo na janela encerra o tour e abre o arquivo.

O terminal não tem tour. `modelshot demo` cria o mesmo exemplo simulado e indica o que executar em seguida.

### Primeiros passos

Uma lista com quatro tarefas introdutórias no alto da página Snapshots. Cada item é marcado quando você o conclui.

| Passo | O que faz | Quando é concluído |
| --- | --- | --- |
| **Fazer o tour** | Inicia o [tour guiado](#guided-tour). | Você chegou ao fim e selecionou **Concluir**. |
| **Criar um snapshot** | Nada mais a fazer. A lista só aparece depois do primeiro snapshot. | Um snapshot foi salvo. |
| **Testar de novo** | Abre o formulário que repete o snapshot mais novo. Nenhuma pergunta é enviada até você iniciar a execução ali. | Um snapshot salvo é um [novo teste](#recheck), inclusive de um agendamento ou de um terminal. |
| **Escrever suas próprias perguntas** | Abre a página de um [novo benchmark](#new-benchmark). | Você salvou um benchmark que escreveu ou editou no aplicativo. |

Um texto como **2 de 4 concluídos** mostra quantos passos foram concluídos. Eles continuam na lista, mas não podem ser selecionados. Um benchmark apenas importado ou baixado não conta como perguntas próprias.

A lista aparece enquanto há de um a cinco snapshots salvos. Ela some quando os quatro passos estão concluídos ou com o sexto snapshot.

Para ocultá-la antes, selecione **Ocultar**. Isso não muda mais nada. Para mostrá-la de novo, abra [Configurações](#settings-page) e ative **Primeiros passos** em **Para começar**, ou use [Restaurar padrões](#restore-defaults).

No terminal, os mesmos passos são `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### Visão geral da interface

A barra lateral abre as páginas do aplicativo. A área principal mostra a página atual, com o título e as ações no alto.

A barra lateral contém, de cima para baixo:

| Item | O que abre |
| --- | --- |
| **Novo snapshot** | O formulário de um [novo snapshot](#new-snapshot). |
| **Pesquisar…** | A pesquisa de páginas, opções, snapshots e respostas. Veja [Pesquisa](#search). |
| **Snapshots** | Seus resultados salvos. Veja [Página Snapshots](#snapshots-page). |
| **Benchmarks** | As listas de perguntas. Veja [Página Benchmarks](#benchmarks-page). |
| **Agendamento** | Repetições em um intervalo definido. **Ativo**, ao lado, indica que há um [agendamento](#active-schedule). Uma contagem como **3/12** mostra as respostas da execução em andamento. |
| **Marketplace** | Benchmarks compartilhados por outras pessoas. Veja [Página Marketplace](#marketplace-page). |
| **Recentes** | Até sete dos snapshots mais novos, ou menos em uma janela baixa. |
| **Manual** | Este manual. Selecione de novo para fechá-lo. Veja [Ajuda contextual](#contextual-help). |
| **Configurações** | Tamanho do texto, cores e outras opções. Veja [Página Configurações](#settings-page). |
| **Ferramentas** | Um menu para arquivos, o tour e outras ações. Veja [Menu Ferramentas](#tools-menu). |

As setas ao lado do nome Modelshot servem para [voltar e avançar](#back-and-forward) entre as telas.

Em **Recentes**, selecione um snapshot para abri-lo. O que está aberto aparece em primeiro lugar quando é mais antigo ou quando seu arquivo está em outra pasta. Um marcador indica a [referência](#baseline). A idade fica à direita, como **agora**, **5 min** para minutos, **3 h** para horas, **2 d** para dias ou **1 a** para anos. Pare o ponteiro sobre uma linha para ver o benchmark, o provedor e a hora exata em UTC.

Em uma janela estreita, a barra lateral vira uma faixa de ícones. Isso acontece quando sobram menos de 940 pontos para a janela, sem contar este manual ao lado da página. Um ponto é uma unidade que cresce com o tamanho do texto, por isso um texto maior exige uma janela mais larga. Pare o ponteiro sobre um ícone para ver o nome e o atalho dele. Uma bolinha indica um agendamento ativo, e dos snapshots recentes só aparece o que está aberto. Quando ela mostra os nomes, você também pode recolhê-la, com o botão ao lado do nome Modelshot ou com Ctrl+B. Veja [Barra lateral](#sidebar).

Para ampliar ou reduzir a interface, segure Ctrl e pressione `+` ou `-`. Veja [Tamanho do texto](#text-size). Em um Mac, use Command onde este manual indica Ctrl. Veja também [Atalhos de teclado](#keyboard-shortcuts).

As mensagens aparecem em lugares fixos:

- Problemas e avisos ficam acima da página, e confirmações, no canto inferior direito. Eles continuam visíveis até você selecionar o X, **Fechar**, ou fazer outra coisa. Depois de salvar um arquivo, **Mostrar na pasta**, na confirmação, abre a pasta em que ele está.
- Se as opções salvas não puderem ser lidas na abertura, um aviso oferece **Manter arquivo antigo e restaurar padrões**. Veja [Preferências danificadas](#damaged-preferences).

Uma execução que você inicia ocupa o lugar da página. Até ela terminar, só **Manual** e o botão que recolhe a barra funcionam na barra lateral, e a maioria dos atalhos fica desativada. Veja [Andamento da execução](#run-progress). Uma execução agendada ocorre em segundo plano, sem mudar a página em que você está.

No terminal, `modelshot --help` lista os comandos. Eles usam os mesmos arquivos que o aplicativo.

### Voltar e avançar

Volta à tela anterior ou avança de novo para a seguinte. Os resultados abrem na mesma aba, com o mesmo filtro e a mesma resposta, e um formulário mantém o que você digitou.

| Meio | Voltar | Avançar |
| --- | --- | --- |
| Setas ao lado do nome Modelshot | Seta para a esquerda | Seta para a direita |
| Teclas | Alt+seta para a esquerda | Alt+seta para a direita |
| Mouse com botões laterais | Botão lateral traseiro | Botão lateral dianteiro |

Em um Mac, use Command em vez de Alt. Enquanto você digita em um campo, essas teclas movem o cursor. Os botões do mouse e as setas continuam funcionando, assim como as teclas Voltar e Avançar que alguns teclados têm.

- Outra página, outro snapshot, outro benchmark, outra aba ou outra seção do manual é um passo. Um filtro, uma resposta ou uma pesquisa não é.
- Voltar nunca inicia nem repete uma execução e nunca restaura uma autorização. Um formulário que reaparece precisa das autorizações de novo, e a revisão antes de uma execução não é um passo.
- Um rascunho de benchmark com alterações continua aberto até você salvar ou descartar.
- Sobre o manual, ao lado de uma página ou por cima dela, os botões laterais levam à seção anterior e à seguinte do manual, também durante uma execução. Ao lado de uma página, quando não resta seção nesse sentido, eles mudam de página, exceto durante uma execução.
- Fora isso, nada acontece durante uma execução iniciada por você nem enquanto uma caixa de diálogo, a pesquisa, o tour ou o formulário **Revisar resposta** está aberto. Um menu ou painel pequeno aberto, como o de **Exportar relatório**, se fecha.
- Os últimos 50 passos são mantidos até você fechar o aplicativo.

No terminal, não há páginas nem um comando para isso.

### Pesquisa

Pesquisa páginas, configurações, snapshots, modelos, benchmarks e respostas. Digite algumas letras e pressione Enter para abrir o resultado selecionado.

Selecione **Pesquisar…** na barra lateral ou pressione Ctrl+K ou Ctrl+F. Em um Mac, use Command em vez de Ctrl. Uma lista com um campo de texto é aberta sobre a página. Com o campo vazio, ela mostra as páginas, todos os snapshots salvos, as ações comuns, os temas de cores e a barra lateral. Conforme você digita, ficam só os itens correspondentes, e os nomes que contêm suas palavras vêm primeiro.

| Grupo | O que contém |
| --- | --- |
| **Ir para** | Todas as páginas, uma comparação e este manual. |
| **Configurações** | As opções de um snapshot, de um agendamento e da página de configurações. Com um snapshot aberto, também **Testar de novo**, **Compartilhar**, **Exportar relatório** e as partes do resultado. |
| **Snapshots salvos** | Todos os snapshots da lista **Snapshots**, do mais novo ao mais antigo, com benchmark, provedor e idade. |
| **Modelos salvos** | Os modelos que você salvou na lista. Veja [Modelos salvos](#saved-models). |
| **Perfis de configurações** | Seus grupos de opções salvos. Veja [Perfis de configurações](#settings-profiles). |
| **Benchmarks** | Os incluídos no aplicativo e os da sua biblioteca. |
| **Ações** | Ações como **Novo benchmark**, **Abrir snapshot…** e **Reconstruir índice**. |
| **Aparência** | **Tema claro**, **Tema escuro** e **Tema do sistema**, aplicados imediatamente, e **Recolher barra lateral** ou **Expandir barra lateral**. |
| **No manual** | Até cinco seções deste manual que contêm o texto digitado. Uma pergunta inteira também funciona. Digite pelo menos três letras. |
| **Respostas no snapshot aberto** | Até 50 respostas que contêm suas palavras. Digite pelo menos duas letras. |

Digite parte de um nome. Se houver várias palavras, todas precisam corresponder ao nome ou ao texto cinza ao lado dele. As configurações e a página **Agendamento** também são encontradas por palavras relacionadas: “dinheiro” encontra **Parar após gasto informado (USD)**. **Nada encontrado.** significa que nenhuma linha contém todas as palavras.

O que acontece ao selecionar uma linha:

- Uma página ou um snapshot é aberto. Uma ação é executada, como no menu correspondente.
- Uma configuração é mostrada na página dela, que rola até a opção e a destaca por um momento. O valor não muda.
- Uma configuração que não se aplica traz o motivo em cinza, como **Simulação (offline) não envia solicitações.** Selecioná-la leva à opção que precisa ser mudada primeiro.
- Uma resposta é aberta com suas palavras destacadas.

A pesquisa de respostas abrange as perguntas, as respostas esperadas e as respostas do modelo no último snapshot aberto. Em uma comparação, inclui também o que a execução anterior respondeu às perguntas feitas nas duas execuções. As respostas de outros snapshots salvos não são pesquisadas.

Use as setas para cima e para baixo para percorrer a lista e Enter para abrir a linha marcada. Esc, ou um clique fora da lista, fecha a pesquisa sem fazer nada.

A pesquisa funciona só neste computador. Ela nunca envia uma pergunta a um modelo e nunca autoriza uma execução. Ela não abre enquanto uma execução iniciada por você está em andamento nem enquanto outra caixa de diálogo está aberta. Para pesquisar só neste manual, use o campo **Pesquisar no manual**, dentro dele.

No terminal, `modelshot find SNAPSHOT WORDS` pesquisa nas respostas de um snapshot, `modelshot history --search WORDS` nos snapshots, `modelshot benchmark list --search WORDS` nos benchmarks e `modelshot manual WORDS` neste manual.

### Ajuda contextual

Cada controle documentado neste manual tem um link para a seção correspondente. Abrir a ajuda não aciona o controle.

Há três formas de abrir a ajuda:

- Selecione o ponto de interrogação ao lado de uma opção ou de um título para abrir a seção correspondente. Pare o ponteiro sobre ele para ler um resumo.
- Segure Ctrl, ou Command em um Mac, por um momento. Tudo o que tem uma seção na tela ganha um contorno, e uma etiqueta como **Manual: Provedor** mostra o nome da seção sob o ponteiro. Com a tecla pressionada, clique para abri-la. O controle em si não é acionado, por isso você pode consultar **Criar snapshot** sem iniciar uma execução.
- Pressione F1 para abrir a seção do controle em foco ou, se não houver, a da página. A tecla Tab move o foco de um controle para o próximo, e um contorno mostra onde ele está.

Em uma janela larga, a partir de cerca de 1.160 pontos, o manual abre ao lado da página, que continua utilizável. Em uma mais estreita, ele cobre a página. Clique fora dele para fechá-lo. Nos dois casos, o formulário mantém tudo o que você digitou ou selecionou. Um ponto é uma unidade que cresce com o tamanho do texto.

Para ler o manual inteiro, selecione **Manual** na barra lateral. Ele abre no começo, ou na última seção aberta, e ocupa o lugar da página, com o sumário à esquerda. Durante uma execução iniciada por você, ele fica ao lado dela. Ao ser fechado, a página volta como estava.

| Controle do manual | O que faz |
| --- | --- |
| **Pesquisar no manual** | Encontra as seções que contêm todas as suas palavras. Também aceita uma pergunta ou o texto de uma mensagem. Enter abre o melhor resultado. |
| **Sumário** | Mostra a lista de todas as seções. |
| **Voltar** | Volta à seção anterior. Aparece depois que você segue um link. |
| **Ler o manual inteiro** | Abre o manual na página inteira. |
| **Ler ao lado da página** | Volta a mostrá-lo em um painel ao lado da página. |
| **Salvar como PDF…** | Salva o manual inteiro em um arquivo para imprimir ou compartilhar. |
| **Fechar o manual** | Fecha o manual. Esc faz o mesmo, e F1 também, se o manual cobrir a página. |

**Ler o manual inteiro** e **Salvar como PDF…** não aparecem enquanto uma execução está em andamento ou enquanto o manual cobre um painel como **Revisar resposta**.

O manual faz parte do aplicativo e funciona sem rede. Os links para sites não são abertos: o Modelshot copia o endereço, e você o cola no navegador.

Para os termos, veja [Glossário](#glossary). Para erros, veja [Solução de problemas](#troubleshooting).

No terminal, `--help` depois de um comando explica as opções dele, e `modelshot manual WORDS` mostra uma seção deste manual.

### Fechar o Modelshot

O Modelshot pede confirmação se o fechamento for encerrar uma execução ou um agendamento, ou descartar um benchmark ou uma revisão que não foi salva, ou uma publicação, uma avaliação ou uma denúncia que não foi enviada. Caso contrário, fecha imediatamente.

A caixa de diálogo **Fechar o Modelshot?** lista tudo o que seria encerrado ou perdido.

- **Manter aberto** volta à página em que você estava, sem mudar nada. Esc faz o mesmo.
- **Fechar** descarta o que a caixa lista e fecha a janela. Fechar a janela uma segunda vez faz o mesmo, desde que a pergunta esteja na tela há pelo menos dois segundos e meio. Um clique duplo no X não vale como resposta, nem uma tecla mantida pressionada.

Em um Mac, **Encerrar** e Command+Q fecham o Modelshot sem essa pergunta, assim como encerrar a sessão. Um benchmark não salvo abre de novo na próxima vez que você iniciar o Modelshot sem um arquivo, e as respostas que uma execução já tinha recebido podem ser [recuperadas](#interrupted-damaged-and-duplicate-files). O resto se perde.

**Um agendamento ativo.** Um agendamento só funciona enquanto o Modelshot está aberto. A caixa informa o que seria encerrado, por exemplo **Isso encerra o agendamento. Restam 7 execuções.** Os snapshots já criados continuam salvos. Para continuar outro dia, configure o [agendamento](#schedule) de novo.

**Uma execução em andamento.** A caixa mostra **Isso encerra a execução. As respostas que já chegaram são salvas.** ou, para uma execução agendada, **Isso encerra o agendamento e a execução em andamento.** Depois de **Fechar**, o título muda para **Fechando o Modelshot**, e a janela se fecha sozinha quando a solicitação em andamento termina e a resposta dela é salva. Enquanto isso:

- **Manter aberto** deixa a janela aberta, mas a execução e o agendamento já foram encerrados.
- **Fechar agora** não aguarda essa resposta. Use este botão se um servidor não responder. As respostas anteriores a ela podem ser recuperadas na próxima abertura. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se não for possível salvar as respostas, a janela continua aberta e informa o motivo.

**Uma revisão que você não salvou.** A caixa mostra **Sua revisão de uma resposta ainda não foi salva.** Para salvá-la, selecione **Manter aberto** e termine a [revisão](#review-an-answer).

**Um benchmark que você não salvou.** A caixa mostra o nome dele, por exemplo **Seu benchmark “Capitais” ainda não foi salvo.** Isso inclui o texto da página [Importar de uma planilha](#import-from-a-spreadsheet) que você não adicionou. Para salvá-lo, selecione **Manter aberto** e abra **Benchmarks**, onde o rascunho continua aberto.

**Uma publicação que você não enviou.** A caixa mostra **Você tem uma publicação não enviada.** Para enviá-la, selecione **Manter aberto** e volte a [Publicar benchmark](#publish-a-benchmark), onde o formulário está como você o deixou. **Fechar** descarta o que você escreveu ali. O benchmark em si continua na sua biblioteca.

**Uma avaliação ou denúncia não enviada.** A caixa mostra **Você tem uma avaliação não enviada.** ou **Você tem uma denúncia não enviada.** A página desse benchmark no marketplace guarda o texto até a janela ser fechada. O mesmo vale para um motivo que um [moderador](#moderation-page) não enviou.

> Se você fechar a janela durante uma execução com um provedor na nuvem, uma solicitação já enviada ainda pode terminar e gerar custos.

O que fica e o que se perde:

- Snapshots, benchmarks salvos, configurações, tamanho do texto e a [referência](#baseline) fixada continuam disponíveis na próxima abertura.
- O que você digitou no formulário de um snapshot se perde, exceto as opções principais, se você as salvou com [Salvar como padrão](#save-defaults).
- As permissões de execução sempre terminam. O mesmo vale para uma chave de API que você não salvou como descrito em [Salvar uma chave](#remember-a-key).

Se o computador ou o aplicativo parar durante uma execução sem ser fechado normalmente, as respostas que já tinham chegado de um provedor ou de um servidor local são mantidas. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

No terminal, Ctrl+C encerra uma execução depois da solicitação em andamento e salva as respostas. Pressionado duas vezes, encerra o programa imediatamente, e a última linha informa o que foi salvo.

### Glossário

Definições dos termos usados no aplicativo e neste manual. Os termos com link têm uma seção própria.

| Termo | Definição |
| --- | --- |
| [Agendamento](#schedule) | Novos testes em um intervalo definido. |
| Arquivo de recuperação | As respostas salvas de uma execução que não terminou. |
| [Benchmark](#benchmarks-page) | Uma lista de perguntas com as respostas esperadas. |
| [Biblioteca](#your-library) | Os benchmarks salvos neste computador. |
| Categoria, habilidade | Rótulos que agrupam as perguntas nos resultados. |
| [Cobertura](#graded-coverage) | Quantas das respostas planejadas têm nota. |
| Com nota, sem nota | Resposta com pontos atribuídos, ou não. |
| Critério | Uma regra da nota, que vale um ponto. |
| [Critérios de avaliação](#grading-method) | As regras para dar nota a uma resposta. |
| [Endpoint](#server-address) | O endereço que recebe as solicitações. |
| [Esforço de raciocínio](#reasoning-effort) | Quanto alguns modelos raciocinam antes de responder. |
| Execução | Uma passagem pelas perguntas. |
| [Família](#question-versions) | Uma pergunta em uma ou mais variantes. |
| Fixar | Definir um snapshot como referência. |
| Grupo | As perguntas repetidas ou as novas. |
| [Índice](#rebuild-index) | Uma lista dos snapshots que pode ser reconstruída. |
| [Intervalo](#interval) | O tempo entre as execuções agendadas. |
| [Intervalo de 95%](#interpreting-score-changes) | Uma faixa estimada para uma variação. |
| [Juiz](#ai-judge) | Um modelo que dá nota a respostas em texto livre. |
| Mais recente | O snapshot comparado com a referência. |
| [Marketplace](#marketplace-page) | Um site de benchmarks compartilhados. |
| [Modelo salvo](#saved-models) | Um modelo guardado na sua lista. |
| [Nível](#difficulty) | A dificuldade planejada, de 1 a 3. |
| Nota máxima | Todos os pontos obtidos. |
| [Novas](#fresh-score) | Perguntas novas do mesmo tipo (Fresh). |
| [Novo teste](#recheck) | A repetição de um snapshot anterior. |
| [Pasta de dados](#data-folder) | A pasta com tudo o que o Modelshot salva. |
| [Perfil de configurações](#settings-profiles) | Um grupo de opções salvo. |
| Pergunta | O que o modelo precisa responder, com as regras da nota. |
| Ponto | Uma unidade de comprimento que cresce com o tamanho do texto. |
| Pontuação | A proporção média dos pontos obtidos. |
| [Predefinição](#benchmark-size) | Um tamanho incluído no aplicativo, como **Rápido**. |
| [Provedor](#provider) | O serviço ou programa que executa o modelo. |
| [Recálculo de notas](#regrade-offline) | Dar nota de novo às respostas salvas. |
| [Recuperado](#simulated-and-partial-tags) | Salvo a partir de uma execução interrompida. |
| [Referência](#baseline) | O snapshot com que os outros são comparados. |
| [Regras da nota](#grading) | Como uma resposta recebe pontos. |
| [Repetidas](#replay-score) | Perguntas repetidas palavra por palavra (Replay). |
| [Resposta esperada](#evidence-for-one-answer) | A resposta certa, já conhecida. |
| [Revisão de uma resposta](#review-an-answer) | Uma nota que você dá a uma resposta. |
| [Revisão humana](#review-an-answer) | Uma nota dada por uma pessoa. |
| [Seed](#seed) | O número que decide quais perguntas são geradas. |
| Servidor local | Um programa neste computador que executa modelos. |
| [Simulação](#simulated-and-partial-tags) | Respostas predefinidas, sem um modelo real. |
| Snapshot | Uma execução salva, com as notas. |
| [Só formato](#right-answers-in-the-wrong-format) | Conteúdo certo no formato errado. |
| [Status](#response-statuses) | O que aconteceu com uma solicitação. |
| [Tentativa](#attempts-per-task) | Uma de várias respostas à mesma pergunta. |
| [Teste exato, p](#interpreting-score-changes) | A probabilidade de o acaso produzir uma divisão pelo menos tão desigual. |
| [Variante](#question-versions) | Uma das formas de uma pergunta em uma família. |

## Snapshots salvos

### Página Snapshots

Lista todos os snapshots salvos neste computador, do mais novo ao mais antigo, com as pontuações das perguntas repetidas e das novas. Selecione uma linha para abrir o snapshot.

Sem snapshots salvos, a página de boas-vindas aparece no lugar da lista. Veja [Início rápido](#quickstart).

No alto da página:

| Controle | O que faz |
| --- | --- |
| **3 neste computador** | Mostra o total de itens da lista. Pare o ponteiro sobre o texto para ver a pasta. |
| **Pesquisar snapshots** | Procura o texto nos nomes de modelos, provedores e benchmarks. Se não houver resultados, **Limpar pesquisa** volta a mostrar a lista. |
| O ícone de pasta | Abre um arquivo de qualquer pasta. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Comparar** | Mostra dois snapshots lado a lado. Veja [Comparar dois snapshots](#compare-two-snapshots). |
| **Novo snapshot** | Abre o formulário de um snapshot. O botão só aparece aqui enquanto a barra lateral mostra ícones. |

Abaixo ficam os avisos sobre [arquivos incompletos ou danificados](#interrupted-damaged-and-duplicate-files), a lista de [primeiros passos](#first-steps), o [histórico de pontuações](#score-history) e as linhas, agrupadas em **Últimas 24 horas**, **Últimos 7 dias**, **Últimos 30 dias** e **Mais antigos**. A [referência](#baseline), o snapshot com que os outros são comparados, tem um grupo próprio no alto. Ele se chama **Referência, de outra pasta** quando o arquivo dela não é um dos salvos, e **Referência, o arquivo não está mais aqui** quando o arquivo não existe mais.

Cada linha mostra:

- Um símbolo para a origem das respostas. Duas letras representam um provedor, como **An** para Anthropic ou **Ol** para Ollama. Um computador representa qualquer outro servidor local; um frasco, uma simulação; e uma folha, respostas importadas.
- O nome do modelo, com as etiquetas **Simulação**, **Parcial** ou **Recuperado** quando se aplicam. Veja [Etiquetas Simulação e Parcial](#simulated-and-partial-tags).
- O benchmark, o provedor e a idade, ou a data depois de 30 dias. Pare o ponteiro sobre eles para ver a hora exata em UTC, que pode ser diferente da hora local.
- As pontuações **Repetidas** e **Novas**. Em uma janela larga, uma pequena barra mostra a mesma pontuação. O texto **6/6 com nota** conta as respostas em que ela se baseia. Se faltam respostas, a contagem vem primeiro, como **4/6 com nota**, com a pontuação delas embaixo. Um traço significa que o snapshot não tem perguntas desse tipo.

No fim de uma linha, o marcador fixa o snapshot como referência, e o marcador preenchido o desafixa. As duas setas, **Comparar com a referência**, aparecem nas outras linhas quando há uma referência.

O aplicativo não exclui snapshots. Para remover um, abra-o, selecione **Detalhes** e veja o caminho ao lado de **Arquivo**. Exclua esse arquivo manualmente, e o snapshot sai da lista.

> O Modelshot não pode recuperar um arquivo excluído. Guarde uma cópia se talvez precisar dele de novo.

No terminal, `modelshot history` lista os snapshots e `modelshot inspect SNAPSHOT` mostra um deles.

### Abrir arquivo de snapshot

Abre um arquivo de snapshot de qualquer pasta, como um backup ou um arquivo recebido de um colega. O arquivo é lido, mas não modificado.

Para abrir um arquivo, use uma destas opções:

- **Abrir snapshot…** em **Ferramentas**, ou Ctrl+O. Em um Mac, pressione Command+O.
- O ícone de pasta na [Página Snapshots](#snapshots-page) ou **Abrir arquivo de snapshot…** na página de boas-vindas.
- Soltar o arquivo na janela. Se você soltar vários, só o primeiro é aberto. Em uma sessão Wayland no Linux, a janela não recebe arquivos soltos nela.
- Iniciar o aplicativo com o caminho do arquivo, como nesta linha de terminal.

```sh
modelshot-desktop before.modelshot
```

A caixa de seleção começa na pasta `snapshots` e mostra arquivos de todos os tipos. Os arquivos de snapshot costumam terminar em `.modelshot`. Um arquivo que termina em `.modelshot-pack` é um benchmark, não um snapshot. Ele pode ser selecionado ou solto da mesma forma e é aberto na página **Benchmarks**. Veja [Importar um benchmark](#import-a-benchmark).

Antes de mostrar o conteúdo, o Modelshot verifica se o arquivo está íntegro e recalcula as notas automáticas a partir das respostas salvas. Nada é enviado, e nenhum programa contido no arquivo é executado. Se uma verificação falhar, uma mensagem acima da página informa o motivo, e o que estava aberto continua aberto. O tamanho máximo é 64 MiB. Veja [Um arquivo não abre](#a-file-does-not-open).

Uma verificação bem-sucedida significa que o arquivo está íntegro e que as notas correspondem às respostas. Ela não prova quem criou o arquivo nem que um modelo deu de fato essas respostas.

O snapshot é aberto em **Este snapshot**. Se você usar a caixa de seleção com uma comparação na tela, o arquivo passa a ser o snapshot mais recente dessa comparação.

O arquivo fica onde está e não é adicionado à lista **Snapshots**. Para incluí-lo na lista, copie-o para a pasta `snapshots` da [pasta de dados](#data-folder), com um nome que não esteja em uso e que termine em `.modelshot`.

Não é possível soltar um arquivo enquanto uma execução iniciada por você está em andamento nem enquanto uma [revisão](#review-an-answer) está aberta. Nesse caso, uma mensagem pede que você o solte de novo mais tarde. Uma execução agendada não impede a abertura.

Arquivos da primeira versão do Modelshot são abertos em uma visualização mais simples. Você pode lê-los e exportá-los, mas não testá-los de novo.

No terminal, `modelshot inspect FILE` mostra um arquivo. Os primeiros caracteres de um ID, `latest` e `baseline` também indicam um snapshot.

### Histórico de pontuações

Mostra as pontuações de snapshots comparáveis ao longo do tempo. O gráfico aparece na página Snapshots quando há pelo menos dois snapshots completos que podem ser comparados.

O título traz o modelo e uma contagem como **2 snapshots comparáveis**. A linha contínua com pontos preenchidos é **Repetidas**, a pontuação das perguntas repetidas. A linha tracejada com pontos vazados é **Novas**, a pontuação das perguntas novas. O valor mais recente de cada uma fica à direita. Um benchmark que repete todas as perguntas não tem a linha das novas. Onde as duas pontuações são quase iguais, o ponto vazado vira um anel em volta do preenchido.

A escala vai de 0% a 100%. As datas embaixo são da primeira e da última execução, em UTC.

Pare o ponteiro sobre um ponto para ver as pontuações, quantas respostas têm nota e a hora. Selecione o ponto para abrir o snapshot. Um halo claro indica o que está aberto. O gráfico exige um ponteiro. Com o teclado, abra os mesmos snapshots pela lista abaixo.

Snapshots são comparáveis quando têm em comum o provedor, o modelo, as configurações dele, o benchmark, as perguntas repetidas, o número de tentativas e as regras da nota. Mudar qualquer um desses itens começa uma nova série, mesmo que seja só o tempo limite ou o limite de solicitações. Mudar **Parar após gasto informado (USD)** não.

Ficam fora do gráfico:

- Snapshots parciais e recuperados, porque as respostas ausentes poderiam mover a linha.
- Snapshots criados por uma [revisão](#review-an-answer), por um [modelo juiz](#ai-judge) ou por um [recálculo de notas](#regrade-offline).
- Arquivos da primeira versão do Modelshot.

O gráfico acompanha o snapshot mais novo entre os que não ficam de fora. Se ele for o primeiro do seu tipo, nenhum gráfico aparece, embora outros mais antigos possam formar uma série. Para continuar uma série, faça um [novo teste](#recheck) com as mesmas configurações.

Os pontos são equidistantes, na ordem das execuções. A distância entre dois pontos não mostra quanto tempo passou. Uma linha em queda não prova que o modelo mudou.

No terminal, `modelshot trend` lista as execuções comparáveis do snapshot mais novo, com as duas pontuações e o que mudou de uma execução para outra. `modelshot trend SNAPSHOT` faz o mesmo para outro snapshot.

### Referência

O snapshot com que os outros são comparados. Só uma referência fica fixada de cada vez, e fixá-la não modifica o arquivo.

Escolha um snapshot completo, sem a etiqueta **Parcial**, do modelo que você quer acompanhar. Mantenha a mesma referência enquanto quiser medir a partir do mesmo ponto.

Para fixar um snapshot como referência, use uma destas opções:

- O marcador em uma linha da [Página Snapshots](#snapshots-page) ou no alto de um snapshot aberto.
- A lista **Referência** no título de uma comparação. Veja [Comparar dois snapshots](#compare-two-snapshots).
- O campo **Snapshot a repetir** na página [Agendamento](#schedule). Ele oferece os 12 snapshots mais novos, e **Escolher arquivo…** aceita um de qualquer pasta. Se já houver uma referência, **Escolher outro** mostra essa lista, e **Manter o atual** não muda nada.
- Um [novo teste](#recheck). O snapshot em **Perguntas a repetir** passa a ser a referência quando a nova execução é salva, mesmo que você a tenha parado antes do fim. Se você sair do formulário sem executar, a referência anterior volta.

Um marcador preenchido indica a referência. Para desafixá-la, selecione esse marcador na linha dela em **Snapshots**. O mesmo símbolo no alto de um snapshot aberto só mostra o estado.

Efeitos da referência:

- **Comparar** mostra o snapshot aberto em relação a ela, se os dois fizeram as mesmas perguntas da mesma forma.
- Um novo agendamento repete as perguntas dela. Um agendamento ativo continua com o snapshot com que começou.
- O formulário de um novo snapshot mantém o que você preencheu. Uma permissão de execução dada ali é retirada.

**Executar exemplo offline** usa uma referência própria. Ela deixa de valer quando você abre outro snapshot ou outra página da barra lateral, e a sua volta, se havia uma.

Mensagens sobre a referência:

| Mensagem | O que significa |
| --- | --- |
| **Referência fixada. Abra outra execução para comparar ou inicie um novo teste.** | Ela está salva e volta na próxima abertura do aplicativo. |
| **Fixada para esta sessão. Ao reiniciar, só snapshots pessoais voltam a ficar fixados.** | O arquivo não está na lista de snapshots salvos, por isso só é a referência até você fechar o aplicativo. Na próxima abertura, não haverá nenhuma. |
| **Referência PARCIAL fixada. Respostas ausentes podem distorcer as comparações.** | Algumas respostas não têm nota. Um snapshot completo é uma escolha melhor. |
| **O arquivo do snapshot fixado não foi encontrado ou foi alterado, por isso nenhum snapshot está fixado agora. Escolha uma referência em Snapshots.** | O arquivo foi movido, excluído ou alterado desde a última abertura. Fixe outro. |
| **A referência foi alterada no terminal ou em outra janela.** | Esta janela agora tem a mesma referência, ou nenhuma se ela foi desafixada lá. Um formulário de novo snapshot ou de agendamento mantém a anterior até você sair dele. |

Um arquivo da primeira versão do Modelshot pode ser fixado, mas suas perguntas não podem ser repetidas. Para um novo teste ou um agendamento, escolha um snapshot mais novo.

No terminal, `modelshot baseline SNAPSHOT` fixa um snapshot, `modelshot baseline` mostra qual está fixado e `modelshot baseline --clear` o desafixa. A referência é a mesma do aplicativo, e uma janela aberta se atualiza sozinha. Se você fixar outra ali durante uma execução da janela, o resultado continua sendo comparado com o snapshot que a execução repetiu.

### Etiquetas Simulação e Parcial

Simulação significa que as respostas são predefinidas e nenhum modelo foi consultado. Parcial significa que algumas respostas planejadas não têm nota.

As etiquetas ficam ao lado do nome do modelo em listas, em formulários e no alto de um resultado. Em uma comparação, uma etiqueta aparece quando vale para pelo menos um dos dois snapshots. Pare o ponteiro sobre ela para ver o significado.

**Simulação**

As respostas são predefinidas e vêm do provedor **Simulação** ou do exemplo offline. Elas não medem um modelo real. Um snapshot simulado não pode ser comparado com um real.

**Parcial**

Algumas respostas planejadas estão ausentes ou sem nota. Os motivos mais comuns são:

- Solicitações falharam, esgotaram o tempo limite, foram recusadas ou tiveram a resposta truncada. Veja [Status das respostas](#response-statuses).
- A execução foi encerrada antes do fim ou atingiu o limite de solicitações ou a parada por gasto.
- Uma resposta importada ficou vazia.
- Uma resposta em texto livre aguarda uma nota sua ou de um modelo juiz. Veja [Revisar uma resposta](#review-an-answer).
- Um programa escrito pelo modelo foi salvo sem ser executado ou esgotou o tempo. Veja [Execução de código](#code-execution).

Uma resposta ausente nunca conta como errada. Ela fica fora da pontuação, por isso uma pontuação parcial pode parecer melhor ou pior do que seria a completa. Antes de confiar no número, confira a contagem ao lado, como **4/6 com nota**. Veja [Cobertura das notas](#graded-coverage).

Para encontrar as lacunas, abra o snapshot e selecione **Respostas** e depois **Sem nota**. O Modelshot não consegue enviar só as perguntas que faltam. Se houve falhas de solicitações, resolva a causa primeiro. Depois faça um novo teste da referência ou, se ainda não houver uma, crie um novo snapshot.

**Recuperado**

O snapshot foi montado a partir de uma execução interrompida, e todas as respostas têm nota. Você pode lê-lo e compará-lo como qualquer outro. Se faltam notas, a etiqueta é **Parcial**.

Snapshots parciais e recuperados não aparecem no [histórico de pontuações](#score-history).

No terminal, as listas e os resultados trazem as palavras `SIMULATED` e `PARTIAL` nos mesmos lugares.

### Arquivos interrompidos, danificados e duplicados

Avisos no alto da página Snapshots listam os arquivos que exigem atenção. O Modelshot não exclui nenhum deles.

**Uma execução foi interrompida**

O aplicativo ou o computador parou durante uma execução. O arquivo indicado abaixo do aviso, que termina em `.pending`, contém todas as respostas salvas até então. Só execuções com um provedor na nuvem ou com um servidor neste computador deixam um arquivo assim.

Selecione **Recuperar offline**. Isso não envia nenhuma solicitação. As respostas salvas viram um snapshot, que é aberto, em geral com a etiqueta **Parcial**. A primeira pergunta sem resposta recebe o status **Interrompida**, porque essa solicitação pode ter sido cobrada. As outras ficam como **Canceladas**, porque nunca foram enviadas. O arquivo original vai para a pasta `recovered` da [pasta de dados](#data-folder), e uma mensagem mostra o caminho.

Se não funcionar, uma mensagem informa o motivo:

| Mensagem | O que significa |
| --- | --- |
| **Esta execução não está mais pendente. Ela terminou ou foi recuperada em outra janela, e a lista foi atualizada.** | Não há mais nada a fazer. |
| **Esta execução ainda está em andamento. Aguarde o fim dela ou pare-a.** | Ela está em andamento em outra janela ou em um terminal. |
| **Não é possível ler as respostas deste arquivo.** | O arquivo está danificado ou foi criado por uma versão mais nova do Modelshot. Ele fica onde está. Atualize o Modelshot ou mova o arquivo. |

**Snapshot inválido**

Não foi possível verificar o arquivo, por isso ele fica fora da lista e continua onde está. Ele pode estar truncado, ter sido editado manualmente, ter mais de 64 MiB ou ter sido gravado por uma versão mais nova. O Modelshot também recusa um arquivo que contém uma chave de provedor definida no ambiente deste computador, isto é, nas configurações do sistema ou do terminal.

Pare o ponteiro sobre o nome do arquivo para ver o caminho completo. [Abra o arquivo](#open-a-snapshot-file) para ver o motivo exato e substitua-o pela cópia de um backup, se houver uma.

**Arquivos duplicados contados uma só vez**

Dois ou mais arquivos contêm o mesmo snapshot. A lista o mostra uma vez, e o número entre parênteses conta as cópias a mais. Abra a linha para ver os caminhos. Você pode manter ou excluir as cópias.

**Índice indisponível. Lendo os arquivos locais diretamente.**

A lista continua funcionando, mas pode demorar mais para carregar. Seus snapshots não são afetados. Veja [Reconstruir índice](#rebuild-index).

Os avisos são atualizados quando você move, substitui ou exclui um desses arquivos.

No terminal, `modelshot history` lista esses arquivos, e `modelshot recover FILE` salva as respostas de uma execução interrompida.

## Criar um snapshot

### Novo snapshot

Executa um benchmark em um modelo e salva as perguntas, as respostas e as pontuações em um snapshot. No formulário, você seleciona o modelo, o benchmark e as configurações das solicitações.

Abra a página com **Novo snapshot** na barra lateral ou com Ctrl+N. Em um Mac, use Command em vez de Ctrl. Na primeira abertura, **Simulação**, **Todas corretas** e **Rápido** já estão selecionados, por isso você pode criar um snapshot sem conta, sem rede e sem custo.

O formulário tem estas partes:

- **Modelo** define quem responde. Veja [Provedor](#provider) e [Identificador do modelo](#model-identifier).
- **Benchmark** define as perguntas. Veja [Tamanho do benchmark](#benchmark-size).
- **Configurações avançadas** contém todo o resto. Para um primeiro snapshot, pode ficar fechada. Veja [Configurações avançadas](#advanced-settings).
- **Revisar perguntas** mostra todas as perguntas antes do envio. Com um provedor na nuvem ou um servidor local e um benchmark incluído no aplicativo, elas aparecem na página seguinte. Veja [Perguntas de uma execução](#questions-in-a-run).

O painel ao lado do formulário, ou abaixo dele em uma janela estreita, resume suas escolhas.

- O número grande conta as perguntas. As células preenchidas são perguntas que **se repetem a cada teste**. As células vazias são perguntas **novas a cada teste**. As respostas às perguntas repetidas podem ser comparadas uma a uma. As outras mostram se um resultado também vale para perguntas que o modelo ainda não recebeu.
- Abaixo das células, você vê quem recebe as perguntas. Veja [Dados enviados aos provedores](#data-sent-to-providers).
- Com algumas opções, aparece aqui uma caixa de seleção para programas escritos pelo modelo. Veja [Execução de código](#code-execution).

O botão no fim do painel depende do provedor:

| Provedor | Botão | O que faz |
| --- | --- | --- |
| Simulação | **Criar snapshot** | Executa imediatamente, neste computador |
| Nuvem, Ollama ou Servidor local | **Revisar snapshot** | Abre a página de revisão. Nenhuma pergunta é enviada por enquanto. |
| Importação de respostas | **Preparar folha de respostas…** e **Importar respostas…** | Veja [Importação de respostas](#manual-import) |

Se o botão estiver cinza, uma linha perto dele informa o que falta:

- **Digite um identificador de modelo para continuar.** O nome do modelo está vazio.
- **Digite o nome de um modelo em vez de uma chave de API para continuar.** Sua chave está no campo do nome.
- **Digite o nome de um modelo para importar respostas.** A importação exige um nome para identificar as respostas.
- **Corrija o problema acima para continuar.** A caixa vermelha explica o problema.
- Uma frase em vermelho indica uma configuração que não pode ser usada, por exemplo uma temperatura acima de 2.

Para obter as primeiras respostas reais de um provedor na nuvem:

1. Selecione o provedor em **Nuvem** e cole a chave em **Chave de API**. Veja [Chave de API](#api-key).
2. Selecione **Carregar modelos** e escolha um modelo da lista. Veja [Lista de modelos](#model-list).
3. Mantenha **Rápido** e selecione **Revisar snapshot**.
4. Digite um número pequeno, como 2, em [Máx. de solicitações](#max-requests), dê sua autorização e inicie. O snapshot fica **Parcial**, mas mostra com pouco gasto se a chave, o modelo e a conexão funcionam.
5. Crie um snapshot sem esse limite e use-o para os testes posteriores.

Com **Ollama** ou **Servidor local**, inicie antes esse programa. O resto é igual, mas sem chave.

Um snapshot simulado não pode ser comparado com um real, por isso o primeiro snapshot real começa uma série separada. Se você tentar agendar execuções reais a partir de um snapshot simulado, a página Agendamento oferece **Criar esse snapshot**. O botão abre este formulário com o provedor, o modelo e o endereço do servidor que você digitou lá. As outras configurações não são transferidas.

O formulário mantém o que você preencheu enquanto o aplicativo está aberto. Um [novo teste](#recheck) tem um formulário próprio, e **Começar um novo** volta de lá para este, como você o deixou. Para começar com as mesmas opções na próxima abertura, use [Salvar como padrão](#save-defaults).

Quando a execução termina, o resultado é aberto. O arquivo fica na pasta `snapshots` da [pasta de dados](#data-folder). Para medir o modelo mais tarde, selecione **Testar de novo** no resultado. Um segundo snapshot criado por este formulário costuma receber outras perguntas, e nesse caso os dois não podem ser comparados.

No terminal, `modelshot snapshot` cria um snapshot com as suas opções padrão. Cada parte do formulário tem uma opção correspondente.

### Provedor

O serviço ou programa local que executa o modelo. O provedor determina para onde as perguntas são enviadas e se as solicitações podem ser cobradas.

Os provedores em **Nuvem** são serviços online. O formulário os marca com **pode gerar cobranças na sua conta**. Eles exigem uma conta no provedor e uma [chave de API](#api-key).

- **Anthropic**, conhecida pelo Claude, **OpenAI**, conhecida pelo ChatGPT, e **Google Gemini** executam, cada um, os modelos da própria empresa.
- **OpenRouter** repassa a solicitação a um de muitos hosts. O snapshot registra qual deles respondeu, se o OpenRouter informar. O OpenRouter é o único provedor que pode informar o custo de cada solicitação, por isso só com ele é possível usar [Parar após gasto informado (USD)](#stop-after-reported-usd).

**Neste computador** reúne quatro opções que não exigem chave de API:

- **Simulação** produz respostas predefinidas. Nenhum modelo é consultado. Veja [Respostas simuladas](#simulated-responses).
- **Ollama** é um programa à parte que executa modelos no seu computador. Instale-o, baixe um modelo e inicie-o primeiro. O snapshot registra o digest, que identifica o arquivo do modelo, e a quantização, se o Ollama informar o mesmo arquivo antes e depois de uma resposta. Uma pergunta longa e a resposta precisam de mais contexto do que o Ollama costuma dar a um modelo. O Modelshot pede então um contexto maior, e o modelo carregado ocupa mais memória.
- **Servidor local** é qualquer outro programa neste computador com um endpoint compatível com a OpenAI. O Modelshot nunca envia uma chave a ele, por isso um servidor que exige chave não pode ser usado.
- **Importação de respostas** é para respostas que você coleta por conta própria, por exemplo em um chat. Veja [Importação de respostas](#manual-import).

Pare o ponteiro sobre uma opção para ver o que ela significa. Em um novo teste, em um agendamento e durante uma execução, **Simulação** aparece como **Simulação (offline)**. Fora dessas opções, **Servidor local** aparece como **Servidor local compatível com OpenAI**.

Uma chave no fim de uma opção indica que o Modelshot tem uma [chave de API](#api-key) desse provedor. Um cadeado indica que a chave está salva, mas ainda não pode ser lida, por exemplo porque o cofre de senhas está bloqueado. Nenhum dos dois indica que o provedor aceitou a chave.

O Modelshot envia somente texto e não ativa nenhuma ferramenta. Assim, um modelo não pode pesquisar na internet nem executar programas por meio dele.

Ao trocar de provedor, parte do que você preencheu sai do formulário e parte fica:

| Item | O que acontece |
| --- | --- |
| Identificador do modelo, endereço do servidor, prompt do sistema | Pertencem ao provedor para o qual foram digitados. Saem do formulário com ele e voltam quando você o seleciona de novo, enquanto o aplicativo está aberto. |
| Chave de API | Cada provedor tem a sua. Ela não é enviada a nenhum outro e reaparece quando você volta. |
| Autorização para enviar e pagar, permissão para executar código | Retiradas. É preciso dá-las de novo. |
| Benchmark, tentativas, seed, limites, temperatura e as outras configurações | Ficam. |

Um valor mantido pode não servir para o outro provedor. Uma temperatura de 1,5, por exemplo, é alta demais para **Anthropic**, e uma frase em vermelho avisa. Um [perfil de configurações](#settings-profiles) em uso também vale para o próximo provedor, com o prompt do sistema do perfil, se houver um.

As conexões com a nuvem foram testadas com respostas preparadas, não com solicitações pagas. Na primeira execução na nuvem, defina um valor baixo em [Máx. de solicitações](#max-requests).

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Simulação | Um dos oito | Sim | Sim |

No terminal, use `--provider NAME` depois de `modelshot snapshot` ou `modelshot recheck`. Os nomes são `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` e `mock`.

### Chave de API

Autentica as solicitações a um provedor na nuvem. O Modelshot envia a chave somente a esse provedor e nunca a grava em arquivos próprios.

Crie a chave no site do provedor. **Obter chave**, acima do campo, abre a página correspondente no navegador. A assinatura de um serviço de chat nem sempre inclui acesso à API. Crie uma chave separada para o Modelshot, para poder revogá-la sem afetar outras, e defina um limite de gastos no provedor.

Cole-a no campo **Chave de API**, que aparece quando você seleciona um provedor na nuvem. O campo mostra pontos no lugar do texto. Ele também está no formulário de um novo teste ou de um agendamento e na página de revisão. Cada provedor tem sua própria chave.

Uso da chave:

| Lugar | O que o Modelshot faz com a chave |
| --- | --- |
| Memória do aplicativo | Mantém a chave até você selecionar **Remover chave** ou fechar o Modelshot, inclusive depois de uma execução. |
| O provedor a que ela pertence | Envia a chave por uma conexão criptografada com **Carregar modelos**, com Enter no campo da chave do formulário e com cada solicitação de uma execução autorizada por você. Com **OpenRouter**, também para consultar o custo de uma solicitação. |
| Qualquer outro provedor ou um servidor neste computador | Nunca a envia para lá. |
| Snapshots, relatórios, preferências, modelos e perfis salvos | Nunca a grava ali. |
| Cofre de senhas do sistema | Só se você marcar uma caixa. Veja [Salvar uma chave](#remember-a-key). |

Digitar ou colar uma chave não envia nada. Se você a mudar ou remover, precisará autorizar a execução de novo. Um agendamento faz uma cópia própria da chave quando começa e a mantém na memória até terminar, mesmo que você remova a chave do campo. O Modelshot não controla as cópias na área de transferência.

Você também pode definir uma variável de ambiente antes de iniciar o Modelshot. Nesse caso, o campo mostra pontos, e a linha abaixo dele informa, por exemplo, **Usando OPENAI_API_KEY do ambiente**. **Trocar** permite colar outra chave para esta sessão. Um valor com um espaço no meio, ou que começa como a chave de outro provedor, nunca é usado, e a linha informa isso.

| Provedor | Variável de ambiente |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Uma chave no campo prevalece sobre a variável. Se você mudar uma variável, reinicie o Modelshot. Arquivos `.env` não são lidos.

A linha abaixo do campo mostra o estado da chave:

- **Nenhuma chave ainda.** Uma execução com este provedor precisa de uma.
- **Chave pronta**: uma execução usaria esta chave. O Modelshot ainda não carregou a lista de modelos com ela. A linha pode acrescentar de onde ela vem: de uma variável de ambiente, do cofre de senhas ou desta sessão.
- **Chave aceita**: o provedor enviou a lista de modelos. Isso não prova que sua conta tem saldo.
- **A chave está incompleta ou contém espaços. Copie-a de novo.** Ela tem menos de 8 caracteres ou contém um espaço.
- **Isto parece uma chave do provedor Anthropic, não do provedor OpenAI.** Selecione o outro provedor ou cole a outra chave.
- **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** O provedor a recusou.

Se o provedor recusar a chave com `HTTP 401` ou `HTTP 403`, a execução é encerrada imediatamente, e as perguntas restantes recebem o status **Não enviada**. `401` costuma indicar uma chave errada ou revogada, e `403`, a falta de uma permissão. O Google responde com `HTTP 400 API_KEY_INVALID`, e a execução também é encerrada. Se um provedor recusar a chave com outro código, a execução é encerrada depois de três falhas.

> Cole uma chave somente neste campo. Não a digite como identificador de modelo nem em um prompt do sistema, porque eles são salvos no snapshot. O Modelshot se recusa a salvar um texto que contém uma chave conhecida, mas não consegue reconhecer todas as chaves.

Se uma resposta repetir sua chave, o Modelshot descarta a resposta e encerra a execução. Veja também [As solicitações falham](#requests-fail).

No terminal, uma execução usa a chave da variável de ambiente do provedor ou, se não houver, a que você salvou. `modelshot snapshot --key-from ask` pede uma chave e a descarta no fim.

### Salvar uma chave

Salva uma chave de API no cofre de senhas do sistema operacional. A chave só é salva se você selecionar esta opção e nunca é gravada em um arquivo do Modelshot.

Cole uma chave e marque **Salvar esta chave com segurança no GNOME Keyring** abaixo do campo. No Windows, o texto da caixa é **Salvar esta chave com segurança no Gerenciador de Credenciais do Windows**. A caixa fica desmarcada até você marcá-la, e cada provedor tem a sua. Na página de revisão, a chave aparece sem essa caixa. Na próxima abertura, o Modelshot lê a chave e a coloca no campo, onde ela prevalece sobre uma variável de ambiente. Enquanto nenhuma caixa está marcada, o Modelshot não abre o cofre de senhas.

| Sistema | Onde a chave fica |
| --- | --- |
| Linux | No GNOME Keyring, se ele estiver configurado, em execução e com senha. O Modelshot recusa qualquer outro cofre, como KWallet ou KeePassXC, porque não consegue verificar como eles gravam os arquivos. |
| Windows | No Gerenciador de Credenciais do Windows, somente neste computador. Ela não acompanha uma conta corporativa. |
| macOS | Em lugar nenhum. A caixa não aparece. O Mac vincula uma chave salva à assinatura do programa. A do Modelshot muda a cada versão, por isso cada atualização poderia pedir sua senha de novo. |

Sem a caixa, cole a chave a cada abertura do aplicativo ou defina uma variável de ambiente. Veja [Chave de API](#api-key).

O cofre mantém a chave criptografada. Quem obtiver seu disco, um backup ou uma cópia dos seus arquivos não consegue lê-la sem a sua senha. A proteção depende dessa senha, que costuma ser a do login no sistema. No Windows, uma conta sem senha não protege a chave, e o Modelshot não consegue detectar isso.

O cofre não protege a chave de um programa executado na sua conta, porque ele pode pedi-la ao cofre como o Modelshot faz. Também não a protege de um administrador do computador.

> Deixe a caixa desmarcada em uma conta compartilhada com outras pessoas.

No Linux, o Modelshot testa o cofre antes de cada salvamento: salva um valor fictício, examina os arquivos do cofre e exclui o valor. A chave só é salva em seguida se um arquivo criptografado foi gravado e se o valor não pode ser lido nele. Na lista de senhas, o item se chama `Modelshot: Anthropic API key`, ou o equivalente com outro provedor.

Para excluir uma chave salva:

- Desmarque a caixa. A cópia salva é excluída, e a chave no campo funciona até você fechar o Modelshot.
- Selecione **Remover e excluir** ao lado do campo. Isso também esvazia o campo.

Mensagens abaixo da caixa:

- **Opcional. Uma chave não salva é perdida quando o Modelshot é fechado.** A caixa está desmarcada, e nada é salvo.
- **Salva e criptografada. Desmarque a caixa para excluí-la.** O cofre tem a chave que está no campo.
- **Uma chave anterior ainda está salva. Marque a caixa para substituí-la.** Você digitou outra chave. **Usar** traz de volta a que está salva, e **Excluir** a exclui.
- **Sua chave está salva. O cofre de senhas está bloqueado.** Selecione **Desbloquear**. O sistema pode pedir sua senha. O Modelshot nunca abre um cofre bloqueado por conta própria.
- **Nenhum cofre de senhas está disponível neste computador, por isso a chave não foi salva.** Outras mensagens com o mesmo final informam outro motivo. A chave funciona até você fechar o Modelshot, e nada foi salvo.
- **Seu cofre de senhas não tem senha, por isso guardaria a chave como texto legível. A chave não foi salva.** Defina uma senha para o cofre e marque a caixa de novo.
- **Nada indica que seu cofre de senhas criptografaria a chave, por isso ela não foi salva. O Modelshot só consegue verificar o GNOME Keyring.** Você provavelmente usa outro cofre.
- **Seu cofre de senhas não tem mais senha, por isso esta chave pode ser lida no arquivo dele. Desmarque a caixa para excluí-la.** A senha foi removida depois. Considere também trocar a chave no provedor.
- **Não foi possível excluir a cópia salva.** O resto da mensagem informa onde excluí-la manualmente.
- **Outro programa salvou uma chave mais recente, por isso nada foi excluído.** Um terminal ou outra janela do Modelshot substituiu a chave. Para excluir a mais recente, escolha **Excluir**.

O arquivo `kept-keys.json` da [pasta de dados](#data-folder) lista os provedores para os quais você marcou a caixa. Ele não contém nenhuma chave.

No terminal, `modelshot key save PROVIDER` salva uma chave no mesmo lugar, `modelshot key list` mostra quais estão salvas e `modelshot key forget PROVIDER` exclui uma delas.

### Identificador do modelo

O nome do modelo que a API do provedor espera. O Modelshot o envia com cada solicitação e o registra no snapshot.

Digite-o ou selecione-o na lista enviada pelo provedor. Veja [Lista de modelos](#model-list). O nome que aparece em um chat costuma ser outro.

- **OpenRouter** usa nomes no formato `VENDOR/MODEL`.
- **Google Gemini** exige só o nome, sem `models/` na frente.
- **Ollama** e **Servidor local** usam os nomes dos modelos que você instalou ali.
- Em **Importação de respostas**, o campo se chama **Nome do modelo**. Qualquer nome serve.

Em um novo teste ou em um agendamento, o nome do snapshot anterior já vem preenchido. **Trocar modelo** abre o campo.

Sem a lista, o Modelshot não verifica o nome antes de uma execução. Um nome errado costuma resultar no status **Erro do provedor**, e a execução é encerrada depois de três falhas idênticas. Com a lista, um nome que não está nela mostra **Fora da lista do provedor OpenAI. É enviado exatamente como foi digitado.** Mesmo assim, você pode usá-lo.

Alguns nomes são aliases, que um provedor pode apontar para um modelo mais novo a qualquer momento. Por isso, o Modelshot também registra o nome e a versão informados em cada resposta. Veja [Modelo e configuração](#model-and-configuration).

Para usar o mesmo modelo de novo sem digitar, selecione **Salvar este modelo** abaixo do campo. Veja [Modelos salvos](#saved-models).

> Nunca digite uma chave de API aqui, porque o nome é enviado e salvo com o snapshot. Um texto que começa como uma chave conhecida é recusado com **Isto parece uma chave de API.** O Modelshot não consegue reconhecer todas as chaves.

Um nome que não pode ser usado mostra **Não é um identificador de modelo. É longo demais ou tem um caractere invisível.** ou, com o Google, **Não é um identificador de modelo do Google Gemini.** seguido da correção.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio | De 1 a 256 bytes, cerca de um por letra | Sim | Sim |

No terminal, use `--model`, como em `modelshot snapshot --provider ollama --model llama3.2`.

### Lista de modelos

Solicita ao provedor a lista de modelos disponíveis. Nenhuma pergunta do benchmark é enviada.

Selecione **Carregar modelos** ao lado do identificador do modelo. Com um provedor na nuvem, você precisa antes de uma [chave de API](#api-key), e esta solicitação envia a chave a esse provedor. Pressionar Enter no campo da chave faz o mesmo. O Modelshot nunca pede a lista por conta própria, nem enquanto você digita nem ao abrir uma página. **Cancelar** interrompe a espera, e **Atualizar** pede a lista de novo.

A lista é aberta abaixo ou acima do campo. Digite uma parte do nome para filtrá-la, percorra-a com as setas e pressione Enter, ou clique em uma linha. A seta à direita do campo a abre de novo. Nenhum modelo é selecionado automaticamente.

Os dados mostrados em cada linha e abaixo do campo dependem do provedor:

| Provedor | Dados além do identificador |
| --- | --- |
| Anthropic | Nome, data de lançamento, tokens de entrada, data de desativação |
| OpenAI | Data de lançamento, data de desativação |
| Google Gemini | Nome, tokens de entrada |
| OpenRouter | Nome, data de lançamento, tokens de entrada, data de desativação |
| Ollama e Servidor local | Só o identificador |

Cada dado só aparece se o provedor o informar. Os tokens de entrada são o tamanho da janela de contexto. **Obsoleto** ou uma data de desativação significa que o provedor planeja remover o modelo, e um teste posterior pode falhar. Onde não há espaço para a data, a linha mostra só **Desativação**, e a data aparece quando você aponta para ela. Para acompanhar um modelo por muito tempo, escolha outro.

Quando o provedor informa datas, os modelos mais novos vêm primeiro. Modelos que provavelmente não respondem a uma pergunta única em texto ficam no fim, em **Outros usos (imagens, áudio, lotes)**. A lista tem no máximo 5.000 itens. Se for maior, você ainda pode digitar o nome exato de qualquer outro modelo.

A solicitação não conta para [Máx. de solicitações](#max-requests). Os provedores não informam se ela é gratuita. A lista fica só na memória e não faz parte de um snapshot. Se você editar a chave ou o endereço do servidor, ela é descartada.

Mensagens de erro:

- **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** Corrija a chave.
- **OpenAI não permite que esta chave liste modelos. Digite o ID exato.** A chave ainda pode servir para as perguntas.
- **OpenAI está limitando as solicitações. Aguarde um momento e tente de novo.**
- **Não foi possível acessar o provedor OpenAI. Verifique a conexão com a internet e tente de novo.**
- **OpenAI não respondeu a tempo. Tente de novo.** O Modelshot aguarda 20 segundos por um provedor na nuvem e 5 segundos por um servidor local.
- **Nenhum servidor respondeu em** e um endereço significam que o servidor local não está em execução ou usa outro endereço. Veja [Endereço do servidor](#server-address).
- **Seu servidor local pede uma chave, mas o Modelshot não envia chaves a servidores locais.** Desative essa exigência no servidor.

Essas listas foram testadas com servidores simulados, não com contas reais.

No terminal, `modelshot models --provider PROVIDER` mostra a mesma lista.

### Modelos salvos

Uma lista local dos modelos usados com frequência. Selecionar um item preenche o provedor, o identificador do modelo e o endereço do servidor.

Preencha um modelo no formulário e selecione **Salvar este modelo** abaixo do identificador. A linha passa a mostrar **Salvo neste computador**, e **Editar…**, ao lado, abre o item. Você pode salvar modelos de qualquer provedor, exceto **Simulação** e **Importação de respostas**. Nenhuma chave é salva.

Quando há algum modelo salvo, uma lista aparece acima dos provedores. Ela mostra o modelo salvo que está no formulário ou o texto **Escolha um modelo salvo**. Selecionar um item não envia nada. O provedor, o identificador e o endereço do servidor mudam, e sua autorização é retirada, por isso é preciso revisar a execução de novo. O benchmark, a seed e as configurações ficam. Um prompt do sistema digitado para outro provedor não é mantido.

**Gerenciar…**, ao lado da lista, abre a janela **Modelos salvos**, que também pode ser aberta pela [pesquisa](#search).

- **Usar** coloca o modelo no formulário. O que já está lá aparece marcado com **No formulário**.
- **Editar** abre o item. **Apelido (opcional)** é um nome curto à sua escolha, com no máximo 80 caracteres, que a lista mostra antes do identificador. Termine com **Salvar alterações**.
- O X exclui o item imediatamente, sem confirmação. **Desfazer** o restaura até você fazer outra coisa ou fechar a janela.

A lista aceita até 200 modelos. Editar ou excluir um deles não muda nenhum snapshot.

- **Este modelo já está salvo.** O mesmo provedor, identificador e endereço estão na lista.
- **Outro modelo deste provedor tem o mesmo apelido.** Escolha outro apelido.
- **Este item foi alterado em outro programa. Abra a lista de novo.** Outro processo do Modelshot alterou o item.
- **Isto contém algo que parece uma chave de API, e uma chave nunca é guardada aqui. Remova-a.** Você digitou uma chave como identificador ou apelido. Ela não foi salva. Digite ali o nome do modelo, e a chave, no [campo próprio](#api-key).
- **Não foi possível salvar seus modelos e perfis:** O resto da linha informa o motivo, como um disco cheio ou a falta de uma permissão. Nada mudou.

Os itens ficam no arquivo `saved.json` da [pasta de dados](#data-folder), como texto legível. O arquivo também contém seus [perfis de configurações](#settings-profiles) e é usado pela linha de comando.

Se o arquivo estiver danificado, aparece **Não é possível ler os modelos e perfis salvos.** Todo o resto funciona, e o arquivo não é sobrescrito. **Detalhes** explica o problema. **Manter arquivo antigo e recomeçar** move o arquivo para uma pasta cujo nome começa com `saved-before-reset-` e cria uma lista vazia.

No terminal, `modelshot saved model list` mostra os modelos salvos, e `modelshot snapshot --saved-model NAME` usa um deles.

### Respostas simuladas

Seleciona as respostas predefinidas da simulação. Nenhum modelo é consultado, por isso as pontuações só ilustram o funcionamento do Modelshot.

- **Todas corretas** dá a resposta esperada a todas as perguntas.
- **Algumas incorretas** dá uma resposta errada à primeira e à terceira de cada seis perguntas. Com **Rápido**, 4 de 12 respostas ficam erradas, e as duas pontuações são 66,7%.
- **Algumas ausentes** não responde às duas primeiras de cada seis perguntas. Elas recebem os status **Tempo esgotado** e **Limite do provedor**. A pontuação das respostas restantes continua em 100%, mas o snapshot é **Parcial**. Por isso, confira sempre o número de respostas com nota ao lado de uma pontuação.

Para ver uma comparação completa, crie um snapshot com **Todas corretas**, selecione **Testar de novo** no resultado e crie outro com **Algumas incorretas**. A opção fica em **Trocar modelo**.

Dois tipos de [perguntas extras](#extra-tasks) ficam sem nota no início, mesmo com **Todas corretas**, porque dependem de uma pessoa ou de um contêiner.

Esses snapshots trazem a etiqueta **Simulação** e não podem ser comparados com um real. Nos detalhes, nos relatórios e na linha de comando, as três opções se chamam `perfect`, `regressed` e `flaky`.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Todas corretas | Uma das três | Sim | Sim |

No terminal, use `modelshot snapshot --model mock:perfect`, `mock:regressed` ou `mock:flaky`.

### Tamanho do benchmark

Define o número de perguntas da execução. Benchmarks maiores demoram mais, podem custar mais e permitem detectar mudanças menores.

| Opção | Perguntas | Entrada, aproximada |
| --- | --- | --- |
| **Rápido** | 6 repetidas e 6 novas | 14.000 tokens |
| **Normal** | 25 repetidas e 25 novas | 95.000 tokens |
| **Aprofundado** | 50 repetidas e 50 novas | 240.000 tokens |

As perguntas repetidas voltam em todos os testes, e as novas são diferentes a cada vez. A estimativa vale para a dificuldade mista e uma tentativa, sem as respostas. As [perguntas extras](#extra-tasks) aumentam o número mostrado na opção.

Use **Rápido** para verificar se uma conexão funciona e um tamanho maior para acompanhar um modelo ao longo do tempo. Com perguntas suficientes, uma comparação também mostra uma faixa de incerteza. Com a dificuldade **Mista**, **Normal** pode mostrá-la para as perguntas repetidas, e **Aprofundado**, também para as novas. **Rápido** não mostra nenhuma. Veja [Como interpretar as diferenças de pontuação](#interpreting-score-changes).

Escolha o tamanho antes do primeiro snapshot. Um [novo teste](#recheck) mantém o tamanho e as perguntas repetidas, para que os dois possam ser comparados.

**Seu próprio** usa suas próprias perguntas. A opção abre uma lista:

- Todos os benchmarks da [sua biblioteca](#your-library), com a versão e o número de perguntas. Se dois parecerem iguais, cada um mostra também o que só ele tem, como o autor ou os termos. Selecione um para usá-lo.
- **Escrever novo benchmark** leva à página Benchmarks. Veja [Novo benchmark](#new-benchmark).
- **Escolher arquivo…** aceita um arquivo de benchmark de qualquer pasta. O nome dele termina em `.modelshot-pack`. Isso não o adiciona à biblioteca.

A opção passa a mostrar o nome e o número de perguntas, com esta linha abaixo: **Escolha um tamanho incluído no aplicativo para deixar de usar este benchmark.** Se as perguntas têm várias variantes, a linha também informa isso. Veja [Variantes de uma pergunta](#question-versions). [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) e [Salvar como padrão](#save-defaults) só valem para os tamanhos incluídos no aplicativo e não aparecem. **Revisar perguntas**, no formulário, mostra todas as perguntas do arquivo, com qualquer provedor.

O arquivo é lido quando você o seleciona. Se você o mudar depois, selecione-o de novo.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Rápido | Um tamanho incluído no aplicativo ou seu próprio benchmark | Só um tamanho incluído no aplicativo | Sim |

No terminal, use `modelshot snapshot --preset quick`, `standard` ou `thorough`. `--pack NAME` usa um benchmark seu.

### Configurações avançadas

Perguntas extras, tentativas, limites e configurações de geração. Os valores padrão são adequados para um primeiro snapshot.

As opções mostradas dependem do provedor e do benchmark:

| Opção | Aparece com |
| --- | --- |
| [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) | Um novo snapshot com um benchmark incluído no aplicativo |
| [Tentativas por pergunta](#attempts-per-task) | Um novo snapshot |
| [Seed](#seed) | Um novo snapshot ou, com o nome **Seed das novas**, um novo teste, a não ser que as perguntas do benchmark sejam fixas |
| [Endereço do servidor](#server-address) | Ollama e Servidor local |
| [Perfil de configurações](#settings-profiles), [Limite de tokens de saída](#output-token-cap), [Reenvios](#retries), [Tempo limite](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt do sistema](#system-prompt) | Provedores na nuvem, Ollama e Servidor local |
| [Esforço de raciocínio](#reasoning-effort) | OpenAI, OpenRouter e Servidor local |
| [Salvar como padrão](#save-defaults) | Um novo snapshot com um benchmark incluído no aplicativo |

Um agendamento repete as perguntas da referência, por isso só oferece as configurações das solicitações. A linha não aparece quando nenhuma dessas opções se aplica.

Em um campo numérico, use os botões de menos e mais, clique nele para digitar um valor ou arraste-o. Um texto que não é um número inteiro, como `4k`, não muda o valor. Um campo de texto com contorno vermelho contém um valor que não pode ser usado.

Uma seção fechada pode ocultar um valor inválido. Nesse caso, o botão fica cinza, e uma mensagem em vermelho perto dele informa o problema, por exemplo **A temperatura precisa estar entre 0 e 2.** Abra a seção para corrigi-lo.

No terminal, `modelshot snapshot --help` mostra todas as configurações.

### Perguntas extras

Adiciona perguntas mais longas a um benchmark incluído no aplicativo. Cada tipo acrescenta duas: uma repetida e uma nova.

- **Texto avaliado por critérios** pede uma explicação curta com base em uma norma empresarial fictícia e vale 3 pontos. A nota precisa vir de uma pessoa ou de um segundo modelo. Até lá, aparece **Aguarda a revisão por critérios, feita por uma pessoa ou por um modelo juiz.** Veja [Revisar uma resposta](#review-an-answer).
- **Programa em Rust** pede um programa completo em Rust e vale 31 pontos. O Modelshot só dá nota a ele se você permitir a execução do programa em um contêiner. Veja [Execução de código](#code-execution).
- **Reparo em vários arquivos** mostra três arquivos pequenos em Rust com dois erros, pede os reparos e os resultados e vale 6 pontos. O Modelshot dá a nota imediatamente e não executa código.

Uma resposta sem nota torna o snapshot **Parcial** e o deixa fora do [histórico de pontuações](#score-history), mesmo que você a revise depois. Adicione os dois primeiros tipos só se pretende dar nota a eles.

Uma pergunta extra com nota também elimina a faixa de incerteza da pontuação das novas, porque não há uma segunda pergunta do mesmo tipo.

Com a dificuldade **Mista**, todas elas são de nível 1 em **Rápido**, de nível 2 em **Normal** e de nível 3 em **Aprofundado**. Uma [dificuldade](#difficulty) fixa também vale para elas.

Na lista de perguntas, elas se chamam **Explicação com base no texto**, **Entrada padrão em Rust** e **Reparo de repositório em Rust**. Na pontuação, cada uma conta como uma pergunta, independentemente dos pontos que vale.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Todas desativadas | Ativada ou desativada, cada uma | Sim | Sim |

No terminal, adicione `--code`, `--writing` ou `--repository` a `modelshot snapshot`.

### Dificuldade

Define a dificuldade das perguntas de um benchmark incluído no aplicativo, de 1 a 3. Níveis mais altos usam listas mais longas, mais regras e documentos maiores.

- **Mista** alterna os três níveis. **Rápido** tem então duas perguntas de cada nível entre as repetidas e duas entre as novas. Mantenha-a se não tiver um motivo para mudar.
- **1** é curto. Todas as perguntas de **Rápido** juntas têm cerca de 2.500 tokens.
- **2** é intermediário, com cerca de 14.000 tokens.
- **3** contém textos longos para pesquisa. Todas as perguntas de **Rápido** juntas têm cerca de 64.000 tokens, e uma só pode ter 32.000. Isso leva mais tempo, custa mais com um provedor pago e precisa caber na janela de contexto do modelo.

Escolha um nível fixo se um modelo acerta tudo ou quase nada com **Mista**. Uma pontuação que é sempre 100% ou 0% não consegue mostrar uma mudança.

Os níveis descrevem como as perguntas são construídas. A dificuldade real para pessoas ou modelos não foi medida. O nível 3 não é três vezes mais difícil que o nível 1.

Um [novo teste](#recheck) mantém a dificuldade. Snapshots com dificuldades diferentes não podem ser comparados.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Mista | Mista, 1, 2 ou 3 | Não | Sim |

No terminal, use `modelshot snapshot --difficulty 2`.

### Tentativas por pergunta

O número de vezes que cada pergunta é feita em uma execução. Várias tentativas mostram quanto as respostas variam com as mesmas configurações.

Um modelo pode responder à mesma pergunta de duas formas diferentes. Uma só tentativa não permite distinguir um erro constante de um ocasional. Com várias, a pontuação de uma pergunta é a média das tentativas com nota, e os resultados mostram a amplitude por pergunta. Veja [Pontuação por habilidade](#scores-by-skill).

O número multiplica as solicitações, o tempo e o custo possível. **Rápido** com 3 tentativas envia 36 solicitações em vez de 12. O painel mostra então **3 tentativas por pergunta, 36 no total.**

Cada tentativa é uma solicitação separada. O modelo não vê as respostas anteriores.

Uma tentativa basta para uma avaliação inicial e é a única configuração com que uma comparação mostra o teste exato. Um novo teste mantém o número, porque snapshots com números diferentes não podem ser comparados.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 1 | De 1 a 10 | Sim | Sim |

No terminal, use `modelshot snapshot --repeats 3`.

### Seed

Determina quais perguntas são geradas. A mesma seed produz as mesmas perguntas.

Se o campo ficar vazio, ele mostra **Automática**, e a data e a hora atuais viram a seed.

Digite um número se outra pessoa precisar receber exatamente as mesmas perguntas ou para testar dois modelos com elas. Por exemplo, `42` sempre gera as mesmas perguntas com o mesmo tamanho, as mesmas perguntas extras e a mesma dificuldade, desde que a versão do gerador de perguntas seja a mesma.

A seed nunca é enviada ao modelo e não faz as respostas se repetirem.

Em um novo teste, o campo se chama **Seed das novas**. Ele define só as perguntas novas, porque as repetidas continuam como estão. Se a sua seed repetisse uma pergunta anterior, o Modelshot usaria outra, e uma mensagem mostraria as duas.

Um benchmark seu em que cada pergunta tem uma só variante não tem seed. As seeds de um snapshot aparecem em [Modelo e configuração](#model-and-configuration).

Se o texto não puder ser usado, o campo ganha um contorno vermelho e o painel mostra **A seed precisa ser um número inteiro de 0 a 18446744073709551615.** Corrija o número ou esvazie o campo.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Automática | Vazio, ou um número inteiro de 0 a 18446744073709551615 | Não | Sim |

No terminal, use `modelshot snapshot --seed 42`.

### Perfis de configurações

Um conjunto nomeado de limites de solicitações e configurações de geração. Aplique um perfil para usar as mesmas configurações com modelos diferentes.

Um perfil contém estes valores:

- [Limite de tokens de saída](#output-token-cap), [Máx. de solicitações](#max-requests), [Reenvios](#retries) e [Tempo limite](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) e [Esforço de raciocínio](#reasoning-effort)
- um [prompt do sistema](#system-prompt), se incluído

Ele não contém o modelo, o endereço do servidor, o benchmark, as tentativas, a seed, a parada por gasto, uma chave nem nenhuma permissão.

Para criar um, defina os valores no formulário e selecione **Salvar como perfil…** em **Configurações avançadas**. A janela abre com os valores do formulário. Digite um **Nome do perfil** com no máximo 80 caracteres, confira os valores e selecione **Salvar perfil**. Um campo esvaziado mantém o padrão mostrado nele. **Incluir um prompt do sistema** começa desativado. Se você o ativar, o texto é enviado com todas as solicitações que usam o perfil e salvo em cada snapshot, por isso nunca coloque uma chave nele.

Para usar um perfil, selecione-o na lista **Perfil de configurações**. Ele define todos os valores que contém, e os que ele não contém voltam ao padrão. Há duas exceções: um prompt do sistema digitado por você fica, a não ser que o perfil traga o próprio, e [Parar após gasto informado (USD)](#stop-after-reported-usd) também fica. Sua autorização é retirada, e nada é enviado.

A lista mostra o que está no formulário:

- **Configurações padrão** significa que todos os valores estão no padrão. Selecione esta opção para restaurá-los.
- **Suas configurações** significa que você mudou valores sem um perfil.
- Um nome indica o perfil em uso. Se você mudar um valor depois, o nome é seguido de **alterado**.

As linhas abaixo da lista informam o efeito da escolha, por exemplo **Parcial: faz no máximo 5 das 12 perguntas e tentativas planejadas.** ou **Anthropic não aceita esforço de raciocínio, por isso essa configuração fica de fora.** Leia-as, porque um perfil também pode retirar ou aumentar um limite que você definiu.

**Gerenciar…** abre a janela **Perfis de configurações**, que também pode ser aberta pela [pesquisa](#search). **Novo perfil** cria um perfil com os campos vazios. Selecione um perfil para ver os valores. **Usar este perfil** os coloca no formulário, e **Editar**, **Duplicar** e **Excluir** atuam no perfil selecionado. **Desfazer** restaura um perfil excluído até você fazer outra coisa ou fechar a janela. Se você editar um perfil em uso, o formulário também muda.

O limite é de 200 perfis. Eles ficam no arquivo `saved.json` da [pasta de dados](#data-folder), como texto legível, e são os mesmos usados pela linha de comando. [Salvar como padrão](#save-defaults) não registra qual perfil estava em uso. **Simulação** e **Importação de respostas** não enviam solicitações, por isso um perfil não muda nada nesses casos.

No terminal, `modelshot saved profile list` mostra os perfis, e `modelshot snapshot --saved-profile NAME` usa um deles.

### Endereço do servidor

O endereço de um servidor local de modelos. Só é necessário se o servidor não usar o endereço padrão.

O campo **Endereço do servidor neste computador** aparece com **Ollama** e **Servidor local**. Deixe-o vazio se o endereço em cinza estiver correto:

- `http://127.0.0.1:11434` para o Ollama
- `http://127.0.0.1:8080` para o Servidor local

O número no fim é a porta. O servidor costuma mostrá-la ao iniciar. Se for 1234, digite `http://127.0.0.1:1234`. O servidor do llama.cpp usa 9931 desde a versão 0.7.0, o LM Studio usa 1234 e o vLLM, 8000.

São permitidos três formatos. Substitua `PORT` por um número de 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Não inclua um caminho, como `/v1`, nem a barra no fim. O Modelshot acrescenta o resto. Um endereço em outro computador ou na internet é recusado, assim como `https`. Nesse caso, uma mensagem que começa com **O endereço do servidor precisa ser http://** mostra um exemplo válido.

Para conferir o endereço, selecione **Carregar modelos**. Se uma lista aparecer, o servidor está respondendo. Veja [Lista de modelos](#model-list).

O endereço pertence ao provedor. Se você selecionar outro, ele sai do formulário e volta quando você retorna.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| O endereço padrão | Um endereço neste computador | Sim | Só se você digitar um |

No terminal, use `modelshot snapshot --endpoint URL`.

### Limite de tokens de saída

O número máximo de tokens de saída por resposta. Uma resposta que atinge o limite é truncada.

Um token é uma palavra ou parte dela. Em inglês, são cerca de quatro letras, por isso 512 tokens equivalem a cerca de 2.000 letras. A maioria das respostas aqui é bem mais curta.

Uma resposta que atinge o limite recebe o status **Truncada**. O Modelshot guarda o texto, mas não lhe dá nota.

Se esse status aparecer, aumente o limite. Isso é frequente com modelos que raciocinam antes de responder, porque muitos provedores contam o raciocínio oculto como saída. Um modelo assim pode gastar o limite inteiro e não retornar nenhum texto. Nesse caso, tente 4.096.

Um limite mais alto também aumenta o custo máximo possível de uma execução. A página de revisão mostra o limite multiplicado pelo número de solicitações como **tokens de saída no máximo**.

Os botões mudam o valor de 128 em 128.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 512 | De 1 a 32.768 | Sim | Sim |

No terminal, use `modelshot snapshot --max-output-tokens 2048`.

### Reenvios

O número máximo de vezes que uma solicitação é repetida após uma falha temporária. Uma resposta errada nunca é reenviada.

Um reenvio, isto é, uma nova tentativa após uma falha, ocorre depois de uma conexão perdida, de um tempo esgotado, de um aviso de excesso de solicitações ou de um erro interno do servidor. O primeiro aguarda meio segundo, o segundo, um segundo, e o terceiro, dois segundos. Se o provedor pedir uma pausa mais longa, o Modelshot aguarda esse tempo. Uma pausa de mais de 30 segundos, ou maior que o [tempo limite](#timeout), encerra a execução.

Use 1 ou 2 com uma conexão ou um provedor que falha de vez em quando. Mantenha 0 se preferir uma resposta ausente a uma segunda solicitação. O resultado mostra quantos reenvios foram usados.

> Uma solicitação que falhou ainda pode ser cobrada, assim como cada reenvio.

Os reenvios também contam para [Máx. de solicitações](#max-requests).

Depois de três falhas idênticas seguidas, somando todas as perguntas, a execução é encerrada, e as restantes recebem o status **Não enviada**. Os reenvios também contam. Uma resposta inválida, recusada ou truncada não conta. Depois que alguma resposta chegou, também não conta uma pergunta longa demais para o modelo ou para a memória do seu computador. Com 2 ou 3 reenvios, uma só pergunta que continua falhando da mesma forma encerra a execução.

Um valor em [Parar após gasto informado (USD)](#stop-after-reported-usd) desativa os reenvios.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 0 | De 0 a 3 | Não | Sim |

No terminal, use `modelshot snapshot --retries 2`.

### Tempo limite

O número de segundos de espera por cada resposta. Uma resposta que ultrapassa esse tempo é registrada como ausente, não como errada.

O campo se chama **Tempo limite (s)**. O Modelshot pede a resposta inteira de uma só vez, por isso ela costuma começar a chegar só quando está completa. Se nada começou a chegar quando o tempo acaba, ou se o recebimento começa e depois fica parado por esse mesmo tempo, o status é **Tempo esgotado**. Um provedor também pode informar um tempo esgotado próprio.

Aumente o valor para um modelo local lento ou para um modelo que raciocina por muito tempo antes de responder. Se várias respostas tiverem o status **Tempo esgotado**, tente 300. Um modelo local também pode precisar de mais tempo na primeira pergunta, enquanto é carregado.

Com um tempo limite longo, uma execução cuja conexão caiu demora mais. Depois de três tempos esgotados seguidos, a execução é encerrada.

Um provedor pode concluir e cobrar uma resposta que já não está sendo aguardada.

Os botões mudam o valor de 10 em 10.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 90 | De 1 a 900 segundos | Não | Sim |

No terminal, use `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controla a aleatoriedade da saída do modelo. Valores mais baixos produzem respostas mais consistentes, e valores mais altos, respostas mais variadas.

Se o campo ficar vazio, ele mostra **Padrão**, o Modelshot não envia nenhuma temperatura, e o provedor decide. Use esta opção para testar o modelo como a maioria das pessoas o usa.

Digite `0` para que as respostas variem tão pouco quanto o modelo permite. Isso não é uma garantia. Muitos modelos ainda podem responder de formas diferentes com 0.

Alguns modelos não aceitam uma temperatura. Nesse caso, as solicitações falham com **Erro do provedor**. O Modelshot nunca muda o valor por conta própria para evitar isso. Esvazie o campo e execute de novo.

Mantenha o mesmo valor nos snapshots que você quer comparar. Uma mudança de temperatura pode mudar a pontuação sem nenhuma mudança no modelo.

Use ponto ou vírgula nos decimais, como em `0.7` ou `0,7`. Um valor que não pode ser usado mostra uma destas mensagens:

- **A temperatura precisa ser um número de 0 a 2.**
- **A temperatura precisa estar entre 0 e 2.**
- **A Anthropic aceita uma temperatura entre 0 e 1.**

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviada | De 0 a 2, com Anthropic de 0 a 1 | Não | Sim |

No terminal, use `modelshot snapshot --temperature 0`.

### Top p

Restringe a amostragem aos tokens mais prováveis cuja probabilidade combinada atinge este valor. O valor 1 não aplica nenhuma restrição.

A cada passo, um modelo tem uma lista de palavras possíveis, cada uma com uma probabilidade. Com `0.9`, ele escolhe só entre as mais prováveis que, juntas, somam 90%.

Se o campo ficar vazio, ele mostra **Padrão**, o Modelshot não envia nenhum valor, e o provedor decide.

Para influenciar a variação das respostas, mude a [Temperatura](#temperature) ou este valor, mas não os dois. Caso contrário, não é possível saber qual deles teve efeito. Alguns modelos não aceitam um dos dois ou os dois juntos, e as solicitações falham.

Mantenha o mesmo valor nos snapshots que você quer comparar.

Use ponto ou vírgula nos decimais. Um valor que não pode ser usado mostra **O top p precisa ser um número de 0 a 1.** ou **O top p precisa estar entre 0 e 1.**

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviado | De 0 a 1 | Não | Sim |

No terminal, use `modelshot snapshot --top-p 0.9`.

### Esforço de raciocínio

Define quanto os modelos compatíveis raciocinam antes de responder. Valores mais altos demoram mais e costumam usar mais tokens cobrados.

O campo só aparece com **OpenAI**, **OpenRouter** e **Servidor local**. Com os outros provedores, o Modelshot não envia nenhum esforço, mesmo que um valor anterior ainda esteja no formulário ou em um [perfil de configurações](#settings-profiles).

- **Padrão** não envia nada, e o provedor decide.
- **minimal**, **low**, **medium**, **high** e **xhigh** pedem um raciocínio cada vez maior.

Nem todo modelo aceita esta configuração, e nem todo modelo aceita os cinco valores. Se o valor não for aceito, o provedor pode recusar a solicitação ou ignorar a configuração. O Modelshot não tem como detectar se ela foi ignorada.

O raciocínio oculto pode contar para o [limite de tokens de saída](#output-token-cap). Se, com mais esforço, as respostas passarem a ter o status **Truncada**, aumente o limite. Se passarem a ter **Tempo esgotado**, aumente o [tempo limite](#timeout).

Dois snapshots com esforços diferentes mostram o efeito da configuração junto com qualquer mudança no modelo. Para acompanhar um modelo, mantenha o mesmo valor.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviado | Padrão ou um de cinco níveis | Não | Sim |

No terminal, use `modelshot snapshot --reasoning-effort low`.

### Prompt do sistema

Uma instrução enviada ao modelo com todas as perguntas, como um papel ou uma regra. Use-a para testar um modelo nas condições da sua própria aplicação.

Deixe-o vazio para testar o modelo sem instruções. Preencha-o se a sua aplicação sempre envia a mesma instrução e você quer saber como o modelo se comporta com ela.

Uma instrução pode reduzir as pontuações sem que isso seja um erro do modelo. As perguntas pedem formatos exatos, como só um número. Se o texto disser “sempre explique sua resposta”, respostas certas podem não ter o formato exigido.

O texto é enviado com todas as perguntas e aumenta os tokens de entrada a cada vez. Uma instrução de 400 letras acrescenta cerca de 100 tokens a cada solicitação.

> O texto completo é salvo em cada snapshot, legível para qualquer pessoa que receba o arquivo. Não coloque nele senhas, chaves nem dados privados.

A página de revisão o mostra de novo em **Prompt do sistema incluído**.

Um prompt do sistema só é enviado ao provedor para o qual você o digitou. Se você selecionar outro provedor, o texto sai do formulário, e uma linha informa, por exemplo, **O prompt do sistema era para o provedor Anthropic. Ele não é enviado ao provedor OpenAI.** Selecione **Enviar aqui também** se o outro provedor puder recebê-lo. Se você voltar ao primeiro provedor, o texto reaparece.

Para usar um prompt do sistema em execuções futuras, inclua-o em um [perfil de configurações](#settings-profiles).

Um texto longo demais mostra **O prompt do sistema ultrapassa 16 KiB.** Um texto que contém algo parecido com uma chave de API é recusado, porque o prompt é enviado e salvo com o snapshot.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio | Até 16 KiB, cerca de 16.000 letras | Não | Sim |

No terminal, use `modelshot snapshot --system TEXT`, ou `--system-file FILE` para um texto mais longo.

### Salvar como padrão

Salva as opções principais deste formulário como padrão para novos snapshots. Chaves de API e permissões nunca são salvas.

| Salvos | Não salvos |
| --- | --- |
| Provedor e identificador do modelo | Dificuldade e seed |
| Tamanho do benchmark e perguntas extras | Reenvios e tempo limite |
| Tentativas por pergunta | Temperatura, top p e esforço de raciocínio |
| Limite de tokens de saída | Prompt do sistema e o perfil de configurações selecionado |
| Endereço do servidor, com um servidor local | Máx. de solicitações e a parada por gasto |

Uma mensagem confirma: **Modelo, endereço do servidor, benchmark, perguntas extras, tentativas e limite de tokens foram salvos. Chaves e permissões nunca são salvas.**

O identificador do modelo não pode estar vazio. Caso contrário, aparece **Digite o nome de um modelo antes de salvar como padrão.** e nada é salvo. **Não foi possível salvar suas opções padrão:** vem com o motivo, como um disco cheio ou a falta de uma permissão.

Para salvar vários modelos ou configurações como a temperatura, use [Modelos salvos](#saved-models) e [Perfis de configurações](#settings-profiles). Uma chave de API só é salva com uma caixa própria. Veja [Salvar uma chave](#remember-a-key).

As opções ficam no arquivo `preferences.json` da [pasta de dados](#data-folder), também usado pela linha de comando.

O botão fica no fim de **Configurações avançadas**. Ele não aparece com um benchmark próprio, em um novo teste ou um agendamento, nem enquanto o arquivo de preferências está danificado. Veja [Preferências danificadas](#damaged-preferences).

No terminal, `modelshot config --provider PROVIDER --model MODEL` salva as opções padrão, e `modelshot config` as mostra.

### Perguntas de uma execução

Os benchmarks incluídos no aplicativo testam seis habilidades, e cada pergunta tem uma resposta conhecida. Metade das perguntas se repete a cada teste, e metade é nova.

As que se repetem se chamam **Repetidas**. Elas continuam iguais, palavra por palavra, por isso cada resposta pode ser comparada com a anterior. As outras se chamam **Novas** e mostram se um resultado também vale para perguntas que não estavam no snapshot anterior. O painel ao lado do formulário as representa como células preenchidas e vazias.

As seis habilidades se alternam:

- **Iteradores em Rust** pergunta o que algumas linhas de um programa imprimem.
- **Raciocínio com inteiros** pede um cálculo. No nível 3, chama-se **Fluxo de estoque** e acompanha o estoque de um depósito durante oito dias.
- **Precedência** pede a ordem de algumas letras a partir de pistas.
- **Restrições em JSON** pede para filtrar e ordenar uma lista e retorná-la em um formato exato.
- **Busca em duas etapas** pede para encontrar um valor em um texto longo, passando por uma segunda tabela.
- **Norma fictícia** pede para aplicar regras inventadas a um caso.

Os números, os textos e as regras são gerados, por isso o conhecimento geral do modelo não ajuda.

Primeiro vêm todas as perguntas repetidas, depois todas as novas. O Modelshot envia uma pergunta de cada vez e aguarda a resposta. Cada solicitação contém uma única pergunta. O modelo não vê as outras perguntas nem as respostas anteriores.

**Revisar perguntas** abre a lista. Com um provedor na nuvem ou um servidor local e um benchmark incluído no aplicativo, ela fica na página de revisão, em **Detalhes da solicitação e perguntas**. A primeira linha resume o plano, por exemplo **12 perguntas · níveis de dificuldade 1/2/3 · 6 repetidas (2/2/2) · 6 novas (2/2/2) · 12 tentativas planejadas**. Os números entre parênteses contam as perguntas dos níveis 1, 2 e 3.

Abaixo aparece cada pergunta com o nome, como `replay-001`, a habilidade e o texto completo. **Mostrar o texto inteiro**, ou um botão com o número de linhas, expande um texto longo, e **Mostrar menos** o recolhe. O texto mostrado é exatamente o que será enviado. Mudar o formulário pode mudar as perguntas. As respostas esperadas não são mostradas.

Em um agendamento, a lista se chama **Detalhes do benchmark** e traz esta observação: **As perguntas repetidas são sempre as mesmas. As novas são selecionadas no momento da execução.** Com um benchmark incluído no aplicativo, ela mostra só as perguntas repetidas. Com um benchmark seu, mostra todas as variantes que uma execução pode usar.

As perguntas de um benchmark seu são as que estão no arquivo dele. Veja [Variantes de uma pergunta](#question-versions).

No terminal, `modelshot snapshot --dry-run --show-questions` mostra as perguntas e não envia nada.

### Dados enviados aos provedores

Mostra o destino dos prompts antes de qualquer envio. O destino depende somente do provedor selecionado.

O formulário divide os provedores em dois grupos. Os que estão em **Nuvem** são serviços online, marcados com **pode gerar cobranças na sua conta**. Os que estão em **Neste computador** não exigem chave de API. O painel ao lado do formulário informa o destino correspondente:

| Texto do painel | Provedor | Quem recebe as perguntas |
| --- | --- | --- |
| **Fica neste computador** | Simulação | Ninguém. As respostas são predefinidas. Nada é enviado e nada é cobrado. |
| **Você coleta as respostas** | Importação de respostas | Quem você escolher. O Modelshot não envia nada. O que você cola em um chat vai para o serviço por trás dele. |
| **Vai para um servidor neste computador** | Ollama, Servidor local | Só esse servidor. Ele pode repassar o texto à internet, por exemplo se oferecer modelos na nuvem. O Modelshot não consegue detectar isso, por isso use um servidor em que você confie. |
| **Vai para o provedor Anthropic**, ou o nome de outro provedor na nuvem | Nuvem | Essa empresa, por uma conexão criptografada com o endereço fixo dela. O OpenRouter repassa as perguntas a outro host. |

Cada solicitação a um modelo contém:

- o identificador do modelo e o texto de uma pergunta
- o [prompt do sistema](#system-prompt), se você digitou um
- o limite de tokens de saída e, se definidos por você, a temperatura, o top p ou o esforço de raciocínio
- a [chave de API](#api-key), só com provedores na nuvem e só para o provedor a que ela pertence

As respostas esperadas, as regras da nota, os testes ocultos e as seeds nunca são enviados ao modelo testado. Se você usar um [modelo juiz](#ai-judge) mais tarde, esse segundo modelo recebe uma resposta em texto livre com a pergunta, a resposta esperada e as regras. Nenhum servidor do Modelshot recebe as perguntas, as respostas ou as chaves de uma execução.

Outras solicitações não contêm nenhuma pergunta:

- **Carregar modelos** pede a um provedor ou servidor local a lista de modelos. Com um provedor na nuvem, a chave é enviada a ele. Veja [Lista de modelos](#model-list).
- Com **OpenRouter**, o Modelshot pode fazer uma segunda consulta para obter o custo de uma solicitação.
- Com **Ollama**, ele pede a lista dos modelos instalados antes e depois de uma pergunta. No início de uma execução, e depois de uma pergunta ou resposta que não coube, pede também o contexto do modelo carregado.
- O [Marketplace](#marketplace-page) carrega sua lista pública, e um benchmark quando você o lê ou baixa ali. Nenhuma chave é enviada.
- Com uma [conta no marketplace](#marketplace-account), o que você publica, avalia, escreve ou denuncia é enviado quando você pressiona o botão de envio. Um benchmark publicado é público, com todas as perguntas e respostas.

No terminal, adicione `--dry-run` a `modelshot snapshot` e confira a linha que começa com `Goes to`. Nada é enviado.

### Execução de código

Executa programas escritos pelo modelo em um contêiner isolado para dar nota a eles. Se a execução de código estiver desativada, os programas são salvos sem nota.

Só a pergunta extra **Programa em Rust** pede esses programas. Veja [Perguntas extras](#extra-tasks). A caixa de seleção fica ao lado do formulário com **Simulação**, se o benchmark tiver essa pergunta, e sempre com **Importação de respostas**, porque uma folha de respostas pode conter esses programas. Com os outros provedores, e em todo agendamento, ela fica na página de revisão, se o benchmark tiver a pergunta.

A caixa **Executar programas em Rust só com limites do Docker verificados** começa desmarcada a cada abertura do aplicativo. Ela volta a ficar desmarcada quando você sai da página, muda um limite ou a chave, ou inicia uma execução. A opção nunca é salva.

Um programa escrito por um modelo pode conter qualquer coisa, por isso o Modelshot nunca o executa diretamente no computador. É necessário o Docker, que executa os programas em contêineres isolados dos seus arquivos. Para prepará-lo:

1. Instale o Docker neste computador, com contêineres Linux. Um Docker em outro computador é recusado.
2. Baixe a única imagem que o Modelshot aceita. O Modelshot nunca a baixa por conta própria.
3. Verifique o resultado com `modelshot sandbox`. O comando mostra o nome da imagem e depois `Docker is ready`, ou `no Rust program can run here` com o motivo.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Estas linhas são para um terminal no Linux ou no macOS. No Windows, digite o número longo logo depois de `sha256:`.

Cada programa é executado em um contêiner próprio, sem rede e sem acesso aos seus arquivos. Ele pode usar um processador, 768 MiB de memória, 15 segundos de compilação e 3 segundos de execução.

- Um programa que não compila, que termina com um erro ou que imprime mais de 16 KiB não recebe pontos.
- Um programa que demora demais não recebe nota. A resposta mostra **O tempo limite da sandbox foi ultrapassado. Sem nota.**
- Se a caixa estava desmarcada, o programa é salvo sem nota. A resposta mostra **A execução de código não foi permitida desta vez, por isso este programa foi salvo e não foi executado.**
- Se o Docker não estava pronto ou falhou, também não há nota. A resposta mostra **A sandbox não estava disponível ou falhou, por isso este programa está sem nota. Os diagnósticos dizem o motivo.**

**Testes e diagnósticos**, abaixo da resposta, contém os detalhes. Se o Docker não estava pronto, mostra o que é necessário. Se o programa foi executado, mostra todos os testes. Nesse caso, o Modelshot executa o programa mais uma vez com entradas pequenas, para encontrar um exemplo simples de erro. Isso não muda a nota. Se a saída ou as mensagens passam de 16 KiB, só o começo é salvo, e uma linha informa isso.

Decida antes da execução. Um programa salvo sem ser executado não pode ser executado depois, e só uma pessoa ainda pode lhe dar nota. Veja [Revisar uma resposta](#review-an-answer).

> Um contêiner não é uma barreira perfeita. Ele compartilha o kernel do sistema com outros programas, e esta proteção não tem certificação independente. Na dúvida, deixe a caixa desmarcada.

No terminal, `modelshot sandbox` informa se programas podem ser executados neste computador, e `modelshot snapshot --execute-code` os executa para um snapshot.

### Importação de respostas

Dá nota a respostas coletadas fora do Modelshot, por exemplo em um chat. O Modelshot exporta as perguntas para um arquivo e importa o arquivo preenchido.

1. Selecione **Importação de respostas** e um benchmark. **Rápido** significa coletar 12 respostas.
2. Selecione **Preparar folha de respostas…** e salve o arquivo. A caixa de diálogo começa na pasta `exports` e sugere o nome `answers.json`, ou o próximo livre, como `answers-2.json`. Um segundo arquivo, `answers.json.private.json`, é criado ao lado dele.
3. Abra `answers.json` em um editor de texto. Dê ao modelo um `prompt` de cada vez, de preferência em um chat novo para cada um, para que as respostas anteriores não ajudem.
4. Coloque cada resposta no lugar de `null`, entre aspas duplas. Salve o arquivo.
5. Volte ao formulário, selecione **Importação de respostas**, digite um **Nome do modelo** e selecione **Importar respostas…**. Abra `answers.json`.

Exemplo de uma entrada preenchida:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Escreva uma quebra de linha como `\n`, aspas duplas como `\"` e uma barra invertida como `\\`. Deixe `null` onde não houver resposta. Ela recebe o status **Ausente** e nenhuma nota. Aspas vazias contam como uma resposta, que é considerada errada.

Não mude mais nada no arquivo, nem a ordem nem as perguntas. Uma resposta pode ter até 32 KiB.

> O arquivo que termina em `.private.json` é o arquivo complementar privado, com as respostas esperadas. Mantenha-o na mesma pasta da folha e nunca o forneça ao modelo nem a quem responde.

As perguntas vêm desses dois arquivos, não do que o formulário mostra no momento da importação. Se a folha contém um programa que precisa de nota, marque antes a caixa correspondente. Veja [Execução de código](#code-execution).

Mensagens possíveis:

- **Folha de respostas salva. Mantenha o arquivo complementar .private.json só neste computador e compartilhe apenas prompts individuais.** A folha está pronta.
- **já existe. Escolha outro nome para preservar o original.** Nada foi gravado.
- **a pergunta, o prompt ou a tentativa não confere, ou a resposta tem mais de 32 KiB.** O começo da mensagem indica a entrada que precisa ser corrigida.
- **JSON inválido ou tipo de campo inesperado** e um número de linha indicam um erro de sintaxe, muitas vezes aspas duplas ausentes ou uma quebra de linha que não está escrita como `\n`.
- **ele precisa do arquivo** e um nome que termina em `.private.json` significam que o segundo arquivo não está na mesma pasta da folha.
- **e o arquivo complementar privado que está na mesma pasta não formam um par** significa que os dois arquivos vêm de folhas diferentes. Use os dois que foram salvos juntos.
- **é 11 em vez de 12**, depois de “o número de entradas da folha”, significa que uma entrada foi removida ou adicionada.

O Modelshot não tem como verificar quem deu as respostas. Para repetir um snapshot desses, selecione **Testar de novo** e prepare uma folha ali. Um agendamento não aceita respostas importadas.

No terminal, `modelshot prepare --out FILE` grava a folha, e `modelshot import FILE --model NAME` a importa.

## Revisar e executar

### Revisar solicitações

Mostra o número máximo de solicitações e de tokens antes de uma execução. Nenhuma pergunta é enviada até você iniciar a execução.

Abra a página com **Revisar snapshot** ou **Revisar agendamento**. Ela aparece com provedores na nuvem e servidores locais, e em todo agendamento. Um snapshot único de uma simulação e uma [importação de respostas](#manual-import) começam sem ela. O aviso **Nenhuma pergunta foi enviada ainda** fica no alto. **Voltar** leva ao formulário, com tudo o que você preencheu.

Abaixo do modelo e do provedor há três valores. Com **Rápido**, são estes:

- **12 solicitações no máximo** é o número de perguntas vezes o de tentativas. Cada reenvio permitido soma o mesmo número de novo, por isso, com 1 reenvio, são 24. [Máx. de solicitações](#max-requests) pode reduzi-lo.
- **6.144 tokens de saída no máximo** é esse número multiplicado pelo [limite de tokens de saída](#output-token-cap). A maioria das respostas é bem mais curta.
- **tokens de entrada** é uma estimativa do que é enviado, com o prompt do sistema e todos os reenvios possíveis. Ela conta um token para cada algarismo ou sinal, um para cada seis letras de uma palavra e um para cada duas letras de um código. O número real costuma ser um pouco menor. A diferença é maior com código e com idiomas que não sejam o inglês. Um limite de solicitações não reduz este número.

Em um agendamento, aparecem o número de execuções, as solicitações de todas as execuções juntas e os tokens de saída de uma execução. A entrada estimada de uma execução está em **Detalhes da solicitação e perguntas**. Um agendamento simulado mostra **0 solicitações**, porque nada é enviado.

O Modelshot não mostra nenhum preço, porque não conhece os preços de um provedor. Para uma estimativa aproximada do custo máximo, consulte no provedor os preços de entrada e de saída, multiplique cada quantidade de tokens pelo preço correspondente e some os dois valores. Em um agendamento, multiplique a soma pelo número de execuções.

O resto da página:

- **Destino** é o endereço de um servidor local.
- **Limites** contém [Máx. de solicitações](#max-requests) e, com o OpenRouter, [Parar após gasto informado (USD)](#stop-after-reported-usd). Os dois podem ser mudados aqui.
- **Prompt do sistema incluído** mostra a instrução completa. A linha só aparece se você escreveu uma.
- **Detalhes da solicitação e perguntas** mostra as configurações e todas as perguntas. Veja [Detalhes da solicitação](#request-details).

O painel ao lado depende do provedor:

- **Autorizar** aparece com provedores na nuvem. O painel pede a chave e a sua autorização. Veja [Autorizar uma execução](#authorize-a-run).
- **Pronto** aparece com servidores locais e simulações. O painel informa para onde as perguntas vão. Com um servidor local, mostra também **O servidor local não informa nenhuma cobrança.** O Modelshot não consegue detectar se esse servidor repassa as perguntas a um serviço pago.
- **Execução de código** aparece se o benchmark contém programas. Veja [Execução de código](#code-execution).

**Criar snapshot** inicia a execução, e **Iniciar agendamento** inicia um agendamento. Se uma caixa vermelha explicar um problema, o painel mostra **Corrija o problema ao lado deste painel para continuar.** Corrija o limite nesta página ou selecione **Voltar** e corrija o formulário.

No terminal, adicione `--dry-run` a `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. O comando mostra a revisão e não envia nada.

### Máx. de solicitações

O número máximo de solicitações em uma execução, inclusive os reenvios. Não é um limite de gastos, porque o custo de cada solicitação varia.

O campo fica na página de revisão, em **Limites**. Deixe-o vazio para fazer todas as perguntas. Nesse caso, ele mostra **Plano completo**.

Digite um número pequeno para um primeiro teste. Com `2`, o Modelshot envia duas solicitações, suficientes para verificar se a chave, o modelo e as configurações funcionam. As outras perguntas recebem o status **Limite da execução**, e o snapshot recebe a etiqueta **Parcial**.

Se o número for pequeno demais para o plano inteiro, uma caixa vermelha informa até onde ele chega, por exemplo **PARCIAL · No máximo 2/12 perguntas (repetidas: 2 + novas: 0), 2/12 tentativas. Os reenvios consomem solicitações. Um limite de solicitações não limita o custo.** Você pode iniciar mesmo assim. As perguntas repetidas, feitas de novo a cada teste, vêm primeiro.

Cada [reenvio](#retries) conta como uma solicitação, por isso uma execução também pode atingir o limite sem que essa caixa apareça. Em um agendamento, o número vale para cada execução, e não para todas juntas.

Um novo teste e um agendamento começam com o número do snapshot que repetem. Por isso, esvazie o campo depois de um teste. Um [perfil de configurações](#settings-profiles) também pode conter o número. Uma mudança na página de revisão retira sua autorização.

Um valor inválido mostra **O máximo de solicitações precisa ser um número inteiro positivo.** ou **O limite de solicitações precisa ser pelo menos 1.**

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio, o plano completo | Um número inteiro a partir de 1 | Não | Sim |

No terminal, use `modelshot snapshot --max-requests 20`.

### Parar após gasto informado (USD)

Encerra a execução quando os custos informados pelo OpenRouter atingem este valor em dólares americanos. A última solicitação pode ultrapassá-lo, por isso ele não é um limite garantido.

O campo fica na página de revisão, em **Limites**. Ele só existe para **OpenRouter**, porque nenhum outro provedor informa o custo de cada solicitação.

O Modelshot soma os custos depois de cada resposta. Com `0.50`, a execução é encerrada antes da próxima pergunta quando 0,50 USD ou mais tiverem sido informados. As perguntas restantes recebem o status **Limite da execução**.

A execução também é encerrada se faltar um custo ou se o OpenRouter informar que outra conta sua paga uma parte. O Modelshot não supõe um valor. Uma solicitação que falhou não tem custo informado, por isso uma única falha encerra a execução. Nesse caso, um valor mais alto não ajuda.

Um valor aqui desativa os [reenvios](#retries).

Em um agendamento, o valor cobre todas as execuções juntas, e a página mostra **O valor em USD vale para o agendamento inteiro.** Cada execução começa com o que sobrou das anteriores.

Um novo teste começa com o valor do snapshot que repete. Se esse snapshot veio de um agendamento, o valor é o saldo com que a execução dele começou, que pode ser muito pequeno. Nesse caso, a página mostra **Este valor vem da referência. Em um agendamento, é o saldo que restava para a última execução.** Confira o valor antes de iniciar.

> Para ter um limite rígido, defina também um na sua conta no provedor.

Use ponto ou vírgula nos centavos, como em `0.05`. Um valor como `1.500` é recusado, porque pode significar duas coisas. Um valor inválido mostra **A parada por gasto precisa ser um valor positivo em USD, como 0,05.** ou **O valor da parada por gasto precisa ser maior que zero USD.** Uma mudança retira sua autorização.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio, sem parada | Mais que 0, com até 18 casas decimais | Não | Sim, como **Parada por gasto** |

No terminal, use `modelshot snapshot --stop-at 0.50`.

### Detalhes da solicitação

Lista as configurações das solicitações, os limites e todas as perguntas da execução.

Abra a linha **Detalhes da solicitação e perguntas** na página de revisão:

- **Entrada** é o tamanho estimado de tudo o que pode ser enviado, em tokens, com o prompt do sistema e todos os reenvios possíveis. A estimativa não inclui o texto que um provedor acrescenta em volta de cada pergunta.
- **Limites** mostra o [tempo limite](#timeout), os [reenvios](#retries) e o limite de solicitações.
- **Parada por gasto** mostra o valor em que a execução é encerrada, se você definiu um. Ele é conferido após cada solicitação.
- **Temperatura**, **Top p** e **Esforço de raciocínio** aparecem se você os definiu.
- **Limite de saída** é o [limite de tokens de saída](#output-token-cap).
- **Ferramentas** mostra **Desativadas**. O modelo não pode pesquisar na internet nem executar programas por meio do Modelshot.
- **Não definidas** lista as configurações que não são enviadas. O provedor decide sobre elas e pode mudar a escolha mais tarde.

Para mudar uma configuração, selecione **Voltar**. Nesta página, só os valores em **Limites** podem ser mudados.

**Revisar perguntas** mostra o texto completo de cada pergunta. Em um agendamento, a lista se chama **Detalhes do benchmark** e mostra só o que se pode saber antes da execução. Com um benchmark incluído no aplicativo, são as perguntas que se repetem, porque cada execução sorteia outras para o resto. Com um benchmark seu, aparecem todas as variantes das perguntas. Veja [Perguntas de uma execução](#questions-in-a-run).

As mesmas configurações são salvas com as respostas. Veja [Modelo e configuração](#model-and-configuration).

No terminal, `modelshot snapshot --dry-run --show-questions` mostra essas informações.

### Autorizar uma execução

Sua autorização para enviar as perguntas a um provedor na nuvem e pagar pelas respostas. Ela é exigida para cada execução ou agendamento e nunca é salva.

O painel **Autorizar**, na página de revisão, exige duas coisas:

1. Uma chave em **Chave de API**. Se você já digitou ou salvou uma para este provedor, ou se há uma no ambiente, ela é usada. A linha abaixo do campo indica qual. Veja [Chave de API](#api-key).
2. A caixa **Autorizo o envio destes prompts e o pagamento desta execução.** marcada. Em um agendamento, o texto é **Autorizo o envio de prompts e o pagamento de todas as execuções deste agendamento.** Uma só autorização cobre então todas as execuções dele.

O botão fica cinza até que as duas existam. A linha abaixo dele informa o que falta: **Falta uma chave de API.**, **Falta sua autorização.** ou **Faltam uma chave de API e sua autorização.**

A caixa é desmarcada quando você muda um limite ou a chave, ou sai da página. Por isso, marque-a por último.

Uma observação informa o que se sabe sobre o custo:

- Com Anthropic, OpenAI e Google Gemini, ela começa com **Gasto exato indisponível.** Eles não informam o custo de cada solicitação, por isso consulte a página de cobrança da sua conta.
- O OpenRouter informa o custo de cada solicitação. Alguns custos podem faltar, e contas vinculadas em outras empresas podem cobrar à parte.

> O Modelshot não pode garantir quanto uma execução vai custar. Defina um limite de gastos na sua conta no provedor antes de iniciar.

Se houver um agendamento ativo com o mesmo provedor, o painel mostra **O agendamento em execução usa uma cópia própria da chave com que começou, até você encerrá-lo.** Mudar a chave aqui não afeta esse agendamento.

Servidores locais e simulações não exigem chave nem autorização.

No terminal, `modelshot snapshot --allow-remote` dá a permissão só para aquela execução. Com `modelshot watch`, ela vale para o agendamento inteiro.

### Andamento da execução

Mostra o andamento da execução atual. Se você parar a execução, as respostas recebidas até o momento são mantidas.

A página mostra o provedor, o modelo, uma célula para cada resposta, **Resposta 5 de 12** e o tempo decorrido. As perguntas são enviadas uma de cada vez. A barra lateral e os atalhos ficam desativados até a execução terminar, exceto **Manual** e F1, que abrem este manual ao lado da execução, e o botão e o atalho que recolhem a barra lateral. A janela pode ser minimizada.

**Parar após esta solicitação** encerra a execução. Uma solicitação em andamento ainda pode terminar, e a resposta dela é salva. Com um provedor na nuvem, ela pode gerar custos. Se o Modelshot estiver aguardando para fazer um reenvio, a espera termina imediatamente e nada mais é enviado. As perguntas que não foram feitas recebem o status **Cancelada**, e aparece **Execução encerrada. As respostas que chegaram estão salvas neste snapshot.** Se nenhuma chegou, o texto é **Execução encerrada antes de chegar uma resposta. O snapshot lista todas as perguntas como não respondidas.**

Se você fechar a janela, o Modelshot pede confirmação. **Fechar** encerra a execução da mesma forma, encerra também um agendamento ativo e fecha a janela quando as respostas estão salvas. Veja [Fechar o Modelshot](#closing-modelshot).

Uma execução também é encerrada antes do fim nestes casos:

- depois de três falhas iguais seguidas, se forem **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** ou **Erro do provedor**. Cada reenvio também conta. Depois que alguma resposta chegou, uma pergunta longa demais não conta.
- quando o provedor recusa a chave ou uma resposta a contém
- quando o provedor pede uma pausa de mais de 30 segundos, ou maior que o tempo limite
- quando atinge o valor de [Máx. de solicitações](#max-requests) ou de [Parar após gasto informado (USD)](#stop-after-reported-usd)

Em todos esses casos, o snapshot é salvo, e cada pergunta sem resposta recebe um status que indica o motivo. Veja [Status das respostas](#response-statuses).

Quando a execução termina, o resultado é aberto. Depois de um novo teste, é aberta a comparação com o snapshot anterior. Se nenhuma resposta chegou inteira, uma mensagem vermelha mostra **Nenhuma resposta pôde receber nota.** com o motivo, por exemplo **O provedor não aceitou a chave de API (HTTP 401).** Ela termina com **Os dados estão salvos em Snapshots.** Se algumas respostas chegaram antes do encerramento, ela começa com o motivo, como **A execução foi encerrada após falhas anteriores**, e informa quantas solicitações não foram enviadas. Veja [As solicitações falham](#requests-fail).

Com um provedor na nuvem ou um servidor local, cada resposta é gravada em um arquivo assim que chega. Se faltar energia ou se não for possível salvar o snapshot no fim, você pode recuperar as respostas até aquele ponto. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Uma execução agendada ocorre em segundo plano. Veja [Agendamento ativo](#active-schedule).

No terminal, cada resposta gera uma linha, e Ctrl+C encerra a execução depois da solicitação em andamento.

## Repetir e agendar

### Testar de novo

Repete as perguntas de um snapshot salvo e compara as respostas.

1. Abra um snapshot e selecione **Testar de novo** no alto.
2. Confira **Modelo que responde**. Em geral, não é preciso mudá-lo.
3. Selecione **Revisar snapshot** e continue como em um novo snapshot. Um provedor na nuvem exige de novo a chave e a sua autorização. Uma simulação começa imediatamente com **Criar snapshot**.
4. Quando a execução termina, a comparação é aberta. Veja [Comparar dois snapshots](#compare-two-snapshots).

As [perguntas repetidas](#glossary) são feitas de novo palavra por palavra. As perguntas novas são outras, e nenhuma delas estava no snapshot repetido. Um benchmark com perguntas fixas repete todas elas.

A página **Testar de novo** mostra:

- **Perguntas a repetir** indica o snapshot, com a hora e as etiquetas **Parcial** e **Simulação**.
- **Modelo que responde** mostra **O mesmo modelo da referência.** ou **Não é o mesmo modelo da referência. O resultado vai comparar dois modelos.** A referência é o snapshot repetido. A linha também avisa se o prompt do sistema dele ficou de fora.
- **Trocar modelo** permite fazer as mesmas perguntas a outro modelo. Com um provedor na nuvem, o campo **Chave de API** fica abaixo. Se você selecionar outro provedor, o nome do modelo, o [endereço do servidor](#server-address) e o [prompt do sistema](#system-prompt) do snapshot anterior não são mantidos. Para usar o prompt também com o outro provedor, selecione **Enviar aqui também**.
- **Configurações avançadas** começa com as configurações do snapshot anterior, inclusive o prompt do sistema. Não as mude se quiser ver diferenças do modelo, e não das configurações. **Seed das novas** define as perguntas novas. Veja [Seed](#seed).

Os limites do snapshot anterior voltam na [página de revisão](#review-requests), inclusive um valor baixo de [Máx. de solicitações](#max-requests) usado em um teste. Não é possível mudar o benchmark, as perguntas extras, a dificuldade nem o número de tentativas, porque então os dois snapshots não poderiam ser comparados.

A referência muda quando a execução termina. O snapshot repetido é fixado como [referência](#baseline), mesmo que você tenha parado a execução antes do fim ou que nenhuma resposta tenha chegado inteira. Um exemplo ou um arquivo de outra pasta só ocupa esse lugar até você fechar o Modelshot. Se você sair desta página antes da execução, com **Começar um novo** ou abrindo outra página, a referência anterior volta. O formulário de um novo snapshot continua como você o deixou.

Em uma comparação, **Testar de novo** repete o snapshot de **Mais recente**. Para medir sempre em relação à mesma referência, abra esse snapshot e inicie o novo teste ali.

**Uma simulação não pode ser comparada com uma execução real.** aparece se você misturar as duas. A execução ainda é possível, mas não gera uma comparação.

Um snapshot de uma [importação de respostas](#manual-import) gera uma nova folha de respostas em vez de uma execução. Arquivos da primeira versão do Modelshot não têm **Testar de novo**.

Um único teste com pontuação menor não prova que o modelo mudou. Veja [Ressalvas](#caveats).

No terminal, `modelshot recheck SNAPSHOT` repete um snapshot. `latest` e `baseline` também servem como nomes.

### Agendamento

Repete um snapshot em um intervalo fixo, por exemplo uma vez por dia durante uma semana. O Modelshot precisa ficar aberto enquanto o agendamento está ativo.

Use um agendamento para um modelo de que você depende: as mudanças aparecem sem que você precise se lembrar de verificar. Abra **Agendamento** na barra lateral ou pressione Ctrl+3.

Se não houver uma referência, a página mostra **Snapshot a repetir**. Escolha um dos 12 snapshots mais novos da lista. Ele é fixado como [referência](#baseline). Para usar um mais antigo, fixe-o antes na [Página Snapshots](#snapshots-page). **Escolher arquivo…** aceita um snapshot de outra pasta, que fica como referência até você fechar o Modelshot. A mesma lista aparece se o snapshot fixado for da primeira versão do Modelshot, porque ele não pode ser repetido. Sem nenhum snapshot salvo, a página mostra **Crie um snapshot primeiro**.

Depois preencha **Agendar novas execuções** de cima para baixo:

- **Perguntas a repetir** mostra a referência. **Escolher outro** abre a lista de novo, e **Manter o atual** a fecha.
- **Modelo que responde** e **Trocar modelo** funcionam como em um [novo teste](#recheck).
- **Quando** tem três opções: [Intervalo](#interval), [Número de execuções](#number-of-runs) e [Primeira execução](#first-run).
- **Configurações avançadas** contém as configurações das solicitações, com provedores na nuvem e servidores locais. Elas começam com as da referência.
- **Detalhes do benchmark** mostra as perguntas, com uma simulação ou com um benchmark seu. Nos outros casos, fica na página de revisão.

O painel conta as perguntas e mostra o plano, por exemplo **7 execuções, uma por dia** e **Primeira execução em 1 dia, a última em 7 dias.** Selecione **Revisar agendamento**, confira as quantidades e selecione **Iniciar agendamento**. Com um provedor na nuvem, uma só autorização e uma só chave cobrem o agendamento inteiro. O agendamento mantém uma cópia própria da chave na memória até terminar. Se você abrir outra página antes de iniciar, o modelo e as configurações voltam aos da referência.

Cada execução refaz as perguntas repetidas e sorteia perguntas novas que não estavam na execução anterior. Ela é salva como qualquer outro snapshot. A referência continua a mesma, por isso você pode comparar cada execução com ela.

Um agendamento não pode misturar respostas simuladas e reais. Nesse caso, a página informa o motivo:

- **A referência é uma simulação. Crie primeiro um snapshot com OpenAI e depois agende-o.** O nome é o do seu provedor. **Criar esse snapshot** abre o formulário correspondente, com o modelo que você selecionou.
- **A referência tem respostas reais. Uma simulação não pode repeti-la.** Selecione um modelo real ou outro snapshot para repetir.

**Importações de respostas não podem ser agendadas. Escolha outro provedor.** aparece com [Importação de respostas](#manual-import).

> Fechar o aplicativo encerra o agendamento. O Modelshot não instala nada que funcione em segundo plano, não inicia sozinho e não mantém o computador ativo. Desative a suspensão automática se as execuções precisam começar no horário.

Se um agendamento terminou enquanto você estava em outra página, esta página informa como, até você fechar a mensagem ou iniciar outro. Veja [Agendamento ativo](#active-schedule).

Para repetir sem o aplicativo, a linha de comando tem um comando parecido. Veja [Comandos para criar e repetir snapshots](#capture-and-repeat-commands).

No terminal, `modelshot watch SNAPSHOT --every 6h` mantém o agendamento enquanto o comando está em execução.

### Intervalo

O tempo entre o início de uma execução agendada e o início da próxima. Intervalos mais curtos enviam mais solicitações.

A opção se chama **Intervalo**. Selecione **1 hora**, **6 horas**, **1 dia** ou **1 semana**, ou digite outro valor no campo ao lado, com um número inteiro e uma letra, sem espaço:

- `s` para segundos
- `m` para minutos
- `h` para horas
- `d` para dias
- `w` para semanas

Por exemplo, `30m` é a cada 30 minutos, e `2d`, a cada dois dias. `1.5h` não funciona, mas `90m` sim.

Um dia é um bom ponto de partida para um modelo pago. Uma execução por hora envia 24 vezes mais solicitações.

Se uma execução durar mais que o intervalo, os horários perdidos são pulados e não são compensados. A próxima começa no próximo horário regular. Duas execuções nunca se sobrepõem.

Enquanto o computador está em suspensão, nenhuma execução começa. Se havia uma prevista para esse período, ela começa cerca de meio minuto depois que o computador é reativado. As outras execuções perdidas são puladas, e as seguintes mantêm o horário regular. Uma execução cujo horário cai durante outra execução é pulada, mesmo que o computador tenha entrado em suspensão nesse período. A página [Agendamento](#active-schedule) mostra quando a próxima começa.

Um valor inválido mostra **Digite um intervalo entre 1 segundo e 365 dias, como 30m, 6h ou 7d.** O botão fica cinza, e a linha abaixo dele mostra **Corrija o intervalo para continuar.**

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| `24h` | De 1 segundo a 365 dias | Não | Não |

No terminal, use `modelshot watch SNAPSHOT --every 6h`, com `s`, `m`, `h`, `d` ou `w` depois do número.

### Número de execuções

O número de snapshots que o agendamento cria antes de terminar. Ele determina o número máximo de solicitações que podem ser cobradas.

A opção se chama **Execuções**. A primeira execução conta, também com **Iniciar agora**. O painel mostra um ponto para cada execução, até 12, e um número como **+18** para as outras.

Com **Intervalo** em **1 dia** e 7 execuções, o agendamento dura uma semana. Com **Rápido**, são 7 vezes 12, ou seja, no máximo 84 solicitações sem reenvios. A página de revisão mostra esse total antes do início.

Todo agendamento tem um fim. Para continuar depois da última execução, inicie outro.

Algumas execuções já mostram quanto a pontuação varia enquanto nada mudou. Sem isso, não é possível avaliar uma queda posterior.

Depois da última execução, aparece **O agendamento foi concluído. As 7 execuções estão salvas em Snapshots.** Isso não significa que todas as respostas receberam nota. Procure a etiqueta **Parcial** na lista.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 7 | De 1 a 100.000 | Não | Não |

No terminal, use `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primeira execução

Inicia a primeira execução imediatamente ou depois de um intervalo. Nos dois casos, ela conta para o número de execuções.

- Com **Iniciar agora** marcado, a primeira execução começa assim que você seleciona **Iniciar agendamento**. Use esta opção se a referência for antiga ou para verificar logo se a conexão funciona.
- Sem essa opção, a primeira execução começa depois de um intervalo. Com **Intervalo** em **1 dia**, é amanhã à mesma hora. Deixe a opção desmarcada se você acabou de criar a referência.

O painel mostra o efeito. Com 7 execuções, uma por dia, o texto é **Primeira execução agora, a última em 6 dias.** ou **Primeira execução em 1 dia, a última em 7 dias.**

Não é possível definir um horário. Para executar toda manhã às nove, inicie o agendamento às nove.

| Padrão | Permitido | Salvo por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Desativada | Ativada ou desativada | Não | Não |

No terminal, `modelshot watch SNAPSHOT --every 6h --start-now` começa imediatamente.

### Agendamento ativo

Mostra quando começa a próxima execução e quantas já começaram. O resto do aplicativo pode ser usado enquanto o agendamento está ativo.

Enquanto há um agendamento, a página **Agendamento** tem a etiqueta **Ativo** e mostra:

- **Próxima execução**, por exemplo **em 5 h 59 min**, ou **Em andamento** e **Resposta 4 de 12** durante uma execução
- uma fileira de pontos para as primeiras 12 execuções, preenchidos para as que já começaram
- a contagem, por exemplo **2 de 7 execuções iniciadas, uma a cada 6 horas**
- **Modelo**, com o provedor e o modelo
- **Comparação**, o snapshot que a execução atual ou a próxima repete: no começo a referência, depois a execução anterior
- **Chave de API**, se o agendamento guarda uma cópia da chave
- **Parada por gasto**, o valor que resta, se você definiu [Parar após gasto informado (USD)](#stop-after-reported-usd)

Na barra lateral, a palavra ao lado de **Agendamento** mostra o estado em qualquer página. **Ativo** significa que o agendamento aguarda a próxima execução. Uma contagem como **3/12** significa que há uma execução em andamento, com 3 de 12 respostas prontas. **Parando** significa que você parou o agendamento e que a última solicitação ainda está em andamento. Se a barra lateral mostra só ícones, uma bolinha ocupa o lugar da palavra.

Os resultados vão para **Snapshots** sem mudar a página em que você está. Para ver o que mudou, abra um deles e selecione **Comparar**. Ele é comparado com a referência.

**Parar agendamento** o encerra a qualquer momento. Uma execução em andamento termina depois da solicitação atual, e as respostas dela são salvas em **Snapshots**. Para mudar algo em um agendamento, pare-o e inicie outro. Só pode haver um de cada vez.

Você pode criar outros snapshots entre duas execuções. Se um deles ainda estiver em andamento na hora de uma execução agendada, a agendada aguarda. Se você tentar iniciar um durante uma execução agendada, aparece só **Já há uma execução em andamento.** Uma execução iniciada por você pode falhar ou ser parada sem encerrar o agendamento.

Ao fechar o Modelshot, a caixa **Fechar o Modelshot?** informa o que será encerrado, como o número de execuções que restam. **Manter aberto** volta, e **Fechar** encerra o agendamento. Se houver uma execução em andamento, a janela continua aberta até as respostas que chegaram serem salvas e depois se fecha sozinha. Veja [Fechar o Modelshot](#closing-modelshot). A janela pode ser minimizada.

O agendamento também termina por conta própria. A mensagem fica na página **Agendamento** e, se você estiver em outra página, aparece ali também.

- **O agendamento foi concluído. As 7 execuções estão salvas em Snapshots.** Todas as execuções foram feitas.
- **O agendamento foi encerrado.** Houve um problema, indicado no texto seguinte.

| Depois de “O agendamento foi encerrado.” | O que significa |
| --- | --- |
| **O gasto informado pelo provedor atingiu o valor da parada por gasto da sessão.** | O valor em dólares americanos foi atingido. |
| **O provedor não informou todo o custo da última execução, por isso a parada por gasto não pode funcionar.** | Faltou um custo, ou outra conta paga uma parte. Consulte o custo na sua conta antes de recomeçar. |
| **A criação do snapshot falhou ou foi encerrada antes do fim. Verifique o status das respostas e o endereço do servidor antes de recomeçar.** | Nenhuma resposta chegou inteira, algumas perguntas não foram enviadas, ou uma resposta continha sua chave de API e foi descartada. |
| **Nenhuma resposta pôde receber nota.** | A execução inteira falhou. O motivo vem em seguida, como uma chave recusada. |

Nos dois últimos casos, abra o snapshot mais novo e confira os [status](#response-statuses). Veja também [As solicitações falham](#requests-fail). Perguntas que ficaram de fora por causa de [Máx. de solicitações](#max-requests) não encerram um agendamento.

No terminal, uma linha mostra quando é a próxima execução, e Ctrl+C encerra o agendamento.

## Resultados

### Página de resultados

Mostra as pontuações de um snapshot, ou a comparação de dois, com acesso a cada resposta.

Um [snapshot](#glossary) é o registro salvo de uma execução. Esta página é aberta quando termina uma execução que você iniciou ou quando você abre um snapshot. Se ela mostrar **Nenhum snapshot aberto**, selecione **Mostrar snapshots** e abra um.

No alto da página:

- O nome do modelo, o provedor e a hora. A hora é em UTC, por isso pode ser diferente da do seu relógio. Pare o ponteiro sobre o nome para vê-lo por inteiro.
- **Simulação** indica respostas predefinidas. **Parcial** indica uma execução com respostas ausentes ou sem nota. **Recuperado** indica uma execução que foi reconstituída depois de uma interrupção e em que todas as respostas têm nota. Veja [Etiquetas Simulação e Parcial](#simulated-and-partial-tags).
- **Testar de novo** abre o formulário para repetir as mesmas perguntas. Veja [Testar de novo](#recheck).
- **Compartilhar** cria uma imagem para uma postagem. Veja [Compartilhar uma imagem](#share-an-image).
- **Exportar relatório** salva o resultado em um arquivo. Veja [Exportar um relatório](#export-a-report).
- O marcador fixa este snapshot como [referência](#baseline). Na própria referência, selecioná-lo não muda nada. Para desafixá-la, use a [Página Snapshots](#snapshots-page).
- **Este snapshot** e **Comparar** alternam entre um e dois snapshots. Veja [Comparar dois snapshots](#compare-two-snapshots).

Abaixo ficam três abas. Pressione `1`, `2` ou `3` para passar de uma a outra quando não estiver digitando.

- **Visão geral** traz a conclusão principal, as pontuações e um mapa de todas as respostas.
- **Respostas** traz os dados de cada resposta. O número ao lado conta todas as respostas ou, em uma comparação, as que mudaram. Veja [Respostas](#answers).
- **Detalhes** traz os fatos e as configurações registrados. Em uma comparação, a aba se chama **Análise** e traz os números de cada tipo de pergunta.

A primeira linha de **Visão geral** é a conclusão, por exemplo **3 de 12 respostas ficaram abaixo da nota máxima** ou **Todas as 12 respostas receberam nota máxima**. Nota máxima significa todos os pontos. A linha só conta respostas que têm nota. **Nenhuma resposta tem nota ainda** significa que nada recebeu nota. **2 respostas aguardam sua revisão** significa que respostas em texto livre precisam de uma [revisão](#review-an-answer). O botão ao lado da linha, como **Ver 3 respostas**, **Ver 2 respostas sem nota** ou **Revisar 2 respostas**, abre as respostas que convém ler primeiro.

Abaixo ficam as duas pontuações, [Repetidas](#replay-score) e [Novas](#fresh-score), depois **Esta execução** e o [mapa de respostas](#answer-map).

**Esta execução** mostra **Benchmark**, o número de **Perguntas** e **Gasto**. Em execuções simuladas, o gasto é **Nenhum, simulação**. Só o OpenRouter informa quanto custou uma solicitação. Com qualquer outro provedor na nuvem, aparece **Gasto exato indisponível**. Isso não significa que a execução foi gratuita, por isso confira sua conta no provedor. Com um servidor neste computador, aparece **O servidor local não informa nenhuma cobrança**.

Em uma comparação, [Teste exato](#interpreting-score-changes) fica no lugar de **Esta execução**, e a página inclui também as [Ressalvas](#caveats). **Testar de novo** e o marcador passam a usar o snapshot mais recente.

Um snapshot da primeira versão do Modelshot não tem abas. As respostas e a seção **Dados do arquivo** aparecem em uma só página. Você pode lê-lo e exportá-lo, mas não pode repetir as perguntas dele em um novo teste.

No terminal, `modelshot inspect SNAPSHOT` mostra um snapshot, e `modelshot compare BASELINE LATEST` mostra dois.

### Comparar dois snapshots

Compara dois snapshots do mesmo benchmark. A referência serve de base, e o snapshot mais recente é comparado com ela.

A forma mais segura é [Testar de novo](#recheck). O novo teste usa as mesmas perguntas repetidas, palavra por palavra, e acrescenta outras novas. A comparação é aberta quando a execução termina. Se nenhuma resposta chegar inteira, aparece só o novo snapshot.

Para comparar snapshots que você já tem:

1. Selecione **Comparar** na [Página Snapshots](#snapshots-page) ou a opção **Comparar** em um resultado aberto.
2. Em **Referência**, abra a lista e selecione o snapshot anterior. Isso também o fixa como referência.
3. Em **Mais recente**, selecione o posterior.

Cada lista começa com o snapshot mais novo. Cada linha mostra o modelo, o benchmark e a hora, porque só é possível comparar duas execuções das mesmas perguntas. Dois snapshots do mesmo segundo mostram também o começo do ID. Um campo mostra **Selecione um snapshot salvo** enquanto nada foi selecionado, e uma lista vazia mostra **Ainda não há snapshots salvos.** Quando há uma referência, o ícone **Comparar com a referência** em qualquer outra linha da página Snapshots abre o par diretamente.

Para mudar um dos dois snapshots depois, selecione o título da comparação, que tem uma pequena seta ao lado do nome do modelo. As duas listas são abertas abaixo dele. Elas se fecham depois da sua seleção ou quando você clica em outro lugar.

Os botões de pasta, **Escolher arquivo da referência…** e **Escolher arquivo do mais recente…**, abrem um arquivo de outro local. Como referência, ele fica fixado só até você fechar o aplicativo.

A primeira linha da comparação conta as perguntas repetidas, por exemplo **2 de 6 perguntas repetidas tiveram pontuação menor**. Se alguma pergunta teve pontuação menor, a linha conta só essas, mesmo que outras tenham tido pontuação maior. A linha seguinte informa o resto. Ela também informa quantas respostas ficam de fora, porque aguardam sua [revisão](#review-an-answer), perderam a nota ou receberam nota de um modo diferente do anterior. O botão abre as respostas que mudaram. **Sem pontuações comparáveis nas perguntas repetidas** significa que nenhuma pergunta repetida recebeu nota da mesma forma nos dois. **As mesmas respostas, avaliadas novamente** significa que um snapshot é uma cópia do outro com notas recalculadas ou revisadas. Nesse caso, o modelo só respondeu uma vez, e uma pontuação diferente não diz nada sobre ele.

Uma caixa âmbar traz um aviso: **As duas seleções são o mesmo snapshot.** ou **Cobertura parcial. As pontuações e as variações usam só as respostas com nota nas duas execuções. Respostas ausentes podem distorcê-las.**

Você pode comparar modelos e configurações diferentes, mas as perguntas precisam ser as mesmas e feitas da mesma forma. Se não forem, aparece **Não é possível parear estes snapshots, porque eles não fizeram as mesmas perguntas da mesma forma.** Uma tabela marca então cada parte como **Igual** ou **Diferente**:

| Parte | O que precisa ser igual |
| --- | --- |
| **Respostas** | As duas simuladas ou as duas reais. |
| **Benchmark** | Tamanho, nível, perguntas extras, arquivo de benchmark e gerador. |
| **Seed das repetidas** | O número que selecionou as perguntas repetidas. |
| **Tentativas** | Quantas vezes cada pergunta foi feita. |
| **Regras da nota** | A versão das regras da nota. |

O gerador é a parte do Modelshot que escreve as perguntas incluídas no aplicativo. Dois textos em **Benchmark** podem parecer iguais e ainda assim ser diferentes, por exemplo nas perguntas extras.

Não é possível corrigir essa diferença em arquivos salvos. Abra um dos dois e selecione **Testar de novo**. Veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

Se não houver tabela, um dos arquivos é da primeira versão do Modelshot. Ele não pode ser comparado com um mais novo, por isso crie um novo snapshot como ponto de partida. Para dois arquivos da primeira versão, **Exportar relatório** cria a comparação em um arquivo.

No terminal, use `modelshot compare BASELINE LATEST`, por exemplo `modelshot compare baseline latest`.

### Pontuação das repetidas

A pontuação média das perguntas que se repetem palavra por palavra a cada novo teste. Use esta pontuação para comparar ao longo do tempo, porque cada resposta forma par com uma resposta anterior à mesma pergunta.

A pontuação é calculada assim:

- Uma resposta recebe uma parte dos pontos possíveis. Com 3 de 4 pontos, recebe 75%.
- Uma pergunta feita várias vezes recebe a média das tentativas com nota.
- A pontuação é a média de todas as perguntas que têm nota. Todas as perguntas têm o mesmo peso.

Se uma execução está incompleta, a contagem vem primeiro e a pontuação depois. Aparecem **4/6 com nota** em letras grandes e, abaixo, em âmbar, **100,0% nas respostas com nota**. A barra cobre então só a parte das respostas com nota, e uma linha tracejada representa o resto. **Sem resposta com nota, não há pontuação** significa que não há valores para calcular a média. Veja [Cobertura das notas](#graded-coverage).

Uma comparação de duas execuções completas mostra também:

- a variação em pontos percentuais, escrita **pp**, com um sinal de mais ou de menos. De 100,0% para 64,0% são menos 36,0 pp.
- um símbolo: seta para baixo para menor, seta para cima para maior, sinal de igual para nenhuma mudança
- a pontuação anterior, como **Antes: 100,0%**, e uma barra de 0 a 100% com uma marca nessa pontuação. A parte perdida aparece em vermelho, e uma parte ganha, em verde.

Se uma das duas execuções tiver lacunas, a própria variação aparece em letras grandes. Abaixo dela ficam a pontuação antes e depois e o número de perguntas em que as duas se baseiam, como **nas 5 perguntas que receberam nota da mesma forma nas duas execuções**. Se cada pergunta foi feita várias vezes, a linha conta as tentativas. Toda resposta com nota em só uma das execuções fica de fora. Se a pontuação de cada execução sozinha for outra, ela aparece em **Todas as respostas com nota:** abaixo. Para a comparação, use o primeiro par.

Uma resposta que recebeu nota por um método diferente do anterior, por exemplo de uma pessoa em vez da verificação automática, também fica de fora.

Um benchmark pequeno varia em passos grandes. Com seis perguntas repetidas, uma pergunta perdida equivale a cerca de 17 pontos. Leia [Como interpretar as diferenças de pontuação](#interpreting-score-changes) antes de confiar em uma diferença.

No terminal, `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST` a mostram, sempre com o número de respostas com nota.

### Pontuação das novas

A pontuação média de perguntas geradas ou selecionadas de novo para cada execução. Mostra se um resultado também vale para perguntas que não estavam no snapshot anterior.

As perguntas novas seguem os mesmos padrões das repetidas, com outros números e outras palavras. Em um benchmark de arquivo, elas são outras variantes das perguntas dele. A pontuação é calculada e mostrada como a [Pontuação das repetidas](#replay-score), também quando faltam respostas.

Leia as duas pontuações juntas. Se as duas caírem, a queda não se limita às perguntas repetidas. Se só uma cair, a causa pode estar em algumas poucas perguntas, por isso leia primeiro essas respostas.

As perguntas novas de duas execuções normalmente são diferentes, por isso nenhuma resposta tem um par para comparar. A comparação usa então grupos da mesma categoria, habilidade e nível, e dá mais peso aos grupos maiores. Ela deixa de fora um grupo que não tem nenhuma resposta com nota em um dos lados ou que recebeu nota por métodos diferentes. Se houver grupos de fora, aparece **nas habilidades que receberam nota da mesma forma nas duas execuções**. Se não sobrar nenhum, aparece um traço com **Nenhuma habilidade recebeu nota da mesma forma nas duas execuções**.

O que esperar:

- Não há teste exato para as novas, e a faixa de incerteza falta com frequência. Ela precisa de pelo menos 12 perguntas com nota de cada lado e duas em cada grupo. **Rápido** nunca tem tantas, e **Normal**, só com um [nível](#difficulty) fixo. Uma [pergunta extra](#extra-tasks) com nota elimina a faixa em qualquer tamanho, porque forma um grupo de uma só.
- Se por acaso os dois snapshots tiverem algumas perguntas novas em comum, os valores descrevem as execuções e nada mais.
- Um benchmark com perguntas fixas não tem perguntas novas, por isso esta pontuação não aparece.

Sem perguntas extras, **Rápido** tem 6 perguntas novas, **Normal** tem 25 e **Aprofundado** tem 50. Veja [Tamanho do benchmark](#benchmark-size).

No terminal, ela fica abaixo da pontuação das repetidas. `modelshot compare BASELINE LATEST --fresh` também mostra as respostas novas.

### Cobertura das notas

A proporção das respostas planejadas que têm nota. Respostas ausentes ou sem nota ficam fora da pontuação, por isso uma pontuação alta com cobertura baixa pode enganar.

O texto ao lado de cada pontuação tem estas formas:

| Texto | O que significa |
| --- | --- |
| **25/25 com nota** | Todas as respostas planejadas têm nota. |
| **4/6 com nota** em letras grandes | Duas de seis não têm nota. A pontuação das outras quatro fica abaixo. |
| **6/6 com nota em cada execução** | Em uma comparação: as duas execuções estão completas. |
| **6/6 com nota antes, 4/6 depois** | Em uma comparação: faltam duas notas no snapshot mais recente. |

Os números contam respostas. Uma pergunta com três tentativas conta três vezes. Um símbolo de aviso e texto em âmbar significam que falta pelo menos uma nota, e o snapshot recebe a etiqueta **Parcial**.

Um exemplo: 12 respostas foram planejadas, 8 estão certas e 4 nunca chegaram. A pontuação das respostas com nota é 100%. Com todas as 12 respostas, ela poderia ter sido qualquer valor de 67% a 100%.

Uma resposta não tem nota por um destes três motivos:

- Ela não chegou, ou não chegou inteira. Veja [Status das respostas](#response-statuses).
- É uma resposta em texto livre que ninguém revisou ainda. Veja [Revisar uma resposta](#review-an-answer).
- É um programa que não foi executado ou que demorou demais. Veja [Execução de código](#code-execution).

As respostas ausentes não são solicitadas de novo depois. Corrija a causa e crie um novo snapshot. Snapshots parciais ficam fora do [histórico de pontuações](#score-history).

No terminal, cada pontuação aparece ao lado do número de respostas com nota e de respostas planejadas. `modelshot inspect SNAPSHOT --only ungraded --list` lista as respostas sem nota.

### Respostas certas no formato errado

O número de respostas com o conteúdo certo que só perderam pontos pelo formato, por exemplo um número em negrito quando a pergunta pede apenas o número. A pontuação não muda.

O Modelshot examina de novo cada resposta que perdeu pontos em **Texto exato** ou **Campos JSON**. Ele encontra a resposta final em negrito, em um bloco de código, depois de **The answer is** ou na última linha de uma explicação, sem usar a resposta esperada. Só depois compara as duas.

| Linha abaixo da pontuação | Significado |
| --- | --- |
| **Respostas certas no formato errado: 3** | Em três casos, a resposta final é a esperada. No mapa e na lista, elas aparecem como **Só formato**. |
| **Respostas pouco claras: 1** | Em um caso, não é possível determinar com segurança qual é a resposta final, como em **42 or 43**, **not 42**, **42 milliseconds** ou **I do not know**, ou o final traz um valor diferente do começo. Ela nunca conta como certa. Na lista, aparece como **Pouco clara**. |

Cada linha só aparece quando há algo para contar. Uma [resposta curta](#grading) não é examinada de novo, porque a forma dela não custa pontos.

Em uma comparação, cada linha mostra os números das duas execuções. Se a pontuação cai enquanto o primeiro número sobe, os pontos perdidos podem vir do formato, e não do conteúdo. Leia essas respostas antes de tirar conclusões.

As respostas pouco claras só são contadas no benchmark incluído no aplicativo e em **Campos JSON**. Ali, todas as outras respostas que perderam pontos dão outro resultado. Em um benchmark de um arquivo, o Modelshot não sabe qual é o formato de um texto exato, então uma resposta que não é contada pode estar errada ou ser pouco clara.

No terminal, `modelshot inspect SNAPSHOT` mostra os dois números ao lado das pontuações, por exemplo **25/25 graded, 3 format-only misses, 1 unclear**, para toda a execução e para cada categoria. `--skills` mostra os números de cada habilidade, e `modelshot compare BASELINE LATEST`, os das duas execuções.

### Como interpretar as diferenças de pontuação

Mostra um teste exato e um intervalo de 95% para as perguntas repetidas. Um valor-p pequeno mostra que a divisão entre ganhos e perdas é improvável por acaso, não que o modelo mudou.

Os modelos podem responder de forma diferente com configurações idênticas. A seção **Teste exato** aparece ao lado das pontuações de uma comparação e trata só das repetidas.

O teste exato é o teste de McNemar. Ele conta as respostas que passaram da nota máxima para menos, ou o contrário, e calcula p: a probabilidade de uma divisão pelo menos tão desigual quanto esta, em qualquer direção, se ganhos e perdas fossem igualmente prováveis. Para nove perdidas e nenhuma ganha, p é 0,0039, mostrado como **em 0,39% das vezes (p = 0,0039).** Para duas perdidas e nenhuma ganha, p é 0,5. O ponto na escala marca p.

| Veredito | O que significa |
| --- | --- |
| **Improvável se nada mudou** | p é 5% ou menos, à esquerda da linha tracejada **Limiar de 5%**. |
| **Inconclusivo** | Não é possível descartar a variação aleatória. |
| **Nada a testar** | Nenhuma resposta passou da nota máxima para menos, nem o contrário. |
| **Sem teste exato** | Cada pergunta foi feita várias vezes, nenhuma recebeu nota da mesma forma nas duas execuções, ou os dois snapshots contêm as mesmas respostas. |

As menores divisões abaixo do limiar são 6 a 0, 8 a 1 e 10 a 2. Com seis perguntas repetidas, todas as seis precisam mudar na mesma direção. Use **Normal** ou **Aprofundado** para detectar mudanças menores.

O **Intervalo exploratório de 95%** estima quanto a variação média depende das perguntas selecionadas. É um intervalo bootstrap, com 4.000 reamostragens das perguntas comparadas. Se o intervalo estiver todo abaixo de zero, quase todas as reamostragens mostram uma queda. Se incluir o zero, a direção é incerta. **Sem intervalo de 95%** traz o motivo: menos de 12 perguntas comparadas ou variações muito parecidas entre si.

**Improvável se nada mudou** não significa:

- Que o modelo foi alterado. As configurações, a carga do provedor e o roteamento das solicitações também podem afetar as respostas.
- Que p é a probabilidade de nada ter mudado.
- Que a mudança é grande ou permanente.

**Inconclusivo** não significa que nada mudou. O benchmark pode ser pequeno demais para detectar a mudança.

Perguntas do mesmo tipo podem falhar juntas, por isso o teste pode exagerar a evidência. Em comparações repetidas, até uma em cada 20 fica abaixo do limiar mesmo que nada tenha mudado.

O teste ignora mudanças entre notas parciais, como de 75% para 50%. O intervalo as inclui, por isso os dois podem discordar.

No terminal, `modelshot compare BASELINE LATEST` mostra o mesmo veredito com p e as contagens usadas no cálculo.

### Mapa de respostas

Mostra cada resposta como um símbolo, em grupos por categoria. Selecione um símbolo para abrir a resposta.

O quadro se chama **Todas as respostas**. Cada linha é uma categoria, e cada coluna é **Repetidas** ou **Novas**. A pontuação fica antes dos símbolos. Em uma comparação, aparecem a anterior e a mais recente, e um símbolo preenchido indica uma diferença em relação à referência.

| Símbolo | Aparência | O que significa |
| --- | --- | --- |
| **Nota menor** | Vermelho preenchido, seta para baixo | Menos pontos que na referência. |
| **Nota maior** | Verde preenchido, seta para cima | Mais pontos que na referência. |
| **Perdeu a nota** | Âmbar preenchido, traço | Com nota na referência, sem nota agora. |
| **Agora com nota** | Cinza preenchido, sinal de mais | Sem nota na referência, com nota agora. |
| **Método de avaliação mudou** | Cinza preenchido, duas setas | Com nota nas duas execuções, mas por outro método, por exemplo antes por uma regra e agora por uma pessoa. As duas notas não são comparadas. |
| **Nota máxima** | Verde claro, marca de certo | Todos os pontos. |
| **Abaixo da nota máxima** | Vermelho claro, X | Pelo menos um ponto perdido. |
| **Só formato** | Contorno vermelho, linhas de texto | Conteúdo certo no formato errado. Mesmo assim, perde pontos. |
| **Sem nota** | Contorno âmbar tracejado, traço | Sem pontuação. Não conta como errada. Uma resposta em texto livre que aguarda sua [revisão](#review-an-answer) também aparece assim, mesmo que a referência tivesse uma nota. |
| **Mesma nota** | Cinza, sinal de igual | Aparece ao lado de uma pontuação, nunca no mapa. |

Com muitas respostas, os símbolos encolhem e perdem os ícones. Um triângulo para baixo indica nota menor, um triângulo para cima, nota maior, um círculo preenchido, uma nota perdida, um anel, uma resposta agora com nota, e um losango, uma resposta avaliada por outro método. Um quadrado claro tem nota máxima, e um com contorno está abaixo dela. Um contorno com uma linha dentro é só formato, e um tracejado está sem nota.

A linha acima do mapa explica os símbolos presentes e os conta, por exemplo **2 com nota menor** ou **2 perderam a nota**. Nela, os erros só de formato aparecem como **com conteúdo certo e formato errado**, e as respostas com outro método como **avaliadas de outra forma**.

Pare o ponteiro sobre um símbolo para ver o ID da pergunta, a habilidade e a nota. Selecione-o para ler a resposta. Com o teclado, pressione Tab até um símbolo do mapa ter contorno, mova-se com as setas e pressione Enter.

Em uma comparação:

- Uma resposta repetida com a mesma nota de antes tem um símbolo claro ou só com contorno, que mostra essa nota.
- A coluna das novas mostra só a **execução mais recente**. Um símbolo das novas é aberto em **Este snapshot**, porque não tem uma resposta anterior.
- O mapa conta respostas, enquanto a primeira linha da página conta perguntas. Os números são diferentes quando as perguntas têm várias tentativas ou quando uma resposta recebeu nota por um método diferente do anterior.

No terminal, `modelshot inspect SNAPSHOT --list` mostra uma linha para cada resposta.

### Ressalvas

Lista as ressalvas da comparação atual. Uma pontuação menor pode ter várias causas e não mostra que o modelo mudou.

A lista aparece ao lado do mapa de respostas ou, em uma janela estreita, abaixo dele. Ela traz as condições encontradas nestes dois arquivos, como dados simulados, respostas que ficaram de fora ou perguntas novas presentes nas duas execuções. [Limitações de uma comparação](#limits-of-a-comparison) explica cada linha.

Uma ressalva vale sempre: **Uma única comparação não comprova uma mudança duradoura em um modelo. Teste de novo para ver se ela se mantém.**

Se houver configurações diferentes, a lista inclui uma linha como **2 configurações são diferentes entre as duas execuções.** Selecione **Ver configurações** para abri-las na aba **Análise**, em **Configurações diferentes**.

Para investigar uma pontuação menor:

1. Confira a [cobertura](#graded-coverage). Respostas ausentes podem mudar uma pontuação.
2. Confira as configurações diferentes. Um limite de saída menor pode truncar respostas.
3. Leia as respostas que mudaram. Um erro de formato não é o mesmo que uma resposta errada.
4. Confira o [teste exato](#interpreting-score-changes).
5. Confira se as [novas](#fresh-score) mudaram na mesma direção.
6. Teste de novo em outro momento.

Relate a observação, não uma causa. “Nove de 25 perguntas repetidas tiveram pontuação menor nesta data com estas configurações” é o que os arquivos mostram. “O modelo piorou” não é.

No terminal, `modelshot compare BASELINE LATEST` mostra os mesmos avisos.

### Respostas

Lista as respostas ao lado da que está selecionada. Use os filtros, a pesquisa e as setas do teclado para passar de uma resposta a outra.

Os filtros ficam abaixo do campo de pesquisa, cada um com o número de respostas:

| Filtro | O que mostra |
| --- | --- |
| **Mudaram** | Só em uma comparação: outra pontuação, uma nota ganha ou perdida, ou outro método de avaliação. |
| **Abaixo da nota máxima** | Respostas que perderam pelo menos um ponto. |
| **Sem nota** | Respostas sem pontuação. |
| **Todas** | Todas as respostas. |

**Abaixo da nota máxima** e **Sem nota** só aparecem quando há respostas assim. A lista é aberta com o primeiro filtro desta tabela que contém alguma. Se você selecionar outro, ele vale até você abrir outro snapshot.

Uma comparação lista só as respostas repetidas, porque as perguntas novas mudam de uma execução para outra. Para ler as respostas novas, selecione **Este snapshot**.

**Pesquisar respostas** procura em IDs de perguntas, categorias e habilidades, e não no texto das respostas. No seu próprio benchmark, também encontra as primeiras palavras de uma pergunta, que são o nome dela na lista. O texto digitado permanece até você apagá-lo, abrir outro snapshot ou selecionar uma resposta em **Visão geral**. Se uma resposta esperada não estiver na lista, confira primeiro este campo. Quando nada corresponde, aparece **Nenhuma resposta encontrada**, e você pode selecionar **Limpar pesquisa**. Se só o filtro ocultar o que corresponde, aparece **Nenhuma resposta encontrada neste filtro**, e você pode selecionar **Pesquisar em todas as respostas**.

Cada linha mostra o símbolo, a habilidade, a pontuação ou **Sem nota** e o ID da pergunta. Se as perguntas foram feitas várias vezes, a tentativa vem depois do ID, como **tentativa 2** ou, em uma lista estreita, **2/3**. Uma pequena observação indica o que há de especial: a pontuação anterior, como **antes: 100,0%**, **Agora sem nota**, **Agora com nota**, **Método de avaliação mudou**, **Só formato**, **Pouco clara**, **A revisar**, **Sem nota** ou um [status](#response-statuses). **A revisar** indica uma resposta em texto livre que aguarda sua [revisão](#review-an-answer).

Para percorrer a lista:

- Pressione a seta para baixo ou J para a próxima resposta, e a seta para cima ou K para a anterior. Enquanto você digita no campo de pesquisa, só as setas funcionam assim.
- Ou use os dois botões de seta acima dos dados, **Próxima resposta** e **Resposta anterior**. **3 de 12** ao lado deles é a sua posição na lista.

Arraste a linha entre a lista e os dados para dar mais espaço a um dos dois. O Modelshot guarda a largura. Um clique duplo na linha restaura a largura original. Com o teclado, pressione Tab até a linha ficar marcada e depois a seta para a esquerda ou para a direita.

No terminal, `modelshot inspect SNAPSHOT --list` as lista, com `--only below` ou `--only ungraded` para uma parte. `modelshot compare BASELINE LATEST --only changed` mostra as que mudaram.

### Dados de uma resposta

Mostra a pergunta, a resposta esperada, a resposta do modelo e o motivo de cada ponto perdido.

As primeiras linhas mostram a habilidade, a categoria, o ID da pergunta e, se houver várias, a tentativa. Abaixo delas:

- **Pergunta** é o texto enviado ao modelo.
- **Resposta esperada** é a resposta certa conhecida. O modelo nunca a recebeu. O texto cinza abaixo a explica.
- **Resposta do modelo** é o que voltou, exatamente como foi registrado. Os sinais que o modelo usou para negrito, títulos ou código aparecem como simples sinais, sem formatação. Uma linha longa continua na seguinte se a janela for estreita demais. **Texto vazio** significa que não havia nenhum caractere.
- **Motivo da nota** lista cada regra com os pontos dela, como **1/1 Resposta exata**. Para um ponto perdido, também mostra o que era esperado e o que foi encontrado.

Você pode selecionar qualquer parte desses textos, e um botão em cada um copia tudo. Um texto com mais de 24 linhas ou cerca de 3.200 letras aparece encurtado até você selecionar **Mostrar todas as 40 linhas** ou **Mostrar o texto inteiro**. **Mostrar menos** o recolhe de novo.

Ao lado de **Motivo da nota** está a origem da nota: **Verificação automática**, **Revisão humana** ou **Modelo juiz**. Veja [Regras da nota](#grading).

Em uma comparação, **Antes** e **Depois** ficam lado a lado com as pontuações, ou um abaixo do outro se houver pouco espaço. As linhas diferentes têm um fundo colorido e uma barra à esquerda, e nas palavras diferentes a cor é mais forte. A cor não afeta a pontuação. Se não houver diferença, aparece **As duas respostas são idênticas, caractere por caractere.** Uma mudança que não se vê tem uma linha própria: **As palavras são idênticas. Só as quebras de linha são diferentes, como uma no final.**

Se nada voltou, aparecem **Sem resposta** e o [status](#response-statuses). Uma resposta que foi truncada ou não foi confirmada aparece, mas **Sem nota** indica que ela fica de fora. Em uma resposta completa, **Sem nota** traz um destes motivos:

| Mensagem | O que significa |
| --- | --- |
| **Aguarda a revisão por critérios, feita por uma pessoa ou por um modelo juiz.** | Uma resposta em texto livre precisa de uma [revisão](#review-an-answer). |
| **A execução de código não foi permitida desta vez, por isso este programa foi salvo e não foi executado.** | A caixa da [execução de código](#code-execution) não estava marcada. |
| **A sandbox não estava disponível ou falhou, por isso este programa está sem nota. Os diagnósticos dizem o motivo.** | O ambiente protegido para programas, que precisa do Docker, não estava pronto ou falhou. Veja [Execução de código](#code-execution). |
| **O tempo limite da sandbox foi ultrapassado. Sem nota.** | O programa demorou demais. |

Algumas partes ficam recolhidas. Selecione uma linha para abri-la:

- **Mais 28 critérios perderam pontos** e **3 critérios receberam todos os pontos** encurtam uma lista longa de regras.
- **Metadados da resposta** traz o status, o nome do modelo, a versão e o número da solicitação que voltaram, o tempo em milissegundos, os tokens, os envios anteriores que falharam e qualquer custo informado. Tokens são os pedaços de texto que os provedores contam. **desconhecido** significa que o provedor não informou.
- **Testes e diagnósticos** traz os casos de teste de um programa. Acima fica o caso mais simples que deu errado, como **Menor falha observada, valendo pontos** ou **Menor falha observada, diagnóstico**. Casos de diagnóstico são testes extras que nunca mudam a pontuação.
- **Nota original e histórico de revisões** traz todas as notas anteriores.
- **Respostas inutilizáveis do juiz (nota mantida)** traz respostas de um [modelo juiz](#ai-judge) que não puderam ser usadas.

Uma resposta completa que aguarda uma nota tem o botão **Revisar esta resposta**. Em **Este snapshot**, uma que já tem nota tem **Revisar resposta**. Veja [Revisar uma resposta](#review-an-answer).

No terminal, `modelshot inspect SNAPSHOT --task ID` mostra esses dados. `--text` mostra a pergunta e as respostas como foram escritas, e `--field answer`, só um desses textos.

### Status das respostas

O resultado de cada solicitação e o motivo pelo qual uma resposta pode não ter nota. Solicitações que falharam nunca contam como respostas erradas.

| Status | O que aconteceu | O que você pode fazer |
| --- | --- | --- |
| **Completa** | A resposta chegou inteira. | Nada. Se ela não tem nota, veja [Dados de uma resposta](#evidence-for-one-answer). |
| **Ausente** | A folha de respostas não tinha uma resposta aqui. | Preencha-a e importe de novo. Veja [Importação de respostas](#manual-import). |
| **Tempo esgotado** | A resposta demorou demais. | Aumente [Tempo limite](#timeout). |
| **Limite do provedor** | Você enviou solicitações com mais frequência do que o provedor permite. | Aguarde ou aumente [Reenvios](#retries). |
| **Erro de conexão** | A solicitação falhou no caminho. | Verifique a rede ou seu servidor local. |
| **Erro do provedor** | O provedor retornou um erro. | Leia o código, como `HTTP 500`, em **Metadados da resposta**. |
| **Recusa em responder** | O provedor informou uma recusa ou um filtro. | Leia o texto, se houver algum. |
| **Truncada** | A resposta foi truncada no limite de saída ou no tamanho que o modelo suporta. | Aumente [Limite de tokens de saída](#output-token-cap). Se chegaram menos tokens que esse limite, o modelo precisa de um contexto maior. |
| **Limite da execução** | Não foi enviada. A execução atingiu um limite que você definiu. | Aumente [Máx. de solicitações](#max-requests) ou o valor da [parada por gasto](#stop-after-reported-usd). |
| **Cancelada** | A execução foi cancelada antes desta pergunta. | Deixe a próxima execução terminar. |
| **Interrompida** | A execução foi encerrada antes de a resposta ser salva. | Execute de novo. |
| **Não enviada** | A execução foi encerrada depois de falhas anteriores. | Procure a causa nas respostas anteriores que falharam. |
| **Descartada** | A resposta continha sua chave de API e não foi guardada. | Verifique o servidor e o prompt do sistema. Considere trocar a chave. |
| **Não confirmada** | Um servidor local não informou que a resposta estava completa. | Leia o texto. Ele é guardado, mas não recebe nota. |
| **Resposta inválida** | A resposta não tinha texto utilizável ou tinha mais de 32 KiB, cerca de 32.000 letras. Ou um provedor na nuvem a encerrou de um modo que o Modelshot não conhece. | Leia o texto, se houver algum. Verifique o [endereço](#server-address) de um servidor local. |

A parada por gasto também encerra a execução depois de uma solicitação cujo custo não foi informado ou foi cobrado de uma conta vinculada. Nesse caso, um valor maior não ajuda. A mensagem no fim da execução informa qual dos dois casos ocorreu. Uma conta vinculada é uma chave própria que você informou na página do OpenRouter.

Os dados da resposta, os **Metadados da resposta** e o [Dados do arquivo](#record) usam um nome mais longo para quatro deles: **Não enviada por causa do limite de solicitações ou da parada por gasto**, **Não enviada após falhas anteriores**, **Repetição de credencial bloqueada (resposta descartada)** e **Motivo do término desconhecido (conclusão não confirmada)**.

A execução é encerrada depois de uma chave recusada, de uma resposta descartada ou de três falhas iguais seguidas. Só **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** e **Erro do provedor** contam como essas falhas. Depois de **Resposta inválida**, **Truncada** ou **Recusa em responder**, ela continua com a próxima pergunta. Depois que alguma resposta chegou, ela também continua após uma pergunta que não cabe no contexto do modelo, ou para a qual falta memória no computador. Ela também é encerrada quando o provedor pede uma espera de mais de 30 segundos ou maior que o seu tempo limite. As perguntas restantes recebem o status **Não enviada**, mesmo quando a causa foi o limite do provedor.

> Uma solicitação que falhou ainda pode ter sido cobrada. Isso vale principalmente para **Tempo esgotado** e **Interrompida**.

Um status em um arquivo salvo não pode ser mudado. Corrija a causa e depois teste de novo ou crie um novo snapshot. [As solicitações falham](#requests-fail) trata das causas em detalhe.

No terminal, `modelshot inspect SNAPSHOT --only ungraded` mostra o status de cada resposta sem nota e o motivo que o provedor informou.

### Regras da nota

Regras fixas dão nota à maioria das respostas, por isso a mesma resposta sempre recebe a mesma nota. As respostas em texto livre recebem nota de uma pessoa ou de um modelo juiz.

Cada pergunta tem uma destas regras:

| Regra | Pontos | O que dá os pontos |
| --- | --- | --- |
| **Texto exato** | 1 | Os mesmos caracteres da resposta esperada. Um espaço ou uma palavra a mais perde o ponto. |
| **Campos JSON** | 1 pela forma, 1 por campo | Exatamente os campos pedidos, cada um com o valor certo. |
| **Resposta curta** | 1 | A resposta final do modelo está certa, como em “The answer is: 42”. Sem palavras assim, a resposta precisa estar sozinha na primeira ou na última linha, ou em uma frase que repita a pergunta. Maiúsculas e o formato de um número não importam. A unidade que a pergunta indica pode faltar, e uma opção vale pela letra ou pelo texto. |
| **Texto livre** | 1 por critério | Uma pessoa ou um modelo juiz indica que o critério foi atendido. |
| **Programa em Rust** | 31 | O programa é executado, e cada um dos 30 casos de teste está certo. |

JSON é um formato rígido para escrever valores com nome, como `{"total": 7}`. Alguns benchmarks do marketplace usam **Resposta curta**, e [suas próprias perguntas](#grading-method) também podem usá-la. Rust é uma linguagem de programação. Um programa que não pode ser compilado ou que termina com um erro não recebe pontos. Um programa que não foi executado não tem nota.

**Resposta curta (BBEH v1)** é a primeira versão dessa regra. O [Exemplo público](#public-example) e as versões anteriores dos benchmarks compartilhados a mantêm, para que as pontuações deles continuem comparáveis. Ela lê o que vem depois de `The answer is` ou de `The final answer is`, com ou sem dois-pontos e escrito exatamente assim, ou então uma primeira linha que seja só a resposta. Com ela, `Answer: 42` e `**The answer is:** 42` não recebem pontos, e `1,000` é diferente de `1000`.

**Sem nota** no lugar dos pontos significa que não havia nada para receber nota ou que ninguém revisou a resposta ainda. Uma resposta assim fica fora da média. Veja [Cobertura das notas](#graded-coverage).

No benchmark incluído no aplicativo, as perguntas sobre JSON e sobre normas usam **Campos JSON**, e as outras usam **Texto exato**. As [perguntas extras](#extra-tasks) acrescentam um reparo de código com campos JSON, uma resposta em texto livre e um programa em Rust. A pontuação de uma resposta são os pontos recebidos divididos pelos pontos possíveis.

Uma resposta pode ter o conteúdo certo e ainda assim perder pontos pela forma, por exemplo um número certo entre marcas de código. Os pontos continuam perdidos, porque a pergunta pediu aquela forma. Em **Texto exato** e **Campos JSON**, uma linha abaixo de **Motivo da nota** separa as duas coisas, como **Conteúdo confere · Formato não confere**, e traz o motivo:

- **confere** ou **não confere** depois de **Conteúdo** indica se o conteúdo estava certo.
- Depois de **Formato**, indica se a forma estava certa.
- **pouco claro** significa que a resposta não dá um único resultado final.
- **não verificado** significa que a verificação não conseguiu decidir.

**Lida como** cita a resposta final encontrada, se o texto contém mais do que isso. Se o conteúdo está certo, a resposta é marcada como **Só formato** e [contada ao lado da pontuação](#right-answers-in-the-wrong-format).

Uma [revisão](#review-an-answer) substitui a nota automática. A original permanece no arquivo.

No terminal, `modelshot inspect SNAPSHOT --task ID` mostra cada regra e os pontos dela.

### Revisar uma resposta

Registra a nota que você dá a uma resposta. Use a revisão para respostas em texto livre, que não têm nota automática, ou para substituir uma nota automática.

1. Abra o snapshot, selecione **Este snapshot**, depois **Respostas**, e selecione a resposta. Em uma comparação, você também pode revisar uma resposta que aguarda nota. Nesse caso, ao salvar, você sai da comparação e o novo snapshot é aberto.
2. Selecione **Revisar esta resposta** se ela aguardar uma nota ou **Revisar resposta** se já tiver uma. Só respostas com o status **Completa** têm esse botão. Em uma janela larga, o formulário mostra ao lado a resposta do modelo, a pergunta e a resposta esperada.
3. Digite seu nome ou suas iniciais em **Nome do revisor**.
4. Em cada critério, selecione **Não atende** ou **Atende**. No início, nada está selecionado.
5. Escreva o motivo no campo **Justificativa (obrigatória)** abaixo, por exemplo a frase que foi decisiva.
6. Selecione **Salvar revisão**.

Uma pergunta que pede texto livre tem critérios próprios, que valem um ponto cada. Qualquer outra pergunta tem só um: **A resposta atende por completo à pergunta, inclusive no formato pedido?** Sua decisão dá então a nota máxima ou nenhum ponto.

Salvar cria um novo snapshot e o abre. Aparece **Revisão salva em um novo snapshot. O anterior não foi alterado.** A nota original permanece com a resposta em **Nota original e histórico de revisões**. A lista mantém o filtro e a pesquisa. Em **Sem nota**, ela passa para a próxima resposta que aguarda, para você revisar uma após a outra. Cada revisão cria mais um snapshot, e o mais novo contém todas as suas revisões.

O que você escreveu não se perde por acidente. Esc só fecha o formulário enquanto ele está vazio. Depois disso, ele permanece aberto e mostra **Salve esta revisão ou escolha “Cancelar” para descartá-la.** O botão **Cancelar** o fecha e descarta o que você escreveu. Se você fechar o Modelshot, ele pede confirmação.

> Seu nome e seus motivos são salvos no snapshot e aparecem nos relatórios completos.

Se faltar algo, uma mensagem indica o quê: **Digite o nome do revisor (até 256 bytes).**, **Indique se a resposta atendeu ao critério 1.** ou **Informe o motivo para o critério 1 (até 2.048 bytes).** Um byte é mais ou menos uma letra. Um nome ou um motivo que parece uma chave de API é recusado, porque ficaria salvo no snapshot.

Uma comparação só pareia respostas que receberam nota pelo mesmo método. Se você revisar uma resposta em um snapshot, revise a mesma resposta no outro. Snapshots com uma revisão ficam fora do [histórico de pontuações](#score-history).

No terminal, `modelshot review SNAPSHOT` lista as respostas que aguardam sua revisão, e `modelshot review SNAPSHOT --task ID` mostra uma delas e como dar a nota.

### Dados do arquivo

Metadados do snapshot: modelo, data, número de solicitações e custo conhecido.

| Linha | O que significa |
| --- | --- |
| **Provedor** | O serviço ou programa que recebeu as perguntas. |
| **Criado** | Quando o snapshot foi criado, em UTC. Depois de uma revisão ou de um recálculo de notas, é a hora dessa etapa. |
| **Respostas** | Quantas respostas têm cada [status](#response-statuses). |
| **Plano** | As perguntas por grupo e nível e as respostas planejadas. |
| **Gasto** | O custo, até onde foi informado. |
| **Cobrança** | O que este provedor informa e o que não informa. |
| **Tipo** | Como o snapshot surgiu. |
| **Integridade** | Se o conteúdo corresponde à soma de verificação. |
| **Arquivo** | Onde o arquivo está. |

**Plano** mostra o número de perguntas. Em **6 repetidas (2/2/2)**, os três números são as perguntas dos níveis 1, 2 e 3. **sem perguntas novas · benchmark fixo** significa que o benchmark não tem perguntas novas.

**Gasto** mostra **Gasto exato indisponível** se um provedor na nuvem não informou nada, e **O servidor local não informa nenhuma cobrança** com um servidor neste computador. Só o OpenRouter informa quanto custou uma solicitação, por exemplo **Custo informado pelo OpenRouter para 2 respostas: 0,0024 USD**. O valor pode ser uma soma parcial. **total indisponível** significa que algumas solicitações não tinham um custo informado ou que uma conta vinculada pode cobrar à parte. Em uma execução simulada, aparece **Nenhum. Respostas simuladas nunca são cobradas.**

**Tipo** é uma destas opções:

- **Primeira execução**: um primeiro snapshot, que não repete nenhum anterior.
- **Novo teste**: a repetição de um snapshot anterior.
- **Revisão humana**: pelo menos uma resposta foi revisada, por uma pessoa ou por um modelo juiz.
- **Recálculo de notas**: as respostas salvas receberam nota de novo.
- **Falha do modelo juiz**: um modelo juiz não deu uma avaliação utilizável.
- **Recuperação**: salvo a partir de uma execução interrompida.
- **Demonstração**: gravado pela primeira versão do Modelshot.

**SHA-256 verificado** significa que o conteúdo corresponde à soma de verificação guardada com ele, ou seja, que o arquivo não foi danificado nem alterado por acidente. Isso não prova quem escreveu o arquivo nem que as respostas são reais. Quem altera um arquivo de propósito pode calcular uma nova soma de verificação.

A aba **Visão geral** mostra um resumo destes dados em **Esta execução**, com o nome do **Benchmark** e o número de **Perguntas**. Abaixo da lista, **Recalcular notas offline** verifica as pontuações de novo. Veja [Recalcular notas offline](#regrade-offline).

No terminal, `modelshot inspect SNAPSHOT` começa com esses dados. `modelshot verify SNAPSHOT` verifica o conteúdo e as notas automáticas.

### Recalcular notas offline

Dá nota de novo às respostas salvas e compara o resultado com as pontuações salvas. Nenhuma solicitação é enviada.

O botão está em **Detalhes**, abaixo de [Dados do arquivo](#record). O resultado esperado é esta mensagem: **O recálculo offline confirmou todas as notas salvas. Não há mudanças para salvar.** Ela significa que cada nota automática resulta da resposta salva e das regras.

Um novo snapshot só é salvo se uma pontuação mudar. Isso não deveria acontecer, porque o Modelshot faz a mesma verificação cada vez que abre um arquivo e recusa um arquivo com outras pontuações.

O recálculo não:

- consulta o modelo de novo
- executa de novo um programa salvo. Ele usa a saída que foi registrada.
- muda uma [revisão](#review-an-answer) nem consulta um [modelo juiz](#ai-judge)

Para dar nota a uma resposta que não tem, veja [Status das respostas](#response-statuses) e [Revisar uma resposta](#review-an-answer). O recálculo não pode fornecê-la.

O comando `modelshot regrade` faz o mesmo. Ele salva um arquivo novo se alguma nota mudou, ou sempre com `--out`. Veja [Comandos de notas e revisão](#grading-and-review-commands).

No terminal, use `modelshot regrade SNAPSHOT`.

### Modelo juiz

Um segundo modelo que dá nota a respostas em texto livre. O aplicativo mostra as avaliações e o custo dele, mas só a linha de comando pode iniciar um modelo juiz.

A seção só aparece em **Detalhes** se um modelo juiz tiver sido usado. Ela tem estas linhas:

- **Juiz** é o provedor do modelo juiz. O nome do modelo está junto à resposta, em **Nota original e histórico de revisões**.
- **Respostas** conta as respostas dele e quantas chegaram **sem avaliação utilizável**.
- **Gasto** é o custo informado, como **Custo informado:** e o valor. **(parcial)** significa que uma parte é desconhecida. **Gasto exato do modelo juiz indisponível** significa que nada foi informado.
- **Cobrança** mostra o que este provedor informa e o que não informa.

Esse custo é separado do gasto do modelo que você testa. Um snapshot avaliado por um modelo juiz também contém os custos anteriores de juiz do snapshot de origem, por isso não some os valores dos dois.

O comando avalia uma resposta em texto livre por vez:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` é o snapshot, e `replay-007` é o ID da pergunta na lista em [Respostas](#answers). O modelo juiz recebe a pergunta, a resposta esperada, os critérios e a resposta. Um provedor na nuvem também precisa de `--allow-remote`. O resultado é um novo snapshot. Veja [Comandos de notas e revisão](#grading-and-review-commands).

> Um modelo juiz em um provedor na nuvem recebe sua pergunta e a resposta esperada dela, e o provedor pode cobrar de você por cada solicitação.

A avaliação é a opinião de outro modelo. Ela pode estar errada, e palavras na resposta podem induzi-lo ao erro. Leia você mesmo alguns dos motivos. Eles ficam em **Motivo da nota**, com a indicação **Modelo juiz**.

Se a resposta do modelo juiz não puder ser usada, a nota anterior é mantida, e o comando termina com um erro. Mesmo assim, a resposta dele é salva junto à resposta avaliada, em **Respostas inutilizáveis do juiz (nota mantida)**.

No terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` consulta um modelo. Só o terminal pode iniciar isso.

### Pontuação por habilidade

A pontuação de cada habilidade em um snapshot. Mostra se os pontos perdidos se concentram em uma habilidade.

Ela faz parte da aba **Detalhes**. Em uma comparação, aparecem no lugar dela as [Variações por tipo de pergunta](#changes-by-task-group).

| Coluna | O que significa |
| --- | --- |
| **Habilidade** | A categoria e a habilidade, como Raciocínio / Precedência. |
| **Grupo** | **Repetidas** ou **Novas**. |
| **Pontuação** | A média das perguntas com nota. Um traço significa nenhuma. |
| **Com nota** | Respostas com nota e respostas planejadas. Em âmbar se faltarem algumas. |
| **Amplitude por pergunta** | Só com várias tentativas: quanto as pontuações de uma mesma pergunta diferem. |

Depois da contagem pode aparecer **1 erro só de formato** ou **1 pouco clara**. Consulte [Respostas certas no formato errado](#right-answers-in-the-wrong-format).

Para a amplitude, o Modelshot subtrai a pontuação mais baixa da mais alta em cada pergunta e calcula a média dessas diferenças. Com 0,0%, cada pergunta feita várias vezes teve sempre a mesma pontuação. Uma amplitude alta significa que respostas isoladas deste modelo dizem pouco. Um traço significa que nenhuma pergunta tem duas respostas com nota.

Com **Rápido**, cada linha contém uma só pergunta. Ali, uma pontuação baixa ou máxima reflete uma só resposta, e não uma habilidade. A observação **Pontuações extremas podem limitar a sensibilidade.** abaixo da tabela significa que uma pontuação de 100% não pode mostrar uma melhora, e uma de 0%, uma piora.

Duas observações podem aparecer abaixo de uma habilidade com pelo menos 12 perguntas em um grupo, todas com nota:

- **Possível teto · tudo com nota máxima**: as perguntas podem ser fáceis demais para mostrar uma melhora.
- **Possível piso · tudo zero**: as perguntas podem ser difíceis demais para mostrar uma piora.

O benchmark incluído no aplicativo tem menos perguntas por habilidade, por isso essas observações só aparecem com um benchmark de arquivo. Nesse caso, perguntas mais difíceis ou mais fáceis no arquivo podem mostrar mais. Execuções simuladas nunca as recebem.

No terminal, `modelshot inspect SNAPSHOT --skills` mostra esta tabela.

### Modelo e configuração

As configurações solicitadas e o modelo e a versão informados pelo provedor. Use esses dados para encontrar diferenças de configuração entre duas execuções.

Esses dados fazem parte da aba **Detalhes** e têm dois grupos.

**Solicitação** traz o que você definiu:

| Linha | O que significa |
| --- | --- |
| **Modelo** | O [identificador do modelo](#model-identifier) que você digitou. |
| **Alvo** | O que foi testado: **API**, **Modelo local**, **Simulação**, **Aplicativo para consumidores**, **Agente** ou **Desconhecido**. |
| **Endpoint** | O [endereço](#server-address) de um servidor local, se você definiu um. |
| **Limites** | [Tempo limite](#timeout), [reenvios](#retries) e [limite de solicitações](#max-requests). |
| **Parada por gasto** | O [gasto informado em USD](#stop-after-reported-usd) que encerra a execução, se você o definiu. |
| **Temperatura**, **Top p**, **Esforço de raciocínio** | As configurações que você definiu. |
| **Limite de saída**, **Prompt do sistema** | A resposta mais longa permitida e o seu texto antes de cada pergunta. |
| **Ferramentas** | Se o modelo podia usar outros programas. O próprio Modelshot nunca permite isso. |
| **Não definidas** | Configurações que você deixou vazias, decididas pelo provedor. |
| **Tentativas**, **Seeds** | Quantas vezes cada pergunta foi feita e os números que selecionaram as perguntas. |

Um benchmark de arquivo acrescenta **Benchmark** e, se o arquivo os contiver, **Autor**, **Licença**, **Fonte**, **Seleção** e **SHA-256**. Os quatro primeiros são declarações do autor. **SHA-256** é uma soma de verificação do conteúdo do arquivo, conferida pelo Modelshot.

**Resposta** traz o que o provedor informou e o que o Modelshot mediu:

| Linha | O que significa |
| --- | --- |
| **Modelo**, **Versão**, **Host** | O modelo que respondeu, a versão dele e o serviço que o executou, nas palavras do provedor. |
| **Fingerprint** | Um código que alguns provedores enviam para a configuração atual deles. |
| **Digest local** | A soma de verificação de um arquivo de modelo no Ollama. |
| **Quantização** | Como o arquivo do modelo está comprimido, por exemplo `Q4_K_M`. Só o Ollama informa. |
| **Latência** | O tempo por resposta em milissegundos. |
| **Reenvios usados** | Solicitações que precisaram ser repetidas. |
| **Tokens de entrada**, **Tokens de saída**, **Tokens de raciocínio** | Os pedaços de texto que o provedor contou e em quantas respostas. |
| **Não informados** | Todo o resto que ninguém informou. Não significa zero nem desativado. |

Se as respostas vierem de várias versões ou de vários hosts, essas linhas se repetem.

Em **Latência**, metade das respostas levou no máximo a **mediana**, e 95 de cada 100 levaram no máximo o **p95**. O tempo inclui os reenvios e as pausas entre eles.

As configurações têm seções próprias: [Temperatura](#temperature), [Top p](#top-p), [Limite de tokens de saída](#output-token-cap), [Esforço de raciocínio](#reasoning-effort), [Prompt do sistema](#system-prompt) e [Seed](#seed).

Em uma comparação, a aba **Análise** lista as diferenças em **Configurações diferentes**. Veja [Limitações de uma comparação](#limits-of-a-comparison).

Um provedor pode manter o nome de um modelo e trocar o que está por trás dele. Um nome, uma versão ou um fingerprint igual não prova que o mesmo modelo respondeu.

No terminal, `modelshot inspect SNAPSHOT` lista o que foi solicitado e o que o provedor informou.

### Variações por tipo de pergunta

As pontuações de cada categoria antes e depois, com todas as variações na mesma escala. Mostra quais categorias explicam uma diferença.

É a parte principal da aba **Análise** em uma comparação. **Repetidas, todas** e **Novas, todas** cobrem o benchmark inteiro, e as categorias ficam abaixo de cada uma.

| Coluna | O que significa |
| --- | --- |
| **Antes**, **Depois** | As duas pontuações. Os números pequenos são as respostas com nota e as planejadas, em âmbar se faltarem algumas. |
| **Variação** | A diferença em pontos percentuais. |
| O gráfico | Um ponto na posição da variação. Uma barra mostra o intervalo de 95%. Em uma janela muito estreita, ele não aparece. |
| **Teste exato** | p das repetidas. Uma categoria também tem **Holm** abaixo. |

**Antes** e **Depois** usam só as respostas com nota pelo mesmo método nas duas execuções. Por isso, podem ser diferentes das pontuações que cada snapshot mostra sozinho. Um traço significa que nenhuma pergunta desse grupo recebeu nota da mesma forma nas duas.

Um ponto é vermelho para menor, verde para maior e cinza para nenhuma mudança. Um ponto vazado não tem intervalo. Os motivos mais comuns são poucas perguntas, respostas que quase não variam ou perguntas novas que estavam nas duas execuções. Pare o ponteiro sobre uma linha para ler o motivo.

O teste exato e o intervalo são explicados em [Como interpretar as diferenças de pontuação](#interpreting-score-changes). Na estatística, o teste se chama teste exato de McNemar. Ele conta as respostas que passaram da nota máxima para menos, ou o contrário. Um traço significa que não há teste. Isso vale para todas as novas, para perguntas feitas várias vezes e para dois snapshots com as mesmas respostas.

Com várias categorias, uma delas pode ficar abaixo do limiar de 5% por acaso. **Holm** é o p depois de uma correção para isso, que leva o nome do autor. Ele nunca é menor que p. Em uma categoria, leia **Holm**. Em **Repetidas, todas**, leia p.

Um exemplo de uma execução simulada com **Normal**: **Repetidas, todas** caiu 36,0 pp com p = 0,0039. Programação perdeu todas as suas cinco perguntas, o que dá p = 0,0625 e Holm 0,3125. Portanto, a queda geral seria rara por acaso, mas cinco perguntas são poucas para ter certeza só sobre programação.

Defina sua pergunta antes de ver os resultados. Selecionar a maior variação entre muitas linhas exagera a significância dela.

No terminal, `modelshot compare BASELINE LATEST --skills` mostra as pontuações de cada habilidade nos dois snapshots.

### Limitações de uma comparação

Lista condições nos dois arquivos que podem distorcer a comparação. Confira cada uma antes de interpretar uma diferença.

Fica na aba **Análise**, em **Interpretação**, ao lado da tabela ou, em uma janela que não seja larga, abaixo dela. Primeiro aparece quantas respostas foram pareadas, como **25/25 tentativas de perguntas repetidas pareadas.**, e por que falta um intervalo. Os motivos mais comuns são poucas perguntas ou respostas que quase não variam. Um [tamanho](#benchmark-size) maior, como **Aprofundado**, pode fornecer perguntas suficientes. Ele não ajuda com [perguntas extras](#extra-tasks) com nota, porque cada uma forma um grupo de uma só pergunta nas novas.

Depois, **Limitações desta comparação** lista o que se aplica:

| Aviso | O que significa |
| --- | --- |
| **SIMULAÇÃO** | Respostas predefinidas. As pontuações não medem um modelo real. |
| **PARCIAL** | Respostas tinham nota antes e agora não têm. |
| Um número e **de fora** | Quantas respostas não puderam ser comparadas. |
| **Mesmo snapshot nos dois lados** | Você selecionou o mesmo snapshot duas vezes. |
| **Ordem invertida** | A referência e o mais recente estão na ordem inversa. Troque-os de lugar. |
| **A segunda execução não deriva diretamente** | O mais recente não foi criado como um novo teste exatamente desta referência. Mesmo assim, as perguntas são as mesmas. |
| **Há um histórico de revisões** | Uma pessoa ou um modelo juiz revisou uma resposta em um dos arquivos. Leia essas respostas. |
| **Os dois snapshots contêm as mesmas respostas** | Um é uma cópia do outro com notas recalculadas ou revisadas. O modelo só respondeu uma vez, por isso não há teste nem intervalo. |
| **O modelo juiz ou as configurações dele não são os mesmos** | Outro modelo juiz, ou o mesmo com outras configurações, pode dar uma nota diferente à mesma resposta. |
| **As duas execuções não foram revisadas pela mesma pessoa** | Duas pessoas podem dar notas diferentes à mesma resposta. Os nomes em **Nome do revisor** são diferentes. |
| **Há prompts em comum nas perguntas novas** | Algumas perguntas novas estavam nas duas execuções, por isso as novas não recebem um intervalo. |
| **As quantidades de cada operação nas perguntas novas são diferentes** | A composição das perguntas novas mudou. Veja [Operações das novas](#fresh-operations). |
| **Os grupos de perguntas novas com métodos de avaliação diferentes** | Grupos que receberam nota de formas diferentes ficaram de fora. |
| **As pontuações das repetidas e das novas se afastaram mais** | A distância entre as duas pontuações cresceu 5 pontos ou mais. |

A última linha usa a palavra contaminação. Ela significa que um modelo já viu as perguntas antes, por exemplo no treinamento. Uma distância maior, sozinha, não demonstra isso.

Se grupos ficarem de fora, você pode comparar por um só método de avaliação com `modelshot compare` e a opção `--method`. O aplicativo não tem essa opção.

Outra linha conta as notas menores em que só o formato estava errado, por exemplo **3/9 tentativas de perguntas repetidas com nota menor têm o conteúdo certo e um erro de formato. As notas estritas não mudam.** Consulte [Respostas certas no formato errado](#right-answers-in-the-wrong-format).

**Configurações diferentes** lista cada configuração com o valor nas duas execuções, como uma temperatura que não estava definida e agora é 0,2. Uma configuração alterada pode explicar uma pontuação alterada. A lista só deixa de fora [Parar após gasto informado (USD)](#stop-after-reported-usd), que cada snapshot mostra como **Parada por gasto** se foi definido. Um prompt do sistema, uma versão do aplicativo ou um nome de modelo informado que seja diferente é apenas mencionado, sem os valores. Se o provedor não informar nada, o Modelshot não pode ver uma mudança do lado dele.

**Operações das novas por nível de dificuldade** encerra a lista. Veja [Operações das novas](#fresh-operations).

Uma lista vazia não torna uma comparação segura. Os arquivos não mostram tudo o que pode ser diferente, como a carga do serviço naquele momento.

No terminal, `modelshot compare BASELINE LATEST --details` as lista.

### Operações das novas

Conta as perguntas novas de cada tipo nas duas execuções. Uma composição diferente pode mudar a pontuação das novas sem que o modelo tenha mudado.

Uma operação é uma variedade de um tipo de pergunta. As perguntas com números inteiros, por exemplo, pedem uma equação, uma mediana ou uma quantidade de pares. A lista fica no fim da aba **Análise**, em **Operações das novas por nível de dificuldade**, neste formato:

- **Raciocínio com inteiros N1 / mediana · de 1 para 1**

Isso significa: nível 1, uma pergunta assim na referência e uma no mais recente. **N1** a **N3** são os [níveis](#difficulty).

Como usar a lista:

- Números iguais são o normal. Um novo teste planeja as mesmas variedades e só muda os números e as palavras delas.
- Números diferentes podem ocorrer em snapshots de uma versão mais antiga do Modelshot. Nesse caso, **As quantidades de cada operação nas perguntas novas são diferentes dentro dos níveis de dificuldade** também aparece entre as [limitações](#limits-of-a-comparison). Confie então mais na pontuação das repetidas.

Números iguais não provam que os dois conjuntos tinham a mesma dificuldade. A lista só cobre as perguntas incluídas no aplicativo que têm variedades. Ela não aparece em um benchmark de arquivo.

No terminal, `modelshot compare BASELINE LATEST --details` também mostra essas contagens.

### Exportar um relatório

Salva um snapshot ou uma comparação como um arquivo HTML autônomo. Você define quanto texto privado ele inclui.

1. Abra o resultado e selecione **Exportar relatório**. O botão não aparece enquanto dois snapshots não puderem ser comparados.
2. Selecione **Dados completos** ou **Só dados agregados**.
3. Abra **Snapshots selecionados** para conferir o que será incluído.
4. Selecione **Exportar snapshot em HTML…** ou **Exportar comparação em HTML…** e depois uma pasta e um nome. Os dois já vêm preenchidos, por isso você também pode salvar diretamente.

A pasta é `exports` na sua [pasta de dados](#data-folder). O nome é a hora da exportação em UTC, por exemplo `modelshot-2026-12-22T14-05-09.123Z.html`. Assim, cada relatório tem um nome próprio, e os nomes ficam em ordem cronológica. Você pode digitar outro. Se você omitir `.html`, ele é acrescentado.

Uma confirmação começa com **Relatório salvo em** e traz o nome do arquivo. Um arquivo existente nunca é substituído. Nesse caso, digite outro nome.

| Opção | O que o arquivo contém |
| --- | --- |
| **Dados completos** | Perguntas, respostas esperadas, respostas do modelo, configurações, custo e revisões. |
| **Só dados agregados** | Pontuações, cobertura, número de respostas por status e, em uma comparação, as ressalvas e o que mudou entre as execuções. |

Por padrão, **Dados completos** está selecionado.

> Um relatório completo contém prompts, respostas, configurações e dados de revisões privados. Leia o arquivo você mesmo antes de enviá-lo a alguém.

**Só dados agregados** deixa de fora o modelo, o custo e todos os textos. De uma configuração alterada, traz o nome e não os valores, como em **Changed between the runs: the model, the system prompt.** Em um benchmark de arquivo, traz só os totais, sem os nomes das categorias. As pontuações permanecem, e quem conhece o benchmark ainda pode reconhecer a execução.

**Incluir histórico** aparece com **Dados completos** e está desativado por padrão. Ele acrescenta as pontuações e as datas de snapshots completos anteriores com o mesmo benchmark, modelo e configurações, mas não as respostas deles. O relatório desenha um gráfico com esses dados. A caixa fica cinza com **Ainda não há histórico para incluir.** se houver menos de dois snapshots assim. Snapshots revisados, com notas recalculadas, recuperados e parciais não têm histórico.

O relatório é uma só página com as partes **Overview** (visão geral), **Metrics** (métricas) e **Evidence** (dados) e um botão **Print report** (imprimir). Em **Evidence**, você pode pesquisar e filtrar as respostas. Com **Só dados agregados**, essa parte não existe. O relatório não carrega nada da internet, mas precisa do JavaScript, a parte de programa de uma página da web. Sem ele, por exemplo em algumas prévias, aparecem uma linha que pede para ativá-lo e títulos sem resultados. Salve o arquivo e abra-o em um navegador.

Um relatório serve só para leitura. O Modelshot não pode abri-lo nem usá-lo em um novo teste, por isso guarde também o snapshot. Para um arquivo JSON, use o comando `modelshot export`. Veja [Comandos de exportação e histórico](#export-and-history-commands).

No terminal, `modelshot export SNAPSHOT` grava o relatório, e `--redact` deixa só os totais.

### Compartilhar uma imagem

Cria uma imagem de um resultado para uma postagem. Ela mostra as pontuações e como foram medidas, nunca as perguntas nem as respostas. Nada é enviado.

1. Abra um snapshot ou uma comparação e selecione **Compartilhar**. A prévia é a imagem exata.
2. Selecione **Claro** ou **Escuro**. Por padrão, a imagem segue o tema da janela.
3. Selecione **Copiar imagem** e cole-a na sua postagem, ou selecione **Salvar imagem…** para obter um arquivo PNG.

**Compartilhar** não aparece enquanto dois snapshots não puderem ser comparados nem para arquivos da primeira versão. Pelo menos uma resposta precisa ter nota. Um snapshot e a cópia dele com notas recalculadas ou revisadas não formam uma comparação para compartilhar, porque o modelo respondeu só uma vez. Para compartilhar uma comparação, abra antes **Comparar**. **Este snapshot** compartilha só o que está aberto.

> No Linux, cole a imagem antes de fechar o Modelshot. A maioria dos sistemas a descarta quando a janela é fechada.

Postagens de imagem em sites como o Reddit partem de um arquivo, por isso salve a imagem e envie-a pelo site. O mesmo vale onde uma imagem colada não é aceita. Se o sistema não tiver uma área de transferência para imagens, uma linha informa isso, e **Salvar imagem…** continua funcionando. O nome do arquivo é a hora em UTC, e um arquivo existente nunca é substituído.

**Copiar texto** copia o mesmo resultado em palavras. Inclua-o também na postagem ou em um comentário, porque algumas pessoas não podem ver imagens.

| Parte da imagem | O que informa |
| --- | --- |
| Frase no alto | Quantas respostas receberam nota máxima e, abaixo, quantas outras estavam [certas no formato errado](#right-answers-in-the-wrong-format) ou não têm nota. Em uma comparação, o resultado do teste. Ela mostra **No clear difference** (sem diferença clara) quando o [teste exato](#interpreting-score-changes) não encontra nenhuma, **Same score** (mesma pontuação) quando nenhuma pergunta ganhou nem perdeu pontos e **not tested** (não testado) quando cada pergunta foi feita várias vezes. |
| Pontuação | A média, com o número de respostas com nota. Em um só snapshot com respostas sem nota, é uma faixa, como 64 a 100%, porque essas respostas podem estar certas ou erradas. Uma comparação conta só as respostas que receberam nota da mesma forma nas duas execuções e informa quantas são, como **16 of 25 questions graded alike in both runs**. |
| Escala | A variação e o intervalo de 95% dela, em uma comparação com pelo menos 12 perguntas comparadas cujas variações diferem entre si. |
| Quadrados | Um para cada resposta, com os símbolos do [mapa de respostas](#answer-map). Uma comparação mostra só as perguntas repetidas, e um quadrado tracejado é uma resposta que ficou de fora porque as duas execuções não lhe deram nota da mesma forma. |
| Linhas na parte de baixo | O benchmark, em um só snapshot o número de perguntas, as tentativas, se a nota veio de uma regra, de um modelo juiz ou de uma pessoa, o provedor, as configurações do modelo, a versão do modelo informada pelo servidor, a versão do Modelshot, a data e a hora em UTC. Em uma comparação, também as respostas certas no formato errado de cada execução, contadas à parte nas perguntas repetidas e nas novas, as pontuações das perguntas novas e o que mais mudou entre as execuções, como o prompt do sistema ou o modelo juiz. |

O número de perguntas e o intervalo não podem ser ocultados, porque uma imagem muitas vezes é vista sem a postagem. Respostas simuladas sempre levam a etiqueta **SIMULATED, NO REAL MODEL** (simulação, sem modelo real). Depois que você revisa um snapshot ou recalcula as notas dele, a data e a hora são as das novas notas e vêm precedidas de **graded**.

**Reported model version** (versão do modelo informada) distingue dois modelos com o mesmo nome. No Ollama, é o começo do digest, que `ollama list` mostra como ID, e a quantização. Em outros servidores, é o nome que chega com as respostas. A linha não aparece se o servidor não informa nenhuma versão ou só repete o nome solicitado. Em uma comparação, **not recorded** (não registrada) ocupa o lugar da versão que falta.

A imagem nunca contém perguntas, respostas, o texto de um prompt do sistema, endereços de servidores, pastas, seeds, custos nem o nome de um revisor ou modelo juiz. Se o nome de um modelo for o do arquivo dele, só aparece o nome do arquivo. Os caracteres que a fonte da imagem não tem, como os chineses ou japoneses, são substituídos por **…**, e um nome de modelo formado só por eles aparece como **Model name not displayable**. A imagem está em inglês em todos os idiomas do Modelshot, como os relatórios.

**Mostrar o nome do benchmark** aparece para um benchmark de arquivo. A opção está ativada para o [exemplo público](#public-example) e para os benchmarks do [marketplace](#find-a-shared-benchmark), se você já abriu a lista dele neste computador. Ela está desativada para qualquer outro, como um que você escreveu ou alterou, e a imagem mostra então **A custom benchmark, name not shown** (benchmark próprio, nome não mostrado).

No terminal, `modelshot share SNAPSHOT` salva a imagem, `--baseline BASELINE` mostra a variação, e `--copy` a copia para a área de transferência. `--text` mostra o texto.

## Benchmarks

Um benchmark é um conjunto de perguntas com respostas esperadas. Este capítulo trata dos benchmarks incluídos no aplicativo, da sua biblioteca e da importação e exportação de arquivos.

Para escrever suas próprias perguntas, vá para [Novo benchmark](#new-benchmark).

### Página Benchmarks

Lista os benchmarks incluídos no aplicativo, os da sua biblioteca e um exemplo público. Explorar os benchmarks não envia nenhuma solicitação.

Selecione **Benchmarks** na barra lateral ou pressione Ctrl+2. Tarefas comuns:

| Objetivo | Selecione |
| --- | --- |
| Medir um modelo sem escrever nada | **Rápido**, **Normal** ou **Aprofundado** |
| Perguntar sobre seu próprio assunto ou trabalho | **Novo benchmark** |
| Usar perguntas que estão em uma planilha | **Novo benchmark** e depois **Colar perguntas de uma planilha** |
| Abrir um arquivo que alguém enviou a você | **Importar benchmark…** |
| Encontrar benchmarks que outras pessoas compartilham | **Explorar o marketplace** |
| Usar ou mudar um benchmark salvo | A linha dele em **Sua biblioteca** |
| Ver como é um benchmark pronto | **BIG-Bench Extra Hard** |

A página tem três listas:

- **Incluídos no aplicativo** contém [perguntas que o próprio Modelshot cria](#built-in-benchmarks). Selecionar uma linha abre um novo snapshot com elas.
- **Sua biblioteca** contém [os benchmarks salvos neste computador](#your-library). Selecionar uma linha [mostra o conteúdo](#preview-a-benchmark).
- **Exemplo público** contém [perguntas publicadas, incluídas no aplicativo](#public-example).

Você pode visitar outras páginas e voltar. Um benchmark que você está lendo ou escrevendo permanece aberto. Para sair de um que você só está lendo, selecione **Voltar** ou selecione **Benchmarks** de novo na barra lateral. Enquanto você escreve um benchmark, esta página mostra seu rascunho no lugar das listas. **Voltar** sai dele e pede confirmação se algo for perdido.

No terminal, `modelshot benchmark list` mostra os benchmarks.

### Benchmarks incluídos no aplicativo

Três conjuntos de perguntas gerados no seu computador: Rápido, Normal e Aprofundado. A única diferença entre eles é o número de perguntas.

| Linha | Perguntas | Repetidas e novas |
| --- | --- | --- |
| **Rápido** | 12 | 6 e 6 |
| **Normal** | 50 | 25 e 25 |
| **Aprofundado** | 100 | 50 e 50 |

As perguntas tratam de programação, matemática, raciocínio, instruções e contexto. As repetidas são as mesmas em cada [novo teste](#recheck). As novas mudam a cada vez, por isso um modelo não pode sabê-las de cor. Veja [Pontuação das repetidas](#replay-score) e [Pontuação das novas](#fresh-score).

Selecionar uma linha abre [Novo snapshot](#new-snapshot) com esse tamanho selecionado. Isso não inicia nem envia nada. Se um benchmark seu estava selecionado ali, o incluído no aplicativo toma o lugar dele. As [perguntas extras](#extra-tasks) ativadas nesse formulário se somam aos números acima.

Comece com **Rápido** para ver como tudo funciona. Mais perguntas demoram mais, custam mais com um provedor pago e facilitam notar mudanças pequenas. [Tamanho do benchmark](#benchmark-size) ajuda você a decidir.

Essas perguntas não estão em um arquivo. O Modelshot as gera a partir de um número chamado [seed](#seed). Por isso, você não pode abri-las, editá-las nem exportá-las nesta página. Ainda assim, você pode ler cada pergunta antes de uma execução, no formulário de um novo snapshot ou na página que pede sua autorização. Veja [Perguntas de uma execução](#questions-in-a-run) e [Detalhes da solicitação](#request-details).

No terminal, `modelshot benchmark show quick`, `standard` ou `thorough` descreve um deles.

### Sua biblioteca

Os benchmarks salvos neste computador. Selecione um para ver as perguntas dele, usá-lo em um snapshot, editá-lo ou compartilhá-lo.

Um benchmark entra na biblioteca de três formas:

- Você escreve um e seleciona **Salvar benchmark**. Veja [Salvar um benchmark](#save-a-benchmark).
- Você abre um arquivo ou o exemplo público e seleciona **Adicionar à biblioteca**. A mensagem é **Salvo na sua biblioteca.**
- Você baixa um do [marketplace](#marketplace-page).

Enquanto a biblioteca está vazia, a lista mostra **Ainda não há benchmarks próprios**.

Uma linha mostra o nome, a versão, o número de perguntas e há quanto tempo o arquivo foi gravado. Se duas linhas ficariam iguais, cada uma mostra também o que só aquele benchmark tem: o autor, ou então a licença, ou então uma marca do arquivo, que é o início do SHA-256 dele. A prévia mostra tudo isso, em **Fonte e verificação** ou abaixo do aviso sobre a falta da soma de verificação. O benchmark mais novo vem primeiro. As outras versões com o mesmo nome vêm logo depois, por isso ficam juntas. Salvar uma mudança nunca substitui a versão anterior, mas acrescenta outra linha.

| Controle | O que faz |
| --- | --- |
| Uma linha | Lê o arquivo de novo, verifica-o e [mostra o conteúdo](#preview-a-benchmark). |
| **Atualizar** | Lê a pasta de novo na hora. A lista também acompanha sozinha qualquer mudança na pasta, como um benchmark que você baixa no terminal. |
| **Explorar o marketplace** | Abre a [lista pública](#marketplace-page) de benchmarks que outras pessoas compartilham. |

**Não é possível ler este arquivo** aparece em uma linha se o arquivo está danificado ou foi alterado manualmente. O nome na lista é então o nome do arquivo. Selecione a linha para ver o motivo e procure-o em [Um benchmark não é aceito](#a-benchmark-is-not-accepted).

Cada benchmark é um arquivo na pasta `benchmarks` da sua [pasta de dados](#data-folder). A página não tem um botão para excluir benchmarks. Exclua o arquivo nessa pasta, e o benchmark sai da lista. Um arquivo `.modelshot-pack` que você copia para a pasta aparece na lista.

Cada snapshot guarda sua própria cópia das perguntas e respostas que usou. Por isso, você pode excluir um benchmark aqui e ainda ler, comparar e testar de novo os snapshots feitos com ele.

No terminal, `modelshot benchmark list` mostra a biblioteca, e `modelshot benchmark add FILE` adiciona um benchmark.

### Importar um benchmark

Abre um arquivo de benchmark ou um arquivo CSV com perguntas. Você vê o conteúdo antes de salvar qualquer coisa, e nenhum código é executado.

1. Na página **Benchmarks**, selecione **Importar benchmark…**. Você também pode digitar `import` na [Pesquisa](#search) e pressionar Enter. Ou solte o arquivo na janela e continue no passo 3, exceto em uma sessão Wayland no Linux.
2. A caixa **Importar benchmark** é aberta na sua pasta de downloads ou, se ela não existir, na sua pasta pessoal. Depois da primeira vez, ela é aberta na última pasta usada, até você fechar o Modelshot. Selecione o arquivo e depois **Abrir**.
3. Examine o conteúdo e decida se quer guardá-lo.

O que é aberto depende da extensão do arquivo:

| Extensão | O que acontece |
| --- | --- |
| `.modelshot-pack` | A [prévia](#preview-a-benchmark) é aberta. Selecione **Adicionar à biblioteca** para guardar o benchmark ou **Usar em novo snapshot** para executá-lo sem guardá-lo. Se você voltar sem nenhum dos dois, nada é guardado. |
| `.csv`, `.tsv` ou `.txt` | A página [Importar de uma planilha](#import-from-a-spreadsheet) é aberta com as perguntas encontradas. Se você está escrevendo um benchmark, elas vão para ele. |
| `.xlsx`, `.xls`, `.ods` ou `.numbers` | Estes não podem ser abertos. A mensagem pede para salvar a planilha como CSV ou para copiar as duas colunas dela e colá-las. CSV é um formato de texto simples que todo programa de planilhas consegue gravar. |

A caixa lista só pastas e arquivos dos dois primeiros tipos. Para ver todos os arquivos, abra a lista no canto inferior direito e selecione **Todos os arquivos**.

O Modelshot lê um arquivo como texto e nunca executa nada dele. Um arquivo de benchmark pode ter até 4 MiB, cerca de quatro milhões de letras, e um arquivo de texto, até 1 MiB. Um arquivo é recusado se desrespeitar uma regra, se tiver sido alterado depois de salvo ou se contiver uma chave de API que o Modelshot conhece nesta sessão. [Um benchmark não é aceito](#a-benchmark-is-not-accepted) explica as mensagens.

Um arquivo de benchmark traz uma soma de verificação, um código curto calculado a partir do conteúdo. Uma soma que corresponde mostra que o conteúdo não mudou no caminho. Ela não prova quem o escreveu, nem que as respostas estão certas, nem que você pode passá-lo adiante.

No terminal, use `modelshot benchmark add FILE`.

### Exemplo público

Um benchmark com 30 perguntas de raciocínio já publicadas, incluído no aplicativo. Ele é mais difícil do que os outros benchmarks incluídos.

A linha é **BIG-Bench Extra Hard**. Selecioná-la abre a [prévia](#preview-a-benchmark) e não baixa nada. O nome dele na prévia, em um novo snapshot e nos resultados é `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, ou BBEH, é uma coleção pública de perguntas difíceis. Esta seleção tem 10 de aritmética em várias etapas, 10 sobre posições no espaço e 10 sobre ordem no tempo. Todas têm o nível 3 e são verificadas com a primeira versão da regra de resposta curta, [Resposta curta (BBEH v1)](#grading). Cada snapshot faz as mesmas 30, e cada uma vale 3,33 pontos de uma pontuação de 100.

Saiba isto antes de executá-lo com um modelo real:

- As perguntas são longas. Uma execução envia entre 32.000 e 36.000 [tokens](#glossary) de texto, sem contar as respostas. O número depende do modelo. Um provedor pago cobra por eles.
- Um modelo pode precisar de uma resposta longa para resolver uma pergunta. Uma resposta truncada não recebe nota. Se isso acontecer, aumente o [limite de tokens de saída](#output-token-cap).
- As perguntas não pedem uma linha com `The answer is:`, mas a verificação procura exatamente essas palavras, sem negrito. Sem elas, só pode estar certa uma resposta cuja primeira linha é a solução e nada mais. Coloque `End your reply with one line in this form: The answer is: X` no [prompt do sistema](#system-prompt) e mantenha-o igual em todas as execuções.
- As perguntas são públicas. Um modelo pode tê-las visto no treinamento, por isso uma pontuação alta pode ser resultado de memorização.
- A seleção é pequena e não oficial. Não compare a pontuação dela com resultados publicados nem a interprete como uma medida de capacidade geral.

As perguntas pertencem aos autores delas e são compartilhadas sob a [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Se você mudar ou passar adiante uma cópia, mantenha o autor, a licença e o texto sobre a fonte. As perguntas de raciocínio espacial contêm texto do [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, sob a [licença MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). O benchmark não inclui essa licença: acrescente o texto dela à cópia que você passar adiante. O texto sobre a fonte pede que as perguntas fiquem fora dos dados de treinamento.

No terminal, `modelshot benchmark show example` descreve este benchmark, e `modelshot snapshot --pack example` o usa.

### Prévia de um benchmark

Mostra o autor, cada pergunta, as respostas esperadas e os métodos de avaliação de um benchmark antes de você usá-lo. Nenhuma solicitação é enviada.

A página **Benchmark** é aberta quando você seleciona uma linha da sua biblioteca ou o exemplo público, abre um arquivo de benchmark ou salva um que escreveu. Ela também mostra as perguntas de um benchmark do marketplace.

| Botão | O que faz |
| --- | --- |
| **Usar em novo snapshot** | Abre [Novo snapshot](#new-snapshot) com este benchmark selecionado. Nada é iniciado nem enviado ainda. |
| **Adicionar à biblioteca** | Guarda uma cópia neste computador. O botão não aparece quando exatamente este benchmark já está na [sua biblioteca](#your-library). |
| **Editar** | Abre uma cópia no [editor](#benchmark-editor), para mudá-la ou para ficar só com algumas das perguntas. Esta versão não é alterada. |
| **Voltar** | Volta ao marketplace se você veio de lá. Caso contrário, volta ao seu rascunho, se você está escrevendo um, ou às listas. |

De cima para baixo, a página mostra:

- O nome, a versão e o número de perguntas.
- O autor e a licença.
- Se cada snapshot faz as mesmas perguntas, ou se repete uma variante de cada pergunta e faz outra que muda. Veja [Variantes de uma pergunta](#question-versions).
- **Fonte e verificação**, recolhida no início: de onde vêm as perguntas, como foram selecionadas, um número chamado **Seed da amostragem** e a soma de verificação. A seed é um número que alguns autores usam para selecionar perguntas. Ela aparece como **não especificada** se não existir. **SHA-256 verificado** significa que o conteúdo corresponde à soma de verificação. Isso não prova quem o escreveu.
- **Compartilhar uma cópia**, recolhida no início: o botão para [exportar](#export-a-benchmark) o benchmark e o botão para [publicá-lo](#publish-a-benchmark). O segundo aparece depois da primeira visita à página **Marketplace**.
- **Perguntas**: uma linha para cada pergunta, com a primeira linha dela e como uma resposta é verificada. Selecione uma linha para abri-la.

Uma linha aberta mostra o assunto, a habilidade, o nível e o ID da pergunta. A habilidade não aparece se for igual ao assunto. Depois vêm a pergunta inteira como o modelo a recebe, a resposta correta e a explicação. O modelo recebe só a pergunta. Uma pergunta revisada por uma pessoa também lista **Critérios**. Os dois botões à direita copiam a pergunta e a resposta. Um texto longo é encurtado, com um link para mostrar tudo.

**Este arquivo não tem soma de verificação própria. Confira o autor e a licença.** aparece em um arquivo que outro programa gravou sem créditos. Você pode usá-lo como está. Se você selecionar **Editar** e salvar, ele ganha créditos e uma soma de verificação. Preencha antes os créditos, porque o editor só pode colocar `Unknown` e `Check original terms` ali.

Depois de **Usar em novo snapshot**, o nome do benchmark fica na quarta opção abaixo de **Benchmark** no formulário. [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) e [Salvar como padrão](#save-defaults) valem só para as perguntas incluídas no aplicativo, por isso ficam ocultas. Para deixar de usar seu benchmark, selecione um dos tamanhos incluídos. A seleção se perde quando você fecha o Modelshot, por isso adicione o benchmark à sua biblioteca.

Para executar só uma parte de um benchmark grande, selecione **Editar**, desmarque as caixas das perguntas que você não quer e selecione **Salvar nova versão**.

> Se você está escrevendo outro benchmark e ainda não o salvou, **Editar** não abre este. Seu rascunho não salvo volta à tela e pergunta **Descartar alterações não salvas?** Selecione **Continuar editando** e salve antes o rascunho, se precisar dele.

No terminal, use `modelshot benchmark show NAME --questions`.

### Exportar um benchmark

Salva um benchmark em um arquivo que pode ser importado em outro computador. O arquivo não é enviado pela internet.

1. Abra a [prévia](#preview-a-benchmark) do benchmark. Seu próprio rascunho precisa ser [salvo](#save-a-benchmark) antes.
2. Abra **Compartilhar uma cópia** e selecione **Exportar benchmark…**.
3. A caixa **Exportar benchmark** sugere a pasta `exports` da sua [pasta de dados](#data-folder) e um nome formado pelo nome e pela versão do benchmark, como `Capitals-1.modelshot-pack`. Você pode digitar outro. Se você omitir a extensão `.modelshot-pack`, o Modelshot a acrescenta.
4. Selecione **Salvar**. A mensagem **Benchmark salvo em** mostra o local do arquivo.

Você decide como entregar o arquivo. A outra pessoa o abre com [Importar benchmark…](#import-a-benchmark). Para oferecê-lo a todos, veja [Compartilhar um benchmark próprio](#share-your-own-benchmark).

Um arquivo existente nunca é substituído. Se o nome já estiver em uso, **Salvar** permanece cinza, e **Já existe um arquivo com este nome** aparece quando o ponteiro fica parado sobre o botão. Digite então outro nome. O nome sugerido está sempre livre na pasta `exports`. Se você exportar a mesma versão de novo, ele ganha um número, como em `Capitals-1-2.modelshot-pack`.

Se você digitar sem a extensão um nome que já está em uso, a caixa se fecha, e uma mensagem no alto da página mostra **já existe. Escolha outro nome para preservar o original.** Selecione **Exportar benchmark…** de novo e digite outro nome.

> O arquivo inclui cada pergunta, resposta correta, explicação e critério de avaliação, além dos seus créditos, em texto legível. Verifique se há informações privadas nele. Verifique também se você tem permissão para compartilhar o que copiou de outras pessoas.

O arquivo não contém suas chaves de API, suas configurações nem nenhuma resposta ou resultado de um modelo. Se o texto do benchmark contiver uma chave de API que o Modelshot conhece nesta sessão, a exportação é recusada.

Quando um benchmark se torna público, as respostas dele podem acabar no treinamento de um modelo. Não divulgue um benchmark em que você quer confiar por muito tempo.

Na linha de comando, `--pack` aceita o mesmo arquivo. Veja [Comandos para criar e repetir snapshots](#capture-and-repeat-commands).

No terminal, use `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página Marketplace

Uma lista pública de benchmarks da comunidade. Leia as descrições e baixe-os para a sua biblioteca, de graça e sem uma conta.

Um benchmark é um conjunto de perguntas com respostas esperadas. Para abrir a lista, selecione **Marketplace** na barra lateral ou pressione Ctrl+4. **Explorar o marketplace** na [Página Benchmarks](#benchmarks-page) também leva até aqui.

Cada linha mostra o título de um benchmark, o autor, a data, o idioma e uma descrição curta. Em um marketplace com contas, o nome do GitHub de quem publicou aparece ao lado do autor com um @, ou sozinho se os dois nomes forem iguais. A etiqueta **Na sua biblioteca** indica os que você já tem. As adições mais recentes vêm primeiro. Um benchmark com várias versões tem uma só linha, a da versão mais nova. Ela mostra o dia da primeira versão e o da atualização. Em uma janela estreita, mostra só a atualização, e o outro dia aparece quando você passa o ponteiro sobre ela. Selecione uma linha para ver os [detalhes](#benchmark-details).

| Coluna | O que mostra |
| --- | --- |
| **Perguntas** | Quantas perguntas o benchmark tem, com um quadrado para cada uma. Um contorno é uma pergunta fácil, um preenchimento suave é uma média e um preenchimento forte é uma difícil. Em uma janela estreita aparece só o número, ao lado da data. |
| **Downloads** | Quantas vezes ele foi baixado nos últimos 30 dias, com uma barra para cada dia. Um dia sem downloads mostra só a linha, e um dia anterior à publicação mostra só um ponto. Todas as linhas têm a mesma escala, indicada acima delas. Uma barra que passa da escala tem um corte perto do topo, e o número mais alto aparece ao lado ou acima. Passe o ponteiro sobre uma barra para ver a data e o número. |
| **Avaliação** | A média e o número de avaliações. A média aparece quando há pelo menos 5. |

Só um marketplace com contas conhece os downloads e as avaliações. A coluna **Avaliação** não aparece até que alguém avalie um benchmark. Os downloads indicam quantas vezes um benchmark foi baixado, não se ele é bom.

| Botão | O que faz |
| --- | --- |
| **Atualizar** | Lê a lista pública de novo imediatamente. Mostra **Carregando…** até a lista chegar. |
| **Tentar de novo** | Aparece quando não foi possível ler a lista e a solicita mais uma vez. |
| **Mostrar mais 60** | Aparece abaixo das linhas se houver mais de 60 benchmarks encontrados. O número é menor perto do fim. |
| **Publicar benchmark** | Abre o formulário para [publicar um dos seus](#publish-a-benchmark). |
| **Entrar** ou **Sua conta** | Abre a página para [entrar](#sign-in-to-a-marketplace) ou a da [sua conta](#marketplace-account). |

Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso os dois últimos não aparecem ali.

O Modelshot não lê nada do marketplace antes de você abrir esta página. Então ele solicita a lista se não tiver nenhuma ou se a última tiver mais de um dia. Ele guarda a última lista na pasta `marketplace` da sua [pasta de dados](#data-folder), por isso você também pode ler a página sem conexão. Você pode excluir essa pasta a qualquer momento. Se você entrou em um marketplace, excluir a pasta encerra sua sessão neste computador.

> A lista, os arquivos e as avaliações vêm de `api.modelshot.dev`, o servidor do marketplace. Ele vê seu endereço de rede e o que você solicita, e conta quantas vezes cada benchmark é baixado a cada dia, mas não por quem. Explorar a lista não envia nenhuma chave, nenhum snapshot e nenhum benchmark seu.

| Mensagem | O que significa |
| --- | --- |
| **O marketplace não está disponível** | Não foi possível ler a lista, e não há uma cópia anterior. O texto abaixo traz o motivo. |
| **Verifique sua conexão com a internet e tente de novo.** | O endereço não respondeu. Uma lista anterior permanece na página, com uma frase como **Lista atualizada há 1 dia.** Depois de 30 dias, ela traz a data. |
| **Este benchmark não está publicado ou foi removido.** | O endereço respondeu, mas o arquivo não está lá. |
| **Ele recebeu solicitações demais. Tente de novo em alguns minutos.** | Aguarde antes de selecionar o botão de novo. |
| **3 benchmarks exigem uma versão mais nova do Modelshot.** | Estes ficam de fora. Os outros funcionam normalmente. |
| **Nada aqui ainda** | A lista foi lida, mas não tem nenhum benchmark que esta versão possa mostrar. |

Uma equipe pode manter uma lista própria. Defina a variável `MODELSHOT_MARKETPLACE` com um endereço `https` ou com uma pasta antes de iniciar o aplicativo. Em vez de **api.modelshot.dev**, a última linha da página mostra então o site ou informa que a lista vem de uma pasta neste computador. [Compartilhar um benchmark próprio](#share-your-own-benchmark) explica como criar uma pasta assim.

No terminal, `modelshot marketplace list` mostra a mesma lista.

### Encontrar um benchmark compartilhado

Filtra o marketplace por texto, idioma e assunto. O filtro funciona no seu computador e não envia nenhuma solicitação.

| Controle | O que faz | Valor inicial |
| --- | --- | --- |
| **Pesquisar benchmarks** | Mostra só os benchmarks que contêm todas as palavras digitadas | Vazio |
| **Qualquer idioma** | Mostra só um idioma das perguntas | Todos os idiomas |
| **Qualquer assunto** | Mostra só um assunto, como **Planejamento** | Todos os assuntos |
| **Mais novos primeiro** | Muda a ordem para **Mais baixados, 30 dias**, **Mais baixados, total** ou **Mais bem avaliados**. Só aparece em um marketplace com contas, e **Mais bem avaliados** só quando há avaliações. | Mais novos primeiro |

A pesquisa considera o título, a descrição, o autor, o idioma em inglês, os assuntos, as habilidades e o nome curto de cada benchmark. Ela não lê as perguntas. A ordem das palavras, as maiúsculas e os acentos não importam, e uma parte de uma palavra basta. Por exemplo, `sql english` encontra um benchmark sobre SQL em inglês, e `comprension` encontra um título com a palavra espanhola “comprensión”.

O número depois de um idioma ou assunto indica quantos benchmarks da lista inteira o têm. Os outros filtros não mudam esse número. Os assuntos com mais benchmarks vêm primeiro, e são oferecidos no máximo 40. Cada lista só aparece se houver mais de um idioma ou assunto para escolher.

Os três filtros funcionam juntos. Uma linha só permanece se atender a todos eles. **Nada encontrado** significa que nenhum benchmark atende. Use menos palavras ou selecione **Limpar filtros** para ver tudo de novo.

Os filtros são mantidos enquanto você vê um benchmark e volta. Na próxima vez que o aplicativo for iniciado, eles estarão vazios.

Na ordem **Mais baixados, total**, os números da coluna **Downloads** contam todos os downloads. As barras continuam mostrando os últimos 30 dias.

No terminal, use `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` ou `--sort recent-downloads`.

### Detalhes do benchmark

Mostra o autor, o número e a dificuldade das perguntas, os downloads, as avaliações, a licença e um exemplo de pergunta de um benchmark antes de você baixá-lo.

| Parte | O que informa |
| --- | --- |
| **Autor** | O nome que o autor informou. Ninguém o verificou. |
| **Publicado por** | A pessoa no GitHub que enviou o benchmark. |
| **Publicado em** | O dia da primeira versão. |
| **Versão** | A versão mais nova. Se houve uma anterior, o dia da atualização aparece ao lado. |
| **Perguntas** | Quantas são e quantas o autor considera fáceis, médias e difíceis. Esses são os [níveis](#difficulty) 1, 2 e 3. |
| **Downloads** | Quantas vezes o benchmark foi baixado nos últimos 30 dias e no total. Cada barra é um dia. Passe o ponteiro sobre ela para ver a data e o número. |
| **Avaliação** | A média, se houver pelo menos 5 avaliações, e quantas pessoas deram cada número de estrelas. |
| **Habilidades testadas** | Do que tratam as perguntas, nas palavras do autor. |
| **Exemplo de pergunta** | Uma pergunta como um modelo a recebe, sem a resposta. Uma pergunta longa é encurtada. O botão ao lado do título a copia. |
| **Regras da nota** | Como as respostas ganham pontos. Um benchmark pode usar mais de um método. |

Em **Detalhes** aparece o restante:

| Linha | O que informa |
| --- | --- |
| **Autor** | O texto completo, se for longo demais para o espaço abaixo do título. |
| **Idioma** | O idioma das perguntas. |
| **Assuntos** | Até cinco palavras escolhidas pelo autor. Você pode [filtrar](#find-a-shared-benchmark) a lista por elas. |
| **Perguntas** | Uma destas duas frases. **As mesmas em todos os snapshots.** significa que um novo teste repete todas as perguntas e não acrescenta outras novas. **Cada uma tem variantes, por isso um novo teste pode usar outras.** significa que cada pergunta existe em várias variantes, por isso você também recebe uma [pontuação das novas](#fresh-score). |
| **Licença** | O que você pode fazer com o texto. Veja [Compartilhar um benchmark próprio](#share-your-own-benchmark). Os termos que as perguntas tinham antes continuam valendo e também aparecem aqui. |
| **Autor anterior** | Quem escreveu as perguntas antes, se o arquivo informar. |
| **Tamanho** | O tamanho do arquivo. |

Os métodos são os mesmos que você pode selecionar ao [escrever um benchmark](#grading-method):

| Em Regras da nota | O que conta |
| --- | --- |
| **Texto exato** | A resposta inteira precisa ser a resposta esperada, letra por letra. |
| **Campos JSON** | A resposta é uma lista de valores com nome, e cada valor conta. |
| **Resposta curta** | Só conta a resposta final, por isso um modelo pode raciocinar antes. |
| **Texto livre** | Você ou um modelo juiz avalia cada resposta pelos critérios dela. |

O que as pessoas escreveram sobre o benchmark aparece em **Avaliações**. Com uma conta, você também pode [avaliar](#rate-a-shared-benchmark) o benchmark ali. Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso **Publicado por**, **Downloads**, **Avaliação** e **Avaliações** não aparecem.

- **Ver todas as perguntas** abre cada pergunta com a resposta esperada na [prévia](#preview-a-benchmark). Se o benchmark não estiver na sua biblioteca, o Modelshot baixa o arquivo para isso e não o guarda. **Voltar** retorna a esta página.
- **Baixar** adiciona o benchmark à sua biblioteca. Veja [Baixar um benchmark compartilhado](#download-a-shared-benchmark).
- **Denunciar problema** avisa os moderadores sobre uma resposta errada, um texto copiado ou dados privados. Veja [Denunciar um benchmark compartilhado](#report-a-shared-benchmark). O botão não aparece em uma lista própria.
- **Voltar** retorna à lista.

O Modelshot verifica se o arquivo está intacto. Ele não pode verificar se cada resposta está certa, se uma pergunta é justa ou se o texto é do autor. Leia as perguntas antes de confiar em uma pontuação.

No terminal, use `modelshot marketplace show NAME`, e `modelshot marketplace ratings NAME` para ver as estrelas e os comentários.

### Baixar um benchmark compartilhado

Verifica o arquivo com base na lista do marketplace e adiciona o benchmark à sua biblioteca. O download não inicia nenhuma execução.

1. Abra o benchmark no marketplace e selecione **Baixar**. O botão mostra **Baixando…** até o arquivo chegar. Você pode sair da página enquanto isso. Se depois o download falhar, a mensagem traz o nome do benchmark: **Não foi possível salvar na sua biblioteca: Reading SQL queries.**
2. Aguarde a mensagem **está na sua biblioteca**, que começa com o título do benchmark.
3. Selecione **Usar em novo snapshot**, que toma o lugar de **Baixar**. Isso abre [Novo snapshot](#new-snapshot) com este benchmark selecionado. Não seleciona um modelo, não dá uma autorização e não envia nenhuma pergunta.

Depois disso, o benchmark funciona sem conexão. Você também o encontra em [Sua biblioteca](#your-library).

Antes de salvar qualquer coisa, o Modelshot compara a soma de verificação do arquivo com a da lista. Uma soma de verificação é um código que revela um arquivo alterado. O arquivo pode ter no máximo 4 MiB, precisa corresponder à descrição dele e passar pelas mesmas verificações que um [benchmark importado](#import-a-benchmark). Ele contém perguntas, respostas e regras da nota, nunca um programa.

Na mesma página, **Comando do terminal** é o comando que baixa este benchmark em um terminal. O botão ao lado o copia. Abra **Nome e verificação**, logo abaixo, para ver três detalhes:

- O nome curto, como `read-sql`. A [linha de comando](#marketplace-commands) o usa, e sua biblioteca e seus snapshots o mostram em vez do título.
- A versão.
- **SHA-256**, a soma de verificação da lista.

A soma de verificação encontra um arquivo danificado ou trocado. Ela não prova quem escreveu o benchmark.

Se o autor publicar uma nova versão, a página oferece **Baixar** de novo. A nova versão se torna um segundo item na sua biblioteca, e a antiga permanece. Dois snapshots só podem ser comparados se os dois usaram a mesma versão, por isso guarde a antiga enquanto quiser repeti-la.

| Mensagem | O que fazer |
| --- | --- |
| **ele é diferente do que está na lista. Atualize a lista e tente de novo.** | Volte, selecione **Atualizar** e baixe de novo. Se a mensagem se repetir, o arquivo não é o que a lista descreve. Não o use. |
| **o conteúdo é diferente da descrição.** | Não o use e [denuncie-o](#report-a-shared-benchmark). |
| **o arquivo é maior que o esperado.** | Faça o mesmo. Nada foi salvo. |
| **ele exige uma versão mais nova do Modelshot.** | Instale uma versão mais nova. |
| **Verifique sua conexão com a internet e tente de novo.** | Nada foi salvo. Selecione **Baixar** de novo mais tarde. |

> Uma execução com um provedor na nuvem envia as perguntas do benchmark a esse provedor e pode gerar custos. O download em si não faz nenhuma das duas coisas.

No terminal, use `modelshot marketplace get NAME`.

### Compartilhar um benchmark próprio

Entregue um benchmark seu a outras pessoas como um arquivo ou coloque-o em uma lista que uma equipe lê. O Modelshot nunca o publica por você, por isso nada se torna público sem uma ação sua.

Há três formas:

- **O marketplace.** Todos os que o usam podem encontrar seu benchmark, e você o publica pelo aplicativo. Veja [Publicar benchmark](#publish-a-benchmark).
- **Um arquivo para pessoas que você conhece.** Abra o benchmark em [Sua biblioteca](#your-library) e selecione **Compartilhar uma cópia** e **Exportar benchmark…**. Envie o arquivo como quiser. As outras pessoas o abrem com **Importar benchmark…**. Veja [Exportar um benchmark](#export-a-benchmark).
- **Uma lista própria.** Uma pasta em um disco compartilhado ou em um servidor web funciona como um marketplace. Os passos estão abaixo.

Para criar uma lista própria, você precisa da [linha de comando](#command-line-basics):

1. Exporte o benchmark. Leia mais uma vez todas as perguntas, respostas, explicações e critérios dele.
2. Crie uma pasta vazia para a lista, por exemplo `my-marketplace`.
3. Descreva o benchmark com `modelshot marketplace prepare`. Você informa um título, um resumo, assuntos, seu nome como autor e uma licença.
4. Acrescente o arquivo descrito com `modelshot marketplace accept`. O benchmark está então na lista.
5. Peça às outras pessoas que definam `MODELSHOT_MARKETPLACE` com a pasta ou com o endereço `https` dela. Elas encontram o benchmark em **Marketplace**.

[Comandos do marketplace](#marketplace-commands) traz um exemplo e todas as opções.

A licença informa aos outros o que podem fazer com o seu texto. Escolha uma destas cinco:

| Licença | O que permite |
| --- | --- |
| `CC-BY-4.0` | Qualquer pessoa pode usar e mudar o texto se der o crédito ao autor. É a opção padrão. |
| `CC0-1.0` | Qualquer pessoa pode usar e mudar o texto sem condições. |
| `CC-BY-SA-4.0` | Como a primeira, e as mudanças compartilhadas precisam ter a mesma licença. |
| `MIT` | Feita para software. O aviso de direitos autorais precisa ser mantido. |
| `Apache-2.0` | Feita para software, com permissão para usar patentes. |

Licencie só um texto que você escreveu ou que tem permissão para passar adiante. Se o arquivo já citar um autor ou uma licença, o Modelshot os mantém ao lado dos seus. **Privado** e **Verifique os termos originais** não são licenças, por isso a sua toma o lugar delas.

> Todos os que podem ler a lista podem ler cada pergunta, resposta esperada, explicação e critério, e também seu nome de autor, a fonte e os termos. As cópias que as pessoas baixaram permanecem com elas quando você remove o benchmark.

Seus snapshots, resultados, chaves e outros benchmarks não fazem parte do arquivo. `prepare` recusa um texto que pareça uma chave de API e aponta endereços de e-mail e pastas de um computador pessoal. Ele não consegue encontrar tudo o que é privado, por isso leia o texto você mesmo.

Antes de compartilhar, considere dois pontos:

- As respostas de um benchmark público podem acabar no treinamento de um modelo. Nesse caso, o benchmark mede a memorização. Não publique um benchmark em que você quer confiar por muito tempo.
- Outro nome de autor ou outros termos fazem da cópia compartilhada um benchmark à parte. Os snapshots dela não podem ser comparados com os do seu primeiro arquivo. Baixe a cópia compartilhada e use-a a partir daí.

No terminal, `modelshot marketplace prepare BENCHMARK` descreve um benchmark e grava o arquivo que uma lista publica. `modelshot marketplace accept` o acrescenta a uma pasta. `modelshot marketplace publish` o envia a um marketplace com contas, como explica o próximo capítulo.

## Publicar e avaliar benchmarks

Com uma conta no marketplace, você publica seus próprios benchmarks, avalia os de outras pessoas e vê suas denúncias. Este capítulo vai do primeiro acesso ao trabalho de um moderador. Encontrar, ler e baixar um benchmark nunca exige uma conta.

Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso os botões deste capítulo não aparecem ali. Ainda assim, você pode encontrar e baixar os benchmarks dela.

### Entrar em um marketplace

Você entra com a sua conta do GitHub, na página do GitHub e com um código curto. O Modelshot nunca vê sua senha.

1. Na página **Marketplace**, selecione **Entrar** e depois **Continuar com o GitHub**. Aparece um código.
2. Selecione **Copiar código e abrir o GitHub**. Seu navegador abre `https://github.com/login/device`. Cole o código ali.
3. O GitHub mostra qual aplicativo pede o acesso. Continue só se aparecer **Modelshot Marketplace** e se você mesmo iniciou este acesso há pouco. O acesso abrange só seus dados públicos.
4. Volte ao Modelshot. A página avança sozinha.

> Nunca digite um código que alguém enviou a você. Com ele, essa pessoa entraria como se fosse você.

O marketplace recebe seu nome no GitHub, o ID e a data de criação da sua conta. Os outros veem seu nome ao lado do que você publica e avalia. Se o GitHub recusar o código ou se ele tiver expirado, selecione **Continuar com o GitHub** de novo para receber outro.

A sessão fica aberta por 90 dias, também no terminal do mesmo computador. Os dados da sessão são um arquivo privado na pasta `marketplace` da sua [pasta de dados](#data-folder) e só são enviados ao marketplace que os forneceu. Depois de entrar pelo terminal, selecione **Entrar** ou **Atualizar** em uma janela aberta para usar a mesma sessão.

**Sair da conta** em **Sua conta** encerra a sessão neste computador, mesmo sem conexão. Publicações, avaliações e denúncias não enviadas são descartadas, com um pedido de confirmação se houver alguma. Se sua conta estiver conectada em vários computadores, a página informa isso e oferece **Sair em todos os computadores**. Use essa opção quando um computador for perdido ou compartilhado. Se a resposta não chegar, a página informa que a ação pode ter sido realizada e lê sua conta de novo para mostrar o estado atual.

No terminal: `modelshot marketplace login`, `modelshot marketplace logout` e `modelshot marketplace logout --everywhere`.

### Conta do marketplace

A página da sua conta mostra os benchmarks, as avaliações e as denúncias com o seu nome no marketplace e permite retirá-los.

Selecione **Sua conta** na página **Marketplace**. Ela tem até três listas:

- **Seus benchmarks** traz cada versão que você enviou, com o status dela. **Aguardando aprovação** significa que uma pessoa ainda precisa lê-la. **Oculto pela moderação** vem com o motivo.
- **Suas avaliações** traz suas estrelas e seus comentários.
- **Suas denúncias** traz as denúncias que você enviou com o seu nome e informa se um moderador já as encerrou.

**Excluir…** ao lado de uma avaliação ou de uma denúncia pede confirmação antes de excluí-la. Em uma avaliação que um moderador ocultou, **Excluir comentário…** toma o lugar desse botão e mantém as estrelas ocultas.

**Retirar…** tira uma versão do marketplace. Ninguém mais pode baixá-la, mas as cópias que as pessoas têm permanecem com elas. Uma versão que foi pública permanece na sua lista e não pode ser usada de novo, por isso uma correção precisa de um número de versão maior, como 1.1 depois de 1.0. Uma avaliação que um moderador ocultou também permanece na lista depois que você a exclui.

**Excluir sua conta** remove seu nome, suas avaliações e todos os benchmarks que você publicou ali, de imediato e para sempre. Os nomes de benchmarks que foram públicos continuam ocupados, também para você, para que ninguém possa se passar por você. Nada muda neste computador. **Dados mantidos** abre a página do marketplace que lista o resto. Se nenhuma resposta chegar, o Modelshot consulta sua conta de novo. Se ela não existir mais, a página **Entrar** é aberta e avisa que entrar criaria uma conta nova.

Se um moderador encerrou sua conta, você ainda pode vê-la e excluir o que há nela. Você não pode mais publicar nem avaliar. A página com os termos explica como contestar.

No terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Publicar benchmark

Publicar coloca um dos seus benchmarks no marketplace, onde todos podem ler cada pergunta e resposta, baixá-lo e avaliá-lo.

Nada sai deste computador até você selecionar **Publicar** no fim.

> As cópias que outras pessoas baixaram permanecem com elas. Leia suas perguntas mais uma vez antes de publicar e procure nomes, endereços e textos que pertençam à empresa em que você trabalha ou aos seus clientes.

1. Salve o benchmark na [sua biblioteca](#your-library).
2. Na página **Marketplace**, selecione **Publicar benchmark** e depois o benchmark na lista. **Publicar no marketplace…**, em **Compartilhar uma cópia** de um benchmark, leva ao mesmo formulário.
3. Descreva-o. As pessoas pesquisam no título, na frase sobre o que ele testa e nos assuntos.
4. Defina o que os outros podem fazer com ele, marque as duas caixas e selecione **Publicar**.

| Campo | O que ele aceita |
| --- | --- |
| **Título** | De 3 a 80 caracteres, sem espaços no início ou no fim. Nenhum outro benchmark pode ter o mesmo. |
| **Descrição** | De 20 a 280 caracteres |
| **Assuntos, separados por vírgulas** | De 1 a 5, como `math, everyday life` |
| **Idioma das perguntas** | O idioma em que estão escritas. Começa em inglês, e as pessoas filtram por ele. |
| **Autor, visível para todos** | Um nome à sua escolha. Seu nome no GitHub aparece de qualquer forma como o de quem publica. |
| **Licença** | O que os outros podem fazer com o texto. Veja [as cinco disponíveis](#share-your-own-benchmark). |
| **Nome** e **Versão** | Letras sem acento, dígitos, hifens, sublinhados e pontos. O nome é seu depois de publicado. |

**Verifique o seguinte.** lista endereços de e-mail, caminhos pessoais e textos que parecem uma chave. Uma chave impede a publicação. O mesmo vale para uma chave de API que você digitou desde que iniciou o Modelshot, seja qual for a aparência dela. O resto fica a seu critério. Nenhuma verificação encontra tudo.

Se o benchmark citar outro autor ou outros termos, esses créditos permanecem no arquivo, e o formulário informa isso. Marque **Este trabalho é de minha autoria** só se o nome anterior também for seu.

Até uma pessoa aprovar um dos seus benchmarks, tudo o que você envia aguarda, no máximo três versões por vez. A resposta aparece em **Sua conta**. Depois disso, os novos são publicados de imediato, a não ser que um moderador já tenha precisado ocultar algo seu ou as mesmas perguntas antes.

Uma versão publicada nunca muda. Para corrigi-la, publique de novo com o mesmo nome e um número de versão maior, como 1.1 depois de 1.0. Uma conta pode publicar 10 versões em um dia e ter 10 MB no total, e um só arquivo pode ter 1 MB.

No terminal: `modelshot marketplace prepare` grava o arquivo, e `modelshot marketplace publish` o envia. Veja [Comandos da conta do marketplace](#marketplace-account-commands).

### Avaliar um benchmark compartilhado

Dê a um benchmark de uma a cinco estrelas e escreva em poucas palavras o que foi bom ou errado. Sua avaliação ajuda outras pessoas a escolher e é pública, com o seu nome no GitHub.

Abra um benchmark na página **Marketplace** e vá até **Avaliações**, mais abaixo. Selecione as estrelas, escreva um comentário de até 500 caracteres, se quiser, e selecione **Publicar minha avaliação**. Você pode mudá-la a qualquer momento. **Excluir…** pede confirmação antes de excluí-la.

- Avalie só benchmarks que você usou. As estrelas tratam das perguntas, e não do modelo que as respondeu.
- Você não pode avaliar seu próprio benchmark.
- Sua conta do GitHub precisa ter pelo menos 30 dias.
- Um moderador pode ocultar um comentário que desrespeite os termos. Você vê o motivo no lugar dele e em **Sua conta**.

A lista de benchmarks mostra uma nova avaliação em cerca de dez minutos. A média precisa de pelo menos 5 avaliações, porque uma só diz pouco. **Mais bem avaliados** deixa no fim os benchmarks que têm menos de 5. Entre os outros, essa ordem também considera quantas avaliações existem, por isso poucas muito boas pesam menos que muitas boas.

Avaliações são opiniões. Leia você mesmo as perguntas antes de confiar em uma pontuação.

No terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Denunciar um benchmark compartilhado

Avise os moderadores sobre uma resposta errada, um trabalho copiado, dados privados ou algo prejudicial. Você pode fazer isso sem uma conta, e quem publicou não fica sabendo quem fez a denúncia.

Abra o benchmark na página **Marketplace**, selecione **Denunciar problema** no fim, depois o motivo, e escreva o que está errado. Cite a pergunta, para que ela possa ser encontrada. **Enviar denúncia** fica disponível a partir de 10 caracteres.

Se você entrou na sua conta, a denúncia leva seu nome no GitHub, que só os moderadores veem. Desmarque **Enviar com meu nome no GitHub** para deixá-lo de fora. Você pode excluir em **Sua conta** uma denúncia com o seu nome. Uma denúncia sem o nome não pode ser excluída, porque ninguém pode saber que ela é sua.

Uma pessoa lê cada denúncia. Uma denúncia que foi respondida é excluída 90 dias depois.

Uma lista própria não tem esse botão, por isso avise a pessoa responsável por ela.

No terminal: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Página Moderação

Os moderadores leem os novos benchmarks antes de eles aparecerem e respondem às denúncias dos outros. Ninguém mais vê esta página.

Selecione **Moderação** em **Sua conta**. A página tem duas listas.

**Aguardando aprovação** traz tudo o que vem de contas sem um benchmark aprovado. Os benchmarks seguintes de uma conta só aguardam aqui se um moderador já precisou ocultar algo dela ou as mesmas perguntas antes. **Ver todas as perguntas** abre o benchmark, e só depois disso você pode selecionar **Aprovar**. Isso publica exatamente o arquivo que você leu. Se quem o publicou o alterou nesse meio-tempo, a página informa isso, e você precisa lê-lo de novo. Você não pode aprovar um benchmark cujo título ou cujas perguntas outro benchmark público já tem. **Recusar…** pede o motivo, e o Modelshot não pode desfazer isso.

**Denúncias** traz as denúncias abertas, com as da mesma versão juntas. **Ocultar…** tira o benchmark do marketplace e encerra as denúncias abertas sobre o que é ocultado. Selecione **Ocultar todas as versões** se o problema estiver em todas elas. **Encerrar denúncias** as responde e não muda mais nada.

O Modelshot não pode desfazer isso. Um benchmark oculto só volta se quem o publicou enviar uma versão corrigida e você a aprovar.

**Ocultar…** ao lado de uma avaliação no marketplace oculta só essa avaliação. O Modelshot também não pode desfazer isso.

Um motivo tem pelo menos 10 caracteres, e a pessoa afetada o lê. Explique o que está errado e o que resolveria o problema.

**Encerrar conta…** oculta tudo o que uma conta publicou e avaliou e encerra as denúncias abertas sobre ela. Essa pessoa não pode mais participar. O Modelshot não pode desfazer isso. Use essa opção para abusos repetidos ou graves. Você não pode encerrar sua própria conta aqui.

No terminal: `modelshot marketplace moderate`, com `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account`.

## Criar um benchmark

Crie um benchmark com suas próprias perguntas e respostas esperadas. O Modelshot o executa, dá nota às respostas e o repete a cada novo teste.

Uma pergunta e a resposta dela bastam. Todo o resto tem um valor inicial que funciona, e você pode mudá-lo depois. [Editor de benchmarks](#benchmark-editor) mostra como criar o primeiro benchmark, passo a passo.

### Novo benchmark

Selecione o método de avaliação adequado à maioria das suas perguntas, importe perguntas de uma planilha ou comece por um exemplo.

Para abrir esta página, use **Novo benchmark** na [Página Benchmarks](#benchmarks-page). Três outros caminhos também levam até aqui: **Escrever novo benchmark** em **Seu próprio** em um novo snapshot, **Escrever suas próprias perguntas** em uma página **Snapshots** vazia ou entre os [Primeiros passos](#first-steps) abertos, e **Novo benchmark** na [Pesquisa](#search).

Em **Método de avaliação** há três opções:

| Opção | Quando usar | Como as respostas são verificadas |
| --- | --- | --- |
| **Respostas curtas** | A resposta é uma palavra, um número ou uma letra, como `Paris`, `85` ou `B` | **Resposta curta** |
| **Respostas em texto livre** | Você pede uma redação, um resumo, uma tradução ou um e-mail | **Texto livre** |
| **Respostas em JSON** | Outro programa vai ler a resposta, ou você quer vários valores de uma vez | **Campos JSON** |

A primeira opção serve para a maioria das perguntas. É a que dá menos trabalho, porque o Modelshot verifica cada resposta para você.

A opção só define como a primeira pergunta é verificada. Você pode mudar o método de cada pergunta com [Método de avaliação](#grading-method), que também oferece **Texto exato**.

Em **Importação ou exemplo** há mais duas:

| Opção | O que é aberto |
| --- | --- |
| **Colar perguntas de uma planilha** | Uma página para duas colunas, a pergunta e a resposta, ou para um arquivo CSV. Veja [Importar de uma planilha](#import-from-a-spreadsheet). As perguntas são verificadas como resposta curta. |
| **Editar um exemplo** | Um benchmark com o nome **Everyday questions** e três perguntas com as respostas. Leia-as, troque-as pelas suas ou salve-as como estão para ver como funciona. |

Para colar perguntas cujas respostas você mesmo quer avaliar, selecione primeiro **Respostas em texto livre** e depois **Colar de uma planilha** no formulário que é aberto. A segunda coluna contém então os critérios de uma boa resposta.

**Voltar** leva à lista de benchmarks. Se você tiver um rascunho não salvo, ele aparece no lugar desta página. Salve-o ou saia dele antes de começar outro.

No terminal, `modelshot benchmark new --out quiz.json` grava uma folha que você preenche com seu próprio editor.

### Editor de benchmarks

Edita o nome, as perguntas, as respostas esperadas e os métodos de avaliação de um benchmark. Nada é enviado a um modelo.

Siga estes passos uma vez com o exemplo. Eles não geram custos.

1. Na página **Benchmarks**, selecione **Novo benchmark** e depois **Respostas curtas**.
2. Digite um **Nome**, por exemplo `Delivery desk`.
3. Em **Pergunta**, cole o primeiro texto abaixo. Em **Resposta correta**, digite `Wednesday`.
4. Em **Testar uma resposta**, digite `The answer is: wednesday.` Aparece **Correta. Nota máxima.**
5. Selecione **Adicionar pergunta**. Cole o segundo texto abaixo e digite `135` como resposta correta.
6. Selecione **Salvar benchmark**. Se faltar algo, a página [indica o quê e leva você até lá](#save-a-benchmark).
7. Selecione **Usar em novo snapshot**. Use **Simulação** como provedor e **Todas corretas** em **Respostas simuladas**. Depois selecione **Criar snapshot**. Isso é gratuito e não envia nada. Todas as respostas estão certas, porque a simulação copia as suas. Isso prova que o benchmark funciona, e não que as suas respostas estão certas.
8. Para medir um modelo real, crie outro snapshot com um [provedor](#provider) diferente. Você vê as perguntas antes de qualquer envio.

A primeira pergunta:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

A segunda pergunta:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

A página se chama **Novo benchmark** enquanto você escreve um novo e **Editar benchmark** quando você muda um que já tem. Ela tem estas partes:

| Parte | O que faz |
| --- | --- |
| **Nome** | Dá nome ao benchmark na sua biblioteca, em um novo snapshot e nos resultados. |
| **Perguntas** | Uma linha para cada pergunta. Selecione uma linha para abri-la ou fechá-la. O nome dela é a primeira linha da pergunta. |
| **Mover para cima** | A seta em uma linha move a pergunta uma posição para cima. Um snapshot faz as perguntas nesta ordem. |
| **Remover** | O X em uma linha tira a pergunta. **Desfazer**, abaixo da lista, a devolve ao lugar dela. Você pode desfazer várias, começando pela última. |
| **Adicionar pergunta** | Acrescenta uma pergunta vazia no fim e a abre. Ela é verificada como a pergunta anterior. |
| **Colar de uma planilha** | Acrescenta [muitas perguntas de uma vez](#import-from-a-spreadsheet). |
| **Mais opções** | Contém [Versão e créditos](#version-and-credits) e as [variantes de uma pergunta](#question-versions). |

Um nome no arquivo pode ter letras de A a Z, dígitos, hifens, sublinhados e pontos, até 64 no total. Você pode digitar qualquer nome. Se ele precisar ser escrito de outra forma, a linha abaixo mostra como, por exemplo **Será exibido como “Historia-de-Espana”.** para `Historia de España`.

Quando você edita um benchmark com duas ou mais perguntas, cada linha tem uma caixa. Só as perguntas marcadas entram na nova versão. **Selecionar todas** e **Limpar seleção** mudam todas as caixas, e a contagem ao lado, como **3 de 3 selecionadas**, mostra o resultado. Uma pergunta desmarcada permanece no rascunho, e os erros dela não são verificados. Uma mensagem informa quantas a nova versão deixa de fora. A versão anterior mantém todas as perguntas.

Um benchmark contém até 50 perguntas. Com 50, os botões que acrescentam mais desaparecem.

De quantas você precisa? Todas as perguntas têm o mesmo peso, por isso, com 2 perguntas, uma falha custa metade da pontuação, e com 20, custa 5 pontos de 100. Quando você [compara dois snapshots](#interpreting-score-changes), menos de 6 perguntas nunca podem mostrar que uma mudança é improvável por acaso. Um intervalo para a mudança precisa de pelo menos 12. Por isso, planeje 12 ou mais.

> Um rascunho não está salvo até você salvar o benchmark. Ele permanece quando você visita outras páginas. Se você selecionar **Voltar** com alterações não salvas, aparece **Descartar alterações não salvas?** Selecione **Continuar editando** para seguir ou **Descartar rascunho** para abandoná-lo. Se você fechar a janela, o Modelshot também pergunta. Veja [Fechar o Modelshot](#closing-modelshot).

No terminal, `modelshot benchmark edit NAME --out quiz.json` grava as perguntas em uma folha para você editar no seu próprio editor, e `modelshot benchmark save quiz.json` a salva.

### Pergunta e resposta

Cada pergunta tem um prompt, uma resposta esperada e uma explicação opcional. Só o prompt é enviado ao modelo.

**Pergunta** é tudo o que o modelo recebe, junto com um [prompt do sistema](#system-prompt), se você definir um. O modelo não sabe nada sobre você, suas outras perguntas ou execuções anteriores. Por isso, uma boa pergunta:

- Traz todos os fatos necessários, com as unidades.
- Tem uma só resposta certa, que você mesmo conferiu.
- Explica como arredondar, o que fazer em caso de empate e em que forma escrever a resposta.
- É parecida com o trabalho que você quer que o modelo faça.
- É difícil o bastante para que alguns modelos falhem. Se todas as respostas estiverem certas, um modelo melhor não pode mostrar isso.

Por exemplo, `When does the parcel arrive?` é uma pergunta fraca, porque o modelo não sabe quando o pacote saiu. Já `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` pode ser respondida.

O nome do segundo campo depende de [como a resposta é verificada](#grading-method):

| Campo | Usado com | O que digitar |
| --- | --- | --- |
| **Resposta correta** | **Resposta curta** | Só a resposta, em uma linha, como `Wednesday` ou `135` |
| **Resposta exata** | **Texto exato** | A resposta inteira, letra por letra |
| **Resposta correta, em JSON** | **Campos JSON** | Um objeto JSON, como `{"city": "Paris"}` |
| **Exemplo de boa resposta (opcional)** | **Texto livre** | Um exemplo que ajuda a pessoa que revisa |

O Modelshot compara cada resposta com esse texto, exceto no último caso, em que uma pessoa decide. Se o texto estiver errado, respostas certas parecem erradas, e o Modelshot não tem como perceber isso. Resolva a pergunta duas vezes ou peça a outra pessoa.

**Explicação (opcional)** é um comentário sobre a resposta, como `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Os resultados a mostram abaixo da resposta esperada. Assim, meses depois, você vê por que uma resposta falhou sem resolver a pergunta de novo. Se você deixar o campo vazio, **O autor não forneceu uma explicação.** aparece no lugar dela.

Uma pergunta pode ter até 96 KiB, uma resposta até 8 KiB e uma explicação até 4 KiB. Um KiB são 1.024 bytes. Uma letra simples ocupa um byte e uma com acento, dois, por isso 96 KiB são cerca de 98.000 letras simples. Duas perguntas de um benchmark não podem ser iguais.

> Quando você executa o benchmark, cada pergunta vai para o provedor que você escolhe. A resposta e a explicação ficam no seu computador, mas qualquer pessoa que receba o arquivo do benchmark, um snapshot feito com ele ou um relatório completo desse snapshot pode lê-las. Deixe de fora nomes, senhas e outros dados privados.

Há uma exceção. O [modelo juiz](#ai-judge), que você mesmo inicia na linha de comando, envia a pergunta, a resposta do modelo, a sua resposta e os critérios de avaliação ao modelo que avalia.

No terminal, a folha tem os campos `question`, `answer` e `explanation`. Veja [Comandos de benchmarks](#benchmark-commands).

### Método de avaliação

Define como a resposta recebe nota: resposta curta, texto exato, campos JSON ou texto livre. Cada pergunta pode usar um método diferente.

| Opção | Indicada para | Pontos |
| --- | --- | --- |
| **Resposta curta** | Uma palavra, um número ou uma letra, também depois de uma explicação longa | 1 ou nenhum |
| **Texto exato** | Um código ou uma frase fixa, quando a própria forma é o que se testa | 1 ou nenhum |
| **Campos JSON** | Vários valores de uma vez | 1 pela forma e 1 por valor certo |
| **Texto livre** | Redações, resumos, traduções e outros textos livres | 1 para cada critério que você lista |

Os pontos de uma pergunta são divididos pelos pontos possíveis, por isso todas as perguntas têm o mesmo peso. Um novo benchmark começa com o método que você selecionou em [Novo benchmark](#new-benchmark), e uma nova pergunta, com o método da anterior. Teste sua opção com [Testar uma resposta](#test-an-answer).

**Resposta curta** lê a resposta final do modelo. O modelo pode anunciá-la, como em `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` ou `\boxed{42}`. As mesmas palavras em espanhol, francês, alemão, português e italiano também valem, como `Respuesta: 42`. Se o modelo não anunciar nenhuma, a resposta precisa estar sozinha na primeira ou na última linha, ou em uma frase que não diga mais nada ou que só repita a pergunta, como `So it is 42.` ou `The capital of France is Paris.` O que o modelo diz depois da resposta também conta. Uma resposta nova, como `Corrected answer: 43`, toma o lugar da anterior. Se o modelo apenas voltar atrás, ou der duas respostas sem dizer qual é a final, nenhuma vale. Uma resposta com uma condição, como em `If you count both days, the answer is 43`, só vale se não houver outra.

| Resposta correta | Resposta do modelo | Resultado |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Certa |
| `Paris` | `Paris` | Certa |
| `Paris` | `**Answer:** Paris` | Certa |
| `Paris` | `Many people would say Paris` | Nenhum ponto, a solução não está sozinha |
| `Paris` | `The answer is: Paris, France` | Nenhum ponto, há outra palavra |
| `42` | `$\boxed{42}$` | Certa, o LaTeX indica assim uma resposta |
| `42` | `The answer is: 42 or 43` | Nenhum ponto, há duas respostas |
| `42` | `The answer is: 42. No, wait: 41` | Nenhum ponto, o modelo volta atrás |
| `85` | `The answer is: 85.0` | Certa, os números são iguais |
| `1000` | `The answer is: 1,000` | Certa, o separador de milhares não importa |
| `10.5` | `The answer is: 10,5` | Certa, o sinal decimal não importa |
| `0.25` | `The answer is: 1/4` | Certa, os valores são iguais |
| `7` | `The answer is: seven` | Certa, números por extenso valem até vinte |
| `08:30` | `The answer is: 8:30` | Certa, o primeiro zero não importa |
| `08:30` | `The answer is: 8:30 AM` | Certa, é a mesma hora |
| `15 March 2024` | `The answer is: March 15, 2024` | Certa, é a mesma data |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Certa, é a mesma lista |
| `Velázquez` | `The answer is: Velazquez` | Nenhum ponto, falta o acento |

Maiúsculas, um ponto final, o negrito, os sinais de LaTeX, o formato de um número e um `about` antes dele não importam. Os números são comparados pelo valor, então `1/4` e `25%` estão certos para `0.25`. Um valor arredondado é outro, então `0.33` não está certo para `1/3`. Números por extenso valem até vinte: `seven` está certo para `7`, mas `forty-two` não está certo para `42`. Datas e horas valem em qualquer forma comum, então `8:30 PM` está certa para `20:30`. Se a sua pergunta pedir uma, como em `Use the form YYYY-MM-DD.`, só essa vale. `5/4/2024` pode ser em abril ou em maio, então precisa estar escrita do mesmo jeito. Acentos e palavras a mais importam, e `1:25` não é `85 minutes`. Indique na sua pergunta que forma e que idioma você espera. `1,234` e `1.234` são mais de mil em alguns países e um número decimal em outros, então uma resposta do modelo com qualquer um dos dois vale para `1234` e para `1.234`. Na sua própria resposta, escreva os milhares sem separador e os decimais com um ponto. Se a sua resposta for um número como `1.234`, uma mensagem avisa que ele é lido como um número decimal.

Com unidades, opções e frases inteiras, a sua pergunta também conta:

| Pergunta | Resposta correta | Resposta do modelo | Resultado |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Certa, a pergunta indica a unidade |
| `How long does it take?` | `85` | `85 minutes` | Certa, a sua resposta não tem unidade, então o número decide |
| `How long does it take?` | `85 minutes` | `85` | Nenhum ponto, a pergunta não indica nenhuma unidade |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | Nenhum ponto, a pergunta usa quilômetros |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Certa, é a mesma quantidade |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | Nenhum ponto, a pergunta pede minutos |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Certa, é o texto da opção B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | Nenhum ponto, A é outra opção |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Certa, a frase repete a pergunta |
| `Where is the key?` | `kitchen` | `in the kitchen` | Certa, as palavras pequenas antes da resposta não importam |
| `What does print("Yes") show?` | `Yes` | `yes` | Nenhum ponto, na saída de um programa as maiúsculas contam |
| `Which version is installed?` | `3.10` | `3.1` | Nenhum ponto, uma versão não é um número decimal |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Certa, as soluções podem estar em qualquer ordem |

Por isso, indique a unidade na sua pergunta, como em `How many minutes?` ou `Give the price in euros.` Se a pergunta deixar a unidade em aberto, escreva-a na sua resposta, porque senão só o número é verificado. Escreva as opções como uma lista, cada uma com a letra ou o número, como `A) Shark`.

**Pedir que o modelo termine com “The answer is: …”** acrescenta uma linha depois da sua pergunta: `End your reply with one line in this form: The answer is: X`. O modelo sabe então onde colocar a solução e pode se explicar antes. Deixe a caixa marcada, a não ser que sua pergunta já peça isso. A linha faz parte da pergunta, por isso é enviada, salva e mostrada na prévia. Ela está em inglês, mesmo que sua pergunta esteja em outro idioma. A caixa vem marcada em uma nova pergunta e também em uma que você muda de outro método para **Resposta curta**.

**Texto exato** exige os mesmos caracteres e nada mais, com as mesmas maiúsculas, os mesmos espaços e as mesmas quebras de linha. Para `Wednesday`, a resposta `Wednesday` está certa. `wednesday`, `Wednesday.`, `"Wednesday"` e `It is Wednesday` não recebem pontos. Termine sua pergunta com uma frase como `Reply with the weekday and nothing else.` Se o seu texto começar ou terminar com um espaço ou uma linha vazia, uma mensagem avisa, porque a resposta do modelo também precisa ter isso.

**Campos JSON** serve para dados. JSON é uma forma de escrever valores com nome entre chaves, e cada valor com nome é um campo. Se a resposta for `{"chairs": 3, "total": 135}`, o modelo pode ganhar 3 pontos:

| Resposta do modelo | Pontos | Por quê |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 de 3 | A ordem não importa |
| `{"chairs": 3, "total": 120}` | 2 de 3 | Um valor está errado |
| `{"chairs": 3, "total": "135"}` | 2 de 3 | Um número entre aspas é texto, e não um número |
| `{"chairs": 3, "total": 135.0}` | 2 de 3 | `135` e `135.0` contam como diferentes |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 de 3 | A forma tem um campo a mais |
| `{"chairs": 3}` | 1 de 3 | Perdem-se a forma e um valor |
| `The order is {"chairs": 3, "total": 135}` | 0 de 3 | Há texto em volta do objeto |

Três acentos graves em volta do objeto, que muitos modelos acrescentam, também custam todos os pontos. Por isso, cite os campos na sua pergunta e termine-a com `Return only the JSON object, without a code block.` Um texto em um valor precisa ser igual letra por letra, também nas maiúsculas, e a ordem dentro de uma lista conta. Sua resposta precisa de 1 a 12 campos. Os nomes deles podem ter até 64 letras de A a Z, dígitos, hifens, sublinhados e pontos.

**Texto livre** não dá uma pontuação por si só. O Modelshot coleta as respostas, e depois você dá nota a cada uma com [Revisar uma resposta](#review-an-answer) ou com o [modelo juiz](#ai-judge) na linha de comando. Até lá, a resposta está sem nota e fica fora da média. Em **Critérios**, escreva um critério em cada campo, como `Names the two causes` ou `Has fewer than 100 words`. **Adicionar critério** acrescenta um campo, até 12, e o X remove um. Cada critério pode ter até 1 KiB. Escreva critérios a que uma pessoa possa responder com sim ou não, para que duas pessoas cheguem ao mesmo resultado.

No terminal, o campo `rule` da folha define isso, com `short`, `exact`, `json` ou `written`. `modelshot benchmark new --rule exact --out quiz.json` grava uma folha com essa regra. Com `--from FILE`, define a regra para todas as perguntas do arquivo.

### Testar uma resposta

Dá nota a uma resposta de exemplo com as mesmas regras de uma execução. O exemplo não é enviado nem salvo.

O campo existe em toda pergunta que o próprio Modelshot verifica. Ele não aparece com **Texto livre**. O resultado aparece quando a sua resposta e a resposta que você testa estão preenchidas.

| Mensagem | O que significa |
| --- | --- |
| **Correta. Nota máxima.** | Esta resposta ganha todos os pontos. |
| **Nenhum ponto. A resposta final é diferente.** | O Modelshot leu uma resposta que não é a sua. Procure uma palavra a mais ou um acento que falta. |
| **Nenhum ponto. Só a unidade é diferente.** e o que fazer | O número é o seu, mas só uma das duas respostas tem unidade. Indique a unidade na sua pergunta. |
| **Nenhum ponto. O modelo dá mais de uma resposta final.** | O modelo se corrige, como em `42. Actually, 41.`, e o Modelshot não consegue saber qual resposta conta. |
| **Nenhum ponto. A resposta do modelo precisa conter só a solução ou terminar com “The answer is: …”.** | A resposta é uma frase, e o Modelshot não consegue saber qual parte é a solução. |
| **Nenhum ponto. O texto é diferente, considerando também espaços e sinais.** | Com **Texto exato**, cada caractere conta. |
| **Nenhum ponto. A resposta precisa ser um único objeto JSON com exatamente estes campos.** | Com **Campos JSON**, há outro texto, ou um campo falta ou sobra. |
| **Pontos: 2 de 3. total deveria ser 135.** | Com **Campos JSON**, este valor é diferente. Os outros ganham os pontos deles. |

Veja em [Método de avaliação](#grading-method) os pontos de cada método.

Teste mais do que a resposta ideal. Por exemplo:

- Sua própria resposta no meio de uma frase inteira.
- A resposta com a unidade ou sem o acento.
- Uma resposta errada parecida com a certa. Ela precisa falhar.

Se uma boa resposta não receber pontos, mude a pergunta para que ela peça uma forma mais clara ou use outro método de avaliação.

O campo aceita uma resposta de várias linhas, então você pode colá-la como o modelo a escreveu. Em um benchmark com [várias variantes](#question-versions), o texto que você testa é comparado com a resposta de **Variante 1**.

No terminal, use `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Assunto, nível e ID

Rótulos que agrupam as perguntas nos resultados. Eles não são enviados ao modelo e não afetam a nota.

Abra **Assunto, nível e ID** no fim de uma pergunta. Você pode deixar tudo como está. Os rótulos se tornam úteis quando um benchmark tem perguntas de tipos diferentes.

| Campo | Para que serve | Valor inicial |
| --- | --- | --- |
| **Assunto** | O tema, como `history`. Os resultados mostram a pontuação e as variações de cada assunto. | `general` |
| **Habilidade** | O que a pergunta pede que o modelo faça, como `dates`. [Pontuação por habilidade](#scores-by-skill) mostra uma linha para cada combinação de assunto e habilidade. | `general` |
| **ID** | Um nome para esta pergunta no arquivo do benchmark e na prévia. Duas perguntas não podem ter o mesmo. | `question-1`, `question-2` e assim por diante |
| **Nível** | O grau de dificuldade, na sua opinião: 1 para fácil, 2 para média, 3 para difícil. | 2 |

Dê o mesmo assunto às perguntas do mesmo grupo, sempre escrito da mesma forma. Dois ou três assuntos com várias perguntas cada um informam mais que dez assuntos com uma.

Ninguém verifica o nível. Uma pergunta do nível 3 vale o mesmo que uma do nível 1. Em um benchmark com [variantes de cada pergunta](#question-versions), as perguntas que mudam e têm o mesmo assunto, habilidade e nível são comparadas como um só grupo.

Você raramente precisa mudar um ID. Uma pergunta mantém o ID quando você edita o benchmark. Se você remover uma pergunta, uma versão posterior pode dar o ID dela a outra. A lista de respostas mostra a primeira linha de uma pergunta, e não o ID.

O assunto, a habilidade e o ID podem ter até 64 letras de A a Z, dígitos, hifens, sublinhados e pontos. Você pode digitar qualquer texto. Se um rótulo precisar ser escrito de outra forma, ela aparece abaixo do campo, por exemplo **Nome salvo: Historia-de-Espana.**

No terminal, a folha tem os campos `topic`, `skill`, `level` e `id`.

### Importar de uma planilha

Importa perguntas e respostas de duas colunas de uma planilha ou de um arquivo CSV. Você vê o resultado antes de as perguntas serem adicionadas.

1. Na sua planilha, selecione duas colunas: a pergunta e a resposta correta. Uma terceira coluna pode explicar por que a resposta está certa.
2. Copie-as e cole-as na caixa desta página.
3. Confira a lista abaixo de **3 perguntas encontradas**, ou do número que aparecer. Ela mostra as cinco primeiras.
4. Selecione **Adicionar 3 perguntas**. O botão mostra quantas serão adicionadas.

A página é aberta com **Colar perguntas de uma planilha** quando você começa um benchmark ou com **Colar de uma planilha** abaixo das suas perguntas. Esse botão não aparece em um benchmark com [variantes de uma pergunta](#question-versions), e um arquivo CSV aberto nesse caso é recusado, porque ele tem só uma variante de cada pergunta.

**Escolher arquivo CSV…** lê um arquivo em vez de um texto colado. CSV é um formato de texto simples que todo programa de planilhas consegue salvar. São aceitos arquivos que terminam em `.csv`, `.tsv` ou `.txt`, até 1 MiB. Se o seu programa oferecer CSV em UTF-8, use essa opção, para que cada acento chegue como você o escreveu. Um arquivo do Excel, do Numbers ou do OpenDocument não pode ser lido diretamente. Salve-o antes como CSV. O texto do arquivo aparece na caixa, onde você pode corrigi-lo. Se você digitou ou colou outro texto ali, adicione-o ou apague-o antes. Até lá, nenhum arquivo é aberto, porque ele substituiria o seu texto.

Como as linhas são lidas:

- Uma linha da planilha é uma pergunta. Linhas vazias são puladas, assim como uma primeira linha como `sep=;`, que alguns programas gravam para o Excel.
- As colunas são separadas por tabulações, vírgulas ou pontos e vírgulas, com ou sem um espaço depois. Se houver uma tabulação, ela vale, a não ser que uma vírgula ou um ponto e vírgula sirva claramente melhor, por exemplo porque divide os títulos ou, em um arquivo `.csv`, porque divide todas as linhas e a tabulação não. Sem tabulação, o Modelshot usa o sinal que divide a maior parte das linhas em duas ou três colunas.
- Uma célula que contém o sinal separador ou uma quebra de linha precisa estar entre aspas duplas. Os programas de planilhas fazem isso por você.
- A primeira linha fica de fora se as duas primeiras células dela forem títulos, como `Question` e `Answer`, `Prompt` e `Expected` ou `Pregunta` e `Respuesta`. Se os títulos trouxerem a resposta primeiro, como `Answer` e `Question`, as duas colunas trocam de lugar. Qualquer outro título é lido como uma pergunta, por isso remova-o. Até cinco linhas acima dos títulos com uma só célula, como um título geral, ficam de fora e são contadas. Uma vírgula ou um ponto e vírgula que cria mais células do que há títulos pertence a uma frase, por isso essa linha fica de fora e é contada.
- Uma primeira coluna que só numera as perguntas fica de fora. O título dela é `No`, `Nr`, `#`, `ID` ou uma palavra parecida, ou cada célula abaixo de outro título está vazia ou é um número como `1` ou `q-1`. Sem títulos, ela precisa contar as linhas, como 1, 2 e 3. Nesse caso, aparece **A primeira coluna, “No”, será ignorada. Se as perguntas dependerem dela, inclua o conteúdo nas próprias perguntas.**
- Uma terceira coluna é a explicação de por que a resposta está certa, seja qual for o título. Com outro título, como `Options` ou `Topic`, aparece **A coluna “Options” é lida como a explicação e não é enviada ao modelo. Se as perguntas precisarem dela, inclua o conteúdo no texto delas.**
- Duas colunas podem ser a resposta, como `Solution` e `Answer`. Nesse caso, a solução se torna a explicação. Com `Answer` e `Correct answer`, não é possível saber qual delas é a resposta, por isso nenhuma linha é aceita.
- Se uma coluna com outro título, como `Topic` ou `Options`, fica antes da pergunta ou entre a pergunta e a resposta e contém textos, também nenhuma linha é aceita. O Modelshot não consegue saber se a pergunta precisa deles. O mesmo acontece com `Input`, `Question` e `Answer`. Inclua esse texto nas perguntas e copie as colunas de novo.

As novas perguntas são verificadas como a última pergunta do seu rascunho ou, se não houver nenhuma, como **Resposta curta**. Com **Campos JSON**, a segunda coluna precisa conter objetos JSON. Com **Texto livre**, a segunda coluna contém os critérios de uma boa resposta.

Para respostas curtas, **Pedir que o modelo termine com “The answer is: …”** acrescenta uma linha a cada pergunta, para que o Modelshot encontre a solução em uma resposta longa. A opção está ativada por padrão. Desative-a se suas perguntas já pedirem isso. Veja [Método de avaliação](#grading-method).

| Mensagem | O que significa |
| --- | --- |
| **Cada linha precisa de uma pergunta e de uma resposta. Copie as duas colunas de uma vez.** | Nenhuma pergunta foi encontrada. Muitas vezes, só uma coluna foi copiada. |
| **1 linha sem pergunta ou sem resposta será ignorada: “Capital?”.** | Uma das duas células está vazia, ou a linha é um título geral acima dos títulos das colunas. A mensagem cita a primeira linha assim. |
| **1 linha com colunas demais será ignorada. Copie só a pergunta, a resposta e a explicação.** | O Modelshot não adivinha qual coluna contém a resposta nem se a pergunta precisa de outra. Uma célula que contém o sinal separador precisa estar entre aspas duplas. |
| **Um benchmark pode ter até 50 perguntas. Só as primeiras 50 serão adicionadas.** | O resto fica de fora. O número é menor se o seu rascunho já tem perguntas. |

Adicionar ainda não salva nada. As perguntas ficam recolhidas na sua lista, onde você pode abrir e mudar cada uma. Se o benchmark não tiver nome, ele recebe o nome do arquivo. Uma pergunta que aparece duas vezes é adicionada duas vezes, e [salvar](#save-a-benchmark) mostra depois quais são iguais. **Voltar** retorna sem adicionar nada e guarda o seu texto. O formulário mostra então **3 perguntas coladas ainda não foram adicionadas.** ou, no caso de um arquivo, **3 perguntas do arquivo ainda não foram adicionadas.** Selecione **Mostrar** para voltar a elas ou **Descartar** para abandoná-las. O benchmark não é salvo antes de você decidir. Se você começou por esta página, **Voltar** pede confirmação antes de descartar o seu texto.

No terminal, `modelshot benchmark new --from FILE` lê um arquivo CSV, e `modelshot benchmark new --from - --name NAME`, as linhas que você cola. Os dois comandos salvam as perguntas na sua biblioteca. Com `--out SHEET`, eles gravam uma folha que você ainda pode mudar.

### Variantes de uma pergunta

Define três ou mais variantes de cada pergunta com dados diferentes. Cada snapshot repete uma variante e acrescenta outra que muda.

A caixa **Escrever variantes de cada pergunta** fica em **Mais opções**. Ela está desativada por padrão e vale para o benchmark inteiro.

| O que muda | Desativada | Ativada |
| --- | --- | --- |
| Você escreve para cada pergunta | 1 variante | De 3 a 128 variantes |
| Um snapshot usa para cada pergunta | 1 variante | 2 variantes |
| Igual em cada novo teste | Todas as perguntas | Uma variante de cada pergunta |
| Diferente em cada novo teste | Nada | Outra variante de cada pergunta |

Deixe-a desativada no seu primeiro benchmark. Há menos para escrever, a execução é mais curta, e você sempre compara respostas às mesmas perguntas.

Ative-a se você mede o mesmo modelo muitas vezes e quer saber se uma boa pontuação também vale para perguntas que ele não acabou de ver. Os resultados mostram então duas pontuações. A [Pontuação das repetidas](#replay-score) é a da variante que se repete, e a [Pontuação das novas](#fresh-score), a da que muda. Em troca, há mais para escrever e o dobro de solicitações: 10 perguntas geram 20 em cada snapshot.

Quando você a ativa, o seu texto se torna **Variante 1**, e cada pergunta ganha mais duas variantes vazias. **Adicionar variante** acrescenta uma. **Remover variante** tira uma imediatamente, sem possibilidade de recuperá-la, e não aparece enquanto uma pergunta só tem 3. Cada variante tem sua própria pergunta, resposta e explicação. O método de avaliação, os critérios, o assunto, a habilidade, o nível e o ID são comuns a todas. Com **Campos JSON**, todas as variantes precisam dos mesmos nomes de campo.

Mude os dados e mantenha a tarefa. Por exemplo, com a pergunta sobre o pacote que chega 3 dias úteis depois:

| Variante | O pacote sai na | Resposta correta |
| --- | --- | --- |
| **Variante 1** | Sexta-feira | `Wednesday` |
| **Variante 2** | Segunda-feira | `Thursday` |
| **Variante 3** | Quinta-feira | `Tuesday` |

Mantenha as variantes com a mesma dificuldade. Se uma for mais difícil, a pontuação muda embora o modelo não tenha mudado, e o Modelshot não tem como perceber isso.

A [seed](#seed) do primeiro snapshot decide qual variante se repete. Nem sempre é a **Variante 1**. Um [novo teste](#recheck) a usa de novo e seleciona uma variante que muda e que o snapshot anterior não usou. Com 3 variantes, a que muda alterna entre as outras duas. Escreva mais para uma série longa.

Se você desativar a caixa de novo, só a **Variante 1** de cada pergunta é salva. As outras variantes permanecem no rascunho até você salvar ou sair, caso você mude de ideia.

No terminal, `modelshot benchmark new --rotating --out quiz.json` grava uma folha com variantes.

### Versão e créditos

O número de versão e o autor, a fonte, a seleção e a licença de um benchmark. Os créditos são opcionais até você compartilhá-lo.

Abra **Mais opções** abaixo das perguntas para vê-los.

**Versão** importa depois de uma mudança. Uma pontuação só tem sentido junto com as perguntas por trás dela, por isso cada mudança salva recebe uma versão própria. Um novo benchmark começa com `1`. Quando você [edita](#preview-a-benchmark) um, o Modelshot preenche a próxima versão livre na sua biblioteca: `2` depois de `1`, `1.10` depois de `1.9` e `beta-2` depois de `beta`. Você pode digitar outra. Ela pode ter até 64 letras de A a Z, dígitos, hifens, sublinhados e pontos. Se precisar ser escrita de outra forma, a linha abaixo começa com **Gravada como** e mostra como.

Os quatro créditos acompanham o benchmark, também quando você o compartilha:

| Campo | O que escrever | Valor inicial |
| --- | --- | --- |
| **Autor** | Quem escreveu as perguntas. Cite também o primeiro autor se você copiou algo. | `Local author` |
| **Fonte das perguntas** | Um livro, uma prova ou um endereço da web, ou que você mesmo as escreveu | `Original` |
| **Licença** | O que os outros podem fazer com elas, como `Private` ou o nome de uma licença como `CC BY 4.0` | `Private` |
| **Método de seleção** | Por que estas perguntas e não outras, como `The ten we get most often` | `Manual` |

Eles não mudam em nada o teste de um modelo. Preencha-os antes de compartilhar o benchmark e, de preferência, antes do primeiro snapshot. Eles também ajudam você quando abre o arquivo um ano depois.

**Licença** é uma informação, e não uma trava. Ela não impede ninguém que tenha o arquivo de usá-lo. O Modelshot não pode saber se você tem o direito de compartilhar um texto, por isso verifique isso você mesmo.

Quando você edita um benchmark, os três primeiros créditos são mantidos. **Método de seleção** muda para `Manual selection or edit from SHA-256` e um código longo. O código é a soma de verificação da versão de que você partiu, para que o leitor veja de onde vem a sua. Você pode acrescentar algo ou escrever outro texto.

Nenhum dos quatro pode ficar vazio, e cada um pode ter até 4.096 bytes, mais ou menos o mesmo número de letras. Eles não contêm quebras de linha. Uma quebra colada vira um espaço. A [prévia](#preview-a-benchmark) mostra o autor e os termos abaixo do nome, e os outros dois em **Fonte e verificação**.

Esta parte também contém a caixa das [variantes de uma pergunta](#question-versions). As variantes pertencem a uma mesma pergunta dentro do mesmo benchmark. Elas não têm relação com o número de versão.

No terminal, a folha tem os campos `version`, `author`, `source`, `license` e `selection`.

### Salvar um benchmark

Valida o benchmark e o salva na sua biblioteca. Se faltar algo, o Modelshot mostra o problema e um link para o campo.

O botão no alto da página é **Salvar benchmark** para um novo e **Salvar nova versão** quando você edita um. Se estiver tudo preenchido, a [prévia](#preview-a-benchmark) do benchmark pronto é aberta com a mensagem **Salvo na sua biblioteca.** De lá, você pode usá-lo em um novo snapshot.

Se faltar algo, uma linha no alto mostra quantos problemas há e cita o primeiro. Por exemplo: **3 problemas a corrigir antes de salvar. Nome. Dê um nome ao benchmark.** Cada campo com um problema tem um contorno vermelho com uma mensagem abaixo, e a pergunta dele tem um símbolo de aviso na lista. O primeiro já está pronto para você digitar. Quando ele está certo, a mensagem desaparece, e **Ir para o problema** leva ao próximo. Quando aparecer **Nada mais está pendente.**, selecione o botão de novo.

| Mensagem | O que fazer |
| --- | --- |
| **Dê um nome ao benchmark.** | Digite um nome. |
| **Use pelo menos uma letra de A a Z ou um dígito.** | Um nome, assunto, habilidade ou ID só tem sinais ou letras que o arquivo não pode conter. Acrescente uma letra simples ou um dígito. |
| **Escreva a pergunta.** | Uma pergunta está vazia. Preencha-a ou remova-a. |
| **Esta pergunta é igual à pergunta 1.** | Duas perguntas são iguais. Mude ou remova uma delas. |
| **Esta variante é igual a outra da mesma pergunta.** | Mude os dados em uma das variantes. |
| **Adicione a resposta correta.** | Só uma pergunta que você mesmo avalia pode ficar sem uma. |
| **Não é possível verificar isto como resposta curta.** e o que fazer | A resposta tem uma quebra de linha ou só sinais que a verificação não compara. Escreva-a em uma única linha ou use outro [método de avaliação](#grading-method). |
| **Uma resposta curta tem até 500 caracteres. Para uma mais longa, escolha “Texto exato”.** | Encurte a resposta ou use [Texto exato](#grading-method). |
| **A vírgula pode indicar milhares ou decimais. Escreva o número sem vírgula, ou com um ponto para os decimais.** | `1,234` pode ser lido de duas maneiras. Escreva `1234` ou `1.234`. |
| **Escreva só a resposta, sem “The answer is”.** | Essas palavras indicam a solução em uma resposta, por isso não podem fazer parte dela. |
| **2 perguntas coladas ainda não foram adicionadas.** | Você saiu da página [Importar de uma planilha](#import-from-a-spreadsheet) sem adicioná-las. **Mostrar** volta a elas. **Descartar** as abandona. |
| **Escreva a resposta em JSON, como {"cidade": "Paris"}.** | Verifique as chaves, as aspas e as vírgulas. |
| **O mesmo campo aparece duas vezes. Mantenha só um.** | Dois campos têm o mesmo nome, por isso só um deles poderia contar. |
| **Use de 1 a 12 campos.** | Remova alguns ou peça-os em uma segunda pergunta. |
| **Mude o nome do campo** e mais | O nome de um campo tem um espaço, um acento ou outro sinal, ou é longo demais. |
| **O número em** um campo **é longo demais para ser comparado com exatidão. Coloque-o entre aspas.** | Escreva-o como texto e peça texto também ao modelo. |
| **Use os mesmos nomes de campo em todas as variantes.** | Compare-os com os de **Variante 1**. |
| **Escreva de 3 a 128 variantes desta pergunta.** | A pergunta tem [variantes](#question-versions) de menos ou demais. Selecione **Adicionar variante** ou remova algumas. |
| **Adicione um critério.** | Um critério está vazio. Preencha-o ou remova-o com o X dele. |
| **A pergunta 1 tem o mesmo ID.** | Mude um dos dois em [Assunto, nível e ID](#topic-level-and-id). |
| **Selecione pelo menos uma pergunta.** | Todas as caixas estão vazias. Marque uma. |
| **Adicione uma pergunta.** | A lista está vazia. Selecione **Adicionar pergunta**. |
| **Um benchmark pode ter até 50 perguntas. Remova algumas.** | Escreva o resto como um segundo benchmark. |
| **Informe uma versão, como 1.** | A versão está vazia ou não tem nenhuma letra simples nem dígito. |
| **Sua biblioteca já tem esta versão. Escreva outra.** | Já existe um benchmark com este nome e esta versão. Mude um dos dois. |
| **Preencha os quatro créditos, cada um em uma linha.** | Um dos [quatro créditos](#version-and-credits) está vazio ou tem mais de 4.096 bytes. |
| **Encurte** e um tamanho | Um texto é longo demais. Os limites são 96 KiB para uma pergunta, 8 KiB para uma resposta, 4 KiB para uma explicação e 1 KiB para um critério. |

Mais duas mensagens podem aparecer em vermelho acima da página. **o arquivo de benchmark ultrapassa 4 MiB** significa que o benchmark inteiro tem texto demais, cerca de quatro milhões de letras, por isso divida-o em dois. **dados que contêm uma credencial de provedor** significa que uma das suas chaves de API está em algum lugar do texto. Remova-a.

Salvar grava um arquivo na pasta `benchmarks` da sua [pasta de dados](#data-folder). Ele contém as perguntas, as respostas, as explicações, os critérios de avaliação, os rótulos e os créditos como texto legível. O que você digitou em [Testar uma resposta](#test-an-answer) não está nele, nem as perguntas desmarcadas.

Uma versão salva nunca muda. **Salvar nova versão** grava um segundo arquivo ao lado do primeiro, mesmo que você não tenha mudado nada. Se a versão anterior usava [Resposta curta (BBEH v1)](#grading), a nova usa a regra atual de resposta curta, e uma linha acima das perguntas avisa disso. Se o formulário de um novo snapshot estava usando a versão anterior, ele passa para a nova, e a mensagem é **Salvo na sua biblioteca. A página Novo snapshot usa esta versão agora.** Seus snapshots mantêm as perguntas com que foram feitos.

Snapshots feitos com duas versões não podem ser comparados, por menor que seja a mudança, mesmo que seja só um crédito. Por isso, corrija suas perguntas antes de começar uma série longa. Veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

O Modelshot verifica a forma do que você escreveu. Ele não pode saber se uma resposta está errada ou se uma pergunta não está clara. Leia cada pergunta na prévia como se você fosse o modelo. Você consegue responder só com o texto, e a sua resposta é a que está abaixo dele?

No terminal, `modelshot benchmark check FILE` lista tudo o que falta, e `modelshot benchmark save FILE` salva o benchmark.

## Configurações e ferramentas

### Página Configurações

Define a aparência e a inicialização do aplicativo. Estas configurações não afetam snapshots nem solicitações.

Para abri-la, selecione **Configurações** perto do fim da barra lateral ou pressione Ctrl+`,`. Em um Mac, use Command em vez de Ctrl.

Cada mudança vale imediatamente e é salva para a próxima vez que o aplicativo for iniciado. Não há um botão para salvar, como informa a observação ao lado do título: **As alterações são salvas automaticamente**.

| Configuração | O que muda |
| --- | --- |
| **Idioma** | O idioma dos menus, das explicações e dos resultados. Veja [Idioma](#language). |
| **Tamanho do texto** | O tamanho do texto e dos controles. Veja [Tamanho do texto](#text-size). |
| **Tema** | Cores claras ou escuras. Veja [Tema](#theme). |
| **Barra lateral** | Nomes ou só ícones na borda esquerda. Veja [Barra lateral](#sidebar). |
| **Reduzir movimento** | Se os controles aparecem aos poucos e deslizam. Veja [Reduzir movimento](#reduce-motion). |
| **Página inicial** | A página que aparece ao iniciar. Veja [Página inicial](#startup-page). |
| **Restaurar tamanho da janela** | Se a janela é aberta com o último tamanho. Veja [Restaurar tamanho da janela](#restore-window-size). |
| **Tour** | **Fazer o tour** mostra o aplicativo com um exemplo simulado. Veja [Tour guiado](#guided-tour). |
| **Primeiros passos** | Mostra ou oculta a lista de tarefas iniciais na página Snapshots. Veja [Primeiros passos](#first-steps). |
| **Pasta de dados** | Mostra onde estão seus arquivos. **Copiar caminho** copia esse local, para que você possa colá-lo em um gerenciador de arquivos ou em um terminal. Veja [Pasta de dados](#data-folder). |

**Restaurar padrões**, no canto superior direito, devolve a aparência e a inicialização do aplicativo ao estado original. Veja [Restaurar padrões](#restore-defaults).

O provedor, o modelo e as opções de uma execução não estão nesta página. Você os define no formulário de um [novo snapshot](#new-snapshot), e **Salvar como padrão** guarda ali alguns deles. Veja [Salvar como padrão](#save-defaults). Os comandos em um terminal não usam as configurações desta página.

Enquanto uma execução iniciada por você está em andamento, **Configurações** e **Ferramentas** ficam indisponíveis até ela terminar. Você ainda pode mudar o tamanho do texto com o teclado. Uma execução agendada não bloqueia a página.

Se uma caixa vermelha mostrar **Estas configurações valem até você fechar o Modelshot. Não foi possível salvá-las**, o resto da linha traz o motivo, como um disco cheio ou a falta de uma permissão. Corrija o problema e mude qualquer configuração de novo.

No terminal, `modelshot config` mostra e muda os padrões de uma execução. As outras configurações só mudam a aparência da janela.

### Idioma

O idioma do aplicativo: inglês, espanhol, francês, alemão, português ou italiano. O Modelshot começa em inglês em todos os computadores, seja qual for o idioma do seu sistema.

Para usar outro, abra **Configurações** e selecione-o na lista ao lado de **Idioma**, em **Aparência**. Antes de você ter um snapshot, os seis idiomas também ficam no fim da página **Snapshots**. Cada um aparece com o nome que os falantes dele usam, por isso você encontra o seu mesmo que não consiga ler o resto da página. A mudança vale imediatamente.

Ela muda os menus, os botões, as explicações, as mensagens e a forma como datas e números são escritos. Em um campo numérico, como **Temperatura**, você pode digitar uma vírgula ou um ponto antes das casas decimais. O seguinte não muda:

- O que um modelo recebe. Uma pergunta com outras palavras é outra pergunta, e você não poderia mais comparar as respostas dela com as anteriores.
- Perguntas, respostas, revisões e nomes, que ficam no idioma em que foram escritos.
- Snapshots e arquivos exportados, que contêm suas observações em inglês. Assim, um arquivo significa o mesmo em todos os computadores.

Para fazer perguntas a um modelo no seu próprio idioma, [escreva um benchmark](#new-benchmark) nele.

No terminal, tudo está em inglês, para que um script leia as mesmas palavras em todos os computadores. Não há um comando para mudar isso.

### Tamanho do texto

Ajusta o tamanho do texto e dos controles, de 80% a 200%. O padrão é 110%.

Aumente as letras se precisar se inclinar para a frente para lê-las. Todo o resto cresce junto.

Defina o tamanho em **Aparência**, em **Configurações**:

- **Automático** seleciona um tamanho com base na altura da tela. Ele está desativado por padrão. Se você desmarcar a caixa, o tamanho fica no número mostrado.
- Os botões de menos e de mais mudam o tamanho em passos de 10%. Eles também desativam **Automático**.

Você pode mudar o tamanho em qualquer página, também durante uma execução:

| Ação | Use |
| --- | --- |
| Mudar o tamanho passo a passo | Segure Ctrl e gire a roda do mouse, ou faça o gesto de pinça em um touchpad |
| Aumentar o texto | Ctrl+`+` |
| Diminuir o texto | Ctrl+`-` |
| Voltar para 110% | Ctrl+`0` |

Em um Mac, use Command em vez de Ctrl. Depois de cada uma dessas mudanças, o novo tamanho aparece por um momento no alto da janela.

Com **Automático**, o tamanho depende da altura da tela nas unidades que o seu sistema usa. Em uma tela que o sistema amplia, esse número é menor que o número de pixels.

| Altura da tela | Tamanho |
| --- | --- |
| Menos de 800 | 110% |
| De 800 a 1299 | 120% |
| De 1300 a 1899 | 140% |
| 1900 ou mais | 160% |

Vale a tela em que a janela foi aberta. Se você mover a janela para outra tela e o texto não ficar bem nela, defina você mesmo um tamanho. Se o sistema não informar a tela, **Automático** significa 120%.

Um texto grande precisa de mais espaço. Em uma janela pequena, a barra lateral passa a mostrar só ícones, e, se ainda faltar espaço, barras de rolagem permitem chegar ao resto da página. Se você prefere um texto grande e os nomes na barra lateral, aumente a largura da janela.

No terminal, as letras são as do seu terminal, por isso não há um comando para isso.

### Tema

Define o modo claro, o modo escuro ou o modo do sistema operacional.

| Opção | Efeito |
| --- | --- |
| **Sistema** | A configuração clara ou escura do Windows ou do macOS, também quando ela muda. É a opção padrão. |
| **Claro** | Texto escuro em uma página clara. |
| **Escuro** | Texto claro em uma página escura. |

No Linux, o aplicativo não recebe a configuração do sistema, por isso **Sistema** sempre significa cores claras ali. Para usar cores escuras, selecione **Escuro**.

A mudança aparece imediatamente e é mantida na próxima vez que o aplicativo for iniciado. Há três lugares para fazê-la:

- **Configurações**, em **Aparência**.
- **Ferramentas**, também em **Aparência**.
- A [Pesquisa](#search), onde os três se chamam **Tema do sistema**, **Tema claro** e **Tema escuro**.

No terminal, as cores são as do seu terminal, por isso não há um comando para isso.

### Barra lateral

Mostra a barra lateral com nomes e ícones, ou só com ícones, para deixar mais espaço para a página.

| Opção | Efeito |
| --- | --- |
| **Automático** | Nomes e ícones enquanto a janela tem espaço para os dois, e só ícones em uma janela estreita. É a opção padrão. |
| **Só ícones** | Sempre só os ícones. |

**Recolher barra lateral**, o botão ao lado do nome Modelshot, seleciona **Só ícones**. **Expandir barra lateral**, acima dos ícones, volta para **Automático**. Ctrl+B faz o mesmo. Em um Mac, use Command em vez de Ctrl. A escolha é mantida depois de reiniciar.

Com **Automático**, um [tamanho do texto](#text-size) maior e este manual ao lado da página também ocupam espaço. Por isso, os nomes podem desaparecer sem que você tenha mudado a janela. Aumente a largura da janela, use um texto menor ou feche o manual para vê-los de novo. Até lá, o botão não aparece, e Ctrl+B seleciona **Automático** e mostra o que é preciso fazer.

Quando só os ícones aparecem:

- Pare o ponteiro sobre um ícone para ler o nome dele.
- As setas para [voltar e avançar](#back-and-forward) não aparecem. As teclas e os botões do mouse continuam funcionando.
- A lista **Recentes**, com seus últimos snapshots, se reduz ao snapshot que está aberto. A [Página Snapshots](#snapshots-page) ainda mostra todos.
- Um [agendamento](#active-schedule) ativo aparece como um ponto no ícone dele.

Selecione **Só ícones** se você quiser uma página larga para respostas longas e já conhecer os ícones.

No terminal, não há barra lateral nem um comando para ela.

### Reduzir movimento

Desativa as transições, como botões que deslizam e painéis que surgem aos poucos. Desativado por padrão.

Ative esta opção se movimentos na tela cansam ou incomodam você. Os controles mudam então imediatamente, e os quadrados que mostram o andamento de uma execução não pulsam mais.

Nada mais muda. O Modelshot não lê a configuração parecida do seu sistema operacional, por isso ative esta você mesmo, ainda que use aquela.

No terminal, nada se move, por isso não há um comando para isso.

### Página inicial

A página que o Modelshot abre ao iniciar.

| Opção | Indicada para quem |
| --- | --- |
| **Snapshots** | Lê e compara resultados anteriores. É a opção padrão. |
| **Novo snapshot** | Quer fazer logo perguntas a um modelo. Só abre o formulário. Nada é enviado antes de você mesmo iniciar uma execução. |
| **Benchmarks** | Escreve ou edita as próprias perguntas. |

A opção vale a partir da próxima vez que o Modelshot for iniciado. A página atual permanece aberta.

Se você iniciar o Modelshot abrindo um arquivo, esse arquivo aparece em vez da página inicial.

No terminal, cada comando vai direto ao resultado, por isso não há uma página inicial.

### Restaurar tamanho da janela

Abre a janela com o tamanho que ela tinha quando o Modelshot foi fechado. Ativado por padrão.

O Modelshot guarda a largura, a altura e se a janela ocupava a tela inteira. Ele não guarda a posição, porque é o sistema que decide onde uma janela aparece. Se o último tamanho não couber na tela, a janela é aberta com um tamanho menor.

Se você desativar esta opção, o tamanho guardado é excluído. A partir daí, a janela sempre é aberta com o tamanho original, que é amplo e cabe na sua tela.

Desative-a, por exemplo, se você compartilha o computador ou alterna com frequência entre uma tela grande e uma pequena.

No terminal, a janela é a do seu próprio terminal, por isso não há um comando para isso.

### Restaurar padrões

Redefine as configurações de aparência e de inicialização. Snapshots, benchmarks e chaves de API não são afetados.

O botão fica no canto superior direito de **Configurações**. Ele age imediatamente, sem pedir confirmação. Depois aparece a mensagem **A interface voltou às configurações padrão.** Não há um botão para desfazer, mas você pode definir cada configuração de novo.

| Volta ao estado original | Valor |
| --- | --- |
| [Idioma](#language) | Inglês |
| [Tamanho do texto](#text-size) | 110% |
| [Tema](#theme) | **Sistema** |
| [Barra lateral](#sidebar) | **Automático** |
| [Reduzir movimento](#reduce-motion) | Desativado |
| [Página inicial](#startup-page) | **Snapshots** |
| [Restaurar tamanho da janela](#restore-window-size) | Ativado |
| [Primeiros passos](#first-steps) | Visíveis até o quinto snapshot ou até todos os passos estarem concluídos |
| Largura da lista de respostas | A largura original |

O botão não afeta seus snapshots e benchmarks, a [referência](#baseline) fixada, seus [modelos salvos](#saved-models), seus [perfis de configurações](#settings-profiles), uma chave salva nem o que [Salvar como padrão](#save-defaults) guardou.

Para devolver o formulário de um novo snapshot aos valores originais, mude-os ali e selecione **Salvar como padrão** de novo.

No terminal, `modelshot config --reset` restaura os padrões de uma execução. Para a aparência da janela, não há um comando.

### Menu Ferramentas

Ações que não pertencem a uma só página: abrir um arquivo, iniciar o tour, criar o exemplo offline, reconstruir o índice e mudar o tema.

Selecione **Ferramentas** no fim da barra lateral.

| Item | O que faz |
| --- | --- |
| **Abrir snapshot…** | Abre um snapshot de qualquer pasta. Ctrl+O faz o mesmo. Você também pode selecionar aqui um arquivo de benchmark. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Fazer o tour** | Mostra as partes principais do aplicativo em cerca de um minuto, com um exemplo simulado. Veja [Tour guiado](#guided-tour). |
| **Executar exemplo offline** | Cria dois snapshots simulados e os abre como uma comparação. |
| **Reconstruir índice** | Lê de novo todos os snapshots salvos e cria uma lista nova. Veja [Reconstruir índice](#rebuild-index). |
| **Sistema**, **Claro**, **Escuro** | Definem as cores. Veja [Tema](#theme). |
| **Atalhos de teclado** | Mostra a lista de teclas. Veja [Atalhos de teclado](#keyboard-shortcuts). |
| **Sobre o Modelshot** | Mostra a versão, os direitos autorais e a licença do Modelshot. **Licença e código-fonte** abre no navegador a página do Modelshot no GitHub. **Licença da fonte** abre a licença das letras usadas na tela. |

**Executar exemplo offline** não exige conta, chave de API nem conexão de rede. Os dois snapshots têm 12 perguntas cada um. O primeiro só tem respostas certas, e o segundo tem algumas erradas, para mostrar como é uma perda. As perguntas são sempre as mesmas.

Cada exemplo é salvo em uma pasta própria dentro de `examples`, na sua [pasta de dados](#data-folder). Ele não é adicionado aos seus snapshots salvos. Para ver um desses arquivos depois, selecione **Abrir snapshot…**. Você pode excluir essas pastas a qualquer momento.

O exemplo traz sua própria [referência](#baseline). Ela deixa de valer quando você vai para outra página da barra lateral ou abre outro snapshot. Se você tinha fixado uma sua, a sua volta nesse momento.

Enquanto uma execução iniciada por você está em andamento, o menu fica indisponível até ela terminar. Uma execução agendada não o bloqueia.

No terminal, cada item é um comando próprio, como `modelshot manual`, `modelshot paths` ou `modelshot --version`.

### Atalhos de teclado

Atalhos para abrir páginas, percorrer os resultados e mudar o tamanho do texto. Nenhum atalho inicia uma execução nem dá uma autorização.

Para ver a lista no aplicativo, selecione **Ferramentas** e **Atalhos de teclado** ou pressione Ctrl+`/`. Em um Mac, use Command em vez de Ctrl.

| Em qualquer lugar | Teclas |
| --- | --- |
| Novo snapshot | Ctrl+N |
| Pesquisar tudo | Ctrl+F ou Ctrl+K |
| Snapshots | Ctrl+1 |
| Benchmarks | Ctrl+2 |
| Agendamento | Ctrl+3 |
| Marketplace | Ctrl+4 |
| Abrir arquivo de snapshot | Ctrl+O |
| Voltar, avançar | Alt+seta para a esquerda, Alt+seta para a direita |

| Leitura dos resultados | Teclas |
| --- | --- |
| Visão geral, Respostas ou a última aba | 1, 2 ou 3 |
| Próxima resposta | Seta para baixo ou J |
| Resposta anterior | Seta para cima ou K |
| Percorrer o mapa de respostas | As quatro setas |
| Abrir a resposta marcada do mapa | Enter |

| Interface | Teclas |
| --- | --- |
| Próximo controle | Tab |
| Controle anterior | Shift+Tab |
| Usar o controle marcado | Espaço |
| Rolar uma página | Page Up, Page Down, Home ou End |
| Texto maior, menor ou padrão | Ctrl+`+`, `-` ou `0` |
| Texto maior ou menor | Ctrl e a roda do mouse |
| Recolher ou expandir a barra lateral | Ctrl+B |
| Configurações | Ctrl+`,` |
| Fechar um painel | Esc |
| Mostrar a lista de atalhos | Ctrl+`/` |

| Ajuda | Teclas |
| --- | --- |
| Ajuda do controle em uso ou da página | F1 |
| Ajuda de um controle | Ctrl e um clique nele |

Um contorno indica o controle em que o teclado está. Se você segurar Ctrl por um momento, tudo o que tem uma explicação ganha um contorno. Veja [Ajuda contextual](#contextual-help).

Outros detalhes:

- As teclas 1, 2, 3, J e K não têm efeito enquanto você digita em um campo. As setas para cima e para baixo ainda percorrem a lista de respostas enquanto você pesquisa nela.
- A linha entre a lista de respostas e a resposta também é um controle. Vá até ela com Tab e pressione a seta para a esquerda ou para a direita para mudar a largura da lista. Você também pode arrastá-la. Um clique duplo restaura a largura original.
- Para [voltar e avançar](#back-and-forward) em um Mac, use Command e uma seta. Em um campo, essas teclas movem o cursor.
- Em um Mac, Command+W fecha a janela e Command+M a minimiza.
- As teclas da primeira tabela e as de **Configurações** e da lista de atalhos ficam sem efeito enquanto uma execução iniciada por você está em andamento. O mesmo vale enquanto o formulário **Revisar resposta**, uma caixa de seleção de arquivo, a pesquisa ou outra caixa de diálogo está aberta e enquanto este manual está sobre a página como painel. Ctrl+B fica sem efeito nos mesmos casos, exceto durante uma execução.
- Um atalho segue o caractere que a tecla digita, seja qual for o layout do teclado. Em um teclado espanhol, Ctrl+`/` é Ctrl, Shift e 7. Com outro alfabeto, como o grego ou o russo, vale a tecla que está na mesma posição em um teclado americano.
- As teclas de 1 a 4 e 0 contam como números mesmo onde precisam de Shift para isso, como na França. Se uma delas digita `+`, `-` ou `/`, como na Tchéquia, use o teclado numérico para esse sinal.
- Durante o [Tour guiado](#guided-tour), as setas para a esquerda e para a direita mudam o passo, e Esc o encerra.

No terminal, o único atalho é Ctrl+C, que encerra uma execução de forma ordenada.

### Reconstruir índice

Lê de novo cada arquivo de snapshot e recria o índice usado pela lista de snapshots. Os snapshots não são modificados.

A lista acompanha a pasta `snapshots` enquanto o aplicativo está aberto, inclusive os snapshots que um comando salva em um terminal. Reconstrua o índice em dois casos:

- A lista continua sem corresponder aos arquivos no disco.
- A página Snapshots mostra **Índice indisponível. Lendo os arquivos locais diretamente.** O índice está danificado ou não pode ser aberto. A lista ainda funciona, mas pode demorar mais para carregar.

Selecione **Ferramentas** e depois **Reconstruir índice**. Com muitos arquivos ou com arquivos grandes, isso pode demorar um pouco. No fim, aparece uma destas duas mensagens:

- **Arquivos de snapshot lidos de novo e histórico reconstruído.** A lista está atualizada.
- **Arquivos de snapshot lidos de novo. Não foi possível gravar o índice, por isso eles são lidos todas as vezes.** A lista está certa, mas não é possível gravar na [pasta de dados](#data-folder). Verifique as permissões dessa pasta e o espaço livre no disco.

O Modelshot também lê a pasta cada vez que é iniciado e depois de cada mudança, por isso você raramente precisa disto. Só são listados os arquivos que estão diretamente em `snapshots` e cujo nome termina em `.modelshot`.

Cada arquivo é verificado durante a leitura. Um arquivo que não passa aparece como **Snapshot inválido** e permanece onde está. O mesmo snapshot com dois nomes conta uma vez. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

O índice é o arquivo `history.sqlite3` na pasta de dados. Ele contém nomes de arquivos, horas, provedores, nomes de modelos, nomes de benchmarks e pontuações, mas nenhuma pergunta nem resposta. Um índice danificado não é excluído. Ele recebe um novo nome que começa com `history-damaged`.

A reconstrução não pode recuperar um snapshot cujo arquivo não existe mais. Para isso, você precisa de um [backup](#back-up-or-move-your-data).

No terminal, `modelshot history --rebuild` faz o mesmo e mostra a lista.

## Arquivos e privacidade

### Pasta de dados

A pasta que contém seus snapshots, benchmarks, relatórios e configurações. Desinstalar o aplicativo não a exclui.

Para ver onde ela está, abra **Configurações** e procure **Pasta de dados** em **Seus arquivos**. O caminho aparece ali, e **Copiar caminho** o copia. Cole-o na barra de endereço de um gerenciador de arquivos ou em um terminal.

| Sistema | Local habitual |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

No Linux, a variável `XDG_DATA_HOME` pode mudá-la de lugar. No Windows e no macOS, a pasta de uma versão preliminar antiga continua em uso se você tiver uma.

| Na pasta | O que contém |
| --- | --- |
| `snapshots` | Seus snapshots, um arquivo para cada um. Um arquivo que termina em `.pending` pertence a uma execução em andamento ou a uma interrompida. |
| `benchmarks` | Os benchmarks da [sua biblioteca](#your-library), também os que você baixou. |
| `exports` | O local sugerido para relatórios e outros arquivos que você salva. |
| `examples` | Pares de snapshots simulados do tour e de **Executar exemplo offline**. Você pode excluí-los. |
| `recovered` | Arquivos de execuções interrompidas, guardados depois de **Recuperar offline**. |
| `marketplace` | A última lista do [Marketplace](#marketplace-page) e os [dados da sua sessão](#sign-in-to-a-marketplace). Excluir esta pasta encerra sua sessão neste computador. |
| `preferences.json` | O que [Salvar como padrão](#save-defaults) guardou para o formulário de um novo snapshot. |
| `saved.json` | Seus [modelos salvos](#saved-models) e [perfis de configurações](#settings-profiles). |
| `interface.json` | As opções da [Página Configurações](#settings-page) e o tamanho da janela. |
| `kept-keys.json` | Os nomes dos provedores cuja chave o seu sistema guarda. Nunca contém uma chave. |
| `baseline.id` | Qual snapshot é a [referência](#baseline) fixada. |
| `unsaved-benchmark.json` | O benchmark que você estava escrevendo quando o Modelshot fechou sem perguntar. Ele abre na próxima vez que você iniciar o Modelshot sem outro arquivo, e então este desaparece. |
| `history.sqlite3` | O [índice](#rebuild-index), uma lista que pode ser criada de novo. |
| `.lock` | Um arquivo vazio. Com ele, o aplicativo e o terminal esperam a vez quando os dois mudam algo. |

As pastas e os arquivos aparecem quando são necessários pela primeira vez, por isso a sua pode ter menos.

Nomes que começam com `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` ou `unreadable-benchmark` são arquivos antigos que não puderam ser lidos. O Modelshot os guarda em vez de excluí-los. O mesmo vale para um arquivo em `benchmarks` que termina em `.damaged`. Você pode excluí-los quando não precisar do conteúdo.

No Linux e no macOS, o Modelshot cria suas pastas e arquivos de modo que só a sua conta de usuário possa lê-los. No Windows, valem as permissões da pasta que os contém.

Para usar outra pasta, defina a variável `MODELSHOT_HOME` com um caminho completo antes de iniciar o aplicativo ou um comando. Os dois a usam. Assim, projetos diferentes ficam separados:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

No PowerShell do Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

No terminal, `modelshot paths` mostra onde estão seus arquivos, e `modelshot paths --only data`, só esta pasta.

### Fazer backup ou mover os dados

Copie a pasta de dados para fazer backup dos seus snapshots ou para movê-los para outro computador. O Modelshot não cria backups.

Para fazer um backup:

1. Aguarde o fim de todas as execuções e feche o aplicativo.
2. Encontre a [pasta de dados](#data-folder). **Copiar caminho** em **Configurações** copia o local dela.
3. Copie a pasta inteira para um lugar privado, como um disco que só você usa.

Arquivos que você salvou em outras pastas não fazem parte dela. Copie-os também.

Se você quiser só uma parte, use esta lista:

| Copie | Para guardar |
| --- | --- |
| `snapshots` e `baseline.id` | Seus resultados e a [referência](#baseline) fixada |
| `benchmarks` | Suas próprias perguntas e as que você baixou |
| `exports` | Relatórios e outros arquivos que você salvou ali |
| `preferences.json` e `saved.json` | Padrões, modelos e perfis de configurações salvos |
| `interface.json` | O tamanho do texto, o tema e as outras opções de **Configurações** |

Você nunca precisa de `history.sqlite3` nem de `marketplace`. O Modelshot cria de novo o primeiro e a lista, e você pode entrar de novo na sua conta. Deixe `marketplace` fora de uma cópia que outras pessoas possam abrir, porque ela contém os [dados da sua sessão](#sign-in-to-a-marketplace) por até 90 dias.

As chaves de API não estão na pasta. Se você [salvou uma chave](#remember-a-key), é o cofre de senhas do seu sistema que a guarda, e uma cópia da pasta não a inclui. Digite suas chaves de novo no outro computador.

Para passar para outro computador ou restaurar um backup:

1. Instale o Modelshot no outro computador e inicie-o uma vez, para que a pasta de dados exista. Depois feche-o.
2. Copie seus arquivos para os mesmos lugares dentro dessa pasta. Não substitua um arquivo de que você ainda precisa.
3. Inicie o aplicativo. Os snapshots aparecem na lista.

O mesmo snapshot com dois nomes conta uma vez. Para verificar um arquivo, informe o caminho dele neste comando:

```sh
modelshot verify before.modelshot
```

Uma versão mais antiga do Modelshot pode recusar arquivos de uma mais nova, por isso instale a mesma versão ou uma mais nova.

Mantenha a própria pasta de dados em um disco deste computador. Uma execução com um modelo real precisa bloquear um arquivo ali, e alguns discos de rede não conseguem fazer isso. Uma pasta copiada para um serviço na nuvem envia para lá suas perguntas e respostas.

> Um backup não é criptografado. Quem consegue abri-lo pode ler cada pergunta e resposta que há nele.

### Informações privadas

Descreve quais dados ficam neste computador, quais são enviados a outros e o que seus arquivos podem revelar. O Modelshot não coleta dados de uso.

Algo só sai deste computador nestes casos:

| Quando | O que é enviado e a quem |
| --- | --- |
| Uma execução com um provedor na nuvem | As perguntas, seu prompt do sistema, as configurações e sua chave de API, a esse provedor. O Modelshot também consulta o OpenRouter sobre o custo de uma resposta. |
| Uma execução com um servidor neste computador | As perguntas, seu prompt do sistema e as configurações, a esse servidor. O servidor pode repassá-los, e o Modelshot não consegue ver isso. |
| **Carregar modelos**, ou Enter no campo **Chave de API** | Uma solicitação da lista de modelos, ao provedor ou servidor selecionado. Um provedor na nuvem também recebe sua chave. Nenhuma pergunta é enviada. |
| Um modelo juiz, iniciado em um terminal | A pergunta, a resposta esperada, os critérios e a resposta, ao modelo juiz que você indica |
| **Marketplace** | Uma solicitação da lista, ou do arquivo e das avaliações do benchmark selecionado, a `api.modelshot.dev` ou à lista que você usa no lugar dele. O servidor vê seu endereço de rede. |
| Uma conta no marketplace | Os dados da sua sessão e o que você publica, avalia, escreve ou denuncia quando pressiona o botão de envio, ao mesmo servidor |
| Um link como **Obter chave** | Seu navegador abre a página. |

Nenhuma pergunta vai para um provedor na nuvem antes de você autorizar. Veja [Dados enviados aos provedores](#data-sent-to-providers), [Modelo juiz](#ai-judge) e [Página Marketplace](#marketplace-page). Um relatório salvo não carrega nada da rede quando você o abre.

Os arquivos não são criptografados. Qualquer pessoa que consiga abri-los pode lê-los, também em um backup.

| Arquivo | O que pode revelar |
| --- | --- |
| Snapshot, ou um arquivo que termina em `.pending` | Perguntas, respostas esperadas, respostas, prompt do sistema, configurações e custos informados |
| Benchmark | Perguntas, respostas esperadas e explicações |
| `saved.json` | Nomes dos seus modelos, endereços de servidores e os prompts do sistema dos seus perfis |
| `preferences.json` e o índice | Nomes de arquivos, horas, pontuações, nomes de modelos e o endereço do servidor |
| Arquivo da sessão em `marketplace` | Seu nome no GitHub. Quem tem o arquivo pode usar sua conta do marketplace até você sair da conta, por até 90 dias. |
| Folha de respostas | As perguntas e as respostas que você digitou |
| Arquivo que termina em `.private.json` | As respostas esperadas de uma folha de respostas |
| Relatório completo | Quase tudo o que há no snapshot |

Um relatório com **Só dados agregados** deixa de fora perguntas, respostas, nomes e configurações. Totais pequenos ainda podem revelar algo, por isso leia-o antes de compartilhá-lo. Veja [Exportar um relatório](#export-a-report).

Uma [chave de API](#api-key) nunca é gravada em um arquivo do Modelshot. Ela fica na memória até você fechar o aplicativo. Se você marcar a caixa para [salvar a chave](#remember-a-key), o cofre de senhas do seu sistema a guarda. Isso protege a chave se alguém copiar seu disco, mas não de outro programa executado com a sua conta. Veja [Salvar uma chave](#remember-a-key).

O Modelshot também procura nos seus textos e arquivos as chaves que conhece:

- Se uma resposta repetir sua chave, a resposta é descartada.
- Uma execução cujas perguntas ou cujo prompt do sistema contenham a chave não começa.
- Um benchmark, um modelo salvo, um perfil de configurações ou padrões salvos que contenham a chave são recusados.
- Um relatório que contém uma chave não é salvo, tanto se você digitou a chave quanto se o Modelshot a guarda ou se uma [variável de ambiente](#api-key) a contém.
- Um snapshot que contém a chave de uma variável de ambiente não é aberto. Uma chave que você digitou ou que o Modelshot guarda não é procurada ali.

Isso só encontra uma chave completa de pelo menos 8 caracteres, e não uma parte dela nem uma forma alterada. Uma chave salva não é encontrada enquanto o cofre de senhas está bloqueado. Por isso, nunca digite uma chave em uma pergunta, em um identificador de modelo, em um prompt do sistema ou em um comando. Se outras pessoas podem ter visto uma chave, revogue-a no site do provedor.

Antes de remover o Modelshot de um computador, desmarque **Salvar esta chave com segurança no …** em cada provedor. Caso contrário, o cofre de senhas manteria as [chaves salvas](#remember-a-key).

Uma soma de verificação em um snapshot mostra que o arquivo não foi alterado por acidente. Ela não prova quem o escreveu.

Se você encontrar um problema de segurança, não o descreva na lista pública de problemas. Informe-o pela [página de segurança](https://github.com/occarjlg6/modelshot/security).

### Preferências danificadas

Não é possível ler o arquivo de preferências, e o Modelshot está usando padrões offline. Os snapshots não são afetados, e o arquivo danificado é mantido.

Esta mensagem fica então acima de todas as páginas: **Não foi possível ler preferences.json. O Modelshot iniciou com as configurações padrão offline.** A causa mais comum é uma alteração manual, um valor fora dos limites, um disco danificado ou um arquivo de uma versão mais nova.

Você pode trabalhar normalmente. O formulário de um novo snapshot começa com uma simulação, por isso nada é enviado por engano. Até você resolver o problema, o formulário não mostra **Salvar como padrão**, e os comandos que usam os padrões, como `modelshot snapshot`, são encerrados com **cannot read preferences.json safely.**

Para resolver:

1. Pare uma execução ou um agendamento, se houver algum ativo. Até lá, o botão fica indisponível.
2. Selecione **Manter arquivo antigo e restaurar padrões** na mensagem.
3. Leia o aviso que aparece. Depois de **Configurações padrão offline restauradas. As anteriores foram salvas em** vem o local do arquivo antigo.
4. Preencha de novo o formulário de um [novo snapshot](#new-snapshot) e selecione **Salvar como padrão**. O botão está em **Configurações avançadas**.

O arquivo antigo vai para uma pasta cujo nome começa com `preferences-before-reset`, dentro da [pasta de dados](#data-folder). Você pode abri-lo com um editor de texto para consultar seus valores anteriores. O formulário também volta ao estado original, por isso termine um snapshot em preparação antes de selecionar o botão.

Os padrões offline são:

| Configuração | Valor |
| --- | --- |
| Provedor e modelo | Simulação, todas corretas |
| Tamanho do benchmark | Rápido |
| Tentativas por pergunta | 1 |
| Limite de tokens de saída | 512 |
| Perguntas extras e endereço do servidor | Nenhum |

Dois outros arquivos podem ficar danificados da mesma forma:

- Com `saved.json`, o formulário mostra **Não é possível ler os modelos e perfis salvos.** Selecione **Detalhes** e depois **Manter arquivo antigo e recomeçar**. O arquivo antigo vai para uma pasta cujo nome começa com `saved-before-reset`, e suas listas de modelos e perfis salvos ficam vazias de novo. Você pode digitar um identificador de modelo sem elas.
- Com `interface.json`, as opções de **Configurações** voltam aos padrões sem uma mensagem. Defina-as de novo. O arquivo antigo é mantido com um nome que começa com `interface-damaged`.

No terminal, `modelshot config --reset` faz o mesmo com as preferências, e `modelshot saved reset`, com os modelos e perfis salvos. Se o aplicativo estiver aberto, reinicie-o depois.

## Linha de comando

### Noções básicas da linha de comando

A ferramenta de linha de comando oferece as funções do aplicativo em um terminal. Ela usa os mesmos arquivos e funciona em sistemas sem ambiente gráfico.

O comando está incluído no pacote do aplicativo. Nessa pasta, digite `./modelshot` no Linux e no macOS ou `.\modelshot.exe` no PowerShell em vez de `modelshot`. A partir do código-fonte, execute `cargo fetch --locked` e depois `cargo install --path crates/modelshot-cli --frozen`.

Para começar, digite estes comandos. Eles não precisam de chave e não enviam nada:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Comando | O que faz |
| --- | --- |
| `init`, `config`, `paths` | [Preparam a pasta de dados e seus padrões](#setup-commands) |
| `demo` | Salva um par de snapshots simulados e os compara |
| `manual` | Mostra este manual |
| `snapshot`, `recheck`, `watch` | [Comandos para criar e repetir snapshots](#capture-and-repeat-commands) |
| `prepare`, `import` | [Comandos de importação de respostas](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Comandos de leitura](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandos de notas e revisão](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Comandos de exportação e histórico](#export-and-history-commands) |
| `benchmark` | [Comandos de benchmarks](#benchmark-commands) |
| `marketplace` | [Comandos do marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandos de chaves e modelos](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandos de planejamento de estudos](#study-design-commands) |

`modelshot help` e `modelshot --help` listam todos os comandos em grupos, além das variáveis e dos códigos de saída abaixo. `modelshot snapshot --help` explica as opções de um comando, e `modelshot --version` mostra a versão e a licença.

Palavras em letras maiúsculas representam valores. Escreva os decimais como `0.7` ou `0,7`, e os números inteiros como `1000` ou `1,000`. Um `\` no fim de uma linha significa que o comando continua na linha seguinte. No PowerShell, omita-o e escreva o comando inteiro em uma linha.

**O aplicativo e o terminal**

Tudo o que você pode fazer na janela também pode fazer aqui. A maioria das seções deste manual tem uma linha que começa com “No terminal” e indica o comando. Snapshots, benchmarks, padrões, modelos salvos, perfis de configurações, chaves salvas e a referência fixada são compartilhados, por isso uma mudança em um lugar aparece no outro. Uma janela já aberta só recebe os padrões e as chaves salvas na próxima vez que você a abrir.

**Autorização e chaves**

- Uma execução começa assim que você pressiona Enter. Nenhum comando pergunta “tem certeza?”, por isso todos eles funcionam em um script.
- Um provedor na nuvem só é usado com `--allow-remote`. Um servidor neste computador não precisa dessa opção.
- Não digite uma chave em um comando, porque os terminais guardam uma lista do que você digitou. Se você fizer isso, o comando é recusado ou não encontra nada, e ele não repete a chave. Nesse caso, crie outra no provedor. Só um nome para `--out` não é verificado. Uma chave vem de uma variável de ambiente ou das que você [salvou](#key-and-model-commands).

**Arquivos**

- Um resultado nunca substitui um arquivo. Para um nome que já está em uso, aparece **already exists. Choose a new filename to preserve the original**.
- A pasta para um resultado precisa existir. Só `demo` cria a própria pasta.
- Um nome com a extensão de outro tipo de arquivo é recusado, como `answers.csv` para um snapshot ou `quiz.modelshot` para uma folha. A extensão `.json` funciona com todos eles, exceto com uma cópia de `benchmark export` e com o PDF de `manual`. Um nome sem extensão fica como está ou recebe a habitual onde este capítulo indicar isso.
- `export` e `benchmark export` também aceitam uma pasta e definem o nome. Qualquer outro comando que salva um snapshot, uma folha ou um benchmark informa que o local **is a folder** (é uma pasta) e mostra um nome completo.
- Sem `--out`, um novo snapshot vai para a sua pasta `snapshots`. Se não for possível gravar o arquivo quando a execução terminar, por exemplo porque outro ocupou o nome dele, as respostas ficam em um arquivo ao lado que termina em `.pending`, e a mensagem indica o comando que as salva. Se esse arquivo também não existir mais, o snapshot vai para a sua pasta `snapshots`, e a mensagem informa o local.

**Resultados e códigos de saída**

Os resultados vão para a saída padrão, o texto que um script pode salvar em um arquivo com `>`. O motivo de uma falha e o andamento de uma execução real vão para a saída de erro padrão, que permanece na tela.

| Código de saída | O que significa |
| --- | --- |
| 0 | O comando foi concluído. Isso inclui uma execução em que faltam algumas respostas, desde que uma tenha chegado completa. |
| 1 | O comando falhou, ou uma verificação que você pediu não passou. O motivo começa com `modelshot:`. |
| 2 | O comando não foi entendido, por exemplo por causa de uma opção errada. O motivo começa com `error:` ou, se você pode ter digitado uma chave, com `modelshot:`. |
| 130 | Você parou uma execução com Ctrl+C, ou o programa que lia a saída foi fechado. |

Um código 1 nem sempre significa que nada foi salvo. Se nenhuma resposta de um modelo real chegou completa ou se um modelo juiz não deu uma avaliação utilizável, o resultado é salvo antes, e o arquivo dele é informado.

**Parar uma execução**

Ctrl+C encerra uma execução depois da solicitação em andamento e salva as respostas que chegaram. Pressione uma segunda vez para sair imediatamente. A última linha informa então o que resta:

- **The answers so far are kept.** O comando que vem depois, `modelshot recover` com um arquivo, as salva.
- **No answer had arrived.** Você pode excluir o arquivo indicado. A última solicitação ainda pode ter gerado custos.
- **Nothing was saved.** Um modelo juiz foi consultado, e essa solicitação ainda pode ter gerado custos.
- **The snapshot is saved in** e um arquivo. A execução já tinha terminado.

Se você passar a saída a outro programa, como `head`, e esse programa se fechar, a execução termina como depois do primeiro Ctrl+C. No Windows, uma execução só percebe isso antes da primeira solicitação.

No Windows, fechar a janela do terminal encerra a execução na hora. Depois, `modelshot recover` salva as respostas que tinham chegado.

Para que um `watch` longo continue depois que você fecha o terminal, inicie-o com `nohup` no Linux e no macOS. No Linux, o comando `kill` com o número do processo então o encerra e salva. No macOS, ele termina imediatamente, e `modelshot recover` salva as respostas.

**Variáveis para as pastas**

| Variável | O que muda |
| --- | --- |
| `MODELSHOT_HOME` | A [pasta de dados](#data-folder). Precisa de um caminho completo. Sem ela, é usada a pasta habitual do seu sistema. |
| `MODELSHOT_MARKETPLACE` | O local do [marketplace](#marketplace-page), um endereço `https` ou uma pasta. Sem ela, o Modelshot usa o próprio, em `https://api.modelshot.dev/v1/`. |

O aplicativo também lê as duas variáveis. Defina-as antes de iniciá-lo. Por exemplo, no Linux e no macOS, este comando cria uma segunda pasta de dados, separada da sua:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Indicar um snapshot

Os comandos que leem um snapshot aceitam um arquivo, os primeiros caracteres do ID, o snapshot mais novo ou a referência fixada.

| O que você digita | Qual snapshot |
| --- | --- |
| `before.modelshot` | Esse arquivo, onde quer que esteja |
| `63152ef1` | O da sua pasta `snapshots` cujo ID começa assim. Quatro caracteres bastam se nenhum outro ID começa com eles. |
| `latest` | O mais novo da sua pasta `snapshots` |
| `baseline` | O que você [fixou](#baseline) |

`modelshot history` mostra o ID de cada snapshot. Escreva `./` antes de um arquivo cujo nome começa com um hífen. Um arquivo com um desses nomes na pasta em que o seu terminal está tem prioridade sobre um snapshot salvo. Neste capítulo e na ajuda, `SNAPSHOT` representa qualquer um desses nomes.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` fixa um snapshot da sua pasta `snapshots`, como faz no aplicativo o marcador ao lado de cada snapshot. Copie antes para lá um arquivo de outro lugar. Sem um nome, o comando mostra o snapshot fixado, e `--clear` o desafixa.

### Comandos de configuração inicial

Criam a pasta de dados, mudam os padrões dos novos snapshots e mostram este manual. Estes comandos funcionam offline.

`init` cria a [pasta de dados](#data-folder) e mostra onde ela está. Qualquer outro comando também a cria quando precisa dela. `paths` só mostra onde estão seus arquivos. Para um script, `modelshot paths --only snapshots` mostra um caminho e nada mais. Os outros nomes são `data`, `preferences`, `index`, `benchmarks`, `saved` e `exports`.

`config` mostra seus padrões. Com uma opção, muda-os, também para o aplicativo:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opção de `config` | Valor inicial | O que faz |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provedor](#provider). Informe também `--model` quando ele mudar. |
| `--model NAME` | `perfect` | [Identificador do modelo](#model-identifier) |
| `--saved-model NAME` | Nenhum | Um modelo que você [salvou](#saved-models), em vez das duas opções acima. O apelido dele só funciona aqui, e não depois de `--model`. |
| `--endpoint URL` | `usual` | [Endereço do servidor](#server-address) do Ollama ou de outro servidor neste computador. `usual` volta ao habitual. |
| `--preset NAME` | `quick` | [Tamanho do benchmark](#benchmark-size): `quick`, `standard` ou `thorough` |
| `--repeats N` | 1 | [Tentativas por pergunta](#attempts-per-task), de 1 a 10 |
| `--max-output-tokens N` | 512 | [Limite de tokens de saída](#output-token-cap), de 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Se novos snapshots têm estas [perguntas extras](#extra-tasks). Escreva `true` ou `false` depois da opção. |
| `--reset` | Desativada | Guarda o arquivo antigo à parte e restaura os padrões offline. Use-a sozinha. |

`mock` é o nome da [simulação](#simulated-responses).

| Opção de `demo` | Padrão | O que faz |
| --- | --- | --- |
| `--out FOLDER` | Nova pasta dentro de `modelshot-runs` | A pasta para o par, que ainda não pode existir. O par não é adicionado aos seus snapshots salvos. O local habitual fica dentro da pasta em que o seu terminal está. |
| `--seed N` | 42 | Quais perguntas usar |
| `--legacy` | Desativada | Cria o exemplo de três perguntas da primeira versão |

`manual` sozinho lista as seções deste manual. `modelshot manual seed` mostra uma seção, e outras palavras são usadas em uma pesquisa.

| Opção de `manual` | O que faz |
| --- | --- |
| `--search` | Lista as seções com estas palavras, mesmo que uma as tenha como nome |
| `--all` | Mostra o manual inteiro |
| `--out FILE` | Salva o manual inteiro como um arquivo PDF. O nome precisa terminar em `.pdf`. |

### Comandos para criar e repetir snapshots

Executam um benchmark, repetem um snapshot salvo uma vez ou o repetem em um intervalo.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Estas são simulações. Antes de uma execução real, acrescente `--dry-run`. Essa opção mostra a quem a execução enviaria as perguntas, as configurações, o maior número de solicitações e se há uma chave. Ela não envia nada. Com o nome do seu modelo:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Com um provedor na nuvem, `--allow-remote` em vez de `--dry-run` envia as perguntas e pode gerar custos.

**Perguntas de um snapshot**

Seus padrões são os valores que `modelshot config` mostra. Uma pergunta repetida volta igual em cada novo teste, e uma nova é substituída por outra do mesmo tipo.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--preset NAME` | O seu | [Tamanho](#benchmark-size): `quick`, `standard` ou `thorough` |
| `--seed N` | Do relógio | [Seed](#seed), um número inteiro que seleciona as perguntas |
| `--repeats N` | O seu | [Tentativas](#attempts-per-task) para cada pergunta, de 1 a 10 |
| `--difficulty N` | Mista | [Nível](#difficulty) 1, 2 ou 3 para todas as perguntas |
| `--code` | O seu | Acrescenta dois [programas em Rust](#extra-tasks) para escrever, um nas repetidas e um nas novas. `--no-code` os deixa de fora quando seus padrões os acrescentam. |
| `--writing` | O seu | Acrescenta duas [respostas em texto livre](#extra-tasks), às quais uma pessoa ou um modelo juiz precisa dar nota. O contrário é `--no-writing`. |
| `--repository` | O seu | Acrescenta duas [perguntas sobre um repositório](#extra-tasks). O contrário é `--no-repository`. |
| `--pack NAME` | Nenhum | Usa um [benchmark](#benchmark-commands) da sua biblioteca, um arquivo ou `example` em vez das perguntas incluídas no aplicativo. Das opções acima, só `--seed` e `--repeats` combinam com esta. `--benchmark` é a mesma opção. |

**Modelo, para os três comandos**

`recheck` e `watch` usam os valores do snapshot indicado em vez dos seus padrões. Se você mudar o provedor, informe também `--model`. As configurações e os limites passam para o novo provedor. O prompt do sistema, o valor de `--stop-at` e uma configuração que o novo provedor não conhece não são levados, e o programa os informa.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--provider NAME` | O seu | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` ou `gemini` |
| `--model NAME` | O seu | [Identificador do modelo](#model-identifier). Uma simulação é `mock:perfect`, `mock:regressed` ou `mock:flaky`. |
| `--saved-model NAME` | Nenhum | Um modelo que você [salvou](#saved-models), em vez das duas opções acima. O apelido dele só funciona aqui, e não depois de `--model`. |
| `--endpoint URL` | O seu | [Endereço do servidor](#server-address) para `ollama` e `compatible`. Um novo teste pede que você repita um endereço que não seja nem o habitual nem o seu padrão. |
| `--saved-profile NAME` | Nenhum | Usa as configurações de um [perfil](#settings-profiles). Uma opção digitada tem prioridade sobre ele. |
| `--default-settings` | Desativada | Usa as configurações habituais em vez das do snapshot ou dos seus padrões. O prompt do sistema e o valor de `--stop-at` são mantidos. |
| `--system TEXT` | Nenhum | [Prompt do sistema](#system-prompt). Um texto vazio não envia nenhum. |
| `--system-file FILE` | Nenhum | O mesmo a partir de um arquivo de texto, até 16 KiB |
| `--temperature N` | Não enviada | [Temperatura](#temperature), de 0 a 2, ou de 0 a 1 para `anthropic` |
| `--top-p N` | Não enviado | [Top p](#top-p), de 0 a 1 |
| `--reasoning-effort WORD` | Não enviado | [Esforço de raciocínio](#reasoning-effort): `minimal`, `low`, `medium`, `high` ou `xhigh`. Só para `openai`, `openrouter` e `compatible`. |
| `--max-output-tokens N` | O seu | [Limite de tokens de saída](#output-token-cap), de 1 a 32768 |
| `--timeout-seconds N` | 90 | [Tempo limite](#timeout) de cada solicitação, de 1 a 900 segundos |
| `--retries N` | 0 | [Reenvios](#retries) depois de uma solicitação que falhou, de 0 a 3 |
| `--max-requests N` | Sem limite | [Máx. de solicitações](#max-requests) para cada snapshot, incluídos os reenvios |
| `--stop-at USD` | Nenhum | [Parar após gasto informado (USD)](#stop-after-reported-usd), só para `openrouter`. Com `watch`, conta todas as execuções juntas. |
| `--budget USD` | Nenhum | Sempre recusada, porque nenhum provedor garante um limite fixo. Nada é enviado. |
| `--allow-remote` | Desativada | Autoriza um provedor na nuvem |
| `--key-from WHERE` | `auto` | [Qual chave usar](#key-and-model-commands): `auto`, `env`, `saved`, `ask` ou `stdin`. Só para um provedor na nuvem. |

Uma simulação não aceita nenhuma das opções de `--endpoint` a `--stop-at`, exceto `--default-settings`.

**Só para recheck e watch**

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--keep-system-prompt` | Desativada | Envia o prompt do sistema do snapshot também a outro provedor |
| `--unset NAME` | Nenhum | Dispensa uma configuração do snapshot: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` ou `stop-at`. Repita a opção para várias. Ela também tem prioridade sobre um perfil e não pode ser usada com a opção que define a mesma configuração. |
| `--fresh-seed N` | Do relógio | Seed das perguntas novas, para `recheck`. Se ela repetir perguntas anteriores, outra é usada e mostrada. |
| `--every TIME` | Obrigatório | [Intervalo](#interval) de `watch`, um número inteiro com `s`, `m`, `h`, `d` ou `w`, como `30m`. De `1s` a `365d`. |
| `--runs N` | Sem limite | [Número de execuções](#number-of-runs) de `watch`. Obrigatório para um provedor na nuvem. |
| `--start-now` | Desativada | Começa a primeira execução de `watch` imediatamente, e não depois do primeiro intervalo |

**Executar e salvar**

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--dry-run` | Desativada | Mostra o plano e termina |
| `--show-questions` | Desativada | Com `--dry-run`, mostra o prompt do sistema e cada pergunta como o modelo os receberia. Com `watch`, são as perguntas repetidas, porque as novas só são selecionadas quando cada execução começa. |
| `--execute-code` | Desativada | [Executa os programas em Rust enviados](#code-execution) em um contêiner isolado |
| `--out FILE` | Pasta `snapshots` | Onde salvar. Não vale para `watch`, que sempre usa essa pasta. |

`recheck` também mostra uma comparação depois de salvar, a não ser que só um dos dois seja uma simulação. `watch` mostra uma linha de comparação depois de cada execução.

`watch` funciona enquanto o terminal dele está aberto. Ele pula uma execução que começaria enquanto a anterior ainda está em andamento. Ele termina depois da última execução, quando o valor de `--stop-at` é atingido ou quando uma execução falha ou é encerrada antes do fim.

### Comandos de importação de respostas

Criam uma folha de respostas para um modelo que o Modelshot não pode acessar e importam a folha preenchida para receber notas.

1. Grave a folha. Um segundo arquivo, `sheet.json.private.json`, contém as respostas esperadas. Mantenha os dois juntos e não mostre o segundo ao modelo.
2. Faça cada pergunta de `prompt` em uma nova conversa e coloque a resposta no campo `answer` dela, entre aspas. Dentro das aspas, escreva uma quebra de linha como `\n`, aspas como `\"` e uma barra invertida como `\\`. Deixe `null` onde você não tiver uma resposta.
3. Importe a folha.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` aceita as opções de perguntas de [snapshot](#capture-and-repeat-commands), como `--preset`, `--writing` e `--pack`, e estas:

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--out FILE` | Obrigatório | Nome da nova folha |
| `--baseline SNAPSHOT` | Nenhum | Repete as perguntas de um snapshot e acrescenta novas |

Com `--baseline`, a opção `--seed` seleciona só as perguntas novas. As outras opções de perguntas são recusadas.

| Opção de `import` | Padrão | O que faz |
| --- | --- | --- |
| `--model NAME` | Obrigatório | O nome a registrar para o modelo. `--saved-model NAME` usa o de um modelo salvo. |
| `--subject NAME` | `unknown` | A origem das respostas: `consumer` para um aplicativo de chat, `local` para um modelo no seu computador, `agent` para um programa que trabalha em várias etapas, `api` para uma conexão direta ou `unknown`. É uma anotação e não muda as notas. |
| `--execute-code` | Desativada | [Executa os programas em Rust enviados](#code-execution) |
| `--out FILE` | Pasta `snapshots` | Onde salvar o snapshot |

Uma entrada da folha tem este formato, aqui encurtado. Mude só a última linha:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Uma resposta pode ter no máximo 32 KiB. Uma resposta deixada como `null` recebe o status **Ausente** e não conta como errada. Não mude a ordem das entradas. Uma folha criada com `--baseline` é importada como um novo teste, por isso você pode compará-la com esse snapshot, a não ser que ele seja uma simulação. O aplicativo faz o mesmo em [Importação de respostas](#manual-import).

Nenhum dos dois comandos envia nada. O que você digita na página de um modelo vai para o provedor dele.

### Comandos de leitura

Mostram um snapshot, verificam a integridade dele e comparam dois snapshots. Estes comandos não enviam solicitações nem modificam arquivos.

- `inspect` mostra as configurações, as pontuações e cada pergunta com a resposta e a nota.
- `compare` mostra o que mudou entre dois snapshots e o resultado do teste exato. O mais antigo vem primeiro. O comando mostra as respostas que mudaram, e `--details` mostra o resto.
- `find` procura palavras nas perguntas e respostas.
- `verify` verifica a soma de verificação, as perguntas e as pontuações automáticas.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Opção de `inspect` e `compare` | O que faz |
| --- | --- |
| `--list` | Mostra uma linha para cada resposta, como o [mapa de respostas](#answer-map) |
| `--task ID` | Mostra uma pergunta pelo ID dela na lista, como `replay-001`, ou pelo ID ou número dela no seu próprio benchmark. Um ID tem prioridade sobre um número. `--attempt N` mostra uma tentativa dela. `--question` é a mesma opção. |
| `--only KIND` | Mostra um tipo de resposta: `below` para abaixo da nota máxima, `ungraded` para sem nota, `waiting` para as que aguardam uma pessoa, `all` ou, em uma comparação, `changed` |
| `--failures` | Deixa de fora as respostas com nota máxima. Em uma comparação, mostra as respostas repetidas abaixo da nota máxima e as que perderam a nota. |
| `--search WORDS` | Mostra as perguntas com estas palavras no ID, na categoria, na habilidade ou no título. A categoria e a habilidade também funcionam juntas, como `programming/rust-iterators`. |
| `--text` | Mostra a pergunta, a resposta esperada e a resposta como foram escritas, com as quebras de linha |
| `--field PART` | Com `--task`, mostra um texto e nada mais, para um arquivo ou outro programa: `question`, `expected`, `answer` ou, em uma comparação, `before` |
| `--skills` | Mostra a pontuação de cada habilidade em vez das respostas |
| `--method NAME` | Considera só notas `deterministic`, `ai` ou `human` |

`deterministic` significa as regras automáticas, `ai`, um modelo juiz, e `human`, uma pessoa. Veja [Regras da nota](#grading). Uma resposta que não tem uma nota desse tipo conta então como sem nota.

Se as perguntas do seu próprio benchmark mudam, cada uma tem uma variante nas repetidas e uma nas novas. O número dela indica então as duas, por isso o programa pede que você indique uma, como `replay-001` ou `fresh-001`.

| Opção de `compare` | Padrão | O que faz |
| --- | --- | --- |
| `--details` | Desativada | Mostra tudo: as pontuações e os [testes](#changes-by-task-group) de cada categoria, como foi cada execução, as configurações diferentes e as respostas que permaneceram iguais |
| `--diff` | Desativada | Mostra linha por linha em que as duas respostas a uma pergunta são diferentes |
| `--fresh` | Desativada | Mostra também as respostas novas do snapshot mais novo. Elas não têm uma resposta anterior. |
| `--threshold N` | 0.05 | A menor mudança que seria relevante para você, de 0 a 1. O valor 0.05 são 5 pontos percentuais. |
| `--fail-on-regression` | Desativada | Termina com o código de saída 1 se alguma pergunta repetida teve pontuação menor, se nenhuma pode ser comparada ou se os dois snapshots contêm as mesmas respostas |

`--fail-on-regression` serve para scripts. A opção reage a uma só resposta perdida, o que o puro acaso já pode causar. Isso não prova que o modelo mudou. Veja [Como interpretar as diferenças de pontuação](#interpreting-score-changes). Sem essa opção, um resultado ruim ainda termina com 0.

`find` mostra as respostas que contêm todas as palavras, em maiúsculas ou minúsculas e com ou sem acentos. Também procura na pergunta e no nome dela, e uma parte de uma palavra mais longa basta. Com `--baseline SNAPSHOT`, procura também nas respostas de um snapshot anterior, e `--limit N` muda quantas são mostradas, normalmente 50.

`verify` aceita um ou mais snapshots. Para cada um, mostra uma linha com **Verified** ou informa o que está errado. O comando não pode saber quem escreveu o arquivo.

`inspect` e `compare` também leem os exemplos da primeira versão, os arquivos de `modelshot demo --legacy`. Com eles, omita todas as opções, exceto `--failures` e `--fail-on-regression` de `compare`.

Se aparecer **incompatible runs**, veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

### Comandos de notas e revisão

Dão nota a respostas ou repetem uma avaliação. O resultado é salvo como um novo snapshot, e o original não é modificado.

- `regrade` aplica de novo as regras automáticas às respostas salvas. Salva um arquivo novo se uma nota mudou ou sempre com `--out`. Veja [Recalcular notas offline](#regrade-offline).
- `review` acrescenta uma nota dada por uma pessoa. Veja [Revisar uma resposta](#review-an-answer).
- `judge` envia uma resposta em texto livre a um segundo modelo para receber uma nota. Veja [Modelo juiz](#ai-judge).

`review` funciona em três etapas. O comando lista as respostas que aguardam uma pessoa, mostra uma delas com os critérios e salva suas decisões:

```sh
modelshot snapshot --model mock:perfect --preset quick \
    --writing --seed 42
modelshot review latest
modelshot review latest --task replay-007
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Uma decisão é `pass` ou `fail`, dois-pontos e o motivo, que pode ter até 2.048 bytes, cerca de 2.000 letras. Uma resposta em texto livre precisa de uma decisão para cada critério, na mesma ordem. Qualquer outra resposta precisa de uma só decisão, que tem prioridade sobre a nota automática. A resposta precisa estar completa.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--task ID` | Obrigatório para `judge` | A pergunta a ler ou avaliar, para `review` e `judge`. Aceita os mesmos nomes que `inspect`. |
| `--attempt N` | 1 | Qual tentativa, para `review` e `judge` |
| `--reviewer NAME` | Obrigatório para uma nota | Quem dá a nota, para `review`. O nome é salvo no snapshot. |
| `--mark MARK` | Nenhuma | Uma decisão, para `review`. Repita a opção para cada critério. |
| `--verdict FILE` | Nenhum | As decisões em um arquivo, até 64 KiB, ou `-` para a entrada padrão |
| `--offline` | Sempre ativada | Para `regrade`. Não tem efeito, porque `regrade` nunca envia nada. |
| `--out FILE` | Pasta `snapshots` | Onde salvar o novo snapshot |

Um arquivo para `--verdict` tem este formato:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` só aceita uma resposta em texto livre completa. Também aceita as [opções de modelo](#capture-and-repeat-commands), de `--provider` a `--key-from`. Indique o modelo juiz com `--provider` e `--model` ou com `--saved-model`. Uma simulação não pode ser um modelo juiz. Um provedor na nuvem precisa de `--allow-remote` e da chave dele. Com `--dry-run`, o comando mostra o que seria enviado e o que ainda falta, e não envia nada.

> Um modelo juiz recebe a pergunta, as regras da nota, a resposta esperada e a resposta. Cada solicitação a um provedor na nuvem pode gerar custos.

Se a resposta do modelo juiz não for uma avaliação utilizável, o novo snapshot guarda essa resposta e a nota anterior, e o comando termina com o código de saída 1.

### Comandos de exportação e histórico

Exportam relatórios, criam uma imagem para uma postagem, listam os snapshots salvos e recuperam as respostas de uma execução interrompida.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Opção de `export` | Padrão | O que faz |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nenhum | Acrescenta uma comparação com este snapshot anterior |
| `--format NAME` | Do nome do arquivo, ou `html` | `html` para ler em um navegador, `json` para outros programas |
| `--redact` | Desativada | Deixa de fora perguntas, respostas, nomes e configurações |
| `--with-history` | Desativada | Acrescenta as pontuações de snapshots anteriores comparáveis da sua lista. Não pode ser usada com `--redact` nem com `--method`. |
| `--method NAME` | A nota válida mais nova | Usa só notas `deterministic`, `ai` ou `human`. Com `ai` e `human`, o relatório deixa de fora as respostas que não têm uma nota desse tipo. Uma comparação ainda inclui as respostas que só têm essa nota em uma das duas execuções. |
| `--out FILE` | Veja abaixo | O novo relatório ou uma pasta para ele. Um nome sem `.html` nem `.json` recebe a extensão. |

Sem `--out`, o relatório de um snapshot que você indicou pelo arquivo fica ao lado dele. Qualquer outro vai para a pasta `exports` da sua pasta de dados.

> Um relatório completo contém todas as perguntas e respostas. Leia [Informações privadas](#private-information) antes de compartilhar um.

`--with-history` precisa de pelo menos duas execuções completas do mesmo modelo com as mesmas perguntas na sua pasta `snapshots`, incluindo esta. Caso contrário, o relatório é salvo sem o gráfico do histórico, e uma mensagem informa isso.

`share` cria [uma imagem de um resultado](#share-an-image) para uma postagem. Ela não contém nenhuma pergunta e nenhuma resposta.

| Opção de `share` | Padrão | O que faz |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nenhum | Mostra a variação em relação a este snapshot anterior |
| `--copy` | Desativada | Copia a imagem, pronta para colar |
| `--text` | Desativada | Mostra o mesmo resultado em palavras |
| `--dark` | Desativada | Desenha a imagem em uma página escura |
| `--benchmark-name WHEN` | `show` para o exemplo e para benchmarks do marketplace; nos demais casos, `hide` | `show` inclui na imagem o nome de um benchmark de arquivo, `hide` o deixa de fora |
| `--out FILE` | Veja abaixo | O novo arquivo PNG ou uma pasta para ele |

Sem `--out`, `--copy` e `--text`, a imagem é salva no mesmo lugar que um relatório. No Linux, uma imagem copiada permanece disponível até você copiar outra coisa, mesmo depois que o comando terminou. Sem um ambiente gráfico não há área de transferência, e uma mensagem informa isso. Nesse caso, salve a imagem em um arquivo.

| Opção de `history` | Padrão | O que faz |
| --- | --- | --- |
| `--search WORDS` | Todos | Lista os snapshots cujo modelo, provedor, benchmark, tipo e data contêm todas estas palavras |
| `--model NAME` | Todos os modelos | Lista um só modelo. Escreva o nome exato. |
| `--since TIME` | Todos | Lista o que foi salvo desde então: uma idade como `7d` ou uma data como `2026-12-01` |
| `--last N` | Todos | Lista só os mais novos, nesta quantidade |
| `--json` | Desativada | Mostra a lista para outros programas, com o ID e o caminho completos de cada snapshot |
| `--threshold N` | 0.05 | Quanto a pontuação das repetidas precisa variar para ser considerada uma mudança, de 0 a 1 |
| `--rebuild` | Desativada | [Reconstrói o índice](#rebuild-index) antes |

A lista mostra os snapshots da sua pasta `snapshots`, do mais antigo ao mais novo. Cada um tem uma linha com o início do ID, a hora, as pontuações e o modelo. `inspect` e `--json` mostram o caminho de um arquivo. Um snapshot que você salvou em outro lugar com `--out` não aparece ali. Arquivos que não podem ser lidos, cópias e execuções interrompidas têm linhas próprias.

`trend` acompanha as execuções do mesmo modelo, com as mesmas configurações e perguntas, e mostra como a pontuação variou de uma para a seguinte. Sem um nome, usa a execução completa mais nova. O comando tem as opções `--threshold` e `--json`. Ele não explica por que uma pontuação variou. A partir de três execuções, aparecem três números em pontos percentuais abaixo da lista:

- **change per run** é quanto a pontuação varia em média de uma execução para a seguinte, se todas as execuções forem vistas como uma linha reta.
- **largest step** é a maior variação entre duas execuções seguidas.
- **largest fall from an earlier high** é o máximo que uma pontuação ficou abaixo da melhor antes dela.

As últimas palavras comparam esses números com `--threshold`, nesta ordem. **abrupt change** (mudança brusca) significa que a maior variação entre duas execuções atinge o limiar. **gradual change** (mudança gradual) significa que nenhuma variação sozinha o atinge, mas que a variação por execução, somada da primeira à última, sim. **fall from an earlier high** (queda em relação ao máximo anterior) significa que só a maior queda o atinge. Nos demais casos, aparece **below threshold** (abaixo do limiar).

`recover` salva as respostas de uma execução interrompida. Se o programa ou o computador parar durante uma execução com um modelo real, um arquivo que termina em `.pending` fica na pasta `snapshots` ou ao lado do arquivo que você indicou com `--out`. `modelshot recover` lista os da sua pasta. Com o nome de um arquivo, ou com o nome que você deu a `--out`, cria um snapshot com ele:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Nada é enviado de novo. O novo snapshot é parcial. A primeira pergunta sem resposta tem o status **Interrompida**, e as restantes, **Cancelada**. Um arquivo `.pending` da sua pasta `snapshots` vai para a pasta `recovered`. Com `--keep` ou `--out`, ele fica onde está, e `modelshot recover` continua a listá-lo. Um que está ao lado de um arquivo de `--out` fica ali. Exclua-o depois de salvar as respostas dele, porque nenhuma execução pode usar esse nome antes disso. `--out FILE` define onde salvar o snapshot. A solicitação que estava aberta no fim ainda pode ser cobrada. Um arquivo danificado aparece na lista com o motivo e sem um comando. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

### Comandos de benchmarks

Criam benchmarks em um editor de texto, testam respostas e gerenciam os benchmarks da sua biblioteca. Estes comandos não enviam solicitações.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` grava uma folha, um arquivo `.json` com as suas perguntas. Abra-a em qualquer editor de texto, mude-a e salve-a. `check` lista tudo o que falta. `try` informa se uma resposta contaria como certa e por quê. `save` transforma a folha em um benchmark pronto na sua biblioteca.

| Comando | O que faz |
| --- | --- |
| `list` | Mostra os tamanhos incluídos no aplicativo, o exemplo público e a [sua biblioteca](#your-library) |
| `show NAME` | Descreve um benchmark. `--questions` mostra todas as perguntas dele. |
| `new` | Começa um benchmark, vazio, a partir do exemplo ou de uma planilha |
| `edit NAME` | Cria uma nova versão de um benchmark. A anterior é mantida. |
| `check FILE` | Lista tudo o que falta ou está errado em uma folha, um benchmark ou uma tabela |
| `try FILE` | Testa uma resposta em uma pergunta |
| `save SHEET` | Salva uma folha na sua biblioteca |
| `add FILE` | [Adiciona um benchmark pronto](#import-a-benchmark) que alguém enviou a você |
| `export NAME --out FILE` | [Grava uma cópia para compartilhar](#export-a-benchmark) |

`NAME` é o nome na sua biblioteca, um nome com a versão, como `Quiz@2`, a palavra `example` ou um arquivo. Sem uma versão, vale a mais nova. Se dois benchmarks diferentes tiverem o mesmo nome e a mesma versão, o nome não indica nenhum dos dois. Nesse caso, informe o caminho do arquivo, que `list` mostra.

**Ler um benchmark**

`list` tem `--search WORDS` e `--json`. As opções de `show` são estas:

| Opção de `show` | O que faz |
| --- | --- |
| `--questions` | Mostra cada pergunta com a resposta |
| `--question N` | Mostra uma pergunta, pelo ID ou pelo número dela |
| `--version-of-question N` | Só esta variante de uma pergunta que tem várias |
| `--field PART` | Mostra um texto da pergunta e nada mais: `question`, `answer` ou `explanation` |
| `--hide-answers` | Deixa de fora respostas, explicações e critérios |
| `--seed N` | Quais perguntas de um tamanho incluído no aplicativo mostrar |

**Escrever um benchmark**

`new` pode ler as perguntas de uma tabela que uma planilha salvou como CSV ou TSV. A primeira coluna é a pergunta, a segunda, a resposta, e uma terceira pode trazer a explicação:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opção de `new` e `edit` | O que faz |
| --- | --- |
| `--out SHEET` | Grava uma folha para editar. Sem ela, o benchmark vai diretamente para a sua biblioteca, o que exige perguntas. |
| `--from FILE` | Lê as perguntas de uma tabela. `-` as lê da entrada padrão. |
| `--name TEXT` | O nome do benchmark |
| `--rotating` | Dá a cada pergunta [várias variantes](#question-versions) |
| `--no-finish` | Não acrescenta a linha que pede ao modelo para terminar com “The answer is: X”. Em `edit`, acompanha `--from` e vale para essas perguntas. Para as outras, mude `ask_to_finish` na folha. |
| `--example` | Para `new`. Começa com três perguntas prontas. |
| `--rule RULE` | Para `new`. [Como as respostas são verificadas](#grading-method): `short`, `exact`, `json` ou `written` |
| `--dry-run` | Para `new`. Mostra o que seria criado e não grava nada. |
| `--only LIST` | Para `edit`. Mantém algumas perguntas, como `1-10,15`. Os IDs também funcionam. |
| `--fixed` | Para `edit`. Mantém só a primeira variante de cada pergunta. |

Em `new` e `save`, `--next-version` usa a próxima versão livre quando sua biblioteca já tem esta. Se nada mudou desde a versão mais nova, nada é salvo. Em `add`, `--keep-both` adiciona um benchmark mesmo que outro tenha o mesmo nome e a mesma versão. A partir daí, só o caminho do arquivo indica qual dos dois você quer, e o comando mostra os dois caminhos. Se você adicionar uma versão maior, o nome sozinho leva a ela, e o comando mostra como chegar à anterior.

Um benchmark que se chama `quick`, `standard` ou `thorough`, como um tamanho incluído no aplicativo, também precisa da versão, como `quick@1`.

`try` precisa de `--question N` e da resposta: `--answer TEXT` ou, para uma longa, `--answer-file FILE`. Uma pergunta com várias variantes também aceita `--version-of-question N`.

Uma folha se explica nas primeiras linhas. Ela tem os campos `name`, `version`, `author`, `source` e `license` para o benchmark inteiro e uma lista de perguntas. Cada pergunta precisa de `question` e `answer`. Os campos `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` podem ser omitidos.

### Comandos do marketplace

Encontre e baixe benchmarks que as pessoas compartilham ou crie uma lista compartilhada própria. Três comandos leem uma lista, e três usam só arquivos no seu computador.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` mostra os benchmarks disponíveis, cada um com o nome curto, a versão, o título, o resumo, o autor, a data, o número de perguntas, o idioma e os termos. Em um marketplace com contas, também mostra o nome do GitHub de quem publicou, a avaliação e os downloads, e desenha os últimos 30 dias como uma linha de blocos. Todas as linhas têm a mesma escala, indicada abaixo da lista.
- `show NAME` descreve um benchmark, com o autor, as versões, as habilidades testadas e a primeira pergunta. Desenha os downloads dos últimos 30 dias como uma linha de blocos com escala própria. Um hífen é um dia sem downloads, e um ponto é um dia anterior à publicação. Cita um autor anterior ou termos anteriores quando o arquivo os contém.
- `get NAME` baixa um benchmark, verifica-o e o adiciona à [sua biblioteca](#your-library), onde o aplicativo também o encontra. Repetir o comando não muda nada.

`NAME` pode ter uma versão, como `read-sql@1`. Sem ela, vale a mais nova.

> Estes três leem a lista de `api.modelshot.dev` todas as vezes, a não ser que você acrescente `--offline` a `list` ou `show`. O servidor vê seu endereço de rede, como qualquer site. Eles não enviam nenhuma chave, nenhum snapshot e nenhum benchmark e não custam nada.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--search WORDS` | Todos | Para `list`. Mostra só os benchmarks cuja descrição contém todas as palavras. |
| `--language NAME` | Todos | Para `list`. Mostra só um idioma, pelo código ou pelo nome em inglês, como `es` ou `Spanish`. |
| `--topic NAME` | Todos | Para `list`. Mostra só um assunto. Repita a opção para vários de uma vez. |
| `--topics` | Desativada | Para `list`. Mostra os idiomas e os assuntos com o número de benchmarks. |
| `--sort ORDER` | `newest` | Para `list`. A ordem: `newest` (os mais novos), `recent-downloads` (os mais baixados nos últimos 30 dias), `downloads` (os mais baixados no total) ou `rating` (os mais bem avaliados, com os que têm menos de 5 avaliações no fim). Todos menos `newest` precisam de um marketplace com contas. |
| `--json` | Desativada | Para `list`. Mostra a lista para outros programas. |
| `--version V` | A mais nova | Para `show` e `get`. Seleciona uma versão anterior, da mesma forma que `NAME@V`. |
| `--questions` | Desativada | Para `show`. Baixa o benchmark, mostra os créditos do arquivo e cada pergunta com a resposta esperada e não salva nada. |
| `--offline` | Desativada | Para `list` e `show`. Lê a cópia da última lista e não entra em contato com ninguém. |
| `--out FILE` | Sua biblioteca | Para `get`. Grava um arquivo novo em vez de adicionar o benchmark à biblioteca. |
| `--keep-both` | Desativada | Para `get`. Adiciona o benchmark mesmo que sua biblioteca tenha outro com este nome e esta versão. Só o caminho do arquivo indica então qual deles você quer. |
| `--from PLACE` | O marketplace do Modelshot | Para os três. Lê outro marketplace, um endereço `https` ou uma pasta. Tem prioridade sobre a variável `MODELSHOT_MARKETPLACE`. |

Teste um benchmark com uma simulação antes de usar um modelo real:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Uma lista própria**

Um marketplace é uma pasta que contém o arquivo `index.json` e uma pasta `listings` com um arquivo para cada benchmark. Ela pode ficar em um disco compartilhado ou em um servidor web com um endereço `https`. Estes comandos a preenchem e não enviam nada. Aqui, `my-quiz` é um benchmark da sua biblioteca:

```sh
mkdir my-marketplace
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace accept dates.json --catalog my-marketplace
modelshot marketplace index --catalog my-marketplace --check
modelshot marketplace list --from my-marketplace
```

`prepare` lê um benchmark, acrescenta a descrição e grava um arquivo novo. O benchmark não é alterado.

| Opção de `prepare` | Padrão | O que é |
| --- | --- | --- |
| `--title TEXT` | Obrigatório | O título na lista, de 3 a 80 caracteres |
| `--summary TEXT` | Obrigatório | O que ele testa, de 20 a 280 caracteres |
| `--author NAME` | Do benchmark | O nome que todos veem, de 2 a 200 caracteres |
| `--topics LIST` | Obrigatório | De um a cinco assuntos separados por vírgulas, cada um com 2 a 24 letras, dígitos ou hifens. Maiúsculas e acentos são trocados por letras simples, e espaços, por hifens. |
| `--language CODE` | `en` | O idioma das perguntas, um código de duas ou três letras minúsculas. `mul` significa vários idiomas. |
| `--name NAME` | O do benchmark | Outro nome curto |
| `--version V` | A do benchmark | Outra versão |
| `--own-work` | Desativada | Deixa de fora um autor anterior que o benchmark cita, porque era você |
| `--terms NAME` | Do benchmark, ou `CC-BY-4.0` | A [licença](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` ou `Apache-2.0`. Se o benchmark tiver outros termos, eles permanecem no arquivo e na lista, exceto `Private` e `Check original terms`. |
| `--out FILE` | Obrigatório sem `--dry-run` | Nome do novo arquivo |
| `--dry-run` | Desativada | Verifica tudo e não grava nada |

`prepare` recusa um texto que pareça uma chave de API. Uma linha que começa com **Check before you share it** (verifique antes de compartilhar) aponta um endereço de e-mail ou uma pasta de um computador pessoal, com o número da pergunta. Ela também aponta um autor e termos que o benchmark já tinha. Os termos anteriores continuam valendo, por isso só compartilhe se eles permitirem. Mesmo assim, o arquivo é salvo. Se algo estiver errado, corrija o benchmark e prepare-o de novo com outro nome.

`accept FILE` verifica de novo o arquivo preparado, copia-o para a pasta e atualiza a lista. `index` grava a lista de novo a partir dos arquivos, por exemplo depois que você excluiu um deles.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--catalog FOLDER` | Obrigatório | A pasta do marketplace, para `accept` e `index`. Ela precisa existir. |
| `--check` | Desativada | Para `index`. Não muda nada e termina com o código de saída 1 se um arquivo ou a lista não estiver em ordem. |

Os dois comandos seguem estas regras:

- Uma versão publicada nunca muda. Dê a um benchmark corrigido uma nova versão no [editor](#version-and-credits).
- Um nome curto pertence ao primeiro autor dele.
- Dois benchmarks com nomes curtos diferentes não podem ter o mesmo título, nem as mesmas perguntas e respostas na mesma ordem.

> Um arquivo publicado contém todas as perguntas e respostas esperadas. Removê-lo da pasta não afeta as cópias que as pessoas já têm.

### Comandos da conta do marketplace

Estes comandos fazem no terminal o que as páginas do marketplace fazem com uma conta. Eles usam a mesma sessão do aplicativo, por isso basta entrar uma vez.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

O último comando ainda não publica nada. Ele informa onde ler os termos e a data deles. Repita-o com essa data, como em `--accept-terms 2026-12-22`, para aceitá-los e confirmar que você tem permissão para compartilhar o arquivo.

| Comando | O que faz |
| --- | --- |
| `login` | Mostra um código para [entrar](#sign-in-to-a-marketplace) e aguarda |
| `logout` | Sai da conta aqui ou, com `--everywhere`, em todos os seus computadores |
| `account` | Mostra os benchmarks, as avaliações e as denúncias da [sua conta](#marketplace-account) |
| `publish FILE` | [Publica](#publish-a-benchmark) um arquivo que `prepare` gravou |
| `withdraw NAME VERSION` | Retira uma versão, com `--yes` |
| `ratings NAME` | Mostra quantas pessoas deram cada número de estrelas e as últimas avaliações com seus comentários |
| `rate NAME` | [Avalia](#rate-a-shared-benchmark) o benchmark com `--stars N` e um comentário em `--text`. Sem `--text`, um comentário anterior é mantido, e `--text ""` o exclui. |
| `unrate NAME` | Exclui sua avaliação. Só o texto é excluído se um moderador a ocultou. |
| `report NAME` | [Denuncia](#report-a-shared-benchmark) um problema com `--reason` e `--detail` |
| `unreport NUMBER` | Exclui sua denúncia. `account` mostra o número dela. |
| `delete-account` | Exclui a conta e o que ela publicou, com `--yes` |
| `moderate` | O trabalho dos [moderadores](#moderation-page) |

| Opção | O que faz |
| --- | --- |
| `--accept-terms DATE` | Aceita em `publish` os termos desta data |
| `--accept-remarks` | Publica com os endereços de e-mail ou os caminhos pessoais encontrados. Uma chave sempre impede a publicação. |
| `--version VERSION` | Denuncia ou oculta esta versão. Sem ela, uma denúncia trata da mais nova. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` ou `other` |
| `--detail TEXT` | O que os moderadores devem saber, com pelo menos 10 caracteres |
| `--nameless` | Deixa seu nome no GitHub fora da denúncia |
| `--yes` | Confirma `withdraw`, `delete-account` e `moderate close-account`. Sem ela, eles só informam o que aconteceria. |
| `--from ADDRESS` | Usa outro marketplace, pelo endereço `https` dele. Os comandos sugeridos em uma mensagem também a contêm então. |

Os moderadores usam primeiro `moderate list`. `moderate read NAME VERSION` mostra os créditos do arquivo e todas as perguntas e, no fim, o comando que aprova exatamente esse arquivo, com o `--sha256` dele. `moderate hide NAME` precisa de `--version` ou `--every-version` e do motivo em `--note`. Também encerra as denúncias abertas sobre o que é ocultado. `moderate ratings NAME` mostra o número de cada conta, que `moderate hide-rating NAME` recebe em `--account`. O Modelshot não pode desfazer uma ocultação, e nenhum dos dois comandos pede confirmação. `moderate close-reports NAME VERSION` encerra as denúncias até o número em `--report`. `moderate close-account NUMBER` precisa de `--yes`.

> Se aparecer **The answer did not arrive, so this may have been done.**, a conexão caiu depois do envio da sua solicitação. Consulte `account` antes de repeti-la. Depois de `delete-account`, não entre na conta para consultar, porque isso criaria uma conta nova.

### Comandos de chaves e modelos

Guardam chaves de API, listam os modelos de um provedor e salvam modelos e perfis com um nome.

**Qual chave uma execução usa**

Sem uma opção, uma execução usa a chave da variável de ambiente do provedor. Se não houver nenhuma, usa a chave que você salvou aqui ou no aplicativo. As variáveis são `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` e `OPENROUTER_API_KEY`.

> Uma chave salva não dá nenhuma autorização. Uma execução com um provedor na nuvem precisa de `--allow-remote` todas as vezes.

| Valor de `--key-from` | Origem da chave |
| --- | --- |
| `auto` | A variável ou, se ela não existir, a chave salva |
| `env` | Só a variável |
| `saved` | Só a chave salva |
| `ask` | Você a digita. Ela não aparece na tela nem é salva. |
| `stdin` | Uma linha da entrada padrão |

**Salvar uma chave**

`key` guarda uma chave no cofre de senhas do seu sistema, o mesmo lugar que o aplicativo [usa](#remember-a-key). Isso funciona no Windows e no Linux com o GNOME Keyring. No macOS, nada é salvo, por isso use a variável ou `--key-from ask`.

| Comando | O que faz |
| --- | --- |
| `key list` | Mostra qual chave uma execução usaria para cada provedor. Não abre nada e não entra em contato com ninguém. |
| `key save PROVIDER` | Pede a chave, não a mostra e a salva. `--stdin` a lê da entrada padrão, e `--from-env` usa a da variável. |
| `key check PROVIDER` | Consulta o provedor para saber se ele aceita a chave. Nenhuma pergunta de um benchmark é enviada. |
| `key unlock` | Abre o cofre de senhas, se o seu sistema o tinha bloqueado |
| `key forget PROVIDER` | Exclui a chave salva. O cofre tem uma para cada provedor, por isso a exclusão vale também para as suas outras pastas de dados. A própria chave ainda funciona até você excluí-la no provedor. |

**Modelos de um provedor**

```sh
modelshot models --provider ollama
```

`models` mostra a [lista](#model-list) que o provedor fornece. `--search WORDS` mostra só alguns deles, `--model ID` informa se um está na lista, e `--json` a mostra para outros programas. `key check` e `models` só entram em contato com um provedor na nuvem com `--allow-remote`. Eles enviam a chave e nenhuma pergunta.

**Modelos salvos**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` tem `list`, `add`, `edit` e `delete`. Esses comandos também mudam os [modelos salvos](#saved-models) do aplicativo.

| Opção | O que faz |
| --- | --- |
| `--name NAME` | Para `add` e `edit`. Um apelido à sua escolha. |
| `--endpoint URL` | Para `add` e `edit`. O endereço de um servidor neste computador. |
| `--from SNAPSHOT` | Para `add`. Salva o modelo de um snapshot. |
| `--id ID` | Para `edit`. Outro ID de modelo. |
| `--unset WORD` | Para `edit`. Retira o `name` ou o `endpoint`. |
| `--provider NAME` | Para `list`. Só os modelos deste provedor. |
| `--json` | Para `list`. Mostra a lista para outros programas. |

**Perfis de configurações**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` tem `list`, `show`, `add`, `edit`, `copy` e `delete`. `add` e `edit` aceitam as opções de configuração de um [snapshot](#capture-and-repeat-commands), de `--system` a `--max-requests`. `edit` também aceita `--name` para um novo nome e `--unset` para uma configuração que volta ao padrão. `add` pode partir de um snapshot com `--from SNAPSHOT`, e `--with-system-prompt` também leva o prompt do sistema dele. `show` com `--provider` e `--model`, ou com `--saved-model`, mostra o que uma execução pediria a esse modelo.

Se uma mensagem informar que não é possível ler `saved.json`, `modelshot saved reset` guarda o arquivo à parte e começa uma lista vazia.

### Comandos de planejamento de estudos

Verificam se os níveis de dificuldade se comportam como esperado, estimam o número de perguntas necessário e testam o contêiner isolado para a execução de código.

`calibrate` ajuda a ver se o nível 3 é mesmo mais difícil que o nível 1. O comando agrupa as pontuações das perguntas novas por habilidade e nível. Indique vários snapshots do mesmo modelo, com as mesmas configurações e o mesmo número de tentativas. Uma pergunta que aparece duas vezes conta uma vez.

```sh
modelshot calibrate latest
```

| Opção de `calibrate` | Padrão | O que faz |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Quais notas usar: `deterministic`, `ai` ou `human` |
| `--json` | Desativada | Mostra a pontuação de cada pergunta para outros programas, sem o texto dela |

Um intervalo de 95% só aparece em um grupo com pelo menos 12 perguntas com nota cujas pontuações não sejam todas iguais. Caso contrário, aparece **95% interval unavailable**. Poucos snapshots informam pouco sobre os níveis em geral. Um benchmark com perguntas fixas não tem perguntas novas, por isso não há nada para agrupar.

`power` ajuda a decidir de quantas perguntas você precisa. O comando estima com que frequência uma comparação notaria uma mudança real. Você informa o que espera:

| Opção de `power` | Padrão | O que faz |
| --- | --- | --- |
| `--pairs N` | Obrigatório | Número de perguntas repetidas, de 1 a 256 |
| `--discordance N` | Obrigatório | Parte das perguntas que muda, em qualquer direção, acima de 0 e até 1 |
| `--effect N` | Obrigatório | Parte perdida menos parte ganha, ou o contrário. Não pode ser maior que a discordância. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Aqui, 30% de 50 respostas mudam, e uma direção tem 15 pontos percentuais a mais que a outra. O resultado é 40,67%. Um estudo desse tamanho deixaria passar uma mudança assim com mais frequência do que a encontraria. Um efeito negativo dá o mesmo resultado que um positivo. A estimativa supõe uma tentativa por pergunta, certa ou errada, e perguntas independentes.

`sandbox` não tem opções. O comando verifica se este computador pode executar em um contêiner isolado programas em Rust escritos por um modelo, o que exige o Docker com contêineres Linux. Mostra o nome da imagem necessária, que é o sistema preparado dentro do contêiner. O Modelshot nunca a baixa por conta própria. Se faltar algo, o comando informa o que é e termina com o código de saída 1. Execuções sem `--execute-code` não precisam dele. Veja [Execução de código](#code-execution).

## Solução de problemas

### O aplicativo não inicia

Causas e soluções para quando nenhuma janela aparece ou o aplicativo fecha imediatamente. Os snapshots salvos não são afetados.

Inicie o aplicativo em um terminal e leia a última linha. Ela informa o que falta.

```sh
modelshot-desktop
```

Se o aplicativo veio como um pacote, abra o terminal na pasta dele. No Linux, digite `./modelshot-desktop` e, em um Mac, `./Modelshot.app/Contents/MacOS/modelshot-desktop`. A linha começa com `Modelshot desktop`. No Windows, digite `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` no PowerShell. Sem a última parte, o aplicativo não mostra nada ali.

| A linha contém | O que fazer |
| --- | --- |
| **A graphical session is required.** | O terminal não tem uma tela, por exemplo em um computador remoto. Inicie o aplicativo na área de trabalho ou use a [linha de comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instale os pacotes abaixo. |
| **MODELSHOT_HOME must be an absolute path** | A variável contém um caminho curto, como `work`. Escreva-o por inteiro, como `/home/ana/work`, ou remova a variável. |
| **could not find a user data folder. Set MODELSHOT_HOME** | O sistema não informa uma pasta pessoal. Defina a variável. Veja [Pasta de dados](#data-folder). |
| **cannot save a file in the folder** | A pasta de dados não pode ser criada ou lida. O resto da linha informa o motivo, como a falta de uma permissão ou um disco cheio. |
| **Failed to open connection to X server** | A variável `DISPLAY` indica uma tela que não responde. Inicie o aplicativo em um terminal dentro da sua área de trabalho. |
| Outro texto com **winit** ou **glutin** | O driver de vídeo ou a sessão da área de trabalho tem um problema. Atualize o driver. No Linux, instale também os pacotes abaixo. |

No Debian ou no Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

No Windows, o aplicativo precisa do Direct3D 12. Se nenhuma janela aparecer, atualize o Windows e o driver de vídeo. Sem placa de vídeo, como em muitas máquinas virtuais, o processador desenha a janela, e uma mudança pode levar um segundo ou mais para aparecer.

Se o sistema informar que o programa não pode ser executado, o pacote pode ser para outro processador ou sistema. Baixe o correto para o seu. Os pacotes não são assinados por um editor verificado, por isso o sistema pode mostrar um aviso. Mantenha a proteção dele ativada e nunca ignore um aviso de que o aplicativo está danificado ou é prejudicial. Compare o pacote com a soma de verificação dele na [página de versões](https://github.com/occarjlg6/modelshot/releases) ou compile o aplicativo a partir do código-fonte.

Se o texto estiver grande ou pequeno demais, segure Ctrl e pressione `-` ou `+`. Ctrl+`0` volta ao tamanho padrão. Veja [Tamanho do texto](#text-size). Para devolver toda a aparência ao estado original, use [Restaurar padrões](#restore-defaults).

Se a janela abrir com uma mensagem, o aplicativo funciona:

- **O arquivo do snapshot fixado não foi encontrado ou foi alterado, por isso nenhum snapshot está fixado agora. Escolha uma referência em Snapshots.** O arquivo foi movido, excluído ou editado. Fixe outra [referência](#baseline).
- **Não foi possível ler preferences.json. O Modelshot iniciou com as configurações padrão offline.** Veja [Preferências danificadas](#damaged-preferences).
- **O Modelshot foi fechado antes de você salvar este benchmark. Aqui está ele de novo.** O rascunho está aberto em **Benchmarks**. Salve-o ou descarte-o. O texto que você tinha colado de uma planilha e ainda não tinha adicionado também volta. Se ele puder conter uma chave de API, o Modelshot o deixa de fora e avisa.
- **Não foi possível abrir** e depois o nome de um arquivo que você abriu junto com o aplicativo. Veja [Um arquivo não abre](#a-file-does-not-open).

### Uma execução não começa

Causas e soluções para quando o botão de execução está desativado ou uma mensagem aparece no lugar da execução. Nenhuma pergunta foi enviada e nada foi cobrado.

Se o botão principal estiver cinza, a linha abaixo dele informa o que falta:

| Linha abaixo do botão | O que fazer |
| --- | --- |
| **Digite um identificador de modelo para continuar.** | Digite o [nome](#model-identifier) exato que o provedor usa ou selecione-o com **Carregar modelos**. |
| **Digite o nome de um modelo para importar respostas.** | Digite o nome do modelo que deu as respostas. |
| **Corrija o problema acima para continuar.** | O motivo aparece em vermelho no formulário. |
| **Corrija o problema ao lado deste painel para continuar.** | O motivo aparece em vermelho ao lado do painel. |
| **Faltam uma chave de API e sua autorização.** | Digite a [chave de API](#api-key) e marque a caixa para [autorizar a execução](#authorize-a-run). A linha só cita o que falta. |
| **Corrija o intervalo para continuar.** | Escreva o [intervalo](#interval) como um número e uma unidade, como `30m`. |
| **A referência e o modelo precisam ser ambos reais ou ambos simulados.** | Um agendamento compara cada execução com a referência. Escolha um modelo do mesmo tipo que a [referência](#baseline) ou outra referência. |
| **Importações de respostas não podem ser agendadas. Escolha outro provedor.** | Este texto substitui o botão. Um agendamento precisa de um modelo que responda por conta própria. |

Se um texto em vermelho citar um valor, esse valor está fora dos limites, como **A temperatura precisa estar entre 0 e 2.** Escreva as casas decimais com ponto ou vírgula, como em `0.7` ou `0,7`. Campos opcionais podem ficar vazios. Os valores estão em **Configurações avançadas** ou na página que aparece antes da execução. Outros textos em vermelho:

- Um texto que começa com **O endereço do servidor precisa ser http://** significa que o [endereço do servidor](#server-address) tem um caminho, como `/v1`, ou indica outro computador. Escreva-o como `http://127.0.0.1:8080`.
- **O prompt do sistema ultrapassa 16 KiB.** Encurte o [prompt do sistema](#system-prompt). 16 KiB são cerca de 16.000 letras simples.
- **A seed precisa ser um número inteiro de 0 a 18446744073709551615.** Você também pode deixar a [seed](#seed) vazia.
- **Não é um identificador de modelo do Google Gemini. Escreva-o sem "models/" na frente.** Digite só o nome.
- **Dados que contêm uma credencial de provedor** e o resto da frase significam que sua chave de API está em uma pergunta, em um nome ou em um prompt do sistema. Remova-a dali.
- **Não é possível gerar uma pergunta diferente** significa que não foi possível criar outra pergunta a partir deste número. Use outra [seed](#seed).

Se a mensagem tratar da chave de API:

| Mensagem | O que fazer |
| --- | --- |
| **Isto parece uma chave do provedor OpenRouter, não do provedor OpenAI.** | Escolha o provedor a que a chave pertence. |
| **A chave está incompleta ou contém espaços. Copie-a de novo.** | Falta uma parte da chave, ou outra coisa foi copiada com ela. |
| **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** | O provedor recusou a chave. Verifique na sua conta se ela ainda existe. |

Se a lista de modelos não aparecer, você ainda pode iniciar a execução. **Carregar modelos** só ajuda a escolher um nome. Em vez disso, você pode digitar o nome exato.

| Mensagem | O que fazer |
| --- | --- |
| **Nenhum servidor respondeu em http://127.0.0.1:8080. Inicie o servidor ou altere o endereço em Configurações avançadas.** | O [servidor](#server-address) neste computador não está em execução ou usa outra porta. |
| **Não foi possível acessar o provedor OpenAI. Verifique a conexão com a internet e tente de novo.** | Verifique sua conexão e, se você tiver um, o firewall ou o proxy. O Modelshot usa o proxy indicado em `HTTPS_PROXY` ou, se não houver, o que foi digitado à mão no Windows ou no macOS. Ele não lê um script de configuração. Se a sua rede usa um, defina você a variável, por exemplo com `http://proxy.example:8080`. |
| **OpenAI está limitando as solicitações. Aguarde um momento e tente de novo.** | Aguarde ou digite o nome. |
| **OpenAI não permite que esta chave liste modelos. Digite o ID exato.** | A chave tem permissões limitadas. Ela ainda pode funcionar em uma execução. |
| **Seu servidor local pede uma chave, mas o Modelshot não envia chaves a servidores locais.** | Desative a chave nas configurações desse servidor. |
| **A lista do provedor Ollama está vazia. Digite um ID exato.** | Nenhum modelo está instalado ali. Instale um antes. |

Se não for possível salvar a chave, você pode usá-la até fechar o aplicativo. Por isso, você pode iniciar a execução e resolver isso depois. Veja [Salvar uma chave](#remember-a-key).

| Mensagem | O que fazer |
| --- | --- |
| **Sua chave está salva. O cofre de senhas está bloqueado.** | Selecione **Desbloquear** e digite a senha que o seu sistema pede ou digite a chave para esta sessão. |
| **O cofre de senhas continuou bloqueado, por isso a chave não foi salva.** | Marque a caixa de novo e digite a senha na janela do seu sistema. |
| **Nenhum cofre de senhas está disponível neste computador, por isso a chave não foi salva.** | No Linux, o Modelshot precisa do GNOME Keyring na sua sessão da área de trabalho. Sem ele, digite a chave cada vez que iniciar o aplicativo. |
| **Seu cofre de senhas não tem senha, por isso guardaria a chave como texto legível. A chave não foi salva.** | Defina uma senha para o cofre nas configurações do seu sistema e depois marque a caixa de novo. |
| **Não foi possível ler sua chave salva.** | Digite a chave de novo. |

Estas mensagens podem aparecer depois que você seleciona o botão:

- **Não foi possível iniciar um cliente HTTPS verificado.** Os certificados do seu sistema não podem ser usados, por isso nenhuma conexão segura é possível. Atualize o sistema.
- **Os arquivos deste disco não podem ser bloqueados, por isso dois programas poderiam alterar o mesmo arquivo ao mesmo tempo.** Use uma [pasta de dados](#data-folder) em um disco deste computador, não em um disco de rede.
- **Já há uma execução em andamento.** Aguarde o fim dela ou pare-a.

Estas mensagens só aparecem em um terminal:

- **remote access requires explicit --allow-remote** pede sua autorização para enviar as perguntas e pagar por isso.
- **there is no key for OpenAI** e **OPENAI_API_KEY is set, but its text is too short to be a key** vêm com as formas de informar uma chave. Veja [Comandos de chaves e modelos](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** e o motivo significam que a variável contém outra coisa. Nenhuma outra chave é usada nesse caso. Corrija a variável ou remova-a.
- **select --provider explicitly for this model** significa que o seu padrão é uma simulação. Indique também o provedor.
- **specify --model when switching providers** cita a opção que você precisa acrescentar. **this snapshot was taken at** e um endereço pedem que você informe com `--endpoint` se o mesmo servidor deve responder de novo.
- **a simulation sends no requests** e uma opção significam que o seu modelo é uma simulação, que não aceita configurações. Escolha um modelo real ou omita essa opção. **reasoning effort is unsupported by this provider** também pede que você a omita.
- **is the short name of a model you saved** pede `--saved-model` no lugar de `--model`. Se você se refere a outro modelo com exatamente esse ID, acrescente também `--provider`. A mensagem cita então o comando que o salva.
- **this name is taken by** e um arquivo que termina em `.pending` significam que uma execução anterior com esse nome foi interrompida ou ainda está em andamento. [Recupere-a](#export-and-history-commands) e exclua esse arquivo ou escolha outro nome.
- **cannot save a file in the folder** e o motivo costumam aparecer antes da primeira solicitação, seguidos de **Nothing was sent**. Libere espaço ou escolha outra pasta. Depois de uma solicitação, a mensagem informa o que foi guardado e o que se perdeu.
- **The judge answered, but its verdict could not be kept.** A avaliação não foi salva em nenhum arquivo, e a solicitação pode ter gerado custos. **The last answer is lost** informa o mesmo sobre a última resposta de uma execução, e o comando que vem depois salva as respostas anteriores a ela. **no answer of this run is kept** significa que não resta nada para salvar.
- **the output could not be written** e um motivo, como um disco cheio, significam que o texto para a tela ou para o seu arquivo foi cortado. Se a mensagem citar um snapshot, ele está salvo. Se não citar nenhum, nenhum snapshot foi criado.
- **the snapshot could not be saved in the file you named, so it is in your history** significa que nenhuma resposta se perdeu. A mensagem cita o arquivo.
- **the run ended early, because the file for its answers took no more** muitas vezes indica um disco cheio. As respostas que tinham chegado estão salvas. Libere espaço e crie um novo snapshot. Se a mensagem disser que um snapshot comporta até 64 MiB, use menos perguntas ou tentativas, porque as respostas são longas demais para um só arquivo.
- **the snapshot is saved in** um arquivo, **but the file with the answers of its run could not be moved away** significa que não falta nada. Exclua o arquivo que termina em `.pending`.
- **the schedule ended after 1 of 3 runs** e um motivo aparecem quando `watch` termina antes do fim. A mensagem cita então o comando que continua com as execuções restantes. Acrescente as outras opções que você tinha usado. Se o valor de `--stop-at` tiver sido atingido, esse comando não aparece.

### As solicitações falham

Erros retornados por um provedor ou um servidor local. Uma solicitação que falhou deixa a resposta sem nota e nunca conta como errada.

Se nenhuma resposta tiver chegado inteira, a mensagem começa com **Nenhuma resposta pôde receber nota.** e informa o motivo da primeira falha:

| Motivo | O que fazer |
| --- | --- |
| **O provedor não aceitou a chave de API (HTTP 401).** | A chave está errada, foi revogada ou não pode usar este modelo. HTTP 403 e HTTP 400 API_KEY_INVALID significam o mesmo. Digite outra [chave de API](#api-key). |
| **O servidor local pede uma senha ou uma chave (HTTP 401).** | Desative isso no servidor. O Modelshot não envia nenhuma chave a um servidor neste computador. |
| **O provedor recusou a solicitação por excesso de solicitações em pouco tempo.** | É o HTTP 429. Você enviou solicitações demais em pouco tempo, ou a cota ou o crédito da sua conta acabou. Aguarde ou verifique sua conta. |
| **O modelo ou o endereço não foi encontrado (HTTP 404).** | Confira o [identificador do modelo](#model-identifier) letra por letra. |
| **O provedor retornou um erro (HTTP 500).** | Números a partir de 500 indicam um problema no provedor. Tente de novo mais tarde. Se for um servidor neste computador, veja o que o próprio servidor informa. 400 significa que o modelo não existe com este nome ou que não aceita uma opção, como [temperatura](#temperature) ou [esforço de raciocínio](#reasoning-effort). Corrija o [identificador](#model-identifier) ou deixe a opção vazia. |
| **A pergunta e a resposta não cabem no contexto do modelo.** | O contexto é o que um modelo consegue considerar de uma vez. Escolha um modelo com um contexto maior. O Modelshot pede ao Ollama o contexto necessário. Inicie qualquer outro servidor neste computador com um contexto maior. Com dificuldade **Mista**, uma pergunta e a resposta precisam de até 8.000 tokens em **Rápido** e 35.000 em **Normal** e **Aprofundado**. No nível 3, todos os tamanhos precisam de 35.000. Um limite de tokens de saída acima de 512 se soma a esses valores. |
| **Não foi possível acessar o provedor.** | Verifique sua conexão com a internet. |
| **O servidor local não respondeu.** | Inicie o servidor neste computador e compare a porta dele com o [endereço do servidor](#server-address). |
| **O modelo não respondeu a tempo.** | Aumente o [Tempo limite](#timeout) ou verifique se o servidor não está sobrecarregado. |
| **As respostas foram truncadas no limite de tokens de saída.** | Aumente o [limite de tokens de saída](#output-token-cap). Um modelo que raciocina antes de responder precisa de mais espaço. |
| **As respostas foram truncadas porque o contexto do modelo estava cheio.** | A pergunta deixou pouco espaço para a resposta. Escolha um modelo com um contexto maior ou inicie o servidor local com um. Aumentar o limite de tokens de saída não resolve. |
| **O provedor informou uma recusa em vez de uma resposta.** | O modelo ou um filtro recusou a pergunta. Outro modelo talvez responda. |
| **Os dados recebidos não puderam ser lidos como uma resposta ou passaram de 32 KiB.** | Verifique se você escolheu o provedor certo para este servidor. Se a resposta era longa demais, diminua o [limite de tokens de saída](#output-token-cap). |
| **O provedor não confirmou que a resposta estava completa.** | Leia as respostas em **Respostas**. O servidor as encerra de um modo incomum. |
| **A resposta repetiu uma credencial, por isso foi descartada.** | A resposta continha sua chave. Crie uma nova chave e revogue a antiga. |

Se só algumas solicitações falharam, abra o snapshot e selecione **Respostas** e depois **Sem nota**. Ao lado de cada resposta há um status, como **Tempo esgotado** ou **Limite do provedor**. [Status das respostas](#response-statuses) explica cada um. **Sem nota** também lista respostas completas que aguardam uma [revisão](#review-an-answer).

O número HTTP é um código na resposta do servidor. Ele está em **Metadados da resposta**, abaixo de uma resposta, depois da palavra `finish`, como em `HTTP 429`.

A execução é encerrada antes do fim quando mais solicitações só aumentariam o custo. As perguntas restantes aparecem então como **Não enviada**. Se algumas respostas já tinham chegado, uma mensagem começa com **A execução foi encerrada após falhas anteriores** e informa o número de solicitações que não foram enviadas e o motivo. Com uma [parada por gasto](#stop-after-reported-usd), uma execução também termina quando o custo da última solicitação não é conhecido. A mensagem começa então com **A última solicitação falhou e seu custo não é conhecido** ou **O provedor não informou todo o custo da última solicitação**. A execução é encerrada:

- depois de HTTP 401, 403 ou 400 API_KEY_INVALID
- depois de uma resposta que repete sua chave
- depois da mesma falha três vezes seguidas, se for **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** ou **Erro do provedor** (uma pergunta longa demais não conta depois que outra já tem resposta)
- se o provedor pedir uma espera de mais de 30 segundos ou maior que o seu tempo limite

O que chegou antes da falha permanece no snapshot. Resolva o problema e crie um novo snapshot ou [teste de novo](#recheck) a mesma referência. [Reenvios](#retries) repete automaticamente uma solicitação depois de uma falha breve, mas cada envio pode ser cobrado.

> Uma solicitação que passou do tempo limite ou foi interrompida ainda pode ser cobrada. Verifique a página de uso do seu provedor antes de repetir uma execução.

Se uma execução tiver terminado sem um snapshot:

- **A execução não foi salva como snapshot. Resolva o problema e escolha “Recuperar offline” em Snapshots para salvar as respostas que foram guardadas.** A primeira parte da mensagem indica o problema, como um disco cheio, e informa se a última resposta se perdeu.
- **Uma execução foi interrompida** na página Snapshots significa que o aplicativo foi fechado durante uma execução. **Recuperar offline** salva as respostas que chegaram e não envia nada. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se um agendamento terminar antes do fim, a mensagem começa com **O agendamento foi encerrado.** As execuções anteriores estão salvas.

| Motivo | O que significa |
| --- | --- |
| **Nenhuma resposta pôde receber nota.** | Na última execução, nenhuma resposta chegou inteira. O motivo vem em seguida e é explicado na tabela acima. Resolva o problema e inicie o [agendamento](#schedule) de novo. |
| **A execução foi encerrada após falhas anteriores** ou **A criação do snapshot falhou ou foi encerrada antes do fim.** | Algumas respostas chegaram na última execução, mas ela foi encerrada antes do fim. Abra o snapshot dela, resolva o problema e inicie o agendamento de novo. |
| **O gasto informado pelo provedor atingiu o valor da parada por gasto da sessão.** | O valor em [Parar após gasto informado (USD)](#stop-after-reported-usd) foi atingido. |
| **O provedor não informou todo o custo da última execução, por isso a parada por gasto não pode funcionar.** | Faltou um custo, ou outra conta paga uma parte dele. Consulte o custo na sua conta antes de recomeçar. |

Se aparecer **O marketplace não está disponível**, não foi possível ler a lista de benchmarks. Ela vem de `api.modelshot.dev` e precisa de uma conexão com a internet. A página informa o motivo, como **Verifique sua conexão com a internet e tente de novo.** ou **Ele recebeu solicitações demais. Tente de novo em alguns minutos.** Quando a causa tiver passado, selecione **Tentar de novo**. Os benchmarks que você já baixou funcionam sem conexão. Veja [Página Marketplace](#marketplace-page).

### Um arquivo não abre

Mensagens que aparecem quando um arquivo não pode ser verificado ou lido. O arquivo não é modificado.

Nenhuma ferramenta conserta um snapshot danificado, por isso mantenha um [backup](#back-up-or-move-your-data).

A mensagem começa com **Não foi possível abrir** e o nome do arquivo. Em um terminal, ela começa com **cannot read** e informa o motivo com menos palavras, como **The file was changed or damaged after it was saved.** Para um snapshot, o aplicativo acrescenta uma destas:

| Mensagem | O que significa e o que fazer |
| --- | --- |
| **Esse arquivo não existe.** | Ele foi movido, renomeado ou excluído. Se a lista ainda o mostrar, selecione **Reconstruir índice** em **Ferramentas**. |
| **O SHA-256 do snapshot não confere.** | O conteúdo mudou depois de salvo, por uma edição ou por uma cópia danificada. Copie o arquivo de novo da origem dele. |
| **O arquivo não é um snapshot ou está danificado.** | É outro tipo de arquivo ou falta uma parte dele. |
| **JSON do snapshot inválido** | Partes do arquivo faltam ou são desconhecidas, então ele foi alterado ou está danificado. Copie-o de novo da origem. |
| **Este arquivo é de uma versão mais nova do Modelshot. Atualize o Modelshot.** | Instale a versão mais nova. O arquivo não está danificado. |
| **Dados, casos de execução, configuração ou notas inconsistentes.** | As partes do arquivo não combinam entre si. Não confie nas pontuações dele. |
| **As perguntas salvas são diferentes das que o gerador produz.** | As perguntas não são as que esta seed gera. Não confie nas pontuações dele. |
| **O snapshot ultrapassa o limite de 64 MiB.** | O arquivo é grande demais para ser aberto. |
| **Falha ao ler ou gravar o snapshot** | O disco ou o sistema recusou a leitura. O resto da linha informa o motivo, como a falta de uma permissão. |
| **Dados que contêm uma credencial de provedor** | O arquivo contém uma chave de API que você usa neste computador. Outras pessoas podem tê-la visto, por isso revogue essa chave no provedor dela. |

Um arquivo da sua pasta `snapshots` que não passa na verificação aparece como **Snapshot inválido** na página Snapshots. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se você soltar um arquivo na janela, pode aparecer uma destas:

- **Aguarde o fim desta execução e depois solte o arquivo de novo.** Há uma execução em andamento.
- **Salve ou cancele a revisão da resposta e depois solte o arquivo de novo.** O formulário **Revisar resposta** está aberto.

Para um arquivo de uma execução interrompida:

- **Esta execução ainda está em andamento. Aguarde o fim dela ou pare-a.** Ela está em outra janela ou em um terminal.
- **Não é possível ler as respostas deste arquivo.** Ele está danificado ou foi criado por uma versão mais nova do Modelshot. Atualize o Modelshot ou mova o arquivo para outro lugar.
- **Este é um snapshot concluído, por isso não há nada para recuperar.** Abra-o como qualquer outro. No terminal, `modelshot inspect` com o nome dele o lê.
- **Esta execução não está mais pendente.** Ela terminou, ou outra janela já a recuperou.

Outro tipo de arquivo é a folha de respostas, que você preenche para uma [importação de respostas](#manual-import). Ao lado dela fica um segundo arquivo com o mesmo nome e a extensão `.private.json`, chamado de arquivo complementar.

| Mensagem | O que fazer |
| --- | --- |
| **Ele precisa do arquivo** e depois um nome que termina em `.private.json` | Falta o arquivo complementar. Coloque-o ao lado da folha, com o nome completo da folha na frente, como `sheet.json.private.json`. |
| **o arquivo complementar privado que está na mesma pasta não formam um par** | Os dois arquivos são de folhas diferentes. Use o par que foi salvo junto. |
| **é 11 em vez de 12** depois do número de entradas | Uma entrada foi removida ou adicionada. Recoloque as entradas originais. |
| **na entrada 2 da folha de respostas (replay-002), a pergunta, o prompt ou a tentativa não confere, ou a resposta tem mais de 32 KiB** | Recoloque a pergunta desta entrada no lugar dela ou encurte a resposta. |
| **campo desconhecido** ou outro texto com uma linha e uma coluna | Há um erro de digitação nesse ponto, muitas vezes a falta de aspas ou de uma vírgula. |

Se não conseguir consertar a folha, prepare outra. A mesma [seed](#seed) e as mesmas configurações geram as mesmas perguntas, por isso você pode copiar suas respostas para ela.

Quando você salva um arquivo, **já existe. Escolha outro nome para preservar o original** ou **O relatório já existe. Escolha outro nome de arquivo.** significa que o nome já está em uso. O Modelshot nunca substitui um arquivo existente por um resultado. Depois de **Não foi possível salvar o relatório** vem o motivo. No Windows, **O Windows não pode dar a um arquivo o nome** significa que o nome contém um caractere como `:` ou `?` ou é reservado, como `CON`. Escolha outro.

### Não é possível comparar dois snapshots

Só é possível comparar snapshots que fizeram as mesmas perguntas com as mesmas regras da nota. Caso contrário, o Modelshot lista as diferenças.

A página mostra então **Não é possível parear estes snapshots, porque eles não fizeram as mesmas perguntas da mesma forma.** A tabela abaixo marca cada linha com **Igual** ou **Diferente**:

| Linha | O que precisa ser igual |
| --- | --- |
| **Respostas** | As duas **Simuladas** ou as duas **Reais** |
| **Benchmark** | O mesmo benchmark e a mesma versão, o tamanho, o nível e as perguntas extras |
| **Seed das repetidas** | O mesmo número. Ele define quais perguntas são feitas. |
| **Tentativas** | O mesmo número de tentativas para cada pergunta |
| **Regras da nota** | A mesma versão das regras que dão os pontos e os mesmos [métodos de avaliação](#grading-method) |

O que fazer:

- Se a diferença estiver em **Respostas**, escolha dois snapshots do mesmo tipo. Uma simulação não mede um modelo real.
- Se estiver em outra linha, abra o snapshot mais antigo e selecione [Testar de novo](#recheck). As mesmas perguntas são feitas de novo, e o snapshot que você recebe pode ser comparado.

O modelo e as configurações dele podem ser diferentes. Uma comparação lista essas diferenças na aba **Análise**, em **Configurações diferentes**. Veja [Limitações de uma comparação](#limits-of-a-comparison).

Se não houver tabela, um dos arquivos é da primeira versão do Modelshot. Um arquivo assim não tem **Testar de novo**. Crie um novo snapshot e use-o como referência. Se os dois arquivos forem da primeira versão, a página mostra **Abra “Exportar relatório” para comparar offline os dois exemplos em formato antigo.** O relatório compara os dois. Veja [Exportar um relatório](#export-a-report). No terminal, `modelshot compare` também os compara.

Em um formulário, antes de uma execução, podem aparecer estas mensagens:

- **Uma simulação não pode ser comparada com uma execução real.** Você ainda pode criar este snapshot e lê-lo, mas não compará-lo com a [referência](#baseline) fixada.
- **A referência tem respostas reais. Uma simulação não pode repeti-la.** Escolha um modelo real para este agendamento.
- **A referência é uma simulação. Crie primeiro um snapshot com OpenAI e depois agende-o.** A mensagem cita o provedor que você escolheu. **Criar esse snapshot** abre o formulário com o seu modelo.

Estas mensagens só aparecem em um terminal:

- **incompatible runs: simulation and real results cannot be combined** significa que um dos dois é uma simulação.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** tem a mesma causa e a mesma solução que a tabela acima.
- **cannot compare different snapshot schemas** significa que um dos dois é da primeira versão.
- **no comparable replay answers. Regression check is inconclusive.** As perguntas correspondem, mas nenhum par tem duas notas.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** Um é uma cópia do outro com notas recalculadas ou revisadas. Compare com um snapshot de outra execução.
- **observed a lower replay task score.** Este é o resultado que você pediu com `--fail-on-regression`, não um defeito.

### Um benchmark não é aceito

Erros de validação que aparecem quando você salva, importa ou baixa um benchmark.

Enquanto você escreve um benchmark, o [editor de benchmarks](#benchmark-editor) indica o problema ao lado do campo ou da pergunta:

| Mensagem | O que fazer |
| --- | --- |
| **Dê um nome ao benchmark.** | Preencha o nome. Ele precisa de pelo menos uma letra de A a Z ou um dígito. |
| **Selecione pelo menos uma pergunta.** ou **Adicione uma pergunta.** | Marque uma pergunta na lista ou escreva uma. |
| **Um benchmark pode ter até 50 perguntas. Remova algumas.** | Divida as perguntas entre dois benchmarks. |
| **Esta pergunta é igual à pergunta 3.** | Mude ou remova uma das duas. |
| **Adicione a resposta correta.** | A [verificação da resposta](#grading-method) precisa de algo com que comparar. |
| **Não é possível verificar isto como resposta curta.** e o que fazer | O método selecionado lê só uma linha e não compara a maioria dos sinais, por isso não serve para uma resposta feita só de sinais. Encurte a resposta ou selecione outro método. |
| **A vírgula pode indicar milhares ou decimais. Escreva o número sem vírgula, ou com um ponto para os decimais.** | `1,234` é mais de mil em alguns países e um número decimal em outros. |
| **Encurte a pergunta para 96 KiB.** | O texto é longo demais. Os limites são 8 KiB para a resposta, 4 KiB para a explicação e 1 KiB para cada critério. |
| **Escreva de 3 a 128 variantes desta pergunta.** | Veja [Variantes de uma pergunta](#question-versions). |
| **Adicione um critério.** | Uma pergunta avaliada por uma pessoa ou por um modelo juiz precisa de 1 a 12 critérios. |
| **Escreva a resposta em JSON, como {"cidade": "Paris"}.** | Use de 1 a 12 campos com nome entre chaves. |
| **Sua biblioteca já tem esta versão. Escreva outra.** | Aumente o número. Veja [Versão e créditos](#version-and-credits). |
| **Preencha os quatro créditos, cada um em uma linha.** | Autor, fonte, seleção e licença. |

Um KiB corresponde a 1.024 letras simples. Letras com acento e outros alfabetos ocupam mais espaço.

Para perguntas de uma planilha:

- **Salve a planilha como CSV e escolha esse arquivo, ou copie as duas colunas e cole-as em um novo benchmark.** O Modelshot não lê diretamente o arquivo de um programa de planilhas. CSV é um formato de texto simples em que os programas de planilhas conseguem salvar.
- **Cada linha precisa de uma pergunta e de uma resposta. Copie as duas colunas de uma vez.** Nenhuma linha que você colou tem as duas.
- **Este arquivo é maior que 1 MiB. Um benchmark pode ter até 50 perguntas, por isso mantenha só as linhas correspondentes.**

Veja [Importar de uma planilha](#import-from-a-spreadsheet).

Para um arquivo de benchmark, a mensagem cita o arquivo, depois **benchmark inválido:** e o motivo. Essas palavras significam só que o benchmark não segue uma regra. Peça um arquivo corrigido ao autor ou corrija-o você mesmo:

| Mensagem | O que significa |
| --- | --- |
| **informe um nome, uma versão e de 1 a 50 perguntas** | O nome ou a versão falta, tem mais de 64 caracteres ou tem outros caracteres além de letras, dígitos, `-`, `_` e `.`, ou o número de perguntas está errado. Uma pergunta com variantes conta uma só vez. |
| **são exigidos o esquema 1 e um identificador único para cada pergunta** | Duas perguntas têm o mesmo ID. |
| **este benchmark exige uma versão mais nova do Modelshot.** | O arquivo tem um formato mais novo, que esta versão não conhece. Instale a versão mais nova. |
| **informe autor, licença, fonte e seleção, cada um em uma linha** | Um crédito está vazio ou tem uma quebra de linha. |
| **prompt duplicado ou campo vazio ou grande demais** | Duas perguntas são iguais, um campo está vazio, ou um texto é longo demais. |
| **a dificuldade precisa ser 1, 2 ou 3** e mensagens parecidas sobre a categoria, a habilidade ou as variantes | Um rótulo falta ou não é permitido. Use de 1 a 64 letras, dígitos, hifens, sublinhados ou pontos. Ou todas as perguntas têm uma só variante, ou todas têm de 3 a 128. |
| **o BBEH exige um manifesto com versão** | O arquivo tem uma pergunta com a regra [Resposta curta (BBEH v1)](#grading), mas não tem créditos. |
| **uma resposta curta tem uma única linha**, **uma resposta curta tem até 500 caracteres**, **uma vírgula antes de três dígitos pode indicar milhares ou decimais** ou **nenhuma resposta de um modelo poderia coincidir com esta resposta curta** | A resposta esperada de uma pergunta não serve para a [verificação como resposta curta](#grading-method). |
| **textos avaliados por critérios precisam de 1 a 12 critérios explícitos** | Uma pergunta de texto livre não tem critérios ou tem critérios demais. |
| **json_fields exige um objeto com 1 a 12 campos nomeados** | A resposta esperada não é uma lista de valores com nome. |
| **as variantes json_fields de uma mesma pergunta precisam usar os mesmos nomes de campo** | As variantes de uma pergunta têm nomes de campo diferentes nas respostas esperadas. |
| **um arquivo de benchmark não pode ter conteúdo executável** | Um benchmark só pode conter texto, nunca um programa. |
| **o SHA-256 do benchmark da comunidade não confere** | O arquivo foi alterado depois de salvo. Obtenha o original de novo. |
| **Ele ultrapassa o limite de 4 MiB** | O arquivo é grande demais. Divida-o em dois benchmarks. |

Um texto como **campo desconhecido**, **falta o campo** ou **JSON inválido ou tipo de campo inesperado** vem com uma linha e uma coluna. Ele aponta um erro de digitação no arquivo. **Valor desconhecido** também pode significar que o arquivo é de uma versão mais nova do Modelshot, com uma regra de avaliação que a sua não conhece. Um arquivo que contém sua chave de API também é recusado.

Na sua biblioteca e no marketplace:

- **Não é possível ler este arquivo** indica um benchmark da [sua biblioteca](#your-library) que foi danificado ou alterado. Importe-o ou baixe-o de novo.
- **Este benchmark não pode ser usado: ele é diferente do que está na lista. Atualize a lista e tente de novo.** O arquivo foi alterado depois que a lista foi lida. Selecione **Atualizar** na [Página Marketplace](#marketplace-page).
- **3 benchmarks exigem uma versão mais nova do Modelshot.** Eles ficam fora da lista. Os outros funcionam normalmente.

Um benchmark aceito tem o formato certo. Isso não significa que as respostas esperadas estejam certas, por isso [teste uma resposta](#test-an-answer) e veja uma [prévia](#preview-a-benchmark) antes de usá-lo.
