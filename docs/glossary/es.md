# Spanish

Part of the [glossary of Modelshot](README.md).

## Rules

- Buttons, menu entries and links in the infinitive: Guardar, Exportar informe…. Hints and instructions speak to the person in the imperative with tú: Pega tu clave, Elige un modelo.
- Labels and buttons drop the article (Crear instantánea, Descartar borrador). Full sentences keep it (Primero crea una instantánea).
- Sentence case everywhere: only the first word and names take a capital. Months, days, languages and column names inside a sentence are in lower case. No final point in buttons, labels and titles.
- Agreement: instantánea, respuesta, pregunta, solicitud, puntuación and ejecución are feminine; benchmark, prompt, token, modelo and ajuste are masculine. A tag agrees with the thing it stands beside, so a snapshot is Simulada and a benchmark is Fijo.
- What has just happened goes in the present perfect, as people speak in Spain: ha cambiado, se ha guardado, ha bajado. The simple past only with a finished time: la cuenta que creaste en 2024.
- Four verbs that must not be mixed: revisar (the plan, before sending), volver a comprobar (ask the model again), calificar (give points), evaluar (a person or the judge model decides). A moderator who looks at a benchmark before it is published also does «revisar». The noun comprobación is only the recheck. What the application checks is verificar. An order to the person may use the everyday verb: Comprueba la conexión a internet. Valoración is only for the marketplace.
- A sentence that says what a control does does not begin with a verb in the third person, which reads like an order: «Se guardan estos valores…», or «Este perfil establece…», not «Guarda estos valores…». The hint of a button may also use the infinitive: «Volver a leer la carpeta de la biblioteca.» An instruction in the manual stays in the imperative: «Indica cuántas veces se ejecutará el benchmark.»
- Permission and money: may is «puede», never «podría» or «va a». Keep both halves of «Autorizo el envío… y el pago…». Amounts are written 5 USD, not USD 5. Coste, not costo.
- Statistics: never write «significativo», «demuestra» or «el modelo ha cambiado» where the English only says detected, not clear or exploratory.
- Open and close question and exclamation marks (¿…?, ¡…!), also in short titles: ¿Cerrar Modelshot? Avoid exclamation marks.
- Words of Spain: archivo, ordenador, añadir, ratón, coste. Not fichero, computadora, agregar, mouse, costo. Avoid usted.
- People have the usual short noun: autor, evaluador, moderador, la comunidad. Not a long phrase such as «quien lo ha escrito», which the editorial review of December 2026 asked to remove. No @, x or slashes.
- Leave out the pronoun and the possessive when they are clear, and prefer «se» to a long passive: No se envía nada, not Nada es enviado. Two negations share one verb phrase: No se envía ni se cobra nada.
- A label is a noun phrase, not half a sentence: Origen de las preguntas, Método de calificación, Motivo de la puntuación. Not De dónde vienen las preguntas, Por qué esta puntuación.
- A program does not know, forget, look or wait. Say what happens: la clave se pierde al cerrar Modelshot, 3 respuestas pendientes de tu evaluación. Loading is «Cargando…», not «Leyendo…» or «Pidiendo…».
- A no-break space (U+00A0) between a number and its unit: 840 ms, 3 h, −36,0 pp, 5 USD.

## Signs, numbers and dates

