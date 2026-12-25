# Portuguese (Brazil)

Part of the [glossary of Modelshot](README.md).

## Rules

- Buttons, menu entries and links that act use the infinitive without a pronoun: Salvar, Abrir, Criar snapshot. Instructions in a sentence address você in the imperative: Escolha um modelo.
- Leave out the article in buttons, labels and column titles (Criar snapshot, Exportar relatório). Use it in full sentences (Este snapshot é a referência).
- Sentence case everywhere, only the first word and names have a capital. Months, languages and days are lower case.
- Modelshot and the companies take an article in sentences: o Modelshot, a OpenAI, a Anthropic, o Google, o GitHub. A short message that begins with a name in braces has none, because the program does not know its gender: {provider} aceitou esta chave. After a preposition write "ao provedor {provider}" or put the name in brackets.
- Use você only where the sentence needs it, and never tu, o senhor or a gente. Prefer wording without gender for people: quem publica, sua conta. Leave out seu, sua, dele and dela where the article is enough.
- Name a button inside a sentence with its exact text in curly quotes, because an infinitive without quotes reads as a verb: “Carregar modelos” pede a lista.
- Keep these apart: avaliar and avaliação (stars in the marketplace), revisar and revisão (a person grades an answer, or looks over a plan before sending), nota (points of one answer), pontuação (percentage), verificar (files and automatic checks).
- Say what happens, not what the program feels: o Modelshot never vê, sabe, esquece or desiste. Messages use aguarde, indique and informe, not espere and diga.
- An answer or a score mudou. Alterado is only for a file that somebody tampered with or a setting that the user edited. The difference in points is variação.
- Placeholders for names and counts must not force a gender or a number. Write both forms of a phrase for 1 and for more, and never use (s) or (a).
- Avoid the verb form para (stops) before a noun or at the end of a sentence, it is read as the preposition. Write é encerrada, or use the infinitive parar.
- Permission and cost sentences keep the force of the English: pode stays pode, nada é enviado stays nada é enviado. Never write that the model changed or that a result is significant.
- Brazilian, not European: arquivo, tela, baixar, salvar, usuário, configurações, and estar plus gerund (está enviando). Values typed in a field or shown in code keep the decimal point.
- A no-break space (U+00A0) between a number and its unit: 840 ms, 3 h, −36,0 pp, 5 USD. None before the percent sign.

## Signs, numbers and dates

- Quotation marks: “ ” (curly double quotes), inside them ‘ ’. Never « » and never straight quotes in running text.
- Ellipsis: … (one character, no space before it): Importar respostas…
- Percent: 66,7% (decimal comma, no space before the sign)
- Numbers: 1.204 (point for thousands, also with four digits, comma for decimals). Years have no point.
- Dates: 22 dez. 2026, 14:05 (day without leading zero, month in lower case with a point, 24 hour clock, UTC after the time when shown)
- Months: jan., fev., mar., abr., mai., jun., jul., ago., set., out., nov., dez.
- Time ago: há 3 h, há 2 dias, há 1 dia, há 5 min, Agora mesmo. Lower case inside a sentence. Never add "atrás" after "há".
- Keys: Ctrl, Shift, Esc, Enter, Tab, Espaço (Brazilian ABNT2 keyboard). Slash is Barra, comma is Vírgula, wheel is roda do mouse.
- Plural: Singular for 1 and also for 0 when the number is written (0 resposta), as grammar and Unicode CLDR have it and as the code in modelshot-lang does. Because 0 resposta looks odd to many people, prefer a text of its own without the number: Nenhuma resposta. Below 2 also singular: 1,5 ponto. Adjectives and participles agree: 1 resposta salva, 2 respostas salvas. pp, ms, h and min never change.

## Terms

