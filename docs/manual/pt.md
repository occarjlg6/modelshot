# Manual do Modelshot

Todas as telas, opções e configurações do Modelshot, e o que cada uma faz com seus dados e com seu dinheiro. Cada opção do aplicativo abre aqui a seção que trata dela. Segure Ctrl e clique na opção, ou escolha o sinal “?” que fica ao lado da maioria delas.

## Comece aqui

### O que o Modelshot faz

O Modelshot faz uma série de perguntas a um modelo de IA e salva todas as respostas neste computador. Pergunte de novo mais tarde, e ele mostra quais respostas mudaram e por que cada uma perdeu ou ganhou pontos.

Um modelo é o programa por trás de um chat de IA ou de um serviço parecido. Você envia um texto, e ele responde com outro. A empresa que o oferece pode mudá-lo a qualquer momento, e um mesmo modelo também pode responder de duas formas diferentes à mesma pergunta. A impressão que fica de um chat não permite distinguir uma coisa da outra. As mesmas perguntas, feitas duas vezes e guardadas, dão a você algo que se pode verificar.

O trabalho tem três etapas:

1. **Criar um snapshot**: escolha um modelo e um benchmark, que é uma lista de perguntas com respostas conhecidas. O Modelshot faz as perguntas, dá nota às respostas e salva tudo em um arquivo. Veja [Novo snapshot](#new-snapshot).
2. **Rechecar mais tarde**: o Modelshot faz as mesmas perguntas de novo e, com a maioria dos benchmarks, também perguntas novas do mesmo tipo. Veja [Rechecar](#recheck).
3. **Ler o que mudou**: cada resposta que mudou aparece ao lado da anterior, com o motivo da nota. Veja [Página de resultados](#results-page).

Há duas pontuações, e elas nunca se misturam. **Repetidas** é a das perguntas repetidas palavra por palavra, e por isso cada resposta pode ser comparada com a anterior. **Novas** é a das perguntas novas do mesmo tipo. Um benchmark que repete todas as perguntas só tem a primeira. Nos arquivos exportados e na linha de comando, elas se chamam Replay e Fresh.

O que os resultados não podem dizer:

- Uma pontuação menor não prova que o modelo em si mudou. O acaso, as configurações, respostas ausentes e mudanças do lado do provedor também podem mexer em uma pontuação. Veja [Quanta certeza há em uma comparação](#how-sure-a-comparison-is).
- Uma pontuação vale para as perguntas daquele benchmark. Ela não avalia o modelo em geral.

Você pode usar os benchmarks que vêm com o aplicativo, [escrever suas próprias perguntas](#new-benchmark) ou baixar um benchmark que outra pessoa compartilhou no [Marketplace](#marketplace-page).

Seus arquivos ficam neste computador. O Modelshot só envia perguntas a um provedor na nuvem que você autorizou para aquela execução, ou a um servidor neste computador, que poderia repassá-las. Ele não precisa de conta. Fora isso, só sai daqui o que você decidir [publicar](#publish-a-benchmark) no marketplace. Veja [Para onde vão os prompts](#where-prompts-go) e [Informações privadas](#private-information).

Este manual descreve o aplicativo para computador. Tudo o que ele faz também funciona como um comando digitado. Uma linha que começa com “No terminal” indica o comando. Veja [Noções básicas da linha de comando](#command-line-basics).

### Seus primeiros cinco minutos

Um primeiro passeio pelo aplicativo com respostas simuladas. Não precisa de conta, chave nem internet, e não custa nada.

Enquanto nada foi salvo, a página **Snapshots** é uma página de boas-vindas com a frase **Veja quando um modelo muda**. Ela oferece quatro formas de começar:

| Opção | O que acontece |
| --- | --- |
| **Fazer o tour** | Mostra as telas principais com um exemplo, em cerca de um minuto. Depois que você o conclui, o botão diz **Fazer o tour de novo**. Veja [O tour](#the-tour). |
| **Novo snapshot** | Abre o formulário de um snapshot. Nada começa por enquanto. |
| **Abrir arquivo de snapshot…** | Abre um arquivo que você já tem. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Escrever suas próprias perguntas** | Abre uma página para começar um benchmark. Veja [Novo benchmark](#new-benchmark). |

A página de boas-vindas desaparece quando seu primeiro snapshot é salvo. Estes passos mostram o trabalho do começo ao fim:

1. Escolha **Novo snapshot**. Em uma instalação nova, **Simulação**, **Todas corretas** e **Rápido** já estão selecionados.
2. Escolha **Criar snapshot**. O resultado abre com **Todas as 12 respostas receberam nota máxima**.
3. Escolha **Rechecar**, abra **Trocar modelo**, escolha **Algumas incorretas** e depois **Criar snapshot**. O Modelshot repete as perguntas, salva um segundo snapshot e abre os dois como uma comparação.
4. Leia a primeira linha: **2 de 6 perguntas repetidas tiveram pontuação menor**. Abaixo dela, **Repetidas** mostra 66,7%, contra 100,0% antes nas mesmas perguntas. **Novas** mostra as mesmas duas pontuações em perguntas diferentes. O texto **6/6 com nota em cada execução** significa que não falta nenhuma resposta.
5. Olhe para **Quanta certeza há nisso?** O texto diz **Inconclusivo**. Duas respostas perdidas são poucas para descartar o acaso.
6. Escolha **Ler 2 respostas que mudaram**. A lista fica à esquerda. Ao lado dela estão a pergunta, a resposta esperada, o que o modelo respondeu **Antes** e **Depois** e o **Motivo da nota**. Pressione a seta para baixo para ir à próxima resposta.
7. Escolha **Análise** para ver os números de cada grupo de perguntas.

Os números destes passos são simulados. Eles não dizem nada sobre um modelo real.

**Executar exemplo offline**, em **Ferramentas**, na parte de baixo da barra lateral, abre uma comparação como esta sem que você crie snapshots próprios. A cada vez, são salvos dois arquivos pequenos na pasta `examples` da sua [pasta de dados](#data-folder). Eles não aparecem na lista de **Snapshots**.

Para fazer perguntas a um modelo real, comece por [Provedor](#provider). Antes de qualquer envio, uma página de revisão mostra o maior número possível de solicitações. Com um provedor na nuvem, você também precisa autorizar a execução ali, porque ela pode custar dinheiro. Veja [Revisar antes de enviar](#review-before-sending).

No terminal, comece com `modelshot demo`. O comando cria o exemplo e mostra a comparação.

### O tour

O tour mostra as partes principais do Modelshot em oito passos curtos, com um exemplo simulado. Leva cerca de um minuto, não envia nada e não custa nada.

Você pode começá-lo de qualquer uma destas formas:

- Com **Fazer o tour** na página de boas-vindas, em **Ferramentas** ou em [Configurações](#settings-page).
- Com o mesmo nome na lista de [primeiros passos](#first-steps).
- Com o mesmo nome na [pesquisa](#find-anything).

Cada passo contorna uma parte da janela e escurece o resto. Um cartão ao lado explica o que você está vendo. O cartão tem estes controles:

| Controle | Tecla | O que faz |
| --- | --- | --- |
| **Próximo** | Seta para a direita ou Enter | Vai para o próximo passo. |
| **Anterior** | Seta para a esquerda | Volta um passo. O primeiro passo não tem este botão. |
| **Concluir** | Seta para a direita ou Enter | Encerra o tour no último passo. |
| O X, **Encerrar o tour** | Esc | Encerra o tour antes do fim. |

Um número como **1 de 8** mostra em que ponto você está. Cliques fora do cartão não fazem nada durante o tour, por isso você não corre o risco de começar ou mudar algo sem querer. O ponto de interrogação do cartão, ou F1, abre este manual.

Os passos 1 a 4 explicam uma comparação: o resultado em uma frase, as duas pontuações, o papel do acaso e o sinal de cada resposta. O passo 5 lê uma resposta. O passo 6 mostra **Rechecar**. Os passos 7 e 8 mostram o formulário de um novo snapshot e o que ele informa antes de qualquer envio.

Depois de **Concluir**, o formulário de um novo snapshot continua aberto, com o que você tinha preenchido antes. O exemplo é fechado, e o snapshot e a [referência](#baseline) que você tinha voltam. Se você encerrar o tour antes do fim, volta à página em que estava. Se não havia nada aberto nem salvo, o exemplo continua aberto para você explorar.

O tour não cria nenhum snapshot seu e não dá permissão para fazer perguntas a um modelo. Ele salva dois arquivos pequenos na pasta `examples` da sua [pasta de dados](#data-folder) cada vez que começa.

Se você encerrar o tour antes do fim e tinha o formulário de uma rechecagem aberto, volta ao snapshot, e não ao formulário. O tour não pode começar enquanto uma execução que você iniciou está em andamento. Um arquivo que você solta na janela encerra o tour e é aberto.

No terminal, não há tour. `modelshot demo` cria o mesmo exemplo simulado e diz o que executar em seguida.

### Primeiros passos

Uma lista curta para iniciantes no alto da página Snapshots. Ela traz quatro coisas que vale a pena experimentar uma vez e marca cada uma quando você a faz.

| Passo | O que faz | Está concluído quando |
| --- | --- | --- |
| **Fazer o tour** | Começa [o tour](#the-tour). | Você chegou ao fim e escolheu **Concluir**. |
| **Criar um snapshot** | Não há mais nada a fazer. A lista só aparece depois do seu primeiro snapshot. | Um snapshot foi salvo. |
| **Rechecar o snapshot** | Abre o formulário que repete o snapshot mais novo. Nenhuma pergunta é enviada até você iniciar a execução ali. | Um snapshot salvo é uma [rechecagem](#recheck), inclusive de um agendamento ou de um terminal. |
| **Escrever suas próprias perguntas** | Abre a página de um [novo benchmark](#new-benchmark). | Você salvou um benchmark que escreveu ou mudou no aplicativo. |

Um texto como **2 de 4 concluídos** conta os passos marcados. Um passo concluído continua na lista, mas você não pode escolhê-lo. Um benchmark que você só importou ou baixou não conta como perguntas próprias.

A lista aparece enquanto você tem de um a cinco snapshots salvos. Ela desaparece sozinha quando os quatro passos estão concluídos ou com o sexto snapshot.

Para retirá-la antes, escolha **Ocultar**. Para vê-la de novo, abra [Configurações](#settings-page) e ative **Primeiros passos** em **Para começar**. [Restaurar padrões](#restore-defaults) também a traz de volta. Ocultar a lista não muda mais nada.

No terminal, os mesmos passos são `modelshot snapshot`, `modelshot recheck latest` e `modelshot benchmark new --out quiz.json`.

### A janela

A barra lateral, à esquerda, leva de uma página a outra. A área grande ao lado mostra uma página de cada vez, com o título e os botões no alto.

A barra lateral contém, de cima para baixo:

| Item | O que abre |
| --- | --- |
| **Novo snapshot** | O formulário de um [novo snapshot](#new-snapshot). |
| **Pesquisar…** | Uma só pesquisa para páginas, opções, snapshots e respostas. Veja [Encontrar qualquer coisa](#find-anything). |
| **Snapshots** | Seus resultados salvos. Veja [Página Snapshots](#snapshots-page). |
| **Benchmarks** | As listas de perguntas. Veja [Página Benchmarks](#benchmarks-page). |
| **Agendamento** | Repetições em um intervalo definido. **Ativo**, ao lado, significa que há um [agendamento](#active-schedule) em execução. Uma contagem como **3/12** mostra as respostas de uma execução em andamento. |
| **Marketplace** | Benchmarks que outras pessoas compartilharam. Veja [Página Marketplace](#marketplace-page). |
| **Recentes** | Até sete dos seus snapshots mais novos, ou menos em uma janela baixa. |
| **Manual** | Este manual. Escolha de novo para fechá-lo. Veja [Ajuda ao lado de cada opção](#help-beside-every-option). |
| **Configurações** | Tamanho do texto, cores e mais. Veja [Página Configurações](#settings-page). |
| **Ferramentas** | Um pequeno menu para arquivos, o tour e outras ações. Veja [Menu Ferramentas](#tools-menu). |

Em **Recentes**, escolha um snapshot para abri-lo. O que está aberto aparece em primeiro lugar quando é mais antigo ou quando o arquivo dele está em outra pasta. Um marcador indica a [referência](#baseline). A anotação à direita é a idade, como **agora**, **5m** para minutos, **3h** para horas, **2d** para dias ou **1a** para anos. Pare o ponteiro sobre uma linha para ver o benchmark, o provedor e a hora exata em UTC, a hora mundial.

Em uma janela estreita, a barra lateral vira uma faixa de ícones. Isso acontece quando sobram menos de 940 pontos para a janela, sem contar este manual ao lado da página. Um ponto é uma unidade que cresce com o tamanho do texto, por isso um texto maior precisa de uma janela mais larga. Pare o ponteiro sobre um ícone para ler o nome e as teclas dele. Uma bolinha indica um agendamento ativo, e dos snapshots recentes só aparece o que está aberto. Você também pode escolher a faixa para qualquer janela. Veja [Barra lateral](#sidebar).

Para aumentar ou diminuir tudo, segure Ctrl e pressione `+` ou `-`. Veja [Tamanho do texto](#text-size). Em um Mac, pressione Command onde este manual diz Ctrl. Para outras teclas, veja [Atalhos de teclado](#keyboard-shortcuts).

As mensagens têm lugar certo:

- Problemas e avisos ficam acima da página. Confirmações ficam no canto inferior direito. Os dois continuam ali até você escolher o X, **Fechar**, ou fazer outra coisa.
- Se não for possível ler as opções salvas ao iniciar, um aviso oferece **Manter arquivo antigo e restaurar padrões**. Veja [Preferências danificadas](#damaged-preferences).

Uma execução que você inicia ocupa o lugar da página. Até ela terminar, só **Manual** funciona na barra lateral, e a maioria dos atalhos também espera. Veja [Uma execução em andamento](#a-run-in-progress). Uma execução agendada trabalha em segundo plano e deixa sua página como está.

No terminal, digite `modelshot --help` para listar os comandos. Eles leem e gravam os mesmos arquivos que a janela.

### Encontrar qualquer coisa

Uma só pesquisa para todo o aplicativo: páginas, configurações, snapshots, modelos, benchmarks e respostas. Digite algumas letras e pressione Enter para ir até lá.

Escolha **Pesquisar…** na barra lateral, ou pressione Ctrl e K, ou Ctrl e F. Em um Mac, pressione Command em vez de Ctrl. Uma lista se abre sobre a página, com um campo para digitar. Com o campo vazio, ela mostra as páginas, todos os snapshots salvos, as ações comuns e os temas de cores. Conforme você digita, só fica o que corresponde, e um nome com suas palavras aparece primeiro.

| Grupo | O que contém |
| --- | --- |
| **Ir para** | Todas as páginas, uma comparação e este manual. |
| **Configurações** | As opções de um snapshot, de um agendamento e da página de configurações. Com um snapshot aberto, também **Rechecar**, **Exportar relatório** e as partes do resultado dele. |
| **Snapshots salvos** | Todos os snapshots da lista de **Snapshots**, do mais novo ao mais antigo, com benchmark, provedor e idade. |
| **Modelos salvos** | Os modelos que você guarda em uma lista. Veja [Modelos salvos](#saved-models). |
| **Perfis de configurações** | Seus grupos de opções salvos. Veja [Perfis de configurações](#settings-profiles). |
| **Benchmarks** | Os que vêm com o aplicativo e os da sua biblioteca. |
| **Ações** | Coisas a fazer, como **Novo benchmark**, **Abrir snapshot…** e **Reconstruir índice**. |
| **Aparência** | **Tema claro**, **Tema escuro** e **Tema do sistema**, que mudam as cores na hora. |
| **No manual** | Até cinco seções deste manual que contêm o que você digitou. Uma pergunta inteira também funciona. Digite pelo menos três letras. |
| **Respostas no snapshot aberto** | Até 50 respostas que contêm suas palavras. Digite pelo menos duas letras. |

Digite parte de um nome. Com várias palavras, cada uma precisa corresponder ao nome ou ao texto cinza ao lado dele. As configurações também respondem a palavras relacionadas: “dinheiro” encontra **Parar após gasto informado (USD)**. **Nada encontrado.** significa que nenhuma linha contém todas as suas palavras.

O que uma linha faz quando você a escolhe:

- Uma página ou um snapshot é aberto. Uma ação é realizada, como se você a tivesse escolhido no menu dela.
- Uma configuração é mostrada no lugar dela. A página se abre, rola até a configuração e a destaca por um momento. O valor continua como está.
- Uma configuração que não se aplica diz por quê em cinza, como **Simulação (offline) não envia solicitações.** Ao escolhê-la, você vai para a opção que teria de mudar primeiro.
- Uma resposta é aberta com suas palavras destacadas.

A pesquisa de respostas lê as perguntas, as respostas esperadas e o que o modelo respondeu no último snapshot que você abriu. Em uma comparação, ela lê as duas execuções. Ela não lê as respostas de outros snapshots salvos.

As setas para cima e para baixo percorrem a lista, e Enter escolhe a linha marcada. Esc, ou um clique fora da lista, a fecha sem fazer nada.

A pesquisa funciona só neste computador. Ela nunca envia uma pergunta a um modelo e nunca autoriza uma execução. Ela não abre enquanto uma execução que você iniciou está em andamento nem enquanto outra janela de diálogo está aberta. Para pesquisar só neste manual, use o campo **Pesquisar no manual** dentro dele.

No terminal, `modelshot find SNAPSHOT WORDS` pesquisa nas respostas de um snapshot, `modelshot history --search WORDS` nos snapshots, `modelshot benchmark list --search WORDS` nos benchmarks e `modelshot manual WORDS` neste manual.

### Ajuda ao lado de cada opção

Cada opção que este manual explica pode abrir a própria seção. Assim você lê sobre um controle antes de usá-lo.

Há três formas de pedir ajuda:

- Escolha o ponto de interrogação ao lado de uma opção ou de um título. A seção que a explica é aberta. Pare o ponteiro sobre o sinal para ler antes uma resposta curta.
- Segure Ctrl, ou Command em um Mac, por um momento. Tudo o que tem uma seção na tela ganha um contorno, e uma etiqueta como **Manual: Provedor** diz qual é a seção sob o ponteiro. Com a tecla ainda pressionada, clique para abri-la. O controle em si não é usado, por isso você pode perguntar sobre **Criar snapshot** sem iniciar uma execução.
- Pressione F1. A tecla abre a seção do controle em que o teclado está ou a da página. A tecla Tab passa de um controle ao próximo, e um contorno mostra onde você está.

Em uma janela larga, a partir de cerca de 1.160 pontos, o manual abre ao lado da página, e você pode continuar trabalhando nela. Em uma mais estreita, ele cobre a página. Clique ao lado dele para fechá-lo. Nos dois casos, o formulário mantém tudo o que você digitou ou escolheu. Um ponto é uma unidade que cresce com o tamanho do texto.

Para ler o manual inteiro, escolha **Manual** na barra lateral. Ele abre no começo, ou na última seção que você abriu, e ocupa o lugar da página, com o sumário à esquerda. Durante uma execução que você iniciou, ele fica ao lado da execução. Ao fechá-lo, a página volta como você a deixou.

| Controle do manual | O que faz |
| --- | --- |
| **Pesquisar no manual** | Encontra as seções que contêm todas as suas palavras. Você também pode digitar uma pergunta ou colar uma mensagem que viu. Enter abre a que melhor corresponde. |
| **Sumário** | Mostra a lista de todas as seções. |
| **Voltar** | Volta à seção de onde você veio. Aparece depois que você segue um link. |
| **Ler o manual inteiro** | Dá ao manual a página inteira. |
| **Ler ao lado da página** | Faz dele de novo um painel ao lado da sua página. |
| **Salvar como PDF…** | Salva o manual inteiro em um arquivo para imprimir ou compartilhar. |
| **Fechar o manual** | Fecha o manual. Esc faz o mesmo, e F1 também, se o manual cobrir a página. |

**Ler o manual inteiro** e **Salvar como PDF…** não são oferecidos enquanto uma execução está em andamento ou enquanto o manual cobre um painel como **Avaliar resposta**.

O manual faz parte do aplicativo, por isso funciona sem internet. Um link para um site não é aberto. O Modelshot copia o endereço, e você o cola no seu navegador.

Se você não conhece uma palavra, veja [Palavras usadas no aplicativo](#words-used-in-the-app). Se algo falhou, veja [Quando algo dá errado](#when-something-goes-wrong).

No terminal, `--help` depois de um comando explica as opções dele, e `modelshot manual WORDS` mostra uma seção deste manual.

### Fechar o Modelshot

Quando você fecha a janela, o Modelshot pergunta antes se isso encerraria uma execução ou um agendamento, ou se um benchmark, uma avaliação ou uma publicação que você escreveu ainda não foi salva ou enviada. Caso contrário, ele fecha na hora.

A janela de diálogo **Fechar o Modelshot?** lista tudo o que seria encerrado ou perdido.

- **Manter aberto** volta à página em que você estava, com tudo como estava. Esc faz o mesmo.
- **Fechar** abre mão do que o diálogo lista e fecha a janela. Fechar a janela uma segunda vez faz o mesmo, depois que a pergunta está na tela há dois segundos e meio. Um clique duplo no X não vale como resposta, e uma tecla mantida pressionada também não.

**Um agendamento ativo.** Um agendamento só funciona enquanto o Modelshot está aberto. O diálogo diz quanto seria encerrado, por exemplo **Isso encerra o agendamento. Restam 7 execuções.** Os snapshots que ele já criou continuam salvos. Para continuar outro dia, configure o [agendamento](#schedule) de novo.

**Uma execução em andamento.** O diálogo diz **Isso encerra a execução. As respostas que já chegaram são salvas.** Para uma execução de um agendamento, ele diz **Isso encerra o agendamento e a execução em andamento.** Depois de **Fechar**, o diálogo muda para **Fechando o Modelshot**, e a janela se fecha sozinha quando a solicitação em andamento termina e a resposta dela é salva. Enquanto isso:

- **Manter aberto** deixa a janela aberta, mas a execução e o agendamento já foram encerrados.
- **Fechar agora** não espera por essa resposta. Use este botão se um servidor não responder. Você pode recuperar as respostas anteriores a ela na próxima vez que abrir o aplicativo. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se não for possível salvar as respostas, a janela continua aberta e diz por quê.

**Uma avaliação que você não salvou.** O diálogo diz **Sua avaliação de uma resposta ainda não foi salva.** Para salvá-la, escolha **Manter aberto** e termine a [avaliação](#review-an-answer).

**Um benchmark que você não salvou.** O diálogo diz qual é, por exemplo **Seu benchmark “Capitais” ainda não foi salvo.** Isso inclui textos na página [Perguntas de uma planilha](#questions-from-a-spreadsheet) que você não adicionou. Para salvá-lo, escolha **Manter aberto** e abra **Benchmarks**, onde seu rascunho continua aberto.

**Uma publicação que você não enviou.** O diálogo diz **Uma publicação que você começou ainda não foi enviada.** Para enviá-la, escolha **Manter aberto** e volte a [Publicar benchmark](#publish-a-benchmark), onde o formulário está como você o deixou. **Fechar** faz você perder o que escreveu ali. O benchmark em si continua na sua biblioteca.

> Se você fechar a janela durante uma execução com um provedor na nuvem, uma solicitação que já foi enviada ainda pode terminar e custar dinheiro.

O que fica e o que se perde:

- Seus snapshots, os benchmarks salvos, as configurações, o tamanho do texto e a [referência](#baseline) fixada estarão lá na próxima vez.
- O que você digitou no formulário de um snapshot se perde, exceto as escolhas principais, se você as guardou com [Salvar como padrão](#save-defaults).
- As permissões para executar sempre terminam. O mesmo vale para uma chave de API que você não guardou como explica [Guardar uma chave](#remember-a-key).

Se o computador ou o aplicativo parar durante uma execução sem ser fechado normalmente, as respostas que já tinham chegado de um provedor ou de um servidor local são mantidas. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

No terminal, Ctrl e C encerram uma execução depois da solicitação em andamento e salvam as respostas. Pressionadas duas vezes, encerram o programa na hora, e a última linha diz o que foi mantido.

### Palavras usadas no aplicativo

Os termos das telas e deste manual, cada um em uma frase curta. Um termo com link tem uma seção própria.

| Palavra | Significado |
| --- | --- |
| [Chave de API](#api-key) | O código secreto da sua conta no provedor. |
| [Tentativa](#attempts-per-task) | Uma de várias respostas à mesma pergunta. |
| [Referência](#baseline) | O snapshot com que os outros são comparados. |
| [Benchmark](#benchmarks-page) | Uma lista de perguntas com as respostas esperadas. |
| Categoria, habilidade | Dois rótulos para o tipo de pergunta. |
| Arquivo de recuperação | As respostas salvas de uma execução que não terminou. |
| Soma de verificação | Um código que revela um arquivo alterado. |
| [Cobertura](#graded-coverage) | Quantas das respostas planejadas têm nota. |
| Critério | Uma regra da nota, que vale um ponto. |
| [Pasta de dados](#data-folder) | A pasta com tudo o que o Modelshot salva. |
| [Docker](#code-execution) | Um programa que executa código de forma isolada. |
| [Endpoint](#server-address) | O endereço para onde vão as solicitações. |
| [Teste exato, p](#how-sure-a-comparison-is) | Com que frequência o puro acaso dá um resultado tão desigual. |
| [Resposta esperada](#evidence-for-one-answer) | A resposta certa, já conhecida. |
| [Família](#several-versions-of-a-question) | Uma pergunta em uma ou mais variantes. |
| Só formato | Conteúdo certo na forma errada. |
| [Novas](#fresh-score) | Perguntas novas do mesmo tipo. |
| Nota máxima | Todos os pontos obtidos. |
| Com nota, sem nota | Respostas que receberam pontos, ou não. |
| [Regras da nota](#how-answers-are-graded) | Como uma resposta recebe pontos. |
| [Índice](#rebuild-index) | Uma lista dos seus snapshots que pode ser reconstruída. |
| [Intervalo](#interval) | O tempo entre as execuções agendadas. |
| [Intervalo de 95%](#how-sure-a-comparison-is) | Uma faixa estimada para uma variação. |
| [Juiz](#ai-judge) | Um modelo que avalia respostas escritas. |
| [Avaliação](#review-an-answer) | Uma nota que você dá a uma resposta. |
| Latência | Quanto tempo uma resposta levou. |
| Mais recente | O snapshot comparado com a referência. |
| [Nível](#difficulty) | A dificuldade planejada, de 1 a 3. |
| [Biblioteca](#your-library) | Os benchmarks salvos neste computador. |
| Servidor local | Um programa neste computador que executa modelos. |
| [Marketplace](#marketplace-page) | Um lugar na internet para benchmarks compartilhados. |
| Modelo | O programa que responde. |
| Fixar | Fazer de um snapshot a referência. |
| Ponto | Uma unidade de comprimento que cresce com o tamanho do texto. |
| pp | Pontos percentuais. De 80% para 75% são 5 pp a menos. |
| [Predefinição](#benchmark-size) | Um tamanho incluído no aplicativo, como **Rápido**. |
| Prompt | O texto enviado a um modelo. |
| [Provedor](#provider) | Quem executa o modelo. |
| [Esforço de raciocínio](#reasoning-effort) | Quanto tempo alguns modelos pensam antes de responder. |
| [Rechecagem](#recheck) | A repetição de um snapshot anterior. |
| [Recuperado](#simulated-and-partial-tags) | Salvo a partir de uma execução interrompida. |
| [Recálculo de notas](#regrade-offline) | Dar nota de novo às respostas salvas. |
| [Repetidas](#replay-score) | Perguntas repetidas palavra por palavra. |
| [Reenvio](#retries) | Uma solicitação repetida após uma falha. |
| [Avaliação humana](#review-an-answer) | Uma nota dada por uma pessoa. |
| [Critérios de avaliação](#how-to-check-the-reply) | As regras para dar nota a uma resposta. |
| Execução | Uma passagem por todas as perguntas. |
| [Modelo salvo](#saved-models) | Um modelo guardado na sua própria lista. |
| [Agendamento](#schedule) | Rechecagens em um intervalo definido. |
| Pontuação | A proporção média dos pontos obtidos. |
| [Seed](#seed) | O número que decide quais perguntas são geradas. |
| [Perfil de configurações](#settings-profiles) | Um grupo de opções salvo. |
| [Simulação](#simulated-and-partial-tags) | Respostas predefinidas, sem um modelo real. |
| Snapshot | Uma execução salva, com as notas. |
| [Status](#response-statuses) | O que aconteceu com uma solicitação. |
| [Prompt do sistema](#system-prompt) | Uma instrução enviada com todas as perguntas. |
| Pergunta | O que o modelo precisa responder, com as regras da nota. |
| [Temperatura](#temperature) | Quanto um modelo varia as palavras. |
| [Tempo limite](#timeout) | Quanto tempo esperar por uma resposta. |
| Token | Um pedaço de texto que os provedores contam. |
| [Top p](#top-p) | Um limite para palavras incomuns. |
| Grupo | As repetidas ou as novas. |
| UTC | A hora mundial. Seu relógio pode mostrar outra hora. |
| [Variante](#several-versions-of-a-question) | Uma das formas de uma pergunta em uma família. |

## Snapshots salvos

### Página Snapshots

Esta página lista todos os snapshots salvos neste computador, do mais novo ao mais antigo, com as duas pontuações de cada um. Escolha uma linha para abrir o snapshot.

Sem snapshots salvos, a página é uma página de boas-vindas. Veja [Seus primeiros cinco minutos](#your-first-five-minutes).

No alto da página:

| Controle | O que faz |
| --- | --- |
| **3 salvos neste computador** | Conta os itens da lista. Pare o ponteiro sobre o texto para ver a pasta. |
| **Pesquisar snapshots** | Procura seu texto nos nomes de modelos, provedores e benchmarks. Se nada corresponder, **Limpar pesquisa** traz a lista de volta. |
| O ícone de pasta | Abre um arquivo de qualquer pasta. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Comparar** | Coloca dois snapshots lado a lado. Veja [Comparar dois snapshots](#compare-two-snapshots). |
| **Novo snapshot** | Abre o formulário de um snapshot. O botão só aparece aqui enquanto a barra lateral mostra ícones. |

Depois vêm os avisos sobre [arquivos incompletos ou danificados](#interrupted-damaged-and-duplicate-files), a lista de [primeiros passos](#first-steps), o [histórico de pontuações](#score-history) e as linhas. As linhas são agrupadas em **Últimas 24 horas**, **Últimos 7 dias**, **Últimos 30 dias** e **Mais antigos**. A [referência](#baseline), o snapshot com que os outros são comparados, tem um grupo próprio no alto. Ele se chama **Referência, de outra pasta** quando o arquivo dela não é um dos salvos, e **Referência, o arquivo não está mais aqui** quando o arquivo sumiu.

Cada linha mostra:

- Um sinal para a origem das respostas. Duas letras representam um provedor, como **An** para Anthropic ou **Ol** para Ollama. Um computador representa qualquer outro servidor neste computador, um frasco representa uma simulação e uma folha representa respostas importadas.
- O nome do modelo, com as etiquetas **Simulação**, **Parcial** ou **Recuperado** quando se aplicam. Veja [Etiquetas Simulação e Parcial](#simulated-and-partial-tags).
- O benchmark, o provedor e a idade, ou a data depois de 30 dias. Pare o ponteiro sobre eles para ver a hora exata em UTC, que pode ser diferente da sua hora local.
- As pontuações **Repetidas** e **Novas**. Em uma janela larga, uma pequena barra mostra a mesma pontuação. O texto **6/6 com nota** conta as respostas em que ela se baseia. Se faltam respostas, a contagem vem primeiro, como **4/6 com nota**, e a pontuação delas fica embaixo. Um traço significa que o snapshot não tem perguntas desse tipo.

No fim de uma linha, o marcador fixa o snapshot como referência, e o marcador preenchido o desafixa. As duas setas, **Comparar com a referência**, aparecem nas outras linhas quando há uma referência.

Nada no aplicativo exclui um snapshot. Para remover um, abra-o, escolha **Detalhes** e leia o caminho ao lado de **Arquivo**. Exclua esse arquivo você mesmo e depois escolha **Reconstruir índice** em **Ferramentas**.

> O Modelshot não pode recuperar um arquivo que você excluiu. Guarde uma cópia se talvez precisar dele de novo.

No terminal, `modelshot history` lista os snapshots e `modelshot inspect SNAPSHOT` mostra um deles.

### Abrir arquivo de snapshot

Um snapshot é um arquivo só, por isso você pode abrir um de qualquer pasta, como um backup ou um arquivo que um colega enviou. Ao ser aberto, o arquivo é apenas lido.

Você pode abrir um arquivo de qualquer uma destas formas:

- **Abrir snapshot…** em **Ferramentas**, ou Ctrl e O. Em um Mac, pressione Command e O.
- O ícone de pasta na [Página Snapshots](#snapshots-page) ou **Abrir arquivo de snapshot…** na página de boas-vindas.
- Soltar o arquivo na janela. Se você soltar vários, só o primeiro é aberto.
- Iniciar o aplicativo com o caminho do arquivo, como nesta linha para um terminal.

```sh
modelshot-desktop before.modelshot
```

A janela de escolha do arquivo começa na sua pasta `snapshots` e mostra arquivos de todos os tipos. Os arquivos de snapshot costumam terminar em `.modelshot`. Um arquivo que termina em `.modelshot-pack` é um benchmark, não um snapshot. Você pode escolhê-lo ou soltá-lo da mesma forma, e ele é aberto na página **Benchmarks**. Veja [Importar um benchmark](#import-a-benchmark).

Antes de mostrar qualquer coisa, o Modelshot verifica se o arquivo está inteiro e calcula de novo as notas automáticas a partir das respostas salvas. Nada é enviado, e nenhum programa contido no arquivo é executado. Se uma verificação falha, uma mensagem acima da página diz por quê, e o que você tinha aberto continua aberto. O tamanho máximo é 64 MiB. Veja [Um arquivo não abre](#a-file-does-not-open).

Uma verificação bem-sucedida significa que o arquivo está inteiro e que as notas correspondem às respostas. Ela não prova quem criou o arquivo nem que um modelo deu mesmo essas respostas.

O snapshot é aberto em **Este snapshot**. Se você abre o arquivo pela janela de escolha enquanto uma comparação está na tela, ele passa a ser o snapshot mais recente dessa comparação.

O arquivo fica onde está e não é adicionado à lista de **Snapshots**. Para mantê-lo ali, copie-o para a pasta `snapshots` da sua [pasta de dados](#data-folder), com um nome que não esteja em uso e que termine em `.modelshot`. Depois escolha **Reconstruir índice** em **Ferramentas**.

Você não pode soltar um arquivo enquanto uma execução que você iniciou está em andamento nem enquanto uma [avaliação](#review-an-answer) está aberta. Nesse caso, uma mensagem pede que você o solte de novo mais tarde. Uma execução agendada não atrapalha.

Arquivos da primeira versão do Modelshot são abertos em uma visualização mais simples. Você pode lê-los e exportá-los, mas não rechecá-los.

No terminal, `modelshot inspect FILE` mostra um arquivo. Os primeiros caracteres de um ID, `latest` e `baseline` também indicam um snapshot.

### Histórico de pontuações

Este gráfico mostra como as pontuações de snapshots comparáveis variaram com o tempo. Ele aparece na página Snapshots quando você tem dois snapshots completos que podem ser comparados.

O título traz o modelo e uma contagem como **2 snapshots comparáveis**. A linha contínua com pontos preenchidos é **Repetidas**, a pontuação das perguntas repetidas. A linha tracejada com pontos vazados é **Novas**, a pontuação das perguntas novas. O valor mais recente de cada uma fica à direita. Um benchmark que repete todas as perguntas não tem a linha das novas. Onde as duas pontuações são quase iguais, o ponto vazado vira um anel em volta do preenchido.

A escala vai de 0% a 100%. As datas embaixo são as da primeira e da última execução, em UTC.

Pare o ponteiro sobre um ponto para ver as pontuações, quantas respostas têm nota e a hora. Escolha o ponto para abrir aquele snapshot. Um halo claro indica o snapshot que está aberto. O gráfico precisa de um ponteiro. Com o teclado, abra os mesmos snapshots pela lista abaixo.

Snapshots são comparáveis quando têm em comum o provedor, o modelo, as configurações dele, o benchmark, as perguntas repetidas, o número de tentativas e as regras da nota. Uma mudança em qualquer um desses itens começa uma nova série, mesmo que seja só no tempo limite ou no limite de solicitações. Uma mudança em **Parar após gasto informado (USD)** não faz isso.

O gráfico deixa de fora:

- Snapshots parciais e recuperados, porque as respostas ausentes poderiam mover a linha.
- Snapshots criados por uma [avaliação](#review-an-answer), por um [modelo juiz](#ai-judge) ou por um [recálculo de notas](#regrade-offline).
- Arquivos da primeira versão do Modelshot.

O gráfico acompanha seu snapshot mais novo entre os que não ficam de fora. Se ele é o primeiro do seu tipo, nenhum gráfico aparece, embora outros mais antigos possam formar uma série. Faça uma [rechecagem](#recheck) com as mesmas configurações para continuar uma série.

Os pontos têm espaços iguais entre si, na ordem das execuções. A distância entre dois pontos não mostra quanto tempo passou. Uma linha que cai é um motivo para olhar mais de perto. Não é prova de que o modelo mudou.

No terminal, `modelshot trend` lista as execuções comparáveis do snapshot mais novo, com as duas pontuações e o que mudou de uma execução para outra. `modelshot trend SNAPSHOT` faz o mesmo para outro snapshot.

### Referência

A referência é o snapshot com que os outros são comparados. Você tem uma de cada vez, e escolhê-la não muda o arquivo dela.

Escolha um snapshot completo, sem a etiqueta **Parcial**, do modelo que você quer acompanhar. Mantenha o mesmo enquanto quiser medir em relação ao mesmo ponto.

Fazer de um snapshot a referência também se chama fixá-lo. Qualquer uma destas formas serve:

- O marcador em uma linha da [Página Snapshots](#snapshots-page) ou no alto de um snapshot aberto.
- A lista **Referência** no título de uma comparação. Veja [Comparar dois snapshots](#compare-two-snapshots).
- A pergunta **Qual snapshot deve ser repetido?** na página [Agendamento](#schedule). Ela oferece os 12 snapshots mais novos, e **Escolher arquivo…** aceita um de qualquer pasta. Se já há uma referência, **Escolher outro** mostra essa lista, e **Manter o atual** a deixa como está.
- Uma [rechecagem](#recheck). O snapshot em **Perguntas a repetir** passa a ser a referência quando a nova execução é salva, mesmo que você a tenha parado antes do fim. Se você sair do formulário sem uma execução, sua referência anterior volta.

Um marcador preenchido indica a referência. Para desafixá-la, escolha o marcador preenchido na linha dela em **Snapshots**. O mesmo sinal no alto de um snapshot aberto só mostra o estado.

O que a referência faz:

- **Comparar** mostra o snapshot aberto em relação a ela, se os dois fizeram as mesmas perguntas da mesma forma.
- Um novo agendamento repete as perguntas dela. Um agendamento ativo continua com o snapshot com que começou.
- O formulário de um novo snapshot mantém o que você preencheu. Uma permissão para executar que você deu ali é retirada.

**Executar exemplo offline** traz uma referência própria. Ela desaparece quando você abre outro snapshot ou vai para outra página da barra lateral, e a sua volta, se você tinha uma.

Mensagens sobre a referência:

| Mensagem | O que significa |
| --- | --- |
| **Referência fixada. Abra outra execução para comparar ou comece uma rechecagem.** | Ela está salva e volta na próxima vez que você abrir o aplicativo. |
| **Fixada para esta sessão. Ao reiniciar, só snapshots pessoais voltam a ficar fixados.** | O arquivo não está na sua lista de salvos, por isso só é a referência até você fechar o aplicativo. Na próxima vez, não haverá nenhuma. |
| **Referência PARCIAL fixada. Respostas ausentes podem distorcer as comparações.** | Algumas respostas não têm nota. Um snapshot completo é uma escolha melhor. |
| **O arquivo do snapshot fixado sumiu ou foi alterado, por isso nada está fixado agora. Escolha uma referência em Snapshots.** | O arquivo foi movido, excluído ou alterado desde a última vez. Fixe outro. |

Um arquivo da primeira versão do Modelshot pode ser fixado, mas não é possível fazer as perguntas dele de novo. Escolha um snapshot mais novo para uma rechecagem ou um agendamento.

No terminal, `modelshot baseline SNAPSHOT` fixa um snapshot, `modelshot baseline` mostra qual está fixado e `modelshot baseline --clear` o desafixa. É a mesma referência do aplicativo.

### Etiquetas Simulação e Parcial

Estas etiquetas avisam você antes de ler uma pontuação. Simulação significa que nenhum modelo real respondeu. Parcial significa que algumas respostas não têm nota.

Elas ficam ao lado do nome do modelo em listas, em formulários e no alto de um resultado. Em uma comparação, uma etiqueta aparece quando vale para pelo menos um dos dois snapshots. Pare o ponteiro sobre uma etiqueta para ler o que ela significa.

**Simulação**

As respostas são predefinidas e vêm do provedor **Simulação** ou do exemplo offline. Elas mostram como o aplicativo funciona e não dizem nada sobre um modelo real. Um snapshot simulado não pode ser comparado com um real.

**Parcial**

Algumas respostas planejadas estão ausentes ou sem nota. Os motivos mais comuns são:

- Solicitações falharam, esgotaram o tempo limite, foram recusadas ou tiveram a resposta cortada. Veja [Status das respostas](#response-statuses).
- A execução foi parada ou atingiu o limite de solicitações ou a parada por gasto.
- Uma resposta importada ficou vazia.
- Um texto escrito aguarda uma nota sua ou de um modelo juiz. Veja [Avaliar uma resposta](#review-an-answer).
- Um programa que o modelo escreveu foi salvo sem ser executado ou esgotou o tempo. Veja [Execução de código](#code-execution).

Uma resposta ausente nunca conta como errada. Ela fica fora da pontuação, por isso uma pontuação parcial pode parecer melhor ou pior do que seria a completa. Leia a contagem ao lado dela, como **4/6 com nota**, antes de confiar no número. Veja [Cobertura das notas](#graded-coverage).

Para encontrar as lacunas, abra o snapshot, escolha **Respostas** e depois **Sem nota**. O Modelshot não consegue fazer só as perguntas que faltam. Se houve falhas de solicitações, resolva a causa primeiro. Depois recheque sua referência de novo ou crie um novo snapshot, se ainda não tem uma referência.

**Recuperado**

O snapshot foi montado com uma execução interrompida, e todas as respostas têm nota. Você pode lê-lo e compará-lo como qualquer outro. Se faltam notas, a etiqueta é **Parcial**.

Snapshots parciais e recuperados não aparecem no [histórico de pontuações](#score-history).

No terminal, as listas e os resultados trazem as palavras `SIMULATED` e `PARTIAL` nos mesmos lugares.

### Arquivos interrompidos, danificados e duplicados

Avisos no alto da página Snapshots informam sobre arquivos que precisam de atenção. O Modelshot nunca exclui nenhum deles.

**Uma execução foi interrompida**

O aplicativo ou o computador parou durante uma execução. O arquivo indicado abaixo do aviso, que termina em `.pending`, contém todas as respostas salvas antes da parada. Só execuções com um provedor na nuvem ou com um servidor neste computador deixam um arquivo assim.

Escolha **Recuperar offline**. Isso não envia nenhuma solicitação e não custa nada. As respostas salvas viram um snapshot, que é aberto, em geral com a etiqueta **Parcial**. A primeira pergunta sem resposta recebe o status **Interrompida**, porque essa solicitação pode ter sido cobrada. As outras ficam como **Canceladas**, porque nunca foram enviadas. O arquivo original vai para a pasta `recovered` da sua [pasta de dados](#data-folder), e uma mensagem mostra onde.

Se não funcionar, uma mensagem diz por quê:

| Mensagem | O que significa |
| --- | --- |
| **Esta execução não está mais aguardando. Ela terminou ou foi recuperada em outra janela, e a lista agora está atualizada.** | Não há mais nada a fazer. |
| **Esta execução ainda está em andamento. Espere que ela termine ou pare-a.** | Ela está em andamento em outra janela ou em um terminal. |
| **Não é possível ler as respostas deste arquivo.** | Ele está danificado ou foi criado por uma versão mais nova do Modelshot. Ele fica onde está. Atualize o Modelshot ou mova o arquivo para outro lugar. |

**Snapshot inválido**

Não foi possível verificar o arquivo, por isso ele fica fora da lista e continua onde está. Ele pode estar cortado, ter sido editado à mão, ser maior que 64 MiB ou ter sido gravado por uma versão mais nova. O Modelshot também recusa um arquivo que contém uma chave de provedor definida no ambiente deste computador, isto é, uma chave guardada nas configurações do seu sistema ou terminal.

Pare o ponteiro sobre o nome do arquivo para ver o caminho completo. [Abra o arquivo](#open-a-snapshot-file) para ler o motivo exato e substitua-o por uma cópia de um backup, se você tiver uma.

**Arquivos duplicados contados uma só vez**

Dois ou mais arquivos contêm o mesmo snapshot. A lista o mostra uma vez. O número entre parênteses conta as cópias a mais. Abra a linha para ver os caminhos delas. Você pode mantê-las ou excluí-las.

**Índice indisponível. Lendo os arquivos locais diretamente.**

A lista continua funcionando, mas pode demorar mais para carregar. Seus snapshots não são afetados. Veja [Reconstruir índice](#rebuild-index).

Se você mesmo moveu ou substituiu arquivos, escolha **Reconstruir índice** em **Ferramentas** para atualizar estes avisos.

No terminal, `modelshot history` cita estes arquivos, e `modelshot recover FILE` salva as respostas de uma execução interrompida.

## Criar um snapshot

### Novo snapshot

Um snapshot é um conjunto salvo de perguntas, respostas e notas de um modelo. Nesta página você escolhe o modelo e as perguntas, e vê na hora quantas são e para onde vão.

Abra a página com **Novo snapshot** na barra lateral ou com Ctrl e N. Em um Mac, pressione Command em vez de Ctrl. Na primeira vez, **Simulação**, **Todas corretas** e **Rápido** já estão escolhidos, por isso você pode criar um snapshot sem conta, sem internet e sem custo.

O formulário tem estas partes:

- **Modelo** é quem responde. Veja [Provedor](#provider) e [Identificador do modelo](#model-identifier).
- **Benchmark** é o que será perguntado. Veja [Tamanho do benchmark](#benchmark-size).
- **Configurações avançadas** contém todo o resto. Para um primeiro snapshot, você pode deixar esta parte fechada. Veja [Configurações avançadas](#advanced-settings).
- **Revisar perguntas** mostra cada pergunta antes de ela ser feita. Com um provedor na nuvem ou um servidor local e um benchmark incluído no aplicativo, você encontra as perguntas na página seguinte. Veja [Perguntas de uma execução](#questions-in-a-run).

O painel ao lado do formulário, ou abaixo dele em uma janela estreita, resume suas escolhas.

- O número grande conta as perguntas. Uma célula preenchida é uma pergunta das que **se repetem em cada rechecagem**. Uma célula vazia é uma das que são **novas em cada rechecagem**. As respostas às perguntas repetidas podem ser comparadas uma a uma. As outras mostram se um resultado também vale para perguntas que o modelo não recebeu antes.
- Abaixo das células, você vê quem recebe as perguntas. Veja [Para onde vão os prompts](#where-prompts-go).
- Uma caixa para programas escritos pelo modelo aparece aqui com algumas escolhas. Veja [Execução de código](#code-execution).

O botão no fim do painel depende do provedor:

| Provedor | Botão | O que faz |
| --- | --- | --- |
| Simulação | **Criar snapshot** | Executa na hora, neste computador |
| Nuvem, Ollama ou Servidor local | **Revisar snapshot** | Abre a página de revisão. Nenhuma pergunta é enviada por enquanto. |
| Importação de respostas | **Preparar folha de respostas…** e **Importar respostas…** | Veja [Importação de respostas](#manual-import) |

Se o botão está cinza, uma linha perto dele diz o que falta:

- **Digite um identificador de modelo para continuar.** O nome do modelo está vazio.
- **Digite o nome de um modelo em vez de uma chave de API para continuar.** Sua chave está no campo do nome.
- **Digite o nome de um modelo para importar respostas.** A importação de respostas precisa de um nome para as respostas.
- **Corrija o problema acima para continuar.** A caixa vermelha o explica.
- Uma frase em vermelho indica uma configuração que não pode ser usada, por exemplo uma temperatura acima de 2.

Para obter suas primeiras respostas reais de um provedor na nuvem:

1. Escolha o provedor em **Nuvem** e cole sua chave em **Chave de API**. Veja [Chave de API](#api-key).
2. Escolha **Carregar modelos** e selecione um modelo da lista. Veja [Modelos de um provedor](#models-of-a-provider).
3. Mantenha **Rápido** e escolha **Revisar snapshot**.
4. Digite um número pequeno, como 2, em [Máx. de solicitações](#max-requests), dê sua autorização e comece. O snapshot fica **Parcial**, mas mostra por pouco dinheiro se a chave, o modelo e a conexão funcionam.
5. Crie um snapshot sem esse limite e use-o para as rechecagens seguintes.

Com **Ollama** ou **Servidor local**, inicie primeiro esse programa. O resto é igual, sem uma chave.

Um snapshot simulado não pode ser comparado com um real, por isso seu primeiro snapshot real começa uma linha separada. Se você tentar agendar rechecagens reais de um snapshot simulado, a página Agendamento oferece **Criar esse snapshot**. O botão abre este formulário com o provedor, o modelo e o endereço do servidor que você digitou lá. As outras configurações não são levadas.

O formulário mantém o que você preencheu enquanto o aplicativo está aberto. Uma [rechecagem](#recheck) tem um formulário próprio, e **Começar um novo** leva de lá de volta a este, como você o deixou. Para começar com as suas escolhas na próxima vez, use [Salvar como padrão](#save-defaults).

Quando a execução termina, o resultado é aberto. O arquivo fica na pasta `snapshots` da sua [pasta de dados](#data-folder). Para medir o modelo de novo mais tarde, escolha **Rechecar** no resultado. Um segundo snapshot criado por este formulário costuma receber outras perguntas, e então os dois não podem ser comparados.

No terminal, `modelshot snapshot` cria um com os seus padrões. Cada parte do formulário tem uma opção ali.

### Provedor

O provedor é o serviço ou programa que executa o modelo a que você quer fazer perguntas. Ele decide para onde suas perguntas vão e se elas podem custar dinheiro.

Se você está em dúvida, comece com **Simulação**. Ela mostra como tudo funciona e não custa nada.

Os provedores em **Nuvem** são serviços online. O formulário os marca com **pode gerar cobranças na sua conta**. Você precisa de uma conta no provedor e de uma [chave de API](#api-key).

- **Anthropic**, conhecida pelo Claude, **OpenAI**, conhecida pelo ChatGPT, e **Google Gemini** executam cada um os modelos da própria empresa.
- **OpenRouter** repassa sua solicitação a um de muitos hosts. O snapshot registra qual host respondeu, se o OpenRouter informar. O OpenRouter é o único provedor que pode informar o custo de cada solicitação, por isso só aqui você pode usar [Parar após gasto informado (USD)](#stop-after-reported-usd).

**Neste computador** reúne quatro opções que não precisam de chave de API:

- **Simulação** produz respostas predefinidas. Nenhum modelo recebe perguntas. Veja [Respostas simuladas](#simulated-responses).
- **Ollama** é um programa à parte que executa modelos no seu próprio computador. Instale-o, baixe um modelo e inicie-o primeiro. O snapshot registra o digest, uma impressão digital do arquivo do modelo, se o Ollama informar o mesmo antes e depois de uma resposta.
- **Servidor local** é qualquer outro programa neste computador que oferece um endereço no formato da OpenAI, chamado de endpoint compatível com a OpenAI. O Modelshot nunca envia uma chave a ele, por isso um servidor que exige uma não pode ser usado.
- **Importação de respostas** é para respostas que você mesmo coleta, por exemplo em uma janela de chat. Veja [Importação de respostas](#manual-import).

Pare o ponteiro sobre uma opção para ler o que ela significa. Em uma rechecagem, em um agendamento e durante uma execução, **Simulação** se chama **Simulação (offline)**. Fora dessas opções do formulário, **Servidor local** se chama **Local compatível com OpenAI**.

O Modelshot envia somente texto. Ele não ativa nenhuma ferramenta, por isso um modelo não pode pesquisar na internet nem executar programas por meio dele.

Quando você escolhe outro provedor, parte do que você preencheu sai e parte fica:

| Item | O que acontece |
| --- | --- |
| Identificador do modelo, endereço do servidor, prompt do sistema | Pertencem ao provedor para o qual você os digitou. Saem do formulário com ele e voltam quando você volta a ele, enquanto o aplicativo está aberto. |
| Chave de API | Cada provedor tem a sua. Ela não é enviada a nenhum outro e está lá de novo quando você volta. |
| Autorização para enviar e pagar, permissão para executar código | Retiradas. Você as dá de novo. |
| Benchmark, tentativas, seed, limites, temperatura e as outras configurações | Ficam. |

Um valor que fica pode não servir para o outro provedor. Uma temperatura de 1,5 é alta demais para **Anthropic**, por exemplo, e nesse caso uma frase em vermelho avisa. Se você usa um [perfil de configurações](#settings-profiles), ele também vale para o próximo provedor, com o prompt do sistema do perfil, se houver um.

As conexões com a nuvem foram testadas com respostas preparadas, não com solicitações pagas. Na sua primeira execução na nuvem, um número pequeno em [Máx. de solicitações](#max-requests) mantém pequena qualquer surpresa.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Simulação | Um dos oito | Sim | Sim |

No terminal, escreva `--provider NAME` depois de `modelshot snapshot` ou `modelshot recheck`. Os nomes são `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` e `mock`.

### Chave de API

O texto secreto que permite ao Modelshot usar sua conta em um provedor na nuvem. Quem o tem pode gastar seu dinheiro, por isso o Modelshot só o envia a esse provedor e nunca o grava em um arquivo próprio.

Você cria uma chave no site do provedor. **Obter chave**, acima do campo, abre a página certa no seu navegador. Uma chave não é sua senha, e a assinatura de um serviço de chat nem sempre inclui uma. Crie uma só para o Modelshot, para poder revogar apenas ela, e defina um limite de gastos no provedor.

Cole-a no campo **Chave de API**, que aparece assim que você escolhe um provedor na nuvem. Ele mostra pontos no lugar do texto. O campo também está no formulário de uma rechecagem ou de um agendamento e na página de revisão. Cada provedor tem sua própria chave.

O que acontece com a chave:

| Lugar | O que o Modelshot faz com a chave |
| --- | --- |
| Memória do aplicativo | Fica com ela até você escolher **Remover chave** ou fechar o Modelshot, também depois de uma execução. |
| O provedor a que ela pertence | Envia a chave por uma conexão criptografada com **Carregar modelos**, com Enter no campo da chave do formulário e com cada solicitação de uma execução que você autorizou. Com **OpenRouter**, também para perguntar o custo de uma solicitação. |
| Qualquer outro provedor ou um servidor neste computador | Nunca a envia para lá. |
| Snapshots, relatórios, preferências, modelos e perfis salvos | Nunca a grava ali. |
| Cofre de senhas do seu sistema | Só se você marcar uma caixa. Veja [Guardar uma chave](#remember-a-key). |

Digitar ou colar uma chave não envia nada. Se você a mudar ou remover, precisará autorizar uma execução de novo. Um agendamento faz uma cópia própria da chave quando começa e a mantém na memória até terminar, mesmo que você remova a chave do campo. As cópias na área de transferência estão fora do controle do Modelshot.

Você também pode definir uma variável de ambiente antes de iniciar o Modelshot. É um valor com nome que o seu sistema passa aos programas. Nesse caso, o campo diz, por exemplo, **Usando OPENAI_API_KEY do ambiente**. Um valor com um espaço no meio, ou que começa como a chave de outro provedor, nunca é usado, e a linha abaixo do campo avisa.

| Provedor | Variável de ambiente |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Uma chave no campo prevalece sobre a variável. Se você mudar uma variável, reinicie o Modelshot. Ele não lê arquivos `.env`.

A linha abaixo do campo diz qual é a situação:

- **Mantida na memória até você fechar o Modelshot.** A chave ainda não foi testada. A linha também aparece enquanto o campo está vazio.
- **Anthropic aceitou esta chave.** O provedor enviou a lista de modelos. Isso não prova que sua conta tem saldo.
- **Sua chave salva. Ela é enviada somente a este provedor.** A chave vem do cofre de senhas do seu sistema.
- **Esta chave não está inteira. Copie-a de novo, sem espaços.** Ela tem menos de 8 caracteres ou contém um espaço.
- **Isto parece uma chave Anthropic, não OpenAI.** Escolha o outro provedor ou cole a outra chave.
- **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** O provedor a recusou.

Uma execução é encerrada na hora se o provedor recusa a chave com o número `HTTP 401` ou `HTTP 403`, e as perguntas restantes aparecem com o status **Não enviada**. O primeiro número costuma significar uma chave errada ou revogada, e o segundo, a falta de uma permissão. O Google responde com `HTTP 400 API_KEY_INVALID`, e a execução também é encerrada. Um provedor pode ainda recusar a chave com outro número, e nesse caso a execução é encerrada depois de três falhas.

> Cole uma chave somente neste campo. Não a digite como identificador de modelo nem em um prompt do sistema, porque eles são salvos no snapshot. O Modelshot se recusa a salvar um texto que contém uma chave que ele conhece, mas não consegue reconhecer todas as chaves.

Se uma resposta repete sua chave, o Modelshot descarta a resposta e encerra a execução. Veja também [As solicitações falham](#requests-fail).

No terminal, uma execução usa a chave da variável de ambiente do provedor ou, se não houver, a que você salvou. `modelshot snapshot --key-from ask` pede uma chave e a esquece no fim.

### Guardar uma chave

Mantém uma chave de API depois que você fecha o Modelshot, para não precisar colá-la de novo. Ela vai para o cofre de senhas do seu sistema, nunca para um arquivo do Modelshot, e somente se você pedir.

Cole uma chave primeiro. Depois marque **Salvar esta chave com segurança no GNOME Keyring** abaixo do campo. No Windows, a caixa diz **Salvar esta chave com segurança no Gerenciador de Credenciais do Windows**. Ela fica desmarcada até você marcá-la, e cada provedor tem a sua. A página de revisão mostra a chave sem esta caixa. Na próxima vez que for aberto, o Modelshot lê a chave e a coloca no campo, onde ela prevalece sobre uma variável de ambiente. Enquanto nenhuma caixa está marcada, o Modelshot não abre o cofre de senhas.

| Sistema | Onde a chave fica guardada |
| --- | --- |
| Linux | No GNOME Keyring, se ele está configurado, em execução e tem uma senha. O Modelshot recusa qualquer outro cofre, como KWallet ou KeePassXC, porque não consegue verificar como eles gravam os arquivos. |
| Windows | No Gerenciador de Credenciais do Windows, somente para este computador. Ela não acompanha uma conta corporativa. |
| macOS | Em lugar nenhum. A caixa não aparece. Um Mac vincula uma chave salva à assinatura do programa. A assinatura do Modelshot muda a cada versão, por isso cada atualização poderia pedir sua senha de novo. |

Sem a caixa, cole a chave uma vez cada vez que abrir o aplicativo ou defina uma variável de ambiente. Veja [Chave de API](#api-key).

O cofre mantém a chave criptografada. Quem obtiver seu disco, um backup ou uma cópia dos seus arquivos não consegue lê-la sem a sua senha. Ela está tão segura quanto essa senha, que costuma ser a que você usa para entrar no computador. No Windows, uma conta sem senha não protege a chave, e o Modelshot não tem como perceber isso.

O cofre não protege a chave de um programa executado na sua própria conta, porque um programa assim pode pedi-la ao cofre como o Modelshot faz. Também não a protege de um administrador do computador.

> Deixe a caixa desmarcada em uma conta que você compartilha com outras pessoas.

No Linux, o Modelshot testa o cofre antes de cada salvamento. Primeiro ele salva um valor inventado, examina os arquivos do cofre e exclui o valor. A chave só é salva em seguida se um arquivo criptografado foi gravado e se não é possível ler o valor nele. Na sua lista de senhas, o item se chama `Modelshot: Anthropic API key`, ou o mesmo com outro provedor.

Para excluir uma chave salva:

- Desmarque a caixa. A cópia salva é excluída, e a chave no campo funciona até você fechar o Modelshot.
- Escolha **Remover e excluir** ao lado do campo. Isso também esvazia o campo.

O que você pode ver abaixo da caixa:

- **Opcional. Sem isso, o Modelshot esquece a chave ao ser fechado.** A caixa está desmarcada, e nada é salvo.
- **Salva e criptografada. Desmarque a caixa para excluí-la.** O cofre tem a chave que está no campo.
- **Uma chave anterior ainda está salva. Marque a caixa para substituí-la.** Você digitou outra chave. **Usar** traz de volta a que está salva, e **Excluir** a exclui.
- **Sua chave está salva. O cofre de senhas está bloqueado.** Escolha **Desbloquear**. O sistema pode pedir sua senha. O Modelshot nunca abre um cofre bloqueado por conta própria.
- **Nenhum cofre de senhas responde neste computador, por isso a chave não foi salva.** Outras frases que terminam assim dão outro motivo. A chave funciona até você fechar o Modelshot, e nada foi salvo.
- **Seu cofre de senhas não tem senha, por isso guardaria a chave como texto legível. A chave não foi salva.** Defina uma senha para o cofre e marque a caixa de novo.
- **Nada indica que seu cofre de senhas criptografaria a chave, por isso ela não foi salva. O Modelshot só consegue verificar o GNOME Keyring.** Você provavelmente usa outro cofre.
- **Seu cofre de senhas não tem mais senha, por isso o arquivo dele mostra esta chave. Desmarque a caixa para excluí-la.** A senha foi removida depois. Considere também trocar a chave no seu provedor.
- **Não foi possível excluir a cópia salva.** O resto da frase diz onde excluí-la à mão.

O arquivo `kept-keys.json` na sua [pasta de dados](#data-folder) lista os provedores para os quais você marcou a caixa. Ele não contém nenhuma chave.

No terminal, `modelshot key save PROVIDER` guarda uma chave no mesmo lugar, `modelshot key list` mostra quais estão guardadas e `modelshot key forget PROVIDER` exclui uma delas.

### Identificador do modelo

O nome exato pelo qual seu provedor conhece o modelo. O Modelshot o envia com cada pergunta e o salva com as respostas.

Você pode digitá-lo ou escolhê-lo na lista que o provedor envia. Veja [Modelos de um provedor](#models-of-a-provider). O nome que aparece em uma janela de chat costuma ser outro.

- **OpenRouter** usa nomes no formato `VENDOR/MODEL`.
- **Google Gemini** precisa só do nome, sem `models/` na frente.
- **Ollama** e **Servidor local** usam os nomes dos modelos que você instalou ali.
- **Importação de respostas** chama o campo de **Nome do modelo**. Qualquer nome serve.

Em uma rechecagem ou em um agendamento, o nome do snapshot anterior já vem preenchido. **Trocar modelo** abre o campo.

Sem a lista, o Modelshot não verifica o nome antes de uma execução. Um nome errado costuma levar ao status **Erro do provedor**, e a execução é encerrada depois de três falhas iguais. Com a lista, um nome que não está nela mostra **Fora da lista do provedor OpenAI. É enviado exatamente como foi digitado.** Você pode usá-lo mesmo assim.

Alguns nomes são apelidos que um provedor pode passar para um modelo mais novo a qualquer momento. Por isso o Modelshot também registra o nome e a versão que uma resposta informa. Veja [Modelo e configuração](#model-and-configuration).

Para usar o mesmo modelo de novo sem digitar, escolha **Salvar este modelo** abaixo do campo. Veja [Modelos salvos](#saved-models).

> Nunca digite uma chave de API aqui, porque o nome é enviado e salvo com o snapshot. Um texto que começa como uma chave conhecida é recusado com **Isto parece uma chave de API.** O Modelshot não consegue reconhecer todas as chaves.

Um nome que não pode ser usado mostra **Não é um identificador de modelo. É longo demais ou tem um caractere invisível.** ou, com o Google, **Não é um identificador de modelo do Google Gemini.** com a forma de corrigi-lo.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio | De 1 a 256 bytes, mais ou menos o mesmo número de letras | Sim | Sim |

No terminal, escreva-o depois de `--model`, como em `modelshot snapshot --provider ollama --model llama3.2`.

### Modelos de um provedor

Pergunta ao seu provedor quais modelos você pode usar e permite escolher um, para você não precisar saber o nome exato. Nenhuma pergunta de um benchmark é enviada para isso.

Escolha **Carregar modelos** ao lado do identificador do modelo. Com um provedor na nuvem, você precisa antes de uma [chave de API](#api-key), e esta solicitação envia a chave a esse provedor. Pressionar Enter no campo da chave faz o mesmo. O Modelshot nunca pede a lista por conta própria, nem enquanto você digita nem quando você abre uma página. **Cancelar** deixa de esperar, e **Atualizar** pede de novo.

A lista se abre abaixo ou acima do campo. Digite uma parte do nome para encurtá-la, percorra-a com as setas e pressione Enter, ou clique em uma linha. A seta à direita do campo a abre de novo. Nada é escolhido por você.

O que uma linha da lista e a linha abaixo do campo podem dizer depende do provedor:

| Provedor | O que mostra além do identificador |
| --- | --- |
| Anthropic | Nome, data de lançamento, tokens de entrada, data de desativação |
| OpenAI | Data de lançamento, data de desativação |
| Google Gemini | Nome, tokens de entrada |
| OpenRouter | Nome, data de lançamento, tokens de entrada, data de desativação |
| Ollama e Servidor local | Só o identificador |

Cada detalhe só aparece se o provedor o informar. Os tokens de entrada são o máximo de texto que o modelo consegue ler de uma vez. **Obsoleto** ou uma data de desativação significa que o provedor planeja remover o modelo, e então uma rechecagem posterior pode falhar. Escolha outro se quiser acompanhá-lo por muito tempo.

Quando o provedor informa datas, os modelos mais novos vêm primeiro. Modelos que provavelmente não respondem a uma pergunta única em texto ficam no fim, em **Outros usos, como imagens, áudio ou lotes**. A lista tem no máximo 5.000 itens. Se ela for mais longa, você ainda pode digitar o nome exato de qualquer outro modelo.

A solicitação não conta para [Máx. de solicitações](#max-requests). Os provedores não dizem se ela é gratuita. A lista fica só na memória e não faz parte de um snapshot. Se você editar a chave ou o endereço do servidor, ela é descartada.

Se não funcionar:

- **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** Corrija a chave.
- **OpenAI não permite que esta chave liste modelos. Você ainda pode digitar o ID exato.** A chave ainda pode servir para as perguntas.
- **OpenAI está limitando as solicitações. Espere um momento e tente de novo.**
- **Não foi possível acessar o provedor OpenAI. Verifique a conexão com a internet e tente de novo.**
- **OpenAI não respondeu a tempo. Tente de novo.** O Modelshot espera 20 segundos por um provedor na nuvem e 5 segundos por um servidor local.
- **Nada responde em** e um endereço significam que seu servidor local não está em execução ou usa outro endereço. Veja [Endereço do servidor](#server-address).
- **Seu servidor local pede uma chave, e o Modelshot não envia nenhuma a servidores locais.** Desative essa exigência no servidor.

Estas listas foram testadas com servidores simulados, não com contas reais.

No terminal, `modelshot models --provider PROVIDER` mostra a mesma lista.

### Modelos salvos

Uma lista dos modelos que você usa com frequência, guardada neste computador. Ao escolher um, o provedor, o identificador exato e o endereço do servidor são preenchidos, e você não precisa digitá-los de novo.

Digite um modelo no formulário e depois escolha **Salvar este modelo** abaixo do identificador. A linha passa a dizer **Salvo neste computador**, e **Editar…** ao lado abre o item. Você pode salvar modelos de qualquer provedor, exceto **Simulação**. Nenhuma chave é salva.

Quando você tem um, uma lista aparece acima dos provedores. Ela mostra o modelo salvo que está no formulário ou diz **Escolha um modelo salvo**. Uma escolha ali não envia nada. Ela muda o provedor, o identificador e o endereço do servidor, e retira sua autorização, por isso você revisa a execução de novo. O benchmark, a seed e as configurações ficam. Um prompt do sistema que você digitou para outro provedor não vem junto.

**Gerenciar…** ao lado da lista abre a janela **Modelos salvos**. Você também chega a ela pela [pesquisa](#find-anything).

- **Usar** coloca o modelo no formulário. O que já está lá aparece marcado com **No formulário**.
- **Editar** abre o item. **Apelido (opcional)** é um nome curto à sua escolha, com no máximo 80 caracteres. A lista passa a mostrá-lo antes do identificador. Termine com **Salvar alterações**.
- O X exclui o item na hora, sem perguntar. **Desfazer** o traz de volta até você fazer outra coisa ou fechar a janela.

Você pode guardar até 200 modelos. Editar ou excluir um deles não muda nenhum snapshot.

- **Este modelo já está salvo.** O mesmo provedor, identificador e endereço estão na lista.
- **Outro modelo deste provedor tem o mesmo apelido.** Escolha outro apelido.
- **Este item foi alterado em outro lugar nesse meio-tempo. Veja a lista de novo.** Um segundo Modelshot o mudou antes.

Os itens ficam no arquivo `saved.json` da sua [pasta de dados](#data-folder), como texto legível. Ele também contém seus [perfis de configurações](#settings-profiles). A linha de comando usa o mesmo arquivo.

Se o arquivo está danificado, você vê **Não é possível ler os modelos e perfis salvos.** Todo o resto funciona, e nada é gravado por cima do arquivo. **Detalhes** explica o problema. **Manter arquivo antigo e recomeçar** move o arquivo para uma pasta cujo nome começa com `saved-before-reset-` e inicia uma lista vazia.

No terminal, `modelshot saved model list` os mostra, e `modelshot snapshot --saved-model NAME` usa um deles.

### Respostas simuladas

Escolhe quais respostas predefinidas a simulação dá. Nenhum modelo recebe perguntas, por isso as pontuações mostram como o aplicativo funciona e nada mais.

- **Todas corretas** dá a resposta esperada a todas as perguntas.
- **Algumas incorretas** dá uma resposta errada à primeira e à terceira de cada seis perguntas. Com **Rápido**, 4 de 12 respostas estão erradas, e as duas pontuações são 66,7%.
- **Algumas indisponíveis** não dá resposta às duas primeiras de cada seis perguntas. Elas recebem os status **Tempo esgotado** e **Limite do provedor**. A pontuação das respostas restantes ainda é 100%, mas o snapshot é **Parcial**. Isso mostra por que você deve ler o número de respostas com nota ao lado de uma pontuação.

Para ver uma comparação completa, crie um snapshot com **Todas corretas**, escolha **Rechecar** no resultado e crie outro com **Algumas incorretas**. Você encontra a opção em **Trocar modelo**.

Dois tipos de [perguntas extras](#extra-tasks) não recebem nota no começo, mesmo com **Todas corretas**. Eles precisam de uma pessoa ou de um contêiner.

Todo snapshot desse tipo traz a etiqueta **Simulação** e não pode ser comparado com um real. Os detalhes dele, os relatórios e a linha de comando chamam as três opções de `perfect`, `regressed` e `flaky`.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Todas corretas | Uma das três | Sim | Sim |

No terminal, use `modelshot snapshot --model mock:perfect`, `mock:regressed` ou `mock:flaky`.

### Tamanho do benchmark

Decide quantas perguntas o modelo recebe. Mais perguntas levam mais tempo e custam mais com um provedor pago, e deixam uma mudança pequena mais fácil de distinguir do acaso.

| Opção | Perguntas | Entrada, aproximada |
| --- | --- | --- |
| **Rápido** | 6 repetidas e 6 novas | 6.000 tokens |
| **Normal** | 25 repetidas e 25 novas | 39.000 tokens |
| **Aprofundado** | 50 repetidas e 50 novas | 98.000 tokens |

As perguntas repetidas voltam em cada rechecagem, e as novas são diferentes a cada vez. Um token é um pedaço de uma palavra, a unidade que os provedores contam. A estimativa supõe quatro letras por token. Ela vale para a dificuldade mista e uma tentativa, sem as respostas. As [perguntas extras](#extra-tasks) aumentam o número mostrado na opção.

Use **Rápido** para verificar se uma conexão funciona, e um tamanho maior para acompanhar um modelo com o tempo. Com perguntas suficientes, uma comparação também mostra uma faixa de incerteza. Com a dificuldade **Mista**, **Normal** pode mostrá-la para as perguntas repetidas, e **Aprofundado** também para as novas. **Rápido** não mostra nenhuma. Veja [Quanta certeza há em uma comparação](#how-sure-a-comparison-is).

Escolha antes do seu primeiro snapshot. Uma [rechecagem](#recheck) mantém o tamanho e as perguntas repetidas, para que os dois possam ser comparados.

**Seu próprio** faz suas próprias perguntas no lugar das incluídas. A opção abre uma lista:

- Todos os benchmarks da [sua biblioteca](#your-library), com a versão e o número de perguntas. Se dois parecessem iguais, cada um também mostra o que só ele tem, como o autor ou os termos. Escolha um para usá-lo.
- **Escrever novo benchmark** leva à página Benchmarks. Veja [Novo benchmark](#new-benchmark).
- **Escolher arquivo…** aceita um arquivo de benchmark de qualquer pasta. O nome dele termina em `.modelshot-pack`. Isso não o adiciona à sua biblioteca.

A opção passa a mostrar o nome e o número de perguntas, e uma linha abaixo diz **Escolha um tamanho incluído no aplicativo para deixar de usar este benchmark.** Se as perguntas dele têm várias variantes, a linha também diz isso. Veja [Variantes de uma pergunta](#several-versions-of-a-question). [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) e [Salvar como padrão](#save-defaults) só valem para os tamanhos incluídos no aplicativo e desaparecem. **Revisar perguntas** no formulário mostra todas as perguntas do arquivo, com qualquer provedor.

O Modelshot lê o arquivo quando você o escolhe. Se você mudar o arquivo depois, escolha-o de novo.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Rápido | Um tamanho incluído no aplicativo ou seu próprio benchmark | Só um tamanho incluído no aplicativo | Sim |

No terminal, use `modelshot snapshot --preset quick`, `standard` ou `thorough`. `--pack NAME` usa um benchmark seu.

### Configurações avançadas

As configurações atrás desta linha têm bons padrões, por isso um primeiro snapshot não precisa de nenhuma. Abra a linha para adicionar perguntas mais longas, fazer cada pergunta mais de uma vez ou mudar o que é enviado com todas elas.

O que você vê depende do provedor e do benchmark:

| Opção | Aparece com |
| --- | --- |
| [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) | Um novo snapshot com um benchmark incluído no aplicativo |
| [Tentativas por pergunta](#attempts-per-task) | Um novo snapshot |
| [Seed](#seed) | Um novo snapshot, ou uma rechecagem, como **Seed das novas**, a não ser que as perguntas do benchmark sejam fixas |
| [Endereço do servidor](#server-address) | Ollama e Servidor local |
| [Perfil de configurações](#settings-profiles), [Limite de tokens de saída](#output-token-cap), [Reenvios](#retries), [Tempo limite](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt do sistema](#system-prompt) | Provedores na nuvem, Ollama e Servidor local |
| [Esforço de raciocínio](#reasoning-effort) | OpenAI, OpenRouter e Servidor local |
| [Salvar como padrão](#save-defaults) | Um novo snapshot com um benchmark incluído no aplicativo |

Um agendamento repete as perguntas da referência dele, por isso só oferece as configurações das solicitações. A linha não aparece quando nenhuma dessas opções se aplica.

Em um campo de número, use os botões de menos e mais, clique nele para digitar um valor ou arraste-o. Um campo de texto com contorno vermelho contém um valor que não pode ser usado.

Uma linha fechada pode esconder um valor errado. Nesse caso, o botão fica cinza, e uma mensagem em vermelho perto dele diz o que está errado, por exemplo **A temperatura precisa estar entre 0 e 2.** Abra a linha para corrigi-lo.

No terminal, nada fica escondido. `modelshot snapshot --help` mostra todas as configurações.

### Perguntas extras

Adiciona perguntas mais longas a um benchmark incluído no aplicativo. Cada tipo acrescenta duas perguntas, uma que se repete em cada rechecagem e uma que é diferente a cada vez.

- **Texto avaliado por critérios** pede uma explicação curta com base em uma norma inventada de uma empresa e vale 3 pontos. Uma pessoa ou um segundo modelo precisa dar a nota. Até lá, aparece **Aguarda a avaliação dos critérios por uma pessoa ou por um modelo juiz.** Veja [Avaliar uma resposta](#review-an-answer).
- **Programa em Rust** pede um programa completo na linguagem Rust e vale 31 pontos. O Modelshot só dá nota a ele se você permitir que o programa seja executado em um contêiner. Veja [Execução de código](#code-execution).
- **Reparo em vários arquivos** mostra três arquivos pequenos em Rust com dois erros, pede os reparos e os resultados e vale 6 pontos. O Modelshot dá a nota na hora e não executa código.

Uma resposta sem nota deixa o snapshot **Parcial** e fora do [histórico de pontuações](#score-history), mesmo que você a avalie depois. Adicione as duas primeiras só se pretende dar nota a elas.

Uma pergunta extra com nota também retira a faixa de incerteza da pontuação das novas, porque não há uma segunda pergunta do mesmo tipo.

Com a dificuldade **Mista**, todas elas são de nível 1 em **Rápido**, de nível 2 em **Normal** e de nível 3 em **Aprofundado**. Uma [dificuldade](#difficulty) fixa também vale para elas.

Na lista de perguntas, elas se chamam **Explicação com base no texto**, **Entrada padrão em Rust** e **Reparo de repositório em Rust**. Na pontuação, cada uma conta como uma pergunta, não importa quantos pontos valha.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Todas desativadas | Ativada ou desativada, cada uma | Sim | Sim |

No terminal, adicione `--code`, `--writing` ou `--repository` a `modelshot snapshot`.

### Dificuldade

Define quão difíceis são as perguntas de um benchmark incluído no aplicativo, de 1 a 3. Níveis mais altos usam listas mais longas, mais regras e documentos maiores.

- **Mista** alterna os três níveis. **Rápido** tem então duas perguntas de cada nível entre as repetidas e duas entre as novas. Mantenha esta opção se não tiver motivo para outra.
- **1** é curto. Todas as perguntas de **Rápido** juntas têm cerca de 1.400 tokens.
- **2** fica no meio, com cerca de 5.900 tokens.
- **3** contém textos longos em que é preciso procurar. Todas as perguntas de **Rápido** juntas têm cerca de 26.000 tokens, e uma só pode ter 12.000. Isso leva mais tempo, custa mais com um provedor pago e precisa caber no que seu modelo consegue ler de uma vez.

Escolha um nível fixo se um modelo acerta tudo com **Mista** ou quase nada. Uma pontuação que é sempre 100% ou 0% não pode mostrar uma mudança.

Os níveis são graus na forma como as perguntas são construídas. Ninguém mediu quão difíceis elas são para pessoas ou modelos. O nível 3 não é três vezes mais difícil que o nível 1.

Uma [rechecagem](#recheck) mantém a dificuldade. Snapshots com dificuldades diferentes não podem ser comparados.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Mista | Mista, 1, 2 ou 3 | Não | Sim |

No terminal, use `modelshot snapshot --difficulty 2`.

### Tentativas por pergunta

Quantas vezes o modelo responde a cada pergunta em uma execução. Várias tentativas mostram se ele dá a mesma resposta todas as vezes.

Um modelo pode responder à mesma pergunta de duas formas diferentes. Com uma só tentativa, você não consegue distinguir um erro constante de um erro por azar. Com várias, a pontuação de uma pergunta é a média das tentativas com nota, e os resultados mostram a amplitude por pergunta. Veja [Pontuação por habilidade](#scores-by-skill).

O número multiplica as solicitações, o tempo e o custo possível. **Rápido** com 3 tentativas envia 36 solicitações em vez de 12. O painel diz então **3 tentativas por pergunta, 36 no total.**

Cada tentativa é uma solicitação separada. O modelo não vê as respostas que deu antes.

Uma tentativa basta para uma primeira olhada. É também a única configuração com que uma comparação mostra o teste exato. Uma rechecagem mantém o número, porque snapshots com números diferentes não podem ser comparados.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 1 | De 1 a 10 | Sim | Sim |

No terminal, use `modelshot snapshot --repeats 3`.

### Seed

Um número que decide quais perguntas são geradas. O mesmo número gera as mesmas perguntas de novo, e outro número gera perguntas diferentes.

Deixe o campo vazio. Ele mostra então **Automática**, e a data e a hora atuais viram a seed.

Digite um número se outra pessoa precisa receber exatamente as suas perguntas ou se você quer testar dois modelos com as mesmas. Por exemplo, `42` sempre gera as mesmas perguntas com o mesmo tamanho, as mesmas perguntas extras e a mesma dificuldade, desde que a versão do gerador de perguntas seja a mesma.

A seed nunca chega ao modelo, e ela não faz as respostas se repetirem.

Em uma rechecagem, o campo se chama **Seed das novas**. Ela escolhe só as perguntas novas, porque as repetidas continuam como estão. Se o seu número repetir uma pergunta anterior, o Modelshot usa outro. Uma mensagem que começa com **A seed das novas** cita o seu número e o que foi usado.

Um benchmark seu em que cada pergunta tem uma só variante não tem seed. Todo snapshot mostra as próprias seeds em [Modelo e configuração](#model-and-configuration).

Se o texto não pode ser usado, o campo ganha um contorno vermelho e o painel mostra **A seed precisa ser um número inteiro de 0 a 18446744073709551615.** Corrija o número ou esvazie o campo.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Automática | Vazio, ou um número inteiro de 0 a 18446744073709551615 | Não | Sim |

No terminal, use `modelshot snapshot --seed 42`.

### Perfis de configurações

Um perfil guarda um conjunto de limites e configurações de geração com um nome. Com uma só escolha, você faz perguntas a qualquer modelo com as mesmas configurações, sem digitar cada valor à mão.

Um perfil contém estes valores:

- [Limite de tokens de saída](#output-token-cap), [Máx. de solicitações](#max-requests), [Reenvios](#retries) e [Tempo limite](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) e [Esforço de raciocínio](#reasoning-effort)
- um [prompt do sistema](#system-prompt), se você incluir um

Ele não contém o modelo, o endereço do servidor, o benchmark, as tentativas, a seed, a parada por gasto, uma chave nem nenhuma permissão.

Para criar um, defina os valores no formulário e escolha **Salvar como perfil…** em **Configurações avançadas**. A janela abre com os valores do formulário. Digite um **Nome do perfil** com no máximo 80 caracteres, confira os valores e escolha **Salvar perfil**. Um campo que você esvazia mantém o padrão mostrado nele. **Incluir um prompt do sistema** começa desativado. Se você o ativar, o texto é enviado com todas as solicitações que usam o perfil e salvo em cada snapshot, por isso nunca coloque uma chave nele.

Para usar um perfil, escolha-o na lista **Perfil de configurações**. Ele define todos os valores que contém, e o que ele deixa de fora volta ao padrão. Há duas exceções. Um prompt do sistema que você digitou fica, a não ser que o perfil traga o próprio, e [Parar após gasto informado (USD)](#stop-after-reported-usd) também fica. Sua autorização é retirada, e nada é enviado.

A lista mostra o que está no formulário:

- **Configurações padrão** significa que todos os valores estão no padrão. Escolha esta opção para voltar a ele.
- **Suas configurações** significa que você mudou valores sem um perfil.
- Um nome significa esse perfil. Se você mudar um valor depois, o nome é seguido de **alterado**.

As linhas abaixo da lista dizem o que a escolha faz, por exemplo **Parcial: faz no máximo 5 das 12 perguntas e tentativas planejadas.** ou **Anthropic não aceita esforço de raciocínio, por isso essa configuração fica de fora.** Leia-as, porque um perfil também pode retirar ou aumentar um limite que você definiu.

**Gerenciar…** abre a janela **Perfis de configurações**. Você também chega a ela pela [pesquisa](#find-anything). **Novo perfil** começa um com os campos vazios. Selecione um perfil para ver os valores dele. **Usar este perfil** os coloca no formulário, e **Editar**, **Duplicar** e **Excluir** fazem o que dizem. **Desfazer** traz de volta um perfil excluído até você fazer outra coisa ou fechar a janela. Se você editar um perfil que está em uso, o formulário acompanha a mudança.

Você pode guardar até 200 perfis. Eles ficam no arquivo `saved.json` da sua [pasta de dados](#data-folder), como texto legível. A linha de comando usa os mesmos perfis. [Salvar como padrão](#save-defaults) não guarda qual perfil você usou. **Simulação** e **Importação de respostas** não enviam solicitações, por isso um perfil não muda nada nesses casos.

No terminal, `modelshot saved profile list` os mostra, e `modelshot snapshot --saved-profile NAME` usa um deles.

### Endereço do servidor

Diz ao Modelshot em que endereço seu servidor local de modelos responde. Você só precisa disto se o servidor não usa o endereço habitual neste computador.

O campo **Endereço do servidor neste computador** aparece com **Ollama** e **Servidor local**. Deixe-o vazio se o endereço em cinza dentro dele está certo:

- `http://127.0.0.1:11434` para o Ollama
- `http://127.0.0.1:8080` para o Servidor local

O número no fim é a porta, que funciona como o número de uma casa. O servidor costuma mostrar a porta quando inicia. Se o seu mostra 1234, digite `http://127.0.0.1:1234`.

Três formatos são permitidos. Substitua `PORT` por um número de 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Deixe de fora qualquer caminho, como `/v1`, e a barra no fim. O Modelshot acrescenta o resto. Um endereço em outro computador ou na internet é recusado, e `https` também. Uma mensagem que começa com **O endereço do servidor precisa ser http://** mostra nesse caso um exemplo certo.

Para conferir o endereço, escolha **Carregar modelos**. Se uma lista aparece, o servidor responde. Veja [Modelos de um provedor](#models-of-a-provider).

O endereço pertence ao provedor dele. Se você escolher outro provedor, o endereço sai do formulário e volta quando você retorna.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| O endereço habitual | Um endereço neste computador | Sim | Só se você digitar um |

No terminal, use `modelshot snapshot --endpoint URL`.

### Limite de tokens de saída

A resposta mais longa que o modelo pode dar a uma pergunta, contada em tokens. Limita quanto cada resposta pode custar e corta uma resposta que se estende demais.

Um token é uma palavra ou um pedaço dela. Em inglês são cerca de quatro letras, por isso 512 tokens são cerca de 2.000 letras. A maioria das respostas aqui é bem mais curta.

Uma resposta que atinge o limite recebe o status **Cortada**. O Modelshot guarda o texto, mas não lhe dá nota.

Aumente o limite se você vir esse status. Isso acontece com frequência com modelos que raciocinam antes de responder, porque muitos provedores contam o raciocínio oculto como saída. Um modelo assim pode gastar o limite inteiro e não devolver nenhum texto. Nesse caso, tente 4.096.

Um limite mais alto também aumenta o máximo que uma execução pode custar. A página de revisão mostra o limite multiplicado pelo número de solicitações como **tokens de saída no máximo**.

Os botões mudam o valor de 128 em 128.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 512 | De 1 a 32.768 | Sim | Sim |

No terminal, use `modelshot snapshot --max-output-tokens 2048`.

### Reenvios

Quantas vezes o Modelshot pode fazer a mesma pergunta de novo depois de uma falha temporária. Ele nunca repete uma pergunta porque a resposta estava errada.

Um reenvio, isto é, a mesma solicitação enviada de novo após uma falha, acontece depois de uma conexão perdida, de um tempo esgotado, de um aviso de que você enviou solicitações demais ou de um erro interno do servidor. O primeiro espera meio segundo, o segundo espera um segundo e o terceiro, dois segundos. Se o provedor pede uma pausa mais longa, o Modelshot espera esse tempo. Uma pausa de mais de 30 segundos, ou mais longa que seu [tempo limite](#timeout), encerra a execução.

Use 1 ou 2 com uma conexão ou um provedor que falha de vez em quando. Mantenha 0 se prefere uma resposta ausente a uma segunda solicitação. O resultado mostra quantos reenvios foram usados.

> Uma solicitação que falhou ainda pode ser cobrada, e cada reenvio também.

Os reenvios também contam para [Máx. de solicitações](#max-requests).

Depois de três falhas iguais seguidas, somando todas as perguntas, a execução é encerrada, e as restantes aparecem com o status **Não enviada**. Os reenvios também contam. Uma resposta inválida, recusada ou cortada não conta. Com 2 ou 3 reenvios, uma só pergunta que continua falhando da mesma forma encerra a execução.

Um valor em [Parar após gasto informado (USD)](#stop-after-reported-usd) desativa os reenvios.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 0 | De 0 a 3 | Não | Sim |

No terminal, use `modelshot snapshot --retries 2`.

### Tempo limite

Quantos segundos o Modelshot espera por uma resposta. Uma resposta que demora mais se perde e conta como ausente, não como errada.

O campo se chama **Tempo limite (s)**. O Modelshot pede a resposta inteira de uma só vez, por isso ela costuma começar a chegar só quando está completa. Se nada começou a chegar quando o tempo acaba, ou se a resposta começa a chegar e depois se interrompe por esse mesmo tempo, o status é **Tempo esgotado**. Um provedor também pode informar um tempo esgotado do lado dele.

Aumente o valor para um modelo local lento ou para um modelo que raciocina por muito tempo antes de responder. Se várias respostas têm o status **Tempo esgotado**, tente 300. Um modelo no seu próprio computador também pode precisar de mais tempo na primeira pergunta, enquanto é carregado.

Um tempo limite longo faz uma execução com uma conexão morta durar mais. Depois de três tempos esgotados seguidos, a execução é encerrada.

Um provedor pode terminar e cobrar uma resposta que você já não está esperando.

Os botões mudam o valor de 10 em 10.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 90 | De 1 a 900 segundos | Não | Sim |

No terminal, use `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controla quanto um modelo varia as palavras. Valores baixos deixam as respostas à mesma pergunta mais parecidas, e valores altos as deixam mais variadas.

Deixe o campo vazio. Ele mostra então **Padrão**, o Modelshot não envia nenhuma temperatura, e o provedor decide. É o certo se você quer ver o modelo como a maioria das pessoas o usa.

Digite `0` se quer que as respostas variem tão pouco quanto o modelo permite. Isso não é uma garantia. Muitos modelos ainda podem responder de formas diferentes com 0.

Alguns modelos recusam uma temperatura. Nesse caso, as solicitações falham com **Erro do provedor**. O Modelshot nunca muda o valor por conta própria para evitar isso. Esvazie o campo e execute de novo.

Mantenha o mesmo valor nos snapshots que quer comparar. Uma mudança de temperatura pode mudar a pontuação sem que nada mude no modelo.

Use um ponto para os decimais, como em `0.7`. Um valor que não pode ser usado mostra uma destas mensagens:

- **A temperatura precisa ser um número de 0 a 2.**
- **A temperatura precisa estar entre 0 e 2.**
- **A Anthropic aceita uma temperatura entre 0 e 1.**

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviada | De 0 a 2, com Anthropic de 0 a 1 | Não | Sim |

No terminal, use `modelshot snapshot --temperature 0`.

### Top p

Limita um modelo às palavras mais prováveis dele. Um valor baixo elimina palavras incomuns, e 1 permite todas.

A cada passo, um modelo tem uma lista de palavras que podem vir em seguida, cada uma com uma probabilidade. Com `0.9`, ele escolhe só entre as palavras mais prováveis que, juntas, somam 90%.

Deixe o campo vazio. Ele mostra então **Padrão**, o Modelshot não envia nenhum valor, e o provedor decide.

Se você quer influenciar quanto as respostas variam, mude a [Temperatura](#temperature) ou este valor, mas não os dois. Senão, você não consegue saber qual deles teve efeito. Alguns modelos recusam um dos dois ou os dois juntos, e então as solicitações falham.

Mantenha o mesmo valor nos snapshots que quer comparar.

Use um ponto para os decimais. Qualquer outra coisa mostra **O top p precisa ser um número de 0 a 1.** ou **O top p precisa estar entre 0 e 1.**

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviado | De 0 a 1 | Não | Sim |

No terminal, use `modelshot snapshot --top-p 0.9`.

### Esforço de raciocínio

Diz a alguns modelos quanto tempo pensar antes de responder. Mais esforço pode resolver perguntas mais difíceis, mas leva mais tempo e costuma usar mais tokens pagos.

O campo só aparece com **OpenAI**, **OpenRouter** e **Servidor local**. Com os outros provedores, o Modelshot não envia nenhum esforço, mesmo que um valor anterior ainda esteja no formulário ou que um [perfil de configurações](#settings-profiles) contenha um.

- **Padrão** não envia nada, e o provedor decide.
- **minimal**, **low**, **medium**, **high** e **xhigh** pedem que o modelo pense cada vez mais.

Nem todo modelo conhece esta configuração, e nem todo modelo conhece as cinco palavras. Se o seu não conhece, o provedor pode recusar a solicitação ou ignorar a configuração. O Modelshot não tem como saber se ela foi ignorada.

O raciocínio oculto pode contar para o [limite de tokens de saída](#output-token-cap). Se você escolhe mais esforço e as respostas passam a ter o status **Cortada**, aumente o limite. Se passam a ter **Tempo esgotado**, aumente o [tempo limite](#timeout).

Dois snapshots com esforços diferentes mostram o efeito da configuração junto com qualquer mudança no modelo. Mantenha-o igual se quer acompanhar um modelo.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Padrão, não é enviado | Padrão ou um de cinco níveis | Não | Sim |

No terminal, use `modelshot snapshot --reasoning-effort low`.

### Prompt do sistema

Uma instrução que o modelo recebe antes de cada pergunta, como um papel ou uma regra. Permite testar um modelo da forma como você o usa no seu trabalho.

Deixe-o vazio para testar o modelo como ele é. Preencha-o se o seu aplicativo sempre envia a mesma instrução e você quer saber como o modelo se sai com ela.

Uma instrução pode baixar as pontuações sem que o modelo tenha culpa. As perguntas pedem formas exatas, como só um número. Se o seu texto diz “sempre explique sua resposta”, respostas certas podem não ter a forma exigida.

O texto é enviado com todas as perguntas e aumenta os tokens de entrada a cada vez. Uma instrução de 400 letras acrescenta cerca de 100 tokens a cada solicitação.

> O texto completo é guardado em cada snapshot, legível para qualquer pessoa que receba o arquivo. Não coloque nele senhas, chaves nem dados privados.

A página de revisão o mostra de novo em **Prompt do sistema incluído**.

Um prompt do sistema só vai para o provedor para o qual você o digitou. Se você escolher outro provedor, o texto sai do formulário, e uma linha diz, por exemplo, **O prompt do sistema era para Anthropic. OpenAI não o recebe.** Escolha **Enviar aqui também** se o outro provedor puder recebê-lo. Se você voltar ao primeiro provedor, o texto estará lá de novo.

Para guardar um prompt do sistema para execuções futuras, inclua-o em um [perfil de configurações](#settings-profiles).

Um texto longo demais mostra **O prompt do sistema ultrapassa 16 KiB.**

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio | Até 16 KiB, cerca de 16.000 letras | Não | Sim |

No terminal, use `modelshot snapshot --system TEXT`, ou `--system-file FILE` para um texto mais longo.

### Salvar como padrão

Guarda as escolhas principais deste formulário, para que um novo snapshot comece com elas na próxima vez que você abrir o Modelshot. Nunca salva chaves nem permissões.

| É guardado | Não é guardado |
| --- | --- |
| Provedor e identificador do modelo | Dificuldade e seed |
| Tamanho do benchmark e perguntas extras | Reenvios e tempo limite |
| Tentativas por pergunta | Temperatura, top p e esforço de raciocínio |
| Limite de tokens de saída | Prompt do sistema e o perfil de configurações escolhido |
| Endereço do servidor, com um servidor local | Máx. de solicitações e a parada por gasto |

Depois que você escolhe o botão, uma mensagem confirma: **Modelo, endereço do servidor, benchmark, perguntas extras, tentativas e limite de tokens foram salvos. Chaves e permissões nunca são salvas.**

O identificador do modelo não pode estar vazio. Senão, você vê **Digite o nome de um modelo antes de salvar como padrão.** e nada é salvo.

Para guardar vários modelos ou configurações como a temperatura, use [Modelos salvos](#saved-models) e [Perfis de configurações](#settings-profiles). Uma chave de API só é guardada com a caixa própria dela. Veja [Guardar uma chave](#remember-a-key).

As escolhas vão para o arquivo `preferences.json` da sua [pasta de dados](#data-folder). A linha de comando usa o mesmo arquivo.

O botão fica no fim de **Configurações avançadas**. Ele não aparece quando você usa seu próprio benchmark, em uma rechecagem ou um agendamento, nem enquanto o arquivo de preferências está danificado. Veja [Preferências danificadas](#damaged-preferences).

No terminal, `modelshot config --provider PROVIDER --model MODEL` as salva, e `modelshot config` as mostra.

### Perguntas de uma execução

Um benchmark incluído no aplicativo testa seis habilidades, e cada pergunta tem uma resposta conhecida. Metade das perguntas se repete em cada rechecagem, metade é nova a cada vez, e você pode ler todas antes de começar.

As que se repetem se chamam **Repetidas**. Elas continuam iguais, palavra por palavra, por isso cada resposta pode ser comparada com a anterior. As outras se chamam **Novas**. Elas mostram se um resultado também vale para perguntas que não estavam no snapshot anterior. O painel ao lado do formulário as desenha como células preenchidas e vazias.

As seis habilidades se alternam:

- **Iteradores em Rust** pergunta o que algumas linhas de um programa escrevem.
- **Raciocínio com inteiros** pede um cálculo. No nível 3, chama-se **Fluxo de estoque** e acompanha o estoque de um depósito durante oito dias.
- **Precedência** pede a ordem de algumas letras a partir de pistas.
- **Restrições em JSON** pede para filtrar e ordenar uma lista e devolvê-la em uma forma exata.
- **Busca em duas etapas** pede para encontrar um valor em um texto longo, passando por uma segunda tabela.
- **Norma fictícia** pede para aplicar regras inventadas a um caso.

Os números, os textos e as regras são gerados, por isso conhecer fatos sobre o mundo não ajuda.

Primeiro vêm todas as perguntas repetidas, depois todas as novas. O Modelshot envia uma pergunta de cada vez e espera a resposta. Cada solicitação contém uma única pergunta. O modelo não vê as outras perguntas nem as respostas que deu antes.

**Revisar perguntas** abre a lista. Com um provedor na nuvem ou um servidor local e um benchmark incluído no aplicativo, ela fica na página de revisão, dentro de **Detalhes da solicitação e perguntas**. A primeira linha resume o plano, por exemplo **12 perguntas · níveis do plano 1/2/3 · 6 repetidas (2/2/2) · 6 novas (2/2/2) · 12 tentativas planejadas**. Os números entre parênteses contam as perguntas dos níveis 1, 2 e 3.

Abaixo dela está cada pergunta com o nome, como `replay-001`, a habilidade e o texto completo. **Mostrar o texto inteiro**, ou um botão que diz o número de linhas, abre um texto longo, e **Mostrar menos** o fecha. O que você vê é exatamente o que será perguntado. Mudar o formulário pode mudar as perguntas. As respostas esperadas não são mostradas.

Em um agendamento, a lista se chama **Detalhes do benchmark**. Ela diz **As perguntas repetidas são sempre as mesmas. As perguntas novas são selecionadas no momento da execução.** Com um benchmark incluído no aplicativo, ela mostra só as perguntas repetidas. Com seu próprio benchmark, ela mostra todas as variantes que uma execução pode usar.

As perguntas do seu próprio benchmark são as que estão no arquivo dele. Veja [Variantes de uma pergunta](#several-versions-of-a-question).

No terminal, `modelshot snapshot --dry-run --show-questions` as mostra e não envia nada.

### Para onde vão os prompts

Mostra quem recebe suas perguntas, antes de qualquer envio. Um prompt é o texto enviado a um modelo. A resposta depende só do provedor que você escolhe.

O formulário divide os provedores em dois grupos. Os que estão em **Nuvem** são serviços online, e a marca deles é **pode gerar cobranças na sua conta**. Os que estão em **Neste computador** não precisam de chave de API. O painel ao lado do formulário informa o que vale para a sua escolha:

| O que o painel diz | Provedor | Quem recebe as perguntas |
| --- | --- | --- |
| **Fica neste computador** | Simulação | Ninguém. As respostas são predefinidas. Nada é enviado e nada é cobrado. |
| **Você coleta as respostas** | Importação de respostas | Quem você escolher. O Modelshot não envia nada. O que você cola em um chat vai para o serviço por trás dele. |
| **Vai para um servidor neste computador** | Ollama, Servidor local | Só esse servidor. Ele poderia repassar o texto à internet, por exemplo se oferece modelos na nuvem. O Modelshot não consegue ver isso, por isso use um servidor em que você confie. |
| **Vai para Anthropic**, ou o nome de outro provedor na nuvem | Nuvem | Essa empresa, por uma conexão criptografada com o endereço fixo dela. O OpenRouter repassa as perguntas a outro host. |

Cada solicitação a um modelo contém:

- o identificador do modelo e o texto de uma pergunta
- seu [prompt do sistema](#system-prompt), se você digitou um
- o limite de tokens de saída e, se você os definiu, a temperatura, o top p ou o esforço de raciocínio
- sua [chave de API](#api-key), só com provedores na nuvem e só para o provedor a que ela pertence

As respostas esperadas, as regras da nota, os testes ocultos e as seeds nunca são enviados ao modelo que você testa. Se você usar um [modelo juiz](#ai-judge) mais tarde, esse segundo modelo recebe uma resposta escrita com a pergunta, a resposta esperada e as regras dela. Nenhum servidor do Modelshot recebe as perguntas, as respostas ou as chaves de uma execução.

Outras solicitações não contêm nenhuma pergunta:

- **Carregar modelos** pede a um provedor ou servidor local a lista de modelos dele. Com um provedor na nuvem, isso envia sua chave a ele. Veja [Modelos de um provedor](#models-of-a-provider).
- Com **OpenRouter**, o Modelshot pode perguntar uma segunda vez o custo de uma solicitação.
- Com **Ollama**, ele pede a lista dos modelos instalados antes e depois de uma pergunta.
- O [Marketplace](#marketplace-page) carrega a lista pública dele, e um benchmark quando você o lê ou baixa ali. Nenhuma chave vai junto.
- Com uma [conta no marketplace](#marketplace-account), o que você publica, classifica, escreve ou denuncia vai para lá quando você pressiona o botão que faz o envio. Um benchmark publicado é público, com todas as perguntas e respostas.

No terminal, adicione `--dry-run` a `modelshot snapshot` e leia a linha que começa com `Goes to`. Nada é enviado.

### Execução de código

Permite que o Modelshot execute programas escritos pelo modelo, dentro de um contêiner fechado, para que possam receber nota. Sem isso, os programas são salvos sem nota.

Só a pergunta extra **Programa em Rust** pede programas assim. Veja [Perguntas extras](#extra-tasks). A caixa fica ao lado do formulário com **Simulação**, se o benchmark tem essa pergunta, e sempre com **Importação de respostas**, porque uma folha de respostas pode conter programas assim. Com os outros provedores, e em todo agendamento, ela fica na página de revisão, se o benchmark tem a pergunta.

A caixa **Executar programas em Rust só com limites do Docker verificados** está desmarcada cada vez que o aplicativo é aberto. Ela volta a ficar desmarcada quando você sai da página, muda um limite ou a chave, ou inicia uma execução. Ela nunca é salva.

Um programa escrito por um modelo pode conter qualquer coisa, por isso o Modelshot nunca executa um diretamente no seu computador. Ele precisa do Docker, um programa à parte que executa software em contêineres, isolados dos seus arquivos. Para prepará-lo:

1. Instale o Docker neste computador, com contêineres Linux. Um Docker em outro computador é recusado.
2. Baixe a única imagem que o Modelshot aceita. Uma imagem é o conteúdo pronto de um contêiner. O Modelshot nunca a baixa por conta própria.
3. Verifique o resultado com `modelshot sandbox`. O comando cita a imagem e depois diz `Docker prerequisites available`, ou `sandbox unavailable` com uma lista do que é necessário.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Estas linhas são para um terminal no Linux ou no macOS. No Windows, digite o número longo logo depois de `sha256:`.

Cada programa recebe um contêiner próprio, sem rede e sem acesso aos seus arquivos. Ele pode usar um processador, 768 MiB de memória, 15 segundos para compilar e 3 segundos para ser executado.

- Um programa que não compila, ou que termina com um erro, não recebe pontos.
- Um programa que demora demais não recebe nota. A resposta mostra **O tempo limite da sandbox foi ultrapassado. Sem nota.**
- Se a caixa estava desmarcada, o programa é salvo sem nota. A resposta mostra **A execução de código não foi permitida desta vez, por isso este programa foi salvo e não foi executado.**
- Se o Docker não estava pronto, também não há nota. A resposta mostra **Não havia uma sandbox segura disponível, por isso este programa não foi executado. Os diagnósticos dizem o que é necessário.**

**Testes e diagnósticos** abaixo da resposta contém os detalhes. Se o Docker não estava pronto, ali está o que o Modelshot precisa. De um programa que foi executado, ali estão todos os testes. Depois deles, o Modelshot executa o programa mais uma vez com entradas pequenas, para encontrar um exemplo simples de um erro. Isso não muda a nota.

Decida antes da execução. Um programa que foi salvo sem ser executado não pode ser executado depois. Só uma pessoa ainda pode lhe dar nota. Veja [Avaliar uma resposta](#review-an-answer).

> Um contêiner não é uma barreira perfeita. Ele compartilha o núcleo do sistema com outros programas, e ninguém certificou esta proteção de forma independente. Na dúvida, deixe a caixa desmarcada.

No terminal, `modelshot sandbox` diz se programas podem ser executados aqui, e `modelshot snapshot --execute-code` os executa para um snapshot.

### Importação de respostas

Para respostas que você mesmo coleta, por exemplo de um chat ou de um programa que o Modelshot não alcança. O Modelshot grava as perguntas em um arquivo, você preenche as respostas, e ele dá as notas.

1. Escolha **Importação de respostas** e um benchmark. **Rápido** significa 12 respostas para coletar.
2. Escolha **Preparar folha de respostas…** e salve o arquivo. A janela começa na pasta `exports` e sugere o nome `answers.json`. Um segundo arquivo, `answers.json.private.json`, aparece ao lado dele.
3. Abra `answers.json` em um editor de texto. Dê ao modelo um `prompt` de cada vez, de preferência em um chat novo para cada um, para que as respostas anteriores não ajudem.
4. Coloque cada resposta no lugar de `null`, entre aspas duplas. Salve o arquivo.
5. Volte ao formulário, escolha **Importação de respostas**, digite um **Nome do modelo** e escolha **Importar respostas…**. Selecione `answers.json`.

Uma entrada preenchida fica assim:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Escreva uma quebra de linha como `\n`, aspas duplas como `\"` e uma barra invertida como `\\`. Deixe `null` onde você não tem uma resposta. Ela recebe o status **Ausente** e nenhuma nota. Aspas vazias contam como uma resposta e recebem nota como errada.

Não mude mais nada no arquivo, nem a ordem nem as perguntas. Uma resposta pode ter até 32 KiB.

> O arquivo que termina em `.private.json` é o arquivo complementar privado, com as respostas esperadas. Mantenha-o ao lado da folha e nunca o dê ao modelo nem a quem responde.

As perguntas vêm desses dois arquivos, não do que o formulário mostra no momento da importação. Se a folha tem um programa que precisa de nota, marque a caixa para isso antes da importação. Veja [Execução de código](#code-execution).

Mensagens que você pode ver:

- **Folha de respostas salva. Mantenha o arquivo complementar .private.json só neste computador e compartilhe apenas prompts individuais.** A folha está pronta.
- **já existe. Escolha outro nome para preservar o original.** Nada foi gravado.
- **a pergunta, o prompt ou a tentativa não confere, ou a resposta tem mais de 32 KiB.** O começo da frase cita a entrada que precisa ser corrigida.
- **JSON inválido ou tipo de campo inesperado** e um número de linha indicam um erro de escrita, muitas vezes aspas duplas que faltam ou uma quebra de linha que não está escrita como `\n`.
- **Ele precisa do arquivo** e um nome que termina em `.private.json` significam que o segundo arquivo não está ao lado da folha.
- **e o arquivo complementar privado que está na mesma pasta não formam um par** significa que os dois arquivos vêm de folhas diferentes. Use os dois que foram salvos juntos.
- Um número de entradas que **é 11 em vez de 12** significa que uma entrada foi removida ou adicionada.

O Modelshot não tem como verificar quem deu as respostas. Para repetir um snapshot assim, escolha **Rechecar** e prepare uma folha ali. Um agendamento não pode fazer isso.

No terminal, `modelshot prepare --out FILE` grava a folha, e `modelshot import FILE --model NAME` a lê.

## Revisar e executar

### Revisar antes de enviar

A última página antes de uma execução. Mostra quantas solicitações e quantos tokens a execução pode usar no máximo. Nenhuma pergunta sai deste computador até você escolher o botão que está nela.

Você chega aqui com **Revisar snapshot** ou **Revisar agendamento**. A página aparece com provedores na nuvem e servidores locais, e em todo agendamento. Um snapshot único de uma simulação começa sem ela, e uma [importação de respostas](#manual-import) também. O aviso **Nenhuma pergunta foi enviada ainda** fica no alto. **Voltar** leva de volta ao formulário com tudo o que você preencheu.

Abaixo do modelo e do provedor dele ficam três quantidades. Isto é o que elas dizem com **Rápido**:

- **12 solicitações no máximo** é o número de perguntas vezes as tentativas. Cada reenvio que você permite soma o mesmo número de novo, por isso com 1 reenvio são 24. [Máx. de solicitações](#max-requests) pode diminuí-lo.
- **6.144 tokens de saída no máximo** é esse número multiplicado pelo [limite de tokens de saída](#output-token-cap). A maioria das respostas é bem mais curta.
- **tokens de entrada** é uma estimativa do que é enviado, com seu prompt do sistema e todos os reenvios possíveis. Ela conta quatro bytes de texto, cerca de quatro letras em inglês, como um token. O número real pode ser diferente, principalmente com código e com outros idiomas. Um limite de solicitações não diminui este número.

Um agendamento mostra o número de execuções, as solicitações de todas as execuções juntas e os tokens de saída de uma execução. A entrada estimada de uma execução está em **Detalhes da solicitação e perguntas**. Um agendamento simulado mostra **0 solicitações**, porque nada é enviado.

O Modelshot não mostra nenhum preço, porque não conhece os preços de um provedor. Para uma estimativa aproximada do máximo que pode custar, procure ali os preços de entrada e de saída. Multiplique cada quantidade de tokens pelo preço dela e some os dois valores. Em um agendamento, multiplique a soma pelo número de execuções.

O resto da página:

- **Destino** é o endereço de um servidor local.
- **Limites** contém [Máx. de solicitações](#max-requests) e, com o OpenRouter, [Parar após gasto informado (USD)](#stop-after-reported-usd). Você pode mudar os dois aqui.
- **Prompt do sistema incluído** mostra sua instrução por inteiro. A linha só aparece se você escreveu uma.
- **Detalhes da solicitação e perguntas** mostra as configurações e todas as perguntas. Veja [Detalhes da solicitação](#request-details).

O painel ao lado depende do provedor:

- **Autorizar** é para provedores na nuvem. O painel pede sua chave e sua autorização. Veja [Autorizar uma execução](#authorize-a-run).
- **Tudo pronto** é para servidores locais e simulações. O painel diz para onde as perguntas vão. Com um servidor local, ele também diz **Gasto exato indisponível.** O Modelshot não consegue ver se esse servidor repassa as perguntas a um serviço pago.
- **Execução de código** aparece se o benchmark contém programas. Veja [Execução de código](#code-execution).

**Criar snapshot** inicia a execução, e **Iniciar agendamento** inicia um agendamento. Se uma caixa vermelha explica um problema, o painel diz **Corrija o problema ao lado deste painel para continuar.** Corrija o limite nesta página, ou escolha **Voltar** e corrija o formulário.

No terminal, adicione `--dry-run` a `modelshot snapshot`, `modelshot recheck` ou `modelshot watch`. O comando mostra a revisão e não envia nada.

### Máx. de solicitações

O maior número de solicitações que uma execução pode enviar. A execução termina quando ele é atingido. Ele não limita o dinheiro, porque cada solicitação pode ter um custo diferente.

O campo fica na página de revisão, em **Limites**. Deixe-o vazio para fazer todas as perguntas. Ele mostra então **Plano completo**.

Digite um número pequeno para um primeiro teste. Com `2`, o Modelshot envia duas solicitações, e você fica sabendo se a chave, o modelo e as configurações funcionam. As outras perguntas aparecem com o status **Limite da execução**, e o snapshot recebe a etiqueta **Parcial**.

Se o número é pequeno demais para o plano inteiro, uma caixa vermelha diz até onde ele chega, por exemplo **PARCIAL · No máximo 2/12 perguntas (repetidas: 2 + novas: 0), 2/12 tentativas. Os reenvios consomem solicitações. Um limite de solicitações não limita o custo.** Você pode começar mesmo assim. As perguntas repetidas, que cada rechecagem faz de novo, vêm primeiro.

Cada [reenvio](#retries) conta como uma solicitação, por isso uma execução também pode atingir o limite sem que essa caixa apareça. Em um agendamento, o número vale para cada execução, e não para todas juntas.

Uma rechecagem e um agendamento começam com o número do snapshot que repetem. Por isso, esvazie o campo depois de um teste. Um [perfil de configurações](#settings-profiles) também pode conter o número. Uma mudança na página de revisão retira sua autorização.

Um valor errado mostra **O máximo de solicitações precisa ser um número inteiro positivo.** ou **O limite de solicitações precisa ser pelo menos 1.**

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio, o plano completo | Um número inteiro a partir de 1 | Não | Sim |

No terminal, use `modelshot snapshot --max-requests 20`.

### Parar após gasto informado (USD)

Encerra uma execução quando os custos informados pelo OpenRouter atingem este valor em dólares americanos. A última solicitação pode ultrapassá-lo, por isso é uma parada, e não um limite garantido.

O campo fica na página de revisão, em **Limites**. Ele só existe para **OpenRouter**, porque nenhum outro provedor informa o custo de cada solicitação.

O Modelshot soma os custos depois de cada resposta. Com `0.50`, ele encerra a execução antes da próxima pergunta quando 0,50 USD ou mais foram informados. As perguntas restantes aparecem com o status **Limite da execução**.

A execução também é encerrada se falta um custo ou se o OpenRouter informa que outra conta sua paga uma parte. O Modelshot não supõe um valor. Uma solicitação que falhou não tem custo informado, por isso uma única falha encerra a execução. Nesse caso, um valor mais alto não ajuda.

Um valor aqui desativa os [reenvios](#retries).

Em um agendamento, o valor cobre todas as execuções juntas, e a página diz **O valor em USD vale para o agendamento inteiro.** Cada execução começa com o que as anteriores deixaram.

Uma rechecagem começa com o valor do snapshot que ela repete. Se esse snapshot veio de um agendamento, o valor é o saldo com que a execução dele começou, que pode ser muito pequeno. A página diz então **Este valor vem da referência. Em um agendamento, é o saldo que restava para a última execução dele.** Confira o valor antes de começar.

> Para ter um limite firme, defina também um na sua conta no provedor.

Um valor errado mostra **A parada por gasto precisa ser um valor positivo em USD.** ou **O valor da parada por gasto precisa ser maior que zero USD.** Uma mudança retira sua autorização.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Vazio, sem parada | Mais que 0, com até 18 casas decimais | Não | Sim, como **Parada por gasto** |

No terminal, use `modelshot snapshot --stop-at 0.50`.

### Detalhes da solicitação

Lista as configurações e os limites que acompanham as solicitações, e todas as perguntas. Leia-os para ter certeza de que a execução usa o que você queria.

Abra a linha **Detalhes da solicitação e perguntas** na página de revisão:

- **Entrada** é o tamanho estimado de tudo o que pode ser enviado, em tokens, com seu prompt do sistema e todos os reenvios possíveis. Sem os marcadores de mensagem significa que os pequenos acréscimos de um provedor em volta de cada pergunta não são contados.
- **Limites** mostra o [tempo limite](#timeout), os [reenvios](#retries) e o limite de solicitações.
- **Parada por gasto** mostra o valor em que a execução é encerrada, se você definiu um. Ele é conferido após cada solicitação.
- **Temperatura**, **Top-p** e **Esforço de raciocínio** aparecem se você os definiu.
- **Limite de saída** é o [limite de tokens de saída](#output-token-cap).
- **Ferramentas** diz **Desativadas**. O modelo não pode pesquisar na internet nem executar programas por meio do Modelshot.
- **Não definidas** lista as configurações que não são enviadas. O provedor decide sobre elas e pode mudar a escolha dele mais tarde.

Para mudar uma configuração, escolha **Voltar**. Só os valores em **Limites** podem ser mudados nesta página.

**Revisar perguntas** mostra cada pergunta por inteiro. Em um agendamento, isso se chama **Detalhes do benchmark** e mostra só o que se pode saber antes da execução. Com um benchmark incluído no aplicativo, são as perguntas que se repetem, porque cada execução sorteia outras para o resto. Com seu próprio benchmark, você vê todas as variantes das perguntas dele. Veja [Perguntas de uma execução](#questions-in-a-run).

As mesmas configurações são salvas com as respostas. Veja [Modelo e configuração](#model-and-configuration).

No terminal, `modelshot snapshot --dry-run --show-questions` as mostra.

### Autorizar uma execução

Sua autorização para enviar as perguntas a um provedor na nuvem e pagar pelas respostas. O Modelshot a pede antes de cada execução ou agendamento e nunca a guarda.

O painel **Autorizar** na página de revisão precisa de duas coisas:

1. Uma chave em **Chave de API**. Se você já digitou ou salvou uma para este provedor, ou se tem uma no ambiente, ela é usada. A linha abaixo do campo diz qual chave é. Veja [Chave de API](#api-key).
2. Uma marca em **Autorizo o envio destes prompts e o pagamento desta execução.** Em um agendamento, o texto é **Autorizo o envio de prompts e o pagamento de todas as execuções deste agendamento.** Uma só autorização cobre então todas as execuções dele.

O botão fica cinza até você ter as duas coisas. A linha abaixo dele diz o que falta: **Falta uma chave de API.**, **Falta sua autorização.** ou **Faltam uma chave de API e sua autorização.**

A caixa é desmarcada quando você muda um limite ou a chave, ou sai da página. Por isso, marque-a por último.

Uma nota diz o que se sabe sobre o custo:

- Com Anthropic, OpenAI e Google Gemini, ela começa com **Gasto exato indisponível.** Eles não informam o custo de cada solicitação, por isso veja a página de cobrança da sua conta.
- O OpenRouter informa o custo de cada solicitação. Alguns custos podem faltar, e contas vinculadas em outras empresas podem cobrar à parte.

> O Modelshot não pode prometer quanto uma execução vai custar. Defina um limite de gastos na sua conta no provedor antes de começar.

Se há um agendamento ativo com o mesmo provedor, o painel diz **O agendamento em execução usa uma cópia própria da chave com que começou, até você encerrá-lo.** Uma mudança da chave aqui não chega a esse agendamento.

Servidores locais e simulações não precisam de chave nem de autorização.

No terminal, `modelshot snapshot --allow-remote` dá a permissão só para aquela execução. Depois de `modelshot watch`, ela vale para o agendamento inteiro.

### Uma execução em andamento

Mostra até onde uma execução chegou enquanto o modelo responde. Você pode pará-la a qualquer momento e manter todas as respostas que já chegaram.

A página mostra o provedor, o modelo, uma célula para cada resposta, **Resposta 5 de 12** e o tempo decorrido. As perguntas são enviadas uma de cada vez. A barra lateral e os atalhos esperam até a execução terminar, exceto **Manual** e F1, que abrem este manual ao lado da execução. Você pode minimizar a janela.

**Parar após esta solicitação** encerra a execução. Uma solicitação em andamento ainda pode terminar, e a resposta dela é salva. Com um provedor na nuvem, ela pode custar dinheiro. Se o Modelshot está esperando para fazer um reenvio, a espera termina na hora e nada mais é enviado. As perguntas que não foram feitas recebem o status **Cancelada**, e você lê **Execução encerrada. As respostas que chegaram estão salvas neste snapshot.** Se nenhuma chegou, o texto é **Execução encerrada antes de chegar uma resposta. O snapshot lista todas as perguntas como não respondidas.**

Se você fechar a janela, o Modelshot pergunta antes. **Fechar** encerra então a execução como este botão, encerra também um agendamento ativo e fecha a janela quando as respostas estão salvas. Veja [Fechar o Modelshot](#closing-modelshot).

Uma execução também termina antes da hora por conta própria:

- depois de três falhas iguais seguidas, se elas são **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** ou **Erro do provedor**. Cada reenvio também conta.
- quando o provedor recusa a chave, ou uma resposta a contém
- quando o provedor pede uma pausa de mais de 30 segundos, ou mais longa que seu tempo limite
- quando atinge o valor de [Máx. de solicitações](#max-requests) ou de [Parar após gasto informado (USD)](#stop-after-reported-usd)

Em todos esses casos, o snapshot é salvo, e cada pergunta sem resposta tem um status que diz por quê. Veja [Status das respostas](#response-statuses).

Quando a execução termina, o resultado dela é aberto. Depois de uma rechecagem, é aberta a comparação com o snapshot anterior. Se nenhuma resposta chegou inteira, uma mensagem vermelha diz **Nenhuma resposta pôde receber nota.** com o motivo, por exemplo **O provedor não aceitou a chave de API (HTTP 401).** Ela termina com **Os dados estão salvos em Snapshots.** Veja [As solicitações falham](#requests-fail).

Com um provedor na nuvem ou um servidor local, cada resposta é gravada em um arquivo na hora. Se faltar energia no computador, ou se não for possível salvar o snapshot no fim, você pode recuperar as respostas até aquele ponto. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Uma execução de um agendamento, em vez disso, trabalha em segundo plano. Veja [Agendamento ativo](#active-schedule).

No terminal, cada resposta mostra uma linha, e Ctrl e C encerram a execução depois da solicitação em andamento.

## Repetir e agendar

### Rechecar

Faz de novo as perguntas de um snapshot anterior e compara as respostas. É assim que você descobre se um modelo ainda responde como antes.

1. Abra um snapshot e escolha **Rechecar** no alto.
2. Confira **Modelo que responde**. Em geral, você o deixa como está.
3. Escolha **Revisar snapshot** e continue como em um novo snapshot. Um provedor na nuvem precisa de novo da sua chave e da sua autorização. Uma simulação começa na hora com **Criar snapshot**.
4. Quando a execução termina, a comparação é aberta. Veja [Comparar dois snapshots](#compare-two-snapshots).

As [perguntas repetidas](#words-used-in-the-app) são feitas de novo palavra por palavra. As perguntas novas são outras, e nenhuma delas estava no snapshot que você repete. Um benchmark com perguntas fixas repete todas elas.

O que a página **Rechecar snapshot** mostra:

- **Perguntas a repetir** diz qual é o snapshot, com a hora dele e as etiquetas **Parcial** e **Simulação**.
- **Modelo que responde** diz **O mesmo modelo da referência.** ou **Não é o mesmo modelo da referência. O resultado vai comparar dois modelos.** A referência é o snapshot que você repete. A linha também avisa se você deixou de fora o prompt do sistema dele.
- **Trocar modelo** permite fazer as mesmas perguntas a outro modelo. Com um provedor na nuvem, o campo **Chave de API** fica abaixo. Se você escolher outro provedor, o nome do modelo, o [endereço do servidor](#server-address) e o [prompt do sistema](#system-prompt) do snapshot anterior não vão junto. Para usar o prompt também com o outro provedor, escolha **Enviar aqui também**.
- **Configurações avançadas** começa com as configurações do snapshot anterior, inclusive o prompt do sistema dele. Deixe tudo como está se você quer ver mudanças no modelo, e não nas configurações. **Seed das novas** escolhe as perguntas novas. Veja [Seed](#seed).

Os limites do snapshot anterior voltam na [página de revisão](#review-before-sending), inclusive um número pequeno em [Máx. de solicitações](#max-requests) que você usou em um teste. Você não pode mudar o benchmark, as perguntas extras, a dificuldade nem o número de tentativas. Senão, os dois snapshots não poderiam ser comparados.

Sua referência muda quando a execução termina. O snapshot que você repetiu é então fixado como [referência](#baseline), mesmo que você tenha parado a execução antes do fim ou que nenhuma resposta tenha chegado inteira. Um exemplo ou um arquivo de outra pasta só ocupa esse lugar até você fechar o Modelshot. Se você sair desta página antes da execução, com **Começar um novo** ou abrindo outra página, sua referência anterior volta. Seu próprio formulário de um novo snapshot está como você o deixou.

Se você escolher **Rechecar** em uma comparação, o snapshot repetido é o que está em **Mais recente**. Para medir sempre em relação à mesma referência, abra esse snapshot e recheque-o ali.

**Uma simulação não pode ser comparada com uma execução real.** aparece se você misturar as duas. Você pode executar mesmo assim, mas não recebe uma comparação.

Um snapshot de uma [importação de respostas](#manual-import) dá a você uma nova folha de respostas em vez de uma execução. Arquivos da primeira versão do Modelshot não têm **Rechecar**.

Uma única rechecagem com uma pontuação menor não prova que o modelo mudou. Veja [Antes de tirar conclusões](#before-you-conclude).

No terminal, `modelshot recheck SNAPSHOT` repete um snapshot. `latest` e `baseline` também servem como nomes.

### Agendamento

Repete um snapshot em intervalos fixos, por exemplo uma vez por dia durante uma semana. Só funciona enquanto o Modelshot está aberto.

Um agendamento é útil para um modelo de que você depende, porque uma mudança aparece sem que você precise se lembrar de verificar. Abra **Agendamento** na barra lateral ou pressione Ctrl e 3.

Se não há uma referência, a página pergunta **Qual snapshot deve ser repetido?** Escolha um da lista. Ela contém seus 12 snapshots mais novos, e o que você escolher é fixado como [referência](#baseline). Se quiser um mais antigo, fixe-o primeiro na [Página Snapshots](#snapshots-page). **Escolher arquivo…** aceita um snapshot de outra pasta, que é a referência até você fechar o Modelshot. A mesma pergunta aparece se o snapshot fixado é da primeira versão do Modelshot, porque ele não pode ser repetido. Sem nenhum snapshot salvo, você lê **Crie um snapshot primeiro**.

Depois preencha **Agendar rechecagens** de cima para baixo:

- **Perguntas a repetir** mostra a referência. **Escolher outro** abre a lista de novo, e **Manter o atual** a fecha.
- **Modelo que responde** e **Trocar modelo** funcionam como em uma [rechecagem](#recheck).
- **Quando** tem três opções: [Intervalo](#interval), [Número de execuções](#number-of-runs) e [Primeira execução](#first-run).
- **Configurações avançadas** contém as configurações das solicitações, com provedores na nuvem e servidores locais. Elas começam com as da referência.
- **Detalhes do benchmark** mostra as perguntas, com uma simulação ou com seu próprio benchmark. Nos outros casos, fica na página de revisão.

O painel conta as perguntas e mostra o plano, por exemplo **7 execuções, uma por dia** e **Primeira execução em 1 dia, a última em 7 dias.** Escolha **Revisar agendamento**, confira as quantidades e escolha **Iniciar agendamento**. Com um provedor na nuvem, uma só autorização e uma só chave cobrem o agendamento inteiro. O agendamento mantém uma cópia própria da chave na memória até terminar. Se você abrir outra página antes de começar, o modelo e as configurações voltam aos da referência.

Cada execução repete as perguntas repetidas e sorteia perguntas novas que não estavam na execução anterior. Ela é salva como qualquer outro snapshot. Sua referência continua a mesma, por isso você pode comparar cada execução com ela.

Um agendamento não pode misturar respostas simuladas e reais. Nesse caso, a página diz por quê:

- **A referência é uma simulação. Crie primeiro um snapshot com OpenAI e depois agende-o.** O nome é o do seu provedor. **Criar esse snapshot** abre o formulário para isso, com o modelo que você escolheu.
- **A referência tem respostas reais. Uma simulação não pode repeti-la.** Escolha um modelo real ou outro snapshot para repetir.

**Importações de respostas não podem ser agendadas. Escolha outro provedor.** aparece com [Importação de respostas](#manual-import).

> Um agendamento não sobrevive ao fechamento do aplicativo. O Modelshot não instala nada que funcione em segundo plano, não inicia sozinho e não mantém o computador ativo. Desative a suspensão automática se uma execução precisa ser pontual.

Se um agendamento terminou enquanto você estava em outra página, esta página diz como, até você fechar a mensagem ou iniciar outro. Veja [Agendamento ativo](#active-schedule).

Para repetir sem a janela, a linha de comando tem um comando parecido. Veja [Comandos para criar e repetir](#capture-and-repeat-commands).

No terminal, `modelshot watch SNAPSHOT --every 6h` mantém o agendamento enquanto o comando está em execução.

### Intervalo

O tempo do início de uma execução agendada até o início da próxima. Intervalos mais curtos encontram uma mudança mais cedo e enviam mais solicitações.

A opção se chama **Intervalo**. Escolha **1 hora**, **6 horas**, **1 dia** ou **1 semana**, ou digite o seu no campo ao lado. Digite um número inteiro e uma letra, sem espaço:

- `s` para segundos
- `m` para minutos
- `h` para horas
- `d` para dias
- `w` para semanas

Por exemplo, `30m` é a cada 30 minutos, e `2d` é um dia sim, outro não. `1.5h` não funciona, mas `90m` funciona.

Um dia é um bom começo para um modelo pago. Uma execução por hora envia 24 vezes mais solicitações.

Se uma execução leva mais tempo que o intervalo, os horários perdidos são pulados e não são compensados. A próxima execução começa no próximo horário regular. Duas execuções nunca se sobrepõem.

Enquanto o computador está em suspensão, nenhuma execução começa. Se havia uma prevista para esse período, ela começa cerca de meio minuto depois que o computador volta. As outras que se perderam são puladas, e as seguintes mantêm o horário habitual. A página [Agendamento](#active-schedule) mostra quando a próxima começa.

Um valor errado mostra **Digite um intervalo entre 1 segundo e 365 dias, como 30m.** O botão fica cinza, e a linha abaixo dele diz **Corrija o intervalo para continuar.**

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| `24h` | De 1 segundo a 365 dias | Não | Não |

No terminal, use `modelshot watch SNAPSHOT --every 6h`, com `s`, `m`, `h`, `d` ou `w` depois do número.

### Número de execuções

Quantas vezes o agendamento cria um snapshot antes de terminar. Todas juntas decidem o maior número de solicitações que podem ser cobradas de você.

A opção se chama **Execuções**. A primeira execução conta, também com **Começar agora**. O painel desenha um ponto para cada execução, até 12, e um número como **+18** para as outras.

Com **Intervalo** em **1 dia** e 7 execuções, o agendamento dura uma semana. Com **Rápido**, são 7 vezes 12, ou seja, no máximo 84 solicitações sem reenvios. A página de revisão mostra esse total antes de você começar.

Todo agendamento tem um fim. Para continuar depois da última execução, inicie outro.

Poucas execuções já ajudam. Elas mostram quanto a pontuação varia enquanto nada mudou. Sem isso, você não tem como avaliar uma queda posterior.

Depois da última execução, você lê **O agendamento foi concluído. As 7 execuções dele estão salvas em Snapshots.** Isso não diz que todas as respostas receberam nota. Procure a etiqueta **Parcial** na lista.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| 7 | De 1 a 100.000 | Não | Não |

No terminal, use `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primeira execução

Decide se o agendamento começa na hora ou espera um intervalo. Nos dois casos, a primeira execução conta para o número de execuções.

- Com **Começar agora** marcado, a primeira execução começa assim que você escolhe **Iniciar agendamento**. Use esta opção se a referência é antiga ou para ver na hora se a conexão funciona.
- Sem ela, a primeira execução começa depois de um intervalo. Com **Intervalo** em **1 dia**, é amanhã à mesma hora. Use assim se você acabou de criar a referência.

O painel mostra o efeito. Com 7 execuções, uma por dia, ele diz **Primeira execução agora, a última em 6 dias.** ou **Primeira execução em 1 dia, a última em 7 dias.**

Você não pode digitar um horário. Para executar toda manhã às nove, inicie o agendamento às nove.

| Padrão | Permitido | Guardado por Salvar como padrão | Registrado no snapshot |
| --- | --- | --- | --- |
| Desativada | Ativada ou desativada | Não | Não |

No terminal, `modelshot watch SNAPSHOT --every 6h --start-now` começa na hora.

### Agendamento ativo

Mostra quando começa a próxima execução agendada e quantas já começaram. Enquanto isso, você pode trabalhar em qualquer outra página, desde que o Modelshot continue aberto.

Enquanto há um agendamento, a página **Agendamento** tem a etiqueta **Em execução** e mostra:

- **Próxima execução**, por exemplo **em 5 h 59 min**, ou **Em andamento** e **Resposta 4 de 12** durante uma execução
- uma fileira de pontos para as primeiras 12 execuções, preenchidos para as que já começaram
- a contagem, por exemplo **2 de 7 execuções iniciadas, uma a cada 6 horas**
- **Modelo**, que é o provedor e o modelo
- **Comparação com**, que é o snapshot que a execução atual ou a próxima repete: no começo a referência, depois a execução anterior
- **Chave de API**, se o agendamento guarda uma cópia da sua chave
- **Parada por gasto**, que é o valor que resta, se você definiu [Parar após gasto informado (USD)](#stop-after-reported-usd)

Na barra lateral, a palavra ao lado de **Agendamento** mostra o estado em qualquer página. **Ativo** significa que o agendamento espera a próxima execução. Uma contagem como **3/12** significa que há uma execução em andamento e que 3 de 12 respostas estão prontas. **Parando** significa que você parou o agendamento e que a última solicitação dele ainda está em andamento. Se a barra lateral mostra só ícones, uma bolinha ocupa o lugar da palavra.

Os resultados vão para **Snapshots** e não mudam a página em que você está. Para ver o que mudou, abra um deles e escolha **Comparar**. Ele é então comparado com a sua referência.

**Parar agendamento** o encerra a qualquer momento. Uma execução em andamento termina depois da solicitação atual, e as respostas dela são salvas em **Snapshots**. Para mudar algo em um agendamento, pare-o e inicie outro. Só pode haver um de cada vez.

Você pode criar outros snapshots entre duas execuções. Se um deles ainda está em andamento na hora de uma execução agendada, a agendada espera. Se você tentar iniciar um durante uma execução agendada, só lê **Já há uma execução em andamento.** Sua própria execução pode falhar ou ser parada sem encerrar o agendamento.

Se você fechar o Modelshot, ele pergunta **Fechar o Modelshot?** e diz o que será encerrado, como o número de execuções que restam. **Manter aberto** volta, e **Fechar** encerra o agendamento. Se há uma execução em andamento, a janela continua aberta até as respostas que chegaram serem salvas e depois se fecha sozinha. Veja [Fechar o Modelshot](#closing-modelshot). Minimizar a janela não tem problema.

O agendamento também termina por conta própria. A mensagem fica na página **Agendamento**. Se você está em outra página, ela também aparece ali.

- **O agendamento foi concluído. As 7 execuções dele estão salvas em Snapshots.** Todas as execuções foram feitas.
- **O agendamento foi encerrado.** Algo deu errado, e as palavras seguintes dizem o quê.

| Depois de “O agendamento foi encerrado.” | O que significa |
| --- | --- |
| **O gasto informado pelo provedor atingiu a parada por gasto da sessão.** | O valor em dólares americanos foi usado. |
| **O provedor não informou todo o custo da última execução, por isso a parada por gasto não pode funcionar.** | Faltou um custo, ou outra conta paga uma parte. Veja o custo na sua conta antes de começar de novo. |
| **A criação do snapshot falhou ou terminou antes da hora. Verifique o status das respostas e o endpoint antes de recomeçar.** | Nenhuma resposta chegou inteira, algumas perguntas não foram enviadas, ou uma resposta continha sua chave de API e foi descartada. |
| **Nenhuma resposta pôde receber nota.** | A execução inteira falhou. Em seguida vem o motivo, como uma chave recusada. |

Depois das duas últimas, abra o snapshot mais novo e leia os [status](#response-statuses) dele. Veja também [As solicitações falham](#requests-fail). Perguntas que ficaram de fora por causa de [Máx. de solicitações](#max-requests) não encerram um agendamento.

No terminal, uma linha mostra quando é a próxima execução, e Ctrl e C encerram o agendamento.

## Ler os resultados

### Página de resultados

Mostra as pontuações de um snapshot, ou de dois lado a lado, e leva a cada uma das respostas. Comece aqui para ver o que uma execução encontrou.

Um [snapshot](#words-used-in-the-app) é o registro salvo de uma execução. Esta página se abre quando uma execução que você iniciou termina ou quando você abre um snapshot. Se ela diz **Nenhum snapshot aberto**, escolha **Mostrar snapshots** e selecione um.

No alto da página:

- O nome do modelo, o provedor e a hora. A hora é em UTC, por isso pode ser diferente da do seu relógio. Pare o ponteiro sobre o nome para vê-lo por inteiro.
- **Simulação** indica respostas predefinidas. **Parcial** indica uma execução com respostas ausentes ou sem nota. **Recuperado** indica uma execução que foi montada de novo depois de uma interrupção e em que todas as respostas têm nota. Veja [Etiquetas Simulação e Parcial](#simulated-and-partial-tags).
- **Rechecar** abre o formulário para fazer as mesmas perguntas de novo. Veja [Rechecar](#recheck).
- **Exportar relatório** salva o resultado em um arquivo. Veja [Exportar um relatório](#export-a-report).
- O marcador fixa este snapshot como [referência](#baseline). Na própria referência, escolhê-lo não muda nada. Você a desafixa na [Página Snapshots](#snapshots-page).
- **Este snapshot** e **Comparar** alternam entre um e dois snapshots. Veja [Comparar dois snapshots](#compare-two-snapshots).

Abaixo ficam três abas. Pressione `1`, `2` ou `3` para passar de uma a outra quando não estiver digitando.

- **Visão geral** contém a conclusão principal, as pontuações e um mapa de todas as respostas.
- **Respostas** contém os dados de cada resposta. O número ao lado conta todas as respostas ou, em uma comparação, as que mudaram. Veja [Respostas](#answers).
- **Detalhes** contém os fatos e as configurações registrados. Em uma comparação, a aba se chama **Análise** e contém os números de cada tipo de pergunta.

A primeira linha de **Visão geral** é a conclusão, por exemplo **3 de 12 respostas ficaram abaixo da nota máxima** ou **Todas as 12 respostas receberam nota máxima**. Nota máxima significa todos os pontos. A linha só conta respostas que têm nota. **Nenhuma resposta tem nota ainda** significa que nada recebeu nota. **2 respostas aguardam sua avaliação** significa que textos escritos precisam de uma [avaliação](#review-an-answer). O botão ao lado da linha, como **Ler 3 respostas**, **Ver 2 respostas sem nota** ou **Avaliar 2 respostas**, abre as que você deve ler primeiro.

Abaixo ficam as duas pontuações, [Repetidas](#replay-score) e [Novas](#fresh-score), depois **Esta execução** e o [mapa de respostas](#answer-map).

**Esta execução** mostra **Benchmark**, o número de **Perguntas** e **Gasto**. Execuções simuladas dizem **Nenhum, simulação**. Só o OpenRouter informa quanto custou uma solicitação. Com qualquer outro provedor, você lê **Gasto exato indisponível**. Com um provedor na nuvem, isso não significa que a execução foi gratuita, por isso veja sua conta lá.

Em uma comparação, [Quanta certeza há nisso?](#how-sure-a-comparison-is) fica no lugar de **Esta execução**, e a página acrescenta [Antes de tirar conclusões](#before-you-conclude). **Rechecar** e o marcador usam então o snapshot mais recente.

Um snapshot da primeira versão do Modelshot não tem abas. Ele mostra as respostas e a seção **Arquivo salvo** em uma só página. Você pode lê-lo e exportá-lo, mas não rechecá-lo.

No terminal, `modelshot inspect SNAPSHOT` mostra um snapshot, e `modelshot compare BASELINE LATEST` mostra dois.

### Comparar dois snapshots

Mostra quais respostas mudaram entre dois snapshots do mesmo benchmark. Um é a referência, isto é, o anterior com que se compara, e o outro é o mais recente.

A forma mais segura é uma [rechecagem](#recheck). Ela repete as perguntas repetidas palavra por palavra e acrescenta outras novas. A comparação se abre quando a execução termina. Se nenhuma resposta chegou inteira, você vê só o novo snapshot.

Para comparar snapshots que você já tem:

1. Escolha **Comparar** na [Página Snapshots](#snapshots-page) ou a opção **Comparar** em um resultado aberto.
2. Em **Referência**, abra a lista e escolha o snapshot anterior. Isso também o fixa como referência.
3. Em **Mais recente**, escolha o posterior.

Cada lista começa com o snapshot mais novo. Uma linha traz o modelo, o benchmark e a hora, porque só duas execuções com as mesmas perguntas podem ser comparadas. Um campo diz **Selecione um snapshot salvo** enquanto nada foi escolhido, e uma lista vazia diz **Ainda não há snapshots salvos.** Quando há uma referência, o sinal **Comparar com a referência** em qualquer outra linha da página Snapshots abre o par na hora.

Para mudar um dos dois snapshots depois, escolha o título da comparação, que tem uma pequena seta ao lado do nome do modelo. As duas listas se abrem embaixo dele. Elas se fecham depois da sua escolha ou quando você clica em outro lugar.

Os botões de pasta, **Escolher arquivo da referência…** e **Escolher arquivo do mais recente…**, abrem um arquivo de outro lugar. Como referência, ele só fica fixado até você fechar o aplicativo.

A primeira linha da comparação conta as perguntas repetidas, por exemplo **2 de 6 perguntas repetidas tiveram pontuação menor**. Se alguma pergunta teve pontuação menor, a linha fala dessas, mesmo que outras tenham tido pontuação maior. A linha seguinte informa o resto. Ela também diz quantas respostas ficam de fora, porque perderam a nota ou receberam nota de outra forma que antes. O botão abre as respostas que mudaram. **Sem pontuações comparáveis nas perguntas repetidas** significa que nenhuma pergunta repetida recebeu nota da mesma forma nos dois.

Uma caixa âmbar traz um aviso: **As duas seleções são o mesmo snapshot.** ou **Cobertura parcial. As pontuações e as variações usam só o que tem nota nas duas execuções. Respostas ausentes podem distorcê-las.**

Você pode comparar modelos e configurações diferentes, mas as perguntas precisam ser as mesmas e feitas da mesma forma. Se não são, você lê **Não é possível parear estes snapshots, porque eles não fizeram as mesmas perguntas da mesma forma.** Uma tabela marca então cada parte como **Igual** ou **Diferente**:

| Parte | O que precisa ser igual |
| --- | --- |
| **Respostas** | As duas simuladas ou as duas reais. |
| **Benchmark** | Tamanho, nível, perguntas extras, arquivo de benchmark e gerador. |
| **Seed das repetidas** | O número que escolheu as perguntas repetidas. |
| **Tentativas** | Quantas vezes cada pergunta foi feita. |
| **Regras da nota** | A versão das regras da nota. |

O gerador é a parte do Modelshot que escreve as perguntas dos benchmarks incluídos no aplicativo. Dois textos em **Benchmark** podem parecer iguais e ainda assim ser diferentes, por exemplo nas perguntas extras.

Não é possível corrigir essa diferença em arquivos já salvos. Abra um dos dois e escolha **Rechecar**. Veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

Se não há tabela, um dos arquivos é da primeira versão do Modelshot. Ele não pode ser comparado com um mais novo, por isso crie um novo snapshot como ponto de partida. Para dois arquivos da primeira versão, **Exportar relatório** os compara em um arquivo.

No terminal, use `modelshot compare BASELINE LATEST`, por exemplo `modelshot compare baseline latest`.

### Pontuação das repetidas

A pontuação média das perguntas que cada rechecagem repete palavra por palavra. É a pontuação para comparar com o tempo, porque cada resposta tem uma resposta anterior à mesma pergunta.

A pontuação é calculada assim:

- Uma resposta recebe uma parte dos pontos dela. Com 3 de 4 pontos, recebe 75%.
- Uma pergunta feita várias vezes recebe a média das tentativas com nota.
- A pontuação é a média de todas as perguntas que têm nota. Todas as perguntas contam igualmente.

Se uma execução está incompleta, a contagem vem primeiro e a pontuação depois. Você lê **4/6 com nota** em letras grandes e, embaixo, em âmbar, **100,0% nas respostas com nota**. A barra cobre então só a parte das respostas com nota, e uma linha tracejada representa o resto. Assim ninguém toma a pontuação de quatro respostas pela pontuação de seis. **Sem resposta com nota, não há pontuação** significa que não há nada de que tirar a média. Veja [Cobertura das notas](#graded-coverage).

Em uma comparação de duas execuções completas, você também vê:

- a variação em pontos percentuais, escrita **pp**, com um sinal de mais ou de menos. De 100,0% para 64,0% são menos 36,0 pp.
- um sinal: uma seta para baixo para menor, uma seta para cima para maior, um sinal de igual para nenhuma mudança
- a pontuação anterior, como **Antes: 100,0%**, e uma barra de 0 a 100% com uma marca nessa pontuação. A parte perdida aparece em vermelho, e uma parte ganha, em verde.

Se uma das duas execuções tem lacunas, a própria variação aparece em letras grandes. Embaixo, você lê a pontuação antes e depois e em quantas perguntas as duas se baseiam, como **nas 5 perguntas com nota nas duas execuções**. Toda pergunta que só tem nota em uma das execuções fica de fora. Se cada execução sozinha tem outra pontuação, **Todas as respostas com nota:** a mostra. Para a comparação, confie no primeiro par.

Uma resposta que recebeu nota por outro método que antes, por exemplo de uma pessoa em vez da verificação automática, fica de fora da mesma forma. Se não falta mais nada, a linha termina então com **que receberam nota da mesma forma nas duas execuções**.

Um benchmark pequeno varia em passos grandes. Com seis perguntas repetidas, uma pergunta perdida são cerca de 17 pontos. Leia [Quanta certeza há em uma comparação](#how-sure-a-comparison-is) antes de confiar em uma diferença.

No terminal, `modelshot inspect SNAPSHOT` e `modelshot compare BASELINE LATEST` a mostram, sempre com o número de respostas com nota.

### Pontuação das novas

A pontuação média de perguntas novas do mesmo tipo, escolhidas a cada execução. Mostra se um resultado também vale para perguntas que não estavam no snapshot anterior.

As perguntas novas seguem os mesmos padrões das repetidas, com outros números e outras palavras. Em um benchmark de um arquivo, elas são outras variantes das perguntas dele. A pontuação é calculada e mostrada como a [Pontuação das repetidas](#replay-score), também quando faltam respostas.

Leia as duas pontuações juntas. Se as duas caem, a queda não se limita às perguntas repetidas. Se só uma cai, a causa pode estar em algumas poucas perguntas, por isso leia primeiro essas respostas.

As perguntas novas de duas execuções costumam ser diferentes, por isso nenhuma resposta tem um par para comparar. Uma comparação trabalha então com grupos da mesma categoria, habilidade e nível, e dá mais peso aos grupos maiores. Ela deixa de fora um grupo que não tem nenhuma resposta com nota em um dos lados ou que recebeu nota por métodos diferentes. Se há grupos de fora, você lê **nas habilidades com nota nas duas execuções**. Se não sobra nenhum, aparece um traço com **Nenhuma habilidade tem nota nas duas execuções**.

O que esperar:

- Não há teste exato para as novas, e a faixa de incerteza falta com frequência. Ela precisa de pelo menos 12 perguntas com nota de cada lado e duas em cada grupo. **Rápido** nunca tem tantas, e **Normal** só com um [nível](#difficulty) fixo. Uma [pergunta extra](#extra-tasks) com nota retira a faixa em qualquer tamanho, porque é um grupo de uma só.
- Se por acaso os dois snapshots têm algumas perguntas novas em comum, os valores descrevem as execuções e nada mais.
- Um benchmark com perguntas fixas não tem perguntas novas, por isso esta pontuação não aparece.

Sem perguntas extras, **Rápido** tem 6 perguntas novas, **Normal** tem 25 e **Aprofundado** tem 50. Veja [Tamanho do benchmark](#benchmark-size).

No terminal, ela fica abaixo da pontuação das repetidas. `modelshot compare BASELINE LATEST --fresh` também mostra as respostas novas.

### Cobertura das notas

Quantas das respostas planejadas têm nota. As que não têm ficam fora da pontuação e nunca contam como erradas, por isso uma pontuação alta com cobertura baixa pode enganar você.

O texto ao lado de cada pontuação se lê assim:

| Texto | Significado |
| --- | --- |
| **25/25 com nota** | Todas as respostas planejadas têm nota. |
| **25/25 com nota, 1 erro só de formato** | Uma delas tem o conteúdo certo na forma errada. |
| **4/6 com nota** em letras grandes | Duas de seis não têm nota. A pontuação das outras quatro fica embaixo. |
| **6/6 com nota em cada execução** | Em uma comparação: as duas execuções estão completas. |
| **6/6 com nota antes, 4/6 depois** | Em uma comparação: faltam duas notas no snapshot mais recente. |

Os números contam respostas. Uma pergunta com três tentativas conta três vezes. Um sinal de aviso e texto em âmbar significam que falta pelo menos uma nota, e o snapshot tem a etiqueta **Parcial**.

Um exemplo: foram planejadas 12 respostas, 8 estão certas e 4 nunca chegaram. A pontuação das respostas com nota é 100%. Com todas as 12 respostas, ela poderia ter sido qualquer valor de 67% a 100%.

Uma resposta não tem nota por um destes três motivos:

- Ela não chegou, ou não chegou inteira. Veja [Status das respostas](#response-statuses).
- É um texto escrito que ninguém avaliou ainda. Veja [Avaliar uma resposta](#review-an-answer).
- É um programa que não foi executado ou que demorou demais. Veja [Execução de código](#code-execution).

As respostas ausentes não são pedidas de novo depois. Corrija a causa e crie um novo snapshot. Snapshots parciais ficam fora do [histórico de pontuações](#score-history).

No terminal, cada pontuação aparece ao lado das respostas com nota e das planejadas. `modelshot inspect SNAPSHOT --only ungraded --list` cita as respostas sem nota.

### Quanta certeza há em uma comparação

Mostra com que frequência o puro acaso dividiria as perguntas repetidas de forma tão desigual entre perdidas e ganhas. Mesmo um número muito pequeno não prova que o modelo mudou.

As respostas variam por acaso, mesmo quando nada mudou. **Quanta certeza há nisso?** fica junto às pontuações de uma comparação e só trata das repetidas.

O teste exato funciona como um cara ou coroa, e o resultado dele se chama p ou valor-p. Ele toma cada resposta que passou da nota máxima para menos, ou o contrário, e joga uma moeda honesta para cada uma: perdida ou ganha. Com que frequência a divisão é pelo menos tão desigual quanto esta, em qualquer direção? Para nove perdidas e nenhuma ganha, você lê **em 0,39% das vezes (p = 0,0039).** Para duas perdidas e nenhuma ganha, são 50%. O ponto na escala é p.

| Veredito | Significado |
| --- | --- |
| **Improvável se nada mudou** | p é 5% ou menos, à esquerda da linha tracejada **Limiar de 5%**. |
| **Inconclusivo** | O puro acaso faz isso com frequência demais para ser descartado. |
| **Nada a testar** | Nenhuma resposta passou da nota máxima para menos, nem o contrário. |
| **Sem teste exato** | Cada pergunta foi feita várias vezes, ou nenhuma recebeu nota da mesma forma nas duas execuções. |

As menores divisões que passam são 6 a 0, 8 a 1 e 10 a 2. Com seis perguntas repetidas, todas as seis teriam de mudar na mesma direção. Use **Normal** ou **Aprofundado** se mudanças menores importam para você.

O **Intervalo exploratório de 95%** mostra quanto a variação média depende de quais perguntas foram feitas. O Modelshot sorteia 4.000 vezes o mesmo número de perguntas, de modo que algumas aparecem duas vezes e outras nenhuma. O intervalo contém os 95% centrais das variações que ele encontra. Se ele está todo abaixo de zero, quase todos os sorteios mostram uma queda. Se inclui o zero, a direção fica em aberto. **Sem intervalo de 95%** informa o motivo: menos de 12 perguntas comparadas, ou variações quase iguais entre si.

Depois de **Improvável se nada mudou**, você pode dizer que o puro acaso raramente daria esta divisão. Você não pode concluir:

- Que o modelo foi mudado. Configurações, um serviço sobrecarregado ou o caminho de uma solicitação também podem mudar respostas.
- Que p é a probabilidade de nada ter mudado.
- Que a mudança é grande ou que vai durar.

**Inconclusivo** não significa que nada mudou. O benchmark pode ser pequeno demais para mostrar isso.

Perguntas do mesmo tipo podem falhar juntas, por isso o resultado pode parecer mais certo do que é. E, se você compara com frequência, até uma em cada 20 comparações passa da linha embora nada tenha mudado.

O teste ignora mudanças entre notas parciais, como de 75% para 50%. O intervalo as conta, por isso os dois podem discordar.

No terminal, `modelshot compare BASELINE LATEST` mostra o mesmo veredito com p e as contagens em que ele se baseia.

### Mapa de respostas

Cada resposta como um pequeno sinal, em grupos por categoria. Uma olhada mostra onde respostas perderam pontos ou mudaram, e escolher um sinal abre a resposta que ele representa.

O quadro se chama **Todas as respostas**. Cada linha é uma categoria, e cada coluna é **Repetidas** ou **Novas**. A pontuação fica antes dos sinais e, em uma comparação, são a anterior e a posterior. Ali, um sinal preenchido é diferente da referência.

| Sinal | Aparência | Significado |
| --- | --- | --- |
| **Nota menor** | Vermelho preenchido, seta para baixo | Menos pontos que na referência. |
| **Nota maior** | Verde preenchido, seta para cima | Mais pontos que na referência. |
| **Perdeu a nota** | Âmbar preenchido, traço | Com nota na referência, sem nota agora. |
| **Agora com nota** | Cinza preenchido, sinal de mais | Sem nota na referência, com nota agora. |
| **Nota máxima** | Verde claro, marca de certo | Todos os pontos. |
| **Abaixo da nota máxima** | Vermelho claro, X | Pelo menos um ponto perdido. |
| **Só formato** | Contorno vermelho, linhas de texto | Conteúdo certo na forma errada. Mesmo assim perde pontos. |
| **Sem nota** | Contorno âmbar tracejado, traço | Sem pontuação. Não conta como errada. |
| **Mesma nota** | Cinza, sinal de igual | Aparece ao lado de uma pontuação, nunca no mapa. |

Com muitas respostas, os sinais encolhem e perdem os ícones. Então um triângulo que aponta para baixo teve nota menor, um que aponta para cima teve nota maior, um círculo preenchido perdeu a nota, e um anel agora tem nota. Um quadrado claro tem nota máxima, e um com contorno está abaixo dela. Um contorno com uma linha dentro é só formato, e um tracejado está sem nota.

A linha acima do mapa explica os sinais que aparecem e os conta, por exemplo **2 com nota menor** ou **2 perderam a nota**. Ali, só formato aparece como **com conteúdo certo e formato errado**.

Pare o ponteiro sobre um sinal para ler o ID da pergunta, a habilidade e a nota. Escolha-o para ler a resposta. Com o teclado, pressione Tab até um sinal do mapa ter contorno, mova-se com as setas e pressione Enter.

Em uma comparação:

- Uma resposta repetida com a mesma nota que antes tem um sinal claro ou só com contorno, que mostra essa nota. Mesmo assim, ela conta entre as que mudaram se o método de dar nota é outro.
- A coluna das novas mostra só a **execução mais recente**. Um sinal das novas é aberto em **Este snapshot**, porque não tem uma resposta anterior.
- O mapa conta respostas, enquanto a primeira linha da página conta perguntas. Os números são diferentes quando as perguntas têm várias tentativas ou quando uma resposta recebeu nota por outro método que antes.

No terminal, `modelshot inspect SNAPSHOT --list` mostra uma linha para cada resposta.

### Antes de tirar conclusões

As ressalvas que valem para esta comparação. Leia-as antes de dizer que um modelo melhorou ou piorou, porque uma pontuação menor tem muitas causas possíveis.

A lista fica ao lado do mapa de respostas ou, em uma janela estreita, abaixo dele. Ela cita o que o Modelshot encontrou nesses dois arquivos, como dados simulados, respostas que ficaram de fora ou perguntas novas que estavam nas duas execuções. [Limitações de uma comparação](#limits-of-a-comparison) explica cada linha.

Uma ressalva está sempre ali: **Uma única comparação não comprova uma mudança duradoura em um modelo. Recheque de novo para ver se ela se mantém.**

Se há configurações diferentes, vem em seguida uma linha como **2 configurações são diferentes entre as duas execuções.** O botão **Ver quais** abre a aba **Análise**, onde elas aparecem em **Configurações diferentes**.

Uma boa ordem para verificar uma queda:

1. Olhe a [cobertura](#graded-coverage). Respostas ausentes podem deslocar uma pontuação.
2. Olhe as configurações que são diferentes. Um limite de saída menor pode cortar respostas.
3. Leia as respostas que mudaram. O conteúdo certo em uma forma nova não é o mesmo que uma resposta errada.
4. Leia [quanta certeza](#how-sure-a-comparison-is) há na diferença.
5. Veja se as [novas](#fresh-score) mudaram na mesma direção.
6. Recheque em outro momento.

Depois diga o que você viu, e não por que aconteceu. “Nove de 25 perguntas repetidas tiveram pontuação menor nesta data com estas configurações” é o que os arquivos mostram. “O modelo foi piorado” não é.

No terminal, `modelshot compare BASELINE LATEST` mostra os mesmos avisos.

### Respostas

A lista de respostas à esquerda, com a que você está lendo à direita. Filtros e uma pesquisa encurtam a lista, e as setas do teclado levam você de resposta em resposta.

Os filtros ficam abaixo do campo de pesquisa, cada um com o número de respostas:

| Filtro | O que mostra |
| --- | --- |
| **Mudaram** | Só em uma comparação: outra pontuação, uma nota ganha ou perdida, ou outro método de dar nota. |
| **Abaixo da nota máxima** | Respostas que perderam pelo menos um ponto. |
| **Sem nota** | Respostas sem pontuação. |
| **Todas** | Todas as respostas. |

**Abaixo da nota máxima** e **Sem nota** só aparecem quando há respostas assim. A lista se abre com o primeiro filtro desta tabela que contém alguma. Outra escolha sua vale até você abrir outro snapshot.

Uma comparação lista só as respostas repetidas, porque as perguntas novas são diferentes de uma execução para outra. Para ler as respostas novas, escolha **Este snapshot**.

**Pesquisar respostas** procura em IDs de perguntas, categorias e habilidades, e não no texto de uma resposta. No seu próprio benchmark, também encontra as primeiras palavras de uma pergunta, que são o nome dela na lista. O que você digitou fica ali até você apagar, abrir outro snapshot ou escolher uma resposta em **Visão geral**. Se uma resposta que você espera não está na lista, olhe primeiro para este campo. Quando nada corresponde, você lê **Nenhuma resposta encontrada** e pode escolher **Limpar pesquisa**.

Cada linha mostra o sinal, a habilidade, a pontuação ou **Sem nota** e o ID da pergunta. Depois do ID vem a tentativa, como **tentativa 2**, se as perguntas foram feitas várias vezes. Uma pequena observação diz o que há de especial: a pontuação anterior, como **antes: 100,0%**, **Agora sem nota**, **Agora com nota**, **Regras da nota mudaram**, **Só formato**, **A avaliar**, **Sem nota** ou um [status](#response-statuses). **A avaliar** indica um texto escrito que aguarda sua [avaliação](#review-an-answer).

Para percorrer a lista:

- Pressione a seta para baixo ou J para a próxima resposta, e a seta para cima ou K para a anterior. Enquanto você digita no campo de pesquisa, só as setas fazem isso.
- Ou use os dois botões de seta acima dos dados, **Próxima resposta** e **Resposta anterior**. **3 de 12** ao lado deles é o seu lugar na lista.

Arraste a linha entre a lista e os dados para dar mais espaço a um dos dois. O Modelshot se lembra da largura. Um clique duplo na linha restaura a largura original. Com o teclado, pressione Tab até a linha ficar marcada e depois a seta para a esquerda ou para a direita.

No terminal, `modelshot inspect SNAPSHOT --list` as lista, com `--only below` ou `--only ungraded` para uma parte. `modelshot compare BASELINE LATEST --only changed` mostra as que mudaram.

### Dados de uma resposta

A pergunta, a resposta esperada, o que o modelo escreveu e o motivo de cada ponto perdido. Leia isto antes de confiar em uma pontuação, porque mostra de que o número é feito.

As primeiras linhas citam a habilidade, a categoria, o ID da pergunta e, se há várias, a tentativa. Abaixo delas:

- **Pergunta** é o texto que foi enviado ao modelo.
- **Resposta esperada** é a resposta certa conhecida. O modelo nunca a recebeu. O texto cinza abaixo a explica.
- **Resposta do modelo** é o que voltou, exatamente como foi registrado. Os sinais que o modelo usou para negrito, títulos ou código aparecem como simples sinais e não viram formatação. Uma linha longa continua na seguinte se a janela é estreita demais. **Texto vazio** significa que não havia nenhum caractere.
- **Motivo da nota** lista cada regra com os pontos dela, como **1/1 Resposta exata**. Para um ponto perdido, também mostra o que era esperado e o que foi encontrado.

Você pode selecionar qualquer parte desses textos, e um botão em cada um copia tudo. Um texto com mais de 24 linhas ou cerca de 3.200 letras é encurtado até você escolher **Mostrar todas as 40 linhas** ou **Mostrar o texto inteiro**. **Mostrar menos** o recolhe de novo.

Ao lado de **Motivo da nota** está quem deu a nota: **Verificação automática**, **Avaliação humana** ou **Modelo juiz**. Veja [Como as respostas recebem nota](#how-answers-are-graded).

Em uma comparação, **Antes** e **Depois** ficam lado a lado com as pontuações, ou um abaixo do outro se há pouco espaço. As linhas diferentes têm um fundo colorido e uma barra à esquerda, e nas palavras diferentes a cor é mais forte. A cor não afeta a pontuação. Se nada é diferente, você lê **As duas respostas são idênticas, caractere por caractere.** Uma mudança que não se vê tem uma linha própria: **As palavras são idênticas. Só as quebras de linha são diferentes, como uma no final.**

Se nada voltou, você lê **Sem resposta** e o [status](#response-statuses). Uma resposta que foi cortada ou não foi confirmada aparece, mas **Sem nota** diz que ela fica de fora. Em uma resposta completa, **Sem nota** traz um destes motivos:

| Mensagem | Significado |
| --- | --- |
| **Aguarda a avaliação dos critérios por uma pessoa ou por um modelo juiz.** | Um texto escrito precisa de uma [avaliação](#review-an-answer). |
| **A execução de código não foi permitida desta vez, por isso este programa foi salvo e não foi executado.** | A caixa da [execução de código](#code-execution) não estava marcada. |
| **Não havia uma sandbox segura disponível, por isso este programa não foi executado. Os diagnósticos dizem o que é necessário.** | O lugar protegido para programas, que precisa do Docker, não estava pronto. Veja [Execução de código](#code-execution). |
| **O tempo limite da sandbox foi ultrapassado. Sem nota.** | O programa demorou demais. |

Algumas partes ficam recolhidas. Escolha uma linha para abri-la:

- **Mais 28 critérios perderam pontos** e **3 critérios receberam todos os pontos** encurtam uma lista longa de regras.
- **Metadados da resposta** traz o status, o nome do modelo, a versão e o número da solicitação que voltaram, o tempo em milissegundos, os tokens, os envios anteriores que falharam e qualquer custo informado. Tokens são os pedaços de texto que os provedores contam. **desconhecido** significa que o provedor não informou.
- **Testes e diagnósticos** traz os casos de teste de um programa. Acima dele fica o caso mais simples que deu errado, como **Menor falha observada, valendo pontos** ou **Menor falha observada, diagnóstico**. Casos de diagnóstico são testes extras que nunca mudam a pontuação.
- **Nota original e histórico de avaliações** traz todas as notas anteriores.
- **Respostas inutilizáveis do juiz (nota mantida)** traz respostas de um [modelo juiz](#ai-judge) que não puderam ser usadas.

Em **Este snapshot**, uma resposta completa tem o botão **Avaliar resposta**, ou **Avaliar esta resposta** se ela aguarda uma nota. Veja [Avaliar uma resposta](#review-an-answer).

No terminal, `modelshot inspect SNAPSHOT --task ID` mostra tudo isso. `--text` mostra a pergunta e as respostas como foram escritas, e `--field answer`, só um desses textos.

### Status das respostas

Diz o que aconteceu com uma solicitação e por que uma resposta pode não ter nota. Uma solicitação que falhou nunca conta como resposta errada.

| Status | O que aconteceu | O que você pode fazer |
| --- | --- | --- |
| **Completa** | A resposta chegou inteira. | Nada. Se ela não tem nota, veja [Dados de uma resposta](#evidence-for-one-answer). |
| **Ausente** | A folha de respostas não tinha uma resposta aqui. | Preencha-a e importe de novo. Veja [Importação de respostas](#manual-import). |
| **Tempo esgotado** | A resposta demorou demais. | Aumente [Tempo limite](#timeout). |
| **Limite do provedor** | Você enviou perguntas com mais frequência do que o provedor permite. | Espere ou aumente [Reenvios](#retries). |
| **Erro de conexão** | A solicitação falhou no caminho. | Verifique a rede ou seu servidor local. |
| **Erro do provedor** | O provedor devolveu um erro. | Leia o código dele, como `HTTP 500`, em **Metadados da resposta**. |
| **Recusa em responder** | O provedor informou uma recusa ou um filtro. | Leia o texto, se houver algum. |
| **Cortada** | A resposta foi cortada no limite de saída ou no tamanho que o modelo suporta. | Aumente o [Limite de tokens de saída](#output-token-cap). |
| **Limite da execução** | Não foi enviada. A execução atingiu um limite que você definiu. | Aumente [Máx. de solicitações](#max-requests) ou o [valor em USD](#stop-after-reported-usd). |
| **Cancelada** | A execução foi parada antes desta pergunta. | Deixe a próxima execução terminar. |
| **Interrompida** | A execução terminou antes de a resposta ser salva. | Execute de novo. |
| **Não enviada** | O Modelshot desistiu depois de falhas anteriores. | Procure a causa nas respostas anteriores que falharam. |
| **Descartada** | A resposta continha sua chave de API e não foi guardada. | Verifique o servidor e o prompt do sistema. Considere uma nova chave. |
| **Não confirmada** | Um servidor local não disse que a resposta estava completa. | Leia o texto. Ele é guardado, mas não recebe nota. |
| **Resposta inválida** | A resposta não tinha um texto utilizável ou tinha mais de 32 KiB, cerca de 32.000 letras. Ou um provedor na nuvem a encerrou de um modo que o Modelshot não conhece. | Leia o texto, se houver algum. Verifique o [endereço](#server-address) de um servidor local. |

O valor em USD também encerra a execução depois de uma solicitação cujo custo não foi informado ou foi cobrado de uma conta vinculada. Nesse caso, um valor maior não ajuda.

Os dados da resposta, os **Metadados da resposta** e o [Arquivo salvo](#record) usam um nome mais longo para quatro deles: **Não enviada por causa do limite de solicitações ou da parada por gasto**, **Não enviada após falhas anteriores**, **Repetição de credencial bloqueada (resposta descartada)** e **Motivo do término desconhecido (conclusão não confirmada)**.

O Modelshot desiste depois de uma chave recusada, de uma resposta descartada ou de três falhas iguais seguidas. Só **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** e **Erro do provedor** contam como essas falhas. Depois de **Resposta inválida**, **Cortada** ou **Recusa em responder**, ele continua com a próxima pergunta. Ele também desiste quando o provedor pede uma espera de mais de 30 segundos ou maior que o seu tempo limite. As perguntas restantes recebem o status **Não enviada**, mesmo quando a causa foi o limite do provedor.

> Uma solicitação que falhou ainda pode ter sido cobrada. Isso vale principalmente para **Tempo esgotado** e **Interrompida**.

Um status em um arquivo salvo não pode ser mudado. Corrija a causa e depois recheque ou crie um novo snapshot. [As solicitações falham](#requests-fail) trata das causas em detalhe.

No terminal, `modelshot inspect SNAPSHOT --only ungraded` mostra o status de cada resposta sem nota e o motivo que o provedor informou.

### Como as respostas recebem nota

Regras fixas verificam a maioria das respostas, por isso a mesma resposta sempre recebe a mesma pontuação. Só os textos escritos precisam de uma pessoa ou de outro modelo para avaliá-los.

Cada pergunta tem uma destas regras:

| Regra | Pontos | O que os garante |
| --- | --- | --- |
| **Texto exato** | 1 | Os mesmos caracteres da resposta esperada. Um espaço ou uma palavra a mais perde o ponto. |
| **Campos JSON** | 1 pela forma, 1 por campo | Exatamente os campos pedidos, cada um com o valor certo. |
| **Resposta curta** | 1 | O texto depois de “The answer is:” está certo. Sem essas palavras, a primeira linha precisa ser a resposta. Maiúsculas e parte da formatação não importam. |
| **Avaliada por uma pessoa** | 1 por critério | Uma pessoa ou um modelo juiz diz que o critério foi atendido. |
| **Programa em Rust** | 31 | O programa é executado, e cada um dos 30 casos de teste está certo. |

JSON é uma forma rígida de escrever valores com nome, como `{"total": 7}`. O [Exemplo público](#public-example) e alguns benchmarks do marketplace usam **Resposta curta**, e [suas próprias perguntas](#how-to-check-the-reply) também podem usá-la. Rust é uma linguagem de programação. Um programa que não pode ser compilado ou que termina com um erro não recebe nada. Um programa que não foi executado não tem nota.

**Sem nota** no lugar dos pontos significa que não havia nada para receber nota ou que ninguém avaliou ainda. Uma resposta assim fica fora da média. Veja [Cobertura das notas](#graded-coverage).

No benchmark incluído no aplicativo, as perguntas sobre JSON e sobre regras usam **Campos JSON**, e as outras usam **Texto exato**. As [perguntas extras](#extra-tasks) acrescentam um reparo de código com campos JSON, um texto escrito e um programa em Rust. A pontuação de uma resposta são os pontos dela divididos pelos pontos possíveis.

Uma resposta pode ter o conteúdo certo e ainda assim perder pontos pela forma, por exemplo um número certo entre sinais de código. Os pontos continuam perdidos, porque a pergunta pediu aquela forma. Em **Texto exato** e **Campos JSON**, uma linha abaixo de **Motivo da nota** separa as duas coisas, como **Conteúdo confere · Formato não confere**, e dá o motivo:

- **confere** ou **não confere** depois de **Conteúdo** diz se a essência estava certa.
- Depois de **Formato**, diz se a forma estava certa.
- **não verificado** significa que essa verificação não conseguiu decidir.

O Modelshot marca uma resposta como **Só formato** quando consegue saber que o conteúdo está certo. Ele só reconhece casos simples. Se o modelo pôs uma resposta certa no meio de frases, a linha pode dizer **não verificado**, e só você consegue ver isso.

Uma [avaliação](#review-an-answer) toma o lugar da nota automática. A original fica no arquivo.

No terminal, `modelshot inspect SNAPSHOT --task ID` mostra cada regra e os pontos dela.

### Avaliar uma resposta

Avalie você mesmo uma resposta e registre por quê. Use isto para textos escritos, que não têm pontuação automática, ou quando você discorda de uma nota automática.

1. Abra o snapshot, escolha **Este snapshot**, depois **Respostas** e selecione a resposta.
2. Escolha **Avaliar esta resposta** se ela aguarda uma nota ou **Avaliar resposta** se já tem uma. Só respostas com o status **Completa** têm esse botão. Em uma janela larga, o formulário mostra ao lado a resposta do modelo, a pergunta e a resposta esperada.
3. Digite seu nome ou suas iniciais em **Nome de quem avalia**.
4. Em cada critério, escolha **Não atende** ou **Atende**. No início, nada está selecionado.
5. Escreva seu motivo no campo abaixo, por exemplo a frase que decidiu. Ele é obrigatório, por isso o campo diz **Por quê? Obrigatório**.
6. Escolha **Salvar avaliação**.

Uma pergunta que pede um texto escrito tem critérios próprios, que valem um ponto cada. Qualquer outra pergunta só tem um: **A resposta atende por completo à pergunta, inclusive no formato pedido?** Sua avaliação dá então a nota máxima ou nada.

Salvar cria um novo snapshot e o abre. Você lê **Avaliação salva em um novo snapshot. O anterior continua como estava.** A nota original fica com a resposta em **Nota original e histórico de avaliações**. A lista mantém o filtro e a pesquisa. Em **Sem nota**, ela passa para a próxima resposta que aguarda, por isso você pode avaliar uma após a outra. Cada avaliação cria mais um snapshot, e o mais novo contém todas as suas avaliações.

O que você escreveu não se perde por acidente. Esc só fecha o formulário enquanto ele está vazio. Depois disso, ele continua aberto e diz **Salve esta avaliação ou escolha “Cancelar” para descartá-la.** O botão **Cancelar** o fecha e descarta o que você escreveu. Se você fechar o Modelshot, ele pergunta antes.

> Seu nome e seus motivos são salvos no snapshot e aparecem nos relatórios completos.

Se falta algo, uma mensagem diz o quê: **Digite o nome de quem avalia (até 256 bytes).**, **Diga se a resposta atendeu ao critério 1.** ou **Diga o motivo no critério 1 (até 2.048 bytes).** Um byte é mais ou menos uma letra.

Uma comparação só pareia respostas que receberam nota pelo mesmo método. Se você avalia uma resposta em um snapshot, avalie a mesma resposta no outro. Snapshots com uma avaliação ficam fora do [histórico de pontuações](#score-history).

No terminal, `modelshot review SNAPSHOT` lista as respostas que aguardam você, e `modelshot review SNAPSHOT --task ID` mostra uma delas e como dar a nota.

### Arquivo salvo

Os fatos básicos de um snapshot: quem respondeu, quando, quanto foi perguntado e o que se sabe do custo. É a primeira parte da aba Detalhes.

| Linha | Significado |
| --- | --- |
| **Provedor** | O serviço ou programa que recebeu as perguntas. |
| **Criado** | Quando o snapshot foi criado, em UTC. Depois de uma avaliação ou de um recálculo de notas, é a hora dessa etapa. |
| **Respostas** | Quantas respostas têm cada [status](#response-statuses). |
| **Plano** | As perguntas por grupo e nível e as respostas planejadas. |
| **Gasto** | O custo, até onde foi informado. |
| **Cobrança** | O que este provedor informa e o que não informa. |
| **Tipo** | Como o snapshot surgiu. |
| **Integridade** | Se o conteúdo corresponde à soma de verificação. |
| **Arquivo** | Onde o arquivo está. |

**Plano** resume as perguntas. Em **6 repetidas (2/2/2)**, os três números são as perguntas dos níveis 1, 2 e 3. **sem perguntas novas · benchmark fixo** significa que o benchmark não tem perguntas novas.

**Gasto** diz **Gasto exato indisponível** se nada foi informado. Só o OpenRouter informa quanto custou uma solicitação, por exemplo **0,0024 USD informados pelo OpenRouter para 2 respostas**. O valor pode ser uma soma parcial. **total indisponível** significa que algumas solicitações não tinham um custo informado ou que uma conta vinculada pode cobrar à parte. Em uma execução simulada, diz **Nenhum. Respostas simuladas nunca são cobradas.**

**Tipo** é um destes:

- **Referência**: um primeiro snapshot. Não precisa ser o que você fixou.
- **Rechecagem**: a repetição de um snapshot anterior.
- **Avaliação humana**: uma resposta foi avaliada por uma pessoa ou por um modelo.
- **Recálculo de notas**: as respostas salvas receberam nota de novo.
- **Falha do modelo juiz**: um modelo juiz não deu uma avaliação utilizável.
- **Recuperação**: salvo a partir de uma execução interrompida.
- **Demonstração**: gravado pela primeira versão do Modelshot.

**SHA-256 verificado** significa que o conteúdo corresponde à soma de verificação guardada com ele, ou seja, o arquivo não foi danificado nem alterado por acidente. Isso não prova quem escreveu o arquivo nem que as respostas são reais. Quem altera um arquivo de propósito pode calcular uma nova soma de verificação.

A aba **Visão geral** mostra um resumo disso em **Esta execução**, com o nome do **Benchmark** e o número de **Perguntas**. Abaixo da lista, **Recalcular notas offline** verifica as pontuações de novo. Veja [Recalcular notas offline](#regrade-offline).

No terminal, `modelshot inspect SNAPSHOT` começa com esses fatos. `modelshot verify SNAPSHOT` verifica o conteúdo e as notas automáticas.

### Recalcular notas offline

Dá nota de novo às respostas salvas, neste computador, e compara o resultado com as pontuações salvas. Não envia nada e não custa nada.

O botão está em **Detalhes**, abaixo de [Arquivo salvo](#record). Você deve ver esta mensagem: **O recálculo offline confirmou todas as notas salvas. Não há mudanças para salvar.** Ela significa que cada nota automática resulta da resposta salva e das regras.

Um novo snapshot só é salvo se uma pontuação muda. Isso não deveria acontecer, porque o Modelshot faz a mesma verificação cada vez que abre um arquivo e recusa um arquivo com outras pontuações.

O recálculo não:

- pergunta de novo ao modelo
- executa de novo um programa salvo. Ele usa a saída que foi registrada.
- muda uma [avaliação](#review-an-answer) nem consulta um [modelo juiz](#ai-judge)

Para dar nota a uma resposta que não tem, veja [Status das respostas](#response-statuses) e [Avaliar uma resposta](#review-an-answer). O recálculo não pode fornecê-la.

O comando `modelshot regrade` faz o mesmo, mas sempre grava um arquivo novo. Veja [Comandos de notas e avaliação](#grading-and-review-commands).

No terminal, use `modelshot regrade SNAPSHOT`.

### Modelo juiz

Um segundo modelo que dá nota a textos escritos. O aplicativo mostra as avaliações e o custo dele, mas só um comando digitado pode iniciar um modelo juiz.

A seção só aparece em **Detalhes** se um modelo juiz foi usado. Ela tem estas linhas:

- **Juiz** é o provedor do modelo juiz. O nome do modelo está junto à resposta, em **Nota original e histórico de avaliações**.
- **Respostas** conta as respostas dele e quantas chegaram **sem avaliação utilizável**.
- **Gasto** é o custo informado, como um valor e **USD informados**. **(parcial)** significa que uma parte é desconhecida. **Gasto exato do modelo juiz indisponível** significa que nada foi informado.
- **Cobrança** diz o que este provedor informa e o que não informa.

Esse dinheiro não faz parte do gasto do modelo que você testa. Um snapshot avaliado por um modelo juiz também contém os custos anteriores de juiz do snapshot do qual foi feito, por isso não some os valores dos dois.

O comando avalia um texto escrito de cada vez:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` é o snapshot, e `replay-007` é o ID da pergunta na lista em [Respostas](#answers). O modelo juiz recebe a pergunta, a resposta esperada, os critérios e a resposta. Um provedor na nuvem também precisa de `--allow-remote`. O resultado é um novo snapshot. Veja [Comandos de notas e avaliação](#grading-and-review-commands).

> Um modelo juiz em um provedor na nuvem recebe sua pergunta e a resposta esperada dela, e o provedor pode cobrar de você cada solicitação.

A avaliação é a opinião de outro modelo. Ela pode estar errada, e palavras na resposta podem enganá-lo. Leia você mesmo alguns dos motivos. Eles ficam em **Motivo da nota**, com a indicação **Modelo juiz**.

Se a resposta do modelo juiz não pode ser usada, a nota anterior continua, e o comando termina com um erro. Mesmo assim, ela é salva junto à resposta, em **Respostas inutilizáveis do juiz (nota mantida)**.

No terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` consulta um modelo. Só o terminal pode iniciar isso.

### Pontuação por habilidade

A pontuação de cada tipo de pergunta em um snapshot. Mostra se os pontos perdidos se concentram em uma habilidade ou se espalham por todas.

Ela faz parte da aba **Detalhes**. Uma comparação mostra no lugar dela as [Variações por tipo de pergunta](#changes-by-task-group).

| Coluna | Significado |
| --- | --- |
| **Habilidade** | A categoria e a habilidade, como Raciocínio / Precedência. |
| **Grupo** | **Repetidas** ou **Novas**. |
| **Pontuação** | A média das perguntas com nota. Um traço significa nenhuma. |
| **Com nota** | Respostas com nota e respostas planejadas. Em âmbar se faltam algumas. |
| **Amplitude por pergunta** | Só com várias tentativas: quanto as pontuações de uma mesma pergunta diferem. |

Depois da contagem, você pode ler **1 erro só de formato**: conteúdo certo na forma errada.

Para a amplitude, o Modelshot toma a pontuação mais alta menos a mais baixa de cada pergunta e calcula a média dessas diferenças. Com 0,0%, cada pergunta repetida teve a mesma pontuação todas as vezes. Uma amplitude alta significa que respostas isoladas deste modelo dizem pouco. Um traço significa que nenhuma pergunta tem duas respostas com nota.

Com **Rápido**, cada linha contém uma só pergunta. Uma pontuação baixa ou máxima ali é uma resposta, e não uma habilidade. A observação **Pontuações extremas podem limitar a sensibilidade.** abaixo da tabela significa que uma pontuação de 100% não pode mostrar uma melhora, e uma de 0%, nenhuma piora.

Duas observações podem aparecer abaixo de uma habilidade com pelo menos 12 perguntas em um grupo, todas com nota:

- **Possível teto · tudo com nota máxima**: as perguntas podem ser fáceis demais para mostrar uma melhora.
- **Possível piso · tudo zero**: as perguntas podem ser difíceis demais para mostrar uma piora.

O benchmark incluído no aplicativo tem menos perguntas por habilidade, por isso você só encontra essas observações com um benchmark de um arquivo. Perguntas mais difíceis ou mais fáceis nesse arquivo podem então mostrar mais. Execuções simuladas nunca as recebem.

No terminal, `modelshot inspect SNAPSHOT --skills` mostra esta tabela.

### Modelo e configuração

O que você pediu, o que o provedor diz que respondeu e as configurações enviadas com cada solicitação. Olhe aqui quando duas execuções são diferentes e você quer saber por quê.

Faz parte da aba **Detalhes** e tem dois grupos.

**O que foi solicitado** é o que você escolheu:

| Linha | Significado |
| --- | --- |
| **Modelo** | O [identificador do modelo](#model-identifier) que você digitou. |
| **Alvo** | O que foi testado: **API**, **Modelo local**, **Simulação**, **Aplicativo para consumidores**, **Agente** ou **Desconhecido**. |
| **Endpoint** | O [endereço](#server-address) de um servidor local, se você definiu um. |
| **Limites** | [Tempo limite](#timeout), [reenvios](#retries) e [limite de solicitações](#max-requests). |
| **Parada por gasto** | O [gasto informado em USD](#stop-after-reported-usd) que encerra a execução, se você o definiu. |
| **Temperatura**, **Top-p**, **Esforço de raciocínio** | As configurações que você escolheu. |
| **Limite de saída**, **Prompt do sistema** | A resposta mais longa que você permitiu e o seu texto antes de cada pergunta. |
| **Ferramentas** | Se o modelo podia usar outros programas. O próprio Modelshot nunca permite isso. |
| **Não definidas** | Configurações que você deixou vazias e que o provedor decidiu. |
| **Tentativas**, **Seeds** | Quantas vezes cada pergunta foi feita e os números que escolheram as perguntas. |

Um benchmark de um arquivo acrescenta **Benchmark** e, se o arquivo os contém, **Autor**, **Licença**, **Fonte**, **Seleção** e **SHA-256**. Os quatro primeiros são afirmações do autor. **SHA-256** é uma soma de verificação do conteúdo do arquivo, que o Modelshot verifica.

**O que foi recebido** é o que o provedor disse e o que o Modelshot mediu:

| Linha | Significado |
| --- | --- |
| **Modelo**, **Versão**, **Host** | O modelo que respondeu, a versão dele e o serviço que o executou, nas palavras do provedor. |
| **Fingerprint** | Um código que alguns provedores enviam para a configuração atual deles. |
| **Digest local** | A soma de verificação de um arquivo de modelo no Ollama. |
| **Latência** | O tempo por resposta em milissegundos. |
| **Reenvios usados** | Solicitações que precisaram ser repetidas. |
| **Tokens de entrada**, **Tokens de saída**, **Tokens de raciocínio** | Os pedaços de texto que o provedor contou e em quantas respostas. |
| **Não informados** | Todo o resto que ninguém informou. Não significa zero nem desativado. |

Se as respostas vieram de várias versões ou de vários hosts, essas linhas se repetem.

Em **Latência**, metade das respostas levou no máximo a **mediana**, e 95 de cada 100 levaram no máximo o **p95**. O tempo inclui os reenvios e as pausas entre eles.

As configurações têm seções próprias: [Temperatura](#temperature), [Top p](#top-p), [Limite de tokens de saída](#output-token-cap), [Esforço de raciocínio](#reasoning-effort), [Prompt do sistema](#system-prompt) e [Seed](#seed).

Em uma comparação, a aba **Análise** cita as diferenças em **Configurações diferentes**. Veja [Limitações de uma comparação](#limits-of-a-comparison).

Um provedor pode manter o nome de um modelo e trocar o que está por trás dele. Um nome, uma versão ou um fingerprint igual não prova que o mesmo modelo respondeu.

No terminal, `modelshot inspect SNAPSHOT` lista o que foi solicitado e o que o provedor informou.

### Variações por tipo de pergunta

As pontuações antes e depois em cada categoria, com cada variação desenhada em uma mesma escala. Mostra de que tipos de pergunta vem uma diferença.

É a parte principal da aba **Análise** em uma comparação. **Repetidas, todas** e **Novas, todas** cobrem o benchmark inteiro, e as categorias ficam abaixo de cada uma.

| Coluna | Significado |
| --- | --- |
| **Antes**, **Depois** | As duas pontuações. Os números pequenos são as respostas com nota e as planejadas, em âmbar se faltam algumas. |
| **Variação** | A diferença em pontos percentuais. |
| O gráfico | Um ponto na posição da variação. Uma barra mostra o intervalo de 95%. Em uma janela muito estreita, ele não aparece. |
| **Teste exato** | p das repetidas. Uma categoria também tem **Holm** embaixo. |

**Antes** e **Depois** usam só o que tem nota pelo mesmo método nas duas execuções. Por isso, podem ser diferentes das pontuações que cada snapshot mostra sozinho. Um traço significa que nenhuma pergunta desse grupo recebeu nota da mesma forma nas duas.

Um ponto é vermelho para menor, verde para maior e cinza para nenhuma mudança. Um ponto vazado não tem intervalo. Os motivos habituais são poucas perguntas, respostas que quase não variam ou perguntas novas que estavam nas duas execuções. Pare o ponteiro sobre uma linha para ler o motivo.

O teste exato e o intervalo são explicados em [Quanta certeza há em uma comparação](#how-sure-a-comparison-is). Na estatística, o teste se chama teste exato de McNemar. Ele conta as respostas que passaram da nota máxima para menos, ou o contrário. Um traço significa que não há teste. É assim em todas as novas e nas perguntas que foram feitas várias vezes.

Com várias categorias, uma delas pode passar da linha de 5% por sorte. **Holm** é o p depois de uma correção para isso, que leva o nome do autor dela. Ele nunca é menor que p. Em uma categoria, leia **Holm**. Em **Repetidas, todas**, leia p.

Um exemplo de uma execução simulada com **Normal**: **Repetidas, todas** caiu 36,0 pp com p = 0,0039. Programação perdeu todas as suas cinco perguntas, o que dá p = 0,0625 e Holm 0,3125. Portanto, a queda geral seria rara por acaso, mas cinco perguntas são poucas para ter certeza só sobre programação.

Escolha sua pergunta antes de olhar. Se você procura em muitas linhas a maior variação, a sorte sozinha muitas vezes mostra uma.

No terminal, `modelshot compare BASELINE LATEST --skills` mostra a pontuação de cada habilidade nos dois snapshots.

### Limitações de uma comparação

Lista o que pode tornar esta comparação enganosa, como foi encontrado nos dois arquivos. Cada linha cita algo para verificar antes de confiar na diferença.

Fica na aba **Análise**, em **Como ler esta tabela**, ao lado da tabela ou, em uma janela que não é larga, abaixo dela. Primeiro você lê quantas respostas foram pareadas, como **25/25 tentativas de perguntas repetidas pareadas.**, e por que falta um intervalo. Os motivos habituais são poucas perguntas ou respostas que quase não variam. O conselho **Experimente o tamanho Aprofundado** se refere ao tamanho **Aprofundado**. Ele não ajuda com [perguntas extras](#extra-tasks) com nota, porque cada uma é um grupo de uma só pergunta nas novas.

Depois, **Limitações desta comparação** lista o que se aplica:

| A linha começa com | O que significa para você |
| --- | --- |
| **SIMULAÇÃO** | Respostas predefinidas. Nada aqui trata de um modelo real. |
| **PARCIAL** | Respostas tinham nota antes e agora não têm. |
| Um número e **ficaram de fora** | Quantas respostas não puderam ser comparadas. |
| **Mesmo snapshot nos dois lados** | Você escolheu o mesmo snapshot duas vezes. |
| **Ordem invertida** | A referência e o mais recente estão trocados. Troque-os de lugar. |
| **A segunda execução não deriva diretamente** | O mais recente não foi criado como uma rechecagem exatamente desta referência. Mesmo assim, as perguntas correspondem. |
| **Há um histórico de avaliações** | Uma pessoa ou um modelo juiz avaliou uma resposta em um dos arquivos. Olhe essas respostas. |
| **Há prompts em comum nas perguntas novas** | Algumas perguntas novas estavam nas duas execuções, por isso as novas não recebem um intervalo. |
| **As quantidades de cada operação nas perguntas novas são diferentes** | A composição das perguntas novas mudou. Veja [Operações das novas](#fresh-operations). |
| **Os grupos de perguntas novas com métodos de avaliação misturados** | Grupos que receberam nota de formas diferentes ficaram de fora. |
| **As pontuações das repetidas e das novas se afastaram mais** | A distância entre as duas pontuações cresceu 5 pontos ou mais. |

A última linha usa a palavra contaminação. Ela significa que um modelo já viu as perguntas antes, por exemplo no treinamento. Uma distância que cresce, sozinha, não mostra isso.

Se grupos ficaram de fora, você pode comparar por um só método de dar nota com `modelshot compare` e a opção `--method`. O aplicativo não tem essa escolha.

Mais uma linha conta as notas menores em que só a forma estava errada, por exemplo **3/9 tentativas de perguntas repetidas com nota menor têm o conteúdo certo e um erro de formato.** Leia essas respostas antes de dizer que estão erradas.

**Configurações diferentes** lista cada configuração com o valor dela nas duas execuções, como “temperatura: de sem valor para 0,2”, na linha de comando `temperature from unset to 0.2`. Uma configuração alterada pode explicar uma pontuação que mudou. A lista só deixa de fora [Parar após gasto informado (USD)](#stop-after-reported-usd), que cada snapshot mostra como **Parada por gasto** se foi definido. Um prompt do sistema, uma versão do aplicativo ou um nome de modelo devolvido que seja diferente só é mencionado, sem os valores. Se o provedor não informa nada, o Modelshot não pode ver uma mudança do lado dele.

**Operações das novas por nível do plano** encerra a lista. Veja [Operações das novas](#fresh-operations).

Uma lista vazia não torna uma comparação segura. Os arquivos não mostram tudo o que pode ser diferente, como a carga do serviço naquele momento.

No terminal, `modelshot compare BASELINE LATEST --details` as lista.

### Operações das novas

Conta quantas perguntas novas de cada variedade as duas execuções continham. Se a composição é diferente, a pontuação das novas pode mudar sem nenhuma mudança no modelo.

Uma operação é uma variedade de um tipo de pergunta. As perguntas com números inteiros, por exemplo, pedem uma equação, uma mediana ou uma quantidade de pares. A lista fica no fim da aba **Análise**, em **Operações das novas por nível do plano**, e se lê assim:

- **Raciocínio com inteiros N1 / mediana · de 1 para 1**

Isso significa: nível 1, uma pergunta assim na referência e uma no mais recente. **N1** a **N3** são os [níveis](#difficulty).

O que fazer com isso:

- Números iguais são o normal. Uma rechecagem planeja as mesmas variedades e só muda os números e as palavras delas.
- Números diferentes podem ocorrer em snapshots de uma versão mais antiga do Modelshot. Nesse caso, **As quantidades de cada operação nas perguntas novas são diferentes dentro dos níveis do plano** também aparece entre as [limitações](#limits-of-a-comparison). Confie então mais na pontuação das repetidas.

Números iguais não provam que os dois conjuntos tinham a mesma dificuldade. A lista só cobre as perguntas incluídas no aplicativo que têm variedades. Ela não aparece em um benchmark de um arquivo.

No terminal, `modelshot compare BASELINE LATEST --details` também mostra essas contagens.

### Exportar um relatório

Salva um snapshot ou uma comparação como um arquivo de página da web que qualquer pessoa abre em um navegador, sem rede. Você escolhe quanto texto privado entra nele.

1. Abra o resultado e escolha **Exportar relatório**. O botão não aparece enquanto dois snapshots não podem ser comparados.
2. Escolha **Dados completos** ou **Só dados agregados**.
3. Abra **Snapshots selecionados** para conferir o que entra.
4. Escolha **Exportar snapshot em HTML…** ou **Exportar comparação em HTML…** e depois uma pasta e um nome. Os dois já vêm preenchidos, por isso você também pode salvar na hora.

A pasta é `exports` na sua [pasta de dados](#data-folder). O nome é a hora da exportação em UTC, por exemplo `modelshot-2026-12-22T14-05-09.123Z.html`. Assim cada relatório tem um nome próprio, e os nomes ficam em ordem de hora. Você pode digitar outro. `.html` é acrescentado se você o deixar de fora.

Uma confirmação começa com **Relatório salvo em** e cita o arquivo. Um arquivo existente nunca é substituído. Nesse caso, digite outro nome.

| Opção | O que o arquivo contém |
| --- | --- |
| **Dados completos** | Perguntas, respostas esperadas, respostas do modelo, configurações, custo e avaliações. |
| **Só dados agregados** | Pontuações, cobertura, número de respostas por status e as ressalvas de uma comparação. |

No início, **Dados completos** está selecionado.

> Um relatório completo contém prompts, respostas, configurações e dados de avaliações privados. Leia o arquivo você mesmo antes de enviá-lo a alguém.

**Só dados agregados** deixa de fora o modelo, o custo e todos os textos. Em um benchmark de um arquivo, traz só os totais, sem os nomes das categorias dele. As pontuações continuam lá, e quem conhece o benchmark ainda pode reconhecer a execução.

**Incluir histórico** aparece com **Dados completos** e está desativado no início. Acrescenta as pontuações e as datas de snapshots completos anteriores com o mesmo benchmark, modelo e configurações, mas não as respostas deles. O relatório desenha um gráfico com elas. A caixa fica cinza com **Ainda não há histórico para incluir.** se há menos de dois snapshots assim. Snapshots avaliados por alguém, com notas recalculadas, recuperados e parciais não têm histórico.

O relatório é uma só página com as partes **Overview**, **Metrics** e **Evidence** e um botão **Print report**. Em **Evidence**, você pode pesquisar e filtrar as respostas. Com **Só dados agregados**, essa parte não existe. O relatório não carrega nada da internet, mas precisa do JavaScript, a parte de programa de uma página da web. Sem ele, por exemplo em algumas prévias, você vê uma linha que pede para ativá-lo e títulos sem resultados. Salve o arquivo e abra-o em um navegador.

Um relatório serve para ler. O Modelshot não pode abri-lo nem rechecá-lo, por isso guarde também o snapshot. Para um arquivo JSON, use o comando `modelshot export`. Veja [Comandos de exportação e histórico](#export-and-history-commands).

No terminal, `modelshot export SNAPSHOT` grava o relatório, e `--redact` deixa só os totais.

## Benchmarks

Um benchmark é uma lista de perguntas com as respostas certas. Cada snapshot faz as perguntas de um deles e as faz de novo mais tarde para mostrar o que mudou. Este capítulo mostra quais benchmarks você tem, como olhar dentro de um deles e como trazer ou passar adiante um benchmark.

Para escrever suas próprias perguntas, vá para [Novo benchmark](#new-benchmark).

### Página Benchmarks

A página com todos os benchmarks deste computador: os que vêm com o Modelshot, os que você escreveu ou salvou e um exemplo público. Nada aqui entra em contato com um modelo nem custa dinheiro.

Escolha **Benchmarks** na barra lateral ou pressione Ctrl e 2. Se você não sabe por onde começar, encontre seu caso aqui:

| Você quer | Escolha |
| --- | --- |
| Medir um modelo sem escrever nada | **Rápido**, **Normal** ou **Aprofundado** |
| Perguntar sobre seu próprio assunto ou trabalho | **Novo benchmark** |
| Usar perguntas que estão em uma planilha | **Novo benchmark** e depois **Colar perguntas de uma planilha** |
| Abrir um arquivo que alguém enviou a você | **Importar benchmark…** |
| Encontrar benchmarks que outras pessoas compartilham | **Explorar o marketplace** |
| Usar ou mudar um benchmark que você salvou | A linha dele em **Sua biblioteca** |
| Ver como é um benchmark pronto | **BIG-Bench Extra Hard** |

A página tem três listas:

- **Incluídos no aplicativo** contém [perguntas que o próprio Modelshot cria](#built-in-benchmarks). Escolher uma linha abre um novo snapshot com elas.
- **Sua biblioteca** contém [os benchmarks que você salvou neste computador](#your-library). Escolher uma linha [mostra o que há dentro](#preview-a-benchmark).
- **Exemplo público** contém [perguntas publicadas que vêm com o aplicativo](#public-example).

Você pode visitar outras páginas e voltar. Um benchmark que você está lendo ou escrevendo continua ali. Para sair de um que você só está lendo, escolha **Voltar** ou escolha **Benchmarks** na barra lateral mais uma vez. Enquanto você escreve um benchmark, esta página mostra seu rascunho no lugar das listas. **Voltar** sai dele e pergunta antes se algo seria perdido.

No terminal, `modelshot benchmark list` mostra os benchmarks.

### Benchmarks incluídos no aplicativo

Três conjuntos prontos de perguntas que o Modelshot cria no seu computador. Com eles, você mede um modelo sem escrever nada. A única diferença entre eles é o número de perguntas.

| Linha | Perguntas | Repetidas e novas |
| --- | --- | --- |
| **Rápido** | 12 | 6 e 6 |
| **Normal** | 50 | 25 e 25 |
| **Aprofundado** | 100 | 50 e 50 |

As perguntas tratam de programação, matemática, raciocínio, instruções e contexto. As repetidas são as mesmas em cada [rechecagem](#recheck). As novas mudam a cada vez, por isso um modelo não pode sabê-las de cor. Veja [Pontuação das repetidas](#replay-score) e [Pontuação das novas](#fresh-score).

Escolher uma linha abre [Novo snapshot](#new-snapshot) com esse tamanho selecionado. Isso não inicia nada e não envia nada. Se um benchmark seu estava selecionado ali, o incluído no aplicativo toma o lugar dele. As [perguntas extras](#extra-tasks) ativadas nesse formulário se somam aos números acima.

Comece com **Rápido** para ver como tudo funciona. Mais perguntas demoram mais, custam mais com um provedor pago e tornam mais fácil notar mudanças pequenas. [Tamanho do benchmark](#benchmark-size) ajuda você a decidir.

Essas perguntas não são um arquivo. O Modelshot as gera a partir de um número chamado [seed](#seed). Por isso, você não pode abri-las, editá-las nem exportá-las nesta página. Mesmo assim, você pode ler cada pergunta antes de uma execução, no formulário de um novo snapshot ou na página que pede sua autorização. Veja [Perguntas de uma execução](#questions-in-a-run) e [Detalhes da solicitação](#request-details).

No terminal, `modelshot benchmark show quick`, `standard` ou `thorough` descreve um deles.

### Sua biblioteca

A lista dos benchmarks que você salvou neste computador. Escolha um para ler as perguntas dele, usá-lo em um snapshot, mudá-lo ou compartilhá-lo.

Um benchmark chega aqui de três formas:

- Você escreve um e escolhe **Salvar benchmark**. Veja [Salvar um benchmark](#save-a-benchmark).
- Você abre um arquivo ou o exemplo público e escolhe **Adicionar à biblioteca**. A mensagem é **Salvo na sua biblioteca.**
- Você baixa um do [marketplace](#marketplace-page).

Antes do primeiro, a lista diz **Você ainda não tem benchmarks próprios**.

Uma linha mostra o nome, a versão, o número de perguntas e há quanto tempo o arquivo foi gravado. Se duas pareceriam iguais, cada linha diz também o que só aquele benchmark tem: o autor, ou então os termos, ou então um sinal do arquivo. O benchmark mais novo vem primeiro. As outras versões com o mesmo nome vêm logo depois, por isso ficam juntas. Salvar uma mudança nunca substitui a versão anterior. Isso acrescenta outra linha.

| Controle | O que faz |
| --- | --- |
| Uma linha | Lê o arquivo de novo, verifica-o e [mostra o que há dentro](#preview-a-benchmark). |
| **Atualizar** | Lê a pasta de novo. Use depois de adicionar ou remover um arquivo fora do aplicativo. |
| **Explorar o marketplace** | Abre a [lista pública](#marketplace-page) de benchmarks que outras pessoas compartilham. |

**Não é possível ler este arquivo** aparece em uma linha se o arquivo está danificado ou foi alterado à mão. O nome na lista é então o nome do arquivo. Escolha a linha para ver o motivo e procure-o em [Um benchmark não é aceito](#a-benchmark-is-not-accepted).

Cada benchmark é um arquivo na pasta `benchmarks` da sua [pasta de dados](#data-folder). A página não tem um botão para excluir um deles. Exclua o arquivo nessa pasta e depois escolha **Atualizar**. Um arquivo `.modelshot-pack` que você copia para a pasta aparece na lista da mesma forma.

Cada snapshot guarda sua própria cópia das perguntas e respostas que usou. Por isso, você pode excluir um benchmark aqui e ainda ler, comparar e rechecar os snapshots feitos com ele.

No terminal, `modelshot benchmark list` mostra a biblioteca, e `modelshot benchmark add FILE` adiciona um benchmark.

### Importar um benchmark

Abre um arquivo de benchmark de outra pessoa ou de outro computador, ou um arquivo de texto com perguntas de uma planilha. Você vê tudo antes. Nada é salvo, enviado nem executado.

1. Na página **Benchmarks**, escolha **Importar benchmark…**. Você também pode digitar `import` em [Encontrar qualquer coisa](#find-anything) e pressionar Enter. Ou solte o arquivo na janela e continue no passo 3.
2. A janela **Importar benchmark** se abre na sua pasta de downloads ou, se ela não existe, na sua pasta pessoal. Depois da primeira vez, ela se abre na última pasta que você usou, até você fechar o Modelshot. Selecione o arquivo e escolha **Abrir**.
3. Olhe o que se abre e decida ali se você quer guardá-lo.

O que se abre depende da extensão do arquivo:

| Extensão | O que acontece |
| --- | --- |
| `.modelshot-pack` | A [prévia](#preview-a-benchmark) se abre. Escolha **Adicionar à biblioteca** para guardar o benchmark ou **Usar em novo snapshot** para executá-lo sem guardá-lo. Se você voltar sem nenhum dos dois, nada é guardado. |
| `.csv`, `.tsv` ou `.txt` | A página [Perguntas de uma planilha](#questions-from-a-spreadsheet) se abre com as perguntas que ela encontrou. Se você está escrevendo um benchmark, elas vão para ele. |
| `.xlsx`, `.xls`, `.ods` ou `.numbers` | Estes não podem ser abertos. A mensagem pede para salvar a planilha como CSV ou para copiar as duas colunas dela e colá-las. CSV é uma forma de texto simples que todo programa de planilhas consegue gravar. |

A janela lista só pastas e arquivos dos dois primeiros tipos. Para ver todos os arquivos, abra a lista no canto inferior direito e escolha **Todos os arquivos**.

O Modelshot lê um arquivo como texto e nunca executa nada dele. Um arquivo de benchmark pode ter até 4 MiB, cerca de quatro milhões de letras, e um arquivo de texto, até 1 MiB. Um arquivo é recusado se desrespeita uma regra, se foi alterado depois de salvo ou se contém uma chave de API que o Modelshot conhece nesta sessão. [Um benchmark não é aceito](#a-benchmark-is-not-accepted) explica as mensagens.

Um arquivo de benchmark traz uma soma de verificação, um código curto calculado a partir do conteúdo. Uma soma que corresponde mostra que o conteúdo não mudou no caminho. Ela não prova quem o escreveu, nem que as respostas estão certas, nem que você pode passá-lo adiante.

No terminal, use `modelshot benchmark add FILE`.

### Exemplo público

Um benchmark pronto com 30 perguntas de raciocínio já publicadas, que vem com o aplicativo. Abra-o para ver um benchmark completo ou execute-o para um desafio maior que o dos incluídos no aplicativo.

A linha é **BIG-Bench Extra Hard**. Escolhê-la abre a [prévia](#preview-a-benchmark) e não baixa nada. O nome dele na prévia, em um novo snapshot e nos resultados é `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, ou BBEH, é uma coleção pública de perguntas difíceis. Esta seleção tem 10 de aritmética em várias etapas, 10 sobre posições no espaço e 10 sobre ordem no tempo. Todas têm o nível 3 e são verificadas como [Resposta curta](#how-to-check-the-reply). Cada snapshot faz as mesmas 30, e cada uma vale 3,33 pontos de uma pontuação de 100.

Saiba isto antes de executá-lo com um modelo real:

- As perguntas são longas. Uma execução envia cerca de 27.000 [tokens](#words-used-in-the-app) de texto, sem contar as respostas. Essa é uma estimativa com quatro letras por token. Um provedor pago cobra por eles.
- Um modelo pode precisar de uma resposta longa para resolver uma pergunta. Uma resposta cortada não recebe nota. Se isso acontecer, aumente o [limite de tokens de saída](#output-token-cap).
- As perguntas não pedem uma linha que diga `The answer is:`, mas a verificação procura uma. Sem ela, só pode estar certa uma resposta cuja primeira linha é a solução e nada mais. Coloque `End your reply with one line in this form: The answer is: X` no [prompt do sistema](#system-prompt) e mantenha-o igual em todas as execuções.
- As perguntas são públicas. Um modelo pode tê-las visto no treinamento, por isso uma pontuação alta pode ser memória.
- A seleção é pequena e não oficial. Não compare a pontuação dela com resultados publicados e não a leia como uma medida de capacidade geral.

As perguntas pertencem aos autores delas e são compartilhadas sob a [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Se você mudar ou passar adiante uma cópia, mantenha o autor, os termos de reutilização e o texto sobre a fonte. Esse texto pede que as perguntas fiquem fora dos dados de treinamento.

No terminal, `modelshot benchmark show example` descreve este benchmark, e `modelshot snapshot --pack example` o usa.

### Ver a prévia de um benchmark

Mostra tudo o que há em um benchmark antes de você usá-lo: quem o escreveu, cada pergunta, cada resposta certa e como uma resposta é verificada. Ler não envia nada.

A página **Benchmark** se abre quando você escolhe uma linha da sua biblioteca ou o exemplo público, abre um arquivo de benchmark ou salva um que escreveu. Ela também mostra as perguntas de um benchmark do marketplace.

| Botão | O que faz |
| --- | --- |
| **Usar em novo snapshot** | Abre [Novo snapshot](#new-snapshot) com este benchmark selecionado. Nada começa e nada é enviado ainda. |
| **Adicionar à biblioteca** | Guarda uma cópia neste computador. O botão não aparece quando exatamente este benchmark já está na [sua biblioteca](#your-library). |
| **Editar** | Abre uma cópia no [editor](#benchmark-editor), para mudá-la ou para ficar só com algumas das perguntas. Esta versão continua como está. |
| **Voltar** | Volta ao marketplace se você veio de lá. Senão, volta ao seu rascunho, se você está escrevendo um, ou às listas. |

De cima para baixo, você vê:

- O nome, a versão e o número de perguntas.
- O autor e os termos de reutilização.
- Se cada snapshot faz as mesmas perguntas, ou se repete uma variante de cada pergunta e faz outra que muda. Veja [Variantes de uma pergunta](#several-versions-of-a-question).
- **Fonte e verificação**, recolhida no início: de onde vêm as perguntas, como foram selecionadas, um número chamado **Seed da amostragem** e a soma de verificação. A seed é um número que alguns autores usam para escolher perguntas. Ela aparece como **não especificada** se não existe. **SHA-256 verificado** significa que o conteúdo corresponde à soma de verificação. Isso não prova quem o escreveu.
- **Compartilhar uma cópia**, recolhida no início: o botão para [exportar](#export-a-benchmark) o benchmark e o botão para [publicá-lo](#publish-a-benchmark). O segundo só aparece depois que você abriu a página **Marketplace**.
- **Perguntas**: uma linha para cada pergunta, com a primeira linha dela e como uma resposta é verificada. Escolha uma linha para abri-la.

Uma linha aberta mostra o assunto, a habilidade, o nível e o ID da pergunta. A habilidade não aparece se é igual ao assunto. Depois vêm a pergunta inteira como o modelo a recebe, a resposta correta e a explicação. O modelo recebe só a pergunta. Uma pergunta que uma pessoa avalia também lista **O que uma boa resposta precisa fazer**. Os dois botões à direita copiam a pergunta e a resposta. Um texto longo é cortado, com um link para mostrar tudo.

**Este arquivo não tem soma de verificação própria. Confira o autor e os termos de reutilização.** aparece em um arquivo que outro programa gravou sem créditos. Você pode usá-lo como está. Se você escolher **Editar** e salvar, ele ganha créditos e uma soma de verificação. Preencha antes os créditos, porque o editor só pode colocar `Unknown` e `Check original terms` ali.

Depois de **Usar em novo snapshot**, o nome do benchmark fica na quarta opção abaixo de **Benchmark** no formulário. [Perguntas extras](#extra-tasks), [Dificuldade](#difficulty) e [Salvar como padrão](#save-defaults) pertencem às perguntas incluídas no aplicativo, por isso ficam ocultas. Para não usar mais seu benchmark, escolha um dos tamanhos incluídos. O formulário esquece o benchmark quando você fecha o Modelshot, por isso adicione-o à sua biblioteca.

Para executar só uma parte de um benchmark grande, escolha **Editar**, desmarque as caixas das perguntas que você não quer e escolha **Salvar nova versão**.

> Se você está escrevendo outro benchmark e ainda não o salvou, **Editar** não se abre. Seu rascunho não salvo volta à tela e pergunta **Sair sem salvar? O que você escreveu será perdido.** Escolha **Continuar editando** e salve antes o rascunho, se precisa dele.

No terminal, use `modelshot benchmark show NAME --questions`.

### Exportar um benchmark

Grava um benchmark em um arquivo, para que outra pessoa ou outro computador possa fazer exatamente as mesmas perguntas. O Modelshot não envia o arquivo a lugar nenhum.

1. Abra a [prévia](#preview-a-benchmark) do benchmark. Seu próprio rascunho precisa ser [salvo](#save-a-benchmark) antes.
2. Abra **Compartilhar uma cópia** e escolha **Exportar benchmark…**.
3. A janela **Exportar benchmark** sugere a pasta `exports` da sua [pasta de dados](#data-folder) e um nome feito com o nome e a versão do benchmark, como `Capitals-1.modelshot-pack`. Você pode digitar outro. Se você deixar de fora a extensão `.modelshot-pack`, o Modelshot a acrescenta.
4. Escolha **Salvar**. A mensagem **Benchmark salvo em** diz onde o arquivo está.

Você decide como entregar o arquivo. A outra pessoa o abre com [Importar benchmark…](#import-a-benchmark). Para oferecê-lo a todo mundo, veja [Compartilhar seu próprio benchmark](#share-your-own-benchmark).

Um arquivo existente nunca é substituído. Se o nome já está em uso, **Salvar** continua cinza, e **Já existe um arquivo com este nome** aparece quando o ponteiro fica parado sobre o botão. Digite então outro nome. O nome sugerido está sempre livre na pasta `exports`. Se você exportar a mesma versão de novo, ele ganha um número, como em `Capitals-1-2.modelshot-pack`.

Se você digita sem a extensão um nome que já está em uso, a janela se fecha, e uma mensagem no alto da página diz **já existe. Escolha outro nome para preservar o original.** Escolha **Exportar benchmark…** de novo e digite outro nome.

> O arquivo inclui cada pergunta, resposta correta, explicação e critério de avaliação, além dos seus créditos, em texto legível. Verifique se há informações privadas nele. Verifique também se você tem permissão para compartilhar o que copiou de outras pessoas.

O arquivo não contém suas chaves de API, suas configurações nem nenhuma resposta ou resultado de um modelo. Se o texto do benchmark contém uma chave de API que o Modelshot conhece nesta sessão, a exportação é recusada.

Depois que um benchmark é público, as respostas dele podem acabar no treinamento de um modelo. Guarde um benchmark só para você se quer confiar nele por muito tempo.

Na linha de comando, `--pack` aceita o mesmo arquivo. Veja [Comandos para criar e repetir](#capture-and-repeat-commands).

No terminal, use `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página Marketplace

Uma lista pública de benchmarks que as pessoas compartilham. Você pode ler o que cada um testa e baixá-lo para a sua biblioteca. É gratuita e não exige uma conta.

Um benchmark é um conjunto de perguntas com respostas esperadas. Para abrir a lista, escolha **Marketplace** na barra lateral ou pressione Ctrl e 4. **Explorar o marketplace** na página [Benchmarks](#benchmarks-page) também leva até aqui.

Cada linha mostra o título de um benchmark, uma descrição curta, quantas perguntas ele tem, o idioma delas e o autor. Em um marketplace com contas, também mostra a classificação e o número de downloads. A etiqueta **Na sua biblioteca** indica os que você já tem. Os acréscimos mais recentes vêm primeiro. Um benchmark com várias versões tem uma só linha, a da versão mais nova. Escolha uma linha para [conhecê-lo](#look-at-a-shared-benchmark).

| Botão | O que faz |
| --- | --- |
| **Atualizar** | Lê a lista pública de novo na hora. Diz **Lendo…** até a lista chegar. |
| **Tentar de novo** | Aparece quando não foi possível ler a lista e a pede mais uma vez. |
| **Mostrar mais 60** | Aparece abaixo das linhas se há mais de 60 benchmarks encontrados. O número é menor perto do fim. |
| **Publicar benchmark** | Abre o formulário para [publicar um dos seus](#publish-a-benchmark). |
| **Entrar** ou **Sua conta** | Abre a página para [entrar](#sign-in-to-a-marketplace) ou a da [sua conta](#marketplace-account). |

Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso os dois últimos não aparecem ali.

O Modelshot não lê nada do marketplace antes de você abrir esta página. Então ele pede a lista se não tem nenhuma ou se a última tem mais de um dia. Ele guarda a última lista na pasta `marketplace` da sua [pasta de dados](#data-folder), por isso você também pode ler a página sem conexão. Você pode excluir essa pasta a qualquer momento. Se você entrou em um marketplace, isso encerra sua sessão neste computador.

> A lista, os arquivos e as classificações vêm de `api.modelshot.dev`, o servidor do marketplace. Ele vê seu endereço de rede e o que você pede, e conta quantas vezes cada benchmark é baixado, mas não por quem. Olhar a lista não envia nenhuma chave, nenhum snapshot e nenhum benchmark seu.

| Mensagem | O que significa |
| --- | --- |
| **O marketplace não está disponível** | Não foi possível ler a lista, e não há uma cópia anterior. O texto abaixo dá o motivo. |
| **Verifique sua conexão com a internet e tente de novo.** | O endereço não respondeu. Uma lista anterior continua na página, com uma frase como **Esta lista foi lida há 1 dia.** Depois de 30 dias, ela traz a data. |
| **Ainda não há nada publicado no endereço dele, ou este benchmark foi removido.** | O endereço respondeu, mas o arquivo não está lá. |
| **Ele recebeu solicitações demais. Tente de novo em alguns minutos.** | Espere antes de escolher o botão de novo. |
| **3 benchmarks exigem uma versão mais nova do Modelshot.** | Estes ficam de fora. Os outros funcionam como sempre. |
| **Nada aqui ainda** | A lista foi lida, mas não tem nenhum benchmark que esta versão possa mostrar. |

Uma equipe pode manter uma lista própria. Defina a variável `MODELSHOT_MARKETPLACE` com um endereço `https` ou com uma pasta antes de iniciar o aplicativo. Em vez de **api.modelshot.dev**, a última linha da página cita então o site ou diz que a lista vem de uma pasta neste computador. [Compartilhar seu próprio benchmark](#share-your-own-benchmark) explica como criar uma pasta assim.

No terminal, `modelshot marketplace list` mostra a mesma lista.

### Encontrar um benchmark compartilhado

Um campo de pesquisa e duas listas reduzem o marketplace aos benchmarks de que você precisa. Eles só mudam a lista no seu computador e não enviam nada.

| Controle | O que faz | No início |
| --- | --- | --- |
| **Pesquisar benchmarks** | Mantém os benchmarks que contêm todas as palavras que você digita | Vazio |
| **Qualquer idioma** | Mantém um só idioma das perguntas | Todos os idiomas |
| **Qualquer assunto** | Mantém um só assunto, como **Planning** | Todos os assuntos |
| **Mais novos primeiro** | Muda a ordem para **Mais baixados** ou **Mais bem classificados**. Só aparece em um marketplace com contas. | Mais novos primeiro |

A pesquisa lê o título, a descrição, o autor, o idioma em inglês, os assuntos, as habilidades e o nome curto de cada benchmark. Ela não lê as perguntas. A ordem das palavras, as maiúsculas e os acentos não importam, e uma parte de uma palavra basta. Por exemplo, `sql english` encontra um benchmark sobre SQL em inglês, e `comprension` encontra um título com a palavra espanhola “comprensión”.

O número depois de um idioma ou assunto diz quantos benchmarks da lista inteira o têm. Os outros filtros não mudam esse número. Os assuntos com mais benchmarks vêm primeiro, e são oferecidos no máximo 40. Cada lista só aparece se há mais de um idioma ou assunto para escolher.

Os três filtros funcionam juntos. Uma linha só fica se atende a todos eles. **Nada encontrado** significa que nenhum benchmark atende. Use menos palavras ou escolha **Limpar filtros** para ver tudo de novo.

Os filtros continuam como estão enquanto você olha um benchmark e volta. Eles estão vazios de novo na próxima vez que você inicia o aplicativo.

No terminal, use `modelshot marketplace list --search WORDS`, `--topic NAME` ou `--language en`.

### Conhecer um benchmark compartilhado

A página de um benchmark compartilhado diz o que ele testa, como as respostas recebem nota, quem o escreveu e qual é a primeira pergunta. Você pode lê-la antes de baixar qualquer coisa.

| Linha | O que diz |
| --- | --- |
| **Perguntas** | Quantas são e quantas o autor chama de fáceis, médias e difíceis. Esses são os [níveis](#difficulty) 1, 2 e 3. |
| **Idioma** | O idioma das perguntas. |
| **Regras da nota** | Como as respostas ganham pontos. Um benchmark pode usar mais de uma forma. |
| **Autor** | O nome que o autor informou. Ninguém o verificou. |
| **Autor anterior** | Quem escreveu as perguntas antes, se o arquivo diz isso. |
| **Termos de reutilização** | O que você pode fazer com o texto. Veja [Compartilhar seu próprio benchmark](#share-your-own-benchmark). Os termos que as perguntas tinham antes continuam valendo e também aparecem aqui. |
| **Versão** | A versão, o dia em que foi acrescentada à lista e o tamanho do arquivo. |

Depois do número de perguntas, você lê uma destas duas frases. **As mesmas em todos os snapshots.** significa que uma rechecagem repete todas as perguntas e não acrescenta outras novas. **Cada uma tem variantes, por isso uma rechecagem pode usar outras.** significa que cada pergunta existe em várias variantes, por isso você também recebe uma [pontuação das novas](#fresh-score).

As formas de dar nota são as que você pode escolher quando [escreve um benchmark](#how-to-check-the-reply):

| Em Regras da nota | O que conta |
| --- | --- |
| **Texto exato** | A resposta inteira precisa ser a resposta esperada, letra por letra. |
| **Campos JSON** | A resposta é uma lista de valores com nome, e cada valor conta. |
| **Resposta curta** | Só a solução no fim conta, por isso um modelo pode raciocinar antes e terminar com “The answer is:”. |
| **Avaliada por uma pessoa** | Você, ou um modelo que você escolhe, avalia cada resposta pelos critérios dela. |

**Publicado por** cita a pessoa no GitHub que enviou o benchmark, e **Downloads** conta quantas vezes as pessoas o baixaram. O que elas acham dele fica abaixo, em **Classificações**. Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso nada disso aparece ali. Com uma conta, você também pode [classificar](#rate-a-shared-benchmark) um benchmark nesta página.

Abaixo das linhas fica **Primeira pergunta**, sem a resposta. Uma pergunta longa é cortada. O botão ao lado do título a copia.

- **Ler todas as perguntas** abre cada pergunta com a resposta esperada na [prévia](#preview-a-benchmark). Se o benchmark não está na sua biblioteca, o Modelshot baixa o arquivo para isso e não o guarda. **Voltar** retorna a esta página.
- **Baixar** acrescenta o benchmark à sua biblioteca. Veja [Baixar um benchmark compartilhado](#download-a-shared-benchmark).
- **Denunciar problema** avisa os moderadores sobre uma resposta errada, um texto copiado ou dados privados. Veja [Denunciar um benchmark compartilhado](#report-a-shared-benchmark). O botão não aparece em uma lista própria.
- **Voltar** retorna à lista.

O Modelshot verifica se o arquivo está intacto. Ele não pode verificar se cada resposta está certa, se uma pergunta é justa ou se o texto é do autor. Leia as perguntas antes de confiar em uma pontuação.

No terminal, use `modelshot marketplace show NAME`.

### Baixar um benchmark compartilhado

Salva um benchmark compartilhado na sua biblioteca, depois de verificar se o arquivo está completo e é o que a lista descreve. É gratuito e não inicia nenhuma execução.

1. Abra o benchmark no marketplace e escolha **Baixar**. O botão diz **Baixando…** até o arquivo chegar. Você pode sair da página enquanto isso. Se depois o download falhar, a mensagem cita o benchmark: **Não foi possível salvar na sua biblioteca: Reading SQL queries.**
2. Leia a mensagem **está na sua biblioteca**, que começa com o título do benchmark.
3. Escolha **Usar em novo snapshot**, que toma o lugar de **Baixar**. Isso abre [Novo snapshot](#new-snapshot) com este benchmark selecionado. Não escolhe um modelo, não dá uma autorização e não envia uma pergunta.

Depois disso, o benchmark funciona sem conexão. Você também o encontra em [Sua biblioteca](#your-library).

Antes de salvar qualquer coisa, o Modelshot compara a soma de verificação do arquivo com a da lista. Uma soma de verificação é um código que revela um arquivo alterado. O arquivo pode ter no máximo 4 MiB, precisa corresponder à descrição dele e passar pelas mesmas verificações que um [benchmark importado](#import-a-benchmark). Ele contém perguntas, respostas e regras da nota, e nunca um programa.

Abra **Nome e verificação** no fim da página para ver três detalhes:

- O nome curto, como `read-sql`. A [linha de comando](#marketplace-commands) o usa, e sua biblioteca e seus snapshots o mostram em vez do título.
- A versão.
- **SHA-256**, a soma de verificação da lista.

A soma de verificação encontra um arquivo danificado ou trocado. Ela não prova quem escreveu o benchmark.

Se o autor publica uma nova versão, a página oferece **Baixar** de novo. A nova versão se torna um segundo item na sua biblioteca, e a antiga continua lá. Dois snapshots só podem ser comparados se os dois usaram a mesma versão, por isso guarde a antiga enquanto quiser repeti-la.

| Mensagem | O que fazer |
| --- | --- |
| **ele é diferente do que está na lista. Atualize a lista e tente de novo.** | Volte, escolha **Atualizar** e baixe de novo. Se a mensagem voltar, o arquivo não é o que a lista descreve. Não o use. |
| **o conteúdo dele é diferente da descrição.** | Não o use e [denuncie-o](#report-a-shared-benchmark). |
| **o arquivo é maior que o esperado.** | O mesmo. Nada foi salvo. |
| **ele exige uma versão mais nova do Modelshot.** | Instale uma versão mais nova. |
| **Verifique sua conexão com a internet e tente de novo.** | Nada foi salvo. Escolha **Baixar** de novo mais tarde. |

> Uma execução com um provedor na nuvem envia as perguntas do benchmark a esse provedor e pode custar dinheiro. O download em si não faz nenhuma das duas coisas.

No terminal, use `modelshot marketplace get NAME`.

### Compartilhar seu próprio benchmark

Entregue um benchmark seu a outras pessoas como um arquivo ou coloque-o em uma lista que uma equipe lê. O Modelshot nunca o publica por você, por isso nada se torna público sem um passo seu.

Há três formas:

- **O marketplace.** Todos os que o usam podem encontrar seu benchmark, e você o publica pelo aplicativo. Veja [Publicar benchmark](#publish-a-benchmark).
- **Um arquivo para pessoas que você conhece.** Abra o benchmark em [Sua biblioteca](#your-library) e escolha **Compartilhar uma cópia** e **Exportar benchmark…**. Envie o arquivo como quiser. As outras pessoas o abrem com **Importar benchmark…**. Veja [Exportar um benchmark](#export-a-benchmark).
- **Uma lista própria.** Uma pasta em um disco compartilhado ou em um servidor web funciona como um marketplace. Os passos estão abaixo.

Para criar uma lista própria, você precisa da [linha de comando](#command-line-basics):

1. Exporte o benchmark. Leia mais uma vez todas as perguntas, respostas, explicações e critérios dele.
2. Crie uma pasta vazia para a lista, por exemplo `my-marketplace`.
3. Descreva o benchmark com `modelshot marketplace prepare`. Você dá a ele um título, um resumo, assuntos, seu nome como autor e os termos de reutilização.
4. Acrescente o arquivo descrito com `modelshot marketplace accept`. O benchmark está então na lista.
5. Peça às outras pessoas que definam `MODELSHOT_MARKETPLACE` com a pasta ou com o endereço `https` dela. Elas encontram o benchmark em **Marketplace**.

[Comandos do marketplace](#marketplace-commands) traz um exemplo e todas as opções.

Os termos de reutilização dizem aos outros o que podem fazer com o seu texto. Escolha um destes cinco:

| Termos | O que permitem |
| --- | --- |
| `CC-BY-4.0` | Qualquer pessoa pode usar e mudar o texto se der o crédito ao autor. É o padrão. |
| `CC0-1.0` | Qualquer pessoa pode usar e mudar o texto sem condições. |
| `CC-BY-SA-4.0` | Como o primeiro, e as mudanças compartilhadas precisam ter os mesmos termos. |
| `MIT` | Termos feitos para software. O aviso de direitos autorais precisa ser mantido. |
| `Apache-2.0` | Termos feitos para software, com permissão para usar patentes. |

Dê esses termos só a um texto que você escreveu ou que tem permissão para passar adiante. Se o arquivo já cita um autor ou outros termos, o Modelshot os mantém ao lado dos seus. **Privado** e **Verifique os termos originais** não são termos de reutilização, por isso os seus tomam o lugar deles.

> Todos os que podem ler a lista podem ler cada pergunta, resposta esperada, explicação e critério, e também seu nome de autor, a fonte e os termos. As cópias que as pessoas baixaram continuam com elas quando você remove o benchmark.

Seus snapshots, resultados, chaves e outros benchmarks não fazem parte do arquivo. `prepare` recusa um texto que parece uma chave de API e aponta endereços de e-mail e pastas de um computador pessoal. Ele não consegue encontrar tudo o que é privado, por isso leia o texto você mesmo.

Duas coisas para saber antes de compartilhar:

- As respostas de um benchmark público podem acabar no treinamento de um modelo. O benchmark mede então a memória. Não publique um benchmark em que você quer confiar por muito tempo.
- Outro nome de autor ou outros termos fazem da cópia compartilhada um benchmark à parte. Os snapshots dela não podem ser comparados com os do seu primeiro arquivo. Baixe a cópia compartilhada e use-a a partir daí.

No terminal, `modelshot marketplace prepare BENCHMARK` descreve um benchmark e grava o arquivo que uma lista publica. `modelshot marketplace accept` o acrescenta a uma pasta. `modelshot marketplace publish` o envia a um marketplace com contas, como explica o próximo capítulo.

## Publicar e classificar benchmarks

Com uma conta no marketplace, você publica seus próprios benchmarks, classifica os de outras pessoas e vê suas denúncias. Este capítulo acompanha isso desde a primeira vez que você entra até o trabalho de um moderador. Encontrar, ler e baixar um benchmark nunca exige uma conta.

Uma [lista própria](#share-your-own-benchmark) não tem contas, por isso os botões deste capítulo não aparecem ali. Mesmo assim, você pode encontrar e baixar os benchmarks dela.

### Entrar em um marketplace

Você entra com a sua conta do GitHub, na página do GitHub e com um código curto. O Modelshot nunca vê sua senha.

1. Na página **Marketplace**, escolha **Entrar** e depois **Continuar com o GitHub**. Aparece um código.
2. Escolha **Copiar código e abrir o GitHub**. Seu navegador abre `https://github.com/login/device`. Cole o código ali.
3. O GitHub mostra qual aplicativo está pedindo. Continue só se ele disser **Modelshot Marketplace** e se foi você mesmo que começou isto há um momento. Ele pede só seus dados públicos.
4. Volte ao Modelshot. A página continua sozinha.

> Nunca digite um código que alguém enviou a você. Com ele, essa pessoa entraria como se fosse você.

O marketplace fica sabendo seu nome e seu número no GitHub e a data em que você entrou no GitHub. Os outros veem seu nome ao lado do que você publica e classifica. Se o GitHub recusar o código ou se ele tiver expirado, escolha **Continuar com o GitHub** de novo para receber outro.

Você continua com a sessão aberta por 90 dias, também no terminal do mesmo computador. Os dados dessa sessão são um arquivo privado na pasta `marketplace` da sua [pasta de dados](#data-folder), e só são enviados ao marketplace que os forneceu.

**Sair da conta** em **Sua conta** encerra a sessão neste computador, mesmo sem conexão. Se você entrou em vários computadores, a página diz isso e oferece **Sair em todos os computadores**. Use essa opção quando um computador foi perdido ou é compartilhado. Se a resposta não chega, a página diz que a ação pode ter sido realizada e lê sua conta de novo para mostrar como ela está agora.

No terminal: `modelshot marketplace login`, `modelshot marketplace logout` e `modelshot marketplace logout --everywhere`.

### Conta do marketplace

A página da sua conta mostra os benchmarks, as classificações e as denúncias que levam seu nome no marketplace e permite que você os retire.

Escolha **Sua conta** na página **Marketplace**. Ela tem até três listas:

- **Seus benchmarks** traz cada versão que você enviou, com o estado dela. **Aguardando aprovação** significa que uma pessoa ainda precisa lê-la. **Oculto pela moderação** vem com o motivo.
- **Suas classificações** traz suas estrelas e seus comentários.
- **Suas denúncias** traz as denúncias que você enviou com o seu nome e diz se um moderador já as encerrou.

**Excluir…** ao lado de uma classificação ou de uma denúncia pergunta mais uma vez antes de excluí-la. Em uma classificação que um moderador ocultou, **Excluir texto…** toma o lugar dele e deixa as estrelas ocultas.

**Retirar…** recolhe uma versão. Ninguém mais pode baixá-la, mas as cópias que as pessoas têm continuam com elas. Uma versão que foi pública continua na sua lista e não pode ser usada de novo, por isso uma correção precisa de um número de versão maior, como 1.1 depois de 1.0. Uma classificação que um moderador ocultou também continua na lista depois que você a exclui.

**Excluir sua conta** remove seu nome, suas classificações e todos os benchmarks que você publicou ali, na hora e para sempre. Os nomes de benchmarks que foram públicos continuam ocupados, também para você, para que ninguém possa se passar por você. Nada muda neste computador. **O que fica depois disso** abre a página do marketplace que lista o resto. Se nenhuma resposta chega, o Modelshot consulta sua conta de novo. Se ela não existe mais, a página **Entrar** se abre e avisa que entrar criaria uma conta nova.

Se um moderador encerrou sua conta, você ainda pode vê-la e excluir o que há nela. Você não pode mais publicar nem classificar. A página com os termos diz como contestar.

No terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` e `modelshot marketplace delete-account`.

### Publicar benchmark

Publicar coloca um dos seus benchmarks no marketplace, onde todos podem ler cada pergunta e resposta, baixá-lo e classificá-lo.

Nada sai deste computador até você escolher **Publicar** no fim.

> As cópias que outras pessoas baixaram continuam com elas. Leia suas perguntas mais uma vez antes de publicar e procure nomes, endereços e textos que pertencem à empresa em que você trabalha ou aos seus clientes.

1. Salve o benchmark na [sua biblioteca](#your-library).
2. Na página **Marketplace**, escolha **Publicar benchmark** e selecione-o na lista. **Publicar no marketplace…**, em **Compartilhar uma cópia** de um benchmark, leva ao mesmo formulário.
3. Descreva-o. As pessoas pesquisam no título, na frase sobre o que ele testa e nos assuntos.
4. Escolha o que os outros podem fazer com ele, marque as duas caixas e escolha **Publicar**.

| Campo | O que ele aceita |
| --- | --- |
| **Título** | De 3 a 80 caracteres, sem espaços no início ou no fim. Nenhum outro benchmark pode ter o mesmo. |
| **O que ele testa, em uma ou duas frases** | De 20 a 280 caracteres |
| **Assuntos, separados por vírgulas** | De 1 a 5, como `math, everyday life` |
| **Idioma das perguntas** | O idioma em que estão escritas. Começa em inglês, e as pessoas filtram por ele. |
| **Autor, visível para todos** | Um nome à sua escolha. Seu nome no GitHub aparece de qualquer forma como o de quem publica. |
| **O que os outros podem fazer com ele** | Os termos de reutilização. Veja [os cinco que você pode escolher](#share-your-own-benchmark). |
| **Nome** e **Versão** | Letras sem acento, dígitos, hifens, sublinhados e pontos. O nome é seu depois de publicado. |

**Veja isto primeiro** lista endereços de e-mail, caminhos pessoais e textos que parecem uma chave. Uma chave impede a publicação. O mesmo vale para uma chave de API que você digitou desde que iniciou o Modelshot, seja qual for a aparência dela. O resto fica a seu critério. Nenhuma verificação encontra tudo.

Se o benchmark cita outro autor ou outros termos, esses créditos continuam no arquivo, e o formulário diz isso. Marque **Este trabalho é meu** só se o nome anterior também é seu.

Até uma pessoa ter aprovado um dos seus benchmarks, tudo o que você envia espera, no máximo três versões de cada vez. Você encontra a resposta em **Sua conta**. Depois disso, os novos aparecem na hora, a não ser que um moderador já tenha precisado ocultar algo seu ou as mesmas perguntas antes.

Uma versão publicada nunca muda. Para corrigi-la, publique de novo com o mesmo nome e um número de versão maior, como 1.1 depois de 1.0. Uma conta pode publicar 10 versões em um dia e ter 10 MB no total, e um só arquivo pode ter 1 MB.

No terminal: `modelshot marketplace prepare` grava o arquivo, e `modelshot marketplace publish` o envia. Veja [Comandos da conta do marketplace](#marketplace-account-commands).

### Classificar um benchmark compartilhado

Dê a um benchmark de uma a cinco estrelas e diga em poucas palavras o que foi bom ou errado. Sua classificação ajuda outras pessoas a escolher e é pública, com o seu nome no GitHub.

Abra um benchmark na página **Marketplace** e desça até **Classificações**. Escolha as estrelas, escreva um comentário de até 500 caracteres, se quiser, e escolha **Publicar minha classificação**. Você pode mudá-la a qualquer momento. **Excluir…** pergunta mais uma vez antes de excluí-la.

- Classifique só benchmarks que você usou. As estrelas tratam das perguntas, e não do modelo que as respondeu.
- Você não pode classificar seu próprio benchmark.
- Sua conta do GitHub precisa ter pelo menos 30 dias.
- Um moderador pode ocultar um comentário que desrespeita os termos. Você vê o motivo no lugar dele e em **Sua conta**.

A lista de benchmarks mostra uma nova classificação em cerca de dez minutos. **Mais bem classificados** também conta quantas classificações existem, por isso uma única classificação de cinco estrelas pesa menos que muitas boas.

Classificações são opiniões. Leia você mesmo as perguntas antes de confiar em uma pontuação.

No terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` e `modelshot marketplace ratings`.

### Denunciar um benchmark compartilhado

Avise os moderadores sobre uma resposta errada, um trabalho copiado, dados privados ou algo prejudicial. Você pode fazer isso sem uma conta, e quem publicou não fica sabendo quem fez a denúncia.

Abra o benchmark na página **Marketplace**, escolha **Denunciar problema** no fim, selecione o motivo e escreva o que está errado. Cite a pergunta, para que ela possa ser encontrada. **Enviar denúncia** fica disponível a partir de 10 caracteres.

Se você entrou na sua conta, a denúncia leva seu nome no GitHub, que só os moderadores veem. Desmarque **Enviar com meu nome no GitHub** para deixá-lo de fora. Você pode excluir em **Sua conta** uma denúncia com o seu nome. Uma sem o nome não pode ser excluída, porque ninguém pode saber que ela é sua.

Uma pessoa lê cada denúncia. Uma denúncia que foi respondida é excluída 90 dias depois.

Uma lista própria não tem esse botão, por isso avise a pessoa que cuida dela.

No terminal: `modelshot marketplace report` e `modelshot marketplace unreport`.

### Página Moderação

Os moderadores leem os novos benchmarks antes de eles aparecerem e respondem às denúncias dos outros. Ninguém mais vê esta página.

Escolha **Moderação** em **Sua conta**. A página tem duas listas.

**Aguardando aprovação** traz tudo o que vem de contas sem um benchmark aprovado. Os benchmarks seguintes de uma conta só esperam aqui se um moderador já precisou ocultar algo dela ou as mesmas perguntas antes. **Ler todas as perguntas** abre o benchmark, e só depois disso você pode escolher **Aprovar**. Isso publica exatamente o arquivo que você leu. Se quem o publicou o mudou nesse meio-tempo, a página diz isso, e você lê de novo. Você não pode aprovar um benchmark cujo título ou cujas perguntas outro benchmark público já tem. **Recusar…** pede o motivo, e o Modelshot não pode desfazer isso.

**Denúncias** traz as denúncias abertas, com as da mesma versão juntas. **Ocultar…** tira o benchmark do marketplace e encerra as denúncias abertas sobre o que ele oculta. Escolha **Ocultar todas as versões** se o problema está em todas elas. **Encerrar denúncias** as responde e não muda mais nada.

O Modelshot não pode desfazer isso. Um benchmark oculto só volta se quem o publicou enviar uma versão corrigida e você a aprovar.

**Ocultar…** ao lado de uma classificação no marketplace oculta só essa classificação. O Modelshot também não pode desfazer isso.

Um motivo tem pelo menos 10 caracteres, e a pessoa afetada o lê. Diga o que está errado e o que resolveria o problema.

**Encerrar conta…** oculta tudo o que uma conta publicou e classificou e encerra as denúncias abertas sobre isso. Essa pessoa não pode mais participar. O Modelshot não pode desfazer isso. Use para abusos repetidos ou graves. Você não pode encerrar sua própria conta aqui.

No terminal: `modelshot marketplace moderate`, com `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` e `close-account`.

## Escrever seu próprio benchmark

Você escreve perguntas cujas respostas certas conhece. O Modelshot as faz, verifica cada resposta e faz as mesmas perguntas de novo sempre que você quiser saber se um modelo ainda responde tão bem.

Uma pergunta e a resposta dela bastam. Todo o resto tem um valor que funciona, e você pode mudá-lo depois. [Editor de benchmarks](#benchmark-editor) guia você por um primeiro benchmark, passo a passo.

### Novo benchmark

A primeira página pergunta como saber se uma resposta está certa. Sua escolha abre um formulário adequado ou uma página que traz perguntas que você já tem. Nada é salvo nem enviado ainda.

Você chega a ela com **Novo benchmark** na página [Benchmarks](#benchmarks-page). Três outros caminhos também levam até aqui: **Escrever novo benchmark** em **Seu próprio** em um novo snapshot, **Escrever suas próprias perguntas** em uma página **Snapshots** vazia ou entre os [Primeiros passos](#first-steps) em aberto, e **Novo benchmark** em [Encontrar qualquer coisa](#find-anything).

Em **Como saber se uma resposta está certa?** há três opções:

| Opção | Escolha-a quando | Como as respostas são verificadas |
| --- | --- | --- |
| **Cada pergunta tem uma resposta curta** | A resposta é uma palavra, um número ou uma letra, como `Paris`, `85` ou `B` | **Resposta curta** |
| **Eu avalio as respostas** | Você pede uma redação, um resumo, uma tradução ou um e-mail | **Eu avalio** |
| **A resposta vem em JSON** | Outro programa vai ler a resposta, ou você quer vários valores de uma vez | **Campos JSON** |

Se você não tem certeza, escolha a primeira. É a que dá menos trabalho, porque o Modelshot verifica cada resposta para você.

A escolha só define como a primeira pergunta é verificada. Depois, cada pergunta pode ser verificada à sua própria maneira, com [Como verificar a resposta](#how-to-check-the-reply). Ali você também encontra uma quarta forma, **Texto exato**.

Em **Ou comece com algo pronto** há mais duas:

| Opção | O que se abre |
| --- | --- |
| **Colar perguntas de uma planilha** | Uma página para duas colunas, a pergunta e a resposta, ou para um arquivo CSV. Veja [Perguntas de uma planilha](#questions-from-a-spreadsheet). As perguntas são verificadas como resposta curta. |
| **Mudar um exemplo pronto** | Um benchmark com o nome **Everyday questions** e três perguntas com as respostas. Leia-as, troque-as pelas suas ou salve-as como estão para ver como funciona. |

Para colar perguntas que você mesmo quer avaliar, escolha primeiro **Eu avalio as respostas** e depois **Colar de uma planilha** no formulário que se abre. A segunda coluna é então o que uma boa resposta precisa fazer.

**Voltar** leva à lista de benchmarks. Se você tem um rascunho que ainda não foi salvo, ele aparece no lugar desta página. Salve-o ou saia dele antes de começar outro.

No terminal, `modelshot benchmark new --out quiz.json` grava uma folha que você preenche com seu próprio editor.

### Editor de benchmarks

O formulário em que você escreve um benchmark: o nome, as perguntas com as respostas e como cada resposta do modelo é verificada. Nada é enviado a um modelo a partir daqui.

Siga estes passos uma vez com o exemplo. Eles não custam nada.

1. Na página **Benchmarks**, escolha **Novo benchmark** e depois **Cada pergunta tem uma resposta curta**.
2. Digite um **Nome**, por exemplo `Delivery desk`.
3. Em **Pergunta**, cole o primeiro texto abaixo. Em **Resposta correta**, digite `Wednesday`.
4. Em **Testar uma resposta**, digite `The answer is: wednesday.` Você lê **Certa. Recebe nota máxima.**
5. Escolha **Adicionar pergunta**. Cole o segundo texto abaixo e digite `135` como resposta correta.
6. Escolha **Salvar benchmark**. Se falta algo, a página [diz o quê e leva você até lá](#save-a-benchmark).
7. Escolha **Usar em novo snapshot**. Selecione **Simulação** como provedor e **Todas corretas** em **Respostas simuladas**. Depois escolha **Criar snapshot**. Isso é gratuito e não envia nada. Todas as respostas estão certas, porque a simulação copia as suas. Isso prova que o benchmark funciona, e não que as suas respostas estão certas.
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
| **Perguntas** | Uma linha para cada pergunta. Escolha uma linha para abri-la ou fechá-la. O nome dela é a primeira linha da pergunta. |
| **Mover para cima** | A seta em uma linha move a pergunta uma posição para cima. Um snapshot faz as perguntas nesta ordem. |
| **Remover** | O X em uma linha tira a pergunta. **Desfazer**, abaixo da lista, a devolve ao lugar dela. Você pode desfazer várias, começando pela última. |
| **Adicionar pergunta** | Acrescenta uma pergunta vazia no fim e a abre. Ela é verificada como a pergunta anterior. |
| **Colar de uma planilha** | Acrescenta [muitas perguntas de uma vez](#questions-from-a-spreadsheet). |
| **Mais opções** | Contém [Versão e créditos](#version-and-credits) e as [variantes de uma pergunta](#several-versions-of-a-question). |

Um nome no arquivo pode ter letras de A a Z, dígitos, hifens, sublinhados e pontos, até 64 no total. Você pode digitar qualquer nome. Se ele precisa ser escrito de outra forma, a linha abaixo mostra como, por exemplo **Ele aparecerá como “Historia-de-Espana”.** para `Historia de España`.

Quando você edita um benchmark com duas ou mais perguntas, cada linha tem uma caixa. Só as perguntas marcadas entram na nova versão. **Selecionar todas** e **Limpar seleção** mudam todas as caixas, e a contagem ao lado, como **3 de 3 selecionadas**, mostra o resultado. Uma pergunta sem marca continua no rascunho, e os erros dela não são verificados. Uma mensagem diz quantas a nova versão deixa de fora. A versão anterior mantém todas as perguntas.

Um benchmark contém até 50 perguntas. Com 50, os botões que acrescentam mais desaparecem.

De quantas você precisa? Todas as perguntas têm o mesmo peso, por isso, com 2 perguntas, uma falha custa metade da pontuação, e com 20, custa 5 pontos de 100. Quando você [compara dois snapshots](#how-sure-a-comparison-is), menos de 6 perguntas nunca podem mostrar que uma mudança dificilmente se deve ao acaso. Um intervalo para a mudança precisa de pelo menos 12. Por isso, planeje 12 ou mais.

> Um rascunho não está salvo até você salvar o benchmark. Você pode visitar outras páginas e ele continua ali, mas se perde quando o Modelshot é fechado. Se você escolher **Voltar** com mudanças não salvas, lê **Sair sem salvar? O que você escreveu será perdido.** Escolha **Continuar editando** para seguir ou **Descartar rascunho** para desistir dele. Se você fecha a janela, o Modelshot também pergunta. Veja [Fechar o Modelshot](#closing-modelshot).

No terminal, `modelshot benchmark edit NAME --out quiz.json` grava as perguntas em uma folha para você mudar no seu próprio editor, e `modelshot benchmark save quiz.json` a salva.

### Pergunta e resposta

Cada pergunta tem um texto que o modelo lê, a resposta certa que você conhece e uma nota sua que diz por que ela está certa. O modelo nunca recebe as duas últimas.

**Pergunta** é tudo o que o modelo recebe, junto com um [prompt do sistema](#system-prompt), se você definiu um. O modelo não sabe nada sobre você, suas outras perguntas ou execuções anteriores. Por isso, uma boa pergunta:

- Dá todos os fatos necessários, com as unidades.
- Tem uma só resposta certa, que você mesmo conferiu.
- Diz como arredondar, o que fazer em caso de empate e em que forma escrever a resposta.
- Se parece com o trabalho que você quer que o modelo faça.
- É difícil o bastante para que alguns modelos falhem. Se todas as respostas estão certas, um modelo melhor não pode mostrar isso.

Por exemplo, `When does the parcel arrive?` é fraca, porque o modelo não sabe quando o pacote saiu. Já `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` pode ser respondida.

O nome do segundo campo depende de [como a resposta é verificada](#how-to-check-the-reply):

| Campo | Usado com | O que digitar |
| --- | --- | --- |
| **Resposta correta** | **Resposta curta** | Só a resposta, em uma linha, como `Wednesday` ou `135` |
| **Resposta exata** | **Texto exato** | A resposta inteira, letra por letra |
| **Resposta correta, em JSON** | **Campos JSON** | Um objeto JSON, como `{"city": "Paris"}` |
| **Exemplo de boa resposta para comparar (opcional)** | **Eu avalio** | Um exemplo que ajuda a pessoa que avalia |

O Modelshot compara cada resposta com esse texto, exceto no último caso, em que uma pessoa decide. Se o texto está errado, respostas certas parecem erradas, e o Modelshot não tem como perceber. Resolva a pergunta duas vezes ou peça a outra pessoa.

**Por que está certa (opcional)** é uma nota, como `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Os resultados a mostram abaixo da resposta esperada, por isso, meses depois, você vê por que uma resposta falhou sem resolver a pergunta de novo. Se você deixa o campo vazio, **O autor não deu nenhuma explicação.** aparece ali.

Uma pergunta pode ter até 96 KiB, uma resposta até 8 KiB e uma nota até 4 KiB. Um KiB são 1.024 bytes. Uma letra simples ocupa um byte e uma com acento, dois, por isso 96 KiB são cerca de 98.000 letras simples. Duas perguntas de um benchmark não podem ser iguais.

> Quando você executa o benchmark, cada pergunta vai para o provedor que você escolhe. A resposta e a nota ficam no seu computador, mas qualquer pessoa que receba o arquivo do benchmark, um snapshot feito com ele ou um relatório completo desse snapshot pode lê-las. Deixe de fora nomes, senhas e outros dados privados.

Há uma exceção. O [modelo juiz](#ai-judge), que você mesmo inicia na linha de comando, envia a pergunta, a resposta do modelo, a sua resposta e os critérios de avaliação ao modelo que avalia.

No terminal, a folha tem os campos `question`, `answer` e `explanation`. Veja [Comandos de benchmarks](#benchmark-commands).

### Como verificar a resposta

Decide como uma resposta do modelo é comparada com a sua. Há quatro formas: uma resposta curta, o texto exato, campos de dados ou a sua própria avaliação. Cada pergunta pode ter uma forma diferente.

| Opção | Boa para | Pontos |
| --- | --- | --- |
| **Resposta curta** | Uma palavra, um número ou uma letra, também depois de uma explicação longa | 1 ou nenhum |
| **Texto exato** | Um código ou uma frase fixa, quando a própria forma é o que se testa | 1 ou nenhum |
| **Campos JSON** | Vários valores de uma vez | 1 pela forma e 1 por valor certo |
| **Eu avalio** | Redações, resumos, traduções e outros textos livres | 1 para cada critério que você lista |

Os pontos de uma pergunta são divididos pelos pontos que ela pode ter, por isso todas as perguntas têm o mesmo peso. Um novo benchmark começa com a forma que você escolheu na [primeira página](#new-benchmark), e uma nova pergunta, com a forma da anterior. Teste sua escolha com [Testar uma resposta](#try-an-answer).

**Resposta curta** procura na resposta do modelo o último `The answer is` ou `The final answer is`, com ou sem dois-pontos, e lê a primeira linha de texto depois dele. Se essas palavras faltam, a primeira linha precisa ser a solução e nada mais.

| Resposta correta | Resposta do modelo | Resultado |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Certa |
| `Paris` | `Paris` | Certa |
| `Paris` | `The answer is: **Paris**` | Certa |
| `Paris` | `**The answer is:** Paris` | Nenhum ponto, os sinais de negrito estão nas palavras erradas |
| `Paris` | `The capital is Paris` | Nenhum ponto, a solução não está sozinha |
| `Paris` | `The answer is: Paris, France` | Nenhum ponto, há outra palavra |
| `85` | `The answer is: 85.0` | Certa, os números são iguais |
| `85` | `The answer is: 85 minutes` | Nenhum ponto, há uma unidade |
| `1000` | `The answer is: 1,000` | Nenhum ponto, escreva os números sem separador |
| `10.5` | `The answer is: 10,5` | Nenhum ponto, o sinal decimal é diferente |
| `B` | `The answer is: (B)` | Certa |
| `Velázquez` | `The answer is: Velazquez` | Nenhum ponto, falta o acento |

Maiúsculas, um ponto final, sinais de negrito em volta da solução e um espaço depois de uma vírgula não importam. Em `The answer is`, o T maiúsculo importa. Diga na sua pergunta que unidade, idioma e sinal decimal você espera.

**Pedir que o modelo termine com “The answer is: …”** acrescenta uma linha depois da sua pergunta: `End your reply with one line in this form: The answer is: X`. O modelo sabe então onde colocar a solução e pode se explicar antes. Deixe a caixa marcada, a não ser que sua pergunta já peça isso. A linha faz parte da pergunta, por isso é enviada, salva e mostrada na prévia. Ela é em inglês, também quando sua pergunta não é. A caixa vem marcada em uma nova pergunta e também em uma que você muda de outra forma para **Resposta curta**.

**Texto exato** exige os mesmos caracteres e nada mais, com as mesmas maiúsculas, os mesmos espaços e as mesmas quebras de linha. Para `Wednesday`, a resposta `Wednesday` está certa. `wednesday`, `Wednesday.`, `"Wednesday"` e `It is Wednesday` não recebem nada. Termine sua pergunta com uma frase como `Reply with the weekday and nothing else.` Se o seu texto começa ou termina com um espaço ou uma linha vazia, uma mensagem avisa, porque a resposta do modelo também precisa ter isso.

**Campos JSON** serve para dados. JSON é uma forma de escrever valores com nome entre chaves, e cada valor com nome é um campo. Se a resposta é `{"chairs": 3, "total": 135}`, o modelo pode ganhar 3 pontos:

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

**Eu avalio** não dá uma pontuação por si só. O Modelshot coleta as respostas, e depois você dá nota a cada uma com [Avaliar uma resposta](#review-an-answer) ou com o [modelo juiz](#ai-judge) na linha de comando. Até lá, a resposta está sem nota e fica fora da média. Em **O que uma boa resposta precisa fazer**, escreva um critério em cada campo, como `Names the two causes` ou `Has fewer than 100 words`. **Adicionar outro critério** acrescenta um campo, até 12, e o X remove um. Cada critério pode ter até 1 KiB. Escreva critérios a que uma pessoa possa responder com sim ou não, para que duas pessoas cheguem ao mesmo resultado.

No terminal, o campo `rule` da folha define isso, com `short`, `exact`, `json` ou `written`. `modelshot benchmark new --rule exact --out quiz.json` grava uma folha com essa regra. Com `--from FILE`, define a regra para todas as perguntas do arquivo.

### Testar uma resposta

Digite o que um modelo poderia responder e veja na hora se contaria como certo. Usa a mesma verificação que uma execução real. Nada é enviado, e o que você digita aqui não é salvo.

O campo existe em toda pergunta que o próprio Modelshot verifica. Ele não aparece com **Eu avalio**. O resultado aparece quando tanto a sua resposta quanto a resposta que você testa estão preenchidas.

| Mensagem | O que significa |
| --- | --- |
| **Certa. Recebe nota máxima.** | Esta resposta ganha todos os pontos. |
| **Nenhum ponto. A resposta final é diferente.** | O Modelshot leu uma resposta que não é a sua. Procure uma unidade, uma segunda palavra, um acento que falta, sinais de negrito nas palavras erradas ou uma letra minúscula no início de `The answer is`. |
| **Nenhum ponto. A mensagem precisa conter só a resposta ou terminar com “The answer is: …”.** | A resposta é uma frase, e o Modelshot não consegue saber qual parte é a solução. |
| **Nenhum ponto. O texto é diferente, contando espaços e sinais.** | Com **Texto exato**, cada caractere conta. |
| **Nenhum ponto. A resposta precisa ser um único objeto JSON com exatamente estes campos.** | Com **Campos JSON**, há outro texto, ou um campo falta ou sobra. |
| **Pontos: 2 de 3. total deveria ser 135.** | Com **Campos JSON**, este valor é diferente. Os outros ganham os pontos deles. |

Veja em [Como verificar a resposta](#how-to-check-the-reply) os pontos de cada forma.

Teste mais do que a resposta perfeita. Por exemplo:

- Sua própria resposta no meio de uma frase inteira.
- A resposta com a unidade ou sem o acento.
- Uma resposta errada que parece semelhante. Ela precisa falhar.

Se uma boa resposta não recebe pontos, mude a pergunta para que ela peça uma forma mais clara ou escolha outra maneira de verificá-la.

O campo contém uma só linha. As quebras de linha em um texto que você cola viram espaços. Por isso, uma resposta que continua em outra linha depois da solução pode falhar aqui e passar em uma execução. Em um benchmark com [várias variantes](#several-versions-of-a-question), o texto que você testa é comparado com a resposta de **Variante 1**.

No terminal, use `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Assunto, nível e ID

Rótulos que organizam suas perguntas, para que os resultados mostrem em que tipo de pergunta um modelo falha. Eles não são enviados ao modelo e não mudam como uma resposta é verificada.

Abra **Assunto, nível e ID** no fim de uma pergunta. Você pode deixar tudo como está. Isso se torna útil quando um benchmark tem perguntas de tipos diferentes.

| Campo | Para que serve | No início |
| --- | --- | --- |
| **Assunto** | A matéria, como `history`. Os resultados mostram a pontuação e as variações de cada assunto. | `general` |
| **Habilidade** | O que a pergunta pede que o modelo faça, como `dates`. [Pontuação por habilidade](#scores-by-skill) mostra uma linha para cada combinação de assunto e habilidade. | `general` |
| **ID** | Um nome para esta pergunta no arquivo do benchmark e na prévia. Duas perguntas não podem ter o mesmo. | `question-1`, `question-2` e assim por diante |
| **Nível** | A dificuldade que você acha que ela tem: 1 para fácil, 2 para média, 3 para difícil. | 2 |

Dê o mesmo assunto às perguntas que pertencem ao mesmo grupo, sempre escrito da mesma forma. Dois ou três assuntos com várias perguntas cada um dizem mais que dez assuntos com uma.

Ninguém verifica o nível. Uma pergunta do nível 3 vale o mesmo que uma do nível 1. Em um benchmark com [variantes de cada pergunta](#several-versions-of-a-question), as perguntas que mudam e têm o mesmo assunto, habilidade e nível são comparadas como um só grupo.

Você raramente precisa mudar um ID. Uma pergunta mantém o ID quando você edita o benchmark. Se você remove uma pergunta, uma versão posterior pode dar o ID dela a outra. A lista de respostas mostra a primeira linha de uma pergunta, e não o ID.

O assunto, a habilidade e o ID podem ter até 64 letras de A a Z, dígitos, hifens, sublinhados e pontos. Você pode digitar qualquer coisa. Um rótulo que precisa ser escrito de outra forma mostra abaixo do campo como ele fica, por exemplo **Nome salvo: Historia-de-Espana.**

No terminal, a folha tem os campos `topic`, `skill`, `level` e `id`.

### Perguntas de uma planilha

Acrescenta muitas perguntas de uma vez a partir de duas colunas de uma planilha ou de um arquivo CSV. Você vê o que foi entendido antes de qualquer coisa ser acrescentada ao seu benchmark.

1. Na sua planilha, selecione duas colunas: a pergunta e a resposta correta. Uma terceira coluna pode dizer por que a resposta está certa.
2. Copie-as e cole-as na caixa desta página.
3. Olhe a lista abaixo de **3 perguntas encontradas**, ou do número que aparecer. Ela mostra as cinco primeiras.
4. Escolha **Adicionar 3 perguntas**. O botão mostra quantas serão acrescentadas.

A página se abre com **Colar perguntas de uma planilha** quando você começa um benchmark ou com **Colar de uma planilha** abaixo das suas perguntas. Esse botão não aparece em um benchmark com [variantes de uma pergunta](#several-versions-of-a-question), e um arquivo CSV que você abra nesse caso é recusado, porque ele tem só uma variante de cada pergunta.

**Escolher arquivo CSV…** lê um arquivo em vez de um texto colado. CSV é uma forma de texto simples que todo programa de planilhas consegue salvar. Funcionam arquivos que terminam em `.csv`, `.tsv` ou `.txt`, até 1 MiB. Se o seu programa oferece CSV em UTF-8, escolha essa opção, para que cada acento chegue como você o escreveu. Um arquivo do Excel, do Numbers ou do OpenDocument não pode ser lido diretamente. Salve-o antes como CSV. O texto do arquivo aparece na caixa, onde você pode corrigi-lo. Se você digitou ou colou outra coisa ali, acrescente-a ou apague-a antes. Até lá, nenhum arquivo é aberto, porque ele substituiria o seu texto.

Como as linhas são lidas:

- Uma linha da planilha é uma pergunta. Linhas vazias são puladas.
- As colunas são separadas por tabulações, vírgulas ou pontos e vírgulas, com ou sem um espaço depois. Se há uma tabulação, ela vale, a não ser que uma vírgula ou um ponto e vírgula sirva claramente melhor, por exemplo porque divide os títulos ou, em um arquivo `.csv`, porque divide todas as linhas e a tabulação não. Sem tabulação, o Modelshot usa o sinal que divide a maior parte das linhas em duas ou três colunas.
- Uma célula que contém o sinal separador ou uma quebra de linha precisa estar entre aspas duplas. Os programas de planilhas fazem isso por você.
- A primeira linha fica de fora se as duas primeiras células dela são títulos, como `Question` e `Answer`, `Prompt` e `Expected` ou `Pregunta` e `Respuesta`. Se os títulos põem a resposta primeiro, como `Answer` e `Question`, as duas colunas trocam de lugar. Qualquer outro título é tomado por uma pergunta, por isso remova-o.
- Uma primeira coluna que só numera as perguntas fica de fora. O título dela é `No`, `Nr`, `#`, `ID` ou uma palavra parecida, ou cada célula abaixo de outro título está vazia ou é um número como `1` ou `q-1`. Sem títulos, ela precisa contar as linhas, como 1, 2 e 3. Você lê então **A primeira coluna, “No”, fica de fora. Se as perguntas precisarem dela, escreva o conteúdo nas próprias perguntas.**
- Se uma coluna com outro título, como `Topic`, fica antes da pergunta e contém textos, nenhuma linha é aceita, porque o Modelshot não consegue saber se eles fazem parte da pergunta. O mesmo acontece com títulos como `Input`, `Question` e `Answer`.

As novas perguntas são verificadas como a última pergunta do seu rascunho ou, se não há nenhuma, como **Resposta curta**. Com **Campos JSON**, a segunda coluna precisa conter objetos JSON. Com **Eu avalio**, a segunda coluna é o que uma boa resposta precisa fazer.

Para respostas curtas, **Pedir que o modelo termine com “The answer is: …”** acrescenta uma linha a cada pergunta, para que o Modelshot encontre a solução em uma resposta longa. A opção está ativada no início. Desative-a se suas perguntas já pedem isso. Veja [Como verificar a resposta](#how-to-check-the-reply).

| Mensagem | O que significa |
| --- | --- |
| **Cada linha precisa de uma pergunta e da resposta dela. Copie as duas colunas de uma vez.** | Nenhuma pergunta foi encontrada. Muitas vezes, só uma coluna foi copiada. |
| **1 linha sem pergunta ou sem resposta fica de fora: “Capital?”.** | Uma das duas células está vazia. A mensagem cita a primeira linha assim. |
| **1 linha com mais de três colunas fica de fora. Copie só a pergunta, a resposta e o motivo.** | O Modelshot não adivinha qual coluna contém a resposta. |
| **Um benchmark pode ter até 50 perguntas. As primeiras 50 são adicionadas.** | O resto fica de fora. O número é menor se o seu rascunho já tem perguntas. |

Adicionar ainda não salva nada. As perguntas ficam recolhidas na sua lista, onde você pode abrir e mudar cada uma. Se o benchmark não tem nome, ele recebe o nome do arquivo. Uma pergunta que aparece duas vezes é acrescentada duas vezes, e [salvar](#save-a-benchmark) diz depois quais são iguais. **Voltar** retorna sem acrescentar nada e guarda o seu texto. O formulário diz então **3 perguntas coladas ainda não foram adicionadas.** Escolha **Mostrar** para voltar a elas ou **Descartar** para esquecê-las. O benchmark não é salvo antes de você decidir. Se você começou por esta página, **Voltar** pergunta antes de o seu texto se perder.

No terminal, `modelshot benchmark new --from FILE` lê um arquivo CSV, e `modelshot benchmark new --from - --name NAME`, as linhas que você cola. Os dois salvam as perguntas na sua biblioteca. Com `--out SHEET`, eles gravam uma folha que você ainda pode mudar.

### Variantes de uma pergunta

Permite escrever cada pergunta em três ou mais variantes com outros dados. Cada snapshot repete uma variante e também usa outra que muda, por isso um modelo não pode sabê-la de cor.

Você encontra a caixa **Escrever variantes de cada pergunta** em **Mais opções**. Ela está desativada no início e vale para o benchmark inteiro.

| O que muda | Desativada | Ativada |
| --- | --- | --- |
| Você escreve para cada pergunta | 1 variante | De 3 a 128 variantes |
| Um snapshot usa para cada pergunta | 1 variante | 2 variantes |
| Igual em cada rechecagem | Todas as perguntas | Uma variante de cada pergunta |
| Diferente em cada rechecagem | Nada | Outra variante de cada pergunta |

Deixe-a desativada no seu primeiro benchmark. Há menos para escrever, uma execução é mais curta, e você sempre compara respostas às mesmas perguntas.

Ative-a se você mede o mesmo modelo muitas vezes e quer saber se uma boa pontuação também vale para perguntas que ele não acabou de ver. Os resultados mostram então duas pontuações. A [pontuação das repetidas](#replay-score) é a da variante que se repete, e a [pontuação das novas](#fresh-score), a da que muda. O preço é escrever mais e enviar o dobro de solicitações: 10 perguntas geram 20 em cada snapshot.

Quando você a ativa, o seu texto vira **Variante 1**, e cada pergunta ganha mais duas variantes vazias. **Adicionar variante** acrescenta uma. **Remover variante** tira uma na hora, sem um jeito de trazê-la de volta, e não aparece enquanto uma pergunta só tem 3. Cada variante tem sua própria pergunta, resposta e nota. A forma de verificar a resposta, os critérios de quem avalia, o assunto, a habilidade, o nível e o ID são comuns a todas. Com **Campos JSON**, todas as variantes precisam dos mesmos nomes de campo.

Mude os dados e mantenha a tarefa. Por exemplo, com a pergunta sobre o pacote que chega 3 dias úteis depois:

| Variante | O pacote sai na | Resposta correta |
| --- | --- | --- |
| **Variante 1** | Sexta-feira | `Wednesday` |
| **Variante 2** | Segunda-feira | `Thursday` |
| **Variante 3** | Quinta-feira | `Tuesday` |

Mantenha as variantes com a mesma dificuldade. Se uma é mais difícil, a pontuação muda embora o modelo não tenha mudado, e o Modelshot não tem como perceber.

A [seed](#seed) do primeiro snapshot decide qual variante se repete. Nem sempre é a **Variante 1**. Uma [rechecagem](#recheck) a usa de novo e escolhe uma variante que muda e que o snapshot anterior não usou. Com 3 variantes, a que muda alterna entre as outras duas. Escreva mais para uma série longa.

Se você desativa a caixa de novo, só a **Variante 1** de cada pergunta é salva. As outras variantes continuam no rascunho até você salvar ou sair, caso você mude de ideia.

No terminal, `modelshot benchmark new --rotating --out quiz.json` grava uma folha com variantes.

### Versão e créditos

Um número de versão que distingue dois estados do seu benchmark e quatro notas curtas sobre quem escreveu as perguntas e de onde elas vêm. Você não precisa de nenhum deles para um primeiro teste.

Abra **Mais opções** abaixo das perguntas para vê-los.

**Versão** importa depois de uma mudança. Uma pontuação só tem sentido junto com as perguntas por trás dela, por isso cada mudança salva recebe uma versão própria. Um novo benchmark começa com `1`. Quando você [edita](#preview-a-benchmark) um, o Modelshot preenche a próxima que está livre na sua biblioteca: `2` depois de `1`, `1.10` depois de `1.9` e `beta-2` depois de `beta`. Você pode digitar outra. Ela pode ter até 64 letras de A a Z, dígitos, hifens, sublinhados e pontos. Se precisa ser escrita de outra forma, a linha abaixo diz **Gravada como** e mostra como.

As quatro notas acompanham o benchmark, também quando você o compartilha:

| Campo | O que escrever | No início |
| --- | --- | --- |
| **Autor** | Quem escreveu as perguntas. Cite também o primeiro autor se você copiou algo. | `Local author` |
| **De onde vêm as perguntas** | Um livro, uma prova ou um endereço da web, ou que você mesmo as escreveu | `Original` |
| **Termos de reutilização** | O que os outros podem fazer com elas, como `Private` ou o nome de uma licença como `CC BY 4.0` | `Private` |
| **Como foram selecionadas** | Por que estas perguntas e não outras, como `The ten we get most often` | `Manual` |

Elas não mudam nada em como um modelo é testado. Preencha-as antes de compartilhar o benchmark e, de preferência, antes do primeiro snapshot. Elas também ajudam você quando abre o arquivo um ano depois.

**Termos de reutilização** é uma nota, e não uma trava. Ela não impede ninguém que tenha o arquivo. O Modelshot não pode saber se você tem o direito de compartilhar um texto, por isso verifique isso você mesmo.

Quando você edita um benchmark, as três primeiras notas continuam. **Como foram selecionadas** muda para `Manual selection or edit from SHA-256` e um código longo. O código é a soma de verificação da versão de que você partiu, para que quem lê veja de onde vem a sua. Você pode acrescentar algo ou escrever outra coisa.

Nenhuma das quatro pode ficar vazia, e cada uma pode ter até 4.096 bytes, mais ou menos o mesmo número de letras. Elas não contêm quebras de linha. Uma quebra que você cola vira um espaço. A [prévia](#preview-a-benchmark) mostra o autor e os termos abaixo do nome, e as outras duas em **Fonte e verificação**.

Esta parte também contém a caixa das [variantes de uma pergunta](#several-versions-of-a-question). Isso é outra coisa: escreve uma mesma pergunta de formas diferentes dentro do mesmo benchmark.

No terminal, a folha tem os campos `version`, `author`, `source`, `license` e `selection`.

### Salvar um benchmark

Verifica o que você escreveu e guarda o benchmark na sua biblioteca neste computador. Nada é enviado. Se falta algo, o Modelshot diz o que é e leva você até lá.

O botão no alto da página é **Salvar benchmark** em um novo e **Salvar nova versão** quando você edita um. Se está tudo ali, a [prévia](#preview-a-benchmark) do benchmark pronto se abre com a mensagem **Salvo na sua biblioteca.** De lá, você pode usá-lo em um novo snapshot.

Se falta algo, uma linha no alto diz quanto e cita a primeira coisa. Por exemplo: **Faltam 3 coisas para poder salvar. Nome: Dê um nome ao benchmark.** Cada campo que precisa de você tem um contorno vermelho com uma mensagem embaixo, e a pergunta dele tem um sinal de aviso na lista. O primeiro já está pronto para você digitar. Quando ele está certo, a mensagem dele desaparece, e **Ir até lá** leva ao próximo. Depois escolha o botão de novo.

| Mensagem | O que fazer |
| --- | --- |
| **Dê um nome ao benchmark.** | Digite um nome. |
| **Use pelo menos uma letra de A a Z ou um dígito.** | Um nome, assunto, habilidade ou ID só tem sinais ou letras que o arquivo não pode conter. Acrescente uma letra simples ou um dígito. |
| **Escreva a pergunta.** | Uma pergunta está vazia. Preencha-a ou remova-a. |
| **Isto pergunta o mesmo que a pergunta 1.** | Duas perguntas são iguais. Mude ou remova uma delas. |
| **Isto repete outra variante da mesma pergunta.** | Mude os dados em uma das variantes. |
| **Adicione a resposta correta.** | Só uma pergunta que você mesmo avalia pode ficar sem uma. |
| **Isto não pode ser verificado como resposta curta. Escreva em uma linha.** | A resposta tem uma quebra de linha ou só sinais que a verificação retira ou encontra em uma resposta vazia. Encurte-a ou use outra [forma de verificar a resposta](#how-to-check-the-reply). |
| **2 perguntas coladas ainda não foram adicionadas.** | Você saiu da página [Perguntas de uma planilha](#questions-from-a-spreadsheet) sem acrescentá-las. **Mostrar** volta a elas. **Descartar** as esquece. |
| **Escreva a resposta em JSON, como {"cidade": "Paris"}.** | Verifique as chaves, as aspas e as vírgulas. |
| **Use de 1 a 12 campos.** | Remova alguns ou peça-os em uma segunda pergunta. |
| **Mude o nome do campo** e mais | O nome de um campo tem um espaço, um acento ou outro sinal, ou é longo demais. |
| **O número em** um campo **é longo demais para ser comparado com exatidão. Coloque-o entre aspas.** | Escreva-o como texto e peça texto também ao modelo. |
| **Use os mesmos nomes de campo em todas as variantes.** | Compare-os com os de **Variante 1**. |
| **Escreva de 3 a 128 variantes desta pergunta.** | A pergunta tem [variantes](#several-versions-of-a-question) de menos ou demais. Escolha **Adicionar variante** ou remova algumas. |
| **Diga o que uma boa resposta precisa fazer.** | Um critério está vazio. Preencha-o ou remova-o com o X dele. |
| **A pergunta 1 tem o mesmo ID.** | Mude um dos dois em [Assunto, nível e ID](#topic-level-and-id). |
| **Selecione pelo menos uma pergunta.** | Todas as caixas estão vazias. Marque uma. |
| **Um benchmark pode ter até 50 perguntas. Remova algumas.** | Escreva o resto como um segundo benchmark. |
| **Informe uma versão, como 1.** | A versão está vazia ou não tem nenhuma letra simples nem dígito. |
| **Sua biblioteca já tem esta versão. Escreva outra.** | Já existe um benchmark com este nome e esta versão. Mude um dos dois. |
| **Preencha os quatro créditos, cada um em uma linha.** | Uma das [quatro notas](#version-and-credits) está vazia ou tem mais de 4.096 bytes. |
| **Encurte** e um tamanho | Um texto é longo demais. Os tamanhos são 96 KiB para uma pergunta, 8 KiB para uma resposta, 4 KiB para uma nota e 1 KiB para um critério. |

Mais duas mensagens podem aparecer em vermelho acima da página. **o arquivo de benchmark ultrapassa 4 MiB** significa que o benchmark inteiro tem texto demais, cerca de quatro milhões de letras, por isso divida-o em dois. **dados que contêm uma credencial de provedor** significa que uma das suas chaves de API está em algum lugar do texto. Remova-a.

Salvar grava um arquivo na pasta `benchmarks` da sua [pasta de dados](#data-folder). Ele contém as perguntas, as respostas, as notas, os critérios de avaliação, os rótulos e os créditos como texto legível. O que você digitou em [Testar uma resposta](#try-an-answer) não está nele, nem as perguntas sem marca. Um ponto no fim de uma resposta curta fica de fora, porque a verificação o ignora.

Uma versão salva nunca muda. **Salvar nova versão** grava um segundo arquivo ao lado do primeiro, mesmo que você não tenha mudado nada. Se o formulário de um novo snapshot estava usando a versão anterior, ele passa para a nova, e a mensagem é **Salvo na sua biblioteca. A página Novo snapshot usa esta versão agora.** Seus snapshots mantêm as perguntas com que foram feitos.

Snapshots feitos com duas versões não podem ser comparados, por menor que seja a mudança, mesmo que seja só um crédito. Por isso, corrija suas perguntas antes de começar uma série longa. Veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

O Modelshot verifica a forma do que você escreveu. Ele não pode saber que uma resposta está errada ou que uma pergunta não está clara. Leia cada pergunta na prévia como se você fosse o modelo. Você consegue responder só com o texto, e a sua resposta é a que está abaixo dele?

No terminal, `modelshot benchmark check FILE` cita tudo o que falta, e `modelshot benchmark save FILE` salva o benchmark.

## Configurações e ferramentas

### Página Configurações

A página em que você escolhe a aparência do Modelshot e como ele se abre. Ela só muda o próprio aplicativo, e nunca seus snapshots ou a forma de fazer perguntas a um modelo.

Para abri-la, escolha **Configurações** perto do fim da barra lateral ou pressione Ctrl e `,`. Em um Mac, pressione Command em vez de Ctrl.

Cada mudança vale na hora e é salva para a próxima vez que você iniciar o aplicativo. Não há um botão para salvar, e a observação ao lado do título diz isso: **Cada mudança é salva na hora**.

| Configuração | O que muda |
| --- | --- |
| **Idioma** | O idioma dos menus, das explicações e dos resultados. Veja [Idioma](#language). |
| **Tamanho do texto** | O tamanho do texto e dos controles. Veja [Tamanho do texto](#text-size). |
| **Tema** | Cores claras ou escuras. Veja [Tema](#theme). |
| **Barra lateral** | Nomes ou só ícones na borda esquerda. Veja [Barra lateral](#sidebar). |
| **Reduzir movimento** | Se os controles aparecem e deslizam aos poucos. Veja [Reduzir movimento](#reduce-motion). |
| **Página inicial** | A página que você vê ao iniciar. Veja [Página inicial](#first-page). |
| **Lembrar a janela** | Se a janela se abre com o último tamanho. Veja [Lembrar a janela](#remember-the-window). |
| **Tour** | **Fazer o tour** mostra o aplicativo com um exemplo simulado. Veja [O tour](#the-tour). |
| **Primeiros passos** | Mostra ou oculta uma lista curta para iniciantes na página Snapshots. Veja [Primeiros passos](#first-steps). |
| **Pasta de dados** | Mostra onde estão seus arquivos. **Copiar caminho** copia esse local, para que você possa colá-lo em um gerenciador de arquivos ou em um terminal. Veja [Pasta de dados](#data-folder). |

**Restaurar padrões**, no canto superior direito, devolve a aparência e o início do aplicativo ao estado original. Veja [Restaurar padrões](#restore-defaults).

O provedor, o modelo e as opções de uma execução não estão nesta página. Você os escolhe no formulário de um [novo snapshot](#new-snapshot), e **Salvar como padrão** guarda ali alguns deles. Veja [Salvar como padrão](#save-defaults). Os comandos em um terminal não usam as configurações desta página.

Enquanto uma execução que você iniciou está em andamento, **Configurações** e **Ferramentas** esperam até ela terminar. Você ainda pode mudar o tamanho do texto com o teclado. Uma execução agendada não bloqueia a página.

Se uma caixa vermelha diz **Estas configurações valem até você fechar o Modelshot. Não foi possível salvá-las**, o resto da linha dá o motivo, como um disco cheio ou uma permissão que falta. Corrija isso e mude qualquer configuração de novo.

No terminal, `modelshot config` mostra e muda os padrões de uma execução. As outras configurações só mudam a aparência da janela.

### Idioma

O idioma do aplicativo: inglês, espanhol, francês, alemão, português ou italiano. O Modelshot começa em inglês em todos os computadores, seja qual for o idioma do seu sistema.

Para escolher outro, abra **Configurações** e selecione-o na lista ao lado de **Idioma**, em **Aparência**. Antes de você ter um snapshot, os seis idiomas também ficam no fim da página **Snapshots**. Cada um tem o nome que os falantes dele usam, por isso você encontra o seu mesmo que não consiga ler o resto da página. A mudança vale na hora.

Ela muda os menus, os botões, as explicações, as mensagens e a forma como datas e números são escritos. Em um campo para um número, como **Temperatura**, você pode digitar uma vírgula ou um ponto antes das casas decimais. Isto continua como está:

- O que um modelo recebe. Uma pergunta com outras palavras é outra pergunta, e você não poderia mais comparar as respostas dela com as anteriores.
- Perguntas, respostas, avaliações e nomes, que ficam no idioma em que alguém os escreveu.
- Snapshots e arquivos exportados, que contêm suas observações em inglês. Assim um arquivo significa o mesmo em todos os computadores.

Para fazer perguntas a um modelo no seu próprio idioma, [escreva um benchmark](#new-benchmark) nele.

No terminal, tudo está em inglês, para que um script leia as mesmas palavras em todos os computadores. Não há um comando para mudar isso.

### Tamanho do texto

O tamanho do texto e dos controles na tela, de 80% a 200%. A opção Automático escolhe um tamanho adequado à altura da sua tela.

Aumente as letras se você precisa se inclinar para a frente para lê-las. Todo o resto cresce junto.

Escolha o tamanho em **Aparência**, em **Configurações**:

- **Automático** está ativado por padrão. Se você desmarca a caixa, o tamanho fica no número que aparece.
- Os botões de menos e de mais mudam o tamanho para o próximo passo de 10%. Eles também desativam **Automático**.

Você pode mudar o tamanho em qualquer página, também durante uma execução:

| Para fazer isto | Use |
| --- | --- |
| Mudar o tamanho passo a passo | Segure Ctrl e gire a roda do mouse, ou faça o gesto de pinça em um touchpad |
| Aumentar o texto | Ctrl e `+` |
| Diminuir o texto | Ctrl e `-` |
| Voltar para **Automático** | Ctrl e `0` |

Em um Mac, pressione Command em vez de Ctrl. Depois de cada uma dessas mudanças, o novo tamanho aparece por um momento no alto da janela.

Com **Automático**, o tamanho depende da altura da tela nas unidades que o seu sistema usa. Em uma tela que o sistema amplia, esse número é menor que o número de pixels.

| Altura da tela | Tamanho |
| --- | --- |
| Menos de 800 | 110% |
| De 800 a 1299 | 120% |
| De 1300 a 1899 | 140% |
| 1900 ou mais | 160% |

Vale a tela em que a janela se abriu. Se você move a janela para outra tela e o texto não fica bem nela, escolha você mesmo um tamanho. Se o sistema não informa a tela, **Automático** significa 120%.

Um texto grande precisa de mais espaço. Em uma janela pequena, a barra lateral passa a mostrar só ícones, e, se ainda falta espaço, barras de rolagem permitem chegar ao resto da página. Se você prefere um texto grande e os nomes na barra lateral, aumente a largura da janela.

No terminal, as letras são as do seu terminal, por isso não há um comando para isso.

### Tema

Define se o Modelshot usa cores claras, cores escuras ou segue a configuração do seu computador. Seus arquivos e resultados continuam os mesmos.

| Opção | O que você vê |
| --- | --- |
| **Sistema** | A configuração clara ou escura do Windows ou do macOS, também quando ela muda. É o padrão. |
| **Claro** | Texto escuro em uma página clara. |
| **Escuro** | Texto claro em uma página escura. |

No Linux, o aplicativo não recebe a configuração do sistema, por isso **Sistema** sempre significa cores claras ali. Escolha **Escuro** você mesmo, se quiser.

A mudança aparece na hora e continua na próxima vez que você iniciar o aplicativo. Há três lugares para fazê-la:

- **Configurações**, em **Aparência**.
- **Ferramentas**, também em **Aparência**.
- A [pesquisa](#find-anything), onde os três se chamam **Tema do sistema**, **Tema claro** e **Tema escuro**.

No terminal, as cores são as do seu terminal, por isso não há um comando para isso.

### Barra lateral

A barra lateral é a coluna na borda esquerda que leva a todas as páginas. Ela pode mostrar ícones com os nomes ou só os ícones, para deixar mais espaço para a página.

| Opção | O que você vê |
| --- | --- |
| **Automático** | Nomes e ícones enquanto a janela tem espaço para os dois, e só ícones em uma janela estreita. É o padrão. |
| **Só ícones** | Sempre só os ícones. |

Com **Automático**, um [tamanho do texto](#text-size) maior e este manual ao lado da página também ocupam espaço. Por isso, os nomes podem desaparecer embora você não tenha mudado a janela. Aumente a largura da janela, escolha um texto menor ou feche o manual para vê-los de novo.

Enquanto você vê só ícones:

- Pare o ponteiro sobre um ícone para ler o nome dele.
- A lista **Recentes**, com seus últimos snapshots, se reduz ao snapshot que está aberto. A [Página Snapshots](#snapshots-page) ainda tem todos eles.
- Um [agendamento](#active-schedule) ativo aparece como uma bolinha no ícone dele.

Escolha **Só ícones** se você quer uma página larga para respostas longas e já conhece os ícones.

No terminal, não há barra lateral nem um comando para ela.

### Reduzir movimento

Desliga os pequenos movimentos do aplicativo, como botões que deslizam e painéis que surgem aos poucos. Está desativado por padrão.

Ative esta opção se movimentos na tela cansam ou incomodam você. Os controles mudam então na hora, e os quadrados que mostram o andamento de uma execução não pulsam mais.

Nada mais muda. O Modelshot não lê a configuração parecida do seu sistema operacional, por isso ative esta você mesmo, ainda que use aquela.

No terminal, nada se move, por isso não há um comando para isso.

### Página inicial

A página que o Modelshot mostra ao iniciar. Escolha aquela em que você costuma começar.

| Opção | Boa se você principalmente |
| --- | --- |
| **Snapshots** | Lê e compara resultados anteriores. É o padrão. |
| **Novo snapshot** | Quer logo fazer perguntas a um modelo. Só abre o formulário. Nada é enviado antes de você mesmo iniciar uma execução. |
| **Benchmarks** | Escreve ou edita suas próprias perguntas. |

A escolha vale a partir da próxima vez que você iniciar o Modelshot. A página em que você está continua aberta.

Se você inicia o Modelshot abrindo um arquivo, esse arquivo aparece em vez da página inicial.

No terminal, cada comando vai direto ao resultado, por isso não há uma página inicial.

### Lembrar a janela

Abre o Modelshot com o tamanho que a janela tinha quando você a fechou. Está ativado por padrão.

O Modelshot guarda a largura, a altura e se a janela ocupava a tela inteira. Ele não guarda a posição, porque é o seu sistema que decide onde uma janela aparece. Se o último tamanho não cabe na tela, a janela se abre menor.

Se você desativa esta opção, o tamanho guardado é excluído. A partir daí, a janela sempre se abre com o tamanho original, que é amplo e cabe na sua tela.

Desative-a, por exemplo, se você compartilha um computador ou alterna com frequência entre uma tela grande e uma pequena.

No terminal, a janela é a do seu próprio terminal, por isso não há um comando para isso.

### Restaurar padrões

Devolve a aparência e o início do aplicativo ao estado original com um clique. Seus snapshots, benchmarks e chaves continuam como estão.

O botão fica no canto superior direito de **Configurações**. Ele age na hora, sem perguntar. A mensagem **A interface voltou às configurações padrão.** confirma isso. Não há um botão para desfazer, mas você pode escolher cada configuração de novo.

| Volta ao estado original | Valor |
| --- | --- |
| [Idioma](#language) | Inglês |
| [Tamanho do texto](#text-size) | **Automático** |
| [Tema](#theme) | **Sistema** |
| [Barra lateral](#sidebar) | **Automático** |
| [Reduzir movimento](#reduce-motion) | Desativado |
| [Página inicial](#first-page) | **Snapshots** |
| [Lembrar a janela](#remember-the-window) | Ativado |
| [Primeiros passos](#first-steps) | Visíveis até cada passo estar concluído |
| Largura da lista de respostas | A largura original |

O botão não toca nos seus snapshots e benchmarks, na [referência](#baseline) fixada, nos seus [modelos salvos](#saved-models), nos seus [perfis de configurações](#settings-profiles), em uma chave guardada nem no que [Salvar como padrão](#save-defaults) guardou.

Para devolver o formulário de um novo snapshot aos valores originais, mude-os ali e escolha **Salvar como padrão** de novo.

No terminal, `modelshot config --reset` restaura os padrões de uma execução. Para a aparência da janela, não há um comando.

### Menu Ferramentas

Um menu com ações que não pertencem a uma só página. Ele abre um arquivo, inicia o tour, cria um exemplo, lê de novo a lista de snapshots e muda as cores.

Escolha **Ferramentas** no fim da barra lateral.

| Item | O que faz |
| --- | --- |
| **Abrir snapshot…** | Abre um snapshot de qualquer pasta. Ctrl e O fazem o mesmo. Você também pode escolher aqui um arquivo de benchmark. Veja [Abrir arquivo de snapshot](#open-a-snapshot-file). |
| **Fazer o tour** | Mostra as partes principais do aplicativo em cerca de um minuto, com um exemplo simulado. Veja [O tour](#the-tour). |
| **Executar exemplo offline** | Cria dois snapshots simulados e os abre como uma comparação. |
| **Reconstruir índice** | Lê de novo todos os snapshots salvos e cria uma lista nova. Veja [Reconstruir índice](#rebuild-index). |
| **Sistema**, **Claro**, **Escuro** | Escolhem as cores. Veja [Tema](#theme). |
| **Atalhos de teclado** | Mostra a lista de teclas. Veja [Atalhos de teclado](#keyboard-shortcuts). |
| **Sobre o Modelshot** | Mostra a versão. **Licença da fonte** abre a licença das letras na tela. |

**Executar exemplo offline** não precisa de conta, chave nem rede e não custa nada. Os dois snapshots têm 12 perguntas cada um. O primeiro só tem respostas certas, e o segundo tem algumas erradas, para que você veja como é uma perda. As perguntas são sempre as mesmas.

Cada exemplo é salvo em uma pasta própria dentro de `examples`, na sua [pasta de dados](#data-folder). Ele não é acrescentado aos seus snapshots salvos. Para ver um desses arquivos depois, escolha **Abrir snapshot…**. Você pode excluir essas pastas a qualquer momento.

O exemplo traz sua própria [referência](#baseline). Ela sai quando você vai para outra página da barra lateral ou abre outro snapshot. Se você tinha fixado uma sua, ela volta nesse momento.

Enquanto uma execução que você iniciou está em andamento, o menu espera até ela terminar. Uma execução agendada não o bloqueia.

No terminal, cada item é um comando próprio, como `modelshot manual`, `modelshot paths` ou `modelshot --version`.

### Atalhos de teclado

Teclas que abrem páginas, percorrem os resultados e mudam o tamanho do texto sem o ponteiro. Nenhum atalho inicia uma execução nem autoriza o envio de algo.

Para ver a lista no aplicativo, escolha **Ferramentas** e **Atalhos de teclado** ou pressione Ctrl e `/`. Em um Mac, pressione Command em vez de Ctrl.

| Em qualquer lugar | Teclas |
| --- | --- |
| Novo snapshot | Ctrl e N |
| Pesquisar tudo | Ctrl e F, ou Ctrl e K |
| Snapshots | Ctrl e 1 |
| Benchmarks | Ctrl e 2 |
| Agendamento | Ctrl e 3 |
| Marketplace | Ctrl e 4 |
| Abrir arquivo de snapshot | Ctrl e O |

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
| Controle anterior | Shift e Tab |
| Usar o controle marcado | Espaço |
| Rolar uma página | Page Up, Page Down, Home ou End |
| Texto maior, menor ou automático | Ctrl e `+`, `-` ou `0` |
| Texto maior ou menor | Ctrl e a roda do mouse |
| Configurações | Ctrl e `,` |
| Fechar um painel | Esc |
| Mostrar a lista de atalhos | Ctrl e `/` |

| Ajuda | Teclas |
| --- | --- |
| Ajuda do controle em uso ou da página | F1 |
| Ajuda de qualquer item da tela | Ctrl e um clique nele |

Um contorno indica o controle em que o teclado está. Se você segura Ctrl por um momento, tudo o que tem uma explicação ganha um contorno. Veja [Ajuda ao lado de cada opção](#help-beside-every-option).

O que mais é bom saber:

- As teclas 1, 2, 3, J e K não fazem nada enquanto você digita em um campo. As setas para cima e para baixo ainda percorrem a lista de respostas enquanto você pesquisa nela.
- A linha entre a lista de respostas e a resposta também é um controle. Vá até ela com Tab e pressione a seta para a esquerda ou para a direita para mudar a largura da lista. Você também pode arrastá-la. Um clique duplo restaura a largura original.
- As teclas da primeira tabela e as de **Configurações** e da lista de atalhos esperam enquanto uma execução que você iniciou está em andamento. Elas também esperam enquanto o formulário **Avaliar resposta**, um diálogo de arquivo, a pesquisa ou outro painel está aberto e enquanto este manual cobre a página.
- Durante [o tour](#the-tour), as setas para a esquerda e para a direita mudam o passo, e Esc o encerra.

No terminal, as únicas teclas são Ctrl e C, que encerram uma execução em ordem.

### Reconstruir índice

O índice é um arquivo pequeno que faz a lista de snapshots se abrir depressa. Reconstruir lê de novo cada arquivo de snapshot e cria um índice novo. Nenhum snapshot é alterado.

Reconstrua-o quando a lista não corresponde aos arquivos no disco:

- Você copiou, renomeou, substituiu ou excluiu arquivos na pasta `snapshots` com o aplicativo aberto.
- Um comando em um terminal salvou um snapshot com o aplicativo aberto.
- A página Snapshots mostra **Índice indisponível. Lendo os arquivos locais diretamente.** O índice está danificado ou não pode ser aberto. A lista ainda funciona, mas pode demorar mais para carregar.

Escolha **Ferramentas** e depois **Reconstruir índice**. Com muitos arquivos ou com arquivos grandes, isso pode demorar um pouco. No fim, aparece uma destas duas mensagens:

- **Arquivos de snapshot lidos de novo e histórico reconstruído.** A lista está atualizada.
- **Arquivos de snapshot lidos de novo. Não foi possível gravar o índice, por isso eles são lidos todas as vezes.** A lista está certa, mas não é possível gravar na [pasta de dados](#data-folder). Verifique as permissões dessa pasta e o espaço livre no disco.

O Modelshot também lê a pasta cada vez que é iniciado e depois de cada execução, por isso você raramente precisa disto. Só são listados os arquivos que estão diretamente em `snapshots` e cujo nome termina em `.modelshot`.

Cada arquivo é verificado no caminho. Um arquivo que não passa aparece como **Snapshot inválido** e fica onde está. O mesmo snapshot com dois nomes conta uma vez. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

O índice é o arquivo `history.sqlite3` na pasta de dados. Ele contém nomes de arquivos, horas, provedores, nomes de modelos, nomes de benchmarks e pontuações, mas nenhuma pergunta nem resposta. Um índice danificado não é excluído. Ele recebe um novo nome que começa com `history-damaged`.

Reconstruir não pode trazer de volta um snapshot cujo arquivo não existe mais. Para isso, você precisa de um [backup](#back-up-or-move-your-data).

No terminal, `modelshot history --rebuild` faz o mesmo e mostra a lista.

## Arquivos e privacidade

### Pasta de dados

Uma só pasta neste computador contém tudo o que o Modelshot salva para você: snapshots, seus próprios benchmarks, relatórios e configurações. Remover o aplicativo deixa essa pasta no lugar.

Para ver onde ela está, abra **Configurações** e olhe **Pasta de dados** em **Seus arquivos**. O caminho aparece ali, e **Copiar caminho** o copia. Cole-o na linha de endereço de um gerenciador de arquivos ou em um terminal.

| Sistema | Local habitual |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

No Linux, a variável `XDG_DATA_HOME` pode mudá-la de lugar. No Windows e no macOS, a pasta de uma versão preliminar antiga continua em uso se você tem uma.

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
| `interface.json` | As escolhas da [Página Configurações](#settings-page) e o tamanho da janela. |
| `kept-keys.json` | Os nomes dos provedores cuja chave o seu sistema guarda. Nunca contém uma chave. |
| `baseline.id` | Qual snapshot é a [referência](#baseline) fixada. |
| `history.sqlite3` | O [índice](#rebuild-index), uma lista que pode ser criada de novo. |
| `.lock` | Um arquivo vazio. Com ele, o aplicativo e o terminal esperam a vez quando os dois mudam algo. |

As pastas e os arquivos aparecem quando são necessários pela primeira vez, por isso a sua pode ter menos.

Nomes que começam com `preferences-before-reset`, `saved-before-reset`, `interface-damaged` ou `history-damaged` são arquivos antigos que não puderam ser lidos. O Modelshot os guarda em vez de excluí-los. O mesmo vale para um arquivo em `benchmarks` que termina em `.damaged`. Você pode excluí-los quando não precisa do que está dentro.

No Linux e no macOS, o Modelshot cria suas pastas e arquivos de modo que só a sua conta de usuário possa lê-los. No Windows, valem as permissões da pasta que os contém.

Para usar outra pasta, defina a variável `MODELSHOT_HOME` com um caminho completo antes de iniciar o aplicativo ou um comando. Os dois a usam. Isso mantém separados projetos diferentes:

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

### Fazer backup ou mover seus dados

Seus snapshots só existem neste computador até você copiá-los. Uma cópia da pasta de dados é um backup de todos eles, e a mesma cópia leva seu trabalho para outro computador.

Para fazer um backup:

1. Deixe todas as execuções terminarem e feche o aplicativo.
2. Encontre a [pasta de dados](#data-folder). **Copiar caminho** em **Configurações** dá a você o local dela.
3. Copie a pasta inteira para um lugar privado, como um disco que só você usa.

Arquivos que você salvou em outras pastas não fazem parte dela. Copie-os também.

Se você quer menos do que tudo, escolha nesta lista:

| Copie | Para guardar |
| --- | --- |
| `snapshots` e `baseline.id` | Seus resultados e a [referência](#baseline) fixada |
| `benchmarks` | Suas próprias perguntas e as que você baixou |
| `exports` | Relatórios e outros arquivos que você salvou ali |
| `preferences.json` e `saved.json` | Padrões, modelos e perfis de configurações salvos |
| `interface.json` | O tamanho do texto, o tema e as outras escolhas em **Configurações** |

Você nunca precisa de `history.sqlite3` nem de `marketplace`. O Modelshot cria de novo o primeiro e a lista, e você pode entrar de novo na sua conta. Deixe `marketplace` fora de uma cópia que outras pessoas podem abrir, porque ela contém os [dados da sua sessão](#sign-in-to-a-marketplace) por até 90 dias.

As chaves de API não estão na pasta. Se você [salvou uma chave](#remember-a-key), é o cofre de senhas do seu sistema que a guarda, e uma cópia da pasta não a inclui. Digite suas chaves de novo no outro computador.

Para mudar para outro computador ou restaurar um backup:

1. Instale o Modelshot ali e inicie-o uma vez, para que a pasta de dados exista. Depois feche-o.
2. Copie seus arquivos para os mesmos lugares dentro dessa pasta. Não substitua um arquivo de que você ainda precisa.
3. Inicie o aplicativo. Os snapshots aparecem na lista. Se o aplicativo estava aberto enquanto você copiava, escolha **Reconstruir índice** em **Ferramentas**.

O mesmo snapshot com dois nomes conta uma vez. Para verificar um arquivo, informe o caminho dele a este comando:

```sh
modelshot verify before.modelshot
```

Uma versão mais antiga do Modelshot pode recusar arquivos de uma mais nova, por isso instale a mesma versão ou uma mais nova.

Mantenha a própria pasta de dados em um disco deste computador. Uma execução com um modelo real precisa bloquear um arquivo ali, e alguns discos de rede não conseguem fazer isso. Uma pasta copiada para um serviço na nuvem envia para lá suas perguntas e respostas.

> Um backup não é criptografado. Quem consegue abri-lo consegue ler cada pergunta e resposta que há nele.

### Informações privadas

O que fica neste computador, o que é enviado a outros e o que seus arquivos podem revelar. O Modelshot funciona sem uma conta e não envia dados de uso.

Algo só sai deste computador nestes casos:

| Quando | O que é enviado e a quem |
| --- | --- |
| Uma execução com um provedor na nuvem | As perguntas, seu prompt do sistema, as configurações e sua chave de API, a esse provedor. O Modelshot também pergunta ao OpenRouter quanto custou uma resposta. |
| Uma execução com um servidor neste computador | As perguntas, seu prompt do sistema e as configurações, a esse servidor. O servidor pode repassá-los, e o Modelshot não consegue ver isso. |
| **Carregar modelos**, ou Enter no campo **Chave de API** | Um pedido da lista de modelos, ao provedor ou servidor que você escolheu. Um provedor na nuvem também recebe sua chave. Nenhuma pergunta é enviada. |
| Um modelo juiz, iniciado em um terminal | A pergunta, a resposta esperada, os critérios e a resposta, ao modelo juiz que você indica |
| **Marketplace** | Um pedido da lista, ou do arquivo e das classificações do benchmark que você escolhe, a `api.modelshot.dev` ou à lista que você usa no lugar dela. O servidor vê seu endereço de rede. |
| Uma conta no marketplace | Os dados da sua sessão e o que você publica, classifica, escreve ou denuncia quando pressiona o botão que envia, ao mesmo servidor |
| Um link como **Obter chave** | Seu navegador abre a página. |

Nenhuma pergunta vai para um provedor na nuvem antes de você permitir. Veja [Para onde vão os prompts](#where-prompts-go), [Modelo juiz](#ai-judge) e [Página Marketplace](#marketplace-page). Um relatório salvo não carrega nada da rede quando você o abre.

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

Uma [chave de API](#api-key) nunca é gravada em um arquivo do Modelshot. Ela fica na memória até você fechar o aplicativo. Se você marca a caixa para [guardar a chave](#remember-a-key), o cofre de senhas do seu sistema a mantém. Isso protege a chave se alguém copiar seu disco, mas não de outro programa executado com a sua conta. Veja [Guardar uma chave](#remember-a-key).

O Modelshot também procura nos seus textos e arquivos as chaves que conhece:

- Se uma resposta repete sua chave, a resposta é descartada.
- Uma execução cujas perguntas ou cujo prompt do sistema contêm a chave não começa.
- Um benchmark, um modelo salvo, um perfil de configurações ou padrões salvos que contêm a chave são recusados.
- Um relatório que contém uma chave não é salvo, tanto se você digitou a chave quanto se o Modelshot a guarda ou se uma [variável de ambiente](#api-key) a contém.
- Um snapshot que contém a chave de uma variável de ambiente não é aberto. Uma chave que você digitou ou que o Modelshot guarda não é procurada ali.

Isso só encontra uma chave completa de pelo menos 8 caracteres, e não uma parte dela nem uma forma alterada. Por isso, nunca digite uma chave em uma pergunta, em um identificador de modelo, em um prompt do sistema ou em um comando. Se outras pessoas podem ter visto uma chave, revogue-a no site do provedor.

Antes de remover o Modelshot de um computador, desmarque **Salvar esta chave com segurança no …** em cada provedor. Senão, o cofre de senhas manteria as [chaves salvas](#remember-a-key).

Uma soma de verificação em um snapshot mostra que o arquivo não foi alterado por acidente. Ela não prova quem o escreveu.

Se você encontrar um problema de segurança, não o descreva na lista pública de problemas. Informe-o pela [página de segurança](https://github.com/occarjlg6/modelshot/security).

### Preferências danificadas

Não é possível ler o arquivo com seus padrões salvos, por isso o Modelshot iniciou com padrões offline seguros. Seus snapshots não são afetados, e o arquivo antigo é mantido.

Esta mensagem fica então acima de todas as páginas: **Não foi possível ler preferences.json. O Modelshot iniciou com as configurações padrão offline.** A causa habitual é uma mudança feita à mão, um valor fora dos limites, um disco danificado ou um arquivo de uma versão mais nova.

Você pode trabalhar como sempre. O formulário de um novo snapshot começa com uma simulação, por isso nada é enviado por engano. Até você resolver o problema, o formulário não mostra **Salvar como padrão**, e os comandos que usam os padrões, como `modelshot snapshot`, terminam com **cannot read preferences.json safely.**

Para resolver:

1. Pare uma execução ou um agendamento, se há um ativo. O botão espera por isso.
2. Escolha **Manter arquivo antigo e restaurar padrões** na mensagem.
3. Leia o aviso que aparece. Depois de **Configurações padrão offline restauradas. As anteriores foram salvas em** vem o local do arquivo antigo.
4. Preencha de novo o formulário de um [novo snapshot](#new-snapshot) e escolha **Salvar como padrão**. O botão está em **Configurações avançadas**.

O arquivo antigo vai para uma pasta cujo nome começa com `preferences-before-reset`, dentro da [pasta de dados](#data-folder). Você pode abri-lo com um editor de texto para consultar seus valores anteriores. O formulário também volta ao estado original, por isso termine um snapshot que esteja preparando antes de escolher o botão.

Os padrões offline são:

| Configuração | Valor |
| --- | --- |
| Provedor e modelo | Simulação, todas corretas |
| Tamanho do benchmark | Rápido |
| Tentativas por pergunta | 1 |
| Limite de tokens de saída | 512 |
| Perguntas extras e endereço do servidor | Nenhum |

Dois outros arquivos podem ficar danificados da mesma forma:

- Com `saved.json`, o formulário diz **Não é possível ler os modelos e perfis salvos.** Escolha **Detalhes** e depois **Manter arquivo antigo e recomeçar**. O arquivo antigo vai para uma pasta cujo nome começa com `saved-before-reset`, e suas listas de modelos e perfis salvos ficam vazias de novo. Você pode digitar um identificador de modelo sem elas.
- Com `interface.json`, as escolhas em **Configurações** voltam aos padrões sem uma mensagem. Escolha-as de novo. O arquivo antigo é mantido com um nome que começa com `interface-damaged`.

No terminal, `modelshot config --reset` faz o mesmo com as preferências, e `modelshot saved reset`, com os modelos e perfis salvos. Se o aplicativo está aberto, inicie-o de novo depois.

## Linha de comando

### Noções básicas da linha de comando

O comando modelshot faz o trabalho do aplicativo a partir de um terminal. Ele serve para scripts e para computadores sem tela e usa os mesmos arquivos salvos.

O comando faz parte do pacote do aplicativo. Nessa pasta, digite `./modelshot` no Linux e no macOS ou `.\modelshot.exe` no PowerShell em vez de `modelshot`. A partir do código-fonte, execute `cargo fetch --locked` e depois `cargo install --path crates/modelshot-cli --frozen`.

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
| `snapshot`, `recheck`, `watch` | [Comandos para criar e repetir](#capture-and-repeat-commands) |
| `prepare`, `import` | [Comandos para importar respostas](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Comandos de leitura](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandos de notas e avaliação](#grading-and-review-commands) |
| `export`, `history`, `baseline`, `trend`, `recover` | [Comandos de exportação e histórico](#export-and-history-commands) |
| `benchmark` | [Comandos de benchmarks](#benchmark-commands) |
| `marketplace` | [Comandos do marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandos de chaves e modelos](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandos de planejamento de estudos](#study-design-commands) |

`modelshot help` e `modelshot --help` listam todos os comandos em grupos, além das variáveis e dos códigos de saída abaixo. `modelshot snapshot --help` explica as opções de um deles, e `modelshot --version` mostra a versão.

Neste capítulo, uma palavra em letras maiúsculas representa um valor que você digita. Um `\` no fim de uma linha significa que o comando continua na linha seguinte. No PowerShell, deixe-o de fora e escreva o comando inteiro em uma linha.

**O aplicativo e o terminal**

O que você pode fazer na janela, pode fazer aqui. A maioria das seções deste manual tem uma linha que começa com “No terminal” e cita o comando. Snapshots, benchmarks, padrões, modelos salvos, perfis de configurações, chaves guardadas e a referência fixada são compartilhados, por isso uma mudança em um lugar aparece no outro.

**Autorização e chaves**

- Uma execução começa assim que você pressiona Enter. Nenhum comando pergunta “tem certeza?”, por isso todos eles funcionam em um script.
- Um provedor na nuvem só é usado com `--allow-remote`. Um servidor neste computador não precisa dessa opção.
- Não digite uma chave em um comando, porque os terminais guardam uma lista do que você digitou. Se você fizer isso, o comando é recusado ou não encontra nada, e ele não repete a chave. Nesse caso, crie outra no provedor. Só um nome para `--out` não é verificado. Uma chave vem de uma variável de ambiente ou das que você [salvou](#key-and-model-commands).

**Arquivos**

- Um resultado nunca substitui um arquivo. Para um nome que já está em uso, você lê **already exists. Choose a new filename to preserve the original**.
- A pasta para um resultado precisa existir. Só `demo` cria a pasta dele.
- Um nome com a extensão de outro tipo de arquivo é recusado, como `answers.csv` para um snapshot ou `quiz.modelshot` para uma folha. A extensão `.json` funciona com todos eles, exceto com uma cópia de `benchmark export` e com o PDF de `manual`. Um nome sem extensão fica como está ou recebe a habitual onde este capítulo diz isso.
- `export` e `benchmark export` também aceitam uma pasta e escolhem o nome. Qualquer outro comando que salva um snapshot, uma folha ou um benchmark diz que o local **is a folder** e mostra um nome completo.
- Sem `--out`, um novo snapshot vai para a sua pasta `snapshots`. Se não é possível gravar o arquivo quando a execução termina, por exemplo porque outro ocupou o nome dele, as respostas ficam em um arquivo ao lado que termina em `.pending`, e a mensagem cita o comando que as salva. Se esse arquivo também não existe mais, o snapshot vai para a sua pasta `snapshots`, e a mensagem diz o local.

**Resultados e códigos de saída**

Os resultados vão para a saída padrão, o texto que um script pode salvar em um arquivo com `>`. O motivo de uma falha e o andamento de uma execução real vão para a saída de erro padrão, que continua na tela.

| Código de saída | Significado |
| --- | --- |
| 0 | O comando fez o trabalho dele. Isso inclui uma execução em que faltam algumas respostas, desde que uma tenha chegado completa. |
| 1 | O comando falhou, ou uma verificação que você pediu não passou. O motivo começa com `modelshot:`. |
| 2 | O comando não foi entendido, por exemplo por causa de uma opção errada. O motivo começa com `error:` ou, se você pode ter digitado uma chave, com `modelshot:`. |
| 130 | Você parou uma execução com Ctrl e C, ou o programa que lia a saída foi fechado. |

Um código 1 nem sempre significa que nada foi salvo. Se nenhuma resposta de um modelo real chegou completa ou se um modelo juiz não deu uma avaliação utilizável, o resultado é salvo antes, e o arquivo dele é citado.

**Parar uma execução**

Ctrl e C encerram uma execução depois da solicitação em andamento e salvam as respostas que chegaram. Pressione-os uma segunda vez para sair na hora. A última linha diz então o que resta:

- **The answers so far are kept.** O comando que vem depois, `modelshot recover` com um arquivo, as salva.
- **No answer had arrived.** Você pode excluir o arquivo que ela cita. A última solicitação ainda pode ter custado dinheiro.
- **Nothing was saved.** Um modelo juiz foi consultado, e essa solicitação ainda pode ter custado dinheiro.
- **The snapshot is saved in** e um arquivo. A execução já tinha terminado.

Se você passa a saída a outro programa, como `head`, e esse programa se fecha, a execução termina como depois do primeiro Ctrl e C. No Windows, uma execução só percebe isso antes da primeira solicitação.

Para que um `watch` longo continue depois que você fecha o terminal, inicie-o com `nohup` no Linux e no macOS. No Linux, o comando `kill` com o número do processo então o encerra e salva. No macOS, ele termina na hora, e `modelshot recover` salva as respostas.

**Variáveis para as pastas**

| Variável | O que muda |
| --- | --- |
| `MODELSHOT_HOME` | A [pasta de dados](#data-folder). Precisa de um caminho completo. Sem ela, é usada a pasta habitual do seu sistema. |
| `MODELSHOT_MARKETPLACE` | O local do [marketplace](#marketplace-page), um endereço `https` ou uma pasta. Sem ela, o Modelshot usa o próprio, em `https://api.modelshot.dev/v1/`. |

O aplicativo também lê as duas variáveis. Defina-as antes de iniciá-lo. Por exemplo, este comando cria no Linux e no macOS uma segunda pasta de dados, separada da sua:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Indicar um snapshot

Todo comando que lê um snapshot aceita os mesmos nomes para ele. Você pode indicar um arquivo, os primeiros caracteres do ID, o snapshot mais novo ou a referência fixada.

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

`modelshot baseline SNAPSHOT` fixa um snapshot da sua pasta `snapshots`, como faz no aplicativo o marcador ao lado de cada snapshot. Copie antes para lá um arquivo de outro lugar. Sem um nome, o comando mostra o fixado, e `--clear` o desafixa.

### Comandos de preparação

Preparam a pasta de dados, escolhem os padrões dos novos snapshots e mostram este manual. Estes comandos não precisam de chave e não enviam nada.

`init` cria a [pasta de dados](#data-folder) e mostra onde ela está. Qualquer outro comando também a cria quando precisa dela. `paths` só mostra onde estão seus arquivos. Para um script, `modelshot paths --only snapshots` mostra um caminho e nada mais. Os outros nomes são `data`, `preferences`, `index`, `benchmarks`, `saved` e `exports`.

`config` mostra seus padrões. Com uma opção, ele os muda, também para o aplicativo:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opção de `config` | No início | O que faz |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provedor](#provider). Informe também `--model` quando ele muda. |
| `--model NAME` | `perfect` | [Identificador do modelo](#model-identifier) |
| `--saved-model NAME` | Nenhum | Um modelo que você [salvou](#saved-models), em vez das duas opções acima. O apelido dele só funciona aqui, e não depois de `--model`. |
| `--endpoint URL` | `usual` | [Endereço do servidor](#server-address) do Ollama ou de outro servidor neste computador. `usual` volta ao habitual. |
| `--preset NAME` | `quick` | [Tamanho do benchmark](#benchmark-size): `quick`, `standard` ou `thorough` |
| `--repeats N` | 1 | [Tentativas por pergunta](#attempts-per-task), de 1 a 10 |
| `--max-output-tokens N` | 512 | [Limite de tokens de saída](#output-token-cap), de 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Se novos snapshots têm estas [perguntas extras](#extra-tasks). Escreva `true` ou `false` depois da opção. |
| `--reset` | Desativada | Põe o arquivo antigo de lado e restaura os padrões offline. Use-a sozinha. |

`mock` é o nome da [simulação](#simulated-responses).

| Opção de `demo` | Padrão | O que faz |
| --- | --- | --- |
| `--out FOLDER` | Nova pasta dentro de `modelshot-runs` | A pasta para o par, que ainda não pode existir. O par não é acrescentado aos seus snapshots salvos. O local habitual fica dentro da pasta em que o seu terminal está. |
| `--seed N` | 42 | Quais perguntas usar |
| `--legacy` | Desativada | Cria o exemplo de três perguntas da primeira versão |

`manual` sozinho lista as seções deste manual. `modelshot manual seed` mostra uma seção, e outras palavras são pesquisadas.

| Opção de `manual` | O que faz |
| --- | --- |
| `--search` | Lista as seções com estas palavras, mesmo que uma as tenha como nome |
| `--all` | Mostra o manual inteiro |
| `--out FILE` | Salva o manual inteiro como um arquivo PDF. O nome precisa terminar em `.pdf`. |

### Comandos para criar e repetir

O comando snapshot faz as perguntas de um benchmark e salva as respostas. O comando recheck repete uma vez um snapshot salvo, e o comando watch o repete em um intervalo definido.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Estas são simulações. Antes de uma execução real, acrescente `--dry-run`. Essa opção mostra a quem a execução perguntaria, as configurações, o maior número de solicitações e se há uma chave. Ela não envia nada. Com o nome do seu modelo:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Com um provedor na nuvem, `--allow-remote` em vez de `--dry-run` envia as perguntas e pode custar dinheiro.

**Perguntas de um snapshot**

Seus padrões são os valores que `modelshot config` mostra. Uma pergunta repetida volta igual em cada rechecagem, e uma nova é substituída por outra do mesmo tipo.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--preset NAME` | O seu | [Tamanho](#benchmark-size): `quick`, `standard` ou `thorough` |
| `--seed N` | Do relógio | [Seed](#seed), um número inteiro que escolhe as perguntas |
| `--repeats N` | O seu | [Tentativas](#attempts-per-task) para cada pergunta, de 1 a 10 |
| `--difficulty N` | Mista | [Nível](#difficulty) 1, 2 ou 3 para todas as perguntas |
| `--code` | O seu | Acrescenta dois [programas em Rust](#extra-tasks) para escrever, um nas repetidas e um nas novas. `--no-code` os deixa de fora quando seus padrões os acrescentam. |
| `--writing` | O seu | Acrescenta dois [textos escritos](#extra-tasks), aos quais uma pessoa ou um modelo juiz precisa dar nota. O contrário é `--no-writing`. |
| `--repository` | O seu | Acrescenta duas [perguntas sobre um repositório](#extra-tasks). O contrário é `--no-repository`. |
| `--pack NAME` | Nenhum | Usa um [benchmark](#benchmark-commands) da sua biblioteca, um arquivo ou `example` em vez das perguntas incluídas no aplicativo. Das opções acima, só `--seed` e `--repeats` combinam com esta. `--benchmark` é a mesma opção. |

**Modelo, para os três comandos**

`recheck` e `watch` usam os valores do snapshot que você indica em vez dos seus padrões. Se você mudar o provedor, informe também `--model`. As configurações e os limites passam para o novo provedor. O prompt do sistema, o valor de `--stop-at` e uma configuração que o novo provedor não conhece não vão junto, e o programa os cita.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--provider NAME` | O seu | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` ou `gemini` |
| `--model NAME` | O seu | [Identificador do modelo](#model-identifier). Uma simulação é `mock:perfect`, `mock:regressed` ou `mock:flaky`. |
| `--saved-model NAME` | Nenhum | Um modelo que você [salvou](#saved-models), em vez das duas opções acima. O apelido dele só funciona aqui, e não depois de `--model`. |
| `--endpoint URL` | O seu | [Endereço do servidor](#server-address) para `ollama` e `compatible`. Uma rechecagem pede que você repita um endereço que não é nem o habitual nem o seu padrão. |
| `--saved-profile NAME` | Nenhum | Usa as configurações de um [perfil](#settings-profiles). Uma opção que você digita tem prioridade sobre ele. |
| `--default-settings` | Desativada | Usa as configurações habituais em vez das do snapshot ou dos seus padrões. O prompt do sistema e o valor de `--stop-at` continuam. |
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
| `--allow-remote` | Desativada | Permite um provedor na nuvem |
| `--key-from WHERE` | `auto` | [Qual chave usar](#key-and-model-commands): `auto`, `env`, `saved`, `ask` ou `stdin`. Só para um provedor na nuvem. |

Uma simulação não aceita nenhuma das opções de `--endpoint` a `--stop-at`, exceto `--default-settings`.

**Só para recheck e watch**

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--keep-system-prompt` | Desativada | Envia o prompt do sistema do snapshot também a outro provedor |
| `--unset NAME` | Nenhum | Dispensa uma configuração do snapshot: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` ou `stop-at`. Repita a opção para várias. Ela também tem prioridade sobre um perfil e não pode ficar ao lado da opção que define a mesma coisa. |
| `--fresh-seed N` | Do relógio | Seed das perguntas novas, para `recheck`. Se ela repete perguntas anteriores, outra é usada e mostrada. |
| `--every TIME` | Obrigatório | [Intervalo](#interval) de `watch`, um número inteiro com `s`, `m`, `h`, `d` ou `w`, como `30m`. De `1s` a `365d`. |
| `--runs N` | Sem limite | [Número de execuções](#number-of-runs) de `watch`. Obrigatório para um provedor na nuvem. |
| `--start-now` | Desativada | Começa a primeira execução de `watch` na hora, e não depois do primeiro intervalo |

**Executar e salvar**

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--dry-run` | Desativada | Mostra o plano e termina |
| `--show-questions` | Desativada | Com `--dry-run`, mostra o prompt do sistema e cada pergunta como o modelo os receberia. Com `watch`, são as perguntas repetidas, porque as novas só são escolhidas quando cada execução começa. |
| `--execute-code` | Desativada | [Executa os programas em Rust enviados](#code-execution) em um contêiner fechado |
| `--out FILE` | Pasta `snapshots` | Onde salvar. Não vale para `watch`, que sempre usa essa pasta. |

`recheck` também mostra uma comparação depois de salvar, a não ser que só um dos dois seja uma simulação. `watch` mostra uma linha de comparação depois de cada execução.

`watch` funciona enquanto o terminal dele está aberto. Ele pula uma execução que começaria enquanto a anterior ainda está ocupada. Ele termina depois da última execução, quando o valor de `--stop-at` é atingido ou quando uma execução falha ou termina antes da hora.

### Comandos para importar respostas

Use estes comandos quando você só pode acessar um modelo pela página ou pelo programa dele. Um comando grava uma folha de perguntas, e o outro lê as respostas que você coloca nela.

1. Grave a folha. Um segundo arquivo, `sheet.json.private.json`, contém as respostas esperadas. Mantenha os dois juntos e não mostre o segundo ao modelo.
2. Faça cada pergunta de `prompt` em uma nova conversa e coloque a resposta no campo `answer` dela, entre aspas. Dentro dele, escreva uma quebra de linha como `\n`, aspas como `\"` e uma barra invertida como `\\`. Deixe `null` onde você não tem uma resposta.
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

Com `--baseline`, a opção `--seed` escolhe só as perguntas novas. As outras opções de perguntas são recusadas.

| Opção de `import` | Padrão | O que faz |
| --- | --- | --- |
| `--model NAME` | Obrigatório | O nome a registrar para o modelo. `--saved-model NAME` o toma de um modelo salvo. |
| `--subject NAME` | `unknown` | De onde vieram as respostas: `consumer` para um aplicativo de chat, `local` para um modelo no seu computador, `agent` para um programa que trabalha em várias etapas, `api` para uma conexão direta ou `unknown`. É uma nota e não muda as notas das respostas. |
| `--execute-code` | Desativada | [Executa os programas em Rust enviados](#code-execution) |
| `--out FILE` | Pasta `snapshots` | Onde salvar o snapshot |

Uma entrada da folha tem esta aparência, encurtada. Mude só a última linha:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Uma resposta pode ter no máximo 32 KiB. Uma resposta deixada como `null` recebe o status **Ausente** e não conta como errada. Não mude a ordem das entradas. Uma folha criada com `--baseline` é importada como uma rechecagem, por isso você pode compará-la com esse snapshot, a não ser que ele seja uma simulação. O aplicativo faz o mesmo trabalho em [Importação de respostas](#manual-import).

Nenhum dos dois comandos envia nada. O que você digita na página de um modelo vai para o provedor dele.

### Comandos de leitura

Estes comandos mostram o que um snapshot contém, verificam se o arquivo dele está intacto e comparam dois snapshots. Eles não enviam nada e não mudam nada.

- `inspect` mostra as configurações, as pontuações e cada pergunta com a resposta e a nota.
- `compare` diz o que mudou entre dois snapshots e quanta certeza há nisso. O mais antigo vem primeiro. Mostra as respostas que mudaram, e `--details` mostra o resto.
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
| `--task ID` | Mostra uma pergunta pelo ID dela na lista, como `replay-001`, ou pelo ID ou número dela no seu próprio benchmark. Um ID vem antes de um número. `--attempt N` mostra uma tentativa dela. `--question` é a mesma opção. |
| `--only KIND` | Mostra um tipo de resposta: `below` para abaixo da nota máxima, `ungraded` para sem nota, `waiting` para as que aguardam uma pessoa, `all` ou, em uma comparação, `changed` |
| `--failures` | Deixa de fora as respostas com nota máxima. Em uma comparação, mostra as respostas repetidas abaixo da nota máxima e as que perderam a nota. |
| `--search WORDS` | Mostra as perguntas com estas palavras no ID, na categoria, na habilidade ou no título. A categoria e a habilidade também funcionam juntas, como `programming/rust-iterators`. |
| `--text` | Mostra a pergunta, a resposta esperada e a resposta como foram escritas, com as quebras de linha |
| `--field PART` | Com `--task`, mostra um texto e nada mais, para um arquivo ou outro programa: `question`, `expected`, `answer` ou, em uma comparação, `before` |
| `--skills` | Mostra a pontuação de cada habilidade em vez das respostas |
| `--method NAME` | Só conta notas `deterministic`, `ai` ou `human` |

`deterministic` significa as regras automáticas, `ai`, um modelo juiz, e `human`, uma pessoa. Veja [Como as respostas recebem nota](#how-answers-are-graded). Uma resposta que não tem uma nota assim conta então como sem nota.

Se as perguntas do seu próprio benchmark mudam, cada uma tem uma variante nas repetidas e uma nas novas. O número dela indica então as duas, por isso o programa pede que você escolha uma, como `replay-001` ou `fresh-001`.

| Opção de `compare` | Padrão | O que faz |
| --- | --- | --- |
| `--details` | Desativada | Mostra tudo: as pontuações e os [testes](#changes-by-task-group) de cada categoria, como foi cada execução, as configurações diferentes e as respostas que continuaram iguais |
| `--diff` | Desativada | Mostra linha por linha em que as duas respostas a uma pergunta são diferentes |
| `--fresh` | Desativada | Mostra também as respostas novas do snapshot mais novo. Elas não têm uma resposta anterior. |
| `--threshold N` | 0.05 | A menor mudança que importaria para você, de 0 a 1. O valor 0.05 são 5 pontos percentuais. |
| `--fail-on-regression` | Desativada | Termina com o código de saída 1 se alguma pergunta repetida teve pontuação menor ou se nenhuma pode ser comparada |

`--fail-on-regression` serve para scripts. Reage a uma só resposta perdida, o que o puro acaso já pode causar. Isso não prova que o modelo mudou. Veja [Quanta certeza há em uma comparação](#how-sure-a-comparison-is). Sem essa opção, um resultado ruim ainda termina com 0.

`find` mostra as respostas que contêm todas as palavras, em maiúsculas ou minúsculas e com ou sem acentos. Também procura na pergunta e no nome dela, e uma parte de uma palavra mais longa basta. Com `--baseline SNAPSHOT`, procura também nas respostas de um snapshot anterior, e `--limit N` muda quantas são mostradas, que são 50.

`verify` aceita um ou mais snapshots. Para cada um, mostra uma linha com **Verified** ou diz o que está errado. Ele não pode dizer quem escreveu o arquivo.

`inspect` e `compare` também leem os exemplos da primeira versão, os arquivos de `modelshot demo --legacy`. Com eles, deixe de fora todas as opções, exceto `--failures` e `--fail-on-regression` de `compare`.

Se você ler **incompatible runs**, veja [Não é possível comparar dois snapshots](#two-snapshots-cannot-be-compared).

### Comandos de notas e avaliação

Estes comandos acrescentam ou repetem uma nota sem mudar o snapshot que você indica. O resultado é um arquivo novo, por isso a nota anterior sempre pode ser lida de novo.

- `regrade` aplica de novo as regras automáticas às respostas salvas. Salva um arquivo novo se uma nota mudou ou sempre com `--out`. Veja [Recalcular notas offline](#regrade-offline).
- `review` acrescenta uma nota dada por uma pessoa. Veja [Avaliar uma resposta](#review-an-answer).
- `judge` envia um texto escrito a um segundo modelo para receber uma nota. Veja [Modelo juiz](#ai-judge).

`review` funciona em três etapas. Lista as respostas que aguardam uma pessoa, mostra uma delas com os critérios e salva suas decisões:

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

Uma decisão é `pass` ou `fail`, dois-pontos e o motivo, que pode ter até 2048 bytes, cerca de 2.000 letras. Um texto escrito precisa de uma para cada critério, na mesma ordem. Qualquer outra resposta precisa de uma só decisão, que tem prioridade sobre a nota automática. A resposta precisa estar completa.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--task ID` | Obrigatório para `judge` | A pergunta a ler ou avaliar, para `review` e `judge`. Aceita os mesmos nomes que `inspect`. |
| `--attempt N` | 1 | Qual tentativa, para `review` e `judge` |
| `--reviewer NAME` | Obrigatório para uma nota | Quem dá a nota, para `review`. O nome é salvo no snapshot. |
| `--mark MARK` | Nenhuma | Uma decisão, para `review`. Repita a opção para cada critério. |
| `--verdict FILE` | Nenhum | As decisões em um arquivo, até 64 KiB, ou `-` para a entrada padrão |
| `--offline` | Sempre ativada | Para `regrade`. Não tem efeito, porque `regrade` nunca envia nada. |
| `--out FILE` | Pasta `snapshots` | Onde salvar o novo snapshot |

Um arquivo para `--verdict` tem esta aparência:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` só aceita um texto escrito completo. Também aceita as [opções de modelo](#capture-and-repeat-commands), de `--provider` a `--key-from`. Indique o modelo juiz com `--provider` e `--model` ou com `--saved-model`. Uma simulação não pode ser um modelo juiz. Um provedor na nuvem precisa de `--allow-remote` e da chave dele. Com `--dry-run`, o comando mostra o que seria enviado e o que ainda falta, e não envia nada.

> Um modelo juiz recebe a pergunta, as regras da nota, a resposta esperada e a resposta. Cada solicitação a um provedor na nuvem pode custar dinheiro.

Se a resposta do modelo juiz não é uma avaliação utilizável, o novo snapshot guarda essa resposta e a nota anterior, e o comando termina com o código de saída 1.

### Comandos de exportação e histórico

Gravam um relatório que outras pessoas podem ler sem o Modelshot, listam os snapshots que você salvou e salvam as respostas de uma execução interrompida.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
```

| Opção de `export` | Padrão | O que faz |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Nenhum | Acrescenta uma comparação com este snapshot anterior |
| `--format NAME` | Do nome do arquivo, ou `html` | `html` para ler em um navegador, `json` para outros programas |
| `--redact` | Desativada | Deixa de fora perguntas, respostas, nomes e configurações |
| `--with-history` | Desativada | Acrescenta as pontuações de snapshots anteriores comparáveis da sua lista. Não pode ser usada com `--redact` nem com `--method`. |
| `--method NAME` | A nota válida mais nova | Usa só notas `deterministic`, `ai` ou `human`. Com `ai` e `human`, o relatório deixa de fora as respostas que não têm uma nota assim. |
| `--out FILE` | Veja abaixo | O novo relatório ou uma pasta para ele. Um nome sem `.html` nem `.json` recebe a extensão. |

Sem `--out`, o relatório de um snapshot que você indicou pelo arquivo fica ao lado dele. Qualquer outro vai para a pasta `exports` da sua pasta de dados.

> Um relatório completo contém todas as perguntas e respostas. Leia [Informações privadas](#private-information) antes de compartilhar um.

`--with-history` precisa de pelo menos duas execuções completas do mesmo modelo com as mesmas perguntas na sua pasta `snapshots`, contando esta. Senão, o relatório é salvo sem o gráfico do histórico, e uma mensagem diz isso.

| Opção de `history` | Padrão | O que faz |
| --- | --- | --- |
| `--search WORDS` | Todos | Lista os snapshots cujo modelo, provedor, benchmark, tipo e data contêm todas estas palavras |
| `--model NAME` | Todos os modelos | Lista um só modelo. Escreva o nome exato. |
| `--since TIME` | Todos | Lista o que foi salvo desde então: uma idade como `7d` ou uma data como `2026-12-01` |
| `--last N` | Todos | Lista só os mais novos, nesta quantidade |
| `--json` | Desativada | Mostra a lista para outros programas, com o ID e o caminho completos de cada snapshot |
| `--threshold N` | 0.05 | Quanto a pontuação das repetidas precisa variar para ser considerada uma mudança, de 0 a 1 |
| `--rebuild` | Desativada | [Reconstrói o índice](#rebuild-index) antes |

A lista mostra os snapshots da sua pasta `snapshots`, do mais antigo ao mais novo. Cada um tem uma linha com o começo do ID, a hora, as pontuações e o modelo. `inspect` e `--json` mostram o caminho de um arquivo. Um snapshot que você salvou em outro lugar com `--out` não aparece ali. Arquivos que não podem ser lidos, cópias e execuções interrompidas têm linhas próprias.

`trend` segue as execuções do mesmo modelo, com as mesmas configurações e perguntas, e mostra como a pontuação variou de uma para a seguinte. Sem um nome, toma a execução completa mais nova. Tem as opções `--threshold` e `--json`. Não explica por que uma pontuação variou. A partir de três execuções, três números em pontos percentuais ficam abaixo da lista:

- **change per run** é quanto a pontuação varia em média de uma execução para a seguinte, se todas são vistas como uma linha reta.
- **largest step** é a maior variação entre duas execuções seguidas.
- **largest fall from an earlier high** é o máximo que uma pontuação ficou abaixo da melhor antes dela.

As últimas palavras comparam esses números com `--threshold`, nesta ordem. **abrupt change** significa que o maior passo o atinge. **gradual change** significa que nenhum passo sozinho o atinge, mas que a variação por execução, somada da primeira à última, sim. **fall from an earlier high** significa que só a maior queda o atinge. Senão, você lê **below threshold**.

`recover` salva as respostas de uma execução interrompida. Se o programa ou o computador é interrompido durante uma execução com um modelo real, um arquivo que termina em `.pending` fica na pasta `snapshots` ou ao lado do arquivo que você indicou com `--out`. `modelshot recover` lista os da sua pasta. Com o nome de um arquivo, ou com o nome que você deu a `--out`, cria um snapshot com ele:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Nada é enviado de novo. O novo snapshot é parcial. A primeira pergunta sem resposta tem o status **Interrompida**, e as restantes, **Cancelada**. Um arquivo `.pending` da sua pasta `snapshots` vai para a pasta `recovered`. Com `--keep` ou `--out`, ele fica onde está, e `modelshot recover` continua a listá-lo. Um que está ao lado de um arquivo de `--out` fica ali. Exclua-o depois de salvar as respostas dele, porque nenhuma execução pode usar esse nome antes disso. `--out FILE` escolhe onde salvar o snapshot. A solicitação que estava aberta no fim ainda pode ser cobrada. Um arquivo danificado aparece na lista com o motivo e sem um comando. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

### Comandos de benchmarks

Escreva suas próprias perguntas com qualquer editor de texto, teste respostas nelas e adicione, leia ou compartilhe os benchmarks da sua biblioteca. Estes comandos não enviam nada.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` grava uma folha, um arquivo `.json` com as suas perguntas. Abra-a em qualquer editor de texto, mude-a e salve-a. `check` cita tudo o que falta. `try` diz se uma resposta contaria como certa e por quê. `save` transforma a folha em um benchmark pronto na sua biblioteca.

| Comando | O que faz |
| --- | --- |
| `list` | Mostra os tamanhos incluídos no aplicativo, o exemplo público e a [sua biblioteca](#your-library) |
| `show NAME` | Descreve um benchmark. `--questions` mostra todas as perguntas dele. |
| `new` | Começa um benchmark, vazio, a partir do exemplo ou de uma planilha |
| `edit NAME` | Cria uma nova versão de um benchmark. A anterior continua. |
| `check FILE` | Lista tudo o que falta ou está errado em uma folha, um benchmark ou uma tabela |
| `try FILE` | Testa uma resposta em uma pergunta |
| `save SHEET` | Salva uma folha na sua biblioteca |
| `add FILE` | [Adiciona um benchmark pronto](#import-a-benchmark) que alguém enviou a você |
| `export NAME --out FILE` | [Grava uma cópia para compartilhar](#export-a-benchmark) |

`NAME` é o nome na sua biblioteca, um nome com a versão, como `Quiz@2`, a palavra `example` ou um arquivo. Sem uma versão, vale a mais nova. Se dois benchmarks diferentes têm o mesmo nome e a mesma versão, o nome não indica nenhum dos dois. Informe então o caminho do arquivo, que `list` mostra.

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

`new` pode ler as perguntas de uma tabela que uma planilha salvou como CSV ou TSV. A primeira coluna é a pergunta, a segunda, a resposta, e uma terceira pode dizer por quê:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opção de `new` e `edit` | O que faz |
| --- | --- |
| `--out SHEET` | Grava uma folha para mudar. Sem ela, o benchmark vai direto para a sua biblioteca, o que exige perguntas. |
| `--from FILE` | Toma as perguntas de uma tabela. `-` as lê da entrada padrão. |
| `--name TEXT` | O nome do benchmark |
| `--rotating` | Dá a cada pergunta [várias variantes](#several-versions-of-a-question) |
| `--no-finish` | Não acrescenta a linha que pede ao modelo para terminar com “The answer is: X”. Em `edit`, acompanha `--from` e vale para essas perguntas. Para as outras, mude `ask_to_finish` na folha. |
| `--example` | Para `new`. Começa com três perguntas prontas. |
| `--rule RULE` | Para `new`. [Como as respostas são verificadas](#how-to-check-the-reply): `short`, `exact`, `json` ou `written` |
| `--dry-run` | Para `new`. Mostra o que seria criado e não grava nada. |
| `--only LIST` | Para `edit`. Mantém algumas perguntas, como `1-10,15`. Os IDs também funcionam. |
| `--fixed` | Para `edit`. Mantém só a primeira variante de cada pergunta. |

Em `new` e `save`, `--next-version` usa a próxima versão livre quando sua biblioteca já tem esta. Se nada mudou desde a versão mais nova, nada é salvo. Em `add`, `--keep-both` adiciona um benchmark embora outro tenha o mesmo nome e a mesma versão. A partir daí, só o caminho do arquivo diz qual dos dois você quer, e o comando cita os dois caminhos. Se você adiciona uma versão maior, o nome sozinho leva a ela, e o comando cita como chegar à anterior.

Um benchmark que se chama `quick`, `standard` ou `thorough`, como um tamanho incluído no aplicativo, também precisa da versão, como `quick@1`.

`try` precisa de `--question N` e da resposta: `--answer TEXT` ou, para uma longa, `--answer-file FILE`. Uma pergunta com várias variantes também aceita `--version-of-question N`.

Uma folha se explica nas primeiras linhas. Ela tem os campos `name`, `version`, `author`, `source` e `license` para o benchmark inteiro e uma lista de perguntas. Cada pergunta precisa de `question` e `answer`. Os campos `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` podem ficar de fora.

### Comandos do marketplace

Encontre e baixe benchmarks que as pessoas compartilham ou crie uma lista compartilhada própria. Três comandos leem uma lista, e três só trabalham com arquivos no seu computador.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` mostra os benchmarks oferecidos, cada um com o nome curto, a versão, o título, o resumo, o número de perguntas, o idioma, os termos e o autor.
- `show NAME` descreve um benchmark, com o autor, as versões e a primeira pergunta. Cita um autor anterior ou termos anteriores quando o arquivo os contém.
- `get NAME` baixa um benchmark, verifica-o e o adiciona à [sua biblioteca](#your-library), onde o aplicativo também o encontra. Fazer isso duas vezes não muda nada.

`NAME` pode ter uma versão, como `read-sql@1`. Sem ela, você recebe a mais nova.

> Estes três leem a lista de `api.modelshot.dev` todas as vezes, a não ser que você acrescente `--offline` a `list` ou `show`. O servidor vê seu endereço de rede, como qualquer site. Eles não enviam nenhuma chave, nenhum snapshot e nenhum benchmark e não custam nada.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--search WORDS` | Todos | Para `list`. Mantém os benchmarks cuja descrição contém todas as palavras. |
| `--language NAME` | Todos | Para `list`. Mantém um só idioma, pelo código ou pelo nome em inglês, como `es` ou `Spanish`. |
| `--topic NAME` | Todos | Para `list`. Mantém um só assunto. Repita a opção para vários de uma vez. |
| `--topics` | Desativada | Para `list`. Mostra os idiomas e os assuntos com o número de benchmarks. |
| `--sort ORDER` | `newest` | Para `list`. Começa pelos mais novos com `newest` ou, em um marketplace com contas, segue `downloads` ou `rating`. |
| `--json` | Desativada | Para `list`. Mostra a lista para outros programas. |
| `--version V` | A mais nova | Para `show` e `get`. Escolhe uma versão anterior, como `NAME@V`. |
| `--questions` | Desativada | Para `show`. Baixa o benchmark, mostra os créditos do arquivo e cada pergunta com a resposta esperada e não salva nada. |
| `--offline` | Desativada | Para `list` e `show`. Lê a cópia da última lista e não entra em contato com ninguém. |
| `--out FILE` | Sua biblioteca | Para `get`. Grava um arquivo novo em vez de adicionar o benchmark à biblioteca. |
| `--keep-both` | Desativada | Para `get`. Adiciona o benchmark embora sua biblioteca tenha outro com este nome e esta versão. Só o caminho do arquivo diz então qual deles você quer. |
| `--from PLACE` | O marketplace do Modelshot | Para os três. Lê outro marketplace, um endereço `https` ou uma pasta. Tem prioridade sobre a variável `MODELSHOT_MARKETPLACE`. |

Teste um benchmark com uma simulação antes de perguntar a um modelo real:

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

`prepare` toma um benchmark, acrescenta a descrição e grava um arquivo novo. O benchmark continua como está.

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
| `--terms NAME` | Do benchmark, ou `CC-BY-4.0` | Os [termos de reutilização](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` ou `Apache-2.0`. Se o benchmark tem outros, eles ficam no arquivo e na lista, exceto `Private` e `Check original terms`. |
| `--out FILE` | Obrigatório sem `--dry-run` | Nome do novo arquivo |
| `--dry-run` | Desativada | Verifica tudo e não grava nada |

`prepare` recusa um texto que parece uma chave de API. Uma linha que começa com **Check before you share it** aponta um endereço de e-mail ou uma pasta de um computador pessoal, com o número da pergunta. Ela também aponta um autor e termos que o benchmark já tinha. Os termos anteriores continuam valendo, por isso só compartilhe se eles permitirem. Mesmo assim, o arquivo é salvo. Se algo está errado, corrija o benchmark e prepare-o de novo com outro nome.

`accept FILE` verifica de novo o arquivo preparado, copia-o para a pasta e atualiza a lista. `index` grava a lista de novo a partir dos arquivos, por exemplo depois que você excluiu um deles.

| Opção | Padrão | O que faz |
| --- | --- | --- |
| `--catalog FOLDER` | Obrigatório | A pasta do marketplace, para `accept` e `index`. Ela precisa existir. |
| `--check` | Desativada | Para `index`. Não muda nada e termina com o código de saída 1 se um arquivo ou a lista não está em ordem. |

Os dois comandos seguem estas regras:

- Uma versão publicada nunca muda. Dê a um benchmark corrigido uma nova versão no [editor](#version-and-credits).
- Um nome curto pertence ao primeiro autor dele.
- Dois benchmarks com nomes curtos diferentes não podem ter o mesmo título, nem as mesmas perguntas e respostas na mesma ordem.

> Um arquivo publicado contém todas as perguntas e respostas esperadas. Removê-lo da pasta não alcança as cópias que as pessoas já têm.

### Comandos da conta do marketplace

Estes comandos fazem no terminal o que as páginas do marketplace fazem com uma conta. Eles usam a mesma sessão que o aplicativo, por isso basta entrar uma vez.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

O último comando ainda não publica nada. Ele diz onde ler os termos e que data eles têm. Repita-o com essa data, como em `--accept-terms 2026-12-22`, para aceitá-los e confirmar que você pode compartilhar o arquivo.

| Comando | O que faz |
| --- | --- |
| `login` | Mostra um código para [entrar](#sign-in-to-a-marketplace) e espera |
| `logout` | Sai da conta aqui ou, com `--everywhere`, em todos os seus computadores |
| `account` | Mostra os benchmarks, as classificações e as denúncias da [sua conta](#marketplace-account) |
| `publish FILE` | [Publica](#publish-a-benchmark) um arquivo que `prepare` gravou |
| `withdraw NAME VERSION` | Retira uma versão, com `--yes` |
| `ratings NAME` | Mostra as classificações de um benchmark |
| `rate NAME` | [Classifica](#rate-a-shared-benchmark) o benchmark com `--stars N` e um comentário em `--text`. Sem `--text`, um comentário anterior continua, e `--text ""` o exclui. |
| `unrate NAME` | Exclui sua classificação. Só o texto é excluído se um moderador a ocultou. |
| `report NAME` | [Denuncia](#report-a-shared-benchmark) um problema com `--reason` e `--detail` |
| `unreport NUMBER` | Exclui sua denúncia. `account` mostra o número dela. |
| `delete-account` | Exclui a conta e o que ela publicou, com `--yes` |
| `moderate` | O trabalho dos [moderadores](#moderation-page) |

| Opção | O que faz |
| --- | --- |
| `--accept-terms DATE` | Aceita em `publish` os termos desta data |
| `--accept-remarks` | Publica com os endereços de e-mail ou os caminhos pessoais que foram encontrados. Uma chave sempre impede isso. |
| `--version VERSION` | Denuncia ou oculta esta versão. Sem ela, uma denúncia trata da mais nova. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` ou `other` |
| `--detail TEXT` | O que os moderadores devem saber, com pelo menos 10 caracteres |
| `--nameless` | Deixa seu nome no GitHub fora da denúncia |
| `--yes` | Confirma `withdraw`, `delete-account` e `moderate close-account`. Sem ela, eles só dizem o que aconteceria. |
| `--from ADDRESS` | Usa outro marketplace, pelo endereço `https` dele. Os comandos que uma mensagem sugere também a contêm então. |

Os moderadores usam primeiro `moderate list`. `moderate read NAME VERSION` mostra os créditos do arquivo e todas as perguntas e, no fim, o comando que aprova exatamente esse arquivo, com o `--sha256` dele. `moderate hide NAME` precisa de `--version` ou `--every-version` e do motivo em `--note`. Também encerra as denúncias abertas sobre o que oculta. `moderate ratings NAME` mostra o número de cada conta, que `moderate hide-rating NAME` recebe em `--account`. O Modelshot não pode desfazer uma ocultação, e nenhum dos dois comandos pergunta de novo. `moderate close-reports NAME VERSION` encerra as denúncias até o número em `--report`. `moderate close-account NUMBER` precisa de `--yes`.

> Se você ler **The answer did not arrive, so this may have been done.**, a conexão caiu depois que sua solicitação saiu. Consulte `account` antes de repeti-la. Depois de `delete-account`, não entre na conta para consultar, porque isso criaria uma conta nova.

### Comandos de chaves e modelos

Guarde a chave de um provedor na nuvem, veja quais modelos um provedor oferece e dê um nome aos modelos e às configurações que você usa com frequência.

**Qual chave uma execução usa**

Sem uma opção, uma execução usa a chave da variável de ambiente do provedor, um valor com nome que o terminal passa aos programas que inicia. Se não há nenhuma, usa a chave que você salvou aqui ou no aplicativo. As variáveis são `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` e `OPENROUTER_API_KEY`.

> Uma chave salva não dá nenhuma autorização. Uma execução com um provedor na nuvem precisa de `--allow-remote` todas as vezes.

| Valor de `--key-from` | De onde vem a chave |
| --- | --- |
| `auto` | Da variável ou, se ela não existe, da chave salva |
| `env` | Só da variável |
| `saved` | Só da chave salva |
| `ask` | Você a digita. Ela não aparece na tela nem é salva. |
| `stdin` | De uma linha da entrada padrão |

**Salvar uma chave**

`key` guarda uma chave no cofre de senhas do seu sistema, o mesmo lugar que o aplicativo [usa](#remember-a-key). Isso funciona no Windows e no Linux com o GNOME Keyring. No macOS, nada é salvo, por isso use a variável ou `--key-from ask`.

| Comando | O que faz |
| --- | --- |
| `key list` | Diz qual chave uma execução usaria para cada provedor. Não abre nada e não entra em contato com ninguém. |
| `key save PROVIDER` | Pede a chave, não a mostra e a salva. `--stdin` a lê da entrada padrão, e `--from-env` usa a da variável. |
| `key check PROVIDER` | Pergunta ao provedor se ele aceita a chave. Nenhuma pergunta de um benchmark é enviada. |
| `key unlock` | Abre o cofre de senhas, se o seu sistema o tinha bloqueado |
| `key forget PROVIDER` | Exclui a chave salva. O cofre tem uma para cada provedor, e assim a exclusão vale também para as suas outras pastas de dados. A própria chave ainda funciona até você excluí-la no provedor. |

**Modelos de um provedor**

```sh
modelshot models --provider ollama
```

`models` mostra a [lista](#models-of-a-provider) que o provedor fornece. `--search WORDS` mantém alguns deles, `--model ID` diz se um está na lista, e `--json` a mostra para outros programas. `key check` e `models` só entram em contato com um provedor na nuvem com `--allow-remote`. Eles enviam a chave e nenhuma pergunta.

**Modelos salvos**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` tem `list`, `add`, `edit` e `delete`. Eles também mudam os [modelos salvos](#saved-models) do aplicativo.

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

`saved profile` tem `list`, `show`, `add`, `edit`, `copy` e `delete`. `add` e `edit` aceitam as opções de configuração de um [snapshot](#capture-and-repeat-commands), de `--system` a `--max-requests`. `edit` também aceita `--name` para um novo nome e `--unset` para uma configuração que volta ao padrão. `add` pode partir de um snapshot com `--from SNAPSHOT`, e `--with-system-prompt` também leva o prompt do sistema dele. `show` com `--provider` e `--model`, ou com `--saved-model`, diz o que uma execução pediria a esse modelo.

Se você ler que não é possível ler `saved.json`, `modelshot saved reset` põe o arquivo de lado e começa uma lista vazia.

### Comandos de planejamento de estudos

Estes comandos ajudam você a planejar um estudo cuidadoso. Eles verificam se os níveis de dificuldade se comportam como planejado, estimam de quantas perguntas você precisa e testam a proteção para programas enviados.

`calibrate` ajuda você a ver se o nível 3 é mesmo mais difícil que o nível 1. Ele agrupa as pontuações das perguntas novas por habilidade e nível. Informe vários snapshots do mesmo modelo com as mesmas configurações e o mesmo número de tentativas. Uma pergunta que aparece duas vezes conta uma vez.

```sh
modelshot calibrate latest
```

| Opção de `calibrate` | Padrão | O que faz |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Quais notas usar: `deterministic`, `ai` ou `human` |
| `--json` | Desativada | Mostra a pontuação de cada pergunta para outros programas, sem o texto dela |

Um intervalo de 95% só aparece em um grupo com pelo menos 12 perguntas com nota cujas pontuações não são todas iguais. Senão, você lê **95% interval unavailable**. Poucos snapshots dizem pouco sobre os níveis em geral. Um benchmark com perguntas fixas não tem perguntas novas, por isso não há nada para agrupar.

`power` ajuda você a decidir de quantas perguntas precisa. Ele estima com que frequência uma comparação notaria uma mudança real. Você informa o que espera:

| Opção de `power` | Padrão | O que faz |
| --- | --- | --- |
| `--pairs N` | Obrigatório | Número de perguntas repetidas, de 1 a 256 |
| `--discordance N` | Obrigatório | Parte das perguntas que muda em qualquer direção, acima de 0 e até 1 |
| `--effect N` | Obrigatório | Parte perdida menos parte ganha, ou o contrário. Não pode ser maior que a discordância. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Aqui, 30% de 50 respostas mudam, e uma direção tem 15 pontos percentuais a mais. O resultado é 40,67%. Um estudo desse tamanho deixaria passar uma mudança assim com mais frequência do que a encontraria. Um efeito negativo dá o mesmo resultado que um positivo. A estimativa supõe uma tentativa por pergunta, certa ou errada, e perguntas independentes.

`sandbox` não tem opções. Verifica se este computador pode executar em um contêiner isolado programas em Rust escritos por um modelo, o que exige o Docker no Linux. Mostra o nome da imagem necessária, que é o sistema preparado dentro do contêiner. O Modelshot nunca a baixa sozinho. Se falta algo, o comando diz o quê e termina com o código de saída 1. Execuções sem `--execute-code` não precisam disso. Veja [Execução de código](#code-execution).

## Quando algo dá errado

### O aplicativo não inicia

O que fazer se nenhuma janela aparece ou se o aplicativo se fecha na hora. Seus snapshots salvos não são afetados.

Inicie o aplicativo em um terminal e leia a última linha. Ela diz o que falta.

```sh
modelshot-desktop
```

Se o aplicativo veio como um pacote, abra o terminal na pasta dele. No Linux, digite `./modelshot-desktop` e, em um Mac, `./Modelshot.app/Contents/MacOS/modelshot-desktop`. A linha começa com `Modelshot desktop`. No Windows, o aplicativo não mostra nada, por isso execute `.\modelshot.exe init` no PowerShell. Esse comando mostra as mensagens sobre a pasta de dados.

| A linha contém | O que fazer |
| --- | --- |
| **A graphical session is required.** | O terminal não tem uma tela, por exemplo em um computador remoto. Inicie o aplicativo na área de trabalho ou use a [linha de comando](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instale os pacotes abaixo. |
| **MODELSHOT_HOME must be an absolute path** | A variável contém um caminho curto, como `work`. Escreva-o por inteiro, como `/home/ana/work`, ou remova a variável. |
| **could not find a user data folder. Set MODELSHOT_HOME** | O sistema não informa uma pasta pessoal. Defina a variável. Veja [Pasta de dados](#data-folder). |
| **local storage error** | A pasta de dados não pode ser criada ou lida. O resto da linha dá o motivo, como uma permissão que falta ou um disco cheio. |
| **Failed to open connection to X server** | A variável `DISPLAY` indica uma tela que não responde. Inicie o aplicativo em um terminal dentro da sua área de trabalho. |
| Outro texto com **winit** ou **glutin** | O driver de vídeo ou a sessão da área de trabalho tem um problema. Atualize o driver. No Linux, instale também os pacotes abaixo. |

No Debian ou no Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

No Windows, o aplicativo precisa do Direct3D 12. Se nenhuma janela aparece ali, atualize o Windows e o driver de vídeo.

Se o sistema diz que o programa não pode ser executado, o pacote pode ser para outro processador ou sistema. Escolha o do seu. Os pacotes não são assinados por um editor verificado, por isso o seu sistema pode avisar você. Mantenha a proteção dele ativada e nunca ignore um aviso de que o aplicativo está danificado ou é prejudicial. Compare o pacote com a soma de verificação dele na [página de versões](https://github.com/occarjlg6/modelshot/releases) ou compile o aplicativo a partir do código-fonte.

Se a janela se abre, mas a aparência está errada, com um texto grande ou pequeno demais, pressione Ctrl e `0`. Veja [Tamanho do texto](#text-size). Para devolver a aparência inteira ao estado original, use [Restaurar padrões](#restore-defaults).

Se a janela se abre com uma mensagem, o aplicativo funciona:

- **O arquivo do snapshot fixado sumiu ou foi alterado, por isso nada está fixado agora. Escolha uma referência em Snapshots.** O arquivo foi movido, excluído ou editado. Fixe outra [referência](#baseline).
- **Não foi possível ler preferences.json. O Modelshot iniciou com as configurações padrão offline.** Veja [Preferências danificadas](#damaged-preferences).
- **Não foi possível abrir** e depois o nome de um arquivo que você abriu junto com o aplicativo. Veja [Um arquivo não abre](#a-file-does-not-open).

### Uma execução não começa

O que fazer se o botão de uma execução continua cinza ou se aparece uma mensagem em vez de uma execução. Nos dois casos, nenhuma pergunta foi enviada e nada foi cobrado.

Se o botão principal está cinza, a linha abaixo dele diz o que falta:

| Linha abaixo do botão | O que fazer |
| --- | --- |
| **Digite um identificador de modelo para continuar.** | Digite o [nome](#model-identifier) exato que o provedor usa ou escolha-o com **Carregar modelos**. |
| **Digite o nome de um modelo para importar respostas.** | Digite o nome do modelo que deu as respostas. |
| **Corrija o problema acima para continuar.** | O motivo aparece em vermelho no formulário. |
| **Corrija o problema ao lado deste painel para continuar.** | O motivo aparece em vermelho ao lado do painel. |
| **Faltam uma chave de API e sua autorização.** | Digite a [chave de API](#api-key) e marque a caixa para [autorizar a execução](#authorize-a-run). A linha só cita o que falta. |
| **Corrija o intervalo para continuar.** | Escreva o [intervalo](#interval) como um número e uma unidade, por exemplo `30m`. |
| **A referência e o modelo precisam ser ambos reais ou ambos simulados.** | Um agendamento compara cada execução com a referência. Escolha um modelo do mesmo tipo que a [referência](#baseline) ou outra referência. |
| **Importações de respostas não podem ser agendadas. Escolha outro provedor.** | Este texto toma o lugar do botão. Um agendamento precisa de um modelo que responda sozinho. |

Se um texto em vermelho cita um valor, esse valor está fora dos limites, como **A temperatura precisa estar entre 0 e 2.** Escreva as casas decimais com um ponto, como em `0.7`. Campos opcionais podem ficar vazios. Os valores estão em **Configurações avançadas** ou na página antes da execução. Outros textos em vermelho:

- Um texto que começa com **O endereço do servidor precisa ser http://** significa que o [endereço do servidor](#server-address) tem um caminho, como `/v1`, ou indica outro computador. Escreva-o como `http://127.0.0.1:8080`.
- **O prompt do sistema ultrapassa 16 KiB.** Encurte o [prompt do sistema](#system-prompt). 16 KiB são cerca de 16.000 letras simples.
- **A seed precisa ser um número inteiro de 0 a 18446744073709551615.** Você também pode deixar a [seed](#seed) vazia.
- **Não é um identificador de modelo do Google Gemini. Escreva-o sem "models/" na frente.** Digite só o nome.
- **Dados que contêm uma credencial de provedor** e o resto da frase significam que sua chave de API está em uma pergunta, em um nome ou em um prompt do sistema. Remova-a dali.
- **Não é possível gerar uma pergunta diferente** significa que não foi possível criar outra pergunta a partir deste número. Use outra [seed](#seed).

Se a mensagem trata da chave de API:

| Mensagem | O que fazer |
| --- | --- |
| **Isto parece uma chave OpenRouter, não OpenAI.** | Escolha o provedor a que a chave pertence. |
| **Esta chave não está inteira. Copie-a de novo, sem espaços.** | Falta uma parte da chave, ou outra coisa foi copiada com ela. |
| **OpenAI não aceitou esta chave. Copie-a de novo ou crie outra.** | O provedor recusou a chave. Veja na sua conta se ela ainda existe. |

Se a lista de modelos não aparece, você ainda pode iniciar a execução. **Carregar modelos** só ajuda a escolher um nome, e você pode digitar o nome exato em vez disso.

| Mensagem | O que fazer |
| --- | --- |
| **Nada responde em http://127.0.0.1:8080. Inicie o servidor ou mude o endereço dele em Configurações avançadas.** | O [servidor](#server-address) neste computador não está em execução ou usa outra porta. |
| **Não foi possível acessar o provedor OpenAI. Verifique a conexão com a internet e tente de novo.** | Verifique sua conexão e, se você tem um, o firewall ou o proxy. |
| **OpenAI está limitando as solicitações. Espere um momento e tente de novo.** | Espere ou digite o nome. |
| **OpenAI não permite que esta chave liste modelos. Você ainda pode digitar o ID exato.** | A chave tem direitos limitados. Ela ainda pode funcionar em uma execução. |
| **Seu servidor local pede uma chave, e o Modelshot não envia nenhuma a servidores locais.** | Desative a chave nas configurações desse servidor. |
| **A lista do provedor Ollama está vazia. Você ainda pode digitar um ID exato.** | Nenhum modelo está instalado ali. Instale um antes. |

Se não é possível guardar a chave, ela continua utilizável até você fechar o aplicativo. Por isso, você pode iniciar a execução e ver isso depois. O cofre de senhas é o programa do seu sistema que guarda senhas. Veja [Guardar uma chave](#remember-a-key).

| Mensagem | O que fazer |
| --- | --- |
| **Sua chave está salva. O cofre de senhas está bloqueado.** | Escolha **Desbloquear** e digite a senha que o seu sistema pede ou digite a chave para esta sessão. |
| **O cofre de senhas continuou bloqueado, por isso a chave não foi salva.** | Marque a caixa de novo e digite a senha na janela do seu sistema. |
| **Nenhum cofre de senhas responde neste computador, por isso a chave não foi salva.** | No Linux, o Modelshot precisa do GNOME Keyring na sua sessão da área de trabalho. Sem ele, digite a chave cada vez que iniciar o aplicativo. |
| **Seu cofre de senhas não tem senha, por isso guardaria a chave como texto legível. A chave não foi salva.** | Defina uma senha para o cofre nas configurações do seu sistema e depois marque a caixa de novo. |
| **Não foi possível ler sua chave salva.** | Digite a chave de novo. |

Estas mensagens podem aparecer depois que você escolhe o botão:

- **Não foi possível iniciar um cliente HTTPS verificado.** Os certificados do seu sistema não podem ser usados, por isso nenhuma conexão segura é possível. Atualize o sistema.
- **Os arquivos deste disco não podem ser bloqueados, por isso dois programas poderiam alterar o mesmo arquivo ao mesmo tempo.** Use uma [pasta de dados](#data-folder) em um disco deste computador, e não em um disco de rede.
- **Já há uma execução em andamento.** Espere o fim dela ou pare-a.

Estas mensagens só aparecem em um terminal:

- **remote access requires explicit --allow-remote** pede sua autorização para enviar as perguntas e pagar.
- **there is no key for OpenAI** e **OPENAI_API_KEY is set, but its text is too short to be a key** vêm com as formas de informar uma. Veja [Comandos de chaves e modelos](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** e o motivo significam que a variável contém outra coisa. Nenhuma outra chave é usada nesse caso. Corrija a variável ou remova-a.
- **select --provider explicitly for this model** significa que o seu padrão é uma simulação. Indique também o provedor.
- **specify --model when switching providers** cita a opção que você precisa acrescentar. **this snapshot was taken at** e um endereço pedem que você diga com `--endpoint` se o mesmo servidor deve responder de novo.
- **a simulation sends no requests** e uma opção significam que o seu modelo é uma simulação, que não aceita configurações. Escolha um modelo real ou deixe essa opção de fora. **reasoning-effort is unsupported by this provider** também pede que você a deixe de fora.
- **is the short name of a model you saved** pede `--saved-model` no lugar de `--model`. Se você se refere a outro modelo com exatamente esse ID, acrescente também `--provider`. A mensagem cita então o comando que o salva.
- **this name is taken by** e um arquivo que termina em `.pending` significam que uma execução anterior com esse nome foi interrompida ou ainda está em andamento. [Recupere-a](#export-and-history-commands) e exclua esse arquivo ou escolha outro nome.
- **cannot save a file in the folder** e o motivo vêm muitas vezes antes da primeira solicitação, e depois **Nothing was sent**. Libere espaço ou escolha outra pasta. Depois de uma solicitação, a mensagem diz o que foi guardado e o que se perdeu.
- **The judge answered, but its verdict could not be kept.** Nenhum arquivo pôde guardar a avaliação, e a solicitação pode ter custado dinheiro. **The last answer is lost** diz o mesmo da última resposta de uma execução, e o comando que vem depois salva as respostas anteriores a ela. **no answer of this run is kept** significa que não resta nada para salvar.
- **the output could not be written** e um motivo, como um disco cheio, significam que o texto para a tela ou para o seu arquivo foi cortado. Se a mensagem cita um snapshot, ele está salvo. Se não cita nenhum, nenhum snapshot foi criado.
- **the snapshot could not be saved in the file you named, so it is in your history** significa que nenhuma resposta se perdeu. A mensagem cita o arquivo.
- **the run ended early, because the file for its answers took no more** indica muitas vezes um disco cheio. As respostas que tinham chegado estão salvas. Libere espaço e crie um novo snapshot.
- **the snapshot is saved in** um arquivo, **but the file with the answers of its run could not be moved away** significa que não falta nada. Exclua o arquivo que termina em `.pending`.
- **the schedule ended after 1 of 3 runs** e um motivo aparecem quando `watch` termina antes da hora. A mensagem cita então o comando que continua com as execuções que restam. Acrescente as outras opções que você tinha usado. Se o valor de `--stop-at` foi gasto, esse comando não aparece.

### As solicitações falham

O que significa quando um provedor ou um servidor envia um erro em vez de uma resposta. Uma solicitação que falhou deixa uma resposta sem nota e nunca conta como errada.

Se nenhuma resposta chegou inteira, a mensagem começa com **Nenhuma resposta pôde receber nota.** e dá o motivo da primeira falha:

| Motivo | O que fazer |
| --- | --- |
| **O provedor não aceitou a chave de API (HTTP 401).** | A chave está errada ou foi revogada, ou não pode usar este modelo. HTTP 403 e HTTP 400 API_KEY_INVALID significam o mesmo. Digite outra [chave de API](#api-key). |
| **O servidor local pede uma senha ou uma chave (HTTP 401).** | Desative isso no servidor. O Modelshot não envia nenhuma chave a um servidor neste computador. |
| **O provedor recusou a solicitação porque houve solicitações demais em pouco tempo.** | É o HTTP 429. Você enviou solicitações demais em pouco tempo, ou a cota ou o crédito da sua conta acabou. Espere ou verifique sua conta. |
| **O modelo ou o endereço não foi encontrado (HTTP 404).** | Confira o [identificador do modelo](#model-identifier) letra por letra. |
| **O provedor respondeu com um erro (HTTP 500).** | Números a partir de 500 indicam um problema no provedor. Tente de novo mais tarde. Se é um servidor neste computador, veja o que o próprio servidor diz. 400 muitas vezes significa que o modelo não aceita uma opção, como [temperatura](#temperature) ou [esforço de raciocínio](#reasoning-effort). Deixe a opção vazia. |
| **Não foi possível acessar o provedor.** | Verifique sua conexão com a internet. |
| **O servidor local não respondeu.** | Inicie o servidor neste computador e compare a porta dele com o [endereço do servidor](#server-address). |
| **O modelo não respondeu a tempo.** | Aumente [Tempo limite](#timeout) ou verifique se o servidor não está sobrecarregado. |
| **As respostas foram cortadas no limite de tokens de saída.** | Aumente o [limite de tokens de saída](#output-token-cap). Um modelo que pensa antes de responder precisa de mais espaço. |
| **O provedor informou uma recusa em vez de uma resposta.** | O modelo ou um filtro se recusou. Outro modelo talvez responda. |
| **O que chegou não pôde ser lido como uma resposta.** | Verifique se você escolheu o provedor certo para este servidor. |
| **O provedor não confirmou que a resposta dele estava completa.** | Leia as respostas em **Respostas**. O servidor as encerra de um modo incomum. |
| **A resposta repetiu uma credencial, por isso foi descartada.** | A resposta continha sua chave. Crie uma nova chave e revogue a antiga. |

Se só algumas solicitações falharam, abra o snapshot e escolha **Respostas** e depois **Sem nota**. Ao lado de cada resposta há um status, como **Tempo esgotado** ou **Limite do provedor**. [Status das respostas](#response-statuses) explica cada um. **Sem nota** também lista respostas completas que aguardam uma [avaliação](#review-an-answer).

O número HTTP é um código na resposta do servidor. Você o encontra em **Metadados da resposta** abaixo de uma resposta, depois da palavra `finish`, como em `HTTP 429`.

O Modelshot desiste cedo, para que um problema não custe mais. As perguntas restantes aparecem então com o status **Não enviada**. Um terminal também diz **Modelshot gave up after earlier failures**, quantas solicitações não foram enviadas e por quê. Com `--stop-at`, uma execução também termina quando o custo da última solicitação dela não é conhecido, e a linha começa com **The last request failed and its cost is not known** ou **The provider did not report the whole cost of the last request**. O Modelshot desiste:

- depois de HTTP 401, 403 ou 400 API_KEY_INVALID
- depois de uma resposta que repete sua chave
- depois da mesma falha três vezes seguidas, se ela é **Tempo esgotado**, **Limite do provedor**, **Erro de conexão** ou **Erro do provedor**
- se o provedor pede uma espera de mais de 30 segundos ou maior que o seu tempo limite

O que chegou antes da falha fica no snapshot. Resolva o problema e crie um novo snapshot ou [recheque](#recheck) a mesma referência de novo. [Reenvios](#retries) repete sozinho uma solicitação depois de uma falha breve, mas cada envio pode ser cobrado.

> Uma solicitação que passou do tempo limite ou foi interrompida ainda pode ser cobrada. Verifique a página de uso do seu provedor antes de repetir uma execução.

Se uma execução terminou sem um snapshot:

- **A execução não foi salva como snapshot. Resolva o problema e escolha “Recuperar offline” em Snapshots para salvar as respostas que foram guardadas.** A primeira parte da mensagem cita o problema, como um disco cheio, e diz se a última resposta se perdeu.
- **Uma execução foi interrompida** na página Snapshots significa que o aplicativo se fechou durante uma execução. **Recuperar offline** salva as respostas que chegaram e não envia nada. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se um agendamento termina antes da hora, a mensagem começa com **O agendamento foi encerrado.** As execuções anteriores estão salvas.

| Motivo | O que significa |
| --- | --- |
| **Nenhuma resposta pôde receber nota.** | Na última execução, nenhuma resposta chegou inteira. O motivo vem depois e é explicado na tabela acima. Resolva o problema e inicie o [agendamento](#schedule) de novo. |
| **A criação do snapshot falhou ou terminou antes da hora.** | Algumas respostas chegaram na última execução, mas o Modelshot desistiu antes do fim. Abra o snapshot dela, resolva o problema e inicie o agendamento de novo. |
| **O gasto informado pelo provedor atingiu a parada por gasto da sessão.** | O valor em [Parar após gasto informado (USD)](#stop-after-reported-usd) foi atingido. |
| **O provedor não informou todo o custo da última execução, por isso a parada por gasto não pode funcionar.** | Faltou um custo, ou outra conta paga uma parte dele. Veja o custo na sua conta antes de começar de novo. |

Se você lê **O marketplace não está disponível**, não foi possível ler a lista de benchmarks. Ela vem de `api.modelshot.dev` e precisa de uma conexão com a internet. A página dá o motivo, como **Verifique sua conexão com a internet e tente de novo.** ou **Ele recebeu solicitações demais. Tente de novo em alguns minutos.** Escolha **Tentar de novo** quando a causa tiver passado. Os benchmarks que você baixou antes funcionam sem conexão. Veja [Página Marketplace](#marketplace-page).

### Um arquivo não abre

O que a mensagem significa se o Modelshot recusa um arquivo. Ele verifica todos os arquivos antes de mostrá-los, e o próprio arquivo continua como está.

Nenhuma ferramenta conserta um snapshot danificado, por isso mantenha um [backup](#back-up-or-move-your-data).

A mensagem começa com **Não foi possível abrir** e o nome do arquivo. Em um terminal, começa com **cannot read** e dá o motivo com menos palavras, como **The file was changed or damaged after it was saved.** Para um snapshot, o aplicativo acrescenta uma destas:

| Mensagem | O que significa e o que fazer |
| --- | --- |
| **Esse arquivo não existe.** | Ele foi movido, renomeado ou excluído. Se a lista ainda o mostra, escolha **Reconstruir índice** em **Ferramentas**. |
| **O SHA-256 do snapshot não confere.** | O conteúdo mudou depois de salvo, por uma edição ou por uma cópia danificada. Copie o arquivo de novo da origem dele. |
| **Documento JSON inválido.** | O arquivo está cortado ou não é um snapshot. |
| **JSON do snapshot inválido** | Partes do arquivo faltam ou são desconhecidas. Ele pode ser de uma versão mais nova do Modelshot. |
| **Esquema ou versão das regras da nota sem suporte.** ou **Versão do benchmark sem suporte.** | Uma versão mais nova o gravou. Atualize o Modelshot. |
| **Dados, casos de execução, configuração ou notas inconsistentes.** | As partes do arquivo não combinam entre si. Não confie nas pontuações dele. |
| **As perguntas salvas são diferentes das que o gerador produz.** | As perguntas não são as que esta seed gera. Não confie nas pontuações dele. |
| **O snapshot ultrapassa o limite de 64 MiB.** | O arquivo é grande demais para ser aberto. |
| **Falha ao ler ou gravar o snapshot** | O disco ou o sistema se recusou a lê-lo. O resto da linha dá o motivo, como uma permissão que falta. |
| **Dados que contêm uma credencial de provedor** | O arquivo contém uma chave de API que você usa neste computador. Outras pessoas podem tê-la visto, por isso revogue essa chave no provedor dela. |

Um arquivo na sua pasta `snapshots` que não passa na verificação aparece como **Snapshot inválido** na página Snapshots. Veja [Arquivos interrompidos, danificados e duplicados](#interrupted-damaged-and-duplicate-files).

Se você solta um arquivo na janela, pode aparecer uma destas:

- **Espere o fim desta execução e depois solte o arquivo de novo.** Há uma execução em andamento.
- **Salve ou cancele esta avaliação e depois solte o arquivo de novo.** O formulário **Avaliar resposta** está aberto.

Para um arquivo de uma execução interrompida:

- **Esta execução ainda está em andamento. Espere que ela termine ou pare-a.** Ela está em outra janela ou em um terminal.
- **Não é possível ler as respostas deste arquivo.** Ele está danificado ou foi criado por uma versão mais nova do Modelshot. Atualize o Modelshot ou mova o arquivo para outro lugar.
- **Este é um snapshot concluído, por isso não há nada para recuperar.** Abra-o como qualquer outro. Em um terminal, `modelshot inspect` com o nome dele o lê.
- **Esta execução não está mais aguardando.** Ela terminou, ou outra janela já a recuperou.

Outro tipo de arquivo é a folha de respostas. É o arquivo que você preenche para uma [importação de respostas](#manual-import). Ao lado dele fica um segundo arquivo com o mesmo nome e a extensão `.private.json`, chamado de arquivo complementar.

| Mensagem | O que fazer |
| --- | --- |
| **Ele precisa do arquivo** e depois um nome que termina em `.private.json` | Falta o arquivo complementar. Coloque-o ao lado da folha, com o nome completo da folha na frente, como `sheet.json.private.json`. |
| **o arquivo complementar privado que está na mesma pasta não formam um par** | Os dois arquivos são de folhas diferentes. Use o par que foi salvo junto. |
| **é 11 em vez de 12** depois do número de entradas | Uma entrada foi removida ou adicionada. Recoloque as entradas originais. |
| **na entrada 2 da folha de respostas (replay-002), a pergunta, o prompt ou a tentativa não confere, ou a resposta tem mais de 32 KiB** | Recoloque a pergunta desta entrada no lugar dela ou encurte a resposta. |
| **campo desconhecido** ou outro texto com uma linha e uma coluna | Há um erro de digitação nesse ponto, muitas vezes aspas ou uma vírgula que faltam. |

Se você não consegue consertar a folha, prepare outra. A mesma [seed](#seed) e as mesmas configurações dão as mesmas perguntas, por isso você pode copiar suas respostas para ela.

Quando você salva um arquivo, **já existe. Escolha outro nome para preservar o original** ou **O relatório já existe. Escolha outro nome de arquivo.** significa que o nome já está em uso. O Modelshot nunca substitui um arquivo existente por um resultado. Depois de **Não foi possível salvar o relatório** vem o motivo.

### Não é possível comparar dois snapshots

Uma comparação só é justa se os dois snapshots fizeram as mesmas perguntas da mesma forma. Senão, o Modelshot a recusa e mostra o que é diferente.

A página diz então **Não é possível parear estes snapshots, porque eles não fizeram as mesmas perguntas da mesma forma.** A tabela abaixo marca cada linha com **Igual** ou **Diferente**:

| Linha | O que precisa ser igual |
| --- | --- |
| **Respostas** | As duas **Simuladas** ou as duas **Reais** |
| **Benchmark** | O mesmo benchmark e a mesma versão, tamanho, nível e perguntas extras |
| **Seed das repetidas** | O mesmo número. Ele decide quais perguntas são feitas. |
| **Tentativas** | O mesmo número de tentativas para cada pergunta |
| **Regras da nota** | A mesma versão das regras que dão os pontos |

O que fazer:

- Se **Respostas** é diferente, escolha dois snapshots do mesmo tipo. Uma simulação não diz nada sobre um modelo real.
- Se outra linha é diferente, abra o snapshot mais antigo e escolha [Rechecar](#recheck). Isso faz as mesmas perguntas de novo, e o snapshot que você recebe pode ser comparado.

O modelo e as configurações dele podem ser diferentes. Uma comparação lista essas diferenças na aba **Análise**, em **Configurações diferentes**. Veja [Limitações de uma comparação](#limits-of-a-comparison).

Se não há tabela, um dos arquivos é da primeira versão do Modelshot. Um arquivo assim não tem **Rechecar**. Crie um novo snapshot e use-o como referência. Se os dois arquivos são da primeira versão, a página diz **Abra “Exportar relatório” para comparar offline os dois exemplos em formato antigo.** O relatório compara os dois. Veja [Exportar um relatório](#export-a-report). Em um terminal, `modelshot compare` também os compara.

Em um formulário, antes de uma execução, você pode ler:

- **Uma simulação não pode ser comparada com uma execução real.** Você ainda pode criar este snapshot e lê-lo, mas não compará-lo com a [referência](#baseline) fixada.
- **A referência tem respostas reais. Uma simulação não pode repeti-la.** Escolha um modelo real para este agendamento.
- **A referência é uma simulação. Crie primeiro um snapshot com OpenAI e depois agende-o.** A mensagem cita o provedor que você escolheu. **Criar esse snapshot** abre o formulário com o seu modelo.

Estas mensagens só aparecem em um terminal:

- **incompatible runs: simulation and real results cannot be combined** significa que um dos dois é uma simulação.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** tem a mesma causa e a mesma solução que a tabela acima.
- **cannot compare different snapshot schemas** significa que um dos dois é da primeira versão.
- **no comparable replay answers. Regression check is inconclusive.** As perguntas correspondem, mas nenhum par tem duas notas.
- **observed a lower replay task score.** Este é o resultado que você pediu com `--fail-on-regression`, e não um defeito.

### Um benchmark não é aceito

O que corrigir se o Modelshot recusa um benchmark que você escreve, importa ou baixa. Um benchmark é um conjunto de perguntas com as respostas esperadas.

Enquanto você escreve um benchmark, o [editor de benchmarks](#benchmark-editor) cita o problema ao lado do campo ou da pergunta:

| Mensagem | O que fazer |
| --- | --- |
| **Dê um nome ao benchmark.** | Preencha o nome. Ele precisa de pelo menos uma letra de A a Z ou um dígito. |
| **Selecione pelo menos uma pergunta.** | Marque uma pergunta na lista ou escreva uma. |
| **Um benchmark pode ter até 50 perguntas. Remova algumas.** | Divida as perguntas entre dois benchmarks. |
| **Isto pergunta o mesmo que a pergunta 3.** | Mude ou remova uma das duas. |
| **Adicione a resposta correta.** | A [verificação da resposta](#how-to-check-the-reply) precisa de algo com que comparar. |
| **Isto não pode ser verificado como resposta curta. Escreva em uma linha.** | A verificação escolhida lê só uma linha, e uma resposta feita só de sinais pode corresponder a uma resposta vazia. Encurte a resposta ou escolha outra verificação. |
| **Encurte a pergunta para 96 KiB.** | O texto é longo demais. Os limites são 8 KiB para a resposta, 4 KiB para a explicação e 1 KiB para cada critério. |
| **Escreva de 3 a 128 variantes desta pergunta.** | Veja [Variantes de uma pergunta](#several-versions-of-a-question). |
| **Diga o que uma boa resposta precisa fazer.** | Uma pergunta que uma pessoa ou um modelo juiz avalia precisa de 1 a 12 critérios. |
| **Escreva a resposta em JSON, como {"cidade": "Paris"}.** | Use de 1 a 12 campos com nome entre chaves. |
| **Sua biblioteca já tem esta versão. Escreva outra.** | Aumente o número. Veja [Versão e créditos](#version-and-credits). |
| **Preencha os quatro créditos, cada um em uma linha.** | O autor, a licença, a fonte e como você escolheu as perguntas. |

Um KiB são 1.024 letras simples. Letras com acento e outros alfabetos ocupam mais espaço.

Para perguntas de uma planilha:

- **Salve a planilha como CSV e escolha esse arquivo, ou copie as duas colunas dela e cole-as em um novo benchmark.** O Modelshot não lê diretamente o arquivo de um programa de planilhas. CSV é uma forma de texto simples que os programas de planilhas conseguem salvar.
- **Cada linha precisa de uma pergunta e da resposta dela. Copie as duas colunas de uma vez.** Nenhuma linha que você colou tem as duas.
- **Este arquivo é maior que 1 MiB. Um benchmark pode ter até 50 perguntas, por isso deixe só as linhas delas.**

Veja [Perguntas de uma planilha](#questions-from-a-spreadsheet).

Para um arquivo de benchmark, a mensagem cita o arquivo, depois **benchmark inválido:** e o motivo. Essas palavras significam só que o benchmark desrespeita uma regra. Peça um arquivo corrigido ao autor dele ou corrija-o você mesmo:

| Mensagem | O que significa |
| --- | --- |
| **informe um nome, uma versão e de 1 a 50 famílias** | O nome ou a versão falta, tem mais de 64 sinais ou tem outros sinais além de letras, dígitos, `-`, `_` e `.`, ou o número de perguntas está errado. Uma família é uma pergunta com as variantes dela. |
| **são exigidos o esquema 1 e um identificador único para cada pergunta** | Duas perguntas têm o mesmo ID, ou uma versão mais nova do Modelshot gravou o arquivo. |
| **informe autor, licença, fonte e seleção, cada um em uma linha** | Um crédito está vazio ou tem uma quebra de linha. |
| **prompt duplicado ou campo vazio ou grande demais** | Duas perguntas são iguais, um campo está vazio, ou um texto é longo demais. |
| **categoria, habilidade ou dificuldade inválida** e mais | O assunto, a habilidade ou o nível de uma pergunta falta ou não é permitido, ou o número de variantes dela não é permitido. Um nível é 1, 2 ou 3. Ou todas as perguntas têm uma variante, ou todas têm de 3 a 128. |
| **o BBEH exige um manifesto com versão** | O arquivo tem uma pergunta que é verificada como [resposta curta](#how-to-check-the-reply), mas não tem créditos. |
| **textos avaliados por critérios precisam de 1 a 12 critérios explícitos** | Uma pergunta para quem avalia não tem critérios ou tem demais. |
| **json_fields exige um objeto com 1 a 12 campos nomeados** | A resposta esperada não é uma lista de valores com nome. |
| **as variantes json_fields de uma família precisam usar os mesmos nomes de campo** | As variantes de uma pergunta têm nomes de campo diferentes nas respostas esperadas. |
| **um arquivo de benchmark não pode ter conteúdo executável** | Um benchmark só pode conter texto, nunca um programa. |
| **o SHA-256 do benchmark da comunidade não confere** | O arquivo foi alterado depois de salvo. Obtenha o original de novo. |
| **Ele ultrapassa o limite de 4 MiB** | O arquivo é grande demais. Divida-o em dois benchmarks. |

Um texto como **campo desconhecido**, **falta o campo** ou **JSON inválido ou tipo de campo inesperado** vem com uma linha e uma coluna. Ele aponta um erro de digitação no arquivo. Um arquivo que contém sua chave de API também é recusado.

Na sua biblioteca e no marketplace:

- **Não é possível ler este arquivo** indica um benchmark na [sua biblioteca](#your-library) que foi danificado ou alterado. Importe-o ou baixe-o de novo.
- **Este benchmark não pode ser usado: ele é diferente do que está na lista. Atualize a lista e tente de novo.** O arquivo foi alterado depois que a lista foi lida. Escolha **Atualizar** na [Página Marketplace](#marketplace-page).
- **3 benchmarks exigem uma versão mais nova do Modelshot.** Eles ficam fora da lista. Os outros funcionam como sempre.

Um benchmark aceito tem a forma certa. Isso não significa que as respostas esperadas dele estão certas, por isso [teste uma resposta](#try-an-answer) e veja uma [prévia](#preview-a-benchmark) antes de usá-lo.