- Quotation marks: «…», and “…” inside them. Names of buttons in running text go between «». No straight quotes, except in JSON, code and commands.
- Ellipsis: … (one character, no space before it: Importar respuestas…)
- Percent: 66,7 % (decimal comma, no-break space U+00A0 before the sign; the RAE asks for the space: https://www.rae.es/dpd/porcentajes)
- Numbers: 1204 (no separator with four digits). From five digits, a point: 12.045. Decimals with a comma: 4,5. Negative numbers with the minus sign −. This is what es-ES gives in Unicode CLDR (checked with Node). The academic rule is a space for thousands, but software and the INE use the point (the INE also with four digits: 2.703).
- Dates: 22 dic 2026, 14:05 (no «de», no point after the month, 24-hour clock)
- Months: ene, feb, mar, abr, may, jun, jul, ago, sept, oct, nov, dic
- Time ago: hace 3 h, hace 2 días, hace 5 min, Ahora mismo. One day: hace 1 día. In lower case inside a sentence, with capital at the start of a label.
- Keys: Ctrl, Mayús, Esc, Intro, Tab, Espacio. Also Alt, Supr, Retroceso, Inicio, Fin, Re Pág, Av Pág, and «rueda del ratón».
- Plural: Singular only with exactly 1. Plural with 0 and with 1,5: 0 respuestas, 1 respuesta, 1,5 segundos.

## Terms

| English | Term | Short form | Plural | Notes | Avoid |
| --- | --- | --- | --- | --- | --- |
| snapshot | instantánea (f) |  | instantáneas | The saved run. Feminine, so tags and participles that describe it are feminine (Parcial, Simulada, fijada, guardada). Plain word that also evokes a photo of one moment, which is the right idea. | captura (reads as a screenshot), snapshot (opaque for non-programmers), copia, foto |
| capture (a snapshot) | crear (una instantánea) |  |  | The main button: «Crear instantánea», without article. Page title for New snapshot: «Nueva instantánea». The row label Captured is «Creada». | capturar, captar, hacer una captura |
| take a snapshot | crear una instantánea |  |  | Same verb as the button on purpose, so that the text names what the person sees. With article in running text: «Primero crea una instantánea». | tomar una instantánea (correct, but a second verb for the same button), sacar una instantánea |
| baseline | referencia (f) |  |  | The snapshot the others are compared with. In full, where needed: «instantánea de referencia». Always feminine: «compararla con la referencia». Never use «referencia» for the correct answer of a question: that is «solución». | línea base (jargon, unclear without the manual), base, punto de partida, control |
| pin, unpin | fijar / dejar de fijar |  |  | «Fijar como referencia» is also ordinary Spanish for setting something as the reference, so it works with the bookmark icon. Participle: «Referencia fijada». | anclar (Windows taskbar word), marcar (vague), clavar, desanclar |
| latest | última (f) |  |  | The snapshot that is compared with the baseline. Feminine, because it agrees with instantánea: «De la referencia a la última». As a label: «Última». | último, más reciente (too long beside Referencia), actual |
| recheck | volver a comprobar / comprobación (f) | Comprobar | comprobaciones | Verb on buttons («Volver a comprobar»), noun for the kind of a snapshot and in sentences («en cada comprobación»). On a schedule the word is «ejecución»: «Programar nuevas ejecuciones», «Ejecución programada», because «programar comprobaciones» does not say that the model is asked again. It asks the model again. Keep apart from «volver a calificar» (regrade), which asks nobody. The noun «comprobación» is only for this: automatic check is «Calificación automática» and checksum is «suma de verificación». The short form only beside an icon or a text that explains it. | programar comprobaciones, recomprobar, repetir (belongs to the repeated questions), reevaluar, revisar, verificar |
| Replay | Repetidas (f) |  | always plural, agrees with preguntas | Short label over the percentage: «Repetidas 66,7 %». In a sentence it is a normal adjective in lower case: «2 de 6 preguntas repetidas». As a score: «la puntuación de las repetidas» beside the figure. A heading of the manual names the questions: «Puntuación de las preguntas repetidas». Files and the command line keep Replay. | Reproducción, Replay (on screen), Repetición, Duplicadas |
| Fresh | Nuevas (f) |  | always plural, agrees with preguntas | Short label over the percentage: «Nuevas 83,3 %». In a sentence: «las preguntas nuevas». Never use «nueva» loosely for something else near these labels. Files and the command line keep Fresh. | Frescas, Recientes, Inéditas, Fresh (on screen) |
| track | grupo (m) |  |  | Row or column label whose values are «Repetidas» and «Nuevas»: «Grupo: Repetidas». Changes by task group is «Cambios por tipo de pregunta», so that «grupo» keeps this one meaning. | pista, vía, seguimiento, rastrear |
| run | ejecución (f) |  | ejecuciones | The pass through the questions while it goes on. Once saved, always «instantánea». «Esta ejecución», «Quedan 3 ejecuciones». | carrera, corrida, pasada, prueba (used for the statistical test) |
| run (a benchmark, submissions, the example) | ejecutar |  |  | For the example, a benchmark and Rust programs. «Ejecutar ejemplo sin conexión». | correr, lanzar, hacer funcionar |
| benchmark | benchmark (m) |  | benchmarks | Masculine loan word, no italics on screen: «el benchmark», «un benchmark propio». The first text a beginner reads should explain it: «una lista de preguntas con sus respuestas». | punto de referencia (collides with the baseline), prueba de referencia, evaluación comparativa, comparativa, banco de pruebas |
| pack | archivo de benchmark (m) | benchmark | archivos de benchmark | A benchmark as one file. Where the sentence already speaks of files, «benchmark» alone is enough: «Importar benchmark…». Legacy pack: «Archivo de benchmark en formato antiguo». | pack, paquete (a second name for the same thing), lote |
| library | biblioteca (f) |  |  | «Tu biblioteca», «Añadir a la biblioteca». | librería (false friend, a bookshop), colección |
| collection | benchmark (m) |  | benchmarks | Older English word for the user's own benchmark. One thing, one name: «Nuevo benchmark». New rotating collection: «Nuevo benchmark con variantes». | colección, recopilación, conjunto |
| question | pregunta (f) |  |  | What the model is asked. Also covers task and problem of the editor. | cuestión, consulta |
| task | pregunta (f) |  |  | Same word as question, nothing is lost: «Intentos por pregunta», «Variación dentro de cada pregunta». Only exception: Extra tasks, see extra_tasks. | tarea (only in extra_tasks), ejercicio |
| problem | pregunta (f) |  |  | In the benchmark editor. «Añadir pregunta», «30 preguntas». This leaves «problema» free for things that go wrong. | problema, ejercicio, ítem |
| answer | respuesta (f) |  |  | Feminine: «respuestas que han cambiado», «respuestas que faltan». One word for answer, response and reply. | contestación, réplica |
| response | respuesta (f) |  |  | Same word as answer. If raw text must be told apart: «texto de la respuesta». «Metadatos de la respuesta». | réplica, contestación |
| reply | respuesta / responder (f) |  |  | Same word as answer. «Toda la respuesta debe ser este texto». | réplica, replicar |
| attempt | intento (m) |  |  | «Intentos por pregunta», «intento 2». Different from «reintento» (a request repeated after a failure). | tentativa, prueba, repetición |
| prompt | prompt (m) |  | prompts | Masculine loan word: «el prompt», «estos prompts». Use it where the English says prompt, above all in permission texts, because it is more than the question. No italics on screen. | indicación, instrucción, petición (used by Google and AWS, reads as a request), aviso |
| system prompt | prompt del sistema (m) |  | prompts del sistema | «Sin prompt del sistema», «Incluir un prompt del sistema». | prompt de sistema, indicador del sistema, mensaje del sistema |
| score | puntuación (f) |  | puntuaciones | The percentage. «Ha bajado de puntuación» (scored lower), «ha subido de puntuación» (scored higher), «sin puntuación». Keep apart from «calificación» (points of one answer). | nota (a school mark), marcador, resultado, puntaje (Latin America) |
| full credit | puntuación máxima (f) | Máxima |  | «Las 12 respuestas han obtenido la puntuación máxima». Below full credit: «Por debajo del máximo». Gained or lost: «alcanza / pierde la puntuación máxima». | crédito completo, crédito total, pleno |
| grade | calificación (f) | calif. | calificaciones | The result of one answer: points per criterion. «Sin calificación», «ha perdido la calificación». Never for the marketplace (that is «valoración»). | grado, nota, puntuación (that is the percentage) |
| to grade, grading, graded, ungraded | calificar / calificación / calificada / sin calificar |  |  | «5/6 calificadas». «Sin calificar» means no points could be given; next to it, never suggest an error. The participle agrees with respuesta. Newly graded: «Ahora calificada». Newly ungraded: «Ahora sin calificar». | corregir (also means to fix, and is used for that), no calificada, evaluar (a judgment by a person or a model), graduar |
| graded coverage | cobertura de respuestas calificadas (f) | cobertura |  | How many planned answers have a grade. In the warnings: «Cobertura parcial. Las respuestas que faltan pueden sesgar la comparación». | alcance, cubrimiento, porcentaje de aciertos |
| partial | Parcial |  |  | Tag beside a snapshot and at the start of a line: «Parcial, 5/6 calificadas». Same form for both genders. | Incompleta (looks like a failure of the file), Parcialmente |
| simulated, simulation | Simulada / simulación (f) |  | simulaciones | The tag agrees with instantánea. Scripted answers: «respuestas predefinidas». | respuestas preparadas de antemano (wordy), Simulado (as a tag of a snapshot), Falsa, De prueba, Demo |
| criterion, criteria | criterio / criterios (m) |  | criterios | One rule worth one point. «Añadir criterio», «Quitar criterio», «{n} criterios más han perdido puntos». The heading over the list is «Criterios». | requisito, estándar, punto (a point of the score) |
| rubric, written rubric | criterios de evaluación / evaluación por criterios (m / f) |  |  | First form: the set of criteria. Second form: the way of grading (Written review). As an extra task (Written rubric) say «Texto evaluado por criterios». The manual may add «rúbrica» once in brackets for teachers and engineers. | rúbrica on a button or label (it is also the flourish of a signature), rúbrica escrita, texto con rúbrica, baremo, pauta |
| expected answer | respuesta esperada (f) |  | respuestas esperadas | What the results page shows beside the answer of the model. | respuesta prevista, respuesta anticipada |
| reference | solución (f) |  | soluciones | The correct answer as the author writes it: «Solución (privada durante la ejecución)», not «durante la evaluación», because «evaluación» is what a person or the judge model does. Chosen because «referencia» is the baseline. The new editor says Correct answer: «Respuesta correcta». | referencia, respuesta de referencia (used by OpenAI, but collides with the baseline), respuesta modelo (model is the AI) |
| exact match | coincidencia exacta (f) |  | coincidencias exactas | Reason beside a grade. The grading method is «Texto exacto». | igualdad exacta, emparejamiento exacto |
| format-only miss | fallo solo de formato (m) | Solo formato | fallos solo de formato | «1 fallo solo de formato», «2 fallos solo de formato». Tag: «Solo formato». The content was right. | error de formato (sounds like a broken file), pérdida de formato, fallo formal |
| unclear answer | respuesta poco clara (f) | Poco clara | respuestas poco claras | «1 poco clara», «2 poco claras». The reply gives no single final answer, so it is not counted as right. | respuesta ambigua (a reply without any answer is not ambiguous), confusa |
| regrade (offline) | volver a calificar (sin conexión) | Volver a calificar |  | Button: «Volver a calificar sin conexión». Nothing is asked again. Never shorten to «recalificar». | recalificar (in Spain, to rezone land), reevaluar, volver a corregir, volver a comprobar (that is recheck) |
| grader | reglas de calificación (f) | Reglas | always plural | Row label whose value is a version name. In the narrow comparison table: «Reglas». | calificador, corrector (a spelling checker), evaluador (a person here) |
| AI judge, to judge | modelo juez / evaluar (m) | Juez | modelos juez | The model: «modelo juez», row label «Juez». What a person does: «Evaluar esta respuesta», «Por evaluar» (To judge), «pendientes de tu evaluación». The result is a «veredicto». | juzgar (harsh for a person's work), juez IA, árbitro, juicio |
| review an answer, human review, reviewer | evaluar una respuesta / evaluación humana / evaluador (f) |  | evaluaciones | Same verb as judging by hand, because it is the same act. «Guardar evaluación». The field Reviewer name is «Nombre del evaluador». Never «revisar», which is kept for looking over the plan. | quien evalúa, revisar una respuesta, revisión humana, revisor, reseña, valorar |
| evidence | justificación (f) |  | justificaciones | The reasons a person writes: «Justificación (obligatoria)». In the export dialog, Full evidence is «Datos completos», the opposite of «Solo datos agregados». | evidencia (calque, and vague), pruebas (collides with the statistical test), evidencias |
| deterministic | determinista |  |  | «Determinista. La misma respuesta recibe siempre la misma puntuación». Same form for both genders. | determinístico (Latin America), determinado |
| review (a snapshot or schedule before sending) | revisar |  |  | Look over the plan before sending: «Revisar instantánea», «Revisar programación», «Revisar preguntas». Also what a moderator does before a benchmark is published. Never for grading. | evaluar, comprobar (that is recheck), reseñar |
| authorize | autorizar |  |  | Permission texts start with «Autorizo el envío de… y el pago de…», which covers both acts, exactly like the English. Button: «Autorizar». | aceptar, permitir, aprobar, acepto (softer than the English) |
| provider | proveedor (m) |  | proveedores | Service or program that runs the model. «Error del proveedor». | suministrador, prestador |
| model | modelo (m) |  |  | Only for the AI model. Do not use «modelo» for a template or a sample answer. | motor |
| model identifier | identificador del modelo (m) | ID del modelo | identificadores de modelo | «Introduce un identificador de modelo para continuar». The short ID stays «ID». | nombre del modelo (another field), identificación |
| cloud | nube (f) |  |  | Group title: «En la nube». «Los modelos en la nube necesitan una clave de API». | cloud, online |
| local server | servidor local (m) |  | servidores locales | «Tu servidor local». | servidor propio, localhost |
| server address, endpoint | dirección del servidor / endpoint (f) |  | direcciones / endpoints | Prefer «Dirección del servidor» for the field people fill in. Keep «Endpoint» (masculine) only where the English shows it as a technical row. | punto final, punto de conexión (Microsoft only), extremo |
| API key | clave de API (f) | clave | claves de API | After the first mention simply «clave»: «Pega tu clave de OpenAI». | llave, clave API, API key, contraseña |
| password store | almacén de contraseñas (m) |  | almacenes de contraseñas | Windows calls its own one «Administrador de credenciales». GNOME Keyring keeps its name. | tienda de contraseñas, gestor de contraseñas (another kind of program), llavero |
| request | solicitud (f) |  | solicitudes | One call to the provider. Call in cost texts is the same word. Feminine: «solicitudes restantes» (not yet sent), «solicitud en curso» (in flight). Never «pendientes», which can mean both. | petición (Google and AWS use it for prompt), consulta, llamada |
| Max requests, request cap | máximo de solicitudes / límite de solicitudes (m) | Máx. solicitudes |  | Field: «Máximo de solicitudes». In sentences: «el límite de solicitudes», «sin límite de solicitudes». | peticiones máximas, tope de peticiones |
| spending stop, stop after reported USD | parada por gasto / detener al llegar a este coste comunicado (USD) (f) | Detener al llegar a (USD) | paradas por gasto | It stops after the provider has reported the cost, so it is not a ceiling and must not sound like one. Reported is «comunicado por el proveedor»: «Coste comunicado: 0,02 USD (parcial)», «No comunicado». Where one English text says spending limit (Over the limit), still write «parada por gasto». In running text of the manual: «umbral de gasto comunicado», never «límite de gasto». | límite de gasto, tope de gasto, gasto máximo, presupuesto, USD notificados |
| charge, bill, billing | hacer un cargo / cobrar / facturación (m) |  | cargos | «El proveedor puede hacer cargos en tu cuenta». Nothing is billed: «no se cobra nada». Billing as a label: «Facturación». Reported cost is «coste», not «costo». | cargar en tu cuenta (reads as upload), costo, te cobrará (stronger than may) |
| limits | límites / limitaciones (de una comparación) (m) |  | always plural | For requests and spending. For what a comparison cannot tell use «Limitaciones de esta comparación». | topes, restricciones |
| output token cap | límite de tokens de salida (m) | Límite de salida |  | Largest length of one answer. «Se ha cortado al llegar al límite de salida». | tope de tokens, tokens máximos, capa |
| token | token (m) |  | tokens | Masculine loan word. «Tokens de entrada», «tokens de salida», «tokens de razonamiento». | ficha, símbolo, componente léxico |
| retries | reintentos (m) |  |  | Requests repeated after a failure. «1 reintento», «reintentos usados». Different from «intentos» (attempts). | repeticiones, intentos |
| timeout | tiempo de espera (m) |  | tiempos de espera | The setting: «Tiempo de espera (s)». The status is «Tiempo agotado». | timeout, tiempo límite, caducidad |
| temperature | temperatura (f) |  |  | Setting name. Numbers with comma on screen: 0,7. | creatividad |
| top p | top p (m) |  |  | Never translated, lower case inside a sentence, «Top p» as a label. | p superior, máximo p |
| reasoning effort | esfuerzo de razonamiento (m) | Razonamiento |  | The setting keeps its values as the provider writes them (low, medium, high). | nivel de razonamiento, intensidad, esfuerzo para razonar |
| seed | semilla (f) |  |  | «Semilla de las repetidas», «Semilla de las nuevas». As an explanation: the number that decides which questions are generated. | seed, germen, simiente |
| preset, benchmark size (Quick, Standard, Thorough) | tamaño predefinido / tamaño del benchmark (Rápido, Estándar, Exhaustivo) (m) | tamaño | tamaños predefinidos | The names agree with tamaño, masculine. Preset and size share the word «tamaño». | preajuste (unclear), Completo (reads as finished), Minucioso, preset |
| difficulty, level (easy, medium, hard, mixed) | dificultad / nivel (fácil, media, difícil, mixta) (f) |  | dificultades / niveles | The adjectives agree with dificultad or pregunta, both feminine: «5 fáciles, 3 medias, 2 difíciles». After «nivel» use the masculine: «nivel medio», «nivel 2». | complicada, duro, mezclada |
| extra tasks (Written rubric, Rust submission, Multi-file repair) | tareas adicionales (Texto evaluado por criterios, Programa en Rust, Reparación de varios archivos) (f) |  | always plural | The only place where task is «tarea»: it is a kind of work that adds questions. «Tareas adicionales · cada una añade dos preguntas». | preguntas extra (makes no sense with adds two questions), deberes, reparación multiarchivo |
| Rust submission | programa en Rust (m) |  | programas en Rust | What the model writes. «Ejecutar los programas en Rust solo con límites de Docker verificados». | envío (sending is something else here), entrega, presentación, sumisión |
| advanced settings | ajustes avanzados (m) |  | always plural | Heading and link. | configuración avanzada (keep one word for settings), opciones avanzadas |
| settings | ajustes (m) |  | ajustes | Name of the page and count noun: «Hay 2 ajustes distintos entre las dos ejecuciones». «Configuración» cannot be counted, so it is only for Model and configuration. | configuraciones, preferencias, parámetros, seteos |
| settings profile, saved model | perfil de ajustes / modelo guardado (m) | perfil | perfiles de ajustes / modelos guardados | «Guardar como perfil…», «Modelos guardados». | plantilla, modelo salvado |
| alias | alias (m) |  | alias | A short name of the user's own. Same form in the plural. | apodo, mote |
| save defaults | guardar como valores predeterminados | Guardar como predeterminado |  | Button. In sentences: «los valores predeterminados». | guardar defectos, por defecto (accepted, but keep one form), salvar |
| manual import | importación de respuestas (f) | importación | importaciones de respuestas | Same words as the button «Importar respuestas…». What is done by hand is collecting the answers, not importing them, so the helper text says it: «Tú recoges las respuestas y las importas para calificarlas». Never «manual», which is the handbook. | importación a mano (nobody says it, and the import is not done by hand), importación manual, importación del manual |
| answer sheet | hoja de respuestas (f) |  | hojas de respuestas | The usual word in Spanish exams. «Preparar hoja de respuestas…». | plantilla, ficha de respuestas, planilla |
| private companion file | archivo privado de soluciones (m) |  | archivos privados de soluciones | Says what is inside, so the person knows why it must stay private. The file name .private.json is not translated. | archivo compañero, archivo acompañante, archivo adjunto |
| schedule | programación / programar (f) |  | programaciones | Schedule rechecks is «Programar nuevas ejecuciones». «Iniciar programación», «Detener programación». The heading Timing is «Periodicidad». Where the subject of a question is coding, say «código», never «programación», so that the two do not meet. | horario, calendario, agenda, planificación (sounds like the plan of one run) |
| interval | intervalo (m) |  |  | The time between scheduled runs. Alone, without a percentage, it always means time. | frecuencia (30m is a time, not a frequency), lapso, periodo |
| 95% interval, confidence interval | intervalo del 95 % / intervalo de confianza (m) |  | intervalos del 95 % | Always with the percentage, which keeps it apart from the time. «Intervalo exploratorio del 95 %: de −60,0 a −12,0». In the manual: «intervalo de confianza del 95 %». | margen de error, rango, intervalo de confidencia |
| compare, comparison | comparar / comparación (f) |  | comparaciones | «Comparar instantáneas», «Informe de comparación». Self-comparison: «La misma instantánea en los dos lados». | comparativa, contrastar, cotejar |
| comparable | comparable |  |  | «{n} instantáneas comparables». | equiparable, compatible |
| No clear change | Sin cambio claro |  |  | Verdict: the difference could be random variation. It is not proof that nothing changed. | No concluyente, Sin cambios, No significativo, Sin resultado |
| Change detected | Cambio detectado |  |  | Verdict: the difference is larger than random variation usually explains. It speaks of the score, never of the model. | Significativo, El modelo ha cambiado, Cambio demostrado |
| chance, by chance alone, random variation | azar / solo por azar / variación aleatoria (m / f) |  |  | «Solo por azar, un reparto al menos tan desigual como este aparece el 50 % de las veces». | casualidad (a coincidence), suerte, oportunidad, posibilidad |
| exact test (McNemar), How sure is this? | prueba exacta (de McNemar) (f) |  | pruebas exactas | «Prueba exacta de McNemar». Heading and column label: «Prueba exacta». Do not use «prueba» for anything else on the results page. | test exacto (also right, but keep one form), examen exacto, ensayo |
| 5% threshold | umbral del 5 % (m) |  | umbrales | «Umbral» also for the USD threshold: «El umbral en USD se aplica a toda la programación». | límite del 5 %, corte, nivel |
| pp (percentage points) | pp (puntos porcentuales) (m) |  | pp | After the number with a no-break space: «−36,0 pp». In sentences write «puntos porcentuales». | %, p.p., ptos. |
| answer map, every answer | mapa de respuestas / todas las respuestas (m) |  | mapas de respuestas | Section title: «Todas las respuestas». Name of the grid in the tour and the help: «Mapa de respuestas». | cada respuesta, plano, cuadrícula |
| Changes by question | Cambios por pregunta |  |  | Title of the map in a comparison. For one snapshot: «Todas las respuestas». |  |
| skill | habilidad (f) |  | habilidades | «Puntuación por habilidad». The names of the skills in the data are not translated. | destreza, capacidad, competencia, skill |
| category, topic | categoría / tema (f / m) |  | categorías / temas | «Cualquier tema». Two labels of the same idea, keep each where the English has it. | tópico (false friend, a cliché), materia |
| overview, analysis, details | Resumen / Análisis / Detalles (m) |  |  | Names of the three tabs, with capital. | Vista general, Descripción general, Visión general |
| latency | latencia (f) |  |  | «Latencia: mediana 840 ms, p95 1204 ms». In plain text: «lo que tarda una respuesta». | retraso, demora |
| report, export | informe / exportar (m) |  | informes | «Exportar informe». Report a problem in the marketplace is another idea: «Avisar de un problema…». | reporte (Latin America), reportar, memoria |
| aggregate only, aggregate results | solo datos agregados / resultados agregados (m) | Solo agregados | always plural | Option of the export: no prompts, answers or names. The opposite is «Datos completos». | solo totales (scores by skill are not totals), agregado solo, datos añadidos |
| record | datos del archivo (m) |  | datos del archivo | Section title over kind, integrity and path. Use a v2 record becomes «Usa una instantánea de la versión 2». | registro (reads as a log or a sign-up), récord, grabación, ficha |
| integrity, SHA-256 verified, checksum | integridad / SHA-256 verificado / suma de verificación (f) |  |  | Row label «Integridad». «Este archivo no tiene suma de verificación propia». Same root as «verificado», and it leaves «comprobación» to the recheck. | suma de comprobación (Microsoft's word, but «comprobación» is the recheck here), integridad comprobada, checksum, hash |
| recover offline | recuperar sin conexión | Recuperar |  | Saves the answers of an interrupted run, sends nothing. | restaurar, rescatar, recobrar |
| history, index | historial / índice (m) |  | historiales / índices | «Reconstruir índice», «Incluir historial». | historia, lista histórica |
| Complete | Completa (f) |  | Completas | All statuses are feminine: they agree with respuesta, solicitud and pregunta. | Completado, Terminada |
| Missing | Sin respuesta |  | Sin respuesta | No answer was recorded. In sentences: «respuestas que faltan». It never means wrong. No response on the answers page is the same label. | Falta (alone it also means a mistake, as in falta de ortografía), Perdida, Ausente, Omitida, Fallo |
| Timeout | Tiempo agotado (m) |  |  | The model did not answer in time. The setting is «Tiempo de espera». | Timeout, Caducada, Fuera de tiempo |
| Rate limited | Límite del proveedor (m) |  |  | The provider turned the request away because of too many requests in a short time. Pair of «Límite de la ejecución». In the explanation: «por su límite de frecuencia». | Límite de velocidad, Límite de tasa, Tasa limitada, Límite alcanzado, Límite de frecuencia (as the status) |
| Transport error | Error de conexión (m) |  | Errores de conexión | The request failed on the way. | Error de transporte, Error de envío |
| Provider error | Error del proveedor (m) |  | Errores del proveedor | The provider returned an error. | Error de proveedor, Fallo del servidor |
| Refused | Negativa a responder (f) | Negativa | Negativas a responder | Do not name who refused: the application also uses this status when a filter of the provider blocked the answer. Explanation: «El proveedor ha comunicado una negativa». «Rechazada» alone would look like the request was turned away. | Rechazada, Denegada, Negativa del modelo |
| Truncated | Cortada (f) |  | Cortadas | Cut off at the output limit. | Truncada (technical), Recortada, Interrumpida |
| Over the limit | Límite de la ejecución (m) |  |  | Not sent, because the run reached its own limit. Pair of «Límite del proveedor». Where the English says spending limit, write «su límite de solicitudes o su parada por gasto». | Límite alcanzado (of whom? The one of the provider has been reached too), Por encima del límite, Límite superado, Sobre el límite |
| Cancelled | Cancelada (f) |  | Canceladas | The person stopped the run before this question. | Anulada, Detenida |
| Interrupted | Interrumpida (f) |  | Interrumpidas | The run ended unexpectedly before the answer was saved. | Cancelada, Cortada |
| Not sent | No enviada (f) |  | No enviadas | Never sent, after an earlier failure. | Sin enviar (sounds pending), No mandada |
| Discarded | Descartada (f) |  | Descartadas | The reply repeated a credential and was thrown away. | Desechada, Eliminada |
| Unconfirmed | Sin confirmar |  |  | The provider did not confirm that the answer is complete. | Inconfirmada, Dudosa |
| Invalid response | Respuesta no válida (f) |  | Respuestas no válidas | The reply could not be read as an answer. It says nothing about right or wrong. | Respuesta inválida, Respuesta incorrecta |
| fixed (questions, benchmark) | fijo / fijas (m) |  | fijos / fijas | Agrees with its noun: «benchmark fijo», «preguntas fijas». Tag of a benchmark: «Fijo». Do not confuse with «fijada» (pinned). | fijado, estático, constante |
| rotating (variants, benchmark) | con variantes / variantes rotativas (m) | con variantes | con variantes | Tag and benchmark: «Con variantes», beside «Fijo». The questions: «variantes rotativas». «Benchmark rotativo» does not say what rotates. | benchmark rotativo, rotatorio, giratorio, cambiante |
| variant, version of a question | variante / variante de una pregunta (f) |  | variantes | Always «variante» for a wording of a question, also where the English says version, so that «versión» is only a numbered edition. «Escribir variantes de cada pregunta». | versión (of a question), variación, variedad |
| version (of a benchmark or the app) | versión (f) |  | versiones | Numbered edition of a benchmark or of the application. «Guardar como versión nueva». | edición, revisión |
| draft | borrador (m) |  | borradores | «Descartar borrador». | esbozo, draft |
| credits, author, source | créditos / autor / fuente (m / m / f) |  | créditos / autores / fuentes | «Autor», «Autor anterior», «El autor no ha dado ninguna explicación». «Autoría» only for authorship: «Comprueba aparte la autoría», «si reconoce la autoría». | quien lo ha escrito, Autoría as a label, fuente original, autor/a |
| license, reuse terms | licencia (f) |  | licencias | Field and heading: «Licencia», «Créditos y licencia». Also where a message still says reuse terms. «Condiciones» only for the terms of a marketplace, for what a license asks for and for earlier terms: «condiciones anteriores». | condiciones de reutilización, términos de reutilización (calque), permiso |
| validate | validar |  |  | «Validar y previsualizar». Verify a file is «verificar». | comprobar (that is recheck), verificar (files and checksums) |
| preview | vista previa / previsualizar (f) |  | vistas previas | Noun and verb. «Previsualizar las preguntas seleccionadas». | preview, previa, avance |
| explanation, Why it is right | explicación (f) |  | explicaciones | Why the answer is right: «Explicación (opcional)». The reason for a grade is «justificación». | razonamiento (of the model), aclaración |
| marketplace | marketplace (m) |  | marketplaces | Masculine loan word, «Marketplace» as the name of the page, «el marketplace» in sentences. People in Spain know it from phones and shops, so the texts should say once that it is free. | mercado, tienda (sounds like paying), plaza, catálogo |
| download, downloads | descargar / descargas (f) |  | descargas | «Descargar» on the button, «Descargas» as the count. | bajar, bajarse, descargue |
| publish, publisher, published by | publicar / quien publica / publicado por |  |  | «Publicado por» as the label. In a sentence «quien lo publica», because the publisher need not be the author. | editor (the benchmark editor), publicador, anunciante |
| rating, stars, comment (on a benchmark), opinion | valoración / estrellas / comentario (f / f / m) |  | valoraciones / estrellas / comentarios | «4,5 de 5». The text of a rating is its comment: «Comentario (opcional)», «Eliminar comentario…», «tu comentario sobre {name}». Not used for answers. | calificación (grade of an answer; Google uses it here), puntuación, reseña (only if it is a text), evaluación |
| sign in, sign out, account | iniciar sesión / cerrar sesión / cuenta |  |  | «Iniciar sesión con GitHub». | loguearse, conectarse, registrarse (create an account), entrar |
| built in | integrado (m) |  | integrados | Agrees with its noun: «Benchmarks integrados», group title «Integrados». | incorporado, incluido (looks like selected), de serie |
| offline | sin conexión |  |  | Without using the network. It does not ask the person to disconnect. | offline, desconectado, fuera de línea |
| example | ejemplo (m) |  |  | «Ejecutar ejemplo sin conexión». | demo, muestra |
| tour, first steps | visita guiada / primeros pasos (f) | visita | visitas guiadas / primeros pasos | «Hacer la visita guiada», «Terminar la visita». | tour, paseo, recorrido, gira |
| Tools | Herramientas (f) |  | always plural | Name of a menu, with capital. | Útiles, Utilidades |
| Manual | Manual (m) |  | manuales | The handbook. «Buscar en el manual». Never an adjective on screen: the choice where the user collects the answers is «Importación de respuestas». | Guía, Ayuda (another entry) |
| sidebar | barra lateral (f) |  | barras laterales | The bar on the left with the pages. The panel of a run is «panel lateral». | panel lateral, menú lateral |
| theme (System, Light, Dark) | tema (Sistema, Claro, Oscuro) (m) |  | temas | «Tema claro», «Tema oscuro», «Tema del sistema». The topic of a question is also «tema», on other pages, so nothing is lost. | apariencia (title of the group), aspecto, luminoso |
| keyboard shortcuts | atajos de teclado (m) | atajos | always plural | Title and menu entry. | métodos abreviados de teclado, combinaciones de teclas, accesos directos (icons) |
| data folder | carpeta de datos (f) |  | carpetas de datos | Where the files of the user are. | directorio de datos, fichero (use archivo) |
| private | privado (m) |  | privados | Agrees with its noun: «archivo privado», «solución privada». | confidencial, personal |
| dismiss | cerrar |  |  | Closes a message and nothing is lost. | descartar (that is discard, data loss), rechazar, ignorar |
| discard | descartar |  |  | Throws away unsaved work. Unsaved changes: «¿Descartar los cambios sin guardar?». | cerrar, desechar, eliminar (saved files) |
| cancel | cancelar |  |  | Leaves a dialog. To end a run or a schedule use «detener». | anular, salir, abortar |
| problem (something went wrong) | problema (m) |  | problemas | Something went wrong: «Corrige el problema de arriba para continuar». Questions of the editor are never «problemas». | error (only for technical failures), incidencia, fallo |
| release, releases page | versión / página de versiones |  |  |  |  |
| installer | instalador |  |  |  |  |
| Interpreting score changes, How sure you can be, Could it be luck? | cómo interpretar los cambios de puntuación |  |  | Title of the manual and of a step of the tour. | cuánta certeza puedes tener, cuánta certeza hay |
| report (a benchmark in the marketplace) | avisar de un problema |  |  | Never the word for the HTML report. |  |
| review (the page before sending) | revisión |  |  |  |  |
| Highest rated, Best rated | Mejor valorados |  |  |  |  |
| build from source | compilar desde el código fuente |  |  |  |  |
| Passwords and Keys | Contraseñas y claves |  |  |  |  |
| checkpoint | archivo de recuperación (m) |  |  | The file that lets a stopped run go on. |  |
| moderator | moderador (m) |  | moderadores | «Un moderador lo revisará», «Solo los moderadores lo leen». The page Moderation is «Moderación». | la moderación (for the people) |
| subject | tipo de sistema (m) |  |  | What was tested: API, local model, simulation and so on. |  |
| sandbox | entorno aislado (m) |  |  | Where the program of an answer runs. |  |
| running | en marcha |  |  | Of a schedule, inside a sentence. Its state in the sidebar and beside the title is «Activa». |  |
| credit (the author) | reconocer la autoría / reconocer al autor |  |  | What a license asks for. | citar |
| people, others (who share benchmarks) | la comunidad |  |  | «Benchmarks compartidos por la comunidad». | la gente |
| sign (in the answer map) | símbolo (m) |  | símbolos | «Los símbolos rellenos», «Un símbolo para cada respuesta». «Signo» is a punctuation or arithmetic sign. | signo |
| finish reason | motivo de finalización (m) |  |  | Why the provider ended the answer. | motivo de fin |
| Updated 3 h ago, This list was read 3 h ago | Lista actualizada hace 3 h |  |  | Same word as the button «Actualizar». | se leyó |
| your own settings | ajustes personalizados |  |  | Beside «Ajustes predeterminados». | ajustes propios |
| Some unavailable | Faltan algunas |  |  | Of a simulated model. |  |
| failed (a comparison) | no hay coincidencia |  |  | «Ha fallado» only for something that broke or a test case that did not pass. |  |
| to test (statistics) | poner a prueba / prueba |  |  |  | probar (also means to prove) |
| grading method, How to check the reply | método de calificación (m) |  | métodos de calificación | Values: «Respuesta corta», «Texto exacto», «Campos JSON», «Respuesta abierta». | cómo calificar la respuesta |
| written answer, I judge it | respuesta abierta (f) |  | respuestas abiertas | An answer that a person or the judge model grades by criteria. The usual word of exams, beside «respuesta corta». | respuesta escrita (every answer is), la evalúo yo |
| reference answer, A good answer to compare with | respuesta de ejemplo (f) |  | respuestas de ejemplo | Of a question with an open answer. For the others it is «Respuesta correcta». | respuesta de referencia |
| sample question, First question | pregunta de ejemplo (f) |  | preguntas de ejemplo | On the page of a shared benchmark. | primera pregunta, pregunta de muestra |
| listing, How people find it | ficha del marketplace (f) | ficha | fichas | Title, description, language and topics of a shared benchmark. | listado, datos para la búsqueda |
| caveats, Before you conclude | advertencias (f) |  | always plural | Under a comparison. Limits of a comparison are «limitaciones». | antes de sacar conclusiones, salvedades |
| evidence for one answer | detalle de una respuesta (m) |  |  | Step of the tour and title of the manual. | lee las respuestas |
| view (answers, changes, settings) | ver |  |  | «Ver respuestas», «Ver cambios», «Ver {n} respuestas con cambios». «Leer» only for texts such as the manual and the terms. | leer las respuestas |
| startup page, First page | página de inicio (f) |  |  | The page shown when Modelshot opens. | página inicial |
| restore window size, Remember the window | restaurar tamaño de la ventana |  |  | «Restablecer» is to go back to the defaults. | recordar la ventana, restablecer |
| import from a spreadsheet | importar desde una hoja de cálculo |  |  | Title of the page. | preguntas de una hoja de cálculo |
| refresh (a list) | actualizar |  |  | Button «Actualizar», and in messages «Actualiza la lista». | volver a consultar |