| English | Term | Short form | Plural | Notes | Avoid |
| --- | --- | --- | --- | --- | --- |
| snapshot | snapshot (m) |  | snapshots | The central object of the product. Keep the loan word, masculine: o snapshot, um snapshot, este snapshot. No italics, no quotes. | instantâneo, captura (reads as a screenshot, captura de tela), retrato, foto |
| capture (a snapshot) | criar (um snapshot) |  |  | The main button: "Criar snapshot", without article. Page title for New snapshot: "Novo snapshot". The row label Captured is "Criado". During a capture: "durante a criação de um snapshot". | capturar (makes people think of a screenshot, captura de tela), tirar (colloquial, fine in speech), gravar |
| take a snapshot | criar um snapshot |  |  | Same verb as the button, so that running text and button match: "Crie um snapshot primeiro". English uses two verbs only as a matter of tone, nothing is lost. | tirar um snapshot, fazer um snapshot, capturar um snapshot |
| baseline | referência (f) |  | referências | The snapshot that the others are compared with. On first mention in long text say "snapshot de referência", after that "a referência". Because this word is taken, the known right answer is never called "referência", see expected_answer and reference. | baseline, linha de base, base, padrão |
| pin, unpin | fixar / desafixar |  |  | "Fixar como referência". Say what it is pinned as whenever there is room. For the finished state use "Referência definida" or "fixado como referência". "Fixo" for benchmarks is another idea, see fixed. | prender, afixar, marcar, soltar |
| latest | mais recente | Recente | mais recentes | The other side of a comparison. As a label "Mais recente", in a sentence "o snapshot mais recente" or "da referência ao mais recente". | último (can mean the final one), atual (that is the open snapshot) |
| recheck | testar de novo / novo teste (m) |  | novos testes | The button is "Testar de novo", the kind of a snapshot is "Novo teste". The page that plans them is "Agendar novas execuções", and a scheduled one is an "execução agendada". In sentences "iniciar um novo teste", "a cada teste", "testes posteriores". The model is asked again, which can cost money. Never mix it with "recalcular notas" (regrade), which sends nothing, or with "verificar", which is for files and automatic checks. | rechecar, rechecagem (can mean that a result is only looked at again), verificar novamente, reavaliar, reverificar, repetir (collides with perguntas repetidas), retestar |
| Replay | Repetidas (f) |  | repetidas | Short label above a percentage, feminine plural because "perguntas" is understood: "Repetidas 66,7%". In a sentence always lower case with the noun: "2 de 6 perguntas repetidas". Seed of this group: "seed das repetidas". The exported data and the command line keep Replay, the manual says so once. | Replay, Repetição, Reprodução, Repetido, Duplicadas |
| Fresh | Novas (f) |  | novas | Short label above a percentage, pair of "Repetidas": "Novas 83,3%". In a sentence put the adjective after the noun, "perguntas novas" (questions that are new), not "novas perguntas" (further questions). The exported data and the command line keep Fresh. | Fresh, Frescas, Inéditas (promises too much, a long series may repeat older questions), Recentes |
| track | grupo (m) |  | grupos | Row or column label whose value is Repetidas or Novas. When English says "task group", write "tipo de pergunta", so that "grupo" keeps this one meaning. | trilha, faixa, pista, rastrear |
| run | execução (f) |  | execuções | One pass through the questions while it goes on. Once saved it is a snapshot. "Restam 3 execuções", "esta execução", "próxima execução". | corrida, rodada (friendly, but keep one word), rodagem, teste |
| run (a benchmark, submissions, the example) | executar |  |  | "Executar exemplo offline". For a state use "em execução". | correr, rodar (colloquial) |
| benchmark | benchmark (m) |  | benchmarks | Masculine loan word. Explain it once as "uma lista de perguntas com as respostas". Never use "teste" as a synonym, that word is for the exact test. | parâmetro de comparação, referência, teste de desempenho, prova |
| pack | arquivo de benchmark (m) | benchmark | arquivos de benchmark | The benchmark as a file. Where the sentence already speaks of files, “benchmark” alone is enough: “Importar benchmark…”. Legacy pack: “Arquivo de benchmark em formato antigo”. | pack, pacote (a second name for the same thing), kit |
| library | biblioteca (f) |  | bibliotecas | "Sua biblioteca", "Adicionar à biblioteca". | livraria (a bookshop) |
| collection | benchmark (m) |  | benchmarks | Older English word for a benchmark written by the user. One thing, one name: “Novo benchmark”. New rotating collection: “Novo benchmark com variantes”. | coleção, conjunto |
| question | pergunta (f) |  | perguntas | What the model is asked. Also covers task and problem (in the editor), so there is one word for one idea. | questão (exam language, keep one word) |
| task | pergunta (f) |  | perguntas | Technical synonym of question in English. Nothing is lost by using the same word: "Tentativas por pergunta". "Changes by task group" becomes "Variações por tipo de pergunta". | tarefa, task |
| problem | pergunta (f) |  | perguntas | One question of the user's own benchmark: "Adicionar pergunta", "30 perguntas". This keeps "problema" free for something that went wrong. | problema, exercício |
| answer | resposta (f) |  | respostas | What the model said. Answer, response and reply share this word. An answer that differs between two runs "mudou", it was not "alterada". | réplica, retorno |
| response | resposta (f) |  | respostas | Same word as answer. When the raw text must be named, say "texto da resposta". "Resposta do modelo", "Metadados da resposta". | retorno |
| reply | resposta (f) |  | respostas | Same word as answer. As a verb: "responder". "A resposta inteira precisa ser este texto". | réplica |
| attempt | tentativa (f) |  | tentativas | One of several planned answers to the same question: "tentativa 2", "Tentativas por pergunta". A request sent again after a failure is never a "tentativa", see retries. | repetição (collides with perguntas repetidas), chance |
| prompt | prompt (m) |  | prompts | Masculine loan word. "Prompt enviado ao modelo". | comando, solicitação, instrução, pronto |
| system prompt | prompt do sistema (m) |  | prompts do sistema | An instruction sent with every question. It has nothing to do with the operating system, so never add "operacional". | prompt de sistema, comando do sistema, instrução do sistema |
| score | pontuação (f) |  | pontuações | Always a percentage. "Tiveram pontuação menor" (scored lower), "mantiveram a pontuação" (kept their score), "Sem pontuação" (no score). The points of one answer are "nota", see grade_n. | nota, placar, escore, resultado, score |
| full credit | nota máxima (f) |  |  | Every point of one answer. "Receberam nota máxima", "Abaixo da nota máxima", "perdeu a nota máxima". | crédito total, crédito completo, pontuação total, nota 10 |
| grade | nota (f) |  | notas | The points given to one answer. "Sem nota", "perdeu a nota", "nota original". Do not use it for the percentage of a snapshot, nor for the stars in the marketplace. | grau, pontuação, avaliação, conceito |
| to grade, grading, graded, ungraded | dar nota / regras da nota / com nota / sem nota |  |  | Counts: "5/6 com nota", "6/6 com nota". Grading as a section title is "Regras da nota", because it says how points are given. "Sem nota" never means wrong or zero. Newly graded: "Agora com nota". Newly ungraded: "Agora sem nota". | corrigir, corrigida (reads as repaired, and is used for errors in a form), avaliada (kept for what a person does), pontuada, graduada, não avaliada |
| graded coverage | cobertura das notas (f) | cobertura |  | How many planned answers have a grade. "Cobertura parcial. Respostas ausentes podem distorcer a comparação." | abrangência, cobertura avaliada, enviesar (too technical for bias on screen) |
| partial | parcial |  | parciais | Tag "Parcial". Some planned answers are missing or have no grade. | incompleto, em parte |
| simulated, simulation | simulado / simulação (f) |  | simulações | As a tag beside a snapshot always write the noun "Simulação": "simulado" alone means a mock exam in Brazil. The adjective is fine next to its noun: "respostas simuladas". | Simulado (alone, as a tag), fictício, mock, demonstração |
| criterion, criteria | critério / critérios (m) |  | critérios | One rule of a grade, worth one point. Label "Critérios" (What a good answer must do), buttons "Adicionar critério" and "Remover critério", marks "Atende" and "Não atende". | regra, item, quesito |
| rubric, written rubric | critérios de avaliação / avaliação por critérios (m) |  |  | The first form is the set of criteria, the second the way of grading (Written review). As an extra task (Written rubric) say "Texto avaliado por critérios". | rubrica (most people read it as initials on a document), rubrica escrita, grade de correção |
| expected answer | resposta esperada (f) | esperada | respostas esperadas | The known right answer. | gabarito, resposta aguardada, resposta de referência |
| reference | resposta esperada (f) | esperada | respostas esperadas | Same idea as expected answer, so the same words. "Referência" is taken by the baseline. In "private during evaluation" say "privada durante a execução". | referência, gabarito (in daily speech also the sheet one fills in) |
| exact match | correspondência exata (f) | exata | correspondências exatas | The answer must equal the expected answer character by character, spaces included. The short form stands beside a label such as "Regras da nota". | combinação exata, coincidência exata, igualdade exata |
| format-only miss | erro só de formato (m) | só formato | erros só de formato | The content is right, only the form was missed. As a filter: "Só formato". | falha de formatação, erro de formato (hides that the content is right) |
| unclear answer | resposta pouco clara (f) | Pouco clara | respostas pouco claras | "1 pouco clara", "2 pouco claras". The reply gives no single final answer, so it is not counted as right. | resposta ambígua (a reply without any answer is not ambiguous), confusa |
| regrade (offline) | recalcular notas offline | recalcular notas |  | Works on the saved answers and sends nothing. "Recalcula as notas das respostas salvas". Must stay far from "testar de novo", which asks the model again and can cost money. | reavaliar, corrigir de novo, rechecar, reclassificar |
| grader | regras da nota (f) |  |  | Row label for the version of the automatic rules. "The grading method changed" becomes "As regras da nota mudaram". It is not a person. | avaliador, corretor, classificador, graduador |
| AI judge, to judge | modelo juiz / avaliar (m) | Juiz | modelos juízes | The noun only for the other model: "Modelo juiz", row label "Juiz". What the model does is "avaliar", what a person does is "revisar", see the next row. On the pages of the marketplace say "dar nota", because "avaliar" is the rating there. | juiz de IA (reads as someone who judges AI, like juiz de futebol), julgar, julgamento (sounds like a court), jurado, árbitro |
| review an answer, human review, reviewer | revisar resposta / revisão humana / revisor (f) |  | revisões | A person gives the points and writes why: "Revisar esta resposta", "3 respostas aguardam sua revisão", status "A revisar", field "Nome do revisor". Looking over a plan before sending is "revisar" too, so name the object: "Revisar resposta" here, "Revisar snapshot" there. | avaliar, avaliação humana, quem avalia (the rating of a benchmark), resenha |
| evidence | justificativa (f) |  | justificativas | The reasons a person writes for a grade: "Justificativa". The field is "Justificativa (obrigatória)". In the export dialog, Full evidence is "Dados completos", the opposite of "Só dados agregados". Evidence saved in Snapshots is "Dados salvos em Snapshots". | evidências (on a button it sounds like a police case, and every Brazilian thinks of the song), prova, provas |
| deterministic | determinístico |  | determinísticos | Agrees with its noun. After "Verificação automática" it is "Determinística". Always followed by the plain explanation, as in English. | determinado, definitivo |
| review (a snapshot or schedule before sending) | revisar |  |  | Look over plan, limits and cost: "Revisar snapshot", "Revisar agendamento", "Revisar perguntas". In the hint before that page: "revise as solicitações e os limites". Never without its object, because a person also revisa an answer. | avaliar, rever, analisar |
| authorize | autorizar |  |  | "Autorizo o envio destes prompts e o pagamento desta execução." Keep both parts, sending and paying, in the first person and without softening. Button: "Autorizar". | concordo com, permitir, aceitar, aprovar |
| provider | provedor (m) |  | provedores | "O provedor". Names take an article: a OpenAI, a Anthropic, o Google, o OpenRouter, o Ollama. | fornecedor, prestador |
| model | modelo (m) |  | modelos | The AI model. A person's model answer is "exemplo de boa resposta", not "resposta modelo". |  |
| model identifier | identificador do modelo (m) | ID do modelo | identificadores de modelo | The exact technical name. "ID exato do modelo" is fine where English says exact ID. | nome do modelo, identificação |
| cloud | nuvem (f) |  |  | Group title "Nuvem". In a sentence "modelos na nuvem". | cloud, modelos de nuvem |
| local server | servidor local (m) |  | servidores locais | "Seu servidor local". |  |
| server address, endpoint | endereço do servidor / endpoint (m) |  | endpoints | Use the first one wherever people type or read it, "endpoint" only in the technical details. | ponto de extremidade, ponto final |
| API key | chave de API (f) |  | chaves de API | "Cole sua chave da OpenAI". A chave. | chave API, chave da API, API key |
| password store | cofre de senhas (m) |  | cofres de senhas | The store of the operating system. "O cofre de senhas está bloqueado". The proper names are Gerenciador de Credenciais do Windows and GNOME Keyring. | loja de senhas, armazém de senhas, gerenciador de senhas (another kind of program), chaveiro |
| request | solicitação (f) |  | solicitações | One call to the provider. English "call" is the same word. A solicitação é enviada, nunca "feita ao usuário". | requisição (common among developers, keep one word), pedido, chamada |
| Max requests, request cap | máximo de solicitações / limite de solicitações (m) | máx. de solicitações |  | Field label first, running text second. | solicitações máximas, teto |
| spending stop, stop after reported USD | parada por gasto / parar após gasto informado (USD) (f) | parar após (USD) |  | The run stops after the provider has reported this cost. It is checked after each request, so never call it a limit or a maximum. Keep "informado", it says that the figure comes from the provider. In running text of the manual: "gasto informado" and "valor definido em USD". | limite de gastos (that would be a hard limit), teto de gastos, orçamento máximo |
| charge, bill, billing | fazer uma cobrança / cobrar / cobrança (f) |  | cobranças | "O provedor pode fazer cobranças na sua conta", "Nada é cobrado", section title "Cobrança". A missing charge is "custo não informado". | carregar, faturar, débito, tarifa, taxa |
| limits | limites (m) |  | limites | Requests and spending. For what a comparison cannot tell, use "limitações": "Limitações desta comparação". |  |
| output token cap | limite de tokens de saída (m) | limite de saída |  | The largest length of one answer. | tampa, teto de tokens, tokens de saída máximos |
| token | token (m) |  | tokens | Masculine. Tokens de entrada, tokens de saída, tokens de raciocínio. | ficha, símbolo |
| retries | reenvios (m) |  | reenvios | Requests sent again after a failure: "Os reenvios contam para o limite de solicitações", "1 reenvio". Its own word, because "tentativa" already means a planned attempt. The manual says once "reenvios, isto é, novas tentativas após uma falha". | novas tentativas, tentativas, retentativas, repetições |
| timeout | tempo limite (m) |  | tempos limite | The setting: "Tempo limite (s)". In a sentence "tempo limite de 60 s". The status is "Tempo esgotado", see st_timeout. | timeout, tempo de espera, limite de tempo |
| temperature | temperatura (f) |  |  | How much a model varies its words. |  |
| top p | top p (m) |  |  | Not translated, masculine: o top p. Keep the spelling of the English string. | p superior |
| reasoning effort | esforço de raciocínio (m) |  |  | The values low, medium, high that are sent to the provider stay in English. | nível de pensamento, esforço de reflexão, força de raciocínio |
| seed | seed (f) |  | seeds | Feminine loan word: a seed, uma seed. "Seed das repetidas", "Seed das novas". Explain once as "o número que decide quais perguntas são geradas". In a narrow row label: "Seed repetidas", "Seed novas". | semente, o seed |
| preset, benchmark size (Quick, Standard, Thorough) | predefinição / tamanho do benchmark / Rápido / Normal / Aprofundado (f) |  | predefinições | On screen prefer "tamanho". Standard is "Normal", because "Padrão" would read as the default, and the default size is Quick. Thorough is not "Completo", which is a status. | Padrão (for Standard), Completo (for Thorough), preset, Minucioso |
| difficulty, level (easy, medium, hard, mixed) | dificuldade / nível / fácil / médio / difícil / misto (f) |  |  | Values agree with their noun: dificuldade mista, nível médio, 4 perguntas fáceis, 5 médias, 3 difíceis. | moderado, duro, mesclado |
| extra tasks (Written rubric, Rust submission, Multi-file repair) | perguntas extras (Texto avaliado por critérios, Programa em Rust, Reparo em vários arquivos) (f) |  |  | Optional kinds of question. "Perguntas extras · cada tipo acrescenta duas". The three names say what the model has to write, so not "Avaliação por critérios", which sounds as if the model did the grading. | tarefas extras, Rubrica escrita, Submissão em Rust, Correção em vários arquivos (looks like grading) |
| Rust submission | programa em Rust (m) |  | programas em Rust | Say what it is. "Executar programas em Rust só com limites do Docker verificados". | submissão, envio, entrega |
| advanced settings | configurações avançadas (f) |  | configurações avançadas | Section title "Configurações avançadas". | ajustes avançados, definições avançadas |
| settings | configurações (f) |  | configurações | Of the application and of a run. Feminine plural: "2 configurações diferentes". The singular is "configuração". | definições (European Portuguese), ajustes, opções |
| settings profile, saved model | perfil de configurações / modelo salvo (m) | perfil | perfis de configurações | "Perfil" alone is enough once the context is clear. | perfil de usuário |
| alias | apelido (m) |  | apelidos | A short name chosen by the user: "Apelido (opcional)". | alias, pseudônimo, codinome |
| save defaults | salvar como padrão |  |  | Keeps the form for next time. "Padrão" is reserved for default, never for the benchmark size. | salvar padrões, salvar predefinições |
| manual import | importação de respostas (f) | importação | importações de respostas | Name of the choice where the user collects the answers. The word "manual" is left out on purpose, since Manual is the handbook. Helper text: "Você coleta as respostas e as importa para receberem nota." | importação manual, importação do manual |
| answer sheet | folha de respostas (f) | folha | folhas de respostas | The file that the user fills in: "Preparar folha de respostas…", "a folha preenchida". | gabarito (that is the answer key), planilha (used for spreadsheet), cartão-resposta |
| private companion file | arquivo complementar privado (m) |  | arquivos complementares privados | The second file, with the expected answers, which is why it must stay private. Always keep the word "privado". The manual says once "arquivo complementar privado, com as respostas esperadas". | arquivo companheiro, arquivo acompanhante, gabarito |
| schedule | agendamento / agendar (m) |  | agendamentos | Noun and verb: "Iniciar agendamento", "Parar agendamento", "Agendar novas execuções". | programação, programar (also computer programming, which is a topic of questions), cronograma, horário |
| interval | intervalo (m) |  | intervalos | Time between scheduled runs. The statistical one always carries its percentage, so the two stay apart. | frequência, período |
| 95% interval, confidence interval | intervalo de 95% / intervalo de confiança de 95% (m) |  | intervalos de 95% | First form where the English says 95% interval, second one only where it says confidence interval. "Intervalo exploratório de 95%: de −12,0 a 3,5". The percentage keeps it apart from the time between runs. The word "exploratório" must stay. | intervalo de confiança where the English does not say confidence (on screen confiança reads as trust, which is stronger), margem de erro, 95% de certeza |
| compare, comparison | comparar / comparação (f) |  | comparações | Comparar com, never comparar a, in the interface. | comparativo, confrontar |
| comparable | comparável |  | comparáveis | "3 snapshots comparáveis". | compatível, equiparável |
| No clear change | Sem mudança clara |  |  | Verdict: the difference may be random variation. It is not proof that nothing changed. | Nenhuma mudança, não significativo, Inconclusivo |
| Change detected | Mudança detectada |  |  | Verdict: the difference is larger than random variation usually explains. It speaks of the score, never of the model. | Significativo, O modelo mudou, Mudança comprovada |
| chance, by chance alone | acaso / por puro acaso (m) |  |  | "Por puro acaso, uma divisão pelo menos tão desigual quanto esta aparece em 50% das vezes." | chance (means probability or opportunity), sorte, só por acaso (means by any chance) |
| exact test (McNemar), How sure is this? | teste exato (McNemar) (m) |  | testes exatos | Heading and column "Teste exato", in full "teste exato de McNemar". | teste preciso, prova exata |
| 5% threshold | limiar de 5% (m) |  | limiares | Label of a line in a chart. In the manual it may be explained as "nível de significância". | limite de 5%, significativo, corte |
| pp (percentage points) | pp (pontos percentuais) (m) |  |  | Written with a no-break space before the sign: −36,0 pp. In sentences: pontos percentuais. | %, pontos |
| answer map, every answer | mapa de respostas / todas as respostas (m) |  |  | Name first, title of the section second, in the order: answer map, every answer. One selects a symbol to "abrir a resposta". | mapa da resposta, cada resposta (as a title) |
| Changes by question | Mudanças por pergunta |  |  | Title of the map in a comparison. For one snapshot: Todas as respostas. |  |
| skill | habilidade (f) |  | habilidades | "Pontuação por habilidade". | competência, skill, capacidade |
| category, topic | categoria / assunto (f) |  | categorias | Topic is "assunto", because "tema" is the light or dark appearance. "Qualquer assunto". | tema (for topic), tópico |
| overview, analysis, details | Visão geral / Análise / Detalhes (f) |  |  | Names of tabs, with a capital only at the start. | Resumo, Panorama |
| latency | latência (f) |  |  | "Mediana 840 ms, p95 1.204 ms". Where there is room, helper text can say "tempo de resposta". | demora, atraso |
| report, export | relatório / exportar (m) |  | relatórios | "Exportar relatório", "Relatório do snapshot", "Relatório da comparação". | reporte, informe |
| aggregate only, aggregate results | só dados agregados / resultados agregados (m) | só agregados |  | Only totals, without prompts, answers or names. Because it is about privacy, helper text says exactly what is left out. | agregado apenas, resumido, anônimo |
| record | dados do arquivo (m) |  | dados do arquivo | Section title over kind, integrity and path: "Dados do arquivo". Use a v2 record becomes "Use um snapshot da versão 2". | registro (reads as a sign-up, a log or the Windows registry), recorde, gravação, ficha |
| integrity, SHA-256 verified, checksum | integridade / SHA-256 verificado / soma de verificação (f) |  |  | "Verificar" is for files. A file may have been "alterado", an answer "mudou". | checksum, validado, honestidade |
| recover offline | recuperar offline |  |  | Saves the answers of an interrupted run. No new request. | restaurar, resgatar |
| history, index | histórico / índice (m) |  |  | "Incluir histórico", "Reconstruir índice". | história, recompilar índice, indexar de novo |
| Complete | Completa |  | Completas | Feminine, because it describes "a resposta". The answer arrived in full. | Concluída, Completo |
| Missing | Ausente |  | Ausentes | No answer was recorded. It must not sound like wrong. In a sentence "respostas ausentes". | Perdida (used for missed runs), Faltante, Em falta, Errada |
| Timeout | Tempo esgotado (m) |  |  | Status. The setting is "tempo limite". | Timeout, Expirada, Tempo limite |
| Rate limited | Limite do provedor (m) |  |  | Says whose limit it was. Pair of "Limite da execução". Helper text: "O provedor recusou a solicitação por excesso de solicitações em pouco tempo." Never "limite de solicitações" here, that is the cap of the run. The manual may add once "rate limit". | Limite de taxa (taxa is also a fee in Brazil, misleading in an application about cost), Taxa limitada |
| Transport error | Erro de conexão (m) |  | Erros de conexão | The request failed on the way. Say connection, not transport. | Erro de transporte |
| Provider error | Erro do provedor (m) |  | Erros do provedor | The provider returned an error. | Erro de provedor, Falha do modelo |
| Refused | Recusa em responder (f) | Recusa | Recusas em responder | Do not name who refused: the application also uses this status when a filter of the provider blocked the answer. Explanation: “O provedor informou uma recusa”. | Recusada, Rejeitada, Negada, Recusa do modelo |
| Truncated | Truncada |  | Truncadas | Feminine, because it describes "a resposta". The word that developers use. Cut off at the output limit: "A resposta foi truncada no limite de tokens de saída". | Cortada, Interrompida, Incompleta |
| Over the limit | Limite da execução (m) |  |  | Not sent, because the run reached its own request or spending limit. Pair of "Limite do provedor". Where the English says spending limit, write "seu limite de solicitações ou sua parada por gasto". | Acima do limite, Excedida |
| Cancelled | Cancelada |  | Canceladas | Feminine, because it describes "a resposta". The run was stopped before this question. | Anulada |
| Interrupted | Interrompida |  | Interrompidas | Feminine, because it describes "a resposta". The run ended unexpectedly. Do not use it when a user or a limit stopped the run, that is "encerrada" or "parada". | Suspensa, Truncada |
| Not sent | Não enviada |  | Não enviadas | Feminine, because it describes "a resposta". Never sent, after an earlier failure. |  |
| Discarded | Descartada |  | Descartadas | Feminine, because it describes "a resposta". The answer repeated a credential. | Excluída, Rejeitada |
| Unconfirmed | Não confirmada |  | Não confirmadas | Feminine, because it describes "a resposta". The provider did not confirm that it is complete. | Incerta, Pendente |
| Invalid response | Resposta inválida (f) |  | Respostas inválidas | It could not be read as an answer. It does not mean a wrong answer. | Resposta errada |
| fixed (questions, benchmark) | fixo |  | fixos | Agrees with its noun: benchmark fixo, perguntas fixas. "Fixado" is pinned, another idea. | corrigido, fixado |
| rotating (variants, benchmark) | com variantes / variantes rotativas | com variantes | com variantes | Tag and benchmark: “Com variantes”, beside “Fixo”. The questions: “variantes rotativas”. Helper text says what happens: one variant repeats, another changes. | benchmark rotativo, giratório, rotacionado, aleatório |
| variant, version of a question | variante / variante de uma pergunta (f) |  | variantes | Always "variante" for a wording of a question, also where the English says version, because "Adicionar variante" and "Salvar nova versão" stand on the same page. "Escrever variantes de cada pergunta". | versão (of a question), variação (used for the change of a score) |
| version (of a benchmark or the app) | versão (f) |  | versões | Only a numbered edition of a benchmark or of the application. A wording of a question is "variante". | edição |
| draft | rascunho (m) |  | rascunhos | "Descartar rascunho". | esboço, minuta |
| credits, author, source | créditos / autor / fonte (m) |  |  | Who made it and where it comes from. Not the credits of a provider account, which are "saldo". | crédito (for points), origem |
| license, reuse terms | licença / termos de reutilização (f) |  | licenças | The label is always "Licença", the section "Créditos e licença". "Termos de reutilização" only where a sentence says reuse terms. | termos de reuso, condições de uso |
| validate | validar |  |  | Checks that a benchmark is well formed, not that its answers are right. | avaliar, conferir |
| preview | prévia / ver prévia (f) |  | prévias | "Validar e ver prévia", "Ver prévia das perguntas selecionadas". | pré-visualização, pré-visualizar, preview |
| explanation | explicação (f) |  | explicações | Why the answer is right. What a reviewer writes is "justificativa". |  |
| marketplace | marketplace (m) |  | marketplaces | Masculine loan word: "Explorar o marketplace", "no marketplace". Many people link it to buying, so the first text on the page should say that everything is free. | loja, mercado, feira |
| download, downloads | baixar / downloads (m) |  | downloads | Verb on the button "Baixar", noun for the count "Downloads". | descarregar, transferir (European Portuguese), download (as a button) |
| publish, publisher, published by | publicar / quem publica / publicado por |  |  | "Publicado por" works for any name and gender. | editora, editor, publicador |
| rating, stars, opinion (user review of a benchmark) | avaliação / avaliar / estrelas / opinião (f) |  | avaliações | "Sua avaliação", "Ainda não há avaliações", "Entrar para avaliar", "4,5 de 5". The text that a person writes about a benchmark is "comentário", see comment. "Nota" belongs to answers. | classificação, classificar (reads as ranking), nota, resenha, revisão |
| sign in, sign out, account | entrar / sair da conta / conta |  |  | "Entrar com o GitHub". Sign out is "Sair da conta", since "Sair" alone may close the application. | logar, fazer login, sair (alone), registrar-se |
| built in | incluído no aplicativo | incluído | incluídos no aplicativo | Agrees with its noun: "benchmark incluído", group title "Incluídos no aplicativo". The short form never beside a list with check boxes, where it reads as selected. | embutido, integrado, nativo, interno |
| offline | offline |  | offline | Invariable: exemplo offline, notas offline. | desconectado, fora de linha, sem conexão |
| example | exemplo (m) |  | exemplos | "Executar exemplo offline". Say once that it is a simulation. | amostra, demonstração |
| tour, first steps | tour / primeiros passos (m) |  | tours | "Fazer o tour", "Primeiros passos". At its end: "Tour concluído". | passeio, turnê, visita guiada |
| Tools | Ferramentas (f) |  |  | Name of a menu. |  |
| Manual | Manual (m) |  | manuais | Only the handbook: "Pesquisar no manual", "Ler o manual inteiro". As an adjective only beside a noun that cannot be the handbook: "Seleção ou edição manual". The provider Manual import is "Importação de respostas". | guia, manual do usuário (too long) |
| sidebar | barra lateral (f) |  | barras laterais | The bar on the left with the pages. | painel lateral (that is the panel on the right) |
| theme (System, Light, Dark) | tema (Sistema, Claro, Escuro) (m) |  | temas | "Tema claro", "Tema escuro", "Tema do sistema". For the topic of a question use "assunto". | aparência (used for the group title), modo |
| keyboard shortcuts | atalhos de teclado (m) |  |  | Section and menu title: "Atalhos de teclado". | teclas de atalho |
| data folder | pasta de dados (f) |  |  | "Pasta", never "diretório". | diretório de dados, pasta de arquivos |
| private | privado |  | privados | Agrees with its noun: arquivo privado, resposta esperada privada. | particular, confidencial, secreto |
| dismiss | fechar |  |  | Closes a message, nothing is lost. Close and dismiss share one word. | dispensar, ignorar, descartar (means losing work) |
| discard | descartar |  |  | Unsaved work is lost: "Descartar rascunho". See unsaved changes. | excluir (used for saved things), jogar fora, desfazer |
| cancel | cancelar |  |  | Leaves a dialog without doing anything. For a running schedule or run the button is "Parar". | anular, abortar |
| problem (something went wrong) | problema (m) |  | problemas | Something is wrong: "Corrija o problema acima para continuar". Free for this meaning, because questions in the editor are "perguntas". | erro (only for a status), questão |
| release, releases page | versão / página de versões |  |  |  |  |
| installer | instalador |  |  |  |  |
| Interpreting score changes, How sure is this? | Como interpretar as diferenças de pontuação |  |  | Title of the step in the tour and of the section in the manual. The table beside it has the title "Interpretação" (Interpretation, How to read this). | Pode ser acaso?, quanta certeza |
| report (a benchmark in the marketplace) | denunciar |  |  | Never the word for the HTML report. |  |
| review (the page before sending) | revisão |  |  | With its object where the review of an answer could be meant. |  |
| Highest rated, Best rated | Mais bem avaliados |  |  | A sort order by the average rating. | Mais bem classificados (reads as a ranking) |
| build from source | compilar a partir do código-fonte |  |  |  |  |
| Passwords and Keys | Senhas e chaves |  |  |  |  |
| checkpoint | arquivo de recuperação (m) |  |  | The file that lets a stopped run go on. |  |
| sandbox | sandbox (f) |  |  | Where the program of an answer runs. |  |
| subject | alvo (m) |  |  | What was tested: API, local model, simulation and so on. |  |
| refresh a list, read again | atualizar / carregando |  |  | "Lista atualizada há 5 min", "Carregando a lista…". | ler de novo, lendo a lista |
| Requested, Returned: request and response of a snapshot | Solicitação / Resposta |  |  | The pair that developer tools show. | O que foi solicitado, O que foi recebido |
| running | em execução |  |  | Of a schedule. A single run is "em andamento", because "esta execução em execução" repeats itself. |  |
| Stop after request | Parar após esta solicitação |  |  | Without «esta» it would mean at the request of somebody. |  |
| sign (in the answer map) | símbolo (m) |  | símbolos | The marks in the map of the answers: "Selecione um símbolo". Signs inside a text (punctuation) stay "sinais". | sinal (for the marks of the map) |
| hidden character | caractere invisível |  |  |  | caractere oculto |
| key of a provider with its name in braces | chave {provider} |  |  | Without a preposition, because the article (da OpenAI, do OpenRouter) follows the name. |  |
| grading method, How to check the reply | método de avaliação (m) |  | métodos de avaliação | Heading and field in the editor. The row "Grading" and the version of the automatic rules stay "Regras da nota". "Avaliação" alone is the rating in the marketplace. | Como verificar a resposta |
| Short answer, Exact text, JSON fields, Written answer | Resposta curta / Texto exato / Campos JSON / Texto livre |  |  | The four grading methods. On the page that begins a benchmark: "Respostas curtas", "Respostas em texto livre", "Respostas em JSON". | Eu reviso, respostas escritas |
| reference answer, A good answer to compare with | exemplo de boa resposta (m) |  | exemplos de boa resposta | Only for answers graded by criteria. Everywhere else the known right answer is "resposta esperada". | resposta de referência, resposta modelo |
| sample question, First question | exemplo de pergunta (m) |  | exemplos de pergunta | One question of a shared benchmark, shown before the download. | amostra, primeira pergunta |
| listing, How people find it | informações no marketplace (f) |  |  | Title, description, language and topics of a published benchmark. | listagem |
| comment on a benchmark | comentário (m) |  | comentários | The optional text of a rating: "Comentário (opcional)", "Excluir comentário…". | opinião, texto da avaliação |
| moderator | a moderação (f) |  |  | Without gender: "após a revisão pela moderação". | moderador, uma pessoa |
| caveats, Before you conclude | ressalvas (f) |  | ressalvas | Title over the notes on a comparison. "Limitações desta comparação" is another section. | Antes de tirar conclusões, advertências |
| Evidence for one answer | Dados de uma resposta |  |  | Question, expected answer, both answers and the reasons for lost points. | evidências |
| startup page, First page | página inicial (f) |  |  | Setting for the page shown when Modelshot opens. | primeira página |
| restore window size, Remember the window | restaurar tamanho da janela |  |  | Setting. | lembrar |
| unsaved changes | alterações não salvas (f) |  | alterações não salvas | "Descartar alterações não salvas?" | Sair sem salvar? |
| This cannot be undone | Esta ação não pode ser desfeita |  |  | The same sentence after every question before a deletion. | Não pode ser recuperado |
| view, Read | ver |  |  | Buttons that show something: "Ver respostas", "Ver mudanças", "Ver todas as perguntas". "Ler" is only for the manual and the terms. | ler (for answers and questions) |
| Import from a spreadsheet | importar de uma planilha |  |  | Page title. The entry that leads there is "Colar perguntas de uma planilha". | Perguntas de uma planilha |
| cloud provider | provedor na nuvem (m) |  | provedores na nuvem | "Provedores na nuvem exigem uma chave de API". | provedor hospedado |
