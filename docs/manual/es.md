# Manual de Modelshot

Todas las pantallas, opciones y ajustes de Modelshot, y qué hace cada uno con tus datos y tu dinero. Cada opción de la aplicación abre aquí su sección. Mantén pulsada la tecla Ctrl y haz clic en la opción, o elige el signo de interrogación que casi todas tienen al lado.

## Empieza aquí

### Qué hace Modelshot

Modelshot hace una serie de preguntas a un modelo de IA y guarda todas las respuestas en este ordenador. Si vuelves a preguntar más adelante, muestra qué respuestas han cambiado y por qué cada una ha perdido o ganado puntos.

Un modelo es el programa que hay detrás de un chat de IA o de un servicio parecido. Tú le envías texto y él responde con texto. La empresa que lo ofrece puede cambiarlo en cualquier momento, y un mismo modelo también puede responder a la misma pregunta de dos maneras distintas. Con la impresión que deja un chat no se pueden distinguir estos dos casos. Si guardas las mismas preguntas hechas dos veces, tienes algo que comprobar.

El trabajo tiene tres pasos:

1. **Crear una instantánea**: elige un modelo y un benchmark, que es una serie de preguntas con respuestas conocidas. Modelshot hace las preguntas, califica las respuestas y lo guarda todo en un archivo. Consulta [Nueva instantánea](#new-snapshot).
2. **Volver a comprobar más tarde**: Modelshot hace otra vez las mismas preguntas y, con la mayoría de los benchmarks, también otras nuevas del mismo tipo. Consulta [Volver a comprobar](#recheck).
3. **Leer qué ha cambiado**: cada respuesta que ha cambiado aparece junto a la anterior, con el motivo de su puntuación. Consulta [Página de resultados](#results-page).

Hay dos puntuaciones, y no se mezclan. **Repetidas** corresponde a las preguntas que se repiten palabra por palabra, así que cada respuesta se puede comparar con la anterior. **Nuevas** corresponde a preguntas nuevas del mismo tipo. Un benchmark que repite todas sus preguntas solo tiene la primera.

Lo que los resultados no pueden decirte:

- Una puntuación más baja no prueba que el modelo en sí haya cambiado. El azar, los ajustes, las respuestas que faltan y los cambios por parte del proveedor pueden mover una puntuación. Consulta [Cuánta certeza da una comparación](#how-sure-a-comparison-is).
- Una puntuación corresponde a las preguntas de ese benchmark. No valora el modelo en general.

Puedes usar los benchmarks que vienen con la aplicación, [escribir tus propias preguntas](#new-benchmark) o descargar un benchmark que otra persona haya compartido en el [Marketplace](#marketplace-page).

Tus archivos se quedan en este ordenador. Modelshot solo envía preguntas a un proveedor en la nube que hayas autorizado para esa ejecución, o a un servidor de este ordenador, que podría reenviarlas. No hace falta ninguna cuenta. Aparte de eso, solo sale de aquí lo que decidas [publicar](#publish-a-benchmark) en el marketplace. Consulta [Adónde van los prompts](#where-prompts-go) e [Información privada](#private-information).

Este manual describe la aplicación de escritorio. Todo lo que hace la aplicación se puede hacer también escribiendo un comando. Las líneas que empiezan por «En la terminal» indican cuál. Consulta [Conceptos básicos de la línea de comandos](#command-line-basics).

### Tus primeros cinco minutos

Un primer recorrido por la aplicación con respuestas simuladas. No necesita cuenta, clave ni conexión, y no cuesta nada.

Mientras no haya nada guardado, la página **Instantáneas** es una página de bienvenida con la frase **Averigua cuándo cambia un modelo**. Ofrece cuatro maneras de empezar:

| Opción | Qué ocurre |
| --- | --- |
| **Hacer la visita guiada** | Muestra las pantallas principales con un ejemplo, en un minuto más o menos. Cuando la has terminado, el botón pasa a llamarse **Repetir la visita guiada**. Consulta [La visita guiada](#the-tour). |
| **Nueva instantánea** | Abre el formulario para crear una instantánea. Todavía no empieza nada. |
| **Abrir un archivo de instantánea…** | Abre un archivo que ya tienes. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Escribir tus propias preguntas** | Abre una página para empezar un benchmark. Consulta [Nuevo benchmark](#new-benchmark). |

La página de bienvenida desaparece en cuanto se guarda tu primera instantánea. Estos pasos te enseñan todo el trabajo:

1. Elige **Nueva instantánea**. En una instalación nueva ya están seleccionados **Simulación**, **Todas correctas** y **Rápido**.
2. Elige **Crear instantánea**. El resultado se abre con el texto **Las 12 respuestas han obtenido la puntuación máxima**.
3. Elige **Volver a comprobar**, abre **Cambiar modelo**, elige **Algunas incorrectas** y después **Crear instantánea**. Modelshot repite las preguntas, guarda una segunda instantánea y abre las dos como comparación.
4. Lee la primera línea: **2 de 6 preguntas repetidas han bajado de puntuación**. Debajo, **Repetidas** tiene un 66,7 % y antes tenía un 100,0 % en las mismas preguntas. **Nuevas** muestra las mismas dos puntuaciones en preguntas distintas. El texto **6/6 calificadas en cada ejecución** significa que no falta ninguna respuesta.
5. Mira **¿Cuánta certeza hay?** Dice **No concluyente**. Dos respuestas perdidas son muy pocas para descartar el azar.
6. Elige **Leer las 2 respuestas que han cambiado**. La lista está a la izquierda. A su lado están la pregunta, la respuesta esperada, las respuestas de **Antes** y de **Después**, y **Por qué esta puntuación**. Pulsa la tecla de flecha abajo para pasar a la respuesta siguiente.
7. Elige **Análisis** para ver las cifras de cada grupo de preguntas.

Las cifras de estos pasos son simuladas. No dicen nada sobre un modelo real.

**Ejecutar ejemplo sin conexión**, en **Herramientas**, al final de la barra lateral, abre una comparación como esta sin que tengas que crear ninguna instantánea. Cada vez guarda dos archivos pequeños en la carpeta `examples` de tu [carpeta de datos](#data-folder). No aparecen en **Instantáneas**.

Para preguntar a un modelo real, empieza por [Proveedor](#provider). Antes de que se envíe nada, una página de revisión muestra el número máximo de solicitudes. Con un proveedor en la nube también tienes que autorizar allí la ejecución, porque puede costar dinero. Consulta [Revisión antes de enviar](#review-before-sending).

En la terminal, empieza con `modelshot demo`. Este comando crea el ejemplo y muestra la comparación.

### La visita guiada

La visita guiada muestra las partes principales de Modelshot en ocho pasos cortos, con un ejemplo simulado. Dura un minuto más o menos, no envía nada y no cuesta nada.

Se puede empezar desde cualquiera de estos sitios:

- **Hacer la visita guiada** en la página de bienvenida, en **Herramientas** o en [Ajustes](#settings-page).
- El mismo nombre en la lista de [primeros pasos](#first-steps).
- El mismo nombre en la [búsqueda](#find-anything).

Cada paso rodea una parte de la ventana con un contorno y oscurece el resto. Una tarjeta al lado explica lo que ves. La tarjeta tiene estos controles:

| Control | Tecla | Qué hace |
| --- | --- | --- |
| **Siguiente** | Flecha derecha o Intro | Pasa al paso siguiente. |
| **Anterior** | Flecha izquierda | Vuelve al paso anterior. El primer paso no tiene este botón. |
| **Terminar** | Flecha derecha o Intro | Termina la visita en el último paso. |
| La cruz, **Terminar la visita** | Esc | Termina la visita antes del final. |

Un número como **1 de 8** indica por dónde vas. Durante la visita, los clics fuera de la tarjeta no hacen nada, así que no puedes iniciar ni cambiar nada sin querer. El signo de interrogación de la tarjeta, o la tecla F1, abre este manual.

Los pasos 1 a 4 explican una comparación: el resultado en una frase, las dos puntuaciones, el papel del azar y el signo de cada respuesta. El paso 5 lee una respuesta. El paso 6 muestra **Volver a comprobar**. Los pasos 7 y 8 muestran el formulario de una nueva instantánea y lo que dice antes de que se envíe nada.

Después de **Terminar**, el formulario de una nueva instantánea queda abierto, con los datos que habías puesto antes. El ejemplo se cierra, y vuelven la instantánea y la [referencia](#baseline) que tenías. Si terminas la visita antes del final, vuelves a la página en la que estabas. Si no tenías nada abierto ni nada guardado, el ejemplo queda abierto para que puedas mirarlo con calma.

La visita no crea ninguna instantánea tuya y no da permiso para preguntar a ningún modelo. Cada vez que empieza, guarda dos archivos pequeños en la carpeta `examples` de tu [carpeta de datos](#data-folder).

Si terminas la visita antes del final y tenías abierto un formulario para volver a comprobar, vuelves a la instantánea y no al formulario. La visita no puede empezar mientras haya en curso una ejecución que hayas iniciado tú. Si sueltas un archivo en la ventana, la visita termina y el archivo se abre.

En la terminal no hay visita guiada. `modelshot demo` crea el mismo ejemplo simulado y dice qué ejecutar después.

### Primeros pasos

Una lista corta para principiantes, al principio de la página de instantáneas. Nombra cuatro cosas que vale la pena probar una vez y marca cada una cuando la has hecho.

| Paso | Qué hace | Está hecho cuando |
| --- | --- | --- |
| **Hacer la visita guiada** | Empieza [la visita guiada](#the-tour). | Has llegado al final y has elegido **Terminar**. |
| **Crear una instantánea** | Ya no tienes que hacer nada. La lista solo aparece después de tu primera instantánea. | Hay una instantánea guardada. |
| **Volver a comprobarla** | Abre el formulario que repite la instantánea más reciente. No se envía ninguna pregunta hasta que inicies allí la ejecución. | Una instantánea guardada es una [comprobación](#recheck), también si viene de una programación o de una terminal. |
| **Escribir tus propias preguntas** | Abre la página de un [nuevo benchmark](#new-benchmark). | Has guardado un benchmark que has escrito o modificado en la aplicación. |

Un texto como **2 de 4 hechos** cuenta los pasos marcados. Un paso hecho sigue en la lista, pero ya no se puede elegir. Un benchmark que solo has importado o descargado no cuenta como preguntas tuyas.

La lista está ahí mientras tengas entre una y cinco instantáneas guardadas. Desaparece sola cuando los cuatro pasos están hechos, o con la sexta instantánea.

Para quitarla antes, elige **Ocultar**. Para volver a verla, abre [Ajustes](#settings-page) y activa **Primeros pasos** en **Para empezar**. [Restablecer ajustes](#restore-defaults) también la recupera. Ocultar la lista no cambia nada más.

En la terminal, los mismos pasos son `modelshot snapshot`, `modelshot recheck latest` y `modelshot benchmark new --out quiz.json`.

### La ventana

Con la barra lateral de la izquierda se pasa de una página a otra. El panel grande que hay a su lado muestra una página, con su título y sus botones arriba.

La barra lateral contiene, de arriba abajo:

| Elemento | Qué abre |
| --- | --- |
| **Nueva instantánea** | El formulario de una [nueva instantánea](#new-snapshot). |
| **Buscar…** | Una sola búsqueda para páginas, opciones, instantáneas y respuestas. Consulta [Buscar cualquier cosa](#find-anything). |
| **Instantáneas** | Tus resultados guardados. Consulta [Página de instantáneas](#snapshots-page). |
| **Benchmarks** | Las series de preguntas. Consulta [Página de benchmarks](#benchmarks-page). |
| **Programación** | Repeticiones a intervalos fijos. **Activa** al lado significa que hay una [programación](#active-schedule) puesta. Una cuenta como **3/12** muestra las respuestas de la ejecución que está haciendo. |
| **Marketplace** | Benchmarks que han compartido otras personas. Consulta [Página del marketplace](#marketplace-page). |
| **Recientes** | Hasta siete de tus instantáneas más recientes, menos en una ventana baja. |
| **Manual** | Este manual. Elígelo otra vez para cerrarlo. Consulta [Ayuda junto a cada opción](#help-beside-every-option). |
| **Ajustes** | El tamaño del texto, los colores y más. Consulta [Página de ajustes](#settings-page). |
| **Herramientas** | Un menú pequeño para archivos, la visita guiada y otras acciones. Consulta [Menú Herramientas](#tools-menu). |

En **Recientes**, elige una instantánea para abrirla. La que está abierta aparece la primera si es más antigua o si su archivo está en otra carpeta. Un marcador señala la [referencia](#baseline). El texto de la derecha es la antigüedad, como **ya**, **5m** para los minutos, **3h** para las horas, **2d** para los días o **1a** para los años. Deja el puntero sobre una línea para ver su benchmark, su proveedor y la hora exacta en UTC, la hora universal.

En una ventana estrecha, la barra lateral se convierte en una tira de iconos. Eso ocurre cuando quedan menos de 940 puntos para la ventana, sin contar este manual al lado de la página. Un punto es una unidad que crece con el tamaño del texto, así que un texto más grande necesita una ventana más ancha. Deja el puntero sobre un icono para leer su nombre y sus teclas. Un punto de color indica una programación activa, y de las instantáneas recientes solo se muestra la que está abierta. También puedes elegir la tira para todas las ventanas. Consulta [Barra lateral](#sidebar).

Para verlo todo más grande o más pequeño, mantén pulsada la tecla Ctrl y pulsa `+` o `-`. Consulta [Tamaño del texto](#text-size). En un Mac, pulsa Comando donde este manual diga Ctrl. Para ver más teclas, consulta [Atajos de teclado](#keyboard-shortcuts).

Los mensajes tienen un lugar fijo:

- Los problemas y los avisos aparecen encima de la página. Las confirmaciones aparecen en la esquina inferior derecha. Los dos se quedan hasta que eliges la cruz, **Cerrar**, o haces otra cosa.
- Si al empezar no se pueden leer tus preferencias guardadas, un aviso ofrece **Conservar archivo antiguo y restablecer valores**. Consulta [Preferencias dañadas](#damaged-preferences).

Una ejecución que inicias ocupa el lugar de la página. Hasta que termina, en la barra lateral solo funciona **Manual**, y la mayoría de los atajos también esperan. Consulta [Una ejecución en curso](#a-run-in-progress). Una ejecución programada trabaja en segundo plano y deja tu página como está.

En la terminal, escribe `modelshot --help` para ver la lista de comandos. Leen y escriben los mismos archivos que la ventana.

### Buscar cualquier cosa

Una sola búsqueda para toda la aplicación: páginas, ajustes, instantáneas, modelos, benchmarks y respuestas. Escribe unas letras y pulsa Intro para ir allí.

Elige **Buscar…** en la barra lateral, o pulsa Ctrl y K, o Ctrl y F. En un Mac, pulsa Comando en lugar de Ctrl. Sobre la página se abre una lista con un campo para escribir. Con el campo vacío, muestra las páginas, todas las instantáneas guardadas, las acciones más comunes y los temas de color. Mientras escribes, solo muestra lo que encaja, y los nombres que contienen tus palabras aparecen primero.

| Grupo | Qué contiene |
| --- | --- |
| **Ir a** | Todas las páginas, una comparación y este manual. |
| **Ajustes** | Las opciones de una instantánea, de una programación y de la página de ajustes. Con una instantánea abierta, también **Volver a comprobar**, **Exportar informe** y las partes de su resultado. |
| **Instantáneas guardadas** | Todas las instantáneas que aparecen en **Instantáneas**, primero las más recientes, con su benchmark, su proveedor y su antigüedad. |
| **Modelos guardados** | Los modelos que tienes en una lista. Consulta [Modelos guardados](#saved-models). |
| **Perfiles de ajustes** | Tus grupos de opciones guardados. Consulta [Perfiles de ajustes](#settings-profiles). |
| **Benchmarks** | Los integrados y los de tu biblioteca. |
| **Acciones** | Cosas que hacer, como **Nuevo benchmark**, **Abrir instantánea…** y **Reconstruir índice**. |
| **Apariencia** | **Tema claro**, **Tema oscuro** y **Tema del sistema**, que cambian los colores al momento. |
| **En el manual** | Hasta cinco secciones de este manual que contienen lo que has escrito. También vale una pregunta entera. Escribe al menos tres letras. |
| **Respuestas de la instantánea abierta** | Hasta 50 respuestas que contienen tus palabras. Escribe al menos dos letras. |

Escribe una parte de un nombre. Si escribes varias palabras, todas tienen que coincidir con el nombre o con el texto gris que tiene al lado. Los ajustes también responden a palabras relacionadas: «dinero» encuentra **Detener al llegar a este coste comunicado (USD)**. **No hay coincidencias.** significa que ninguna línea contiene todas tus palabras.

Qué hace una línea cuando la eliges:

- Una página o una instantánea se abre. Una acción se lleva a cabo, como si la hubieras elegido en su menú.
- Un ajuste se muestra en su sitio. Se abre su página, se desplaza hasta él y lo marca un momento. Su valor queda como está.
- Un ajuste que no se aplica dice el motivo en gris, como **Con «Simulación (sin conexión)» no se envían solicitudes.** Si lo eliges, te lleva a la opción que tendrías que cambiar primero.
- Una respuesta se abre con tus palabras marcadas.

La búsqueda de respuestas lee las preguntas, las respuestas esperadas y las respuestas del modelo de la última instantánea que has abierto. En una comparación lee las dos ejecuciones. No lee las respuestas de otras instantáneas guardadas.

Las teclas de flecha arriba y abajo mueven la selección, e Intro elige la línea marcada. Esc, o un clic fuera de la lista, la cierra sin hacer nada.

La búsqueda solo funciona en este ordenador. Nunca envía una pregunta a un modelo y nunca autoriza una ejecución. No se abre mientras haya en curso una ejecución que hayas iniciado tú, ni mientras haya otro cuadro de diálogo abierto. Para buscar solo en este manual, usa el campo **Buscar en el manual** que hay en él.

En la terminal, `modelshot find SNAPSHOT WORDS` busca en las respuestas de una instantánea, `modelshot history --search WORDS` en las instantáneas, `modelshot benchmark list --search WORDS` en los benchmarks y `modelshot manual WORDS` en este manual.

### Ayuda junto a cada opción

Todas las opciones que explica este manual pueden abrir su propia sección. Así puedes leer qué hace un control antes de usarlo.

Hay tres maneras de preguntar:

- Elige el signo de interrogación que hay junto a una opción o un título. Se abre la sección que lo explica. Si antes quieres una respuesta corta, deja el puntero sobre el signo.
- Mantén pulsada un momento la tecla Ctrl, o Comando en un Mac. Todo lo que tiene sección en la pantalla se rodea con un contorno, y una etiqueta como **Manual: Proveedor** nombra la sección que hay bajo el puntero. Sin soltar la tecla, haz clic para abrirla. El control en sí no se usa, así que puedes preguntar por **Crear instantánea** sin iniciar una ejecución.
- Pulsa F1. Se abre la sección del control en el que está el teclado, o la de la página. La tecla Tab lleva el teclado de un control al siguiente, y un contorno muestra dónde está.

En una ventana ancha, a partir de unos 1160 puntos, el manual se abre al lado de la página, y allí puedes seguir trabajando. En una más estrecha queda encima de la página. Haz clic fuera de él para cerrarlo. En los dos casos, el formulario conserva todo lo que has escrito o elegido. Un punto es una unidad que crece con el tamaño del texto.

Para leer el manual completo, elige **Manual** en la barra lateral. Se abre por el principio, o por la última sección que abriste, y ocupa el lugar de la página, con el contenido a la izquierda. Durante una ejecución que hayas iniciado tú, se coloca al lado de la ejecución. Al cerrarlo, vuelve la página tal como la dejaste.

| Control del manual | Qué hace |
| --- | --- |
| **Buscar en el manual** | Encuentra las secciones que contienen todas tus palabras. También puedes escribir una pregunta o pegar un mensaje que hayas visto. Intro abre la que mejor coincide. |
| **Contenido** | Muestra la lista de todas las secciones. |
| **Atrás** | Vuelve a la sección de la que vienes. Aparece después de seguir un enlace. |
| **Leer manual completo** | Da al manual toda la página. |
| **Leer junto a la página** | Lo convierte otra vez en un panel al lado de tu página. |
| **Guardar como PDF…** | Guarda todo el manual en un archivo para imprimirlo o compartirlo. |
| **Cerrar manual** | Lo cierra. Esc hace lo mismo, y también F1 si el manual tapa la página. |

**Leer manual completo** y **Guardar como PDF…** no se ofrecen mientras hay una ejecución en curso, ni mientras el manual está encima de un panel como **Evaluar respuesta**.

El manual forma parte de la aplicación, así que funciona sin conexión. Los enlaces a sitios web no se abren. Modelshot copia la dirección, y tú la pegas en tu navegador.

Si no conoces una palabra, mira en [Palabras que usa la aplicación](#words-used-in-the-app). Si algo ha fallado, mira en [Cuando algo va mal](#when-something-goes-wrong).

En la terminal, `--help` después de un comando explica sus opciones, y `modelshot manual WORDS` muestra una sección de este manual.

### Cerrar Modelshot

Si al cerrar la ventana fuera a terminar una ejecución o una programación, o si no se ha guardado o enviado un benchmark, una evaluación o una publicación que has escrito, Modelshot te pregunta antes. En los demás casos se cierra al momento.

El cuadro de diálogo **¿Cerrar Modelshot?** enumera todo lo que terminaría o se perdería.

- **Mantener abierto** vuelve a la página en la que estabas, con todo como estaba. Esc hace lo mismo.
- **Cerrar** renuncia a lo que enumera el cuadro de diálogo y cierra la ventana. Cerrar la ventana por segunda vez hace lo mismo, cuando la pregunta lleva ya dos segundos y medio en la pantalla. Un doble clic en la cruz no vale como respuesta, y mantener pulsada una tecla tampoco.

**Una programación activa.** Una programación solo funciona mientras Modelshot está abierto. El cuadro de diálogo dice cuánto terminaría, por ejemplo **Al cerrar termina la programación. Quedan 7 ejecuciones.** Las instantáneas que ya ha creado siguen guardadas. Para continuar otro día, vuelve a poner la [programación](#schedule).

**Una ejecución en curso.** El cuadro de diálogo dice **Al cerrar se detiene la ejecución. Las respuestas que han llegado se guardan.** Si la ejecución es de una programación, dice **Al cerrar terminan la programación y su ejecución en curso.** Después de **Cerrar**, el cuadro pasa a decir **Cerrando Modelshot**, y la ventana se cierra sola cuando la solicitud en curso ha terminado y su respuesta está guardada. Mientras tanto:

- **Mantener abierto** deja la ventana abierta, pero la ejecución y la programación ya han terminado.
- **Cerrar ahora** no espera esa respuesta. Úsalo si un servidor no responde. Puedes recuperar las respuestas anteriores la próxima vez que abras la aplicación. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si no se pueden guardar las respuestas, la ventana sigue abierta y te dice por qué.

**Una evaluación que no has guardado.** El cuadro de diálogo dice **Tu evaluación de una respuesta todavía no está guardada.** Para guardarla, elige **Mantener abierto** y termina la [evaluación](#review-an-answer).

**Un benchmark que no has guardado.** El cuadro de diálogo lo nombra, por ejemplo **Tu benchmark «Capitales» todavía no está guardado.** Esto incluye el texto de la página [Preguntas de una hoja de cálculo](#questions-from-a-spreadsheet) que no hayas añadido. Para guardarlo, elige **Mantener abierto** y abre **Benchmarks**, donde tu borrador sigue abierto.

**Una publicación que no has enviado.** El cuadro de diálogo dice **La publicación que has empezado todavía no se ha enviado.** Para enviarla, elige **Mantener abierto** y vuelve a [Publicar benchmark](#publish-a-benchmark), donde el formulario está como lo dejaste. Con **Cerrar** se pierde lo que habías escrito allí. El benchmark en sí sigue en tu biblioteca.

> Si cierras la ventana durante una ejecución con un proveedor en la nube, una solicitud que ya se haya enviado puede terminar de todos modos y costar dinero.

Qué se conserva y qué no:

- Tus instantáneas, los benchmarks guardados, los ajustes, el tamaño del texto y la [referencia](#baseline) fijada estarán ahí la próxima vez que abras la aplicación.
- Lo que has escrito en el formulario de una instantánea se pierde, salvo las opciones principales si las has conservado con [Guardar como predeterminado](#save-defaults).
- Los permisos para ejecutar terminan siempre. También se pierde una clave de API que no hayas guardado con [Recordar una clave](#remember-a-key).

Si el ordenador o la aplicación se paran durante una ejecución sin cerrarse bien, se conservan las respuestas que hubieran llegado de un proveedor o de un servidor local. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

En la terminal, Ctrl y C terminan una ejecución después de la solicitud en curso y guardan las respuestas. Si las pulsas dos veces, el comando se cierra al momento, y la última línea dice qué se ha conservado.

### Palabras que usa la aplicación

Los términos de las pantallas y de este manual, cada uno en una frase corta. Los términos con enlace tienen su propia sección.

| Palabra | Significado |
| --- | --- |
| Archivo de recuperación | Las respuestas guardadas de una ejecución sin terminar. |
| [Benchmark](#benchmarks-page) | Una serie de preguntas con respuestas esperadas. |
| [Biblioteca](#your-library) | Los benchmarks guardados en este ordenador. |
| Calificada, sin calificar | Con puntuación o sin ella. |
| [Calificar](#how-answers-are-graded) | Dar puntos a una respuesta. |
| [Carpeta de datos](#data-folder) | La carpeta con todo lo que guarda Modelshot. |
| Categoría, habilidad | Dos etiquetas para el tipo de pregunta. |
| [Clave de API](#api-key) | El código secreto de tu cuenta en el proveedor. |
| [Cobertura](#graded-coverage) | Cuántas de las respuestas previstas están calificadas. |
| [Comprobación](#recheck) | Una repetición de una instantánea anterior. |
| Criterio | Una regla de la calificación, que vale un punto. |
| [Criterios de evaluación](#how-to-check-the-reply) | Las reglas para calificar una respuesta, también llamadas rúbrica. |
| [Docker](#code-execution) | Un programa que ejecuta código de forma aislada. |
| Ejecución | Una pasada por las preguntas. |
| [Endpoint](#server-address) | La dirección a la que van las solicitudes. |
| [Esfuerzo de razonamiento](#reasoning-effort) | Cuánto piensan algunos modelos antes de responder. |
| [Estado](#response-statuses) | Qué ha pasado con una solicitud. |
| [Evaluación](#review-an-answer) | Una calificación que tú das a una respuesta. |
| [Evaluación humana](#review-an-answer) | Una calificación dada por una persona. |
| [Familia](#several-versions-of-a-question) | Una pregunta en una o más variantes. |
| Fijar | Convertir una instantánea en la referencia. |
| Grupo | Las repetidas o las nuevas. |
| [Índice](#rebuild-index) | Una lista de tus instantáneas que se puede reconstruir. |
| Instantánea | Una ejecución guardada con sus calificaciones. |
| [Intento](#attempts-per-task) | Una de varias respuestas a una misma pregunta. |
| [Intervalo](#interval) | El tiempo entre ejecuciones programadas. |
| [Intervalo del 95 %](#how-sure-a-comparison-is) | Un margen estimado para un cambio. |
| [Juez](#ai-judge) | Un modelo que califica respuestas redactadas. |
| Latencia | Cuánto ha tardado una respuesta. |
| [Marketplace](#marketplace-page) | Un sitio en la web para benchmarks compartidos. |
| Modelo | El programa que responde. |
| [Modelo guardado](#saved-models) | Un modelo que tienes en tu propia lista. |
| [Nivel](#difficulty) | La dificultad prevista, de 1 a 3. |
| [Nuevas](#fresh-score) | Preguntas nuevas del mismo tipo. |
| [Perfil de ajustes](#settings-profiles) | Un grupo de opciones guardado. |
| pp | Puntos porcentuales. De 80 % a 75 % hay una bajada de 5 pp. |
| Pregunta | Lo que se pide al modelo, con sus reglas de calificación. |
| [Programación](#schedule) | Comprobaciones a intervalos fijos. |
| Prompt | El texto que se envía a un modelo. |
| [Prompt del sistema](#system-prompt) | Una instrucción que se envía con cada pregunta. |
| [Proveedor](#provider) | Lo que hace funcionar el modelo. |
| [Prueba exacta, p](#how-sure-a-comparison-is) | Con qué frecuencia el azar solo daría algo tan desigual. |
| Puntuación | La media de la parte de los puntos obtenida. |
| Puntuación máxima | Todos los puntos obtenidos. |
| Punto | Una unidad de longitud que crece con el tamaño del texto. |
| [Recuperada](#simulated-and-partial-tags) | Guardada a partir de una ejecución interrumpida. |
| [Referencia](#baseline) | La instantánea con la que se comparan las demás. |
| [Reintento](#retries) | Una solicitud que se repite después de un fallo. |
| [Repetidas](#replay-score) | Preguntas que se repiten palabra por palabra. |
| [Respuesta esperada](#evidence-for-one-answer) | La respuesta conocida, también llamada solución. |
| [Semilla](#seed) | El número que decide las preguntas generadas. |
| Servidor local | Un programa de este ordenador que hace funcionar modelos. |
| [Simulada](#simulated-and-partial-tags) | Con respuestas preparadas de antemano, sin un modelo real. |
| Solo formato | El contenido es correcto, pero la forma no. |
| Suma de verificación | Un código que revela si un archivo ha cambiado. |
| [Tamaño predefinido](#benchmark-size) | Un tamaño integrado, como **Rápido**. |
| [Temperatura](#temperature) | Cuánto varía un modelo sus palabras. |
| [Tiempo de espera](#timeout) | Cuánto se espera una respuesta. |
| Token | Un trozo de texto que cuentan los proveedores. |
| [Top p](#top-p) | Un límite para las palabras poco habituales. |
| Última | La instantánea que se compara con la referencia. |
| UTC | La hora universal. Tu reloj puede mostrar otra hora. |
| [Variante](#several-versions-of-a-question) | Una de las formas de una pregunta dentro de una familia. |
| [Volver a calificar](#regrade-offline) | Calificar otra vez respuestas guardadas. |

## Instantáneas guardadas

### Página de instantáneas

Esta página muestra todas las instantáneas guardadas en este ordenador, primero las más recientes, con sus dos puntuaciones. Elige una fila para abrir esa instantánea.

Si no hay instantáneas guardadas, en su lugar aparece una página de bienvenida. Consulta [Tus primeros cinco minutos](#your-first-five-minutes).

En la parte de arriba de la página:

| Control | Qué hace |
| --- | --- |
| **3 guardadas en este ordenador** | Cuenta las de la lista. Deja el puntero encima para ver la carpeta. |
| **Buscar instantáneas** | Busca tu texto en los nombres de los modelos, los proveedores y los benchmarks. Si no hay nada que encaje, **Borrar búsqueda** recupera la lista. |
| El icono de la carpeta | Abre un archivo de cualquier carpeta. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Comparar** | Pone dos instantáneas una al lado de la otra. Consulta [Comparar dos instantáneas](#compare-two-snapshots). |
| **Nueva instantánea** | Abre el formulario para crear una instantánea. El botón solo está aquí mientras la barra lateral muestra iconos. |

Después vienen los avisos sobre [archivos sin terminar o dañados](#interrupted-damaged-and-duplicate-files), la lista de [primeros pasos](#first-steps), el [historial de puntuaciones](#score-history) y las filas. Las filas están agrupadas en **Últimas 24 horas**, **Últimos 7 días**, **Últimos 30 días** y **Anteriores**. La [referencia](#baseline), la instantánea con la que se comparan las demás, tiene su propio grupo al principio. Se llama **Referencia, de otra carpeta** cuando su archivo no es uno de los guardados, y **Referencia, su archivo ya no está aquí** cuando el archivo ha desaparecido.

Cada fila muestra:

- Un signo para el origen de las respuestas. Dos letras representan a un proveedor, como **An** para Anthropic u **Ol** para Ollama. Un ordenador representa cualquier otro servidor de este ordenador, un matraz una simulación y una hoja las respuestas importadas.
- El nombre del modelo, con las etiquetas **Simulada**, **Parcial** o **Recuperada** cuando corresponden. Consulta [Etiquetas «Simulada» y «Parcial»](#simulated-and-partial-tags).
- El benchmark, el proveedor y la antigüedad, o la fecha a partir de 30 días. Deja el puntero encima para ver la hora exacta en UTC, que puede ser distinta de tu hora local.
- Las puntuaciones **Repetidas** y **Nuevas**. En una ventana ancha, una barra pequeña muestra la misma puntuación. El texto **6/6 calificadas** cuenta las respuestas en las que se basa. Si faltan respuestas, la cuenta aparece primero, como **4/6 calificadas**, y debajo está la puntuación de esas. Una raya significa que la instantánea no tiene preguntas de ese grupo.

Al final de una fila, el marcador fija la instantánea como referencia, y el marcador relleno deja de fijarla. Las dos flechas, **Comparar con la referencia**, están en las demás filas cuando ya hay una referencia.

Nada en la aplicación elimina una instantánea. Para quitar una, ábrela, elige **Detalles** y lee su ruta junto a **Archivo**. Elimina tú ese archivo y después elige **Reconstruir índice** en **Herramientas**.

> Modelshot no puede recuperar un archivo que hayas eliminado. Conserva una copia si puedes volver a necesitarlo.

En la terminal, `modelshot history` muestra la lista de instantáneas y `modelshot inspect SNAPSHOT` muestra una.

### Abrir un archivo de instantánea

Una instantánea es un solo archivo, así que puedes abrirla desde cualquier carpeta, por ejemplo una copia de seguridad o un archivo que te haya enviado alguien del trabajo. Al abrirlo, el archivo solo se lee.

Puedes abrir un archivo de cualquiera de estas maneras:

- **Abrir instantánea…** en **Herramientas**, o Ctrl y O. En un Mac, pulsa Comando y O.
- El icono de la carpeta en la [página de instantáneas](#snapshots-page), o **Abrir un archivo de instantánea…** en la página de bienvenida.
- Soltar el archivo en la ventana. Si sueltas varios, solo se abre el primero.
- Iniciar la aplicación con la ruta del archivo, como en esta línea para una terminal.

```sh
modelshot-desktop before.modelshot
```

El cuadro para elegir archivos empieza en tu carpeta `snapshots` y muestra archivos de todo tipo. Los archivos de instantánea suelen terminar en `.modelshot`. Un archivo que termina en `.modelshot-pack` es un benchmark, no una instantánea. Puedes elegirlo o soltarlo de la misma manera, y se abre en la página **Benchmarks**. Consulta [Importar un benchmark](#import-a-benchmark).

Antes de mostrar nada, Modelshot verifica que el archivo está completo y vuelve a calcular las puntuaciones automáticas a partir de las respuestas guardadas. No se envía nada, y no se ejecuta ningún programa que haya dentro del archivo. Si falla alguna verificación, un mensaje encima de la página dice por qué, y lo que tenías abierto sigue abierto. El tamaño máximo es de 64 MiB. Consulta [Un archivo no se abre](#a-file-does-not-open).

Que la verificación salga bien significa que el archivo está completo y que sus puntuaciones corresponden a sus respuestas. No prueba quién hizo el archivo, ni que un modelo diera de verdad esas respuestas.

La instantánea se abre en **Esta instantánea**. Si usas el cuadro para elegir archivos mientras hay una comparación en la pantalla, el archivo pasa a ser la instantánea posterior de esa comparación.

El archivo se queda donde está y no se añade a la lista de **Instantáneas**. Para tenerlo allí, cópialo en la carpeta `snapshots` de tu [carpeta de datos](#data-folder), con un nombre que no esté en uso y que termine en `.modelshot`. Después elige **Reconstruir índice** en **Herramientas**.

No puedes soltar un archivo mientras haya en curso una ejecución que hayas iniciado tú, ni mientras haya abierta una [evaluación](#review-an-answer). En ese caso, un mensaje te pide que lo sueltes otra vez más tarde. Una ejecución programada no lo impide.

Los archivos de la primera versión de Modelshot se abren en una vista más sencilla. Puedes leerlos y exportarlos, pero no volver a comprobarlos.

En la terminal, `modelshot inspect FILE` muestra un archivo. Los primeros caracteres de un ID, `latest` y `baseline` también sirven para indicar una instantánea.

### Historial de puntuaciones

Este gráfico muestra cómo han variado con el tiempo las puntuaciones de las instantáneas comparables. Aparece en la página de instantáneas cuando tienes dos instantáneas completas que se pueden comparar.

El título indica el modelo y una cuenta como **2 instantáneas comparables**. La línea continua con puntos rellenos es **Repetidas**, la puntuación de las preguntas repetidas. La línea discontinua con puntos huecos es **Nuevas**, la puntuación de las preguntas nuevas. El último valor de cada una está a la derecha. Un benchmark que repite todas sus preguntas no tiene la línea de las nuevas. Donde las dos puntuaciones son casi iguales, el punto hueco se convierte en un anillo alrededor del relleno.

La escala va de 0 % a 100 %. Las fechas de abajo son las de la primera y la última ejecución, en UTC.

Deja el puntero sobre un punto para ver las puntuaciones, cuántas respuestas están calificadas y la hora. Elige el punto para abrir esa instantánea. Un halo pálido señala la instantánea que está abierta. Para usar el gráfico hace falta un puntero. Con el teclado, abre las mismas instantáneas desde la lista de abajo.

Las instantáneas son comparables cuando tienen en común el proveedor, el modelo, sus ajustes, el benchmark, las preguntas repetidas, el número de intentos y las reglas de calificación. Un cambio en cualquiera de ellos empieza una serie nueva, incluso un cambio en el tiempo de espera o en el límite de solicitudes. Un cambio en **Detener al llegar a este coste comunicado (USD)** no la empieza.

El gráfico deja fuera:

- Las instantáneas parciales y las recuperadas, porque las respuestas que faltan podrían mover la línea.
- Las instantáneas creadas por una [evaluación](#review-an-answer), por un [modelo juez](#ai-judge) o al [volver a calificar](#regrade-offline).
- Los archivos de la primera versión de Modelshot.

El gráfico sigue tu instantánea más reciente que no quede fuera. Si es la primera de su tipo, no aparece ningún gráfico, aunque puede que otras más antiguas formen una serie. Para continuar una serie, [vuelve a comprobar](#recheck) con los mismos ajustes.

Los puntos están a la misma distancia unos de otros, en el orden de las ejecuciones. La distancia entre dos puntos no indica cuánto tiempo ha pasado. Una línea que baja es un motivo para mirar con más atención. No es una prueba de que el modelo haya cambiado.

En la terminal, `modelshot trend` muestra las ejecuciones comparables con la instantánea más reciente, con las dos puntuaciones y lo que ha cambiado de una ejecución a otra. `modelshot trend SNAPSHOT` hace lo mismo con otra instantánea.

### Referencia

La referencia es la instantánea con la que se comparan las demás. Solo hay una a la vez, y elegirla no cambia su archivo.

Elige una instantánea completa, sin la etiqueta **Parcial**, del modelo que quieres seguir. Conserva la misma mientras quieras medir respecto al mismo punto.

Convertir una instantánea en la referencia se llama también fijarla. Se hace de cualquiera de estas maneras:

- Con el marcador de una fila de la [página de instantáneas](#snapshots-page), o el que hay arriba en una instantánea abierta.
- Con la lista **Referencia** en el título de una comparación. Consulta [Comparar dos instantáneas](#compare-two-snapshots).
- Con la pregunta **¿Qué instantánea debe repetir?** de la página [Programación](#schedule). Ofrece las 12 instantáneas más recientes, y **Elegir archivo…** permite tomar una de cualquier carpeta. Si ya hay una referencia, **Elegir otra** muestra esta lista y **Mantener la actual** la deja como está.
- Al [volver a comprobar](#recheck). La instantánea que hay en **Preguntas que repetir** pasa a ser la referencia cuando se guarda la ejecución nueva, también si has detenido esa ejecución antes de tiempo. Si sales del formulario sin ejecutar nada, vuelve tu referencia anterior.

Un marcador relleno señala la referencia. Para quitarla, elige el marcador relleno de su fila en **Instantáneas**. El mismo signo arriba en una instantánea abierta solo indica el estado.

Qué hace la referencia:

- **Comparar** muestra la instantánea abierta frente a ella, si las dos hicieron las mismas preguntas de la misma manera.
- Una programación nueva repite sus preguntas. Una programación activa sigue con la instantánea con la que empezó.
- El formulario de una nueva instantánea conserva lo que has puesto. Si habías dado allí permiso para ejecutar, se retira.

**Ejecutar ejemplo sin conexión** trae su propia referencia. Desaparece cuando abres otra instantánea o vas a otra página de la barra lateral, y vuelve la tuya si tenías una.

Mensajes sobre la referencia:

| Mensaje | Qué significa |
| --- | --- |
| **Referencia fijada. Abre otra instantánea para comparar o inicia una comprobación.** | Está guardada y vuelve la próxima vez que abras la aplicación. |
| **Referencia fijada para esta sesión. Al reiniciar solo se recupera si es una de tus instantáneas.** | El archivo no está en tu lista de guardadas, así que solo es la referencia hasta que cierres la aplicación. La próxima vez no habrá ninguna. |
| **Referencia PARCIAL fijada. Las respuestas que faltan pueden sesgar las comparaciones.** | Algunas respuestas no tienen calificación. Es mejor elegir una instantánea completa. |
| **La instantánea fijada falta o ha cambiado, así que ahora no hay ninguna fijada. Elige una referencia en «Instantáneas».** | El archivo se ha movido, eliminado o modificado desde la última vez. Fija otra. |

Un archivo de la primera versión de Modelshot se puede fijar, pero sus preguntas no se pueden volver a hacer. Elige una instantánea más reciente para volver a comprobar o para una programación.

En la terminal, `modelshot baseline SNAPSHOT` fija una, `modelshot baseline` la muestra y `modelshot baseline --clear` deja de fijarla. Es la misma referencia que en la aplicación.

### Etiquetas «Simulada» y «Parcial»

Estas etiquetas te avisan antes de que leas una puntuación. Simulada significa que no ha respondido ningún modelo real. Parcial significa que algunas respuestas no tienen calificación.

Están junto al nombre del modelo en las listas, en los formularios y en la parte de arriba de un resultado. En una comparación, una etiqueta aparece cuando corresponde a cualquiera de las dos instantáneas. Deja el puntero sobre una etiqueta para leer qué significa.

**Simulada**

Las respuestas estaban preparadas de antemano por el proveedor **Simulación** o por el ejemplo sin conexión. Muestran cómo funciona la aplicación y no dicen nada sobre un modelo real. Una instantánea simulada no se puede comparar con una real.

**Parcial**

Algunas de las respuestas previstas faltan o están sin calificar. Los motivos habituales son:

- Hay solicitudes que han fallado, han agotado el tiempo, han recibido una negativa o han quedado cortadas. Consulta [Estados de las respuestas](#response-statuses).
- La ejecución se ha detenido, o ha llegado a su límite de solicitudes o a su parada por gasto.
- Una respuesta importada se ha dejado vacía.
- Una respuesta redactada espera tu calificación o la de un modelo juez. Consulta [Evaluar una respuesta](#review-an-answer).
- Un programa escrito por el modelo se ha guardado sin ejecutarlo, o ha agotado el tiempo. Consulta [Ejecución de código](#code-execution).

Una respuesta que falta no cuenta nunca como incorrecta. No entra en la puntuación, así que una puntuación parcial puede parecer mejor o peor que la completa. Lee la cuenta que tiene al lado, como **4/6 calificadas**, antes de fiarte de la cifra. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

Para encontrar los huecos, abre la instantánea, elige **Respuestas** y después **Sin calificar**. Modelshot no puede hacer solo las preguntas que faltan. Si han fallado solicitudes, resuelve primero la causa. Después vuelve a comprobar otra vez tu referencia, o crea una nueva instantánea si todavía no tienes referencia.

**Recuperada**

La instantánea se ha compuesto a partir de una ejecución interrumpida, y todas las respuestas tienen calificación. Puedes leerla y compararla como cualquier otra. Si faltan calificaciones, la etiqueta es **Parcial**.

Las instantáneas parciales y las recuperadas no aparecen en el [historial de puntuaciones](#score-history).

En la terminal, las listas y los resultados llevan las palabras `SIMULATED` y `PARTIAL` en los mismos sitios.

### Ejecuciones interrumpidas y archivos dañados o duplicados

Los avisos de la parte de arriba de la página de instantáneas te hablan de archivos que necesitan atención. Modelshot no elimina nunca ninguno de ellos.

**Se ha interrumpido una ejecución**

La aplicación o el ordenador se han parado durante una ejecución. El archivo que se nombra debajo, que termina en `.pending`, contiene todas las respuestas que se habían guardado hasta ese momento. Solo dejan un archivo así las ejecuciones con un proveedor en la nube o con un servidor de este ordenador.

Elige **Recuperar sin conexión**. No envía ninguna solicitud y no cuesta nada. Las respuestas guardadas se convierten en una instantánea, que se abre, normalmente con la etiqueta **Parcial**. La primera pregunta sin responder recibe el estado **Interrumpida**, porque es posible que esa solicitud se haya cobrado. Las demás quedan como **Cancelada**, porque no se enviaron nunca. El archivo original pasa a la carpeta `recovered` de tu [carpeta de datos](#data-folder), y un mensaje indica dónde.

Si no funciona, un mensaje dice por qué:

| Mensaje | Qué significa |
| --- | --- |
| **Esta ejecución ya no está a la espera. Ha terminado o se ha recuperado en otra ventana, y la lista ya está al día.** | No queda nada por hacer. |
| **Esta ejecución sigue en marcha. Espera a que termine o detenla.** | Está funcionando en otra ventana o en una terminal. |
| **Las respuestas de este archivo no se pueden leer.** | Está dañado, o lo ha creado una versión más reciente de Modelshot. Se queda en su sitio. Actualiza Modelshot o lleva el archivo a otro lugar. |

**Instantánea no válida**

El archivo no se ha podido verificar, así que no aparece en la lista y se queda en su sitio. Puede que esté cortado, que alguien lo haya editado a mano, que ocupe más de 64 MiB o que lo haya escrito una versión más reciente. Modelshot también rechaza un archivo que contenga una clave de proveedor definida en el entorno de este ordenador, es decir, una clave guardada en la configuración de tu sistema o de tu terminal.

Deja el puntero sobre el nombre del archivo para ver la ruta completa. [Abre el archivo](#open-a-snapshot-file) para leer el motivo exacto, y sustitúyelo por una copia de seguridad si tienes una.

**Archivos duplicados, contados una sola vez**

Dos o más archivos contienen la misma instantánea. La lista la muestra una vez. El número entre paréntesis cuenta las copias de más. Abre la línea para ver sus rutas. Puedes conservarlas o eliminarlas.

**El índice no está disponible. Se leen directamente los archivos locales.**

La lista sigue funcionando, pero puede tardar más en cargarse. A tus instantáneas no les afecta. Consulta [Reconstruir índice](#rebuild-index).

Si has movido o sustituido archivos por tu cuenta, elige **Reconstruir índice** en **Herramientas** para actualizar estos avisos.

En la terminal, `modelshot history` nombra estos archivos, y `modelshot recover FILE` guarda las respuestas de una ejecución interrumpida.

## Crear una instantánea

### Nueva instantánea

Una instantánea reúne las preguntas, las respuestas y las puntuaciones de un modelo, guardadas en un momento. En esta página eliges el modelo y las preguntas, y ves enseguida cuántas son y adónde van.

Abre la página con **Nueva instantánea** en la barra lateral, o con Ctrl y N. En un Mac, pulsa Comando en lugar de Ctrl. La primera vez ya están elegidos **Simulación**, **Todas correctas** y **Rápido**, así que puedes crear una instantánea sin cuenta, sin conexión y sin coste.

El formulario tiene estas partes:

- **Modelo** es quién responde. Consulta [Proveedor](#provider) e [Identificador del modelo](#model-identifier).
- **Benchmark** es lo que se pregunta. Consulta [Tamaño del benchmark](#benchmark-size).
- **Ajustes avanzados** contiene todo lo demás. Para una primera instantánea puedes dejarlo cerrado. Consulta [Ajustes avanzados](#advanced-settings).
- **Revisar preguntas** muestra todas las preguntas antes de que se hagan. Con un proveedor en la nube, o con un servidor local y un benchmark integrado, lo encuentras en la página siguiente. Consulta [Preguntas de una ejecución](#questions-in-a-run).

El panel que hay al lado del formulario, o debajo en una ventana estrecha, resume lo que has elegido.

- El número grande cuenta las preguntas. Los cuadrados rellenos son preguntas que **se repiten en cada comprobación**. Los cuadrados vacíos son preguntas **nuevas en cada comprobación**. Las respuestas a las preguntas repetidas se pueden comparar una por una. Las demás muestran si un resultado se mantiene también con preguntas que el modelo no había recibido antes.
- Debajo de los cuadrados ves quién recibe las preguntas. Consulta [Adónde van los prompts](#where-prompts-go).
- Con algunas opciones aparece aquí una casilla para los programas que escribe el modelo. Consulta [Ejecución de código](#code-execution).

El botón del final del panel depende del proveedor:

| Proveedor | Botón | Qué hace |
| --- | --- | --- |
| Simulación | **Crear instantánea** | Se ejecuta al momento, en este ordenador |
| En la nube, Ollama o Servidor local | **Revisar instantánea** | Abre la revisión. Todavía no se envía ninguna pregunta. |
| Importación de respuestas | **Preparar hoja de respuestas…** e **Importar respuestas…** | Consulta [Importación de respuestas](#manual-import) |

Si el botón está gris, una línea cerca de él dice qué falta:

- **Introduce un identificador de modelo para continuar.** El nombre del modelo está vacío.
- **Escribe el nombre de un modelo en lugar de una clave de API para continuar.** Tu clave está en el campo del nombre.
- **Introduce un nombre de modelo para importar respuestas.** Para importar respuestas hace falta una etiqueta que las identifique.
- **Corrige el problema de arriba para continuar.** El recuadro rojo lo explica.
- Una frase en rojo nombra un ajuste que no se puede usar, por ejemplo una temperatura superior a 2.

Para obtener tus primeras respuestas reales de un proveedor en la nube:

1. Elige el proveedor en **En la nube** y pega tu clave en **Clave de API**. Consulta [Clave de API](#api-key).
2. Elige **Cargar modelos** y selecciona un modelo de la lista. Consulta [Modelos de un proveedor](#models-of-a-provider).
3. Deja **Rápido** y elige **Revisar instantánea**.
4. Introduce un número pequeño, como 2, en [Máximo de solicitudes](#max-requests), da tu consentimiento y empieza. La instantánea será entonces **Parcial**, pero muestra por poco dinero si funcionan la clave, el modelo y la conexión.
5. Crea una instantánea sin ese límite y úsala para comprobaciones posteriores.

Con **Ollama** o **Servidor local**, primero inicias ese programa. Lo demás es igual, sin clave.

Una instantánea simulada no se puede comparar con una real, así que tu primera instantánea real empieza una línea aparte. Si intentas programar comprobaciones reales de una instantánea simulada, la página Programación ofrece **Crear esa instantánea**. Abre este formulario con el proveedor, el modelo y la dirección del servidor que habías introducido allí. Los demás ajustes no se trasladan.

El formulario conserva lo que has puesto mientras la aplicación está abierta. [Volver a comprobar](#recheck) tiene su propio formulario, y **Empezar una nueva** lleva desde allí a este, tal como lo dejaste. Para empezar con estos datos la próxima vez, usa [Guardar como predeterminado](#save-defaults).

Cuando termina la ejecución, se abre el resultado. El archivo está en la carpeta `snapshots` de tu [carpeta de datos](#data-folder). Para volver a medir el modelo más adelante, elige **Volver a comprobar** en el resultado. Una segunda instantánea hecha con este formulario normalmente recibe otras preguntas, y entonces las dos no se pueden comparar.

En la terminal, `modelshot snapshot` crea una con tus valores predeterminados. Cada parte del formulario tiene allí su opción.

### Proveedor

El proveedor es el servicio o el programa que hace funcionar el modelo al que quieres preguntar. De él depende adónde van tus preguntas y si pueden costar dinero.

Si no lo tienes claro, empieza con **Simulación**. Muestra cómo funciona todo y no cuesta nada.

Los proveedores de **En la nube** son servicios en línea. El formulario los señala con las palabras **pueden hacer cargos en tu cuenta**. Necesitas una cuenta en ellos y una [clave de API](#api-key).

- **Anthropic**, conocida por Claude, **OpenAI**, conocida por ChatGPT, y **Google Gemini** ofrecen cada una los modelos de esa empresa.
- **OpenRouter** pasa tu solicitud a uno de muchos servidores. La instantánea guarda qué servidor ha respondido, si OpenRouter lo comunica. OpenRouter es el único proveedor que puede comunicar el coste de cada solicitud, así que solo con él puedes usar [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd).

**En este ordenador** contiene cuatro opciones que no necesitan clave de API:

- **Simulación** da respuestas preparadas de antemano. No se pregunta a ningún modelo. Consulta [Respuestas simuladas](#simulated-responses).
- **Ollama** es otro programa, que hace funcionar modelos en tu propio ordenador. Primero instálalo, descarga un modelo e inícialo. La instantánea guarda la suma de verificación, una huella del archivo del modelo, si Ollama comunica la misma antes y después de una respuesta.
- **Servidor local** es cualquier otro programa de este ordenador que ofrezca una dirección en el formato de OpenAI, lo que se llama un endpoint compatible con OpenAI. Modelshot no le envía nunca una clave, así que un servidor que la exija no se puede usar.
- **Importación de respuestas** sirve para respuestas que recoges tú, por ejemplo de la ventana de un chat. Consulta [Importación de respuestas](#manual-import).

Deja el puntero sobre una opción para leer qué significa. Al volver a comprobar, en una programación y durante una ejecución, **Simulación** se llama **Simulación (sin conexión)**. Fuera de estas opciones, **Servidor local** se llama **Local compatible con OpenAI**.

Modelshot solo envía texto. No activa ninguna herramienta, así que un modelo no puede buscar en la web ni ejecutar programas a través de él.

Cuando eliges otro proveedor, algunos datos desaparecen y otros se quedan:

| Dato | Qué ocurre |
| --- | --- |
| Identificador del modelo, dirección del servidor, prompt del sistema | Pertenecen al proveedor para el que los escribiste. Salen del formulario con él y vuelven cuando vuelves a elegirlo, mientras la aplicación esté abierta. |
| Clave de API | Cada proveedor tiene la suya. No se envía a ningún otro, y está ahí otra vez cuando vuelves. |
| Consentimiento para enviar y pagar, permiso para ejecutar código | Se quitan. Los das otra vez. |
| Benchmark, intentos, semilla, límites, temperatura y los demás ajustes | Se quedan. |

Un valor que se queda puede no servir para el otro proveedor. Por ejemplo, una temperatura de 1,5 es demasiado alta para **Anthropic**, y entonces lo dice una frase en rojo. Si usas un [perfil de ajustes](#settings-profiles), también se aplica al proveedor siguiente, con su propio prompt del sistema si lo tiene.

Las conexiones con la nube se han probado con respuestas preparadas, no con solicitudes de pago. En tu primera ejecución en la nube, un número pequeño en [Máximo de solicitudes](#max-requests) hace que una sorpresa sea pequeña.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Simulación | Una de las ocho opciones | Sí | Sí |

En la terminal, escribe `--provider NAME` después de `modelshot snapshot` o `modelshot recheck`. Los nombres son `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` y `mock`.

### Clave de API

El texto secreto con el que Modelshot puede usar tu cuenta de un proveedor en la nube. Quien lo tenga puede gastar tu dinero, así que Modelshot solo lo envía a ese proveedor y no lo escribe nunca en un archivo propio.

Las claves se crean en el sitio web del proveedor. **Obtener clave**, encima del campo, abre la página adecuada en tu navegador. Una clave no es tu contraseña, y una suscripción a un servicio de chat no siempre incluye una. Crea una solo para Modelshot, para poder revocarla sin tocar otras, y pon un límite de gasto en el proveedor.

Pégala en el campo **Clave de API**, que aparece en cuanto eliges un proveedor en la nube. Muestra puntos en lugar del texto. El campo también está en el formulario para volver a comprobar, en el de una programación y en la página de revisión. Cada proveedor tiene su propia clave.

Qué ocurre con la clave:

| Lugar | Qué hace Modelshot con la clave |
| --- | --- |
| Memoria de la aplicación | La conserva hasta que eliges **Quitar clave** o cierras Modelshot, también después de una ejecución. |
| El proveedor al que pertenece | Se la envía por una conexión cifrada con **Cargar modelos**, con Intro en el campo de la clave del formulario y con cada solicitud de una ejecución que has autorizado. Con **OpenRouter**, también para pedir el coste de una solicitud. |
| Cualquier otro proveedor, o un servidor de este ordenador | No la envía allí nunca. |
| Instantáneas, informes, preferencias, modelos y perfiles guardados | No la escribe allí nunca. |
| Almacén de contraseñas de tu sistema | Solo si marcas una casilla. Consulta [Recordar una clave](#remember-a-key). |

Escribir o pegar una clave no envía nada. Si la cambias o la quitas, tienes que volver a dar tu consentimiento para una ejecución. Una programación toma su propia copia de la clave cuando empieza y la conserva en memoria hasta que termina, aunque quites la clave del campo. Las copias del portapapeles quedan fuera del control de Modelshot.

También puedes definir una variable de entorno antes de iniciar Modelshot. Es un valor con nombre que tu sistema pasa a los programas. El campo dice entonces, por ejemplo, **Se usa OPENAI_API_KEY del entorno**. Un valor que contenga un espacio, o que empiece como la clave de otro proveedor, no se usa nunca, y la línea de debajo del campo lo dice.

| Proveedor | Variable de entorno |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Una clave en el campo tiene prioridad sobre la variable. Si cambias una variable, reinicia Modelshot. No lee archivos `.env`.

La línea de debajo del campo te dice cuál es la situación:

- **Se conserva en memoria hasta que cierres Modelshot.** La clave todavía no se ha probado. La línea también está ahí mientras el campo está vacío.
- **Anthropic ha aceptado esta clave.** El proveedor ha enviado su lista de modelos. Esto no prueba que tu cuenta tenga saldo.
- **Tu clave guardada. Solo se envía a este proveedor.** La clave viene del almacén de contraseñas de tu sistema.
- **Esta clave no está completa. Cópiala otra vez, sin espacios.** Tiene menos de 8 caracteres o contiene un espacio.
- **Esto parece una clave de Anthropic, no de OpenAI.** Elige el otro proveedor o pega la otra clave.
- **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** El proveedor la ha rechazado.

Una ejecución se detiene al momento si el proveedor rechaza la clave con el número `HTTP 401` o `HTTP 403`, y las preguntas restantes figuran como **No enviada**. El primer número suele significar que la clave es incorrecta o está revocada. El segundo, que falta un permiso. Google dice en su lugar `HTTP 400 API_KEY_INVALID`, y la ejecución también se detiene. Un proveedor también puede rechazarla con otro número, y entonces la ejecución se detiene después de tres fallos.

> Pega una clave solo en este campo. No la escribas como identificador del modelo ni en un prompt del sistema, porque eso se guarda en la instantánea. Modelshot se niega a guardar un texto que contenga una clave que conoce, pero no puede reconocer todas las claves.

Si una respuesta repite tu clave, Modelshot descarta la respuesta y detiene la ejecución. Consulta también [Las solicitudes fallan](#requests-fail).

En la terminal, una ejecución toma la clave de la variable de entorno del proveedor o, si no la hay, la que hayas guardado. `modelshot snapshot --key-from ask` te pide una y la olvida al terminar.

### Recordar una clave

Con esta casilla, una clave de API se conserva después de cerrar Modelshot y no tienes que pegarla otra vez. Va al almacén de contraseñas de tu sistema, nunca a un archivo de Modelshot, y solo si tú lo pides.

Primero pega una clave. Después marca **Guardar y recordar esta clave de manera segura en GNOME Keyring** debajo del campo. En Windows, la casilla dice **Guardar y recordar esta clave de manera segura en el Administrador de credenciales de Windows**. Está vacía hasta que la marcas, y cada proveedor tiene la suya. La página de revisión muestra la clave sin esta casilla. La próxima vez que lo inicies, Modelshot lee la clave y la pone en el campo, donde tiene prioridad sobre una variable de entorno. Mientras no haya ninguna casilla marcada, Modelshot no abre el almacén de contraseñas.

| Sistema | Dónde se guarda la clave |
| --- | --- |
| Linux | En GNOME Keyring, si está configurado, en marcha y tiene una contraseña. Modelshot rechaza cualquier otro almacén, como KWallet o KeePassXC, porque no puede verificar cómo escriben sus archivos. |
| Windows | En el Administrador de credenciales de Windows, solo para este ordenador. No viaja con una cuenta de trabajo. |
| macOS | En ningún sitio. La casilla no aparece. Un Mac vincula una clave guardada a la firma del programa. La firma de Modelshot cambia con cada versión, así que cada actualización podría volver a pedirte la contraseña. |

Sin la casilla, pega la clave una vez cada vez que abras la aplicación o define una variable de entorno. Consulta [Clave de API](#api-key).

El almacén guarda la clave cifrada. Quien consiga tu disco, una copia de seguridad o una copia de tus archivos no puede leerla sin tu contraseña. Solo es tan segura como esa contraseña, que suele ser la que usas para iniciar sesión. En Windows, una cuenta sin contraseña no protege la clave, y Modelshot no puede darse cuenta de eso.

No protege la clave de un programa que funcione con tu propia cuenta, porque ese programa puede pedírsela al almacén igual que lo hace Modelshot. Tampoco protege la clave de quien administra el ordenador.

> Deja la casilla vacía en una cuenta que compartas con otras personas.

En Linux, Modelshot pone a prueba el almacén antes de cada vez que guarda. Primero guarda un valor inventado, mira los archivos del almacén y vuelve a eliminar el valor. La clave solo se guarda después si se ha escrito un archivo cifrado y el valor no se puede leer en él. En tu lista de contraseñas, la entrada se llama `Modelshot: Anthropic API key`, o lo mismo con otro proveedor.

Para eliminar una clave guardada:

- Desmarca la casilla. La copia guardada se elimina, y la clave del campo funciona hasta que cierres Modelshot.
- Elige **Quitar y eliminar** junto al campo. Esto también vacía el campo.

Lo que puedes ver debajo de la casilla:

- **Opcional. Si no marcas la casilla, Modelshot olvida la clave al cerrarse.** La casilla está vacía, y no se guarda nada.
- **Guardada y cifrada. Desmarca la casilla para eliminarla.** El almacén tiene la clave que hay en el campo.
- **Todavía hay guardada una clave anterior. Marca la casilla para sustituirla.** Has escrito otra clave. **Usarla** recupera la guardada, y **Eliminarla** la elimina.
- **Tu clave está guardada. El almacén de contraseñas está bloqueado.** Elige **Desbloquear**. Tu sistema puede pedirte la contraseña. Modelshot nunca abre por su cuenta un almacén bloqueado.
- **En este ordenador no responde ningún almacén de contraseñas, así que la clave no se ha guardado.** Otras frases que terminan igual dan otro motivo. La clave funciona hasta que cierres Modelshot, y no se ha guardado nada.
- **Tu almacén de contraseñas no tiene contraseña, así que guardaría la clave como texto legible. La clave no se ha guardado.** Ponle una contraseña a tu almacén y vuelve a marcar la casilla.
- **Nada indica que tu almacén de contraseñas vaya a cifrar la clave, así que no se ha guardado. Modelshot solo puede verificar GNOME Keyring.** Probablemente usas otro almacén.
- **Tu almacén de contraseñas ya no tiene contraseña, así que su archivo deja ver esta clave. Desmarca la casilla para eliminarla.** La contraseña se quitó más tarde. Considera también cambiar la clave en tu proveedor.
- **No se ha podido eliminar la copia guardada.** El resto del texto dice dónde eliminarla a mano.

El archivo `kept-keys.json` de tu [carpeta de datos](#data-folder) contiene la lista de los proveedores para los que has marcado la casilla. No contiene ninguna clave.

En la terminal, `modelshot key save PROVIDER` guarda una clave en el mismo sitio, `modelshot key list` muestra cuáles están guardadas y `modelshot key forget PROVIDER` elimina una.

### Identificador del modelo

El nombre exacto con el que tu proveedor conoce el modelo. Modelshot lo envía con cada pregunta y lo guarda con las respuestas.

Puedes escribirlo o elegirlo de la lista que envía el proveedor. Consulta [Modelos de un proveedor](#models-of-a-provider). El nombre que aparece en la ventana de un chat suele ser otro.

- **OpenRouter** usa nombres con la forma `VENDOR/MODEL`.
- **Google Gemini** necesita el nombre solo, sin `models/` delante.
- **Ollama** y **Servidor local** usan los nombres de los modelos que has instalado allí.
- **Importación de respuestas** llama al campo **Nombre del modelo**. Sirve cualquier etiqueta.

Al volver a comprobar o en una programación, ya está puesto el nombre de la instantánea anterior. **Cambiar modelo** abre el campo.

Sin la lista, Modelshot no verifica el nombre antes de una ejecución. Un nombre equivocado suele acabar en el estado **Error del proveedor**, y la ejecución se detiene después de tres fallos idénticos. Con la lista, un nombre que no está en ella muestra **No está en la lista de OpenAI. Se envía exactamente como lo has escrito.** Aun así puedes usarlo.

Algunos nombres son alias, que un proveedor puede pasar a un modelo más reciente en cualquier momento. Por eso Modelshot guarda también el nombre y la versión que comunica cada respuesta. Consulta [Modelo y configuración](#model-and-configuration).

Para volver a usar el mismo modelo sin escribirlo, elige **Guardar este modelo** debajo del campo. Consulta [Modelos guardados](#saved-models).

> No escribas aquí nunca una clave de API, porque el nombre se envía y se guarda con la instantánea. Un texto que empieza como una clave conocida se rechaza con **Esto parece una clave de API.** Modelshot no puede reconocer todas las claves.

Un nombre que no se puede usar muestra **No es un identificador de modelo. Es demasiado largo o tiene un carácter oculto.** o, en el caso de Google, **No es un identificador de modelo de Google Gemini.** y cómo corregirlo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío | De 1 a 256 bytes, más o menos el mismo número de letras | Sí | Sí |

En la terminal, escríbelo después de `--model`, como en `modelshot snapshot --provider ollama --model llama3.2`.

### Modelos de un proveedor

Con este botón preguntas a tu proveedor qué modelos puedes usar y eliges uno, así que no tienes que saber su nombre exacto. Para ello no se envía ninguna pregunta de un benchmark.

Elige **Cargar modelos** junto al identificador del modelo. Con un proveedor en la nube necesitas antes una [clave de API](#api-key), y esta solicitud envía la clave a ese proveedor. Pulsar Intro en el campo de la clave hace lo mismo. Modelshot nunca pide la lista por su cuenta, ni mientras escribes ni cuando abres una página. **Cancelar** deja de esperar, y **Actualizar** la pide otra vez.

La lista se abre debajo o encima del campo. Escribe una parte del nombre para acortarla, muévete con las teclas de flecha y pulsa Intro, o haz clic en una fila. La flecha a la derecha del campo la abre otra vez. No se elige nada por ti.

Lo que te pueden decir una fila y la línea de debajo del campo depende del proveedor:

| Proveedor | Qué se muestra además del identificador |
| --- | --- |
| Anthropic | Nombre, día de publicación, tokens de entrada, día de retirada |
| OpenAI | Día de publicación, día de retirada |
| Google Gemini | Nombre, tokens de entrada |
| OpenRouter | Nombre, día de publicación, tokens de entrada, día de retirada |
| Ollama y Servidor local | Solo el identificador |

Cada dato aparece solo si el proveedor lo comunica. Los tokens de entrada son la mayor cantidad de texto que el modelo puede leer a la vez. **Obsoleto** o un día de retirada significa que el proveedor piensa retirar el modelo, y entonces una comprobación posterior puede fallar. Elige otro si quieres seguirlo durante mucho tiempo.

Cuando el proveedor da fechas, los modelos más recientes aparecen primero. Los modelos que probablemente no responden con texto a una sola pregunta están al final, en **Otros usos, como imágenes, sonido o lotes**. La lista tiene como máximo 5000 entradas. Si es más larga, puedes escribir el nombre exacto de cualquier otro modelo.

La solicitud no cuenta para el [Máximo de solicitudes](#max-requests). Los proveedores no dicen si es gratuita. La lista se queda solo en la memoria y no forma parte de ninguna instantánea. Si modificas la clave o la dirección del servidor, se descarta.

Si no funciona:

- **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** Corrige la clave.
- **OpenAI no permite consultar la lista de modelos con esta clave. Aun así, puedes escribir el ID exacto.** Puede que la clave sirva de todos modos para hacer preguntas.
- **OpenAI está limitando las solicitudes. Espera un momento y vuelve a intentarlo.**
- **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.**
- **OpenAI no ha respondido a tiempo. Vuelve a intentarlo.** Modelshot espera 20 segundos a un proveedor en la nube y 5 segundos a un servidor local.
- **No hay respuesta en** y una dirección significa que tu servidor local no está en marcha o usa otra dirección. Consulta [Dirección del servidor](#server-address).
- **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** Desactiva ese requisito en el servidor.

Estas listas se han probado con servidores simulados, no con cuentas reales.

En la terminal, `modelshot models --provider PROVIDER` muestra la misma lista.

### Modelos guardados

Una lista de los modelos que usas a menudo, guardada en este ordenador. Al elegir uno se rellenan el proveedor, el identificador exacto y la dirección del servidor, así que no los escribes otra vez.

Introduce un modelo en el formulario y después elige **Guardar este modelo** debajo del identificador. La línea dice entonces **Guardado en este ordenador**, y **Editar…** al lado abre la entrada. Puedes guardar modelos de todos los proveedores salvo **Simulación**. No se guarda ninguna clave.

Cuando ya tienes uno, aparece una lista encima de los proveedores. Muestra el nombre del modelo guardado que está en el formulario, o dice **Elige un modelo guardado**. Elegir algo ahí no envía nada. Cambia el proveedor, el identificador y la dirección del servidor, y retira tu consentimiento, así que vuelves a revisar la ejecución. El benchmark, la semilla y los ajustes se quedan. Un prompt del sistema que hayas escrito para otro proveedor no se traslada.

**Gestionar…** junto a la lista abre la ventana **Modelos guardados**. También se llega a ella desde la [búsqueda](#find-anything).

- **Usar** pone el modelo en el formulario. El que ya está allí lleva la marca **En el formulario**.
- **Editar** abre la entrada. **Alias (opcional)** es un nombre corto tuyo de 80 caracteres como máximo. La lista lo muestra entonces delante del identificador. Termina con **Guardar cambios**.
- La cruz elimina la entrada al momento, sin preguntar. **Deshacer** la recupera mientras no hagas otra cosa ni cierres la ventana.

Puedes tener hasta 200 modelos. Editar o eliminar uno no cambia ninguna instantánea.

- **Este modelo ya está guardado.** En la lista ya hay uno con el mismo proveedor, el mismo identificador y la misma dirección.
- **Otro modelo de este proveedor tiene el mismo alias.** Elige otro alias.
- **Esta entrada se ha cambiado en otro sitio mientras tanto. Vuelve a mirar la lista.** Un segundo Modelshot la ha cambiado antes.

Las entradas están en el archivo `saved.json` de tu [carpeta de datos](#data-folder), como texto legible. También contiene tus [perfiles de ajustes](#settings-profiles). La línea de comandos usa el mismo archivo.

Si el archivo está dañado, ves **No se pueden leer los modelos y perfiles guardados.** Todo lo demás funciona, y no se escribe nada encima del archivo. **Detalles** lo explica. **Conservar archivo antiguo y empezar de cero** lleva el archivo a una carpeta cuyo nombre empieza por `saved-before-reset-` y empieza una lista vacía.

En la terminal, `modelshot saved model list` los muestra, y `modelshot snapshot --saved-model NAME` usa uno.

### Respuestas simuladas

Aquí eliges qué respuestas preparadas de antemano da la simulación. No se pregunta a ningún modelo, así que las puntuaciones muestran cómo funciona la aplicación y nada más.

- **Todas correctas** da la respuesta esperada a todas las preguntas.
- **Algunas incorrectas** da una respuesta incorrecta a la primera y a la tercera de cada seis preguntas. Con **Rápido**, 4 de 12 respuestas son incorrectas, y las dos puntuaciones son 66,7 %.
- **Faltan respuestas** no da respuesta a las dos primeras de cada seis preguntas. Reciben los estados **Tiempo agotado** y **Límite del proveedor**. La puntuación de las respuestas restantes sigue siendo 100 %, pero la instantánea es **Parcial**. Esto muestra por qué conviene leer el número de respuestas calificadas que hay junto a una puntuación.

Para ver una comparación completa, crea una instantánea con **Todas correctas**, elige **Volver a comprobar** en el resultado y crea otra con **Algunas incorrectas**. Esta opción está en **Cambiar modelo**.

Dos tipos de [tareas adicionales](#extra-tasks) no reciben calificación al principio, ni siquiera con **Todas correctas**. Necesitan una persona o un contenedor.

Todas estas instantáneas llevan la etiqueta **Simulada** y no se pueden comparar con una real. En sus detalles, en sus informes y en la línea de comandos, las tres opciones se llaman `perfect`, `regressed` y `flaky`.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Todas correctas | Una de las tres opciones | Sí | Sí |

En la terminal, usa `modelshot snapshot --model mock:perfect`, `mock:regressed` o `mock:flaky`.

### Tamaño del benchmark

El tamaño decide cuántas preguntas recibe el modelo. Más preguntas tardan más y cuestan más con un proveedor de pago, y hacen más fácil distinguir del azar un cambio pequeño.

| Opción | Preguntas | Entrada, aproximada |
| --- | --- | --- |
| **Rápido** | 6 repetidas y 6 nuevas | 6000 tokens |
| **Estándar** | 25 repetidas y 25 nuevas | 39.000 tokens |
| **Exhaustivo** | 50 repetidas y 50 nuevas | 98.000 tokens |

Las preguntas repetidas vuelven en cada comprobación, y las nuevas son distintas cada vez. Un token es un trozo de una palabra, la unidad que cuentan los proveedores. La estimación supone cuatro letras por token. Vale para la dificultad mixta y un intento, sin las respuestas. Las [tareas adicionales](#extra-tasks) se suman al número del recuadro.

Usa **Rápido** para ver si una conexión funciona, y un tamaño mayor para seguir un modelo a lo largo del tiempo. Con suficientes preguntas, una comparación muestra también un margen de incertidumbre. Con dificultad **Mixta**, **Estándar** puede darlo para las preguntas repetidas y **Exhaustivo** también para las nuevas. **Rápido** no da ninguno. Consulta [Cuánta certeza da una comparación](#how-sure-a-comparison-is).

Elige antes de tu primera instantánea. Al [volver a comprobar](#recheck) se conservan el tamaño y las preguntas repetidas, y así las dos instantáneas se pueden comparar.

**Propio** hace en su lugar tus propias preguntas. El recuadro abre una lista:

- Todos los benchmarks de [tu biblioteca](#your-library), con su versión y su número de preguntas. Si dos parecieran iguales, cada uno dice también lo que solo tiene él, como su autoría o sus condiciones. Elige uno para usarlo.
- **Escribir benchmark nuevo** lleva a la página de benchmarks. Consulta [Nuevo benchmark](#new-benchmark).
- **Elegir archivo…** toma un archivo de benchmark de cualquier carpeta. Su nombre termina en `.modelshot-pack`. Esto no lo añade a tu biblioteca.

El recuadro muestra entonces el nombre y el número de preguntas, y una línea debajo dice **Elige un tamaño predefinido para dejar de usarlo.** Si sus preguntas tienen variantes, la línea también lo dice. Consulta [Variantes de una pregunta](#several-versions-of-a-question). [Tareas adicionales](#extra-tasks), [Dificultad](#difficulty) y [Guardar como predeterminado](#save-defaults) solo sirven para los tamaños predefinidos y desaparecen. **Revisar preguntas** en el formulario muestra todas las preguntas del archivo, con cualquier proveedor.

Modelshot lee el archivo cuando lo eliges. Si cambias el archivo después, elígelo otra vez.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Rápido | Un tamaño predefinido o tu propio benchmark | Solo un tamaño predefinido | Sí |

En la terminal, usa `modelshot snapshot --preset quick`, `standard` o `thorough`. `--pack NAME` usa un benchmark propio.

### Ajustes avanzados

Los ajustes que hay detrás de esta línea tienen buenos valores predeterminados, así que una primera instantánea no necesita ninguno. Ábrela para añadir tareas más largas, hacer cada pregunta más de una vez o cambiar lo que se envía con cada pregunta.

Lo que ves depende del proveedor y del benchmark:

| Opción | Se muestra para |
| --- | --- |
| [Tareas adicionales](#extra-tasks), [Dificultad](#difficulty) | Una nueva instantánea con un benchmark integrado |
| [Intentos por pregunta](#attempts-per-task) | Una nueva instantánea |
| [Semilla](#seed) | Una nueva instantánea, o una comprobación, donde se llama **Semilla de las nuevas**, salvo que las preguntas del benchmark sean fijas |
| [Dirección del servidor](#server-address) | Ollama y Servidor local |
| [Perfil de ajustes](#settings-profiles), [Límite de tokens de salida](#output-token-cap), [Reintentos](#retries), [Tiempo de espera](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt del sistema](#system-prompt) | Proveedores en la nube, Ollama y Servidor local |
| [Esfuerzo de razonamiento](#reasoning-effort) | OpenAI, OpenRouter y Servidor local |
| [Guardar como predeterminado](#save-defaults) | Una nueva instantánea con un benchmark integrado |

Una programación repite las preguntas de su referencia, así que solo ofrece los ajustes de las solicitudes. La línea no aparece cuando no corresponde ninguna de estas opciones.

En un campo numérico, usa los botones de menos y más, haz clic en él para escribir un valor, o arrástralo. Un campo de texto con un contorno rojo contiene un valor que no se puede usar.

Una línea cerrada puede ocultar un valor incorrecto. Entonces el botón está gris, y un mensaje rojo cerca de él dice qué ocurre, por ejemplo **La temperatura debe estar entre 0 y 2.** Abre la línea para corregirlo.

En la terminal no hay nada plegado. `modelshot snapshot --help` muestra todos los ajustes.

### Tareas adicionales

Con ellas se añaden tareas más largas a un benchmark integrado. Cada una añade dos preguntas, una que se repite en cada comprobación y otra que es distinta cada vez.

- **Texto evaluado por criterios** pide una explicación corta según la normativa inventada de una empresa, y vale 3 puntos. Tiene que calificarla una persona o un segundo modelo. Hasta entonces muestra **A la espera de que una persona o un modelo juez la evalúe por criterios.** Consulta [Evaluar una respuesta](#review-an-answer).
- **Programa en Rust** pide un programa completo en el lenguaje Rust, y vale 31 puntos. Modelshot solo lo califica si permites que el programa se ejecute en un contenedor. Consulta [Ejecución de código](#code-execution).
- **Reparación de varios archivos** muestra tres archivos pequeños de Rust con dos errores y pide las reparaciones y los resultados, y vale 6 puntos. Modelshot la califica al momento y no ejecuta ningún código.

Una respuesta sin calificación hace que la instantánea sea **Parcial** y la deja fuera del [historial de puntuaciones](#score-history), aunque la evalúes más tarde. Añade las dos primeras solo si piensas calificarlas.

Una tarea adicional calificada quita también el margen de incertidumbre de la puntuación de las nuevas, porque no tiene una segunda pregunta de su tipo.

Con dificultad **Mixta**, todas ellas son de nivel 1 en **Rápido**, de nivel 2 en **Estándar** y de nivel 3 en **Exhaustivo**. Una [dificultad](#difficulty) fija también se aplica a ellas.

En la lista de preguntas se llaman **Explicación fundamentada**, **Entrada estándar en Rust** y **Reparación de un repositorio de Rust**. En la puntuación, cada una cuenta como una pregunta, sean cuales sean sus puntos.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Todas desactivadas | Activada o desactivada, cada una | Sí | Sí |

En la terminal, añade `--code`, `--writing` o `--repository` a `modelshot snapshot`.

### Dificultad

Aquí se decide lo difíciles que son las preguntas de un benchmark integrado, de 1 a 3. Los niveles más altos usan listas más largas, más reglas y documentos más largos.

- **Mixta** toma los tres niveles por turno. **Rápido** tiene entonces dos preguntas de cada nivel entre las repetidas y dos entre las demás. Déjala así si no tienes un motivo para elegir otra.
- **1** es corta. Todas las preguntas de **Rápido** juntas ocupan unos 1400 tokens.
- **2** queda en medio, con unos 5900 tokens.
- **3** contiene textos largos en los que hay que buscar. Todas las preguntas de **Rápido** juntas ocupan unos 26.000 tokens, y una sola puede tener 12.000. Eso lleva más tiempo, cuesta más con un proveedor de pago y tiene que caber en lo que tu modelo puede leer a la vez.

Elige un nivel fijo si un modelo lo resuelve todo con **Mixta**, o casi nada. Una puntuación que siempre es 100 % o 0 % no puede mostrar un cambio.

Los niveles son grados en la manera de construir las preguntas. Nadie ha medido lo difíciles que son para personas o modelos. El nivel 3 no es tres veces más difícil que el nivel 1.

Al [volver a comprobar](#recheck) se conserva la dificultad. Las instantáneas con dificultades distintas no se pueden comparar.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Mixta | Mixta, 1, 2 o 3 | No | Sí |

En la terminal, usa `modelshot snapshot --difficulty 2`.

### Intentos por pregunta

Cuántas veces responde el modelo a cada pregunta en una ejecución. Con varios intentos se ve si da siempre la misma respuesta.

Un modelo puede responder a la misma pregunta de dos maneras distintas. Con un solo intento no puedes distinguir un error estable de uno casual. Con varios, la puntuación de una pregunta es la media de sus intentos calificados, y los resultados muestran la variación dentro de cada pregunta. Consulta [Puntuación por habilidad](#scores-by-skill).

El número multiplica las solicitudes, el tiempo y el posible coste. **Rápido** con 3 intentos envía 36 solicitudes en lugar de 12. El panel dice entonces **3 intentos por pregunta, 36 en total.**

Cada intento es una solicitud aparte. El modelo no ve sus respuestas anteriores.

Un intento basta para una primera impresión. También es el único valor con el que una comparación muestra la prueba exacta. Al volver a comprobar se conserva el número, porque las instantáneas con números distintos no se pueden comparar.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 1 | De 1 a 10 | Sí | Sí |

En la terminal, usa `modelshot snapshot --repeats 3`.

### Semilla

Un número que decide qué preguntas se generan. El mismo número da otra vez las mismas preguntas, y otro número da preguntas distintas.

Deja el campo vacío. Muestra entonces **Automática**, y la semilla es la fecha y la hora del momento.

Escribe un número si quieres que otra persona reciba exactamente tus preguntas, o si quieres poner a prueba dos modelos con las mismas. Por ejemplo, `42` da siempre las mismas preguntas con el mismo tamaño, las mismas tareas adicionales y la misma dificultad, mientras la versión del generador de preguntas sea la misma.

La semilla no llega nunca al modelo, y no hace que las respuestas se repitan.

Al volver a comprobar, el campo se llama **Semilla de las nuevas**. Solo elige las preguntas nuevas, porque las repetidas quedan como están. Si con tu número se repitiera una pregunta anterior, Modelshot toma otro. Un mensaje que empieza por **Con la semilla** nombra tu número y el que se ha usado.

Un benchmark propio cuyas preguntas tienen una sola variante no tiene semilla. La instantánea muestra sus semillas en [Modelo y configuración](#model-and-configuration).

Si el texto no se puede usar, el campo recibe un contorno rojo y el panel muestra **La semilla debe ser un número entero de 0 a 18446744073709551615.** Corrige el número o vacía el campo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Automática | Vacío, o un número entero de 0 a 18446744073709551615 | No | Sí |

En la terminal, usa `modelshot snapshot --seed 42`.

### Perfiles de ajustes

Un perfil conserva con un nombre un grupo de límites y ajustes de generación. Con una sola elección vuelves a preguntar a cualquier modelo con los mismos ajustes, sin introducir cada valor a mano.

Un perfil contiene estos valores:

- [Límite de tokens de salida](#output-token-cap), [Máximo de solicitudes](#max-requests), [Reintentos](#retries) y [Tiempo de espera](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) y [Esfuerzo de razonamiento](#reasoning-effort)
- un [prompt del sistema](#system-prompt), si lo incluyes

No contiene el modelo, la dirección del servidor, el benchmark, los intentos, la semilla, la parada por gasto, una clave ni ningún permiso.

Para crear uno, pon los valores en el formulario y elige **Guardar como perfil…** en **Ajustes avanzados**. La ventana se abre con los valores del formulario. Introduce un **Nombre del perfil** de 80 caracteres como máximo, mira si los valores son los que quieres y elige **Guardar perfil**. Un campo que vacíes mantiene el valor predeterminado que muestra. **Incluir un prompt del sistema** está desactivado al principio. Si lo activas, el texto se envía con cada solicitud que use el perfil y se guarda en cada instantánea, así que no pongas nunca una clave en él.

Para usar uno, elígelo en la lista **Perfil de ajustes**. Pone todos los valores del perfil, y lo que el perfil no incluye vuelve a su valor predeterminado. Hay dos excepciones. Un prompt del sistema que hayas escrito se queda, salvo que el perfil traiga el suyo, y [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd) se queda. Tu consentimiento se retira, y no se envía nada.

La lista muestra qué hay en el formulario:

- **Ajustes predeterminados** significa que todos los valores son los predeterminados. Elígelo para volver a ellos.
- **Ajustes propios** significa que has cambiado valores sin un perfil.
- Un nombre significa ese perfil. Si después cambias un valor, al nombre le sigue **modificado**.

Las líneas de debajo de la lista dicen qué efecto tiene la elección, por ejemplo **Parcial: hace como máximo 5 de las 12 preguntas e intentos previstos.** o **Anthropic no admite esfuerzo de razonamiento, así que se omite.** Léelas, porque un perfil también puede quitar o subir un límite que habías puesto.

**Gestionar…** abre la ventana **Perfiles de ajustes**. También se llega a ella desde la [búsqueda](#find-anything). **Nuevo perfil** empieza uno con los campos vacíos. Selecciona un perfil para ver sus valores. **Usar este perfil** los pone en el formulario, y **Editar**, **Duplicar** y **Eliminar** hacen lo que dicen. **Deshacer** recupera un perfil eliminado mientras no hagas otra cosa ni cierres la ventana. Si editas un perfil que está en uso, el formulario se adapta.

Puedes tener hasta 200 perfiles. Están en el archivo `saved.json` de tu [carpeta de datos](#data-folder), como texto legible. La línea de comandos usa los mismos. [Guardar como predeterminado](#save-defaults) no recuerda qué perfil has usado. Con **Simulación** e **Importación de respuestas** no se envían solicitudes, así que un perfil no cambia nada allí.

En la terminal, `modelshot saved profile list` los muestra, y `modelshot snapshot --saved-profile NAME` usa uno.

### Dirección del servidor

Indica a Modelshot dónde escucha tu servidor local de modelos. Solo hace falta si el servidor no usa su dirección habitual en este ordenador.

El campo **Dirección del servidor en este ordenador** aparece con **Ollama** y **Servidor local**. Déjalo vacío si la dirección gris que muestra es la correcta:

- `http://127.0.0.1:11434` para Ollama
- `http://127.0.0.1:8080` para Servidor local

El número del final es el puerto, que es como el número de una puerta. El servidor suele mostrar su puerto cuando se inicia. Si el tuyo dice 1234, escribe `http://127.0.0.1:1234`.

Se admiten tres formas. Sustituye `PORT` por un número de 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

No pongas ninguna ruta, como `/v1`, ni la barra del final. Modelshot añade el resto. Una dirección de otro ordenador o de internet se rechaza, y también `https`. Un mensaje que empieza por **La dirección del servidor debe ser http://** muestra entonces un ejemplo de una dirección correcta.

Para probar la dirección, elige **Cargar modelos**. Si aparece una lista, el servidor responde. Consulta [Modelos de un proveedor](#models-of-a-provider).

La dirección pertenece a su proveedor. Si eliges otro proveedor, sale del formulario y vuelve cuando vuelves a él.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| La dirección habitual | Una dirección de este ordenador | Sí | Solo si escribes una |

En la terminal, usa `modelshot snapshot --endpoint URL`.

### Límite de tokens de salida

La respuesta más larga que el modelo puede dar a una pregunta, contada en tokens. Limita cuánto puede costar cada respuesta y corta una respuesta que se alarga demasiado.

Un token es una palabra o un trozo de una palabra. En inglés son unas cuatro letras, así que 512 tokens son unas 2000 letras. La mayoría de las respuestas de aquí son mucho más cortas.

Una respuesta que llega al límite recibe el estado **Cortada**. Modelshot conserva el texto, pero no le da calificación.

Sube el límite si ves ese estado. Ocurre a menudo con modelos que razonan antes de responder, porque muchos proveedores cuentan como salida el razonamiento oculto. Un modelo así puede agotar todo el límite y no devolver ningún texto. En ese caso, prueba con 4096.

Un límite más alto también sube lo máximo que puede costar una ejecución. La página de revisión muestra el límite multiplicado por el número de solicitudes como **tokens de salida como máximo**.

Los botones cambian el valor de 128 en 128.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 512 | De 1 a 32.768 | Sí | Sí |

En la terminal, usa `modelshot snapshot --max-output-tokens 2048`.

### Reintentos

Cuántas veces puede Modelshot volver a hacer la misma pregunta después de un fallo temporal. Nunca repite una pregunta porque la respuesta haya sido incorrecta.

Hay un reintento después de una conexión perdida, de un tiempo agotado, de una respuesta que dice que has enviado demasiadas solicitudes o de un error dentro del servidor. El primero espera medio segundo, el segundo un segundo y el tercero dos segundos. Si el proveedor pide una pausa más larga, Modelshot espera ese tiempo. Una pausa de más de 30 segundos, o más larga que tu [tiempo de espera](#timeout), termina la ejecución en lugar de esperar.

Usa 1 o 2 con una conexión o un proveedor que falla de vez en cuando. Deja 0 si prefieres una respuesta que falta a una segunda solicitud. El resultado muestra cuántos reintentos se han usado.

> Una solicitud que ha fallado se puede cobrar de todos modos, y también cada reintento.

Los reintentos también cuentan para el [Máximo de solicitudes](#max-requests).

Después de tres fallos idénticos seguidos, contando todas las preguntas, la ejecución se detiene, y las restantes figuran como **No enviada**. Los reintentos también cuentan. Una respuesta no válida, una negativa o una respuesta cortada no cuentan. Con 2 o 3 reintentos, una sola pregunta que falla siempre de la misma manera termina la ejecución.

Un valor en [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd) desactiva los reintentos.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 0 | De 0 a 3 | No | Sí |

En la terminal, usa `modelshot snapshot --retries 2`.

### Tiempo de espera

Cuántos segundos espera Modelshot una respuesta. Una respuesta que tarda más se pierde y cuenta como respuesta que falta, no como incorrecta.

El campo se llama **Tiempo de espera (s)**. Modelshot pide toda la respuesta de una vez, así que normalmente no empieza a llegar hasta que está completa. Si no ha empezado a llegar nada cuando se acaba el tiempo, o si empieza a llegar y después se para durante ese tiempo, el estado es **Tiempo agotado**. Un proveedor también puede comunicar que se le ha agotado su propio tiempo.

Súbelo para un modelo local lento, o para un modelo que razona mucho tiempo antes de responder. Si varias respuestas tienen el estado **Tiempo agotado**, prueba con 300. Un modelo en tu propio ordenador también puede necesitar más tiempo para la primera pregunta, mientras se carga.

Un tiempo de espera largo hace que dure más una ejecución con una conexión muerta. Después de tres tiempos agotados seguidos, la ejecución se detiene.

Un proveedor puede terminar y cobrar una respuesta que tú ya no esperas.

Los botones cambian el valor de 10 en 10.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 90 | De 1 a 900 segundos | No | Sí |

En la terminal, usa `modelshot snapshot --timeout-seconds 180`.

### Temperatura

La temperatura controla cuánto varía un modelo sus palabras. Con valores bajos, las respuestas a la misma pregunta se parecen más. Con valores altos, varían más.

Deja el campo vacío. Muestra entonces **Predeterminado**, Modelshot no envía ninguna temperatura, y decide el proveedor. Es lo adecuado si quieres ver el modelo como lo usa la mayoría de la gente.

Escribe `0` si quieres que las respuestas varíen tan poco como permita el modelo. No es una garantía. Muchos modelos pueden responder de maneras distintas también con 0.

Algunos modelos no admiten una temperatura. Entonces las solicitudes fallan con **Error del proveedor**. Modelshot no cambia nunca el valor por su cuenta para evitarlo. Vacía el campo y vuelve a empezar la ejecución.

Mantén el mismo valor en las instantáneas que quieras comparar. Un cambio de temperatura puede cambiar la puntuación sin que haya ningún cambio en el modelo.

Usa un punto para los decimales, como en `0.7`. Un valor que no se puede usar muestra uno de estos mensajes:

- **La temperatura debe ser un número de 0 a 2.**
- **La temperatura debe estar entre 0 y 2.**
- **Anthropic admite una temperatura entre 0 y 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | De 0 a 2, con Anthropic de 0 a 1 | No | Sí |

En la terminal, usa `modelshot snapshot --temperature 0`.

### Top p

Este ajuste limita un modelo a sus palabras más probables. Un valor bajo descarta las palabras poco habituales, y 1 las permite todas.

En cada paso, un modelo tiene una lista de posibles palabras siguientes, cada una con una probabilidad. Con `0.9`, elige solo entre las palabras más probables que juntas suman el 90 %.

Deja el campo vacío. Muestra entonces **Predeterminado**, Modelshot no envía ningún valor, y decide el proveedor.

Si quieres influir en cuánto varían las respuestas, cambia la [Temperatura](#temperature) o este valor, pero no los dos. Si no, no puedes saber cuál de ellos ha tenido efecto. Algunos modelos no admiten uno de ellos, o no admiten los dos a la vez, y entonces las solicitudes fallan.

Mantén el mismo valor en las instantáneas que quieras comparar.

Usa un punto para los decimales. Cualquier otra cosa muestra **Top p debe ser un número de 0 a 1.** o **Top p debe estar entre 0 y 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | De 0 a 1 | No | Sí |

En la terminal, usa `modelshot snapshot --top-p 0.9`.

### Esfuerzo de razonamiento

Con este ajuste dices a algunos modelos cuánto deben pensar antes de responder. Más esfuerzo puede resolver preguntas más difíciles, pero tarda más y normalmente usa más tokens de pago.

El campo solo aparece con **OpenAI**, **OpenRouter** y **Servidor local**. A los demás proveedores, Modelshot no les envía ningún esfuerzo, aunque quede en el formulario un valor de antes o un [perfil de ajustes](#settings-profiles) contenga uno.

- **Predeterminado** no envía nada, y decide el proveedor.
- **minimal**, **low**, **medium**, **high** y **xhigh** piden pensar cada vez más.

No todos los modelos conocen este ajuste, y no todos conocen las cinco palabras. Si el tuyo no las conoce, el proveedor puede rechazar la solicitud o ignorar el ajuste. Modelshot no puede saber si se ha ignorado.

El razonamiento oculto puede contar para el [límite de tokens de salida](#output-token-cap). Si eliges más esfuerzo y las respuestas pasan a estar **Cortadas**, sube el límite. Si pasan a **Tiempo agotado**, sube el [tiempo de espera](#timeout).

Dos instantáneas con esfuerzos distintos muestran el efecto del ajuste junto con cualquier cambio del modelo. Mantén el mismo si quieres seguir un solo modelo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | Predeterminado o uno de los cinco niveles | No | Sí |

En la terminal, usa `modelshot snapshot --reasoning-effort low`.

### Prompt del sistema

Una instrucción que el modelo recibe antes de cada pregunta, como un papel o una regla. Con ella puedes poner a prueba un modelo tal como lo usas en tu propio trabajo.

Déjalo vacío para una prueba sencilla del modelo. Rellénalo si tu aplicación envía siempre la misma instrucción y quieres saber cómo responde el modelo con ella.

Una instrucción puede bajar las puntuaciones sin que el modelo tenga ninguna culpa. Las preguntas piden formas exactas, como solo un número. Si tu texto dice «explica siempre tu respuesta», puede que respuestas correctas no tengan la forma que se pide.

El texto sale con cada pregunta y suma tokens de entrada cada vez. Una instrucción de 400 letras añade unos 100 tokens a cada solicitud.

> El texto completo se guarda en cada instantánea, legible para cualquiera que consiga el archivo. No pongas en él contraseñas, claves ni datos privados.

La página de revisión lo muestra otra vez en **Prompt del sistema incluido**.

Un prompt del sistema solo va al proveedor para el que lo escribiste. Si eliges otro proveedor, el texto sale del formulario, y una línea dice, por ejemplo, **El prompt del sistema era para Anthropic. OpenAI no lo recibe.** Elige **Enviarlo aquí también** si el otro proveedor puede tenerlo. Si vuelves al primer proveedor, el texto está ahí de nuevo.

Para conservar un prompt del sistema para otras ejecuciones, inclúyelo en un [perfil de ajustes](#settings-profiles).

Un texto demasiado largo muestra **El prompt del sistema supera los 16 KiB.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío | Hasta 16 KiB, unas 16.000 letras | No | Sí |

En la terminal, usa `modelshot snapshot --system TEXT`, o `--system-file FILE` si es más largo.

### Guardar como predeterminado

Este botón guarda las opciones principales del formulario, para que una nueva instantánea empiece con ellas la próxima vez que abras Modelshot. Las claves y los permisos no se guardan nunca.

| Se recuerda | No se recuerda |
| --- | --- |
| Proveedor e identificador del modelo | Dificultad y semilla |
| Tamaño del benchmark y tareas adicionales | Reintentos y tiempo de espera |
| Intentos por pregunta | Temperatura, top p y esfuerzo de razonamiento |
| Límite de tokens de salida | Prompt del sistema y el perfil de ajustes elegido |
| Dirección del servidor, si es un servidor local | Máximo de solicitudes y parada por gasto |

Después de elegirlo, un mensaje lo confirma: **Se han guardado el modelo, la dirección del servidor, el benchmark, las tareas adicionales, los intentos y el límite de tokens. Las claves y los permisos no se guardan nunca.**

El identificador del modelo no puede estar vacío. Si lo está, ves **Introduce un nombre de modelo antes de guardar estos valores predeterminados.** y no se guarda nada.

Para conservar varios modelos, o ajustes como la temperatura, usa [Modelos guardados](#saved-models) y [Perfiles de ajustes](#settings-profiles). Una clave de API solo se conserva con su propia casilla. Consulta [Recordar una clave](#remember-a-key).

Las opciones van al archivo `preferences.json` de tu [carpeta de datos](#data-folder). La línea de comandos usa el mismo archivo.

El botón está al final de **Ajustes avanzados**. No aparece cuando usas tu propio benchmark, al volver a comprobar, en una programación ni mientras el archivo de preferencias está dañado. Consulta [Preferencias dañadas](#damaged-preferences).

En la terminal, `modelshot config --provider PROVIDER --model MODEL` las guarda, y `modelshot config` las muestra.

### Preguntas de una ejecución

Un benchmark integrado pone a prueba seis habilidades, y cada pregunta tiene una sola respuesta conocida. La mitad de las preguntas se repite en cada comprobación, la otra mitad es nueva cada vez, y puedes leerlas todas antes de empezar.

Las que se repiten se llaman **Repetidas**. Son iguales palabra por palabra, así que cada respuesta se puede comparar con la anterior. Las demás se llaman **Nuevas**. Muestran si un resultado se mantiene también con preguntas que no estaban en la instantánea anterior. El panel que hay al lado del formulario las dibuja como cuadrados rellenos y vacíos.

Las seis habilidades se van turnando:

- **Iteradores de Rust** pregunta qué muestran unas pocas líneas de un programa.
- **Razonamiento con enteros** pide un cálculo. En el nivel 3 se llama **Flujo de inventario** y sigue las existencias de un almacén durante ocho días.
- **Precedencia** pide el orden de unas letras a partir de unas pistas.
- **Restricciones de JSON** pide filtrar y ordenar una lista y devolverla en una forma exacta.
- **Búsqueda en dos pasos** pide encontrar un valor en un texto largo, pasando por una segunda tabla.
- **Normativa ficticia** pide aplicar unas reglas inventadas a un caso.

Los números, los textos y las reglas se generan, así que saber cosas sobre el mundo no ayuda.

Primero van todas las preguntas repetidas y después todas las nuevas. Modelshot envía una pregunta cada vez y espera la respuesta. Cada solicitud contiene una sola pregunta. El modelo no ve las demás preguntas ni sus respuestas anteriores.

**Revisar preguntas** abre la lista. Con un proveedor en la nube o un servidor local y un benchmark integrado, está en la página de revisión, dentro de **Detalles de la solicitud y preguntas**. La primera línea resume el plan, por ejemplo **12 preguntas · niveles 1/2/3 · 6 repetidas (2/2/2) · 6 nuevas (2/2/2) · 12 intentos previstos**. Los números entre paréntesis cuentan las preguntas de los niveles 1, 2 y 3.

Debajo está cada pregunta con su nombre, como `replay-001`, su habilidad y su texto completo. **Mostrar todo el texto**, o un botón que dice el número de líneas, abre una larga, y **Mostrar menos** la cierra. Lo que ves es exactamente lo que se va a preguntar. Si cambias el formulario, las preguntas pueden cambiar. Las respuestas esperadas no se muestran.

En una programación, la lista se llama **Detalles del benchmark**. Dice **Las preguntas repetidas son siempre las mismas. Las nuevas se eligen al empezar la ejecución.** Con un benchmark integrado solo muestra las preguntas repetidas. Con tu propio benchmark muestra todas las variantes que puede hacer una ejecución.

Las preguntas de tu propio benchmark son las que hay en su archivo. Consulta [Variantes de una pregunta](#several-versions-of-a-question).

En la terminal, `modelshot snapshot --dry-run --show-questions` las muestra y no envía nada.

### Adónde van los prompts

Aquí ves quién recibe tus preguntas, antes de que se envíe nada. Un prompt es el texto que se envía a un modelo. La respuesta depende solo del proveedor que elijas.

El formulario ordena los proveedores en dos grupos. Los de **En la nube** son servicios en línea y **pueden hacer cargos en tu cuenta**. Los de **En este ordenador** no necesitan clave de API. El panel que hay al lado del formulario lo dice después para el que has elegido:

| Qué dice el panel | Proveedor | Quién recibe las preguntas |
| --- | --- | --- |
| **Se queda en este ordenador** | Simulación | Nadie. Las respuestas están preparadas de antemano. No se envía nada y no se cobra nada. |
| **Tú recoges las respuestas** | Importación de respuestas | Quien tú decidas. Modelshot no envía nada. Lo que pegas en un chat va al servicio que hay detrás. |
| **Va a un servidor de este ordenador** | Ollama, Servidor local | Solo ese servidor. Podría reenviar el texto a internet, por ejemplo si ofrece modelos en la nube. Modelshot no puede verlo, así que usa un servidor de confianza. |
| **Va a Anthropic**, o el nombre de otro proveedor en la nube | En la nube | Esa empresa, por una conexión cifrada con su dirección fija. OpenRouter pasa las preguntas a otro servidor. |

Cada solicitud a un modelo contiene:

- el identificador del modelo y el texto de una pregunta
- tu [prompt del sistema](#system-prompt), si has introducido uno
- el límite de tokens de salida, y la temperatura, top p o el esfuerzo de razonamiento si los has definido
- tu [clave de API](#api-key), solo con proveedores en la nube y solo para el proveedor al que pertenece

Las respuestas esperadas, las reglas de calificación, las pruebas ocultas y las semillas no se envían nunca al modelo que pones a prueba. Si más tarde inicias un [modelo juez](#ai-judge), ese segundo modelo recibe una respuesta redactada con su pregunta, su respuesta esperada y sus reglas. Ningún servidor de Modelshot recibe las preguntas, las respuestas ni las claves de una ejecución.

Otras solicitudes no contienen ninguna pregunta:

- **Cargar modelos** pide a un proveedor o a un servidor local su lista de modelos. A un proveedor en la nube le envía tu clave. Consulta [Modelos de un proveedor](#models-of-a-provider).
- Con **OpenRouter**, Modelshot puede preguntar una segunda vez para saber el coste de una solicitud.
- Con **Ollama**, pide la lista de modelos instalados antes y después de una pregunta.
- El [Marketplace](#marketplace-page) carga su lista pública, y un benchmark cuando lo lees o lo descargas allí. No se envía ninguna clave.
- Con una [cuenta en el marketplace](#marketplace-account), lo que publicas, valoras, escribes o avisas va allí cuando pulsas el botón que lo envía. Un benchmark publicado es público, con todas sus preguntas y respuestas.

En la terminal, añade `--dry-run` a `modelshot snapshot` y lee la línea que empieza por `Goes to`. No se envía nada.

### Ejecución de código

Con esta casilla, Modelshot puede ejecutar los programas que ha escrito el modelo, dentro de un contenedor cerrado, para poder calificarlos. Sin ella, los programas se guardan sin calificación.

Solo la tarea adicional **Programa en Rust** pide esos programas. Consulta [Tareas adicionales](#extra-tasks). La casilla está al lado del formulario con **Simulación**, si el benchmark tiene esa tarea, y siempre con **Importación de respuestas**, porque una hoja de respuestas puede contener esos programas. Con los demás proveedores, y en todas las programaciones, está en la página de revisión si el benchmark tiene la tarea.

La casilla **Ejecutar los programas en Rust solo con límites de Docker verificados** está vacía cada vez que abres la aplicación. Se vacía otra vez cuando sales de la página, cambias un límite o la clave, o inicias una ejecución. No se guarda nunca.

Un programa escrito por un modelo puede contener cualquier cosa, así que Modelshot no ejecuta nunca ninguno directamente en tu ordenador. Necesita Docker, otro programa que ejecuta software en contenedores, que están aislados de tus archivos. Para prepararlo:

1. Instala Docker en este ordenador, con contenedores de Linux. Un Docker de otro ordenador se rechaza.
2. Descarga la única imagen que acepta Modelshot. Una imagen es el contenido ya preparado de un contenedor. Modelshot no la descarga nunca por su cuenta.
3. Mira el resultado con `modelshot sandbox`. Nombra la imagen y después dice `Docker prerequisites available`, o `sandbox unavailable` con una lista de lo que hace falta.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Estas líneas son para una terminal en Linux o macOS. En Windows, escribe el número largo justo después de `sha256:`.

Cada programa tiene su propio contenedor, sin red y sin acceso a tus archivos. Puede usar un procesador, 768 MiB de memoria, 15 segundos para compilarse y 3 segundos para ejecutarse.

- Un programa que no se compila, o que se para con un error, no recibe puntos.
- Un programa que tarda demasiado no recibe calificación. La respuesta muestra **Se ha agotado el tiempo del entorno aislado. Sin puntuación de corrección.**
- Si la casilla estaba vacía, el programa se guarda sin calificación. La respuesta muestra **En esta ejecución no estaba permitido ejecutar código, así que este programa se ha guardado sin ejecutarlo.**
- Si Docker no estaba preparado, tampoco hay calificación. La respuesta muestra **No había ningún entorno aislado seguro, así que este programa no se ha ejecutado. El diagnóstico indica qué hace falta.**

**Pruebas y diagnóstico**, debajo de la respuesta, contiene los detalles. Si Docker no estaba preparado, enumera lo que necesita Modelshot. Si el programa se ha ejecutado, contiene todas las pruebas. Modelshot ejecuta entonces el programa una vez más con entradas pequeñas, para encontrar un ejemplo sencillo de un error. Eso no cambia la puntuación.

Decídelo antes de la ejecución. Un programa que se ha guardado sin ejecutarlo no se puede ejecutar más tarde. Solo una persona puede calificarlo todavía. Consulta [Evaluar una respuesta](#review-an-answer).

> Un contenedor no es una barrera perfecta. Comparte el núcleo de su sistema con otros programas, y nadie ha certificado esta protección de forma independiente. Si tienes dudas, deja la casilla vacía.

En la terminal, `modelshot sandbox` dice si aquí se pueden ejecutar programas, y `modelshot snapshot --execute-code` los ejecuta en una sola instantánea.

### Importación de respuestas

Para respuestas que recoges tú, por ejemplo de un chat o de un programa al que Modelshot no puede llegar. Modelshot escribe las preguntas en un archivo, tú rellenas las respuestas y él las califica.

1. Elige **Importación de respuestas** y un benchmark. **Rápido** son 12 respuestas que tienes que recoger.
2. Elige **Preparar hoja de respuestas…** y guarda el archivo. El cuadro de diálogo empieza en la carpeta `exports` y propone el nombre `answers.json`. Al lado aparece un segundo archivo, `answers.json.private.json`.
3. Abre `answers.json` en un editor de texto. Dale al modelo un `prompt` cada vez, a ser posible en un chat nuevo para cada uno, para que las respuestas anteriores no ayuden.
4. Pon cada respuesta en lugar de `null`, entre comillas dobles. Guarda el archivo.
5. Vuelve al formulario, elige **Importación de respuestas**, introduce un **Nombre del modelo** y elige **Importar respuestas…**. Selecciona `answers.json`.

Una entrada rellenada tiene este aspecto:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Escribe un salto de línea como `\n`, unas comillas dobles como `\"` y una barra invertida como `\\`. Deja `null` donde no tengas respuesta. Recibe el estado **Sin respuesta** y ninguna calificación. Unas comillas vacías cuentan como una respuesta y se califican como incorrectas.

No cambies nada más en el archivo, ni el orden ni las preguntas. Una respuesta puede ocupar hasta 32 KiB.

> El archivo que termina en `.private.json` contiene las respuestas esperadas. Consérvalo junto a la hoja, y no se lo des nunca al modelo ni a nadie que responda.

Las preguntas vienen de estos dos archivos, no de lo que muestre el formulario en el momento de importar. Si en la hoja hay un programa que calificar, marca su casilla antes de importar. Consulta [Ejecución de código](#code-execution).

Mensajes que puedes ver:

- **Hoja de respuestas guardada. Conserva en este ordenador el archivo .private.json que la acompaña y comparte solo prompts sueltos.** La hoja está lista.
- **ya existe. Elige otro nombre de archivo para conservar el original.** No se ha escrito nada.
- **no coincide la pregunta, el prompt o el intento, o la respuesta supera los 32 KiB.** El principio de la frase nombra la entrada que tienes que corregir.
- **JSON no válido o tipo de campo inesperado** y un número de línea señalan un error al escribir, a menudo unas comillas dobles que faltan o un salto de línea que no está escrito como `\n`.
- **Hace falta el archivo** y un nombre que termina en `.private.json` significan que el segundo archivo no está junto a la hoja.
- **el archivo privado de soluciones que está junto a ella no se corresponden** significa que los dos archivos vienen de hojas distintas. Usa los dos que se guardaron a la vez.
- **debe tener 12 entradas, pero tiene 11** significa que se ha quitado o añadido una entrada.

Modelshot no puede verificar quién ha dado las respuestas. Para repetir una instantánea así, elige **Volver a comprobar** y prepara allí una hoja. Una programación no puede hacerlo.

En la terminal, `modelshot prepare --out FILE` escribe la hoja, y `modelshot import FILE --model NAME` la lee.

## Revisar y ejecutar

### Revisión antes de enviar

La última página antes de una ejecución. Muestra cuántas solicitudes y cuántos tokens puede usar la ejecución como máximo. Ninguna pregunta sale de este ordenador hasta que eliges el botón que hay en ella.

Se llega aquí con **Revisar instantánea** o **Revisar programación**. La página aparece con los proveedores en la nube y los servidores locales, y en todas las programaciones. Una sola instantánea de una simulación empieza sin ella, y también la [Importación de respuestas](#manual-import). Arriba está la nota **Todavía no se ha enviado ninguna pregunta**. **Atrás** vuelve al formulario con todo lo que habías introducido.

Debajo del modelo y su proveedor hay tres cantidades. Esto es lo que dicen con **Rápido**:

- **12 solicitudes como máximo** es el número de preguntas multiplicado por los intentos. Cada reintento que permitas suma otra vez el mismo número, así que con 1 reintento son 24. El [Máximo de solicitudes](#max-requests) puede bajarlo.
- **6144 tokens de salida como máximo** es ese número multiplicado por el [límite de tokens de salida](#output-token-cap). La mayoría de las respuestas son mucho más cortas.
- **tokens de entrada** es una estimación de lo que se envía, con tu prompt del sistema y todos los reintentos posibles. Cuenta cuatro bytes de texto, unas cuatro letras en inglés, como un token. El número real puede ser distinto, sobre todo con código y con otros idiomas. Un límite de solicitudes no baja este número.

Una programación muestra el número de ejecuciones, las solicitudes de todas las ejecuciones juntas y los tokens de salida de una ejecución. La entrada estimada de una ejecución está en **Detalles de la solicitud y preguntas**. Una programación simulada muestra **0 solicitudes**, porque no se envía nada.

Modelshot no muestra ningún precio, porque no conoce los precios de los proveedores. Para una estimación aproximada de lo máximo que puede costar, busca allí los precios de la entrada y de la salida. Multiplica cada cantidad de tokens por su precio y suma las dos. En una programación, multiplica la suma por el número de ejecuciones.

El resto de la página:

- **Destino** es la dirección de un servidor local.
- **Límites** contiene el [Máximo de solicitudes](#max-requests) y, con OpenRouter, [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd). Aquí puedes cambiar los dos.
- **Prompt del sistema incluido** muestra tu instrucción completa. La línea solo está ahí si has escrito una.
- **Detalles de la solicitud y preguntas** muestra los ajustes y todas las preguntas. Consulta [Detalles de la solicitud](#request-details).

El panel que hay al lado depende del proveedor:

- **Autorizar** es para los proveedores en la nube. Pide tu clave y tu consentimiento. Consulta [Autorizar una ejecución](#authorize-a-run).
- **Todo listo** es para los servidores locales y las simulaciones. Dice adónde van las preguntas. Con un servidor local dice también **Gasto exacto no disponible.** Modelshot no puede ver si ese servidor reenvía las preguntas a un servicio de pago.
- **Ejecución de código** aparece si el benchmark contiene programas. Consulta [Ejecución de código](#code-execution).

**Crear instantánea** empieza la ejecución, e **Iniciar programación** inicia una programación. Si un recuadro rojo explica un problema, el panel dice **Corrige el problema que se indica junto a este panel para continuar.** Corrige el límite en esta página, o elige **Atrás** y corrige el formulario.

En la terminal, añade `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Muestra la revisión y no envía nada.

### Máximo de solicitudes

El mayor número de solicitudes que puede enviar una ejecución. La ejecución termina cuando se alcanza. No limita el dinero, porque cada solicitud puede costar una cantidad distinta.

El campo está en la página de revisión, en **Límites**. Déjalo vacío para hacer todas las preguntas. Entonces muestra **Plan completo**.

Escribe un número pequeño para una primera prueba. Con `2`, Modelshot envía dos solicitudes, y averiguas si funcionan la clave, el modelo y los ajustes. Las demás preguntas figuran como **Límite de la ejecución**, y la instantánea recibe la etiqueta **Parcial**.

Si el número es demasiado pequeño para todo el plan, un recuadro rojo dice hasta dónde llega, por ejemplo **PARCIAL · Como máximo 2/12 preguntas (2 repetidas + 0 nuevas), 2/12 intentos. Los reintentos consumen solicitudes. Un límite de solicitudes no limita el coste.** Aun así puedes empezar. Las preguntas repetidas, las que vuelven en cada comprobación, se hacen primero.

Cada [reintento](#retries) cuenta como una solicitud, así que una ejecución también puede llegar al límite sin ese recuadro. En una programación, el número vale para cada ejecución y no para todas juntas.

Una comprobación y una programación empiezan con el número de la instantánea que repiten. Por eso, vacía el campo después de una prueba. Un [perfil de ajustes](#settings-profiles) también puede contener el número. Un cambio en la página de revisión retira tu consentimiento.

Una entrada incorrecta muestra **El máximo de solicitudes debe ser un número entero positivo.** o **El límite de solicitudes debe ser al menos 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío, el plan completo | Un número entero a partir de 1 | No | Sí |

En la terminal, usa `modelshot snapshot --max-requests 20`.

### Detener al llegar a este coste comunicado (USD)

Una ejecución termina cuando los costes que comunica OpenRouter llegan a este importe en dólares estadounidenses. La última solicitud puede superarlo, así que es una parada y no un límite garantizado.

El campo está en la página de revisión, en **Límites**. Solo existe con **OpenRouter**, porque ningún otro proveedor comunica el coste de cada solicitud.

Modelshot suma los costes después de cada respuesta. Con `0.50`, se detiene antes de la siguiente pregunta cuando se han comunicado 0,50 USD o más. Las preguntas restantes figuran como **Límite de la ejecución**.

La ejecución también se detiene si falta un coste, o si OpenRouter dice que otra cuenta tuya paga una parte. Modelshot no inventa ningún importe. Una solicitud que ha fallado no tiene coste comunicado, así que un solo fallo termina la ejecución. En ese caso, un importe más alto no ayuda.

Un importe aquí desactiva los [reintentos](#retries).

En una programación, el importe vale para todas las ejecuciones juntas, y la página dice **El umbral en USD se aplica a toda la programación.** Cada ejecución empieza con lo que han dejado las anteriores.

Al volver a comprobar, se empieza con el importe de la instantánea que se repite. Si esa instantánea viene de una programación, es el saldo con el que empezó su ejecución, que puede ser muy pequeño. La página dice entonces **Este importe viene de la referencia. En una programación es el saldo que quedaba para su última ejecución.** Mira el importe antes de empezar.

> Para tener un límite firme, pon también uno en tu cuenta del proveedor.

Una entrada incorrecta muestra **El umbral de parada debe ser un importe positivo en USD.** o **El importe de la parada por gasto debe ser mayor que cero USD.** Un cambio retira tu consentimiento.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío, sin parada | Más de 0, con un máximo de 18 decimales | No | Sí, como **Parada por gasto** |

En la terminal, usa `modelshot snapshot --stop-at 0.50`.

### Detalles de la solicitud

Aquí están los ajustes y los límites que acompañan a las solicitudes, y todas las preguntas. Léelo para tener la seguridad de que la ejecución usa lo que querías.

Abre la línea **Detalles de la solicitud y preguntas** en la página de revisión:

- **Entrada** es el tamaño estimado de todo lo que se puede enviar, en tokens, con tu prompt del sistema y todos los reintentos posibles. «Sin contar los que añade el proveedor» significa que no se incluye lo poco que un proveedor añade alrededor de cada pregunta.
- **Límites** muestra el [tiempo de espera](#timeout), los [reintentos](#retries) y el límite de solicitudes.
- **Parada por gasto** muestra el importe al que se detiene la ejecución, si has puesto uno. «Se verifica después de cada solicitud» significa que se mira después de cada respuesta.
- **Temperatura**, **Top p** y **Esfuerzo de razonamiento** aparecen si los has definido.
- **Límite de salida** es el [límite de tokens de salida](#output-token-cap).
- **Herramientas** dice **Desactivadas**. El modelo no puede buscar en la web ni ejecutar programas a través de Modelshot.
- **Sin definir** enumera los ajustes que no se envían. Los decide el proveedor, que puede cambiar de criterio más adelante.

Para cambiar un ajuste, elige **Atrás**. En esta página solo se pueden cambiar los valores de **Límites**.

**Revisar preguntas** muestra cada pregunta completa. En una programación se llama **Detalles del benchmark** y solo muestra lo que se puede saber antes de la ejecución. Con un benchmark integrado, son las preguntas que se repiten, porque cada ejecución saca otras nuevas para el resto. Con tu propio benchmark ves todas las variantes de sus preguntas. Consulta [Preguntas de una ejecución](#questions-in-a-run).

Los mismos ajustes se guardan con las respuestas. Consulta [Modelo y configuración](#model-and-configuration).

En la terminal, `modelshot snapshot --dry-run --show-questions` los muestra.

### Autorizar una ejecución

Tu consentimiento para enviar las preguntas a un proveedor en la nube y para pagar las respuestas. Modelshot lo pide antes de cada ejecución o programación y no lo recuerda nunca.

El panel **Autorizar** de la página de revisión necesita dos cosas:

1. Una clave en **Clave de API**. Si ya has escrito o guardado una para este proveedor, o la tienes en el entorno, se usa esa. La línea de debajo del campo dice qué clave es. Consulta [Clave de API](#api-key).
2. Una marca en **Autorizo el envío de estos prompts y el pago de esta ejecución.** En una programación dice **Autorizo el envío de prompts y el pago de todas las ejecuciones de esta programación.** Un solo consentimiento vale entonces para todas sus ejecuciones.

El botón está gris hasta que tienes las dos. La línea de debajo dice qué falta: **Falta una clave de API.**, **Falta tu autorización.** o **Faltan una clave de API y tu autorización.**

La casilla se vacía cuando cambias un límite o la clave, o sales de la página. Por eso, márcala al final.

Una nota dice lo que se sabe del coste:

- Con Anthropic, OpenAI y Google Gemini empieza por **Gasto exacto no disponible.** No comunican el coste de cada solicitud, así que mira la página de facturación de tu cuenta.
- OpenRouter comunica el coste de cada solicitud. Pueden faltar algunos costes, y las cuentas vinculadas de otras empresas pueden cobrar aparte.

> Modelshot no puede prometer lo que costará una ejecución. Antes de empezar, pon un límite de gasto en tu cuenta del proveedor.

Si hay activa una programación con el mismo proveedor, el panel dice **La programación en marcha usa su propia copia de la clave con la que empezó, hasta que la detengas.** Un cambio de la clave aquí no llega a esa programación.

Los servidores locales y las simulaciones no necesitan ni una clave ni un consentimiento.

En la terminal, `modelshot snapshot --allow-remote` da el permiso solo para esa ejecución. Después de `modelshot watch` vale para toda la programación.

### Una ejecución en curso

Esta página muestra por dónde va una ejecución mientras el modelo responde. Puedes detenerla en cualquier momento y conservar todas las respuestas que ya han llegado.

La página muestra el proveedor, el modelo, un cuadrado por cada respuesta, **Respuesta 5 de 12** y el tiempo transcurrido. Las preguntas salen de una en una. La barra lateral y los atajos esperan hasta que termina la ejecución, salvo **Manual** y F1, que abren este manual al lado de la ejecución. Puedes minimizar la ventana.

**Detener tras esta solicitud** termina la ejecución. Una solicitud que esté en curso puede terminar de todos modos, y su respuesta se guarda. Con un proveedor en la nube puede costar dinero. Si Modelshot está esperando antes de otro intento, la espera termina al momento y no se envía nada más. Las preguntas que no se han hecho reciben el estado **Cancelada**, y lees **Ejecución detenida. Las respuestas que han llegado están guardadas en esta instantánea.** Si no ha llegado ninguna, dice **La ejecución se ha detenido antes de que llegara ninguna respuesta. En la instantánea, todas las preguntas figuran sin respuesta.**

Si cierras la ventana, Modelshot pregunta antes. **Cerrar** detiene entonces la ejecución igual que este botón, termina también una programación activa y cierra la ventana cuando las respuestas están guardadas. Consulta [Cerrar Modelshot](#closing-modelshot).

Una ejecución también termina antes de tiempo por sí sola:

- después de tres fallos iguales seguidos, si son **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** o **Error del proveedor**. Cada reintento también cuenta.
- cuando el proveedor rechaza la clave, o una respuesta la contiene
- cuando el proveedor pide una pausa de más de 30 segundos, o más larga que tu tiempo de espera
- al llegar al límite de [Máximo de solicitudes](#max-requests) o de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd)

En todos los casos la instantánea se guarda, y cada pregunta sin respuesta tiene un estado que dice por qué. Consulta [Estados de las respuestas](#response-statuses).

Cuando termina la ejecución, se abre su resultado. Después de volver a comprobar, se abre la comparación con la instantánea anterior. Si no ha llegado completa ninguna respuesta, un mensaje rojo dice **No se ha podido calificar ninguna respuesta.** con el motivo, por ejemplo **El proveedor no ha aceptado la clave de API (HTTP 401).** Termina con **Todo lo recibido está guardado en «Instantáneas».** Consulta [Las solicitudes fallan](#requests-fail).

Con un proveedor en la nube o un servidor local, cada respuesta se escribe al momento en un archivo. Si el ordenador se queda sin corriente, o la instantánea no se puede guardar al final, puedes recuperar las respuestas que hayan llegado hasta entonces. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Una ejecución de una programación, en cambio, trabaja en segundo plano. Consulta [Programación activa](#active-schedule).

En la terminal, cada respuesta muestra una línea, y Ctrl y C terminan la ejecución después de la solicitud en curso.

## Repetir y programar

### Volver a comprobar

Con este botón se hacen otra vez las preguntas de una instantánea anterior y se comparan las respuestas. Así averiguas si un modelo sigue respondiendo como antes.

1. Abre una instantánea y elige **Volver a comprobar** en la parte de arriba.
2. Mira **Modelo al que preguntar**. Normalmente lo dejas como está.
3. Elige **Revisar instantánea** y sigue como con una nueva instantánea. Un proveedor en la nube necesita otra vez tu clave y tu consentimiento. Una simulación empieza al momento con **Crear instantánea**.
4. Cuando termina la ejecución, se abre la comparación. Consulta [Comparar dos instantáneas](#compare-two-snapshots).

Las [preguntas repetidas](#words-used-in-the-app) vuelven palabra por palabra. Las preguntas nuevas son otras, y ninguna estaba en la instantánea que repites. Un benchmark con preguntas fijas las repite todas.

Qué muestra la página **Volver a comprobar instantánea**:

- **Preguntas que repetir** nombra la instantánea, con su hora y las etiquetas **Parcial** y **Simulada**.
- **Modelo al que preguntar** dice **El mismo modelo de la referencia.** o **No es el modelo de la referencia. El resultado comparará dos modelos.** La referencia es la instantánea que repites. La línea dice también si has quitado su prompt del sistema.
- **Cambiar modelo** te permite hacer las mismas preguntas a otro modelo. Con un proveedor en la nube, el campo **Clave de API** está debajo. Si eliges otro proveedor, el nombre del modelo, la [dirección del servidor](#server-address) y el [prompt del sistema](#system-prompt) de la instantánea anterior no se trasladan. Para usar el prompt también con el otro proveedor, elige **Enviarlo aquí también**.
- **Ajustes avanzados** empieza con los ajustes de la instantánea anterior, incluido su prompt del sistema. Déjalo todo como está si quieres ver cambios en el modelo y no en los ajustes. **Semilla de las nuevas** elige las preguntas nuevas. Consulta [Semilla](#seed).

Los límites de la instantánea anterior vuelven en la [página de revisión](#review-before-sending), también un [Máximo de solicitudes](#max-requests) pequeño que venga de una prueba. No puedes cambiar el benchmark, las tareas adicionales, la dificultad ni el número de intentos. Si no, las dos instantáneas no se podrían comparar.

Tu referencia cambia cuando termina la ejecución. La instantánea que has repetido queda entonces fijada como [referencia](#baseline), también si has detenido la ejecución antes de tiempo o si no ha llegado completa ninguna respuesta. Un ejemplo o un archivo de otra carpeta ocupa ese lugar solo hasta que cierras Modelshot. Si sales de esta página antes de la ejecución, con **Empezar una nueva** o abriendo otra página, vuelve tu referencia anterior. Tu propio formulario para una nueva instantánea está como lo dejaste.

Si eliges **Volver a comprobar** en una comparación, se repite la instantánea **Última**. Para medir siempre respecto a la misma referencia, abre esa instantánea y vuelve a comprobarla allí.

**Una simulación no se puede comparar con una ejecución real.** aparece si mezclas las dos. Aun así puedes ejecutarla, pero no obtienes ninguna comparación.

Una instantánea de [Importación de respuestas](#manual-import) te da una hoja de respuestas nueva en lugar de una ejecución. Los archivos de la primera versión de Modelshot no tienen **Volver a comprobar**.

Una sola comprobación con una puntuación más baja no prueba que el modelo haya cambiado. Consulta [Antes de sacar conclusiones](#before-you-conclude).

En la terminal, `modelshot recheck SNAPSHOT` repite una. `latest` y `baseline` también sirven como nombres.

### Programación

Una programación repite una instantánea a intervalos fijos, por ejemplo una vez al día durante una semana. Solo funciona mientras Modelshot sigue abierto.

Una programación es útil para un modelo del que dependes, porque un cambio aparece sin que tengas que acordarte. Abre **Programación** en la barra lateral, o pulsa Ctrl y 3.

Si no hay ninguna referencia, la página pregunta **¿Qué instantánea debe repetir?** Elige una de la lista. Contiene tus 12 instantáneas más recientes, y la que eliges queda fijada como [referencia](#baseline). Si quieres una más antigua, fíjala antes en la [página de instantáneas](#snapshots-page). **Elegir archivo…** toma una instantánea de otra carpeta, que es la referencia hasta que cierras Modelshot. La misma pregunta aparece si la instantánea fijada es de la primera versión de Modelshot, porque no se puede repetir. Si no hay ninguna instantánea guardada, lees **Primero crea una instantánea**.

Después rellena **Programar comprobaciones** de arriba abajo:

- **Preguntas que repetir** muestra la referencia. **Elegir otra** abre de nuevo la lista, y **Mantener la actual** la cierra.
- **Modelo al que preguntar** y **Cambiar modelo** funcionan como al [volver a comprobar](#recheck).
- **Cuándo** tiene tres opciones: [Intervalo](#interval), [Número de ejecuciones](#number-of-runs) y [Primera ejecución](#first-run).
- **Ajustes avanzados** contiene los ajustes de las solicitudes, para los proveedores en la nube y los servidores locales. Empiezan con los de la referencia.
- **Detalles del benchmark** muestra las preguntas de una simulación o de tu propio benchmark. En los demás casos está en la página de revisión.

El panel cuenta las preguntas y muestra el plan, por ejemplo **7 ejecuciones, una cada día** y **Primera ejecución dentro de 1 día, la última dentro de 7 días.** Elige **Revisar programación**, mira las cantidades y elige **Iniciar programación**. Con un proveedor en la nube, un consentimiento y una clave valen para toda la programación. La programación conserva en memoria su propia copia de la clave hasta que se detiene. Si abres otra página antes de iniciarla, el modelo y los ajustes vuelven a ser los de la referencia.

Cada ejecución repite las preguntas repetidas y saca otras nuevas que no estaban en la ejecución anterior. Se guarda como cualquier otra instantánea. Tu referencia sigue siendo la misma, así que puedes comparar todas las ejecuciones con ella.

Una programación no puede mezclar respuestas simuladas y reales. En ese caso, la página dice por qué:

- **La referencia es una simulación. Primero crea una instantánea con OpenAI y después prográmala.** El nombre es el de tu proveedor. **Crear esa instantánea** abre el formulario para hacerlo, con el modelo que habías elegido.
- **La referencia tiene respuestas reales. Una simulación no puede repetirla.** Elige un modelo real, u otra instantánea que repetir.

**Las importaciones de respuestas no se pueden programar. Elige otro proveedor.** aparece con [Importación de respuestas](#manual-import).

> Una programación no sobrevive al cierre de la aplicación. Modelshot no instala nada que funcione en segundo plano, no se inicia solo y no mantiene despierto el ordenador. Desactiva la suspensión automática si una ejecución tiene que ser puntual.

Si una programación ha terminado mientras estabas en otra página, esta te dice cómo, hasta que cierres el mensaje o inicies otra. Consulta [Programación activa](#active-schedule).

Para hacer repeticiones sin la ventana, la línea de comandos tiene un comando parecido. Consulta [Comandos para crear y repetir instantáneas](#capture-and-repeat-commands).

En la terminal, `modelshot watch SNAPSHOT --every 6h` mantiene la programación mientras el comando esté en marcha.

### Intervalo

El tiempo que pasa desde el comienzo de una ejecución programada hasta el comienzo de la siguiente. Los intervalos más cortos descubren antes un cambio y envían más solicitudes.

La opción se llama **Intervalo**. Elige **1 hora**, **6 horas**, **1 día** o **1 semana**, o escribe otro en el campo que hay al lado. Escribe un número entero y una letra, sin espacio:

- `s` para segundos
- `m` para minutos
- `h` para horas
- `d` para días
- `w` para semanas

Por ejemplo, `30m` es cada 30 minutos y `2d` es un día sí y otro no. `1.5h` no funciona, pero `90m` sí.

Un día es un buen comienzo para un modelo de pago. Una ejecución cada hora envía 24 veces más solicitudes.

Si una ejecución dura más que el intervalo, las horas perdidas se omiten y no se recuperan. La siguiente ejecución empieza a la siguiente hora prevista. Nunca hay dos ejecuciones a la vez.

Mientras el ordenador está en suspensión, no empieza ninguna ejecución. Si le tocaba a alguna en ese tiempo, empieza más o menos medio minuto después de que el ordenador se reactive. Las demás que se han perdido se omiten, y las siguientes mantienen su hora habitual. La página [Programación](#active-schedule) muestra cuándo empieza la próxima.

Una entrada incorrecta muestra **Introduce un intervalo de entre 1 segundo y 365 días, como 30m.** El botón sigue gris, y la línea de debajo dice **Corrige el intervalo para continuar.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| `24h` | De 1 segundo a 365 días | No | No |

En la terminal, usa `modelshot watch SNAPSHOT --every 6h`, con `s`, `m`, `h`, `d` o `w` después del número.

### Número de ejecuciones

Cuántas instantáneas crea la programación antes de terminar. De todas ellas juntas depende el mayor número de solicitudes que se te pueden cobrar.

La opción se llama **Ejecuciones**. La primera ejecución cuenta, también con **Empezar ahora**. El panel dibuja un punto por cada ejecución, hasta 12, y un número como **+18** para el resto.

Con **Intervalo** en **1 día** y 7 ejecuciones, la programación dura una semana. Con **Rápido**, son 7 veces 12, es decir, 84 solicitudes como máximo sin reintentos. La página de revisión muestra este total antes de que empieces.

Todas las programaciones tienen un final. Para seguir después de la última ejecución, inicia otra.

Unas pocas ejecuciones ya te ayudan. Muestran cuánto se mueve la puntuación mientras no ha cambiado nada. Sin eso no puedes juzgar una bajada posterior.

Después de la última ejecución lees **La programación ha terminado. Sus 7 ejecuciones están guardadas en «Instantáneas».** Esto no dice que se hayan calificado todas las respuestas. Busca la etiqueta **Parcial** en la lista de esa página.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 7 | De 1 a 100.000 | No | No |

En la terminal, usa `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primera ejecución

Aquí decides si la programación empieza al momento o espera un intervalo. En los dos casos, la primera ejecución cuenta para el número de ejecuciones.

- Con **Empezar ahora** marcado, la primera ejecución empieza en cuanto eliges **Iniciar programación**. Úsalo si la referencia es antigua, o para ver enseguida si funciona la conexión.
- Sin esa marca, la primera ejecución empieza después de un intervalo. Con **Intervalo** en **1 día**, es mañana a la misma hora. Úsalo si acabas de crear la referencia.

El panel muestra el efecto. Con 7 ejecuciones, una cada día, dice **Primera ejecución ahora, la última dentro de 6 días.** o **Primera ejecución dentro de 1 día, la última dentro de 7 días.**

No puedes escribir una hora del día. Para hacer una ejecución todas las mañanas a las nueve, inicia la programación a las nueve.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Desactivado | Activado o desactivado | No | No |

En la terminal, `modelshot watch SNAPSHOT --every 6h --start-now` empieza al momento.

### Programación activa

Aquí ves cuándo empieza la próxima ejecución programada y cuántas se han iniciado. Mientras tanto puedes trabajar en cualquier otra página, siempre que Modelshot siga abierto.

Mientras hay una programación puesta, la página **Programación** tiene la etiqueta **En marcha** y muestra:

- **Próxima ejecución**, por ejemplo **dentro de 5 h 59 min**, o **En curso** y **Respuesta 4 de 12** mientras se está haciendo una ejecución
- una fila de puntos para las 12 primeras ejecuciones, rellenos los de las que se han iniciado
- la cuenta, por ejemplo **2 de 7 ejecuciones iniciadas, una cada 6 horas**
- **Modelo**, que es el proveedor y el modelo
- **Se compara con**, que es la instantánea que repite la ejecución actual o la próxima: al principio la referencia, después la ejecución anterior
- **Clave de API**, si la programación conserva una copia de tu clave
- **Parada por gasto**, que es el importe que queda, si has definido [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd)

En la barra lateral, la palabra que hay junto a **Programación** te dice el estado desde cualquier página. **Activa** significa que la programación espera su próxima ejecución. Una cuenta como **3/12** significa que hay una ejecución en curso y que han llegado 3 de 12 respuestas. **Deteniendo** significa que has detenido la programación y que su última solicitud sigue en curso. Si la barra lateral solo muestra signos, un punto ocupa el lugar de la palabra.

Los resultados van a **Instantáneas** y no cambian la página en la que estás. Para ver qué ha cambiado, abre uno y elige **Comparar**. Se compara entonces con tu referencia.

**Detener programación** la termina en cualquier momento. Una ejecución en curso termina después de la solicitud actual, y sus respuestas se guardan en **Instantáneas**. Para cambiar algo en una programación, detenla e inicia otra nueva. Solo puede haber una a la vez.

Entre dos ejecuciones puedes crear otras instantáneas. Si una sigue en curso cuando toca una ejecución programada, la ejecución programada espera. Si intentas empezar una durante una ejecución programada, solo lees **Ya hay una ejecución en curso.** Tu propia ejecución puede fallar o detenerse sin que termine la programación.

Si cierras Modelshot, te pregunta **¿Cerrar Modelshot?** y dice qué termina, como el número de ejecuciones que quedan. **Mantener abierto** vuelve atrás, y **Cerrar** termina la programación. Si hay una ejecución en curso, la ventana sigue abierta hasta que se guardan las respuestas que han llegado, y después se cierra sola. Consulta [Cerrar Modelshot](#closing-modelshot). Minimizar la ventana no afecta en nada.

La programación también termina por sí sola. El mensaje aparece en la página **Programación**. Si estás en otra página, aparece también allí.

- **La programación ha terminado. Sus 7 ejecuciones están guardadas en «Instantáneas».** Se han hecho todas las ejecuciones.
- **La programación se ha detenido.** Algo ha ido mal, y las palabras siguientes dicen qué.

| Después de «La programación se ha detenido» | Qué significa |
| --- | --- |
| **El gasto comunicado por el proveedor ha llegado al umbral de parada de la sesión.** | El importe en dólares estadounidenses se ha agotado. |
| **El proveedor no ha comunicado todo el coste de la última ejecución, así que la parada por gasto no puede funcionar.** | Faltaba un coste, o hay otra cuenta que paga una parte. Mira el coste en tu cuenta antes de volver a empezar. |
| **La ejecución ha fallado o se ha detenido antes de tiempo. Comprueba el estado de las respuestas y el endpoint antes de volver a empezar.** | No ha llegado completa ninguna respuesta, no se han enviado algunas preguntas, o una respuesta contenía tu clave de API y se ha descartado. |
| **No se ha podido calificar ninguna respuesta.** | Ha fallado toda la ejecución. Después viene el motivo, como una clave rechazada. |

Después de los dos últimos, abre la instantánea más reciente y lee sus [estados](#response-statuses). Consulta también [Las solicitudes fallan](#requests-fail). Las preguntas que quedan fuera por el [Máximo de solicitudes](#max-requests) no terminan una programación.

En la terminal, una línea muestra cuándo toca la próxima ejecución, y Ctrl y C terminan la programación.

## Leer los resultados

### Página de resultados

Esta página muestra las puntuaciones de una instantánea, o de dos una al lado de la otra, y lleva a cada una de las respuestas. Empieza aquí para ver qué ha encontrado una ejecución.

Una [instantánea](#words-used-in-the-app) es una ejecución guardada. Esta página se abre cuando termina una ejecución que has iniciado, o cuando abres una instantánea. Si dice **No hay ninguna instantánea abierta**, elige **Mostrar instantáneas** y selecciona una.

En la parte de arriba de la página:

- El nombre del modelo, el proveedor y la hora. La hora está en UTC, así que puede no coincidir con tu reloj. Deja el puntero sobre el nombre para verlo entero.
- **Simulada** señala respuestas preparadas de antemano. **Parcial** señala una ejecución con respuestas que faltan o sin calificar. **Recuperada** señala una ejecución que se ha recompuesto después de una interrupción y tiene todas las calificaciones. Consulta [Etiquetas «Simulada» y «Parcial»](#simulated-and-partial-tags).
- **Volver a comprobar** abre el formulario para hacer otra vez las mismas preguntas. Consulta [Volver a comprobar](#recheck).
- **Exportar informe** guarda el resultado en un archivo. Consulta [Exportar un informe](#export-a-report).
- El signo del marcador fija esta instantánea como [referencia](#baseline). En la propia referencia, elegirlo no cambia nada. Se deja de fijar en la [página de instantáneas](#snapshots-page).
- **Esta instantánea** y **Comparar** cambian entre una y dos instantáneas. Consulta [Comparar dos instantáneas](#compare-two-snapshots).

Debajo hay tres pestañas. Pulsa `1`, `2` o `3` para cambiar de una a otra mientras no estés escribiendo.

- **Resumen** contiene la conclusión principal, las puntuaciones y un mapa de todas las respuestas.
- **Respuestas** contiene cada respuesta en detalle. El número de al lado cuenta todas las respuestas o, en una comparación, las que han cambiado. Consulta [Respuestas](#answers).
- **Detalles** contiene los datos y los ajustes guardados. En una comparación se llama **Análisis** y contiene las cifras de cada tipo de pregunta.

La primera línea de **Resumen** es la conclusión, por ejemplo **3 de 12 respuestas han quedado por debajo del máximo** o **Las 12 respuestas han obtenido la puntuación máxima**. La puntuación máxima son todos los puntos. La línea cuenta solo las respuestas que tienen calificación. **Ninguna respuesta tiene puntuación todavía** significa que no hay nada calificado. **2 respuestas esperan tu evaluación** significa que hay respuestas redactadas que necesitan una [evaluación](#review-an-answer). El botón que hay junto a la línea, como **Leer 3 respuestas**, **Ver 2 respuestas sin calificar** o **Evaluar 2 respuestas**, abre las que conviene leer primero.

Debajo están las dos puntuaciones, [la de las repetidas](#replay-score) y [la de las nuevas](#fresh-score), y después **Esta ejecución** y el [mapa de respuestas](#answer-map).

**Esta ejecución** nombra el **Benchmark**, el número de **Preguntas** y el **Gasto**. Las ejecuciones simuladas dicen **Ninguno, simulación**. Solo OpenRouter comunica lo que ha costado una solicitud. Con cualquier otro proveedor lees **Gasto exacto no disponible**. Con un proveedor en la nube, eso no significa que la ejecución haya sido gratuita, así que mira allí tu cuenta.

En una comparación, [¿Cuánta certeza hay?](#how-sure-a-comparison-is) ocupa el lugar de **Esta ejecución**, y la página añade [Antes de sacar conclusiones](#before-you-conclude). **Volver a comprobar** y el marcador usan entonces la última instantánea.

Una instantánea de la primera versión de Modelshot no tiene pestañas. Muestra sus respuestas y su **Archivo guardado** en una sola página. Puedes leerla y exportarla, pero no volver a comprobarla.

En la terminal, `modelshot inspect SNAPSHOT` muestra una instantánea y `modelshot compare BASELINE LATEST` dos.

### Comparar dos instantáneas

Una comparación muestra qué respuestas han cambiado entre dos instantáneas del mismo benchmark. Una es la referencia, la anterior, y la otra es la última.

La manera más segura es [volver a comprobar](#recheck). Se repiten las preguntas repetidas palabra por palabra y se añaden otras nuevas. La comparación se abre cuando termina la ejecución. Si no ha llegado completa ninguna respuesta, ves solo la nueva instantánea.

Para comparar instantáneas que ya tienes:

1. Elige **Comparar** en la [página de instantáneas](#snapshots-page), o el selector **Comparar** en un resultado abierto.
2. En **Referencia**, abre la lista y elige la instantánea anterior. Con eso también queda fijada como referencia.
3. En **Última**, elige la posterior.

Cada lista empieza por la instantánea más reciente. Una fila indica el modelo, el benchmark y la hora, porque solo se pueden comparar dos ejecuciones con las mismas preguntas. Un campo dice **Selecciona una instantánea guardada** mientras no se ha elegido nada, y una lista vacía dice **Todavía no hay instantáneas guardadas.** Cuando ya hay una referencia, el signo **Comparar con la referencia** de cualquier otra fila de la página de instantáneas abre la pareja al momento.

Para cambiar después cualquiera de las dos, elige el título de la comparación, que tiene una flecha pequeña junto al nombre del modelo. Debajo se abren las dos listas. Se cierran después de elegir, o cuando haces clic en otro sitio.

Los botones de carpeta, **Elegir archivo de la referencia…** y **Elegir archivo de la última…**, abren un archivo de otro lugar. Un archivo así solo queda fijado como referencia hasta que cierras la aplicación.

La primera línea de la comparación cuenta las preguntas repetidas, por ejemplo **2 de 6 preguntas repetidas han bajado de puntuación**. Si alguna pregunta ha bajado de puntuación, esta línea habla de esas, aunque otras hayan subido. La línea siguiente da el resto. Dice también cuántas respuestas quedan fuera, porque han perdido la calificación o se han calificado de otra manera que antes. El botón abre las respuestas que han cambiado. **Sin puntuaciones comparables en las repetidas** significa que ninguna pregunta repetida se ha calificado de la misma manera en las dos.

Un recuadro ámbar te avisa: **Has elegido la misma instantánea en los dos lados.** o **Cobertura parcial. Las puntuaciones y los cambios usan solo lo que está calificado en las dos ejecuciones. Las respuestas que faltan pueden sesgarlos.**

Puedes comparar modelos y ajustes distintos, pero las preguntas tienen que ser las mismas y haberse hecho de la misma manera. Si no lo son, lees **Estas instantáneas no se pueden emparejar, porque no hicieron las mismas preguntas de la misma manera.** Una tabla marca entonces cada parte como **Igual** o **Diferente**:

| Parte | Qué tiene que coincidir |
| --- | --- |
| **Respuestas** | Las dos simuladas o las dos reales. |
| **Benchmark** | El tamaño, el nivel, las tareas adicionales, el archivo de benchmark y el generador. |
| **Semilla de las repetidas** | El número que eligió las preguntas repetidas. |
| **Intentos** | Cuántas veces se hizo cada pregunta. |
| **Reglas de calificación** | La versión de las reglas de calificación. |

El generador es la parte de Modelshot que escribe las preguntas integradas. Dos textos de **Benchmark** pueden parecer iguales y ser distintos, por ejemplo en las tareas adicionales.

Una diferencia en archivos guardados no se puede arreglar. Abre una de las dos instantáneas y elige **Volver a comprobar**. Consulta [Dos instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

Si no hay ninguna tabla, uno de los archivos es de la primera versión de Modelshot. No se puede comparar con uno más reciente, así que crea una nueva instantánea para empezar desde ella. Si los dos archivos son de la primera versión, **Exportar informe** los compara en un archivo.

En la terminal, usa `modelshot compare BASELINE LATEST`, por ejemplo `modelshot compare baseline latest`.

### Puntuación de las repetidas

La puntuación media de las preguntas que cada comprobación repite palabra por palabra. Es la puntuación que conviene comparar a lo largo del tiempo, porque cada respuesta tiene una anterior a la misma pregunta.

La puntuación se calcula así:

- Una respuesta obtiene una parte de sus puntos. Con 3 de 4 puntos obtiene un 75 %.
- Una pregunta que se ha hecho varias veces obtiene la media de sus intentos calificados.
- La puntuación es la media de todas las preguntas que tienen calificación. Todas las preguntas cuentan lo mismo.

Si una ejecución no está completa, la cuenta aparece primero y la puntuación después. Lees **4/6 calificadas** en letra grande y, debajo en ámbar, **100,0 % en las respuestas calificadas**. La barra ocupa entonces solo la parte de las respuestas con calificación, y una línea discontinua representa el resto. Así nadie toma la puntuación de cuatro respuestas por la de seis. **No hay puntuación sin una respuesta calificada** significa que no hay nada con lo que calcular la media. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

En una comparación de dos ejecuciones completas ves también:

- el cambio en puntos porcentuales, escrito **pp**, con un signo más o menos. De 100,0 % a 64,0 % son −36,0 pp.
- un signo: una flecha abajo si ha bajado, una flecha arriba si ha subido, un signo igual si no hay cambio
- la puntuación anterior, como **Antes: 100,0 %**, y una barra de 0 a 100 % con una marca en esa puntuación. La parte que se ha perdido tiene un tono rojo, y la que se ha ganado, verde.

Si a una de las dos ejecuciones le faltan calificaciones, lo que aparece en letra grande es el cambio. Debajo lees la puntuación de antes y la de después, y en cuántas preguntas se basan las dos, como **en las 5 preguntas calificadas en las dos ejecuciones**. Queda fuera cualquier pregunta que solo esté calificada en una ejecución. Si cada ejecución por separado tiene otra puntuación, la muestra **Todas las respuestas calificadas:**. Para la comparación, fíate de la primera pareja.

Una respuesta que se ha calificado con otro método que antes, por ejemplo por una persona en lugar de la calificación automática, queda fuera de la misma manera. Si no falta nada más, la línea termina entonces con **calificadas de la misma manera en las dos ejecuciones**.

Un benchmark pequeño se mueve a saltos grandes. Con seis preguntas repetidas, una pregunta perdida son unos 17 puntos. Lee [Cuánta certeza da una comparación](#how-sure-a-comparison-is) antes de fiarte de una diferencia.

En la terminal, `modelshot inspect SNAPSHOT` y `modelshot compare BASELINE LATEST` la muestran, siempre con el número de respuestas calificadas.

### Puntuación de las nuevas

La puntuación media de preguntas nuevas del mismo tipo, elegidas otra vez en cada ejecución. Muestra si un resultado se mantiene también con preguntas que no estaban en la instantánea anterior.

Las preguntas nuevas siguen los mismos patrones que las repetidas, con otros números y otras palabras. En un benchmark que viene de un archivo son otras variantes de sus preguntas. La puntuación se calcula y se muestra como la [Puntuación de las repetidas](#replay-score), también cuando faltan respuestas.

Lee las dos puntuaciones juntas. Si bajan las dos, la bajada no se limita a las preguntas repetidas. Si solo baja una, la causa puede estar en unas pocas preguntas concretas, así que lee primero esas respuestas.

Las preguntas nuevas de dos ejecuciones son normalmente distintas, así que ninguna respuesta tiene una pareja con la que compararse. Por eso, una comparación trabaja con grupos de la misma categoría, habilidad y nivel, y da más peso a los grupos más grandes. Deja fuera un grupo que no tenga ninguna respuesta calificada en uno de los lados, o que se haya calificado con métodos distintos. Si quedan grupos fuera, lees **en las habilidades calificadas en las dos ejecuciones**. Si no queda ninguno, hay una raya con **Ninguna habilidad está calificada en las dos ejecuciones**.

Qué puedes esperar:

- Para las nuevas no hay prueba exacta, y el margen de incertidumbre falta a menudo. Necesita al menos 12 preguntas calificadas en cada lado y dos en cada grupo. **Rápido** no llega nunca a tantas, y **Estándar** solo con un [nivel](#difficulty) fijo. Una [tarea adicional](#extra-tasks) calificada quita el margen con cualquier tamaño, porque es un grupo de una sola pregunta.
- Si resulta que las dos instantáneas tienen en común algunas preguntas nuevas, los valores describen las ejecuciones y nada más.
- Un benchmark con preguntas fijas no tiene preguntas nuevas, así que esta puntuación no aparece.

Sin tareas adicionales, **Rápido** tiene 6 preguntas nuevas, **Estándar** tiene 25 y **Exhaustivo** tiene 50. Consulta [Tamaño del benchmark](#benchmark-size).

En la terminal está debajo de la puntuación de las repetidas. `modelshot compare BASELINE LATEST --fresh` muestra también las respuestas nuevas.

### Cobertura de respuestas calificadas

Cuántas de las respuestas previstas tienen calificación. Las que no la tienen no entran en la puntuación y no cuentan nunca como incorrectas, así que una puntuación alta con una cobertura baja puede engañarte.

El texto que hay junto a cada puntuación se lee así:

| Texto | Significado |
| --- | --- |
| **25/25 calificadas** | Todas las respuestas previstas tienen calificación. |
| **25/25 calificadas, 1 fallo solo de formato** | Una de ellas tiene el contenido correcto en una forma incorrecta. |
| **4/6 calificadas** en letra grande | Dos de seis no tienen calificación. La puntuación de las otras cuatro está debajo. |
| **6/6 calificadas en cada ejecución** | En una comparación: las dos ejecuciones están completas. |
| **6/6 calificadas antes, 4/6 después** | En una comparación: a la última instantánea le faltan dos calificaciones. |

Los números cuentan respuestas. Una pregunta con tres intentos cuenta tres veces. Un signo de aviso y un texto ámbar significan que falta al menos una calificación, y la instantánea tiene la etiqueta **Parcial**.

Un ejemplo: se habían previsto 12 respuestas, 8 son correctas y 4 no han llegado nunca. La puntuación de las respuestas calificadas es 100 %. Con las 12 respuestas podría haber sido cualquiera entre 67 % y 100 %.

Una respuesta no tiene calificación por uno de estos tres motivos:

- No ha llegado, o no ha llegado completa. Consulta [Estados de las respuestas](#response-statuses).
- Es una respuesta redactada que nadie ha evaluado todavía. Consulta [Evaluar una respuesta](#review-an-answer).
- Es un programa que no se ha ejecutado, o que ha tardado demasiado. Consulta [Ejecución de código](#code-execution).

Las respuestas que faltan no se piden otra vez más tarde. Arregla la causa y crea una nueva instantánea. Las instantáneas parciales quedan fuera del [historial de puntuaciones](#score-history).

En la terminal, cada puntuación está junto a sus respuestas calificadas y previstas. `modelshot inspect SNAPSHOT --only ungraded --list` nombra las respuestas sin calificación.

### Cuánta certeza da una comparación

Aquí ves con qué frecuencia el azar por sí solo repartiría las preguntas repetidas entre perdidas y ganadas de una manera tan desigual. Ni siquiera un número muy pequeño prueba que el modelo haya cambiado.

Las respuestas varían por azar, también cuando no ha cambiado nada. **¿Cuánta certeza hay?** está junto a las puntuaciones de una comparación y solo se refiere a las repetidas.

La prueba exacta funciona como lanzar una moneda, y su resultado se llama p o valor p. Toma cada respuesta que ha pasado de la puntuación máxima a menos, o al revés, y por cada una lanza una moneda equilibrada: perdida o ganada. ¿Con qué frecuencia sale un reparto al menos tan desigual, en cualquiera de los dos sentidos? Con nueve perdidas y ninguna ganada lees el **0,39 % de las veces (p = 0,0039).** Con dos perdidas y ninguna ganada es el 50 %. El punto de la escala es p.

| Veredicto | Significado |
| --- | --- |
| **Poco probable si nada ha cambiado** | p es del 5 % o menos, a la izquierda de la línea discontinua **Umbral del 5 %**. |
| **No concluyente** | El azar por sí solo da esto con demasiada frecuencia como para descartarlo. |
| **Nada que poner a prueba** | Ninguna respuesta ha pasado de la puntuación máxima a menos ni al revés. |
| **Sin prueba exacta** | Cada pregunta se ha hecho varias veces, o ninguna se ha calificado de la misma manera en las dos ejecuciones. |

Los repartos más pequeños que pasan son 6 a 0, 8 a 1 y 10 a 2. Con seis preguntas repetidas, las seis tendrían que moverse en el mismo sentido. Elige **Estándar** o **Exhaustivo** si te importan cambios más pequeños.

**Intervalo exploratorio del 95 %** muestra cuánto depende el cambio medio de las preguntas que se han hecho. Modelshot elige al azar el mismo número de preguntas 4000 veces, así que algunas salen dos veces y otras ninguna. El intervalo contiene el 95 % central de los cambios que encuentra. Si todo él está por debajo de cero, casi todas las selecciones muestran una bajada. Si incluye el cero, el sentido queda abierto. **Sin intervalo del 95 %** da el motivo: menos de 12 preguntas comparadas, o cambios que apenas varían.

Después de **Poco probable si nada ha cambiado** puedes decir que el azar por sí solo daría pocas veces este reparto. No puedes concluir:

- Que se haya cambiado el modelo. Los ajustes, un servicio con mucha carga o la ruta de una solicitud también pueden mover respuestas.
- Que p sea la probabilidad de que no haya cambiado nada.
- Que el cambio sea grande, ni que vaya a durar.

**No concluyente** no significa que no haya cambiado nada. Puede que el benchmark sea demasiado pequeño para mostrarlo.

Las preguntas de un mismo tipo pueden fallar juntas, así que el resultado puede parecer más seguro de lo que es. Y si comparas a menudo, hasta una de cada 20 comparaciones pasa la línea aunque no haya cambiado nada.

La prueba no tiene en cuenta los movimientos entre puntuaciones parciales, como de 75 % a 50 %. El intervalo sí los cuenta, así que los dos pueden no coincidir.

En la terminal, `modelshot compare BASELINE LATEST` muestra el mismo veredicto con p y las cuentas en las que se basa.

### Mapa de respuestas

Cada respuesta como un signo pequeño, agrupadas por categoría. De un vistazo se ve dónde hay respuestas que han perdido puntos o han cambiado, y al elegir un signo se abre su respuesta.

La tarjeta se llama **Todas las respuestas**. Cada fila es una categoría, y cada columna es **Repetidas** o **Nuevas**. La puntuación está delante de los signos. En una comparación están la anterior y la posterior, y un signo relleno indica una diferencia con la referencia.

| Signo | Aspecto | Significado |
| --- | --- | --- |
| **Ha bajado de puntuación** | Rojo relleno, flecha abajo | Menos puntos que en la referencia. |
| **Ha subido de puntuación** | Verde relleno, flecha arriba | Más puntos que en la referencia. |
| **Ha perdido la calificación** | Ámbar relleno, raya | Calificada en la referencia, sin calificar ahora. |
| **Ahora calificada** | Gris relleno, signo más | Sin calificar en la referencia, calificada ahora. |
| **Puntuación máxima** | Verde pálido, marca de verificación | Todos los puntos. |
| **Por debajo del máximo** | Rojo pálido, cruz | Al menos un punto perdido. |
| **Solo formato** | Contorno rojo, líneas de texto | Contenido correcto en una forma incorrecta. Aun así pierde puntos. |
| **Sin calificar** | Contorno ámbar discontinuo, raya | Sin puntuación. No cuenta como incorrecta. |
| **Misma puntuación** | Gris, signo igual | Está junto a una puntuación, nunca en el mapa. |

Con muchas respuestas, los signos se hacen más pequeños y pierden sus iconos. Entonces, un triángulo que apunta abajo ha bajado de puntuación, uno que apunta arriba ha subido, un círculo relleno ha perdido la calificación y un anillo está ahora calificado. Un cuadrado pálido tiene la puntuación máxima, y uno con contorno está por debajo. Un contorno con una línea dentro es solo formato, y uno discontinuo está sin calificar.

La línea de encima del mapa explica los signos que aparecen y los cuenta, por ejemplo **2 han bajado de puntuación** o **2 han perdido la calificación**. Los fallos solo de formato figuran allí como **con buen contenido y mal formato**.

Deja el puntero sobre un signo para leer el ID de la pregunta, la habilidad y la puntuación. Elígelo para leer la respuesta. Con el teclado, pulsa Tab hasta que un signo del mapa tenga un contorno, muévete con las teclas de flecha y pulsa Intro.

En una comparación:

- Una respuesta de las repetidas con la misma puntuación que antes tiene un signo pálido o con contorno, que muestra esa puntuación. Aun así cuenta como cambiada si el método de calificación es otro.
- La columna de las nuevas muestra solo la **última ejecución**. Un signo de las nuevas se abre en **Esta instantánea**, porque no tiene una respuesta anterior.
- El mapa cuenta respuestas, mientras que la primera línea de la página cuenta preguntas. Los números no coinciden cuando las preguntas tienen varios intentos, o cuando una respuesta se ha calificado con otro método que antes.

En la terminal, `modelshot inspect SNAPSHOT --list` muestra una línea por cada respuesta.

### Antes de sacar conclusiones

Las precauciones que valen para esta comparación. Léelas antes de decir que un modelo ha mejorado o empeorado, porque una puntuación más baja puede tener muchas causas.

La lista está junto al mapa de respuestas o, en una ventana estrecha, debajo de él. Nombra lo que Modelshot ha encontrado en estos dos archivos, como datos simulados, respuestas excluidas o preguntas nuevas que estaban en las dos ejecuciones. [Limitaciones de una comparación](#limits-of-a-comparison) explica cada línea.

Hay una advertencia que aparece siempre: **Una sola comparación no basta para establecer un cambio duradero en un modelo. Vuelve a comprobar para ver si se mantiene.**

Si hay ajustes distintos, sigue una línea como **Hay 2 ajustes distintos entre las dos ejecuciones.** **Ver cuáles** abre la pestaña **Análisis**, donde aparecen en **Ajustes distintos**.

Un buen orden para examinar una bajada:

1. Mira la [cobertura](#graded-coverage). Las respuestas que faltan pueden mover una puntuación.
2. Mira los ajustes distintos. Un límite de salida más bajo puede cortar respuestas.
3. Lee las respuestas que han cambiado. Un contenido correcto con otra forma no es lo mismo que una respuesta incorrecta.
4. Lee [cuánta certeza](#how-sure-a-comparison-is) hay en la diferencia.
5. Mira si las [nuevas](#fresh-score) se han movido en el mismo sentido.
6. Vuelve a comprobar en otro momento.

Después di lo que has visto, no por qué ha ocurrido. «En esta fecha y con estos ajustes, nueve de 25 preguntas repetidas han bajado de puntuación» es lo que muestran los archivos. «Han empeorado el modelo» no lo es.

En la terminal, `modelshot compare BASELINE LATEST` muestra las mismas advertencias.

### Respuestas

La lista de respuestas a la izquierda, y a la derecha la que estás leyendo. Los filtros y una búsqueda acortan la lista, y las teclas de flecha te llevan de una respuesta a otra.

Los filtros están debajo del campo de búsqueda, cada uno con su número de respuestas:

| Filtro | Qué muestra |
| --- | --- |
| **Con cambios** | Solo en una comparación: otra puntuación, una calificación que se ha ganado o perdido, u otro método de calificación. |
| **Por debajo del máximo** | Respuestas que han perdido al menos un punto. |
| **Sin calificar** | Respuestas sin puntuación. |
| **Todas** | Todas las respuestas. |

**Por debajo del máximo** y **Sin calificar** solo aparecen cuando hay respuestas de ese tipo. La lista se abre con el primer filtro de esta tabla que contenga alguna. Si eliges otro, se mantiene hasta que abras otra instantánea.

Una comparación solo muestra respuestas de las repetidas, porque las preguntas nuevas son distintas en cada ejecución. Para leer las respuestas de las nuevas, elige **Esta instantánea**.

**Buscar respuestas** busca en los ID de las preguntas, las categorías y las habilidades, no en el texto de una respuesta. En tu propio benchmark encuentra también las primeras palabras de una pregunta, que son su nombre en la lista. Lo que has escrito se mantiene hasta que lo borras, abres otra instantánea o eliges una respuesta en **Resumen**. Si una respuesta que esperas no está en la lista, mira primero este campo. Cuando no hay nada que coincida, lees **Ninguna respuesta coincide** y puedes elegir **Borrar búsqueda**.

Cada fila muestra el signo, la habilidad, la puntuación o **Sin calificar**, y el ID de la pregunta. Si las preguntas se han hecho varias veces, después del ID viene el intento, como **intento 2**. Una nota pequeña dice qué tiene de especial: la puntuación anterior, como **antes: 100,0 %**, **Ahora sin calificar**, **Ahora calificada**, **Calificada de otro modo**, **Solo formato**, **Por evaluar**, **Sin calificar** o un [estado de la respuesta](#response-statuses). **Por evaluar** señala una respuesta redactada que espera tu [evaluación](#review-an-answer).

Para moverte por la lista:

- Pulsa la flecha abajo o J para ir a la respuesta siguiente, y la flecha arriba o K para ir a la anterior. Mientras escribes en el campo de búsqueda, solo funcionan las flechas.
- O usa los dos botones de flecha que hay encima de la respuesta, **Respuesta siguiente** y **Respuesta anterior**. **3 de 12**, a su lado, es tu posición en la lista.

Arrastra la línea que separa la lista de la respuesta para dar más espacio a una de las dos. Modelshot recuerda el ancho. Un doble clic en la línea recupera el ancho inicial. Con el teclado, pulsa Tab hasta que la línea quede marcada, y después la flecha izquierda o la derecha.

En la terminal, `modelshot inspect SNAPSHOT --list` las muestra, y con `--only below` o `--only ungraded` solo una parte. `modelshot compare BASELINE LATEST --only changed` muestra las que han cambiado.

### Una respuesta en detalle

La pregunta, la respuesta esperada, lo que ha escrito el modelo y el motivo de cada punto perdido. Léelo antes de fiarte de una puntuación, porque muestra de qué está hecho el número.

Las primeras líneas nombran la habilidad, la categoría, el ID de la pregunta y, si hay varios, el intento. Debajo de ellas:

- **Pregunta** es el texto que se ha enviado al modelo.
- **Respuesta esperada** es la respuesta correcta conocida. El modelo no la ha recibido nunca. El texto gris de debajo la explica.
- **Respuesta del modelo** es lo que se ha recibido, exactamente como está guardado. Los signos que el modelo ha usado para la negrita, los títulos o el código aparecen tal cual y no se convierten en formato. Una línea larga continúa en la siguiente si la ventana es demasiado estrecha. **Texto vacío** significa que no tenía ningún carácter.
- **Por qué esta puntuación** muestra cada regla con sus puntos, como **1/1 Respuesta exacta**. Cuando se ha perdido un punto, muestra también qué se esperaba y qué se ha encontrado.

Puedes seleccionar cualquier parte de estos textos, y cada uno tiene un botón que lo copia entero. Un texto de más de 24 líneas o de unas 3200 letras aparece acortado hasta que eliges **Mostrar las 40 líneas** o **Mostrar todo el texto**. **Mostrar menos** vuelve a plegarlo.

Junto a **Por qué esta puntuación** se indica quién ha calificado: **Calificación automática**, **Evaluación humana** o **Modelo juez**. Consulta [Cómo se califican las respuestas](#how-answers-are-graded).

En una comparación, **Antes** y **Después** están una al lado de la otra con sus puntuaciones, o una debajo de la otra si hay poco espacio. Las líneas distintas tienen un fondo de color y una barra a la izquierda, y las palabras distintas tienen un fondo más intenso. El color no afecta a la puntuación. Si no hay ninguna diferencia, lees **Las dos respuestas son idénticas, carácter por carácter.** Un cambio que no se ve tiene su propia línea: **Las palabras son idénticas. Solo difieren los saltos de línea, como uno al final.**

Si no se ha recibido nada, lees **Sin respuesta** y el [estado](#response-statuses). Una respuesta cortada o sin confirmar se muestra, pero **Sin puntuación** dice que queda fuera. En una respuesta completa, **Sin puntuación** da uno de estos motivos:

| Mensaje | Significado |
| --- | --- |
| **A la espera de que una persona o un modelo juez la evalúe por criterios.** | Una respuesta redactada necesita una [evaluación](#review-an-answer). |
| **En esta ejecución no estaba permitido ejecutar código, así que este programa se ha guardado sin ejecutarlo.** | La casilla de [ejecución de código](#code-execution) no estaba marcada. |
| **No había ningún entorno aislado seguro, así que este programa no se ha ejecutado. El diagnóstico indica qué hace falta.** | El lugar protegido para los programas, que necesita Docker, no estaba listo. Consulta [Ejecución de código](#code-execution). |
| **Se ha agotado el tiempo del entorno aislado. Sin puntuación de corrección.** | El programa ha tardado demasiado. |

Algunas partes están plegadas. Elige una línea para abrirla:

- **28 criterios más han perdido puntos** y **3 criterios han obtenido todos los puntos** acortan una lista larga de reglas.
- **Metadatos de la respuesta** contiene el estado, el nombre del modelo, la versión y el número de solicitud que se han recibido, el tiempo en milisegundos, los tokens, los intentos anteriores que han fallado y el cargo comunicado, si lo hay. Los tokens son los trozos de texto que cuentan los proveedores. **desconocido** significa que el proveedor no lo ha dicho.
- **Pruebas y diagnóstico** contiene los casos de prueba de un programa. Encima está el caso más sencillo que ha ido mal, como **Caso más pequeño que ha fallado, puntuable** o **Caso más pequeño que ha fallado, de diagnóstico**. Los casos de diagnóstico son pruebas adicionales que no cambian nunca la puntuación.
- **Original e historial de evaluaciones** contiene todas las calificaciones anteriores.
- **Respuestas inservibles del juez (calificación sin cambios)** contiene respuestas de un [modelo juez](#ai-judge) que no se han podido usar.

En **Esta instantánea**, una respuesta completa tiene el botón **Evaluar respuesta**, o **Evaluar esta respuesta** si espera una calificación. Consulta [Evaluar una respuesta](#review-an-answer).

En la terminal, `modelshot inspect SNAPSHOT --task ID` la muestra. `--text` muestra la pregunta y las respuestas tal como se escribieron, y `--field answer` solo uno de estos textos.

### Estados de las respuestas

El estado dice qué ha pasado con una solicitud y por qué una respuesta puede no tener calificación. Una solicitud que ha fallado no cuenta nunca como respuesta incorrecta.

| Estado | Qué ha pasado | Qué puedes hacer |
| --- | --- | --- |
| **Completa** | La respuesta ha llegado entera. | Nada. Si no tiene calificación, consulta [Una respuesta en detalle](#evidence-for-one-answer). |
| **Sin respuesta** | La hoja de respuestas no tenía ninguna aquí. | Rellénala y vuelve a importarla. Consulta [Importación de respuestas](#manual-import). |
| **Tiempo agotado** | La respuesta ha tardado demasiado. | Aumenta el [Tiempo de espera](#timeout). |
| **Límite del proveedor** | Has preguntado con más frecuencia de la que permite el proveedor. | Espera o aumenta los [Reintentos](#retries). |
| **Error de conexión** | La solicitud ha fallado por el camino. | Comprueba la red o tu servidor local. |
| **Error del proveedor** | El proveedor ha devuelto un error. | Lee su código, como `HTTP 500`, en **Metadatos de la respuesta**. |
| **Negativa a responder** | El proveedor ha comunicado una negativa o un filtro. | Lee el texto, si lo hay. |
| **Cortada** | Se ha cortado en el límite de salida, o en el tamaño que admite el modelo. | Aumenta el [Límite de tokens de salida](#output-token-cap). |
| **Límite de la ejecución** | No se ha enviado. La ejecución ha llegado a un límite que habías puesto. | Aumenta el [Máximo de solicitudes](#max-requests) o el [límite en USD](#stop-after-reported-usd). |
| **Cancelada** | La ejecución se ha detenido antes de esta pregunta. | Deja que la próxima ejecución termine. |
| **Interrumpida** | La ejecución ha terminado antes de que se guardara la respuesta. | Hazla otra vez. |
| **No enviada** | Modelshot ha desistido después de fallos anteriores. | Busca la causa en las respuestas anteriores que han fallado. |
| **Descartada** | La respuesta contenía tu clave de API y no se ha conservado. | Revisa el servidor y el prompt del sistema. Plantéate usar una clave nueva. |
| **Sin confirmar** | Un servidor local no ha indicado que la respuesta estuviera completa. | Lee el texto. Se conserva, pero no se califica. |
| **Respuesta no válida** | La respuesta no tenía ningún texto utilizable o superaba los 32 KiB, unas 32.000 letras. O un proveedor en la nube la ha terminado de una manera que Modelshot no conoce. | Lee el texto, si lo hay. Comprueba la [dirección](#server-address) de un servidor local. |

Un límite en USD también detiene la ejecución después de una solicitud cuyo coste no se ha comunicado, o que se ha cobrado en una cuenta vinculada. En ese caso, un límite más alto no sirve de nada.

El detalle de una respuesta, **Metadatos de la respuesta** y el [Archivo guardado](#record) usan un nombre más largo para cuatro de ellos: **Omitida por el límite de solicitudes o la parada por gasto**, **No enviada tras fallos anteriores**, **Repetía una credencial (respuesta descartada)** y **Motivo de fin desconocido (sin confirmar que esté completa)**.

Modelshot desiste después de una clave rechazada, una respuesta descartada o tres fallos iguales seguidos. Como fallos de este tipo solo cuentan **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** y **Error del proveedor**. Después de **Respuesta no válida**, **Cortada** o **Negativa a responder** sigue con la pregunta siguiente. También desiste cuando el proveedor pide una espera de más de 30 segundos, o más larga que tu tiempo de espera. Las preguntas que quedan pasan a **No enviada**, también cuando la causa ha sido el límite del proveedor.

> Una solicitud que ha fallado puede haberse cobrado de todos modos. Esto vale sobre todo para **Tiempo agotado** e **Interrumpida**.

El estado que hay en un archivo guardado no se puede cambiar. Corrige la causa y después vuelve a comprobar o crea una nueva instantánea. [Las solicitudes fallan](#requests-fail) repasa las causas en detalle.

En la terminal, `modelshot inspect SNAPSHOT --only ungraded` muestra el estado de cada respuesta sin calificación y el motivo que ha dado el proveedor.

### Cómo se califican las respuestas

La mayoría de las respuestas se califican con reglas fijas, así que la misma respuesta obtiene siempre la misma puntuación. Solo las respuestas redactadas necesitan que las evalúe una persona u otro modelo.

Cada pregunta tiene una de estas reglas:

| Regla | Puntos | Cómo se obtienen |
| --- | --- | --- |
| **Texto exacto** | 1 | Los mismos caracteres que la respuesta esperada. Un espacio o una palabra de más hacen perder el punto. |
| **Campos JSON** | 1 por la forma, 1 por campo | Exactamente los campos que se pedían, cada uno con el valor correcto. |
| **Respuesta corta** | 1 | El texto que sigue a «The answer is:» es correcto. Si faltan esas palabras, la primera línea tiene que ser la respuesta. Las mayúsculas y parte del formato no importan. |
| **Evaluada por una persona** | 1 por criterio | Una persona o un juez dice que se cumple. |
| **Programa en Rust** | 31 | El programa funciona, y cada uno de los 30 casos de prueba es correcto. |

JSON es una forma estricta de escribir valores con nombre, como `{"total": 7}`. El [Ejemplo público](#public-example) y algunos benchmarks del marketplace usan **Respuesta corta**, y también pueden usarla [tus propias preguntas](#how-to-check-the-reply). Rust es un lenguaje de programación. Un programa que no se puede compilar, o que se detiene con un error, no obtiene nada. Un programa que no se ha ejecutado no tiene calificación.

**Sin puntuación** en el lugar de los puntos significa que no había nada que calificar, o que todavía no lo ha evaluado nadie. Una respuesta así queda fuera de la media. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

En el benchmark integrado, las preguntas de JSON y de normativa usan **Campos JSON**, y las demás usan **Texto exacto**. Las [tareas adicionales](#extra-tasks) añaden una reparación de código con campos JSON, una respuesta redactada y un programa en Rust. La puntuación de una respuesta son sus puntos divididos entre los puntos posibles.

Una respuesta puede tener el contenido correcto y aun así perder puntos por la forma, por ejemplo un número correcto entre marcas de código. Los puntos siguen perdidos, porque la pregunta pedía esa forma. Con **Texto exacto** y **Campos JSON**, una línea debajo de **Por qué esta puntuación** distingue las dos cosas, como **Contenido correcto · Formato incorrecto**, y da el motivo:

- **correcto** o **incorrecto** después de **Contenido** dice si la respuesta era acertada en el fondo.
- Después de **Formato** dice si la forma era la correcta.
- **sin verificar** significa que esta comprobación no lo ha podido saber.

Modelshot marca una respuesta como **Solo formato** cuando puede saber que el contenido es correcto. Solo reconoce casos sencillos. Si el modelo ha metido una respuesta correcta entre frases, la línea puede decir **sin verificar**, y solo tú puedes verlo.

Una [evaluación](#review-an-answer) ocupa el lugar de la calificación automática. La original se queda en el archivo.

En la terminal, `modelshot inspect SNAPSHOT --task ID` muestra cada regla y sus puntos.

### Evaluar una respuesta

Aquí evalúas tú una respuesta y anotas por qué. Sirve para las respuestas redactadas, que no tienen puntuación automática, o cuando no estás de acuerdo con una calificación automática.

1. Abre la instantánea, elige **Esta instantánea**, después **Respuestas**, y selecciona la respuesta.
2. Elige **Evaluar esta respuesta** si espera una calificación, o **Evaluar respuesta** si ya tiene una. Solo tienen este botón las respuestas con el estado **Completa**. En una ventana ancha, el formulario muestra al lado la respuesta del modelo, la pregunta y la respuesta esperada.
3. Escribe tu nombre o tus iniciales en **Nombre de quien evalúa**.
4. En cada criterio elige **No cumple** o **Cumple**. Al principio no hay nada seleccionado.
5. Escribe el motivo en el campo de debajo, por ejemplo la frase que ha sido decisiva. Es necesario, y por eso el campo dice **¿Por qué? Obligatorio**.
6. Elige **Guardar evaluación**.

Una pregunta redactada tiene sus propios criterios, que valen un punto cada uno. Cualquier otra pregunta tiene solo uno: **¿La respuesta cumple todo lo que pide la pregunta, incluido el formato?** Tu veredicto da entonces la puntuación máxima o ninguna.

Al guardar se crea una instantánea nueva y se abre. Lees **Evaluación guardada en una instantánea nueva. La anterior queda como estaba.** La calificación original se queda con la respuesta en **Original e historial de evaluaciones**. La lista conserva su filtro y su búsqueda. En **Sin calificar** pasa a la siguiente respuesta que está a la espera, así que puedes evaluar una detrás de otra. Cada evaluación crea una instantánea más, y la más reciente contiene todas tus evaluaciones.

Lo que has escrito no se pierde por accidente. Esc cierra el formulario solo mientras está vacío. Después sigue abierto y dice **Guarda esta evaluación o elige «Cancelar» para descartarla.** **Cancelar** lo cierra y descarta lo que has escrito. Si cierras Modelshot, te pregunta antes.

> Tu nombre y tus motivos se guardan en la instantánea y aparecen en los informes completos.

Si falta algo, un mensaje dice qué: **Introduce el nombre de quien evalúa (hasta 256 bytes).**, **Indica si la respuesta cumple el criterio 1.** o **Indica el motivo en el criterio 1 (hasta 2048 bytes).** Un byte es más o menos una letra.

Una comparación solo empareja respuestas que se han calificado con el mismo método. Si evalúas una respuesta en una instantánea, evalúa la misma en la otra. Las instantáneas con una evaluación quedan fuera del [historial de puntuaciones](#score-history).

En la terminal, `modelshot review SNAPSHOT` muestra la lista de las respuestas que te esperan, y `modelshot review SNAPSHOT --task ID` muestra una y cómo calificarla.

### Archivo guardado

Los datos básicos de una instantánea: quién ha respondido, cuándo, cuánto se ha preguntado y qué se sabe del coste. Es la primera parte de la pestaña Detalles.

| Línea | Significado |
| --- | --- |
| **Proveedor** | El servicio o programa al que se ha preguntado. |
| **Creada** | Cuándo se creó la instantánea, en UTC. Después de una evaluación o de una nueva calificación, es la hora de ese paso. |
| **Respuestas** | Cuántas respuestas tiene cada [estado](#response-statuses). |
| **Plan** | Las preguntas por grupo y nivel, y los intentos previstos. |
| **Gasto** | El coste, en la medida en que se ha comunicado. |
| **Facturación** | Qué comunica este proveedor y qué no. |
| **Tipo** | De dónde ha salido la instantánea. |
| **Integridad** | Si el contenido coincide con su suma de verificación. |
| **Archivo** | Dónde está el archivo. |

**Plan** indica primero cuántas preguntas hay. En **6 repetidas (2/2/2)**, los tres números son las preguntas de nivel 1, 2 y 3. **sin nuevas · benchmark fijo** significa que el benchmark no tiene preguntas nuevas.

**Gasto** dice **Gasto exacto no disponible** si no se ha comunicado nada. Solo OpenRouter comunica lo que ha costado una solicitud, por ejemplo **0,0024 USD comunicados por OpenRouter para 2 respuestas**. El importe puede ser una suma parcial. **total no disponible** significa que algunos intentos no tenían un cargo comunicado, o que una cuenta vinculada puede facturar aparte. En una ejecución simulada dice **Ninguno. Las respuestas simuladas no se cobran nunca.**

**Tipo** es uno de estos:

- **Referencia**: una primera instantánea. No tiene por qué ser la que has fijado.
- **Comprobación**: una repetición de una instantánea anterior.
- **Evaluación**: una persona o un modelo ha evaluado una respuesta.
- **Nueva calificación**: las respuestas guardadas se han calificado otra vez.
- **Evaluación fallida**: un modelo juez no ha dado ningún veredicto utilizable.
- **Recuperación**: guardada a partir de una ejecución interrumpida.
- **Ejemplo**: escrita por la primera versión de Modelshot.

**SHA-256 verificado** significa que el contenido coincide con la suma de verificación guardada con él, así que el archivo no se ha dañado ni ha cambiado por accidente. No prueba quién ha escrito el archivo, ni que las respuestas sean reales. Alguien que altera un archivo a propósito puede calcular una suma de verificación nueva.

La pestaña **Resumen** muestra una versión breve de esto en **Esta ejecución**, con el nombre del **Benchmark** y el número de **Preguntas**. Debajo de la lista, **Volver a calificar sin conexión** verifica otra vez las puntuaciones. Consulta [Volver a calificar sin conexión](#regrade-offline).

En la terminal, `modelshot inspect SNAPSHOT` empieza con estos datos. `modelshot verify SNAPSHOT` verifica el contenido y las calificaciones automáticas.

### Volver a calificar sin conexión

Con este botón se califican otra vez en este ordenador las respuestas guardadas, y el resultado se compara con las puntuaciones guardadas. No se envía nada y no cuesta nada.

El botón está en **Detalles**, debajo de [Archivo guardado](#record). Lo normal es que leas este mensaje: **Al volver a calificar sin conexión se han confirmado todas las puntuaciones guardadas. No hay cambios que guardar.** Significa que cada puntuación automática se deduce de la respuesta guardada y de las reglas.

Solo se guarda una instantánea nueva si cambia alguna puntuación. No debería ocurrir, porque Modelshot hace la misma verificación cada vez que abre un archivo y rechaza los que tienen otras puntuaciones.

Al volver a calificar no se hace nada de esto:

- preguntar otra vez al modelo
- ejecutar otra vez un programa guardado. Se usa la salida que quedó guardada.
- cambiar una [evaluación](#review-an-answer) o preguntar a un [modelo juez](#ai-judge)

Para que una respuesta sin calificación tenga una, consulta [Estados de las respuestas](#response-statuses) y [Evaluar una respuesta](#review-an-answer). Volver a calificar no puede dársela.

El comando `modelshot regrade` hace lo mismo, pero siempre escribe un archivo nuevo. Consulta [Comandos para calificar y evaluar](#grading-and-review-commands).

En la terminal, usa `modelshot regrade SNAPSHOT`.

### Modelo juez

Un segundo modelo que califica respuestas redactadas. La aplicación muestra sus veredictos y lo que han costado, pero solo un comando escrito en la terminal puede poner en marcha un juez.

La sección aparece en **Detalles** solo si se ha usado un juez. Tiene estas líneas:

- **Juez** es el proveedor del juez. El nombre del modelo está con la respuesta, en **Original e historial de evaluaciones**.
- **Respuestas** cuenta sus respuestas y cuántas han llegado **sin veredicto utilizable**.
- **Gasto** es el coste comunicado, como **Comunicado:** y el importe. **(parcial)** significa que una parte se desconoce. **Gasto exacto del juez no disponible** significa que no se ha comunicado nada.
- **Facturación** dice qué comunica este proveedor y qué no.

Este dinero va aparte del gasto del modelo que pones a prueba. Una instantánea evaluada contiene también los costes anteriores del juez de la instantánea de la que procede, así que no sumes los importes de las dos.

El comando evalúa una sola respuesta redactada cada vez:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` es la instantánea, y `replay-007` es el ID de la pregunta en la lista de [Respuestas](#answers). El juez recibe la pregunta, la respuesta esperada, los criterios y la respuesta. Un proveedor en la nube necesita además `--allow-remote`. El resultado es una instantánea nueva. Consulta [Comandos para calificar y evaluar](#grading-and-review-commands).

> Un juez de un proveedor en la nube recibe tu pregunta y la respuesta esperada, y el proveedor puede cobrarte cada solicitud.

El veredicto es la opinión de otro modelo. Puede estar equivocado, y las palabras de la respuesta pueden inducirlo a error. Lee tú algunos de sus motivos. Están en **Por qué esta puntuación**, con la indicación **Modelo juez**.

Si la respuesta del juez no se puede usar, se mantiene la calificación anterior y el comando termina con un error. Esa respuesta se guarda de todos modos junto a la respuesta evaluada, en **Respuestas inservibles del juez (calificación sin cambios)**.

En la terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` pregunta a un modelo. Solo se puede hacer desde la terminal.

### Puntuación por habilidad

La puntuación de cada tipo de pregunta en una instantánea. Muestra si los puntos perdidos se concentran en una habilidad o están repartidos entre todas.

Forma parte de la pestaña **Detalles**. Una comparación muestra en su lugar [Cambios por tipo de pregunta](#changes-by-task-group).

| Columna | Significado |
| --- | --- |
| **Habilidad** | La categoría y la habilidad, como Razonamiento / Precedencia. |
| **Grupo** | **Repetidas** o **Nuevas**. |
| **Puntuación** | La media de las preguntas calificadas. Una raya significa que no hay ninguna. |
| **Calificadas** | Respuestas calificadas y previstas. En ámbar si faltan algunas. |
| **Variación por pregunta** | Solo con varios intentos: cuánto se diferencian las puntuaciones de una misma pregunta. |

Después de la cuenta puedes leer **1 fallo solo de formato**: contenido correcto con la forma incorrecta.

Para la variación, Modelshot resta en cada pregunta la puntuación más baja de la más alta y calcula la media de esas diferencias. Con 0,0 %, todas las preguntas que se han hecho varias veces han obtenido siempre la misma puntuación. Una variación alta significa que las respuestas sueltas de este modelo dicen poco. Una raya significa que ninguna pregunta tiene dos respuestas calificadas.

Con **Rápido**, cada fila contiene una sola pregunta. Una puntuación baja o máxima es ahí una respuesta, no una habilidad. La nota **Las puntuaciones extremas pueden limitar la sensibilidad.** debajo de la tabla significa que una puntuación del 100 % no puede mostrar una mejora, y una del 0 % no puede mostrar una bajada.

Debajo de una habilidad con al menos 12 preguntas en un grupo, todas calificadas, pueden aparecer dos notas:

- **Posible efecto techo · todo al máximo**: las preguntas pueden ser demasiado fáciles para mostrar una mejora.
- **Posible efecto suelo · todo a cero**: las preguntas pueden ser demasiado difíciles para mostrar una bajada.

El benchmark integrado tiene menos preguntas por habilidad, así que solo encuentras estas notas con un benchmark que viene de un archivo. Unas preguntas más difíciles o más fáciles en ese archivo pueden entonces mostrar más. Las ejecuciones simuladas no las tienen nunca.

En la terminal, `modelshot inspect SNAPSHOT --skills` muestra esta tabla.

### Modelo y configuración

Qué has pedido, qué modelo dice el proveedor que ha respondido y los ajustes enviados con cada solicitud. Mira aquí cuando dos ejecuciones son distintas y quieres saber por qué.

Forma parte de la pestaña **Detalles** y tiene dos grupos.

**Lo que se ha pedido** es lo que has elegido:

| Línea | Significado |
| --- | --- |
| **Modelo** | El [identificador del modelo](#model-identifier) que has escrito. |
| **Tipo de sistema** | Qué se ha puesto a prueba: **API**, **Modelo local**, **Simulación**, **Aplicación de consumo**, **Agente** o **Desconocido**. |
| **Endpoint** | La [dirección](#server-address) de un servidor local, si has puesto una. |
| **Límites** | [Tiempo de espera](#timeout), [reintentos](#retries) y [límite de solicitudes](#max-requests). |
| **Parada por gasto** | El [importe comunicado en USD](#stop-after-reported-usd) tras el que se detiene la ejecución, si lo has definido. |
| **Temperatura**, **Top p**, **Esfuerzo de razonamiento** | Los ajustes que has elegido. |
| **Límite de salida**, **Prompt del sistema** | La respuesta más larga que has permitido, y tu texto delante de cada pregunta. |
| **Herramientas** | Si el modelo podía usar otros programas. Modelshot no lo permite nunca. |
| **Sin definir** | Ajustes que has dejado vacíos, así que ha decidido el proveedor. |
| **Intentos**, **Semillas** | Cuántas veces se ha hecho cada pregunta, y los números que han elegido las preguntas. |

Un benchmark que viene de un archivo añade **Benchmark** y, si el archivo los tiene, **Autoría**, **Licencia**, **Fuente**, **Selección** y **SHA-256**. Los cuatro primeros de estos son afirmaciones de quien lo ha escrito. **SHA-256** es una suma de verificación del contenido del archivo, que Modelshot verifica.

**Lo que se ha recibido** es lo que ha dicho el proveedor y lo que ha medido Modelshot:

| Línea | Significado |
| --- | --- |
| **Modelo**, **Versión**, **Servidor** | El modelo que ha respondido, su versión y el servicio que lo ha ejecutado, en palabras del proveedor. |
| **Huella** | Un código que algunos proveedores envían para su configuración actual. |
| **Suma de verificación local** | La suma de verificación de un archivo de modelo en Ollama. |
| **Latencia** | El tiempo por respuesta en milisegundos. |
| **Reintentos usados** | Solicitudes que se han tenido que repetir. |
| **Tokens de entrada**, **Tokens de salida**, **Tokens de razonamiento** | Los trozos de texto que ha contado el proveedor, y en cuántas respuestas. |
| **Sin comunicar** | Todo lo demás que nadie ha indicado. No significa cero ni desactivado. |

Si las respuestas vienen de varias versiones o de varios servidores, sus líneas se repiten.

En **Latencia**, la mitad de las respuestas ha tardado como máximo la **mediana**, y 95 de cada 100 han tardado como máximo **p95**. El tiempo incluye los reintentos y las pausas entre ellos.

Los ajustes tienen sus propias secciones: [Temperatura](#temperature), [Top p](#top-p), [Límite de tokens de salida](#output-token-cap), [Esfuerzo de razonamiento](#reasoning-effort), [Prompt del sistema](#system-prompt) y [Semilla](#seed).

En una comparación, la pestaña **Análisis** nombra las diferencias en **Ajustes distintos**. Consulta [Limitaciones de una comparación](#limits-of-a-comparison).

Un proveedor puede conservar el nombre de un modelo y cambiar lo que hay detrás. Un nombre, una versión o una huella iguales no prueban que haya respondido el mismo modelo.

En la terminal, `modelshot inspect SNAPSHOT` muestra lo que se ha pedido y lo que ha comunicado el proveedor.

### Cambios por tipo de pregunta

Las puntuaciones de antes y de después en cada categoría, con todos los cambios dibujados en una misma escala. Muestra de qué tipos de preguntas viene una diferencia.

Es la parte principal de la pestaña **Análisis** en una comparación. **Repetidas, todas** y **Nuevas, todas** abarcan el benchmark entero, y las categorías están debajo de cada una.

| Columna | Significado |
| --- | --- |
| **Antes**, **Después** | Las dos puntuaciones. Los números pequeños son las respuestas calificadas y las previstas, en ámbar si faltan algunas. |
| **Cambio** | La diferencia en puntos porcentuales. |
| El gráfico | Un punto en el cambio. Una barra muestra el intervalo del 95 %. En una ventana muy estrecha no aparece. |
| **Prueba exacta** | p para las repetidas. Una categoría tiene además **Holm** debajo. |

**Antes** y **Después** usan solo lo que está calificado con el mismo método en las dos ejecuciones. Por eso pueden no coincidir con las puntuaciones que muestra cada instantánea por separado. Una raya significa que ninguna pregunta de este grupo se ha calificado de la misma manera en las dos.

Un punto es rojo si la puntuación ha bajado, verde si ha subido y gris si no hay cambio. Un punto hueco no tiene intervalo. Los motivos habituales son que hay muy pocas preguntas, que las respuestas apenas se diferencian o que había preguntas nuevas en las dos ejecuciones. Deja el puntero sobre una fila para leer el motivo.

La prueba exacta y el intervalo se explican en [Cuánta certeza da una comparación](#how-sure-a-comparison-is). En estadística, la prueba se llama prueba exacta de McNemar. Cuenta las respuestas que han pasado de la puntuación máxima a menos, o al revés. Una raya significa que no hay prueba. Así ocurre en todas las nuevas y en las preguntas que se han hecho varias veces.

Con varias categorías, una de ellas puede pasar el umbral del 5 % por casualidad. **Holm** es p después de una corrección para eso, que lleva el nombre de su autor. Nunca es menor que p. Para una categoría, lee **Holm**. Para **Repetidas, todas**, lee p.

Un ejemplo de una ejecución simulada con **Estándar**: **Repetidas, todas** ha bajado 36,0 pp con p = 0,0039. La categoría Código ha perdido sus cinco preguntas, lo que da p = 0,0625 y Holm 0,3125. Es decir, la bajada general sería rara por casualidad, pero cinco preguntas son muy pocas para tener certeza solo sobre el código.

Elige tu pregunta antes de mirar. Si buscas el cambio más grande entre muchas filas, la casualidad por sí sola te mostrará a menudo alguno.

En la terminal, `modelshot compare BASELINE LATEST --skills` muestra las puntuaciones de cada habilidad en las dos instantáneas.

### Limitaciones de una comparación

Lo que puede hacer engañosa esta comparación, según lo que hay en los dos archivos. Cada línea nombra algo que conviene mirar antes de fiarse de la diferencia.

Está en la pestaña **Análisis**, en **Cómo leer esta tabla**, junto a la tabla o, si la ventana no es ancha, debajo de ella. Primero lees cuántas respuestas se han emparejado, como **25/25 intentos de las repetidas emparejados.**, y por qué falta un intervalo. Los motivos habituales son que hay muy pocas preguntas o que las respuestas apenas varían. El consejo **Prueba con el tamaño «Exhaustivo»** se refiere al tamaño **Exhaustivo**. No sirve con [tareas adicionales](#extra-tasks) calificadas, porque cada una forma un grupo de las nuevas con una sola pregunta.

Después, **Limitaciones de esta comparación** enumera las que valen en este caso:

| La línea empieza por | Qué significa para ti |
| --- | --- |
| **SIMULADA** | Respuestas preparadas de antemano. Aquí no hay nada sobre un modelo real. |
| **PARCIAL** | Hay respuestas que antes tenían calificación y ahora no. |
| **Se han excluido** | El número de respuestas que no se han podido comparar. |
| **La misma instantánea en los dos lados** | Has elegido dos veces la misma instantánea. |
| **Orden invertido** | La referencia y la última están al revés. Intercámbialas. |
| **La segunda ejecución no procede directamente** | La última no se ha creado como comprobación de esta referencia exacta. Las preguntas coinciden de todos modos. |
| **Hay un historial de evaluaciones** | Una persona o un juez ha evaluado una respuesta en uno de los archivos. Mira esas respuestas. |
| **Algunos prompts de las nuevas coinciden** | Algunas preguntas nuevas estaban en las dos ejecuciones, así que las nuevas no tienen intervalo. |
| **El número de operaciones de las nuevas difiere** | La mezcla de preguntas nuevas ha cambiado. Consulta [Operaciones de las nuevas](#fresh-operations). |
| **Se han excluido los grupos de las nuevas con métodos de calificación mezclados** | Han quedado fuera los grupos calificados de maneras distintas. |
| **Las puntuaciones de las repetidas y de las nuevas se han separado más** | La distancia entre las dos puntuaciones ha crecido 5 puntos o más. |

La última línea usa la palabra contaminación. Significa que un modelo ha visto antes las preguntas, por ejemplo durante su entrenamiento. Que la distancia crezca no lo demuestra por sí solo.

Si han quedado grupos fuera, puedes comparar con un solo método de calificación mediante `modelshot compare` y su opción `--method`. La aplicación no ofrece esa posibilidad.

Hay otra línea que cuenta las puntuaciones más bajas en las que solo la forma era incorrecta, por ejemplo **3/9 intentos de las repetidas que han bajado de puntuación tienen el contenido correcto, pero incumplen el formato.** Lee esas respuestas antes de llamarlas incorrectas.

**Ajustes distintos** muestra cada ajuste con su valor en las dos ejecuciones, como «temperatura: de sin definir a 0,2». La terminal lo escribe en inglés: `temperature from unset to 0.2`. Un ajuste distinto puede explicar una puntuación distinta. En la lista solo falta [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd), que cada instantánea muestra como **Parada por gasto** si se ha definido. Si son distintos el prompt del sistema, la versión de la aplicación o el nombre del modelo devuelto, solo se menciona, sin los valores. Si el proveedor no comunica nada, Modelshot no puede ver un cambio que haya hecho él.

**Operaciones de las nuevas por nivel** cierra la lista. Consulta [Operaciones de las nuevas](#fresh-operations).

Una lista vacía no hace segura una comparación. Los archivos no muestran todo lo que puede ser distinto, como lo cargado que estaba el servicio.

En la terminal, `modelshot compare BASELINE LATEST --details` las muestra.

### Operaciones de las nuevas

Cuántas preguntas nuevas de cada variedad había en las dos ejecuciones. Si la mezcla es distinta, la puntuación de las nuevas puede moverse sin que el modelo haya cambiado.

Una operación es una variedad de un tipo de pregunta. Las preguntas con números enteros, por ejemplo, piden una ecuación, una mediana o un número de parejas. La lista está al final de la pestaña **Análisis**, en **Operaciones de las nuevas por nivel**, y tiene este aspecto:

- **Razonamiento con enteros N1 / mediana · de 1 a 1**

Esto significa: nivel 1, una pregunta de este tipo en la referencia y una en la última. De **N1** a **N3** son los [niveles](#difficulty).

Qué hacer con ella:

- Lo normal es que los números sean iguales. Una comprobación prevé las mismas variedades y solo cambia los números y las palabras que contienen.
- Puede haber números distintos en instantáneas de una versión anterior de Modelshot. Entonces aparece también **El número de operaciones de las nuevas difiere dentro de los niveles** entre las [limitaciones](#limits-of-a-comparison). En ese caso, fíate más de la puntuación de las repetidas.

Unos números iguales no prueban que los dos conjuntos fueran igual de difíciles. La lista solo abarca las preguntas integradas que tienen variedades. No aparece con un benchmark que viene de un archivo.

En la terminal, `modelshot compare BASELINE LATEST --details` muestra también estas cuentas.

### Exportar un informe

Una instantánea o una comparación se guarda en un solo archivo de página web, que cualquiera puede abrir en un navegador sin conexión. Tú eliges cuánto texto privado incluye.

1. Abre el resultado y elige **Exportar informe**. El botón no aparece mientras dos instantáneas no se puedan comparar.
2. Elige **Datos completos** o **Solo datos agregados**.
3. Abre **Instantáneas seleccionadas** para comprobar qué se incluye.
4. Elige **Exportar instantánea en HTML…** o **Exportar comparación en HTML…**, y después una carpeta y un nombre. Los dos campos ya están rellenos, así que también puedes guardar directamente.

La carpeta es `exports`, dentro de tu [carpeta de datos](#data-folder). El nombre es la hora de la exportación en UTC, por ejemplo `modelshot-2026-12-22T14-05-09.123Z.html`. Así cada informe tiene su propio nombre, y los nombres se ordenan por la hora. Puedes escribir otro. Si no pones `.html`, se añade.

La confirmación empieza por **Informe guardado en** y nombra el archivo. Un archivo que ya existe no se sustituye nunca. En ese caso, escribe otro nombre.

| Opción | Qué contiene el archivo |
| --- | --- |
| **Datos completos** | Preguntas, respuestas esperadas, respuestas del modelo, ajustes, coste y evaluaciones. |
| **Solo datos agregados** | Puntuaciones, cobertura, número de respuestas por estado y las advertencias de una comparación. |

Al principio está seleccionada **Datos completos**.

> Un informe completo contiene prompts, respuestas, ajustes y evaluaciones privados. Lee tú el archivo antes de enviárselo a nadie.

**Solo datos agregados** deja fuera el modelo, el coste y todos los textos. De un benchmark que viene de un archivo da solo los totales, sin los nombres de sus categorías. Las puntuaciones se quedan, y alguien que conozca el benchmark podría reconocer de todos modos la ejecución.

**Incluir historial** está disponible con **Datos completos** y al principio está sin marcar. Añade las puntuaciones y las fechas de instantáneas completas anteriores con el mismo benchmark, el mismo modelo y los mismos ajustes, pero no sus respuestas. El informe dibuja un gráfico con ellas. La casilla está gris con **Todavía no hay historial que añadir.** si hay menos de dos instantáneas así. Las instantáneas evaluadas, calificadas de nuevo, recuperadas y parciales no tienen historial.

El informe es una sola página con **Overview**, **Metrics** y **Evidence**, y un botón **Print report**. En **Evidence** puedes buscar y filtrar las respuestas. Con **Solo datos agregados** no existe esa parte. El informe no carga nada de internet, pero necesita JavaScript, la parte de una página web que es un programa. Sin él, por ejemplo en algunas vistas previas, ves una línea que te pide activarlo y títulos sin resultados. Guarda el archivo y ábrelo en un navegador.

Un informe es para leerlo. Modelshot no puede abrirlo ni volver a comprobarlo, así que conserva también la instantánea. Para obtener un archivo JSON, usa el comando `modelshot export`. Consulta [Comandos para exportar y ver el historial](#export-and-history-commands).

En la terminal, `modelshot export SNAPSHOT` lo escribe, y con `--redact` quedan solo los totales.

## Benchmarks

Un benchmark es una lista de preguntas con sus respuestas correctas. Cada instantánea hace las preguntas de uno, y las repite más adelante para mostrar qué ha cambiado. Este capítulo explica qué benchmarks tienes, cómo mirar dentro de uno y cómo traer uno de fuera o pasárselo a alguien.

Para escribir tus propias preguntas, ve a [Nuevo benchmark](#new-benchmark).

### Página de benchmarks

Esta página reúne todos los benchmarks de este ordenador: los que vienen con Modelshot, los que has escrito o guardado y un ejemplo público. Nada de lo que hay aquí contacta con un modelo ni cuesta dinero.

Elige **Benchmarks** en la barra lateral, o pulsa Ctrl y 2. Si no sabes por dónde empezar, busca aquí tu caso:

| Lo que quieres | Lo que eliges |
| --- | --- |
| Medir un modelo sin escribir nada | **Rápido**, **Estándar** o **Exhaustivo** |
| Preguntar sobre tu propio tema o tu trabajo | **Nuevo benchmark** |
| Usar preguntas que están en una hoja de cálculo | **Nuevo benchmark** y después **Pegar preguntas de una hoja de cálculo** |
| Abrir un archivo que te ha enviado alguien | **Importar benchmark…** |
| Encontrar benchmarks que comparten otras personas | **Explorar el marketplace** |
| Usar o cambiar un benchmark que has guardado | Su fila en **Tu biblioteca** |
| Ver cómo es un benchmark terminado | **BIG-Bench Extra Hard** |

La página tiene tres listas:

- **Integrados** contiene [preguntas que prepara el propio Modelshot](#built-in-benchmarks). Al elegir una fila se abre una nueva instantánea con ellas.
- **Tu biblioteca** contiene [los benchmarks que has guardado en este ordenador](#your-library). Al elegir una fila [ves qué hay dentro](#preview-a-benchmark).
- **Ejemplo público** contiene [preguntas publicadas que vienen con la aplicación](#public-example).

Puedes visitar otras páginas y volver. El benchmark que estás leyendo o escribiendo sigue ahí. Para salir de uno que solo estás leyendo, elige **Atrás**, o elige otra vez **Benchmarks** en la barra lateral. Mientras escribes un benchmark, esta página muestra tu borrador en lugar de las listas. **Atrás** sale de él, y te pregunta antes si se fuera a perder algo.

En la terminal, `modelshot benchmark list` los muestra.

### Benchmarks integrados

Tres conjuntos de preguntas ya listos, que Modelshot prepara en tu ordenador. Te permiten medir un modelo sin escribir nada y solo se diferencian en el número de preguntas que hacen.

| Fila | Preguntas | Repetidas y nuevas |
| --- | --- | --- |
| **Rápido** | 12 | 6 y 6 |
| **Estándar** | 50 | 25 y 25 |
| **Exhaustivo** | 100 | 50 y 50 |

Las preguntas son de código, matemáticas, razonamiento, instrucciones y contexto. Las repetidas son las mismas cada vez que [vuelves a comprobar](#recheck). Las nuevas cambian siempre, así que un modelo no puede sabérselas de memoria. Consulta [Puntuación de las repetidas](#replay-score) y [Puntuación de las nuevas](#fresh-score).

Al elegir una fila se abre [Nueva instantánea](#new-snapshot) con ese tamaño seleccionado. No se inicia ni se envía nada. Si allí estaba seleccionado un benchmark tuyo, el integrado ocupa su lugar. Las [tareas adicionales](#extra-tasks) que estén activadas en ese formulario se suman a los números de arriba.

Empieza con **Rápido** para ver cómo funciona todo. Con más preguntas, la ejecución dura más, cuesta más con un proveedor de pago y permite notar mejor los cambios pequeños. [Tamaño del benchmark](#benchmark-size) te ayuda a decidir.

Estas preguntas no son un archivo. Modelshot las genera a partir de un número que se llama [semilla](#seed). Por eso no puedes abrirlas, editarlas ni exportarlas en esta página. Aun así puedes leer cada pregunta antes de una ejecución, en el formulario de una nueva instantánea o en la página que te pide permiso. Consulta [Preguntas de una ejecución](#questions-in-a-run) y [Detalles de la solicitud](#request-details).

En la terminal, `modelshot benchmark show quick`, `standard` o `thorough` describe uno.

### Tu biblioteca

La lista de los benchmarks que has guardado en este ordenador. Elige uno para leer sus preguntas, usarlo en una instantánea, cambiarlo o compartirlo.

Un benchmark llega aquí de tres maneras:

- Escribes uno y eliges **Guardar benchmark**. Consulta [Guardar un benchmark](#save-a-benchmark).
- Abres un archivo o el ejemplo público y eliges **Añadir a la biblioteca**. El mensaje es **Guardado en tu biblioteca.**
- Descargas uno del [marketplace](#marketplace-page).

Antes del primero, la lista dice **Todavía no tienes benchmarks propios**.

Una fila muestra el nombre, la versión, el número de preguntas y cuánto hace que se escribió el archivo. Si dos fueran a parecer iguales, cada fila dice también lo que solo tiene esa: su autoría o, si no, sus condiciones o, si no, una marca del archivo. El benchmark más reciente está el primero. Las otras versiones con el mismo nombre van detrás de él, así que se mantienen juntas. Guardar un cambio no sustituye nunca la versión anterior. Añade otra fila.

| Control | Qué hace |
| --- | --- |
| Una fila | Lee otra vez el archivo, lo verifica y [muestra qué hay dentro](#preview-a-benchmark). |
| **Actualizar** | Lee otra vez la carpeta. Úsalo después de añadir o quitar un archivo fuera de la aplicación. |
| **Explorar el marketplace** | Abre la [lista pública](#marketplace-page) de los benchmarks que comparten otras personas. |

**Este archivo no se puede leer** aparece en una fila si el archivo está dañado o se ha cambiado a mano. Su nombre en la lista es entonces el nombre del archivo. Elige la fila para ver el motivo, y búscalo en [Un benchmark no se acepta](#a-benchmark-is-not-accepted).

Cada benchmark es un archivo de la carpeta `benchmarks`, dentro de tu [carpeta de datos](#data-folder). La página no tiene ningún botón para eliminar uno. Elimina el archivo de esa carpeta y después elige **Actualizar**. Un archivo `.modelshot-pack` que copies en la carpeta aparece en la lista de la misma manera.

Cada instantánea conserva su propia copia de las preguntas y respuestas que ha usado. Por eso puedes eliminar un benchmark aquí y seguir leyendo, comparando y volviendo a comprobar las instantáneas que se hicieron con él.

En la terminal, `modelshot benchmark list` la muestra y `modelshot benchmark add FILE` añade un benchmark.

### Importar un benchmark

Aquí se abre un archivo de benchmark de otra persona u otro ordenador, o un archivo de texto con preguntas de una hoja de cálculo. Primero lo ves todo. No se guarda, envía ni ejecuta nada.

1. En la página **Benchmarks**, elige **Importar benchmark…**. También puedes escribir `import` en [Buscar cualquier cosa](#find-anything) y pulsar Intro. O suelta el archivo sobre la ventana y sigue por el paso 3.
2. La ventana **Importar benchmark** se abre en tu carpeta de descargas o, si no existe, en tu carpeta personal. Después de la primera vez se abre en la última carpeta que has usado, hasta que cierras Modelshot. Selecciona el archivo y elige **Abrir**.
3. Mira lo que se abre, y decide allí si quieres conservarlo.

Lo que se abre depende de la terminación del archivo:

| Terminación | Qué ocurre |
| --- | --- |
| `.modelshot-pack` | Se abre la [vista previa](#preview-a-benchmark). Elige **Añadir a la biblioteca** para conservar el benchmark, o **Usar en nueva instantánea** para ejecutarlo sin conservarlo. Si vuelves atrás sin elegir ninguna de las dos cosas, no se conserva nada. |
| `.csv`, `.tsv` o `.txt` | Se abre la página [Preguntas de una hoja de cálculo](#questions-from-a-spreadsheet) con las preguntas que ha encontrado. Si estás escribiendo un benchmark, son para ese. |
| `.xlsx`, `.xls`, `.ods` o `.numbers` | Estos no se pueden abrir. El mensaje te pide que guardes la hoja de cálculo como CSV, o que copies sus dos columnas y las pegues. CSV es un formato de texto sencillo que saben escribir todos los programas de hojas de cálculo. |

La ventana solo muestra las carpetas y los archivos de los dos primeros tipos. Para ver todos los archivos, abre la lista que hay abajo a la derecha y elige **Todos los archivos**.

Modelshot lee un archivo como texto y no ejecuta nunca nada de él. Un archivo de benchmark puede tener hasta 4 MiB, unos cuatro millones de letras, y un archivo de texto hasta 1 MiB. Un archivo se rechaza si incumple una regla, si se ha cambiado después de guardarlo o si contiene una clave de API que Modelshot conoce en esta sesión. [Un benchmark no se acepta](#a-benchmark-is-not-accepted) explica los mensajes.

Un archivo de benchmark lleva una suma de verificación, un código corto que se calcula a partir de su contenido. Que la suma coincida muestra que el contenido no ha cambiado por el camino. No prueba quién lo ha escrito, que las respuestas sean correctas ni que puedas pasárselo a otros.

En la terminal, usa `modelshot benchmark add FILE`.

### Ejemplo público

Un benchmark terminado con 30 preguntas de razonamiento publicadas, que viene con la aplicación. Ábrelo para ver un benchmark completo, o ejecútalo para tener una prueba más difícil que las integradas.

La fila es **BIG-Bench Extra Hard**. Al elegirla se abre la [vista previa](#preview-a-benchmark) y no se descarga nada. Su nombre en la vista previa, en una nueva instantánea y en los resultados es `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, o BBEH, es una colección pública de preguntas difíciles. Esta selección tiene 10 de aritmética en varios pasos, 10 de posiciones en el espacio y 10 de orden en el tiempo. Todas son de nivel 3 y se califican como [Respuesta corta](#how-to-check-the-reply). Cada instantánea hace las mismas 30, y cada una vale 3,33 puntos de una puntuación sobre 100.

Lo que debes saber antes de ejecutarlo con un modelo real:

- Las preguntas son largas. Una ejecución envía unos 27.000 [tokens](#words-used-in-the-app) de texto, antes de cualquier respuesta. Es una estimación con cuatro letras por token. Un proveedor de pago los cobra.
- Un modelo puede necesitar una respuesta larga para resolver una. Una respuesta cortada no recibe calificación. Si ocurre, aumenta el [límite de tokens de salida](#output-token-cap).
- Las preguntas no piden una línea que diga `The answer is:`, pero la calificación la busca. Sin ella, solo puede ser correcta una respuesta cuya primera línea sea el resultado y nada más. Pon `End your reply with one line in this form: The answer is: X` en el [prompt del sistema](#system-prompt), y déjalo igual en todas las ejecuciones.
- Las preguntas son públicas. Un modelo puede haberlas visto durante su entrenamiento, así que una puntuación alta puede ser memoria.
- La selección es pequeña y no es oficial. No compares su puntuación con resultados publicados, y no la leas como una medida de la capacidad general.

Las preguntas pertenecen a sus autores y se comparten con la licencia [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Si cambias una copia o se la pasas a alguien, conserva la autoría, las condiciones de reutilización y el texto sobre la fuente. Ese texto pide que las preguntas queden fuera de los datos de entrenamiento.

En la terminal, `modelshot benchmark show example` lo describe, y `modelshot snapshot --pack example` lo usa.

### Vista previa de un benchmark

Aquí ves todo lo que hay en un benchmark antes de usarlo: quién lo ha escrito, cada pregunta, cada respuesta correcta y cómo se califica lo que responde el modelo. Leerlo no envía nada.

La página **Benchmark** se abre cuando eliges una fila de tu biblioteca o el ejemplo público, abres un archivo de benchmark o guardas uno que has escrito. También muestra las preguntas de un benchmark del marketplace.

| Botón | Qué hace |
| --- | --- |
| **Usar en nueva instantánea** | Abre [Nueva instantánea](#new-snapshot) con este benchmark seleccionado. Todavía no se inicia ni se envía nada. |
| **Añadir a la biblioteca** | Conserva una copia en este ordenador. El botón no aparece cuando este mismo benchmark ya está en [tu biblioteca](#your-library). |
| **Editar** | Abre una copia en el [editor](#benchmark-editor), para cambiarlo o para tomar solo algunas de sus preguntas. Esta versión queda como está. |
| **Atrás** | Vuelve al marketplace si vienes de allí. Si no, vuelve a tu borrador si estás escribiendo uno, y a las listas si no. |

De arriba abajo ves:

- El nombre, la versión y el número de preguntas.
- La autoría y las condiciones de reutilización.
- Si cada instantánea hace las mismas preguntas, o si repite una variante de cada pregunta y hace otra que cambia. Consulta [Variantes de una pregunta](#several-versions-of-a-question).
- **Fuente y verificación**, cerrado al principio: de dónde vienen las preguntas, cómo se han seleccionado, un número que se llama **Semilla de muestreo** y la suma de verificación. La semilla es un número que algunos autores usan para escoger preguntas. Dice **sin especificar** si no hay ninguna. **SHA-256 verificado** significa que el contenido coincide con su suma de verificación. No prueba quién lo ha escrito.
- **Compartir una copia**, cerrado al principio: el botón para [exportar](#export-a-benchmark) el benchmark y el botón para [publicarlo](#publish-a-benchmark). El segundo aparece cuando has abierto la página **Marketplace**.
- **Preguntas**: una fila por pregunta, con su primera línea y cómo se califica la respuesta. Elige una fila para abrirla.

Una fila abierta muestra el tema, la habilidad, el nivel y el ID de la pregunta. La habilidad se omite si es igual que el tema. Después vienen la pregunta entera tal como la recibe el modelo, la respuesta correcta y la explicación. El modelo solo recibe la pregunta. Una pregunta que evalúa una persona indica también **Qué debe hacer una buena respuesta**. Los dos botones de la derecha copian la pregunta y la respuesta. Un texto largo aparece cortado, con un enlace para verlo entero.

**Este archivo no tiene suma de verificación propia. Comprueba la autoría y las condiciones de reutilización.** aparece con un archivo que ha escrito otro programa sin créditos. Puedes usarlo tal como está. Si eliges **Editar** y lo guardas, recibe créditos y una suma de verificación. Rellena antes los créditos, porque el editor solo puede poner ahí `Unknown` y `Check original terms`.

Después de **Usar en nueva instantánea**, el nombre del benchmark está en el cuarto recuadro de **Benchmark** en el formulario. Las [tareas adicionales](#extra-tasks), la [dificultad](#difficulty) y [Guardar como predeterminado](#save-defaults) son para las preguntas integradas, así que no aparecen. Para dejar de usar tu benchmark, elige un tamaño integrado. El formulario olvida el benchmark cuando cierras Modelshot, así que añádelo a tu biblioteca.

Para ejecutar solo una parte de un benchmark grande, elige **Editar**, desmarca las casillas de las preguntas que no quieres y elige **Guardar como versión nueva**.

> Si estás escribiendo otro benchmark y no lo has guardado, **Editar** no se abre. Tu borrador sin guardar vuelve a la pantalla y pregunta **¿Salir sin guardar? Se perderá lo que has escrito.** Si lo necesitas, elige **Seguir editando** y guarda antes el borrador.

En la terminal, usa `modelshot benchmark show NAME --questions`.

### Exportar un benchmark

El benchmark se escribe en un solo archivo, para que otra persona u otro ordenador pueda hacer exactamente las mismas preguntas. Modelshot no envía el archivo a ninguna parte.

1. Abre la [vista previa](#preview-a-benchmark) del benchmark. Un borrador tuyo tiene que estar antes [guardado](#save-a-benchmark).
2. Abre **Compartir una copia** y elige **Exportar benchmark…**.
3. La ventana **Exportar benchmark** propone la carpeta `exports`, dentro de tu [carpeta de datos](#data-folder), y un nombre formado con el nombre y la versión del benchmark, como `Capitals-1.modelshot-pack`. Puedes escribir otro. Si no pones la terminación `.modelshot-pack`, Modelshot la añade.
4. Elige **Guardar**. El mensaje **Benchmark guardado en** indica dónde está el archivo.

Tú decides cómo hacer llegar el archivo. La otra persona lo abre con [Importar benchmark…](#import-a-benchmark). Si prefieres ofrecérselo a todo el mundo, consulta [Compartir tu propio benchmark](#share-your-own-benchmark).

Un archivo que ya existe no se sustituye nunca. Si el nombre está ocupado, **Guardar** sigue gris, y al dejar el puntero sobre él aparece **Ya existe un archivo con este nombre**. Escribe entonces otro nombre. El nombre propuesto está siempre libre en la carpeta `exports`. Si exportas otra vez la misma versión, recibe un número, como en `Capitals-1-2.modelshot-pack`.

Si escribes un nombre ocupado sin su terminación, esa ventana se cierra y un mensaje encima de la página dice **ya existe. Elige otro nombre de archivo para conservar el original.** Elige otra vez **Exportar benchmark…** y escribe otro nombre.

> El archivo incluye todas las preguntas, respuestas correctas, explicaciones y criterios de evaluación, además de tus créditos, en texto legible. Comprueba que no contenga información privada. Comprueba también que puedes compartir lo que has copiado de otros.

El archivo no contiene tus claves de API, tus ajustes ni ninguna respuesta o resultado de un modelo. Si el texto del benchmark contiene una clave de API que Modelshot conoce en esta sesión, la exportación se rechaza.

Una vez que un benchmark es público, sus respuestas pueden acabar en el entrenamiento de un modelo. Guárdate una prueba para ti si quieres fiarte de ella durante mucho tiempo.

En la línea de comandos, `--pack` acepta el mismo archivo. Consulta [Comandos para crear y repetir instantáneas](#capture-and-repeat-commands).

En la terminal, usa `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página del marketplace

Una lista pública de benchmarks que comparte la gente. Puedes leer qué pone a prueba cada uno y descargarlo a tu biblioteca. Es gratis y no hace falta tener cuenta.

Un benchmark es un conjunto de preguntas con respuestas esperadas. Para abrir la lista, elige **Marketplace** en la barra lateral o pulsa Ctrl y 4. **Explorar el marketplace** en la página [Benchmarks](#benchmarks-page) lleva también aquí.

Cada fila muestra el título de un benchmark, una descripción breve, cuántas preguntas tiene, en qué idioma están y la autoría. En un marketplace con cuentas muestra también la valoración y el número de descargas. La etiqueta **En tu biblioteca** señala los que ya tienes. Los últimos que se han añadido están los primeros. Un benchmark con varias versiones tiene una sola fila, para la versión más reciente. Elige una fila para [examinarlo](#look-at-a-shared-benchmark).

| Botón | Qué hace |
| --- | --- |
| **Actualizar** | Lee otra vez al momento la lista pública. Dice **Leyendo…** hasta que llega la lista. |
| **Reintentar** | Aparece cuando no se ha podido leer la lista, y la pide otra vez. |
| **Mostrar 60 más** | Aparece debajo de las filas si coinciden más de 60 benchmarks. El número es menor cerca del final. |
| **Publicar benchmark** | Abre el formulario para [publicar uno de los tuyos](#publish-a-benchmark). |
| **Iniciar sesión** o **Tu cuenta** | Abre la página para [iniciar sesión](#sign-in-to-a-marketplace), o [tu cuenta](#marketplace-account). |

Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que allí faltan los dos últimos.

Modelshot no lee nada del marketplace antes de que abras esta página. Entonces pide la lista si no tiene ninguna, o si la última es de hace más de un día. Conserva la última lista en la carpeta `marketplace`, dentro de tu [carpeta de datos](#data-folder), así que también puedes leer la página sin conexión. Puedes eliminar esa carpeta en cualquier momento. Si has iniciado sesión en un marketplace, eso cierra tu sesión en este ordenador.

> La lista, los archivos y las valoraciones vienen de `api.modelshot.dev`, el servidor del marketplace. Ve la dirección de tu red y lo que pides, y cuenta cuántas veces se descarga cada benchmark, pero no quién lo descarga. Mirar la lista no envía ninguna clave, instantánea ni benchmark tuyos.

| Mensaje | Qué significa |
| --- | --- |
| **El marketplace no está disponible** | No se ha podido leer la lista y no hay ninguna copia anterior. El texto de debajo da el motivo. |
| **Comprueba la conexión a internet y vuelve a intentarlo.** | La dirección no ha respondido. Una lista anterior sigue en la página, con una frase como **Esta lista se leyó hace 1 día.** Después de 30 días da la fecha. |
| **Todavía no hay nada publicado en su dirección, o este benchmark se ha quitado.** | La dirección ha respondido, pero el archivo no está allí. |
| **Ha recibido demasiadas solicitudes. Vuelve a intentarlo dentro de unos minutos.** | Espera antes de elegir otra vez el botón. |
| **3 benchmarks necesitan una versión más reciente de Modelshot.** | Estos quedan fuera. Los demás funcionan como siempre. |
| **Todavía no hay nada aquí** | Se ha leído la lista, pero no contiene ningún benchmark que esta versión pueda mostrar. |

Un equipo puede tener su propia lista. Asigna a la variable `MODELSHOT_MARKETPLACE` una dirección `https` o una carpeta antes de abrir la aplicación. En lugar de **api.modelshot.dev**, la última línea de la página nombra entonces el sitio web, o dice que la lista viene de una carpeta de este ordenador. [Compartir tu propio benchmark](#share-your-own-benchmark) explica cómo crear una carpeta así.

En la terminal, `modelshot marketplace list` muestra la misma lista.

### Buscar un benchmark compartido

Un campo de búsqueda y dos listas reducen el marketplace a los benchmarks que necesitas. Solo cambian la lista en tu ordenador y no envían nada.

| Control | Qué hace | Al principio |
| --- | --- | --- |
| **Buscar benchmarks** | Deja los benchmarks que contienen todas las palabras que escribes | Vacío |
| **Cualquier idioma** | Deja un solo idioma de las preguntas | Todos los idiomas |
| **Cualquier tema** | Deja un solo tema, como **Planificación** | Todos los temas |
| **Más recientes** | Cambia el orden a **Más descargados** o **Mejor valorados**. Solo aparece en un marketplace con cuentas. | Más recientes |

La búsqueda lee el título, la descripción, la autoría, el idioma en inglés, los temas, las habilidades y el nombre corto de cada benchmark. No lee las preguntas. El orden de las palabras, las mayúsculas y los acentos no importan, y basta con una parte de una palabra. Por ejemplo, `sql english` encuentra un benchmark sobre SQL en inglés, y `comprension` encuentra un título con la palabra «comprensión».

El número que sigue a un idioma o a un tema dice cuántos benchmarks de toda la lista lo tienen. Los demás filtros no cambian ese número. Los temas con más benchmarks están los primeros, y se ofrecen 40 como máximo. Cada lista aparece solo si hay más de un idioma o tema para elegir.

Los tres filtros actúan juntos. Una fila se queda solo si los cumple todos. **No hay coincidencias** significa que ningún benchmark los cumple. Usa menos palabras, o elige **Quitar filtros** para verlo todo otra vez.

Los filtros se quedan como están mientras miras un benchmark y vuelves. La próxima vez que abras la aplicación están vacíos otra vez.

En la terminal, usa `modelshot marketplace list --search WORDS`, `--topic NAME` o `--language en`.

### Examinar un benchmark compartido

La página de un benchmark compartido dice qué pone a prueba, cómo se califican sus respuestas, quién lo ha escrito y cuál es su primera pregunta. Puedes leerla antes de descargar nada.

| Línea | Qué dice |
| --- | --- |
| **Preguntas** | Cuántas hay, y cuántas considera fáciles, medias y difíciles quien las ha escrito. Son los [niveles](#difficulty) 1, 2 y 3. |
| **Idioma** | El idioma de las preguntas. |
| **Calificación** | Cómo obtienen sus puntos las respuestas. Un benchmark puede usar más de una forma. |
| **Autoría** | El nombre que ha dado quien lo ha escrito. No lo ha verificado nadie. |
| **Autoría anterior** | Quién había escrito antes las preguntas, si el archivo lo dice. |
| **Condiciones** | Qué puedes hacer con el texto. Consulta [Compartir tu propio benchmark](#share-your-own-benchmark). Las condiciones que ya tenían las preguntas siguen valiendo y también están aquí. |
| **Versión** | La versión, el día en que se añadió a la lista y el tamaño del archivo. |

Después del número de preguntas lees una de estas dos frases. **Las mismas en cada instantánea.** significa que una comprobación repite todas las preguntas y no añade ninguna nueva. **Cada una tiene variantes, así que una comprobación puede hacer otras nuevas.** significa que cada pregunta existe en varias variantes, así que obtienes también una [puntuación de las nuevas](#fresh-score).

Las formas de calificar son las que puedes elegir cuando [escribes un benchmark](#how-to-check-the-reply):

| En Calificación | Qué cuenta |
| --- | --- |
| **Texto exacto** | Todo lo que responde el modelo tiene que ser la respuesta esperada, letra por letra. |
| **Campos JSON** | La respuesta es una lista de valores con nombre, y cuenta cada valor. |
| **Respuesta corta** | Solo cuenta la respuesta final, así que un modelo puede razonar primero y terminar con «The answer is:». |
| **Evaluada por una persona** | Tú, o un modelo que elijas, evalúas cada respuesta según sus criterios. |

**Publicado por** nombra a la persona de GitHub que ha enviado el benchmark, y **Descargas** cuenta cuántas veces se lo ha descargado la gente. Lo que opinan de él está debajo, en **Valoraciones**. Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que allí falta todo esto. Con una cuenta puedes además [valorar](#rate-a-shared-benchmark) un benchmark en esta página.

Debajo de las líneas está la **Primera pregunta**, sin su respuesta. Una pregunta larga aparece cortada. El botón que hay junto al título la copia.

- **Leer todas las preguntas** abre todas las preguntas con sus respuestas esperadas en la [vista previa](#preview-a-benchmark). Si el benchmark no está en tu biblioteca, Modelshot descarga el archivo para esto y no lo conserva. **Atrás** vuelve a esta página.
- **Descargar** añade el benchmark a tu biblioteca. Consulta [Descargar un benchmark compartido](#download-a-shared-benchmark).
- **Avisar de un problema** informa a la moderación de una respuesta incorrecta, un texto copiado o datos privados. Consulta [Avisar de un problema en un benchmark compartido](#report-a-shared-benchmark). El botón no aparece en una lista propia.
- **Atrás** vuelve a la lista.

Modelshot verifica que el archivo esté intacto. No puede verificar que todas las respuestas sean correctas, que una pregunta sea justa ni que el texto pertenezca a quien firma como autor. Lee las preguntas antes de fiarte de una puntuación.

En la terminal, usa `modelshot marketplace show NAME`.

### Descargar un benchmark compartido

El benchmark compartido se guarda en tu biblioteca, después de verificar que el archivo está completo y es el que describe la lista. Es gratis y no inicia ninguna ejecución.

1. Abre el benchmark en el marketplace y elige **Descargar**. El botón dice **Descargando…** hasta que ha llegado el archivo. Mientras tanto puedes salir de la página. Si entonces falla la descarga, el mensaje nombra el benchmark: **No se ha guardado en tu biblioteca: Leer consultas SQL.**
2. Lee el mensaje **está en tu biblioteca**, que empieza por el título del benchmark.
3. Elige **Usar en nueva instantánea**, que ocupa el lugar de **Descargar**. Abre [Nueva instantánea](#new-snapshot) con este benchmark seleccionado. No elige ningún modelo, no da ningún permiso y no envía ninguna pregunta.

Después, el benchmark funciona sin conexión. También lo encuentras en [Tu biblioteca](#your-library).

Antes de guardar nada, Modelshot compara la suma de verificación del archivo con la de la lista. Una suma de verificación es un código que descubre si un archivo ha cambiado. El archivo puede tener como máximo 4 MiB, tiene que coincidir con su descripción y tiene que superar las mismas verificaciones que un [benchmark importado](#import-a-benchmark). Contiene preguntas, respuestas y reglas de calificación, nunca un programa.

Abre **Nombre y verificación** al final de la página para ver tres datos:

- El nombre corto, como `read-sql`. Lo usa la [línea de comandos](#marketplace-commands), y tu biblioteca y tus instantáneas lo muestran en lugar del título.
- La versión.
- **SHA-256**, la suma de verificación de la lista.

La suma de verificación descubre un archivo dañado o cambiado por otro. No prueba quién ha escrito el benchmark.

Si se publica una versión nueva, la página vuelve a ofrecer **Descargar**. La versión nueva pasa a ser una segunda entrada de tu biblioteca, y la antigua se queda. Dos instantáneas solo se pueden comparar si las dos han usado la misma versión, así que conserva la antigua mientras quieras repetirla.

| Mensaje | Qué hacer |
| --- | --- |
| **es distinto del que hay en la lista. Actualiza la lista y vuelve a intentarlo.** | Vuelve atrás, elige **Actualizar** y descárgalo otra vez. Si el mensaje aparece de nuevo, el archivo no es el que describe la lista. No lo uses. |
| **su contenido no coincide con su descripción.** | No lo uses, y [avisa del problema](#report-a-shared-benchmark). |
| **el archivo es más grande de lo esperado.** | Lo mismo. No se ha guardado nada. |
| **necesita una versión más reciente de Modelshot.** | Instala una versión más reciente. |
| **Comprueba la conexión a internet y vuelve a intentarlo.** | No se ha guardado nada. Elige **Descargar** otra vez más tarde. |

> Una ejecución con un proveedor en la nube envía las preguntas del benchmark a ese proveedor y puede costar dinero. La descarga en sí no hace ninguna de las dos cosas.

En la terminal, usa `modelshot marketplace get NAME`.

### Compartir tu propio benchmark

Puedes pasar un benchmark tuyo a otras personas como archivo, o ponerlo en una lista que lee un equipo. Modelshot no lo publica nunca por ti, así que nada se hace público sin que tú des el paso.

Hay tres maneras:

- **El marketplace.** Todas las personas que lo usan pueden encontrar tu benchmark, y lo publicas desde la aplicación. Consulta [Publicar benchmark](#publish-a-benchmark).
- **Un archivo para gente que conoces.** Abre el benchmark en [Tu biblioteca](#your-library), y elige **Compartir una copia** y después **Exportar benchmark…**. Envía el archivo como prefieras. Los demás lo abren con **Importar benchmark…**. Consulta [Exportar un benchmark](#export-a-benchmark).
- **Una lista propia.** Una carpeta en un disco compartido o en un servidor web funciona como marketplace. Los pasos están más abajo.

Para crear una lista propia necesitas la [línea de comandos](#command-line-basics):

1. Exporta el benchmark. Lee otra vez todas sus preguntas, respuestas, explicaciones y criterios.
2. Crea una carpeta vacía para la lista, por ejemplo `my-marketplace`.
3. Describe el benchmark con `modelshot marketplace prepare`. Le pones un título, un resumen, temas, tu nombre como autoría y las condiciones de reutilización.
4. Añade el archivo descrito con `modelshot marketplace accept`. Con eso, el benchmark está en la lista.
5. Di a los demás que asignen a `MODELSHOT_MARKETPLACE` la carpeta o su dirección `https`. Encuentran el benchmark en **Marketplace**.

[Comandos del marketplace](#marketplace-commands) tiene un ejemplo y todas las opciones.

Las condiciones de reutilización dicen a los demás qué pueden hacer con tu texto. Elige una de estas cinco:

| Condiciones | Qué permiten |
| --- | --- |
| `CC-BY-4.0` | Cualquiera puede usarlo y modificarlo si reconoce la autoría. Es el valor predeterminado. |
| `CC0-1.0` | Cualquiera puede usarlo y modificarlo sin condiciones. |
| `CC-BY-SA-4.0` | Como la primera, y los cambios que se compartan necesitan las mismas condiciones. |
| `MIT` | Condiciones pensadas para software. El aviso de derechos de autor tiene que mantenerse. |
| `Apache-2.0` | Condiciones pensadas para software, con permiso para usar patentes. |

Pon estas condiciones solo a un texto que hayas escrito tú o que tengas permiso para pasar a otros. Si el archivo ya nombra una autoría u otras condiciones, Modelshot las conserva junto a las tuyas. **Privado** y **Comprueba las condiciones originales** no son condiciones de reutilización, así que las tuyas ocupan su lugar.

> Todas las personas que pueden leer la lista pueden leer cada pregunta, respuesta esperada, explicación y criterio, y también tu nombre como autoría, la fuente y las condiciones. Quien haya descargado una copia la conserva cuando quitas el benchmark.

Tus instantáneas, resultados, claves y otros benchmarks no forman parte del archivo. `prepare` rechaza un texto que parezca una clave de API y señala las direcciones de correo y las carpetas de un ordenador personal. No puede encontrar todo lo que es privado, así que lee tú el texto.

Dos cosas que debes saber antes de compartir:

- Las respuestas de un benchmark público pueden acabar en el entrenamiento de un modelo. El benchmark mide entonces la memoria. No publiques una prueba de la que quieras fiarte durante mucho tiempo.
- Con otro nombre en la autoría u otras condiciones, la copia compartida pasa a ser un benchmark distinto. Sus instantáneas no se pueden comparar con las de tu primer archivo. Descarga la copia compartida y usa esa a partir de entonces.

En la terminal, `modelshot marketplace prepare BENCHMARK` describe un benchmark y escribe el archivo que publica una lista. `modelshot marketplace accept` lo añade a una carpeta. `modelshot marketplace publish` lo envía a un marketplace con cuentas, como explica el capítulo siguiente.

## Publicar y valorar benchmarks

Con una cuenta en el marketplace publicas tus propios benchmarks, valoras los de otras personas y ves tus avisos. Este capítulo lo explica desde el primer inicio de sesión hasta el trabajo de la moderación. Para buscar, leer y descargar un benchmark nunca hace falta una cuenta.

Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que allí faltan los botones de este capítulo. Aun así puedes buscar y descargar sus benchmarks.

### Iniciar sesión en un marketplace

La sesión se inicia con tu cuenta de GitHub, en la página de GitHub y con un código corto. Modelshot no ve nunca tu contraseña.

1. En la página **Marketplace**, elige **Iniciar sesión** y después **Continuar con GitHub**. Aparece un código.
2. Elige **Copiar el código y abrir GitHub**. Tu navegador abre `https://github.com/login/device`. Pega allí el código.
3. GitHub muestra qué aplicación pide acceso. Continúa solo si dice **Modelshot Marketplace** y si acabas de empezar esto tú. Pide únicamente tus datos públicos.
4. Vuelve a Modelshot. La página continúa sola.

> No introduzcas nunca un código que te haya enviado alguien. Con él, esa persona tendría una sesión iniciada como si fueras tú.

El marketplace conoce tu nombre y tu número de GitHub, y la fecha en que te registraste allí. Los demás ven tu nombre junto a lo que publicas y valoras. Si GitHub rechaza el código o ha caducado, elige otra vez **Continuar con GitHub** para obtener uno nuevo.

La sesión dura 90 días, también en la terminal del mismo ordenador. Los datos de la sesión son un archivo privado de la carpeta `marketplace`, dentro de tu [carpeta de datos](#data-folder), y solo se envían al marketplace que los ha dado.

**Cerrar sesión** en **Tu cuenta** la termina en este ordenador, incluso sin conexión. Si tienes sesiones iniciadas en varios ordenadores, la página lo dice y ofrece **Cerrar todas las sesiones**. Úsalo cuando has perdido un ordenador o lo compartes. Si la respuesta no llega, la página dice que puede que ya se haya hecho, y vuelve a leer tu cuenta para mostrar cómo está ahora.

En la terminal: `modelshot marketplace login`, `modelshot marketplace logout` y `modelshot marketplace logout --everywhere`.

### Cuenta del marketplace

La página de tu cuenta muestra los benchmarks, las valoraciones y los avisos que llevan tu nombre en el marketplace, y te permite retirarlos.

Elige **Tu cuenta** en la página **Marketplace**. Tiene hasta tres listas:

- **Tus benchmarks** contiene todas las versiones que has enviado, con su estado. **Pendiente de aprobación** significa que una persona todavía tiene que leerla. **Oculto por la moderación** viene con el motivo.
- **Tus valoraciones** contiene tus estrellas y tus comentarios.
- **Tus avisos** contiene los avisos que has enviado con tu nombre, y si la moderación los ha cerrado.

**Eliminar…**, junto a una valoración o un aviso, te pregunta una vez más antes de eliminarlo. Cuando la moderación ha ocultado una valoración, **Eliminar su texto…** ocupa su lugar y deja las estrellas ocultas.

**Retirar…** retira una versión. Ya no la puede descargar nadie, pero quien tenga una copia la conserva. Una versión que ha sido pública se queda en tu lista y no se puede volver a usar, así que una corrección necesita un número de versión más alto, como 1.1 después de 1.0. Una valoración que ha ocultado la moderación también se queda en la lista después de eliminarla.

**Eliminar tu cuenta** elimina tu nombre, tus valoraciones y todos los benchmarks que has publicado allí, al momento y para siempre. Los nombres de los benchmarks que han sido públicos siguen ocupados, también para ti, para que nadie pueda hacerse pasar por ti. En este ordenador no cambia nada. **Qué queda después** abre la página del marketplace que indica todo lo demás. Si no llega ninguna respuesta, Modelshot vuelve a mirar tu cuenta. Si ya no existe, se abre la página **Iniciar sesión** y te advierte de que iniciar sesión crearía una cuenta nueva.

Si la moderación ha cerrado tu cuenta, todavía puedes verla y eliminar lo que contiene. Ya no puedes publicar ni valorar. La página con las condiciones dice cómo reclamar.

En la terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` y `modelshot marketplace delete-account`.

### Publicar benchmark

Al publicarlo, uno de tus benchmarks pasa a estar en el marketplace, donde todo el mundo puede leer cada pregunta y cada respuesta, descargarlo y valorarlo.

Nada sale de este ordenador hasta que eliges **Publicar** al final.

> Quien haya descargado una copia la conserva. Lee otra vez tus preguntas antes de publicar, y busca nombres, direcciones y texto que pertenezca a tu empresa o a tus clientes.

1. Guarda el benchmark en [tu biblioteca](#your-library).
2. En la página **Marketplace**, elige **Publicar benchmark** y selecciónalo en la lista. **Publicar en el marketplace…**, que está en **Compartir una copia** de un benchmark, lleva al mismo formulario.
3. Descríbelo. La gente busca en el título, en la frase sobre lo que pone a prueba y en los temas.
4. Elige qué pueden hacer con él los demás, marca las dos casillas y elige **Publicar**.

| Campo | Qué admite |
| --- | --- |
| **Título** | De 3 a 80 caracteres, sin espacios al principio ni al final. Ningún otro benchmark puede tener el mismo. |
| **Qué pone a prueba, en una o dos frases** | De 20 a 280 caracteres |
| **Temas, separados por comas** | De 1 a 5, como `math, everyday life` |
| **Idioma de las preguntas** | El idioma en que están escritas. Al principio es inglés, y la gente filtra por él. |
| **Autoría, visible para todo el mundo** | Un nombre que eliges tú. Tu nombre de GitHub aparece en cualquier caso como el de quien lo publica. |
| **Qué pueden hacer con él los demás** | Las condiciones de reutilización. Consulta [las cinco que puedes elegir](#share-your-own-benchmark). |
| **Nombre** y **Versión** | Letras sin acentos, cifras, guiones, guiones bajos y puntos. El nombre es tuyo una vez que se publica. |

**Mira esto antes** enumera direcciones de correo, rutas personales y texto que parece una clave. Una clave detiene la publicación. También la detiene una clave de API que hayas introducido desde que abriste Modelshot, tenga el aspecto que tenga. Lo demás tienes que juzgarlo tú. Ninguna comprobación lo encuentra todo.

Si el benchmark nombra otra autoría u otras condiciones, esos créditos se quedan en el archivo, y el formulario lo dice. Marca **Este trabajo es mío** solo si el nombre anterior también es tuyo.

Hasta que una persona haya aprobado uno de tus benchmarks, todo lo que envías se queda a la espera, como máximo tres versiones a la vez. La respuesta está en **Tu cuenta**. Después, los nuevos aparecen al momento, a no ser que la moderación haya tenido que ocultar antes algo tuyo o las mismas preguntas.

Una versión publicada no cambia nunca. Para corregirla, publícala otra vez con el mismo nombre y un número de versión más alto, como 1.1 después de 1.0. Una cuenta puede publicar 10 versiones en un día y tener 10 MB en total, y un solo archivo puede tener 1 MB.

En la terminal: `modelshot marketplace prepare` escribe el archivo y `modelshot marketplace publish` lo envía. Consulta [Comandos de la cuenta del marketplace](#marketplace-account-commands).

### Valorar un benchmark compartido

Puedes dar a un benchmark de una a cinco estrellas y decir en pocas palabras qué estaba bien o mal. Tu valoración ayuda a otras personas a elegir, y es pública con tu nombre de GitHub.

Abre un benchmark en la página **Marketplace** y baja hasta **Valoraciones**. Elige las estrellas, escribe si quieres un comentario de hasta 500 caracteres y elige **Publicar mi valoración**. Puedes cambiarla en cualquier momento. **Eliminar…** te pregunta una vez más antes de eliminarla.

- Valora solo benchmarks que hayas usado. Las estrellas son para las preguntas, no para el modelo que las ha respondido.
- No puedes valorar tu propio benchmark.
- Tu cuenta de GitHub debe tener al menos 30 días.
- La moderación puede ocultar un comentario que incumpla las condiciones. Ves el motivo en su lugar, y en **Tu cuenta**.

La lista de benchmarks muestra una valoración nueva en unos diez minutos. **Mejor valorados** tiene en cuenta también cuántas valoraciones hay, así que una sola valoración de cinco estrellas pesa menos que muchas buenas.

Las valoraciones son opiniones. Lee tú las preguntas antes de fiarte de una puntuación.

En la terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` y `modelshot marketplace ratings`.

### Avisar de un problema en un benchmark compartido

Con un aviso informas a la moderación de una respuesta incorrecta, un trabajo copiado, datos privados o algo dañino. Puedes hacerlo sin cuenta, y quien ha publicado el benchmark no sabe quién ha avisado.

Abre el benchmark en la página **Marketplace**, elige **Avisar de un problema** al final, selecciona el motivo y escribe qué está mal. Nombra la pregunta para que se pueda encontrar. **Enviar aviso** está disponible a partir de 10 caracteres.

Si has iniciado sesión, tu aviso lleva tu nombre de GitHub, que solo ve la moderación. Desmarca **Enviarlo con mi nombre de GitHub** para no incluirlo. Puedes eliminar un aviso con tu nombre en **Tu cuenta**. Uno sin tu nombre no se puede eliminar, porque nadie puede saber que es tuyo.

Una persona lee todos los avisos. Un aviso que ya tiene respuesta se elimina 90 días después.

Una lista propia no tiene ese botón, así que díselo a la persona que la mantiene.

En la terminal: `modelshot marketplace report` y `modelshot marketplace unreport`.

### Página de moderación

En esta página, la moderación lee los benchmarks nuevos antes de que aparezcan y responde a los avisos de otras personas. No la ve nadie más.

Elige **Moderación** en **Tu cuenta**. La página tiene dos listas.

**Pendientes de aprobación** contiene todo lo que viene de cuentas sin ningún benchmark aprobado. Los siguientes de una cuenta esperan aquí solo si la moderación ha tenido que ocultar antes algo suyo o las mismas preguntas. **Leer todas las preguntas** abre el benchmark, y solo entonces puedes elegir **Aprobar**. Con eso se publica exactamente el archivo que has leído. Si quien lo publica lo ha cambiado mientras tanto, la página lo dice y lo lees otra vez. No puedes aprobar uno cuyo título o cuyas preguntas ya tenga otro benchmark público. **Rechazar…** te pide el motivo, y Modelshot no puede deshacerlo.

**Avisos** contiene los avisos abiertos, agrupados los que son sobre la misma versión. **Ocultarlo…** saca el benchmark del marketplace y cierra los avisos abiertos sobre lo que oculta. Elige **Ocultar todas las versiones** si el problema está en todas. **Cerrar avisos** les da respuesta y no cambia nada más.

Modelshot no puede deshacer eso. Un benchmark oculto solo vuelve a aparecer si quien lo publica envía una versión corregida y tú la apruebas.

**Ocultar…**, junto a una valoración del marketplace, oculta solo esa. Modelshot tampoco puede deshacerlo.

Un motivo tiene al menos 10 caracteres, y lo lee la persona a la que afecta. Di qué está mal y qué haría falta para corregirlo.

**Cerrar cuenta…** oculta todo lo que ha publicado y valorado una cuenta y cierra los avisos abiertos sobre ello. Esa persona ya no puede participar. Modelshot no puede deshacerlo. Úsalo para abusos repetidos o graves. Aquí no puedes cerrar tu propia cuenta.

En la terminal: `modelshot marketplace moderate`, con `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` y `close-account`.

## Escribir tu propio benchmark

Tú escribes preguntas de las que conoces la respuesta correcta. Modelshot las hace, califica cada respuesta y repite las mismas preguntas cuando quieres saber si un modelo sigue respondiendo igual de bien.

Basta con una pregunta y su respuesta. Todo lo demás tiene un valor que funciona, y puedes cambiarlo más tarde. [Editor de benchmarks](#benchmark-editor) te guía paso a paso por un primer benchmark.

### Nuevo benchmark

La primera página pregunta cómo se sabe que una respuesta es correcta. Lo que elijas abre un formulario adecuado, o una página para traer preguntas que ya tienes. Todavía no se guarda ni se envía nada.

Llegas a ella con **Nuevo benchmark** en la página [Benchmarks](#benchmarks-page). Hay otros tres caminos: **Escribir benchmark nuevo**, que está en **Propio** en una nueva instantánea, **Escribir tus propias preguntas** en una página **Instantáneas** vacía o entre los [Primeros pasos](#first-steps) abiertos, y **Nuevo benchmark** en [Buscar cualquier cosa](#find-anything).

En **¿Cómo se sabe que una respuesta es correcta?** hay tres opciones:

| Opción | Cuándo elegirla | Cómo se califican las respuestas |
| --- | --- | --- |
| **Cada pregunta tiene una respuesta corta** | La respuesta es una palabra, un número o una letra, como `Paris`, `85` o `B` | **Respuesta corta** |
| **Evaluaré yo las respuestas** | Pides una redacción, un resumen, una traducción o un correo | **La evalúo yo** |
| **La respuesta son datos en JSON** | Otro programa va a leer la respuesta, o quieres varios valores a la vez | **Campos JSON** |

Si tienes dudas, elige la primera. Es la que menos trabajo da, porque Modelshot califica todas las respuestas por ti.

La opción solo decide cómo se califica la primera pregunta. Después, cada pregunta puede calificarse a su manera, con [Cómo calificar la respuesta](#how-to-check-the-reply). Allí encuentras además una cuarta forma, **Texto exacto**.

En **O empieza con algo ya preparado** hay dos más:

| Opción | Qué se abre |
| --- | --- |
| **Pegar preguntas de una hoja de cálculo** | Una página para dos columnas, la pregunta y su respuesta, o para un archivo CSV. Consulta [Preguntas de una hoja de cálculo](#questions-from-a-spreadsheet). Las preguntas se califican como respuesta corta. |
| **Modificar un ejemplo terminado** | Un benchmark con el nombre **Everyday questions** y tres preguntas con sus respuestas. Léelas, cámbialas por las tuyas o guárdalas como están para ver cómo funciona. |

Para pegar preguntas que quieres evaluar tú, elige primero **Evaluaré yo las respuestas** y después **Pegar de una hoja de cálculo** en el formulario que se abre. La segunda columna es entonces lo que debe hacer una buena respuesta.

**Atrás** lleva a la lista de benchmarks. Si tienes un borrador sin guardar, aparece ese borrador en lugar de esta página. Guárdalo o sal de él antes de empezar otro.

En la terminal, `modelshot benchmark new --out quiz.json` escribe una hoja que rellenas con tu propio editor.

### Editor de benchmarks

El formulario donde escribes un benchmark: su nombre, sus preguntas con las respuestas y cómo se califica cada una. Desde aquí no se envía nada a ningún modelo.

Sigue una vez estos pasos con el ejemplo. No cuestan nada.

1. En la página **Benchmarks**, elige **Nuevo benchmark** y después **Cada pregunta tiene una respuesta corta**.
2. Escribe un **Nombre**, por ejemplo `Delivery desk`.
3. En **Pregunta**, pega el primer texto de abajo. En **Respuesta correcta**, escribe `Wednesday`.
4. En **Probar una respuesta**, escribe `The answer is: wednesday.` Lees **Correcta. Obtiene la puntuación máxima.**
5. Elige **Añadir pregunta**. Pega el segundo texto de abajo y escribe `135` como respuesta correcta.
6. Elige **Guardar benchmark**. Si falta algo, la página [dice qué es y te lleva allí](#save-a-benchmark).
7. Elige **Usar en nueva instantánea**. Pon **Simulación** como proveedor y **Todas correctas** en **Respuestas simuladas**. Después elige **Crear instantánea**. Es gratis y no envía nada. Todas las respuestas son correctas, porque la simulación copia las tuyas. Eso prueba que el benchmark funciona, no que tus respuestas sean correctas.
8. Para medir un modelo real, crea otra instantánea con un [proveedor](#provider) distinto. Ves las preguntas antes de que se envíe nada.

La primera pregunta:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

La segunda pregunta:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

La página se llama **Nuevo benchmark** mientras escribes uno nuevo, y **Editar benchmark** cuando cambias uno que ya tienes. Tiene estas partes:

| Parte | Qué hace |
| --- | --- |
| **Nombre** | Es el nombre del benchmark en tu biblioteca, en una nueva instantánea y en los resultados. |
| **Preguntas** | Una fila por pregunta. Elige una fila para abrirla o cerrarla. Su nombre es la primera línea de la pregunta. |
| **Subir** | La flecha de una fila sube la pregunta un puesto. Una instantánea hace las preguntas en este orden. |
| **Quitar** | La cruz de una fila saca la pregunta. **Deshacer**, debajo de la lista, la devuelve a su sitio. Puedes deshacer varias, primero la última. |
| **Añadir pregunta** | Añade al final una pregunta vacía y la abre. Se califica como la pregunta anterior. |
| **Pegar de una hoja de cálculo** | Añade [muchas preguntas a la vez](#questions-from-a-spreadsheet). |
| **Más opciones** | Contiene [Versión y créditos](#version-and-credits) y las [variantes de una pregunta](#several-versions-of-a-question). |

Un nombre en el archivo puede tener letras de la A a la Z, cifras, guiones, guiones bajos y puntos, hasta 64 en total. Puedes escribir cualquier nombre. Si hay que escribirlo de otra manera, la línea de debajo muestra cómo, por ejemplo **Se mostrará como «Historia-de-Espana».** para `Historia de España`.

Cuando editas un benchmark con dos preguntas o más, cada fila tiene una casilla. Solo pasan a la versión nueva las preguntas marcadas. **Seleccionar todas** y **Quitar selección** cambian todas las casillas, y la cuenta de al lado, como **3 de 3 seleccionadas**, muestra el resultado. Una pregunta sin marcar se queda en el borrador y no se comprueba si tiene errores. Un mensaje dice cuántas deja fuera la versión nueva. La versión anterior conserva todas las preguntas.

Un benchmark admite hasta 50 preguntas. Al llegar a 50 desaparecen los botones para añadir más.

¿Cuántas necesitas? Todas las preguntas pesan lo mismo, así que con 2 preguntas un fallo cuesta la mitad de la puntuación, y con 20 cuesta 5 puntos de 100. Cuando [comparas dos instantáneas](#how-sure-a-comparison-is), menos de 6 preguntas no pueden mostrar nunca que un cambio difícilmente se deba a la casualidad. Para tener un margen del cambio hacen falta al menos 12. Así que prevé 12 o más.

> Un borrador no está guardado hasta que guardas el benchmark. Puedes visitar otras páginas y se mantiene, pero se pierde al cerrar Modelshot. Si eliges **Atrás** con cambios sin guardar, lees **¿Salir sin guardar? Se perderá lo que has escrito.** Elige **Seguir editando** para continuar, o **Descartar borrador** para renunciar a él. Si cierras la ventana, Modelshot también te pregunta. Consulta [Cerrar Modelshot](#closing-modelshot).

En la terminal, `modelshot benchmark edit NAME --out quiz.json` escribe las preguntas en una hoja para cambiarlas en tu propio editor, y `modelshot benchmark save quiz.json` lo guarda.

### Pregunta y respuesta

Cada pregunta tiene un texto que lee el modelo, la respuesta correcta que tú conoces y una nota para ti que dice por qué es correcta. El modelo no recibe nunca las dos últimas.

**Pregunta** es todo lo que recibe el modelo, junto con un [prompt del sistema](#system-prompt) si has puesto uno. El modelo no sabe nada de ti, de tus otras preguntas ni de ejecuciones anteriores. Así que una buena pregunta:

- Da todos los datos que hacen falta, con sus unidades.
- Tiene una sola respuesta correcta, que has comprobado tú.
- Dice cómo redondear, qué hacer en caso de empate y de qué forma escribir la respuesta.
- Se parece al trabajo que quieres que haga el modelo.
- Es lo bastante difícil para que algunos modelos fallen. Si todas las respuestas son correctas, un modelo mejor no puede demostrarlo.

Por ejemplo, `When does the parcel arrive?` es una mala pregunta, porque el modelo no sabe cuándo ha salido el paquete. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` se puede responder.

El nombre del segundo campo depende de [cómo se califica la respuesta](#how-to-check-the-reply):

| Campo | Se usa con | Qué escribir |
| --- | --- | --- |
| **Respuesta correcta** | **Respuesta corta** | Solo la respuesta, en una línea, como `Wednesday` o `135` |
| **Respuesta exacta** | **Texto exacto** | La respuesta entera, letra por letra |
| **Respuesta correcta, en JSON** | **Campos JSON** | Un objeto JSON, como `{"city": "Paris"}` |
| **Una buena respuesta para comparar (opcional)** | **La evalúo yo** | Un ejemplo que ayuda a la persona que evalúa |

Modelshot compara con este texto todo lo que responde el modelo, excepto en el último caso, donde decide una persona. Si el texto está equivocado, las respuestas correctas parecen incorrectas, y Modelshot no puede darse cuenta. Calcúlalo dos veces, o pregunta a otra persona.

**Por qué es correcta (opcional)** es una nota, como `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Los resultados la muestran debajo de la respuesta esperada, así que meses después ves por qué ha fallado una respuesta sin tener que resolver otra vez la pregunta. Si la dejas vacía, **Quien lo ha escrito no ha dado ninguna explicación.** aparece en su lugar.

Una pregunta puede tener hasta 96 KiB, una respuesta hasta 8 KiB y una nota hasta 4 KiB. Un KiB son 1024 bytes. Una letra normal ocupa un byte y una con acento dos, así que 96 KiB son unas 98.000 letras normales. En un benchmark no puede haber dos preguntas iguales.

> Cuando ejecutas el benchmark, cada pregunta va al proveedor que eliges. La respuesta y la nota se quedan en tu ordenador, pero puede leerlas cualquiera que reciba el archivo de benchmark, una instantánea hecha con él o un informe completo de esa instantánea. No incluyas nombres, contraseñas ni otros datos privados.

Hay una excepción. El [modelo juez](#ai-judge), que inicias tú desde la línea de comandos, envía la pregunta, la respuesta del modelo, tu respuesta y los criterios de evaluación al modelo que evalúa.

En la terminal, la hoja tiene los campos `question`, `answer` y `explanation`. Consulta [Comandos de benchmarks](#benchmark-commands).

### Cómo calificar la respuesta

Aquí decides cómo se compara lo que responde el modelo con tu respuesta. Hay cuatro formas: una respuesta corta, el texto exacto, campos de datos o tu propia evaluación. Cada pregunta puede tener una distinta.

| Opción | Para qué sirve | Puntos |
| --- | --- | --- |
| **Respuesta corta** | Una palabra, un número o una letra, también después de una explicación larga | 1 o ninguno |
| **Texto exacto** | Un código o una frase fija, cuando lo que se pone a prueba es la propia forma | 1 o ninguno |
| **Campos JSON** | Varios valores a la vez | 1 por la forma y 1 por cada valor correcto |
| **La evalúo yo** | Redacciones, resúmenes, traducciones y otros textos libres | 1 por cada criterio que indicas |

Los puntos de una pregunta se dividen entre los que puede tener, así que todas las preguntas pesan lo mismo. Un benchmark nuevo empieza con la forma que has elegido en la [primera página](#new-benchmark), y una pregunta nueva con la de la pregunta anterior. Prueba lo que has elegido con [Probar una respuesta](#try-an-answer).

**Respuesta corta** busca en la respuesta del modelo el último `The answer is` o `The final answer is`, con dos puntos o sin ellos, y lee la primera línea de texto que sigue. Si faltan estas palabras, la primera línea de la respuesta tiene que ser el resultado y nada más.

| Respuesta correcta | Respuesta del modelo | Resultado |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Correcta |
| `Paris` | `Paris` | Correcta |
| `Paris` | `The answer is: **Paris**` | Correcta |
| `Paris` | `**The answer is:** Paris` | Sin puntos, los signos de negrita rodean las palabras que no son |
| `Paris` | `The capital is Paris` | Sin puntos, la respuesta no está sola |
| `Paris` | `The answer is: Paris, France` | Sin puntos, hay otra palabra |
| `85` | `The answer is: 85.0` | Correcta, los números son iguales |
| `85` | `The answer is: 85 minutes` | Sin puntos, hay una unidad |
| `1000` | `The answer is: 1,000` | Sin puntos, escribe los números sin separador de millares |
| `10.5` | `The answer is: 10,5` | Sin puntos, el signo decimal es distinto |
| `B` | `The answer is: (B)` | Correcta |
| `Velázquez` | `The answer is: Velazquez` | Sin puntos, falta el acento |

Las mayúsculas, un punto final, los signos de negrita alrededor de la respuesta y un espacio después de una coma no importan. En `The answer is`, la T mayúscula sí importa. Di en tu pregunta qué unidad, qué idioma y qué signo decimal esperas.

**Pedir al modelo que termine con «The answer is: …»** añade una línea después de tu pregunta: `End your reply with one line in this form: The answer is: X`. Así el modelo sabe dónde poner su respuesta, y puede explicarse antes. Deja la casilla marcada, a no ser que tu pregunta ya lo pida. La línea forma parte de la pregunta, así que se envía, se guarda y aparece en la vista previa. Está en inglés, también cuando tu pregunta no lo está. La casilla está marcada en una pregunta nueva, y también en una que cambias de otra forma a **Respuesta corta**.

**Texto exacto** exige los mismos caracteres y nada más, con las mismas mayúsculas, espacios y saltos de línea. Para `Wednesday`, la respuesta `Wednesday` es correcta. `wednesday`, `Wednesday.`, `"Wednesday"` y `It is Wednesday` no obtienen nada. Termina tu pregunta con una frase como `Reply with the weekday and nothing else.` Si tu texto empieza o termina con un espacio o una línea vacía, un mensaje lo dice, porque la respuesta del modelo también tiene que llevarlo.

**Campos JSON** es para datos. JSON es una manera de escribir entre llaves valores con nombre, y cada valor con nombre es un campo. Si la respuesta correcta es `{"chairs": 3, "total": 135}`, una respuesta puede obtener 3 puntos:

| Respuesta | Puntos | Por qué |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 de 3 | El orden no importa |
| `{"chairs": 3, "total": 120}` | 2 de 3 | Un valor es incorrecto |
| `{"chairs": 3, "total": "135"}` | 2 de 3 | Un número entre comillas es texto, no un número |
| `{"chairs": 3, "total": 135.0}` | 2 de 3 | `135` y `135.0` cuentan como distintos |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 de 3 | La forma tiene un campo de más |
| `{"chairs": 3}` | 1 de 3 | Se pierden la forma y un valor |
| `The order is {"chairs": 3, "total": 135}` | 0 de 3 | Hay texto alrededor del objeto |

Tres acentos graves alrededor del objeto, que muchos modelos añaden, también hacen perder todos los puntos. Así que nombra los campos en tu pregunta y termínala con `Return only the JSON object, without a code block.` El texto de un valor tiene que coincidir letra por letra, también en las mayúsculas, y dentro de una lista cuenta el orden. Tu respuesta necesita de 1 a 12 campos. Sus nombres pueden tener hasta 64 letras de la A a la Z, cifras, guiones, guiones bajos y puntos.

**La evalúo yo** no da ninguna puntuación por sí sola. Modelshot reúne las respuestas, y tú puntúas cada una después con [Evaluar una respuesta](#review-an-answer), o con el [modelo juez](#ai-judge) desde la línea de comandos. Hasta entonces, la respuesta no tiene calificación y queda fuera de la media. En **Qué debe hacer una buena respuesta**, escribe un criterio en cada campo, como `Names the two causes` o `Has fewer than 100 words`. **Añadir otro punto** añade un campo, hasta 12, y la cruz quita uno. Cada criterio puede tener hasta 1 KiB. Escribe criterios que una persona pueda responder con sí o no, para que dos personas lleguen al mismo resultado.

En la terminal lo indica el campo `rule` de la hoja, con `short`, `exact`, `json` o `written`. `modelshot benchmark new --rule exact --out quiz.json` escribe una hoja con esta regla. Con `--from FILE` pone la regla en todas las preguntas del archivo.

### Probar una respuesta

Escribe aquí lo que podría responder un modelo y mira al momento si contaría como correcto. Se usa la misma calificación que en una ejecución real. No se envía nada, y lo que escribes aquí no se guarda.

El campo está en todas las preguntas que califica el propio Modelshot. No aparece con **La evalúo yo**. El resultado aparece cuando están rellenas tu propia respuesta y la respuesta que pruebas.

| Mensaje | Qué significa |
| --- | --- |
| **Correcta. Obtiene la puntuación máxima.** | Esta respuesta obtiene todos los puntos. |
| **Sin puntos. La respuesta final es distinta.** | Modelshot ha leído una respuesta que no es la tuya. Busca una unidad, una segunda palabra, un acento que falta, signos de negrita alrededor de las palabras que no son, o una letra minúscula al principio de `The answer is`. |
| **Sin puntos. El texto tiene que ser solo la respuesta o terminar con «The answer is: …».** | El texto es una frase, y Modelshot no puede saber qué parte es la respuesta. |
| **Sin puntos. El texto es distinto, contando los espacios y los signos.** | Con **Texto exacto**, cuenta cada carácter. |
| **Sin puntos. Debe ser un solo objeto JSON con exactamente estos campos.** | Con **Campos JSON**, hay otro texto, o falta o sobra un campo. |
| **2 de 3 puntos. total debería ser 135.** | Con **Campos JSON**, este valor es distinto. Los demás obtienen sus puntos. |

Consulta en [Cómo calificar la respuesta](#how-to-check-the-reply) los puntos de cada forma.

Prueba más cosas que la respuesta perfecta. Por ejemplo:

- Tu propia respuesta metida en una frase completa.
- La respuesta con su unidad, o sin su acento.
- Una respuesta incorrecta que se parece. Tiene que fallar.

Si una buena respuesta no obtiene puntos, cambia la pregunta para que pida una forma más clara, o califícala de otra manera.

El campo admite una sola línea. Los saltos de línea de un texto que pegas se convierten en espacios. Por eso, una respuesta que continúa en una línea nueva después del resultado puede fallar aquí y valer en una ejecución. En un benchmark con [variantes](#several-versions-of-a-question), tu respuesta se compara con la de **Variante 1**.

En la terminal, usa `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Tema, nivel e ID

Etiquetas que ordenan tus preguntas, para que los resultados puedan mostrar en qué tipo de pregunta falla un modelo. No se envían al modelo y no cambian cómo se califica una respuesta.

Abre **Tema, nivel e ID** al final de una pregunta. Puedes dejarlo todo como está. Resulta útil cuando un benchmark tiene preguntas de distintos tipos.

| Campo | Para qué sirve | Al principio |
| --- | --- | --- |
| **Tema** | La materia, como `history`. Los resultados muestran la puntuación y los cambios de cada tema. | `general` |
| **Habilidad** | Lo que la pregunta pide que haga el modelo, como `dates`. [Puntuación por habilidad](#scores-by-skill) muestra una línea para cada tema junto con su habilidad. | `general` |
| **ID** | Un nombre para esta pregunta concreta en el archivo de benchmark y en la vista previa. No puede haber dos preguntas con el mismo. | `question-1`, `question-2`, etc. |
| **Nivel** | Lo difícil que te parece: 1 si es fácil, 2 si es media, 3 si es difícil. | 2 |

Pon el mismo tema a las preguntas que van juntas, escrito siempre igual. Dos o tres temas con varias preguntas cada uno dicen más que diez temas con una.

Nadie comprueba el nivel. Una pregunta de nivel 3 vale lo mismo que una de nivel 1. En un benchmark con [variantes de cada pregunta](#several-versions-of-a-question), las preguntas que cambian y tienen el mismo tema, habilidad y nivel se comparan como un solo grupo.

Rara vez necesitas cambiar un ID. Una pregunta conserva su ID cuando editas el benchmark. Si quitas una pregunta, una versión posterior puede dar su ID a otra. La lista de respuestas muestra la primera línea de una pregunta y no su ID.

El tema, la habilidad y el ID pueden tener hasta 64 letras de la A a la Z, cifras, guiones, guiones bajos y puntos. Puedes escribir cualquier cosa. Cuando una etiqueta tiene que escribirse de otra manera, debajo del campo se ve cómo, por ejemplo **Guardado como Historia-de-Espana.**

En la terminal, la hoja tiene los campos `topic`, `skill`, `level` e `id`.

### Preguntas de una hoja de cálculo

Aquí añades muchas preguntas a la vez desde dos columnas de una hoja de cálculo, o desde un archivo CSV. Antes de que se añada nada a tu benchmark ves cómo se ha entendido.

1. En tu hoja de cálculo, selecciona dos columnas: la pregunta y su respuesta correcta. Una tercera columna puede decir por qué la respuesta es correcta.
2. Cópialas y pégalas en el cuadro de esta página.
3. Mira la lista que hay debajo de **3 preguntas encontradas**, o del número que sea. Muestra las cinco primeras.
4. Elige **Añadir 3 preguntas**. El botón muestra cuántas se van a añadir.

La página se abre con **Pegar preguntas de una hoja de cálculo** cuando empiezas un benchmark, o con **Pegar de una hoja de cálculo** debajo de tus preguntas. Ese botón no aparece en un benchmark con [variantes de cada pregunta](#several-versions-of-a-question), y un archivo CSV que abras entonces se rechaza, porque tiene una sola variante de cada pregunta.

**Elegir archivo CSV…** lee un archivo en lugar de pegar. CSV es un formato de texto sencillo en el que pueden guardar todos los programas de hojas de cálculo. Valen los archivos que terminan en `.csv`, `.tsv` o `.txt`, de hasta 1 MiB. Si tu programa ofrece CSV en UTF-8, elige ese, para que todos los acentos lleguen como los has escrito. Un archivo de Excel, Numbers u OpenDocument no se puede leer directamente. Guárdalo antes como CSV. El texto del archivo aparece en el cuadro, donde puedes corregirlo. Si has escrito o pegado allí otra cosa, añádela o bórrala antes. Hasta entonces no se abre ningún archivo, porque sustituiría tu texto.

Cómo se leen las líneas:

- Una línea de la hoja de cálculo es una pregunta. Las líneas vacías se omiten.
- Las columnas se separan con tabuladores, comas o puntos y coma, con un espacio detrás o sin él. Si hay un tabulador, cuentan los tabuladores, a no ser que una coma o un punto y coma encaje claramente mejor, por ejemplo porque divide los encabezados, o en un archivo `.csv` porque divide todas las líneas y el tabulador no. Sin tabuladores, Modelshot toma el signo que divide la mayor parte de las líneas en dos o tres columnas.
- Una casilla que contiene el signo de separación o un salto de línea tiene que estar entre comillas dobles. Los programas de hojas de cálculo lo hacen por ti.
- La primera línea se omite si sus dos primeras casillas son encabezados, como `Question` y `Answer`, `Prompt` y `Expected`, o `Pregunta` y `Respuesta`. Si los encabezados ponen primero la respuesta, como `Answer` y `Question`, las dos columnas se intercambian. Cualquier otro encabezado se toma por una pregunta, así que quítalo.
- Una primera columna que solo numera las preguntas queda fuera. Su encabezado es `No`, `Nr`, `#`, `ID` o una palabra parecida, o bien todas las casillas que hay debajo de otro encabezado están vacías o son un número como `1` o `q-1`. Si no hay encabezados, tiene que contar las líneas, como 1, 2 y 3. Lees entonces **La primera columna, «No», queda fuera. Si las preguntas la necesitan, escribe su contenido en ellas.**
- Si delante de la pregunta hay una columna con otro encabezado, como `Topic`, y contiene textos, no se toma ninguna línea, porque Modelshot no puede saber si forman parte de la pregunta. Lo mismo ocurre con encabezados como `Input`, `Question` y `Answer`.

Las preguntas nuevas se califican como la última pregunta de tu borrador, y como **Respuesta corta** si no hay ninguna. Con **Campos JSON**, la segunda columna tiene que contener objetos JSON. Con **La evalúo yo**, la segunda columna es lo que debe hacer una buena respuesta.

Para las respuestas cortas, **Pedir al modelo que termine con «The answer is: …»** añade una línea a cada pregunta, para que Modelshot encuentre el resultado en una respuesta larga. Al principio está activado. Desactívalo si tus preguntas ya lo piden. Consulta [Cómo calificar la respuesta](#how-to-check-the-reply).

| Mensaje | Qué significa |
| --- | --- |
| **Cada línea necesita una pregunta y su respuesta. Copia las dos columnas a la vez.** | No se ha encontrado ninguna pregunta. A menudo se ha copiado una sola columna. |
| **1 línea sin pregunta o sin respuesta queda fuera: «¿Capital?».** | Una de las dos casillas está vacía. El mensaje cita la primera línea de ese tipo. |
| **Se ha dejado fuera 1 línea con más de tres columnas. Copia solo la pregunta, la respuesta y el motivo.** | Modelshot no adivina qué columna contiene la respuesta. |
| **Un benchmark admite hasta 50 preguntas. Se añaden las primeras 50.** | Las demás quedan fuera. El número es menor si tu borrador ya tiene preguntas. |

Al añadirlas todavía no se guarda nada. Las preguntas están cerradas en tu lista, donde puedes abrir y cambiar cada una. Si el benchmark no tiene nombre, recibe el nombre del archivo. Una pregunta que aparece dos veces se añade dos veces, y al [guardar](#save-a-benchmark) se te dice cuáles son iguales. **Atrás** vuelve sin añadir nada y conserva tu texto. El formulario dice entonces **3 preguntas pegadas todavía no se han añadido.** Elige **Mostrar** para volver a ellas o **Descartar** para olvidarlas. El benchmark no se guarda antes de que lo decidas. Si has empezado por esta página, **Atrás** te pregunta antes de que se pierda tu texto.

En la terminal, `modelshot benchmark new --from FILE` lee un archivo CSV, y `modelshot benchmark new --from - --name NAME` las líneas que pegas. Los dos guardan las preguntas en tu biblioteca. Con `--out SHEET` escriben una hoja que todavía puedes cambiar.

### Variantes de una pregunta

Con esta opción escribes cada pregunta en tres variantes o más, con otros datos. Cada instantánea repite una variante y hace además otra que cambia, así que un modelo no puede sabérsela de memoria.

La casilla **Escribir variantes de cada pregunta** está en **Más opciones**. Al principio está desactivada, y vale para el benchmark entero.

| Qué cambia | Desactivada | Activada |
| --- | --- | --- |
| Lo que escribes para cada pregunta | 1 variante | De 3 a 128 variantes |
| Lo que hace una instantánea con cada pregunta | 1 variante | 2 variantes |
| Lo que es igual en cada comprobación | Todas las preguntas | Una variante de cada pregunta |
| Lo que es distinto en cada comprobación | Nada | Otra variante de cada pregunta |

Déjala desactivada en tu primer benchmark. Hay menos que escribir, una ejecución es más corta y siempre comparas respuestas a las mismas preguntas.

Actívala si mides muchas veces el mismo modelo y quieres saber si una buena puntuación se mantiene también con preguntas que no acaba de ver. Los resultados muestran entonces dos puntuaciones. La [Puntuación de las repetidas](#replay-score) es la de la variante que se repite, y la [Puntuación de las nuevas](#fresh-score) la de la que cambia. A cambio hay que escribir más y se envía el doble de solicitudes: 10 preguntas pasan a ser 20 en cada instantánea.

Cuando la activas, tu texto pasa a ser **Variante 1**, y cada pregunta recibe otras dos variantes vacías. **Añadir variante** añade una. **Quitar variante** quita una al momento, sin manera de recuperarla, y no aparece mientras una pregunta tenga solo 3. Cada variante tiene su propia pregunta, su respuesta y su nota. La forma de calificar la respuesta, los criterios para un juez, el tema, la habilidad, el nivel y el ID son comunes. Con **Campos JSON**, todas las variantes necesitan los mismos nombres de campo.

Cambia los datos y mantén lo que se pide. Por ejemplo, con la pregunta sobre el paquete que llega 3 días laborables después:

| Variante | El paquete sale el | Respuesta correcta |
| --- | --- | --- |
| **Variante 1** | viernes | `Wednesday` |
| **Variante 2** | lunes | `Thursday` |
| **Variante 3** | jueves | `Tuesday` |

Haz que las variantes sean igual de difíciles. Si una es más difícil, la puntuación se mueve aunque el modelo no haya cambiado, y Modelshot no puede darse cuenta.

La [semilla](#seed) de la primera instantánea decide qué variante se repite. No siempre es **Variante 1**. Al [volver a comprobar](#recheck) se hace otra vez esa, y se escoge una variante cambiante que no estaba en la instantánea anterior. Con 3 variantes, la cambiante va alternando entre las otras dos. Escribe más para una serie larga.

Si vuelves a desactivar la casilla, solo se guarda **Variante 1** de cada pregunta. Las demás variantes se quedan en el borrador hasta que guardas o sales, por si cambias de idea.

En la terminal, `modelshot benchmark new --rotating --out quiz.json` escribe una hoja con variantes.

### Versión y créditos

Un número de versión que distingue dos estados de tu benchmark, y cuatro notas breves sobre quién ha escrito sus preguntas y de dónde vienen. Para una primera prueba no necesitas nada de esto.

Abre **Más opciones** debajo de las preguntas para verlos.

**Versión** importa después de un cambio. Una puntuación solo significa algo junto con las preguntas que hay detrás, así que cada cambio que guardas recibe una versión propia. Un benchmark nuevo empieza con `1`. Cuando [editas](#preview-a-benchmark) uno, Modelshot pone la siguiente que está libre en tu biblioteca: `2` después de `1`, `1.10` después de `1.9`, y `beta-2` después de `beta`. Puedes escribir otra. Puede tener hasta 64 letras de la A a la Z, cifras, guiones, guiones bajos y puntos. Si hay que escribirla de otra manera, la línea de debajo dice **Se guarda como** y muestra cómo.

Las cuatro notas se quedan con el benchmark, también cuando lo compartes:

| Campo | Qué escribir | Al principio |
| --- | --- | --- |
| **Autoría** | Quién ha escrito las preguntas. Nombra también a quien las escribió primero si has copiado algo. | `Local author` |
| **De dónde vienen las preguntas** | Un libro, un examen o una dirección web, o que las has escrito tú | `Original` |
| **Condiciones de reutilización** | Qué pueden hacer con ellas los demás, como `Private` o el nombre de una licencia, por ejemplo `CC BY 4.0` | `Private` |
| **Cómo se han seleccionado** | Por qué estas preguntas y no otras, como `The ten we get most often` | `Manual` |

No cambian nada en la forma de poner a prueba un modelo. Rellénalas antes de compartir el benchmark, y mejor antes de la primera instantánea. También te ayudan a ti cuando abres el archivo un año después.

**Condiciones de reutilización** es una nota y no un candado. No le impide nada a quien tiene el archivo. Modelshot no puede saber si tienes derecho a compartir un texto, así que compruébalo tú.

Cuando editas un benchmark, las tres primeras notas se mantienen. **Cómo se han seleccionado** cambia a `Manual selection or edit from SHA-256` y un código largo. El código es la suma de verificación de la versión de la que has partido, así que quien lo lea puede ver de dónde viene la tuya. Puedes añadir algo o escribir otra cosa.

Ninguna de las cuatro puede estar vacía, y cada una puede tener hasta 4096 bytes, más o menos el mismo número de letras. No admiten saltos de línea. Un salto que pegas se convierte en un espacio. La [vista previa](#preview-a-benchmark) muestra la autoría y las condiciones debajo del nombre, y las otras dos en **Fuente y verificación**.

En esta parte está también la casilla para las [variantes de una pregunta](#several-versions-of-a-question). Eso es otra cosa: sirve para escribir una pregunta de distintas maneras dentro del mismo benchmark.

En la terminal, la hoja tiene los campos `version`, `author`, `source`, `license` y `selection`.

### Guardar un benchmark

Al guardar, se comprueba lo que has escrito y el benchmark se queda en tu biblioteca, en este ordenador. No se envía nada. Si falta algo, Modelshot dice qué es y te lleva allí.

El botón de la parte de arriba de la página es **Guardar benchmark** cuando es nuevo y **Guardar como versión nueva** cuando editas uno. Si está todo, se abre la [vista previa](#preview-a-benchmark) del benchmark terminado con el mensaje **Guardado en tu biblioteca.** Desde allí puedes usarlo en una nueva instantánea.

Si falta algo, una línea en la parte de arriba dice cuánto y nombra lo primero. Por ejemplo: **Faltan 3 cosas para poder guardarlo. Nombre: Ponle un nombre al benchmark.** Cada campo que te necesita tiene un borde rojo con un mensaje debajo, y su pregunta tiene un signo de advertencia en la lista. En el primero de ellos ya puedes escribir. Cuando está bien, su mensaje desaparece, e **Ir allí** lleva al siguiente. Después elige otra vez el botón.

| Mensaje | Qué hacer |
| --- | --- |
| **Ponle un nombre al benchmark.** | Escribe un nombre. |
| **Usa al menos una letra de la A a la Z o una cifra.** | Un nombre, tema, habilidad o ID solo tiene signos o letras que el archivo no admite. Añade una letra normal o una cifra. |
| **Escribe la pregunta.** | Una pregunta está vacía. Rellénala o quítala. |
| **Esto pregunta lo mismo que la pregunta 1.** | Hay dos preguntas iguales. Cambia o quita una. |
| **Esto repite otra variante de la misma pregunta.** | Cambia los datos en una de las variantes. |
| **Añade la respuesta correcta.** | Solo puede faltar en una pregunta que evalúas tú. |
| **Esto no se puede calificar como respuesta corta. Escríbelo en una línea.** | La respuesta tiene un salto de línea, o solo signos que la calificación quita o que encuentra en una respuesta vacía. Acórtala, o usa otra [forma de calificar la respuesta](#how-to-check-the-reply). |
| **2 preguntas pegadas todavía no se han añadido.** | Has salido de la página [Preguntas de una hoja de cálculo](#questions-from-a-spreadsheet) sin añadirlas. **Mostrar** vuelve a ellas. **Descartar** las olvida. |
| **Escribe la respuesta en JSON, como {"ciudad": "París"}.** | Comprueba las llaves, las comillas y las comas. |
| **Usa de 1 a 12 campos.** | Quita algunos, o pídelos en una segunda pregunta. |
| **Cambia el nombre del campo** y algo más | El nombre de un campo tiene un espacio, un acento u otro signo, o es demasiado largo. |
| **El número de** un campo **es demasiado largo para compararlo con exactitud. Ponlo entre comillas.** | Escríbelo como texto, y pide también texto al modelo. |
| **Usa los mismos nombres de campo en todas las variantes.** | Compáralos con **Variante 1**. |
| **Escribe de 3 a 128 variantes de esta pregunta.** | La pregunta tiene muy pocas [variantes](#several-versions-of-a-question) o demasiadas. Elige **Añadir variante**, o quita algunas. |
| **Indica qué debe hacer una buena respuesta.** | Un criterio está vacío. Rellénalo, o quítalo con su cruz. |
| **La pregunta 1 tiene el mismo ID.** | Cambia uno de los dos en [Tema, nivel e ID](#topic-level-and-id). |
| **Selecciona al menos una pregunta.** | Todas las casillas están sin marcar. Marca alguna. |
| **Un benchmark admite hasta 50 preguntas. Quita algunas.** | Escribe las demás como un segundo benchmark. |
| **Ponle una versión, como 1.** | La versión está vacía, o no tiene ninguna letra normal ni ninguna cifra. |
| **Tu biblioteca ya tiene esta versión. Escribe otra.** | Existe un benchmark con este nombre y esta versión. Cambia una de las dos cosas. |
| **Rellena los cuatro créditos, cada uno en una línea.** | Una de las [cuatro notas](#version-and-credits) está vacía o supera los 4096 bytes. |
| **Acorta** y un tamaño | Un texto es demasiado largo. Los tamaños son 96 KiB para una pregunta, 8 KiB para una respuesta, 4 KiB para una nota y 1 KiB para un criterio. |

Encima de la página pueden aparecer en rojo otros dos mensajes. **el archivo de benchmark supera los 4 MiB** significa que el benchmark entero tiene demasiado texto, unos cuatro millones de letras, así que divídelo en dos. **datos que contienen una credencial de proveedor** significa que una de tus claves de API está en alguna parte del texto. Quítala.

Al guardar se escribe un archivo en la carpeta `benchmarks`, dentro de tu [carpeta de datos](#data-folder). Contiene las preguntas, las respuestas, las notas, los criterios de evaluación, las etiquetas y los créditos como texto legible. Lo que has escrito en [Probar una respuesta](#try-an-answer) no está en él, y tampoco las preguntas sin marcar. El punto final de una respuesta corta se quita, porque la calificación no lo tiene en cuenta.

Una versión guardada no cambia nunca. **Guardar como versión nueva** escribe un segundo archivo junto al primero, aunque no hayas cambiado nada. Si el formulario de una nueva instantánea estaba usando la versión anterior, pasa a la nueva, y el mensaje es **Guardado en tu biblioteca. «Nueva instantánea» usa ahora esta versión.** Tus instantáneas conservan las preguntas con las que se hicieron.

Las instantáneas hechas con dos versiones no se pueden comparar, por pequeño que sea el cambio, aunque sea solo un crédito. Así que corrige tus preguntas antes de empezar una serie larga. Consulta [Dos instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

Modelshot comprueba la forma de lo que has escrito. No puede saber si una respuesta es incorrecta o una pregunta poco clara. Lee cada pregunta en la vista previa como si fueras el modelo. ¿Puedes responder solo con el texto, y tu respuesta es la que hay debajo?

En la terminal, `modelshot benchmark check FILE` nombra todo lo que falta, y `modelshot benchmark save FILE` lo guarda.

## Ajustes y herramientas

### Página de ajustes

En esta página eliges qué aspecto tiene Modelshot y cómo se abre. Solo cambia la propia aplicación, nunca tus instantáneas ni la forma de preguntar a un modelo.

Para abrirla, elige **Ajustes** cerca del final de la barra lateral, o pulsa Ctrl y `,`. En un Mac, pulsa Comando en lugar de Ctrl.

Cada cambio tiene efecto al momento y se guarda para la próxima vez que abras la aplicación. No hay ningún botón para guardar, y la nota que hay junto al título lo dice: **Se guardan al cambiarlos**.

| Ajuste | Qué cambia |
| --- | --- |
| **Idioma** | El idioma de los menús, las explicaciones y los resultados. Consulta [Idioma](#language). |
| **Tamaño del texto** | Lo grandes que son el texto y los controles. Consulta [Tamaño del texto](#text-size). |
| **Tema** | Colores claros u oscuros. Consulta [Tema](#theme). |
| **Barra lateral** | Nombres o solo iconos en el borde izquierdo. Consulta [Barra lateral](#sidebar). |
| **Reducir movimiento** | Si los controles se desvanecen y se deslizan. Consulta [Reducir movimiento](#reduce-motion). |
| **Página inicial** | La página que ves al abrir la aplicación. Consulta [Página inicial](#first-page). |
| **Recordar la ventana** | Si la ventana se abre con el último tamaño. Consulta [Recordar la ventana](#remember-the-window). |
| **Visita guiada** | **Hacer la visita guiada** muestra la aplicación con un ejemplo simulado. Consulta [La visita guiada](#the-tour). |
| **Primeros pasos** | Muestra u oculta en la página de instantáneas una lista breve para principiantes. Consulta [Primeros pasos](#first-steps). |
| **Carpeta de datos** | Muestra dónde están tus archivos. **Copiar ruta** copia ese lugar, para que puedas pegarlo en un gestor de archivos o en una terminal. Consulta [Carpeta de datos](#data-folder). |

**Restablecer ajustes**, arriba a la derecha, devuelve a su estado inicial el aspecto de la aplicación y la manera en que se abre. Consulta [Restablecer ajustes](#restore-defaults).

El proveedor, el modelo y las opciones de una ejecución no están en esta página. Los eliges en el formulario de una [nueva instantánea](#new-snapshot), y **Guardar como predeterminado** conserva allí algunos de ellos. Consulta [Guardar como predeterminado](#save-defaults). Los comandos de una terminal no usan los ajustes de esta página.

Mientras haya en curso una ejecución que hayas iniciado, **Ajustes** y **Herramientas** esperan a que termine. Aun así puedes cambiar el tamaño del texto con las teclas. Una ejecución programada no bloquea la página.

Si un recuadro rojo dice **Estos ajustes duran hasta que cierres Modelshot. No se han podido guardar**, el resto de la línea da el motivo, como un disco lleno o un permiso que falta. Corrígelo y cambia otra vez cualquier ajuste.

En la terminal, `modelshot config` muestra y cambia los valores predeterminados de una ejecución. Los demás ajustes solo cambian el aspecto de la ventana.

### Idioma

El idioma en que habla la aplicación: inglés, español, francés, alemán, portugués o italiano. Modelshot se abre en inglés en todos los ordenadores, sea cual sea el idioma de tu sistema.

Para elegir otro, abre **Ajustes** y selecciónalo en la lista que hay junto a **Idioma**, en **Apariencia**. Mientras no tengas ninguna instantánea, los seis idiomas están también al final de la página **Instantáneas**. Cada uno tiene el nombre que le dan sus hablantes, así que encuentras el tuyo aunque no puedas leer el resto de la página. El cambio tiene efecto al momento.

Cambia los menús, los botones, las explicaciones, los mensajes y la forma de escribir las fechas y los números. En un campo para un número, como **Temperatura**, puedes escribir una coma o un punto delante de los decimales. Esto se queda como está:

- Lo que recibe un modelo. Una pregunta con otras palabras es otra pregunta, y ya no podrías comparar sus respuestas con las anteriores.
- Las preguntas, las respuestas, las evaluaciones y los nombres, que siguen en el idioma en que los escribió alguien.
- Las instantáneas y los archivos exportados, que contienen sus notas en inglés. Así un archivo significa lo mismo en todos los ordenadores.

Para preguntar a un modelo en tu propio idioma, [escribe un benchmark](#new-benchmark) en él.

En la terminal, todo está en inglés, para que un script lea las mismas palabras en todos los ordenadores. No hay ningún comando para cambiarlo.

### Tamaño del texto

Lo grandes que son el texto y los controles en la pantalla, del 80 % al 200 %. El tamaño automático elige uno adecuado para la altura de tu pantalla.

Agranda las letras si tienes que inclinarte hacia delante para leerlas. Todo lo demás crece con ellas.

Se elige en **Apariencia**, dentro de **Ajustes**:

- **Automático** está activado de forma predeterminada. Si desmarcas la casilla, el tamaño se queda en el número que se muestra.
- Los botones menos y más cambian el tamaño al siguiente paso del 10 %. También desactivan **Automático**.

Puedes cambiar el tamaño en todas las páginas, también durante una ejecución:

| Para hacer esto | Usa |
| --- | --- |
| Cambiar el tamaño paso a paso | Mantén pulsada la tecla Ctrl y gira la rueda del ratón, o pellizca en un panel táctil |
| Agrandar el texto | Ctrl y `+` |
| Reducir el texto | Ctrl y `-` |
| Volver a **Automático** | Ctrl y `0` |

En un Mac, pulsa Comando en lugar de Ctrl. Después de cada uno de estos cambios, el nuevo tamaño aparece un momento en la parte de arriba de la ventana.

Con **Automático**, el tamaño depende de la altura de la pantalla en las unidades que usa tu sistema. En una pantalla que tu sistema amplía, este número es menor que el número de píxeles.

| Altura de la pantalla | Tamaño |
| --- | --- |
| Menos de 800 | 110 % |
| De 800 a 1299 | 120 % |
| De 1300 a 1899 | 140 % |
| 1900 o más | 160 % |

Cuenta la pantalla en la que se ha abierto la ventana. Si pasas la ventana a otra pantalla y el texto no resulta adecuado allí, elige tú un tamaño. Si el sistema no da información sobre la pantalla, **Automático** significa 120 %.

Un texto grande necesita más espacio. En una ventana pequeña, la barra lateral pasa a mostrar iconos y, si aun así falta espacio, unas barras de desplazamiento te permiten llegar al resto de la página. Si prefieres un texto grande y los nombres en la barra lateral, ensancha la ventana.

En la terminal, las letras son las de tu terminal, así que no hay ningún comando para esto.

### Tema

Aquí eliges si Modelshot usa colores claros, colores oscuros o los que indique el ajuste de tu ordenador. Tus archivos y resultados no cambian.

| Opción | Qué ves |
| --- | --- |
| **Sistema** | El ajuste claro u oscuro de Windows o macOS, también cuando cambia. Es el valor predeterminado. |
| **Claro** | Texto oscuro sobre una página clara. |
| **Oscuro** | Texto claro sobre una página oscura. |

En Linux, la aplicación no recibe el ajuste del sistema, así que **Sistema** significa allí siempre colores claros. Si quieres los oscuros, elige tú **Oscuro**.

El cambio se ve al momento y se mantiene la próxima vez que abras la aplicación. Se puede hacer en tres sitios:

- **Ajustes**, en **Apariencia**.
- **Herramientas**, también en **Apariencia**.
- La [búsqueda](#find-anything), donde los tres se llaman **Tema del sistema**, **Tema claro** y **Tema oscuro**.

En la terminal, los colores son los de tu terminal, así que no hay ningún comando para esto.

### Barra lateral

La barra lateral es la columna del borde izquierdo que lleva a todas las páginas. Puede mostrar los iconos con sus nombres, o solo los iconos para dejar más espacio a la página.

| Opción | Qué ves |
| --- | --- |
| **Automático** | Nombres e iconos mientras la ventana tenga espacio para los dos, y solo iconos en una ventana estrecha. Es el valor predeterminado. |
| **Solo iconos** | Siempre solo los iconos. |

Con **Automático**, un [tamaño del texto](#text-size) mayor y este manual junto a la página también ocupan espacio. Por eso los nombres pueden desaparecer aunque no hayas cambiado la ventana. Ensancha la ventana, elige un texto más pequeño o cierra el manual para verlos otra vez.

Mientras solo ves iconos:

- Deja el puntero sobre un icono para leer su nombre.
- La lista **Recientes** con tus últimas instantáneas se reduce a la instantánea que está abierta. La [página de instantáneas](#snapshots-page) sigue teniéndolas todas.
- Una [programación](#active-schedule) activa se ve como un punto en su icono.

Elige **Solo iconos** si quieres una página ancha para respuestas largas y ya conoces los iconos.

En la terminal no hay barra lateral ni ningún comando para ella.

### Reducir movimiento

Con esta opción se detienen los pequeños movimientos de la aplicación, como los interruptores que se deslizan y los paneles que aparecen poco a poco. De forma predeterminada está desactivada.

Actívala si el movimiento en la pantalla te cansa o te molesta. Los controles cambian entonces de golpe, y los cuadrados que muestran el progreso de una ejecución dejan de parpadear.

No cambia nada más. Modelshot no lee el ajuste parecido de tu sistema operativo, así que activa tú este aunque uses aquel.

En la terminal no se mueve nada, así que no hay ningún comando para esto.

### Página inicial

La página que muestra Modelshot al abrirse. Elige aquella por la que sueles empezar.

| Opción | Te conviene si sobre todo quieres |
| --- | --- |
| **Instantáneas** | Leer y comparar resultados anteriores. Es el valor predeterminado. |
| **Nueva instantánea** | Preguntar enseguida a un modelo. Solo abre el formulario. No se envía nada antes de que inicies tú una ejecución. |
| **Benchmarks** | Escribir o editar tus propias preguntas. |

Lo que elijas vale desde la próxima vez que abras la aplicación. La página en la que estás sigue abierta.

Si abres Modelshot al abrir un archivo, se muestra ese archivo en lugar de la página inicial.

En la terminal, cada comando va directamente a su resultado, así que no hay página inicial.

### Recordar la ventana

Con esta opción, Modelshot se abre con el tamaño que tenía la ventana cuando lo cerraste. De forma predeterminada está activada.

Modelshot conserva el ancho, la altura y si la ventana ocupaba toda la pantalla. No conserva la posición, porque tu sistema decide dónde aparece una ventana. Si el último tamaño no cabe en la pantalla, la ventana se abre más pequeña.

Si la desactivas, se elimina el tamaño guardado. A partir de entonces, la aplicación se abre siempre con el tamaño inicial habitual, que es amplio y cabe en tu pantalla.

Desactívala, por ejemplo, si compartes un ordenador o si cambias a menudo entre una pantalla grande y una pequeña.

En la terminal, es tu terminal la que conserva su propia ventana, así que no hay ningún comando para esto.

### Restablecer ajustes

Un clic devuelve a su estado inicial el aspecto de la aplicación y la manera en que se abre. Tus instantáneas, benchmarks y claves se quedan como están.

El botón está arriba a la derecha en **Ajustes**. Actúa al momento, sin preguntar. El mensaje **La interfaz vuelve a tener sus valores predeterminados.** lo confirma. No hay ningún botón para deshacerlo, pero puedes elegir otra vez cada ajuste.

| Vuelve a su estado inicial | Valor |
| --- | --- |
| [Idioma](#language) | Inglés |
| [Tamaño del texto](#text-size) | **Automático** |
| [Tema](#theme) | **Sistema** |
| [Barra lateral](#sidebar) | **Automático** |
| [Reducir movimiento](#reduce-motion) | Desactivado |
| [Página inicial](#first-page) | **Instantáneas** |
| [Recordar la ventana](#remember-the-window) | Activado |
| [Primeros pasos](#first-steps) | Visibles hasta que se han hecho todos los pasos |
| Ancho de la lista de respuestas | El ancho inicial |

El botón no toca tus instantáneas y benchmarks, la [referencia](#baseline) fijada, tus [modelos guardados](#saved-models), tus [perfiles de ajustes](#settings-profiles), una clave recordada ni lo que ha conservado [Guardar como predeterminado](#save-defaults).

Para que el formulario de una nueva instantánea vuelva a sus primeros valores, cámbialos allí y elige otra vez **Guardar como predeterminado**.

En la terminal, `modelshot config --reset` restablece los valores predeterminados de una ejecución. Para el aspecto de la ventana no hay ningún comando.

### Menú Herramientas

Un menú con acciones que no son de ninguna página en particular. Desde él abres un archivo, inicias la visita guiada, creas un ejemplo, vuelves a leer la lista de instantáneas y cambias los colores.

Elige **Herramientas** al final de la barra lateral.

| Entrada | Qué hace |
| --- | --- |
| **Abrir instantánea…** | Abre una instantánea de cualquier carpeta. Ctrl y O hace lo mismo. Aquí también puedes elegir un archivo de benchmark. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Hacer la visita guiada** | Muestra las partes principales de la aplicación en un minuto más o menos, con un ejemplo simulado. Consulta [La visita guiada](#the-tour). |
| **Ejecutar ejemplo sin conexión** | Crea dos instantáneas simuladas y las abre como una comparación. |
| **Reconstruir índice** | Lee otra vez todas las instantáneas guardadas y hace una lista nueva. Consulta [Reconstruir índice](#rebuild-index). |
| **Sistema**, **Claro**, **Oscuro** | Eligen los colores. Consulta [Tema](#theme). |
| **Atajos de teclado** | Muestra la lista de teclas. Consulta [Atajos de teclado](#keyboard-shortcuts). |
| **Acerca de Modelshot** | Muestra la versión. **Licencia de la tipografía** abre la licencia de las letras que ves en la pantalla. |

**Ejecutar ejemplo sin conexión** no necesita cuenta, clave ni red, y no cuesta nada. Sus dos instantáneas tienen 12 preguntas cada una. La primera solo tiene respuestas correctas y la segunda tiene algunas incorrectas, así que puedes ver qué aspecto tiene una bajada. Las preguntas son siempre las mismas.

Cada ejemplo se guarda en una carpeta propia dentro de `examples`, en tu [carpeta de datos](#data-folder). No se añade a tus instantáneas guardadas. Para ver más tarde uno de sus archivos, elige **Abrir instantánea…**. Puedes eliminar estas carpetas en cualquier momento.

El ejemplo trae su propia [referencia](#baseline). Desaparece cuando vas a otra página de la barra lateral o abres otra instantánea. Si habías fijado una tuya, vuelve entonces.

Mientras hay en curso una ejecución que has iniciado, el menú espera a que termine. Una ejecución programada no lo bloquea.

En la terminal, cada entrada es un comando propio, como `modelshot manual`, `modelshot paths` o `modelshot --version`.

### Atajos de teclado

Teclas que abren páginas, recorren los resultados y cambian el tamaño del texto sin usar el puntero. Ningún atajo inicia una ejecución ni da permiso para enviar nada.

Para ver la lista en la aplicación, elige **Herramientas** y **Atajos de teclado**, o pulsa Ctrl y `/`. En un Mac, pulsa Comando en lugar de Ctrl.

| En cualquier página | Teclas |
| --- | --- |
| Nueva instantánea | Ctrl y N |
| Buscar en todo | Ctrl y F, o Ctrl y K |
| Instantáneas | Ctrl y 1 |
| Benchmarks | Ctrl y 2 |
| Programación | Ctrl y 3 |
| Marketplace | Ctrl y 4 |
| Abrir un archivo de instantánea | Ctrl y O |

| Al leer resultados | Teclas |
| --- | --- |
| Resumen, Respuestas o la última pestaña | 1, 2 o 3 |
| Respuesta siguiente | Flecha abajo o J |
| Respuesta anterior | Flecha arriba o K |
| Moverse por el mapa de respuestas | Las cuatro teclas de flecha |
| Abrir la respuesta marcada del mapa | Intro |

| Interfaz | Teclas |
| --- | --- |
| Control siguiente | Tab |
| Control anterior | Mayús y Tab |
| Usar el control marcado | Espacio |
| Avanzar o retroceder una página | Re Pág, Av Pág, Inicio o Fin |
| Texto más grande, más pequeño o automático | Ctrl y `+`, `-` o `0` |
| Texto más grande o más pequeño | Ctrl y la rueda del ratón |
| Ajustes | Ctrl y `,` |
| Cerrar un panel | Esc |
| Mostrar la lista de atajos | Ctrl y `/` |

| Ayuda | Teclas |
| --- | --- |
| Ayuda del control en uso o de la página | F1 |
| Ayuda de cualquier elemento de la pantalla | Ctrl y un clic en él |

Un borde marca el control en el que está el teclado. Si mantienes pulsada un momento la tecla Ctrl, aparece un borde alrededor de todo lo que tiene una explicación. Consulta [Ayuda junto a cada opción](#help-beside-every-option).

Qué más conviene saber:

- Las teclas 1, 2, 3, J y K no hacen nada mientras escribes en un campo. La flecha arriba y la flecha abajo siguen moviendo la lista de respuestas mientras buscas en ella.
- La línea que separa la lista de respuestas de la respuesta también es un control. Llega a ella con Tab y pulsa la flecha izquierda o la derecha para cambiar el ancho de la lista. También puedes arrastrarla. Un doble clic la devuelve a su ancho inicial.
- Las teclas de la primera tabla, y las de **Ajustes** y de la lista de atajos, esperan mientras hay en curso una ejecución que has iniciado. También esperan mientras están abiertos el formulario **Evaluar respuesta**, un cuadro de diálogo de archivos, la búsqueda u otro panel, y mientras este manual tapa la página.
- Durante [la visita guiada](#the-tour), la flecha izquierda y la derecha cambian de paso, y Esc la termina.

En la terminal, las únicas teclas son Ctrl y C, que terminan una ejecución de forma ordenada.

### Reconstruir índice

El índice es un archivo pequeño que permite abrir deprisa la lista de instantáneas. Al reconstruirlo se leen otra vez todos los archivos de instantáneas y se hace un índice nuevo. No cambia ninguna instantánea.

Reconstrúyelo cuando la lista no coincida con los archivos del disco:

- Has copiado, cambiado de nombre, sustituido o eliminado archivos en la carpeta `snapshots` mientras la aplicación estaba abierta.
- Un comando de una terminal ha guardado una instantánea mientras la aplicación estaba abierta.
- La página de instantáneas muestra **El índice no está disponible. Se leen directamente los archivos locales.** El índice está dañado o no se puede abrir. La lista sigue funcionando, pero puede tardar más en cargarse.

Elige **Herramientas** y después **Reconstruir índice**. Si hay muchos archivos o son grandes, puede tardar un rato. Al final aparece uno de estos dos mensajes:

- **Se han vuelto a leer los archivos de instantáneas y se ha reconstruido el historial.** La lista está al día.
- **Se han vuelto a leer los archivos de instantáneas. No se ha podido escribir el índice, así que se leen cada vez.** La lista es correcta, pero no se puede escribir en la [carpeta de datos](#data-folder). Comprueba los permisos de esa carpeta y el espacio libre del disco.

Modelshot también lee la carpeta cada vez que se abre y después de cada ejecución, así que rara vez necesitas esto. La lista solo incluye los archivos que están directamente en `snapshots` y cuyo nombre termina en `.modelshot`.

De paso se verifican todos los archivos. Uno que no supera la verificación aparece como **Instantánea no válida** y se queda donde está. La misma instantánea con dos nombres cuenta una sola vez. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

El índice es el archivo `history.sqlite3` de la carpeta de datos. Contiene nombres de archivos, horas, proveedores, nombres de modelos, nombres de benchmarks y puntuaciones, pero ninguna pregunta ni respuesta. Uno dañado no se elimina. Recibe un nombre nuevo que empieza por `history-damaged`.

Al reconstruir el índice no se puede recuperar una instantánea cuyo archivo ya no existe. Para eso necesitas una [copia de seguridad](#back-up-or-move-your-data).

En la terminal, `modelshot history --rebuild` hace lo mismo y muestra la lista.

## Archivos y privacidad

### Carpeta de datos

Una sola carpeta de este ordenador contiene todo lo que Modelshot guarda para ti: instantáneas, tus propios benchmarks, informes y ajustes. Al quitar la aplicación, esta carpeta se queda en su sitio.

Para ver dónde está, abre **Ajustes** y mira **Carpeta de datos** en **Tus archivos**. Ahí está la ruta, y **Copiar ruta** la copia. Pégala en la barra de direcciones de un gestor de archivos o en una terminal.

| Sistema | Lugar habitual |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

En Linux, la variable `XDG_DATA_HOME` puede cambiarla de lugar. En Windows y macOS se sigue usando la carpeta de una versión preliminar si tienes una.

| En la carpeta | Qué contiene |
| --- | --- |
| `snapshots` | Tus instantáneas, un archivo por cada una. Un archivo que termina en `.pending` es de una ejecución en curso o de una interrumpida. |
| `benchmarks` | Los benchmarks de [tu biblioteca](#your-library), también los que has descargado. |
| `exports` | El lugar propuesto para los informes y otros archivos que guardas. |
| `examples` | Parejas de instantáneas simuladas de la visita guiada y de **Ejecutar ejemplo sin conexión**. Puedes eliminarlas. |
| `recovered` | Archivos de ejecuciones interrumpidas, que se conservan después de **Recuperar sin conexión**. |
| `marketplace` | La última lista del [marketplace](#marketplace-page) y los [datos de tu sesión](#sign-in-to-a-marketplace). Al eliminarla se cierra tu sesión en este ordenador. |
| `preferences.json` | Lo que ha conservado [Guardar como predeterminado](#save-defaults) para el formulario de una nueva instantánea. |
| `saved.json` | Tus [modelos guardados](#saved-models) y [perfiles de ajustes](#settings-profiles). |
| `interface.json` | Lo que has elegido en la [página de ajustes](#settings-page) y el tamaño de la ventana. |
| `kept-keys.json` | Los nombres de los proveedores cuya clave recuerda tu sistema. Nunca contiene una clave. |
| `baseline.id` | Qué instantánea es la [referencia](#baseline) fijada. |
| `history.sqlite3` | El [índice](#rebuild-index), una lista que se puede volver a hacer. |
| `.lock` | Un archivo vacío. Con él, la aplicación y la terminal se turnan cuando las dos cambian algo. |

Las carpetas y los archivos aparecen cuando hacen falta por primera vez, así que en la tuya puede haber menos.

Los nombres que empiezan por `preferences-before-reset`, `saved-before-reset`, `interface-damaged` o `history-damaged` son archivos antiguos que no se han podido leer. Modelshot los conserva en lugar de eliminarlos. Lo mismo vale para un archivo de `benchmarks` que termina en `.damaged`. Puedes eliminarlos cuando no necesites lo que hay dentro.

En Linux y macOS, Modelshot crea sus carpetas y archivos de manera que solo tu cuenta de usuario pueda leerlos. En Windows valen los permisos de la carpeta que la contiene.

Para usar otra carpeta, asigna a la variable `MODELSHOT_HOME` una ruta completa antes de abrir la aplicación o ejecutar un comando. Las dos cosas la usan. Así mantienes separados distintos proyectos:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

En PowerShell, en Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

En la terminal, `modelshot paths` muestra dónde están tus archivos, y `modelshot paths --only data` solo esta carpeta.

### Copia de seguridad y traslado de tus datos

Tus instantáneas solo existen en este ordenador hasta que las copias. Una copia de la carpeta de datos es una copia de seguridad de todas ellas, y con esa misma copia trasladas tu trabajo a otro ordenador.

Para hacer una copia de seguridad:

1. Deja que terminen todas las ejecuciones y después cierra la aplicación.
2. Busca la [carpeta de datos](#data-folder). **Copiar ruta**, en **Ajustes**, te da su lugar.
3. Copia la carpeta entera a un lugar privado, como un disco que solo usas tú.

Los archivos que has guardado en otras carpetas no están incluidos. Cópialos también.

Si no lo quieres todo, elige en esta lista:

| Copia | Para conservar |
| --- | --- |
| `snapshots` y `baseline.id` | Tus resultados y la [referencia](#baseline) fijada |
| `benchmarks` | Tus propias preguntas y las descargadas |
| `exports` | Los informes y otros archivos que has guardado allí |
| `preferences.json` y `saved.json` | Los valores predeterminados, los modelos y los perfiles de ajustes guardados |
| `interface.json` | El tamaño del texto, el tema y lo demás que has elegido en **Ajustes** |

Nunca necesitas `history.sqlite3` ni `marketplace`. Modelshot vuelve a hacer el primero y la lista, y tú puedes iniciar sesión otra vez. No incluyas `marketplace` en una copia que puedan abrir otras personas, porque contiene los [datos de tu sesión](#sign-in-to-a-marketplace) hasta 90 días.

Las claves de API no están en la carpeta. Si has [guardado una clave](#remember-a-key), la tiene el almacén de contraseñas de tu sistema, y una copia de la carpeta no la incluye. Introduce otra vez tus claves en el otro ordenador.

Para pasar a otro ordenador o recuperar una copia de seguridad:

1. Instala allí Modelshot y ábrelo una vez, para que exista la carpeta de datos. Después ciérralo.
2. Copia tus archivos en los mismos lugares dentro de esa carpeta. No sustituyas un archivo que todavía necesites.
3. Abre la aplicación. Las instantáneas aparecen en la lista. Si la aplicación estaba abierta mientras copiabas, elige **Reconstruir índice** en **Herramientas**.

La misma instantánea con dos nombres cuenta una sola vez. Para verificar un archivo, indica su ruta en este comando:

```sh
modelshot verify before.modelshot
```

Una versión anterior de Modelshot puede rechazar archivos de una más reciente, así que instala la misma versión o una más reciente.

Mantén la propia carpeta de datos en un disco de este ordenador. Una ejecución con un modelo real necesita bloquear allí un archivo, y algunos discos de red no lo permiten. Una carpeta que se copia en un servicio en la nube envía allí tus preguntas y respuestas.

> Una copia de seguridad no está cifrada. Quien pueda abrirla puede leer todas las preguntas y respuestas que contiene.

### Información privada

Qué se queda en este ordenador, qué se envía a otros y qué pueden revelar tus archivos. Modelshot funciona sin cuenta y no envía datos de uso.

Solo sale algo de este ordenador en estos casos:

| Cuándo | Qué se envía y a quién |
| --- | --- |
| Una ejecución con un proveedor en la nube | Las preguntas, tu prompt del sistema, los ajustes y tu clave de API, a ese proveedor. A OpenRouter se le pregunta además cuánto ha costado una respuesta. |
| Una ejecución con un servidor de este ordenador | Las preguntas, tu prompt del sistema y los ajustes, a ese servidor. El servidor puede pasárselos a otros, y Modelshot no puede verlo. |
| **Cargar modelos**, o Intro en el campo **Clave de API** | Una solicitud de la lista de modelos, al proveedor o servidor que has elegido. Un proveedor en la nube recibe también tu clave. No se envía ninguna pregunta. |
| Un modelo juez, iniciado en una terminal | La pregunta, la respuesta esperada, los criterios y la respuesta, al juez que indicas |
| **Marketplace** | Una solicitud de la lista, o del archivo y las valoraciones del benchmark que eliges, a `api.modelshot.dev` o a la lista que usas en su lugar. Ve la dirección de tu red. |
| Una cuenta en el marketplace | Tu inicio de sesión, y lo que publicas, valoras, escribes o avisas cuando pulsas el botón que lo envía, al mismo servidor |
| Un enlace como **Obtener clave** | Tu navegador web abre la página. |

Ninguna pregunta va a un proveedor en la nube antes de que lo permitas. Consulta [Adónde van los prompts](#where-prompts-go), [Modelo juez](#ai-judge) y [Página del marketplace](#marketplace-page). Un informe guardado no carga nada de la red cuando lo abres.

Los archivos no están cifrados. Cualquiera que pueda abrirlos puede leerlos, también en una copia de seguridad.

| Archivo | Qué puede revelar |
| --- | --- |
| Instantánea, o un archivo que termina en `.pending` | Preguntas, respuestas esperadas, respuestas, prompt del sistema, ajustes y costes comunicados |
| Benchmark | Preguntas, respuestas esperadas y explicaciones |
| `saved.json` | Los nombres de tus modelos, las direcciones de servidores y los prompts del sistema de tus perfiles |
| `preferences.json` y el índice | Nombres de archivos, horas, puntuaciones, nombres de modelos y la dirección del servidor |
| El archivo de la sesión en `marketplace` | Tu nombre de GitHub. Quien tenga el archivo puede usar tu cuenta del marketplace hasta que cierres la sesión, durante 90 días como máximo. |
| Hoja de respuestas | Las preguntas y las respuestas que has escrito |
| Archivo que termina en `.private.json` | Las respuestas esperadas de una hoja de respuestas |
| Informe completo | Casi todo lo que hay en la instantánea |

Un informe con **Solo datos agregados** deja fuera las preguntas, las respuestas, los nombres y los ajustes. Aun así, unos totales pequeños pueden revelar algo, así que léelo antes de compartirlo. Consulta [Exportar un informe](#export-a-report).

Una [clave de API](#api-key) no se escribe nunca en un archivo de Modelshot. Se queda en memoria hasta que cierras la aplicación. Si marcas la casilla para [recordar la clave](#remember-a-key), la conserva el almacén de contraseñas de tu sistema. Eso protege la clave si alguien copia tu disco, pero no de otro programa que se ejecute con tu cuenta. Consulta [Recordar una clave](#remember-a-key).

Modelshot también busca en tus textos y archivos las claves que conoce:

- Si una respuesta repite tu clave, la respuesta se descarta.
- Una ejecución cuyas preguntas o cuyo prompt del sistema contienen la clave no empieza.
- Se rechazan un benchmark, un modelo guardado, un perfil de ajustes o unos valores predeterminados que contengan la clave.
- Un informe que contiene una clave no se guarda, tanto si la has escrito tú como si la recuerda Modelshot o está en una [variable de entorno](#api-key).
- Una instantánea que contiene la clave de una variable de entorno no se abre. Allí no se busca una clave que hayas escrito o que recuerde Modelshot.

Así solo se encuentra una clave completa de al menos 8 caracteres, no una parte de ella ni una forma modificada. Por eso no escribas nunca una clave en una pregunta, un identificador de modelo, un prompt del sistema ni un comando. Si otras personas pueden haber visto una clave, revócala en el sitio web del proveedor.

Antes de quitar Modelshot de un ordenador, desmarca **Guardar y recordar esta clave de manera segura en …** en cada proveedor. Si no, el almacén de contraseñas conservaría las [claves guardadas](#remember-a-key).

Una suma de verificación en una instantánea muestra que el archivo no se ha alterado por accidente. No prueba quién lo ha escrito.

Si encuentras un problema de seguridad, no lo describas en la lista pública de problemas. Comunícalo en la [página de seguridad](https://github.com/occarjlg6/modelshot/security).

### Preferencias dañadas

No se puede leer el archivo con tus valores predeterminados, así que Modelshot se ha abierto con unos valores seguros sin conexión. Tus instantáneas no están afectadas, y el archivo antiguo se conserva.

Este mensaje aparece entonces encima de todas las páginas: **No se ha podido leer preferences.json. Modelshot se ha iniciado con los valores predeterminados sin conexión.** La causa habitual es un cambio hecho a mano, un valor fuera de sus límites, un disco dañado o un archivo de una versión más reciente.

Puedes trabajar como siempre. El formulario de una nueva instantánea empieza con una simulación, así que no se envía nada por error. Hasta que resuelvas el problema, el formulario no muestra **Guardar como predeterminado**, y los comandos que usan los valores predeterminados, como `modelshot snapshot`, se detienen con **cannot read preferences.json safely.**

Para resolverlo:

1. Detén una ejecución o una programación, si hay alguna activa. El botón espera a eso.
2. Elige **Conservar archivo antiguo y restablecer valores** en el mensaje.
3. Lee la nota que aparece. Después de **Se han restablecido los valores predeterminados sin conexión. Los ajustes anteriores están guardados en** viene el lugar del archivo antiguo.
4. Rellena otra vez el formulario de una [nueva instantánea](#new-snapshot) y elige **Guardar como predeterminado**. El botón está en **Ajustes avanzados**.

El archivo antiguo pasa a una carpeta cuyo nombre empieza por `preferences-before-reset`, dentro de la [carpeta de datos](#data-folder). Puedes abrirlo con un editor de texto para consultar tus valores anteriores. El formulario también vuelve a su estado inicial, así que termina la instantánea que estés preparando antes de elegir el botón.

Los valores predeterminados sin conexión son:

| Ajuste | Valor |
| --- | --- |
| Proveedor y modelo | Simulación, todas correctas |
| Tamaño del benchmark | Rápido |
| Intentos por pregunta | 1 |
| Límite de tokens de salida | 512 |
| Tareas adicionales y dirección del servidor | Ninguna |

Otros dos archivos pueden dañarse de la misma manera:

- Con `saved.json` dañado, el formulario dice **No se pueden leer los modelos y perfiles guardados.** Elige **Detalles** y después **Conservar archivo antiguo y empezar de cero**. El archivo antiguo pasa a una carpeta cuyo nombre empieza por `saved-before-reset`, y tus listas de modelos y perfiles guardados vuelven a estar vacías. Puedes escribir un identificador de modelo sin ellas.
- Con `interface.json` dañado, lo que habías elegido en **Ajustes** vuelve a sus valores predeterminados sin ningún mensaje. Elígelo otra vez. El archivo antiguo se conserva con un nombre que empieza por `interface-damaged`.

En la terminal, `modelshot config --reset` hace lo mismo con las preferencias, y `modelshot saved reset` con los modelos y perfiles guardados. Si la aplicación está abierta, ciérrala y ábrela otra vez después.

## Línea de comandos

### Conceptos básicos de la línea de comandos

El comando modelshot hace el trabajo de la aplicación desde una terminal. Es adecuado para scripts y para ordenadores sin pantalla, y usa los mismos archivos guardados.

El comando forma parte del paquete de la aplicación. En esa carpeta, escribe `./modelshot` en Linux y macOS o `.\modelshot.exe` en PowerShell en lugar de `modelshot`. Desde el código fuente, ejecuta `cargo fetch --locked` y después `cargo install --path crates/modelshot-cli --frozen`.

Para empezar, escribe estos comandos. No necesitan ninguna clave y no envían nada:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Comando | Qué hace |
| --- | --- |
| `init`, `config`, `paths` | [Preparan la carpeta de datos y tus valores predeterminados](#setup-commands) |
| `demo` | Guarda una pareja simulada de instantáneas y las compara |
| `manual` | Muestra este manual |
| `snapshot`, `recheck`, `watch` | [Comandos para crear y repetir instantáneas](#capture-and-repeat-commands) |
| `prepare`, `import` | [Comandos para importar respuestas](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Comandos para leer resultados](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandos para calificar y evaluar](#grading-and-review-commands) |
| `export`, `history`, `baseline`, `trend`, `recover` | [Comandos para exportar y ver el historial](#export-and-history-commands) |
| `benchmark` | [Comandos de benchmarks](#benchmark-commands) |
| `marketplace` | [Comandos del marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandos de claves y modelos](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandos para diseñar estudios](#study-design-commands) |

`modelshot help` y `modelshot --help` muestran todos los comandos por grupos, y las variables y los códigos de salida de más abajo. `modelshot snapshot --help` explica las opciones de uno, y `modelshot --version` muestra la versión.

En este capítulo, una palabra en mayúsculas representa un valor que escribes tú. Un `\` al final de una línea significa que el comando continúa en la línea siguiente. En PowerShell, no lo pongas y escribe todo el comando en una sola línea.

**La aplicación y la terminal**

Lo que puedes hacer en la ventana puedes hacerlo aquí. La mayoría de las secciones de este manual tienen una línea que empieza por «En la terminal» y nombra el comando. Las instantáneas, los benchmarks, los valores predeterminados, los modelos guardados, los perfiles de ajustes, las claves recordadas y la referencia fijada son comunes, así que un cambio en un lado se ve en el otro.

**Permiso y claves**

- Una ejecución empieza en cuanto pulsas Intro. Ningún comando pide confirmación, así que todos funcionan en un script.
- Un proveedor en la nube solo se usa con `--allow-remote`. Un servidor de este ordenador no necesita esa opción.
- No escribas una clave en un comando, porque las terminales guardan una lista de lo que has escrito. Si lo haces, el comando se rechaza o no encuentra nada, y no repite la clave. En ese caso, crea una nueva en el proveedor. Lo único que no se comprueba es un nombre para `--out`. Una clave viene de una variable de entorno o de las que has [guardado](#key-and-model-commands).

**Archivos**

- Un resultado no sustituye nunca un archivo. Si un nombre está ocupado, lees **already exists. Choose a new filename to preserve the original**.
- La carpeta para un resultado tiene que existir. Solo `demo` crea su carpeta.
- Se rechaza un nombre con la terminación de otro tipo de archivo, como `answers.csv` para una instantánea o `quiz.modelshot` para una hoja. La terminación `.json` vale para todos, excepto una copia de `benchmark export` y el PDF de `manual`. Un nombre sin terminación se queda como está, o recibe la habitual donde lo dice este capítulo.
- `export` y `benchmark export` admiten también una carpeta y eligen el nombre. Cualquier otro comando que guarda una instantánea, una hoja o un benchmark dice que **is a folder** y muestra un nombre completo.
- Sin `--out`, una instantánea nueva va a tu carpeta `snapshots`. Si no se puede escribir el archivo cuando termina la ejecución, por ejemplo porque otro ha ocupado su nombre, las respuestas se quedan junto a él en un archivo que termina en `.pending`, y el mensaje nombra el comando que las guarda. Si ese archivo tampoco existe ya, la instantánea va a tu carpeta `snapshots`, y el mensaje indica el lugar.

**Salida y códigos de salida**

Los resultados van a la salida estándar, el texto que un script puede guardar en un archivo con `>`. El motivo de un fallo y el progreso de una ejecución real van a la salida de error, que se queda en la pantalla.

| Código de salida | Significado |
| --- | --- |
| 0 | El comando ha hecho su trabajo. Esto incluye una ejecución en la que faltan algunas respuestas, siempre que haya llegado completa alguna. |
| 1 | El comando ha fallado, o no se ha superado una verificación que habías pedido. El motivo empieza por `modelshot:`. |
| 2 | No se ha entendido el comando, por ejemplo por una opción incorrecta. El motivo empieza por `error:`, o por `modelshot:` si puede que hayas escrito una clave. |
| 130 | Has detenido una ejecución con Ctrl y C, o se ha cerrado el programa que leía su salida. |

Un código 1 no siempre significa que no se haya guardado nada. Si no ha llegado completa ninguna respuesta de un modelo real, o si un juez no ha dado ninguna calificación utilizable, primero se guarda el resultado y se nombra su archivo.

**Detener una ejecución**

Ctrl y C termina una ejecución después de la solicitud en curso y guarda las respuestas que han llegado. Púlsalo una segunda vez para salir al momento. La última línea dice entonces qué queda:

- **The answers so far are kept.** Las respuestas que había hasta ese momento se conservan. El comando que viene detrás, `modelshot recover` con un archivo, las guarda.
- **No answer had arrived.** No había llegado ninguna respuesta. Puedes eliminar el archivo que nombra. La última solicitud puede haber costado dinero de todos modos.
- **Nothing was saved.** No se ha guardado nada. Se había preguntado a un juez, y esa solicitud puede haber costado dinero de todos modos.
- **The snapshot is saved in** y un archivo. La ejecución ya había terminado, y la instantánea está guardada en él.

Si pasas la salida a otro programa, como `head`, y ese programa se cierra, la ejecución termina como después del primer Ctrl y C. En Windows, una ejecución solo se da cuenta de esto antes de su primera solicitud.

Para que un `watch` largo continúe después de cerrar la terminal, inícialo con `nohup` en Linux y macOS. En Linux, el comando `kill` con el número del proceso lo detiene entonces y guarda. En macOS termina al momento, y `modelshot recover` guarda las respuestas.

**Variables para las carpetas**

| Variable | Qué cambia |
| --- | --- |
| `MODELSHOT_HOME` | La [carpeta de datos](#data-folder). Necesita una ruta completa. Sin ella se usa la carpeta habitual de tu sistema. |
| `MODELSHOT_MARKETPLACE` | El lugar del [marketplace](#marketplace-page), una dirección `https` o una carpeta. Sin ella, Modelshot usa el suyo, en `https://api.modelshot.dev/v1/`. |

La aplicación también lee las dos variables. Asígnales un valor antes de abrirla. Por ejemplo, este comando crea en Linux y macOS una segunda carpeta de datos, separada de la tuya:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Cómo indicar una instantánea

Todos los comandos que leen una instantánea admiten los mismos nombres para ella. Puedes indicar un archivo, los primeros caracteres de su ID, la instantánea más reciente o la referencia fijada.

| Lo que escribes | Qué instantánea es |
| --- | --- |
| `before.modelshot` | Ese archivo, esté donde esté |
| `63152ef1` | La de tu carpeta `snapshots` cuyo ID empieza así. Bastan cuatro caracteres si ningún otro ID empieza por ellos. |
| `latest` | La más reciente de tu carpeta `snapshots` |
| `baseline` | La que has [fijado](#baseline) |

`modelshot history` muestra el ID de cada instantánea. Escribe `./` delante de un archivo cuyo nombre empieza por un guion. Un archivo con uno de estos nombres en la carpeta donde está tu terminal tiene prioridad sobre una instantánea guardada. En este capítulo y en la ayuda, `SNAPSHOT` representa cualquiera de estos nombres.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` fija una instantánea de tu carpeta `snapshots`, como el marcador que hay junto a cada instantánea en la aplicación. Si el archivo está en otro lugar, cópialo antes allí. Sin un nombre muestra la que está fijada, y `--clear` deja de fijarla.

### Comandos de configuración

Comandos para preparar la carpeta de datos, elegir los valores predeterminados de las nuevas instantáneas y leer este manual. No necesitan ninguna clave y no envían nada.

`init` crea la [carpeta de datos](#data-folder) y muestra dónde está. Cualquier otro comando la crea también cuando la necesita. `paths` solo muestra dónde están tus archivos. Para un script, `modelshot paths --only snapshots` muestra una sola ruta y nada más. Los otros nombres son `data`, `preferences`, `index`, `benchmarks`, `saved` y `exports`.

`config` muestra tus valores predeterminados. Con una opción los cambia, también para la aplicación:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opción de `config` | Al principio | Qué hace |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Proveedor](#provider). Indica también `--model` cuando cambie. |
| `--model NAME` | `perfect` | [Identificador del modelo](#model-identifier) |
| `--saved-model NAME` | Ninguno | Un modelo que has [guardado](#saved-models), en lugar de las dos opciones anteriores. Su nombre corto solo funciona aquí y no detrás de `--model`. |
| `--endpoint URL` | `usual` | [Dirección del servidor](#server-address) de Ollama o de otro servidor de este ordenador. `usual` vuelve a la habitual. |
| `--preset NAME` | `quick` | [Tamaño del benchmark](#benchmark-size): `quick`, `standard` o `thorough` |
| `--repeats N` | 1 | [Intentos por pregunta](#attempts-per-task), de 1 a 10 |
| `--max-output-tokens N` | 512 | [Límite de tokens de salida](#output-token-cap), de 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Si las nuevas instantáneas incluyen estas [tareas adicionales](#extra-tasks). Escribe `true` o `false` después de la opción. |
| `--reset` | Desactivado | Aparta el archivo antiguo y restablece los valores predeterminados sin conexión. Úsalo solo. |

`mock` es el nombre de la [simulación](#simulated-responses).

| Opción de `demo` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--out FOLDER` | Carpeta nueva dentro de `modelshot-runs` | La carpeta para la pareja, que todavía no debe existir. La pareja no se añade a tus instantáneas guardadas. El lugar habitual está dentro de la carpeta donde está tu terminal. |
| `--seed N` | 42 | Qué preguntas se usan |
| `--legacy` | Desactivado | Crea el ejemplo de tres preguntas de la primera versión |

`manual` sin nada más muestra la lista de secciones de este manual. `modelshot manual seed` muestra una sección, y otras palabras se buscan.

| Opción de `manual` | Qué hace |
| --- | --- |
| `--search` | Muestra las secciones que contienen estas palabras, aunque sean el nombre de una |
| `--all` | Muestra el manual entero |
| `--out FILE` | Guarda el manual entero como archivo PDF. El nombre tiene que terminar en `.pdf`. |

### Comandos para crear y repetir instantáneas

El comando snapshot hace las preguntas de un benchmark y guarda las respuestas. El comando recheck repite una vez una instantánea guardada, y el comando watch la repite a intervalos fijos.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Estos son simulaciones. Antes de una ejecución real, añade `--dry-run`. Muestra a quién preguntaría la ejecución, los ajustes, el mayor número de solicitudes y si hay una clave. No envía nada. Con el nombre de tu modelo:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Con un proveedor en la nube, `--allow-remote` en lugar de `--dry-run` envía las preguntas y puede costar dinero.

**Preguntas de una instantánea**

Tus valores predeterminados son los que muestra `modelshot config`. Una pregunta repetida vuelve igual en cada comprobación, y una nueva se sustituye por otra del mismo tipo.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--preset NAME` | El tuyo | [Tamaño](#benchmark-size): `quick`, `standard` o `thorough` |
| `--seed N` | Según el reloj | [Semilla](#seed), un número entero que elige las preguntas |
| `--repeats N` | El tuyo | [Intentos](#attempts-per-task) por pregunta, de 1 a 10 |
| `--difficulty N` | Mixta | [Nivel](#difficulty) 1, 2 o 3 para todas las preguntas |
| `--code` | El tuyo | Añade dos [programas en Rust](#extra-tasks) que hay que escribir, uno entre las repetidas y otro entre las nuevas. `--no-code` los omite cuando los añaden tus valores predeterminados. |
| `--writing` | El tuyo | Añade dos [respuestas redactadas](#extra-tasks), que tiene que calificar una persona o un juez. Lo contrario es `--no-writing`. |
| `--repository` | El tuyo | Añade dos [tareas de repositorio](#extra-tasks). Lo contrario es `--no-repository`. |
| `--pack NAME` | Ninguno | Usa un [benchmark](#benchmark-commands) de tu biblioteca, un archivo o `example` en lugar de las preguntas integradas. De las opciones anteriores, solo `--seed` y `--repeats` se pueden usar con ella. `--benchmark` es la misma opción. |

**Modelo, para los tres comandos**

`recheck` y `watch` toman los valores de la instantánea que indicas en lugar de tus valores predeterminados. Si cambias de proveedor, indica también `--model`. Los ajustes y los límites pasan al nuevo proveedor. El prompt del sistema, el importe de `--stop-at` y los ajustes que el nuevo proveedor no conoce no pasan, y el programa los nombra.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--provider NAME` | El tuyo | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` o `gemini` |
| `--model NAME` | El tuyo | [Identificador del modelo](#model-identifier). Una simulación es `mock:perfect`, `mock:regressed` o `mock:flaky`. |
| `--saved-model NAME` | Ninguno | Un modelo que has [guardado](#saved-models), en lugar de las dos opciones anteriores. Su nombre corto solo funciona aquí y no detrás de `--model`. |
| `--endpoint URL` | El tuyo | [Dirección del servidor](#server-address) para `ollama` y `compatible`. Al volver a comprobar se te pide que repitas una dirección que no sea ni la habitual ni la de tus valores predeterminados. |
| `--saved-profile NAME` | Ninguno | Toma los ajustes de un [perfil](#settings-profiles). Una opción que escribes tiene prioridad sobre él. |
| `--default-settings` | Desactivado | Toma los ajustes habituales en lugar de los de la instantánea o los de tus valores predeterminados. El prompt del sistema y el importe de `--stop-at` se mantienen. |
| `--system TEXT` | Ninguno | [Prompt del sistema](#system-prompt). Un texto vacío hace que no se envíe ninguno. |
| `--system-file FILE` | Ninguno | Lo mismo desde un archivo de texto, de hasta 16 KiB |
| `--temperature N` | No se envía | [Temperatura](#temperature), de 0 a 2, o de 0 a 1 para `anthropic` |
| `--top-p N` | No se envía | [Top p](#top-p), de 0 a 1 |
| `--reasoning-effort WORD` | No se envía | [Esfuerzo de razonamiento](#reasoning-effort): `minimal`, `low`, `medium`, `high` o `xhigh`. Solo para `openai`, `openrouter` y `compatible`. |
| `--max-output-tokens N` | El tuyo | [Límite de tokens de salida](#output-token-cap), de 1 a 32768 |
| `--timeout-seconds N` | 90 | [Tiempo de espera](#timeout) de cada solicitud, de 1 a 900 segundos |
| `--retries N` | 0 | [Reintentos](#retries) después de una solicitud que ha fallado, de 0 a 3 |
| `--max-requests N` | Sin límite | [Máximo de solicitudes](#max-requests) de cada instantánea, incluidos los reintentos |
| `--stop-at USD` | Ninguno | [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd), solo para `openrouter`. En `watch` cuenta todas las ejecuciones juntas. |
| `--budget USD` | Ninguno | Se rechaza siempre, porque ningún proveedor garantiza un límite fijo. No se envía nada. |
| `--allow-remote` | Desactivado | Permite usar un proveedor en la nube |
| `--key-from WHERE` | `auto` | [Qué clave se usa](#key-and-model-commands): `auto`, `env`, `saved`, `ask` o `stdin`. Solo para un proveedor en la nube. |

Una simulación no admite ninguna de las opciones desde `--endpoint` hasta `--stop-at`, excepto `--default-settings`.

**Solo para recheck y watch**

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--keep-system-prompt` | Desactivado | Envía el prompt del sistema de la instantánea también a otro proveedor |
| `--unset NAME` | Ninguno | Prescinde de un ajuste de la instantánea: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` o `stop-at`. Repítela para varios. También tiene prioridad sobre un perfil, y no puede aparecer junto a la opción que define lo mismo. |
| `--fresh-seed N` | Según el reloj | Semilla de las preguntas nuevas, para `recheck`. Si repite preguntas anteriores, se usa y se muestra otra. |
| `--every TIME` | Obligatorio | [Intervalo](#interval) de `watch`, un número entero con `s`, `m`, `h`, `d` o `w`, como `30m`. De `1s` a `365d`. |
| `--runs N` | Sin límite | [Número de ejecuciones](#number-of-runs) de `watch`. Obligatorio para un proveedor en la nube. |
| `--start-now` | Desactivado | Empieza al momento la primera ejecución de `watch`, y no después del primer intervalo |

**Ejecutar y guardar**

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--dry-run` | Desactivado | Muestra el plan y se detiene |
| `--show-questions` | Desactivado | Con `--dry-run`, muestra el prompt del sistema y todas las preguntas como las recibiría el modelo. En `watch` son las preguntas repetidas, porque las nuevas se eligen al empezar cada ejecución. |
| `--execute-code` | Desactivado | [Ejecuta los programas en Rust recibidos](#code-execution) en un contenedor cerrado |
| `--out FILE` | Carpeta `snapshots` | Dónde se guarda. No vale para `watch`, que usa siempre esa carpeta. |

`recheck` muestra además una comparación después de guardar, a no ser que solo una de las dos sea una simulación. `watch` muestra una línea de comparación después de cada ejecución.

`watch` funciona mientras su terminal está abierta. Omite una ejecución que empezaría mientras la anterior sigue en curso. Termina después de la última ejecución, cuando se llega al importe de `--stop-at`, o cuando una ejecución falla o se detiene antes de tiempo.

### Comandos para importar respuestas

Son útiles cuando solo puedes usar un modelo desde su propia página o su propio programa. Un comando escribe una hoja de preguntas, y el otro lee las respuestas que pones en ella.

1. Escribe la hoja. Un segundo archivo, `sheet.json.private.json`, contiene las respuestas esperadas. Mantén los dos juntos y no le muestres el segundo al modelo.
2. Haz cada `prompt` en una conversación nueva y pon lo que responda en su `answer`, entre comillas. Dentro, escribe un salto de línea como `\n`, unas comillas como `\"` y una barra invertida como `\\`. Deja `null` donde no tengas respuesta.
3. Importa la hoja.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` admite las opciones de preguntas de [snapshot](#capture-and-repeat-commands), como `--preset`, `--writing` y `--pack`, y estas:

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--out FILE` | Obligatorio | Nombre de la hoja nueva |
| `--baseline SNAPSHOT` | Ninguno | Repite las preguntas de una instantánea y añade otras nuevas |

Con `--baseline`, la opción `--seed` solo elige las preguntas nuevas. Las demás opciones de preguntas se rechazan.

| Opción de `import` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--model NAME` | Obligatorio | El nombre que se guarda para el modelo. `--saved-model NAME` lo toma de uno guardado. |
| `--subject NAME` | `unknown` | De dónde vienen las respuestas: `consumer` para una aplicación de chat, `local` para un modelo de tu ordenador, `agent` para un programa que trabaja en varios pasos, `api` para una conexión directa, o `unknown`. Es una nota y no cambia las calificaciones. |
| `--execute-code` | Desactivado | [Ejecuta los programas en Rust recibidos](#code-execution) |
| `--out FILE` | Carpeta `snapshots` | Dónde se guarda la instantánea |

Una entrada de la hoja tiene este aspecto, aquí abreviada. Cambia solo la última línea:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Una respuesta puede tener como máximo 32 KiB. Una respuesta que se queda en `null` pasa a **Sin respuesta**, no a incorrecta. No cambies el orden de las entradas. Una hoja hecha con `--baseline` se importa como una comprobación, así que puedes compararla con esa instantánea, a no ser que esa sea una simulación. La aplicación hace el mismo trabajo en [Importación de respuestas](#manual-import).

Ninguno de los dos comandos envía nada. Lo que escribes en la página de un modelo va a su proveedor.

### Comandos para leer resultados

Con estos comandos ves qué contiene una instantánea, verificas que su archivo esté intacto y comparas dos instantáneas. No envían nada y no cambian nada.

- `inspect` muestra los ajustes, las puntuaciones y todas las preguntas con su respuesta y su calificación.
- `compare` dice qué ha cambiado entre dos instantáneas y con cuánta certeza. La más antigua va primero. Muestra las respuestas que han cambiado, y `--details` muestra el resto.
- `find` busca palabras en las preguntas y las respuestas.
- `verify` verifica la suma de verificación, las preguntas y las puntuaciones automáticas.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Opción de `inspect` y `compare` | Qué hace |
| --- | --- |
| `--list` | Muestra una línea por respuesta, como el [mapa de respuestas](#answer-map) |
| `--task ID` | Muestra una pregunta por su ID en la lista, como `replay-001`, o por su ID o su número en tu propio benchmark. Un ID tiene prioridad sobre un número. `--attempt N` muestra uno de sus intentos. `--question` es la misma opción. |
| `--only KIND` | Muestra un tipo de respuesta: `below`, por debajo del máximo, `ungraded`, sin calificar, `waiting`, a la espera de una persona, `all`, todas, o `changed`, con cambios, en una comparación |
| `--failures` | Omite las respuestas con la puntuación máxima. En una comparación muestra las respuestas de las repetidas por debajo del máximo y las que han perdido la calificación. |
| `--search WORDS` | Muestra las preguntas con estas palabras en su ID, categoría, habilidad o título. La categoría y la habilidad también funcionan juntas, como `programming/rust-iterators`. |
| `--text` | Muestra la pregunta, la respuesta esperada y la respuesta tal como se escribieron, con sus saltos de línea |
| `--field PART` | Con `--task`, muestra un solo texto y nada más, para un archivo u otro programa: `question`, `expected`, `answer` o, en una comparación, `before` |
| `--skills` | Muestra la puntuación de cada habilidad en lugar de las respuestas |
| `--method NAME` | Cuenta solo las calificaciones `deterministic`, `ai` o `human` |

`deterministic` son las reglas automáticas, `ai` un juez y `human` una persona. Consulta [Cómo se califican las respuestas](#how-answers-are-graded). Una respuesta que no tiene una calificación de ese tipo cuenta entonces como sin calificar.

Si las preguntas de tu propio benchmark cambian, cada una tiene una variante repetida y una nueva. Su número nombra entonces las dos, así que el programa te pide que indiques una, como `replay-001` o `fresh-001`.

| Opción de `compare` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--details` | Desactivado | Lo muestra todo: las puntuaciones y las [pruebas](#changes-by-task-group) de cada categoría, cómo ha ido cada ejecución, los ajustes distintos y las respuestas que no han cambiado |
| `--diff` | Desactivado | Muestra línea por línea en qué se diferencian las dos respuestas a una pregunta |
| `--fresh` | Desactivado | Muestra también las respuestas de las nuevas en la instantánea más reciente. No tienen una respuesta anterior. |
| `--threshold N` | 0.05 | El cambio más pequeño que te importaría, de 0 a 1. El valor 0.05 son 5 puntos porcentuales. |
| `--fail-on-regression` | Desactivado | Termina con el código de salida 1 si alguna pregunta repetida ha bajado de puntuación, o si no se puede comparar ninguna |

`--fail-on-regression` es para scripts. Reacciona a una sola respuesta perdida, que puede deberse solo a la casualidad. No es una prueba de que el modelo haya cambiado. Consulta [Cuánta certeza da una comparación](#how-sure-a-comparison-is). Un mal resultado sin esta opción sigue terminando con 0.

`find` muestra las respuestas que contienen todas las palabras, en mayúsculas o minúsculas y con acentos o sin ellos. También busca en la pregunta y en su nombre, y basta con una parte de una palabra más larga. Con `--baseline SNAPSHOT` busca además en las respuestas de una instantánea anterior, y `--limit N` cambia cuántas muestra, que son 50.

`verify` admite una o varias instantáneas. Muestra una línea con **Verified** por cada una, o dice qué está mal. No puede saber quién ha escrito el archivo.

`inspect` y `compare` leen también los ejemplos de la primera versión, los archivos de `modelshot demo --legacy`. Con ellos no uses ninguna opción, excepto `--failures` y `--fail-on-regression` de `compare`.

Si lees **incompatible runs**, consulta [Dos instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

### Comandos para calificar y evaluar

Con estos comandos añades o repites una calificación sin cambiar la instantánea que indicas. El resultado es un archivo nuevo, así que la calificación anterior siempre se puede volver a leer.

- `regrade` aplica otra vez las reglas automáticas a las respuestas guardadas. Guarda un archivo nuevo si ha cambiado una calificación, o siempre con `--out`. Consulta [Volver a calificar sin conexión](#regrade-offline).
- `review` añade una calificación de una persona. Consulta [Evaluar una respuesta](#review-an-answer).
- `judge` envía una respuesta redactada a un segundo modelo para que la califique. Consulta [Modelo juez](#ai-judge).

`review` funciona en tres pasos. Muestra la lista de las respuestas que esperan a una persona, muestra una con sus criterios y guarda tus notas:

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

Una nota es `pass` (cumple) o `fail` (no cumple), dos puntos y el motivo, que puede tener hasta 2048 bytes, unas 2000 letras. Una respuesta redactada necesita una por cada criterio, en el mismo orden. Cualquier otra respuesta necesita una sola nota en total, que tiene prioridad sobre la calificación automática. La respuesta tiene que estar completa.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--task ID` | Obligatorio para `judge` | La pregunta que se lee o se califica, para `review` y `judge`. Admite los mismos nombres que `inspect`. |
| `--attempt N` | 1 | Qué intento, para `review` y `judge` |
| `--reviewer NAME` | Obligatorio para calificar | Quién pone la calificación, para `review`. El nombre se guarda en la instantánea. |
| `--mark MARK` | Ninguno | Una nota, para `review`. Repítela por cada criterio. |
| `--verdict FILE` | Ninguno | Las notas en un archivo, como alternativa, de hasta 64 KiB, o `-` para la entrada estándar |
| `--offline` | Siempre activado | Para `regrade`. No tiene ningún efecto, porque `regrade` no envía nunca nada. |
| `--out FILE` | Carpeta `snapshots` | Dónde se guarda la nueva instantánea |

Un archivo para `--verdict` tiene este aspecto:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` solo acepta una respuesta redactada completa. Admite también las [opciones del modelo](#capture-and-repeat-commands), desde `--provider` hasta `--key-from`. Indica el juez con `--provider` y `--model`, o con `--saved-model`. Una simulación no puede ser juez. Un proveedor en la nube necesita `--allow-remote` y su clave. Con `--dry-run` muestra qué se enviaría y qué falta todavía, y no envía nada.

> Un juez recibe la pregunta, las reglas de calificación, la respuesta esperada y la respuesta. Cada solicitud a un proveedor en la nube puede costar dinero.

Si lo que responde el juez no es una calificación utilizable, la nueva instantánea conserva esa respuesta y la calificación anterior, y el comando termina con el código de salida 1.

### Comandos para exportar y ver el historial

Con ellos escribes un informe que otros pueden leer sin Modelshot, ves la lista de las instantáneas que has guardado y guardas las respuestas de una ejecución que se ha interrumpido.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
```

| Opción de `export` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Ninguno | Añade una comparación con esta instantánea anterior |
| `--format NAME` | Según el nombre del archivo, o `html` | `html` para leer en un navegador, `json` para otros programas |
| `--redact` | Desactivado | Omite preguntas, respuestas, nombres y ajustes |
| `--with-history` | Desactivado | Añade las puntuaciones de instantáneas anteriores comparables de tu lista. No se puede combinar con `--redact` ni `--method`. |
| `--method NAME` | La calificación válida más reciente | Usa solo las calificaciones `deterministic`, `ai` o `human`. Con `ai` y `human`, el informe omite las respuestas que no tienen una calificación de ese tipo. |
| `--out FILE` | Consulta más abajo | El informe nuevo, o una carpeta para él. Un nombre sin `.html` ni `.json` recibe la terminación. |

Sin `--out`, el informe de una instantánea que has indicado por su archivo va junto a ese archivo. Cualquier otro va a la carpeta `exports` de tu carpeta de datos.

> Un informe completo contiene todas las preguntas y respuestas. Lee [Información privada](#private-information) antes de compartir uno.

`--with-history` necesita al menos dos ejecuciones completas con el mismo modelo y las mismas preguntas en tu carpeta `snapshots`, contando esta. Si no las hay, el informe se guarda sin el gráfico del historial, y un mensaje lo dice.

| Opción de `history` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--search WORDS` | Todas | Muestra las instantáneas cuyo modelo, proveedor, benchmark, tipo y fecha contienen todas estas palabras |
| `--model NAME` | Todos los modelos | Muestra un solo modelo. Escribe el nombre exacto. |
| `--since TIME` | Todas | Muestra lo que se ha guardado desde entonces: una antigüedad como `7d`, o una fecha como `2026-12-01` |
| `--last N` | Todas | Muestra solo las más recientes, tantas como indiques |
| `--json` | Desactivado | Escribe la lista para otros programas, con el ID y la ruta completos de cada instantánea |
| `--threshold N` | 0.05 | Cuánto tiene que moverse la puntuación de las repetidas para que se llame cambio, de 0 a 1 |
| `--rebuild` | Desactivado | Antes [reconstruye el índice](#rebuild-index) |

La lista muestra las instantáneas de tu carpeta `snapshots`, primero la más antigua. Cada una tiene una línea con el principio de su ID, la hora, las puntuaciones y el modelo. `inspect` y `--json` muestran la ruta de un archivo. Una instantánea que has guardado en otro sitio con `--out` no aparece ahí. Los archivos que no se pueden leer, las copias y las ejecuciones interrumpidas tienen sus propias líneas.

`trend` sigue las ejecuciones con el mismo modelo, los mismos ajustes y las mismas preguntas, y muestra cómo se ha movido la puntuación de una a la siguiente. Sin un nombre toma la ejecución completa más reciente. Tiene las opciones `--threshold` y `--json`. No explica por qué se ha movido una puntuación. A partir de tres ejecuciones, debajo de la lista hay tres números en puntos porcentuales:

- **change per run** es cuánto se mueve la puntuación por término medio de una ejecución a la siguiente, si todas las ejecuciones se ven como una línea recta.
- **largest step** es el mayor movimiento entre dos ejecuciones seguidas.
- **largest fall from an earlier high** es lo máximo que una puntuación ha quedado por debajo de la mejor anterior a ella.

Las últimas palabras comparan estos números con `--threshold`, en este orden. **abrupt change** significa que lo alcanza el paso mayor. **gradual change** significa que no lo alcanza ningún paso por sí solo, pero sí el cambio por ejecución, sumado desde la primera ejecución hasta la última. **fall from an earlier high** significa que solo lo alcanza la mayor caída. En los demás casos lees **below threshold**, es decir, por debajo del umbral.

`recover` guarda las respuestas de una ejecución interrumpida. Si el programa o el ordenador se detiene durante una ejecución con un modelo real, un archivo que termina en `.pending` se queda en la carpeta `snapshots`, o junto al archivo que habías indicado con `--out`. `modelshot recover` muestra la lista de los que hay en tu carpeta. Con el nombre de un archivo, o con el nombre que diste a `--out`, crea una instantánea con él:

```sh
modelshot recover capture-1700000000000-4242.pending
```

No se vuelve a enviar nada. La nueva instantánea es parcial. La primera pregunta sin respuesta figura como **Interrumpida**, y las demás como **Canceladas**. Un archivo `.pending` de tu carpeta `snapshots` pasa a la carpeta `recovered`. Con `--keep` o `--out` se queda donde está, y `modelshot recover` sigue mostrándolo en la lista. Uno que está junto a un archivo de `--out` se queda allí. Elimínalo después de guardar sus respuestas, porque hasta entonces ninguna ejecución puede usar ese nombre. `--out FILE` elige dónde se guarda la instantánea. La solicitud que estaba abierta al final puede cobrarse de todos modos. Un archivo dañado aparece en la lista con el motivo y sin ningún comando. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

### Comandos de benchmarks

Sirven para escribir tus propias preguntas con cualquier editor de texto, probar respuestas en ellas, y añadir, leer o compartir los benchmarks de tu biblioteca. Estos comandos no envían nada.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` escribe una hoja, un archivo `.json` con tus preguntas. Ábrela con cualquier editor de texto, cámbiala y guárdala. `check` nombra todo lo que falta. `try` dice si una respuesta contaría como correcta, y por qué. `save` convierte la hoja en un benchmark terminado de tu biblioteca.

| Comando | Qué hace |
| --- | --- |
| `list` | Muestra los tamaños integrados, el ejemplo público y [tu biblioteca](#your-library) |
| `show NAME` | Describe un benchmark. `--questions` muestra todas sus preguntas. |
| `new` | Empieza un benchmark, vacío, desde el ejemplo o desde una hoja de cálculo |
| `edit NAME` | Crea una versión nueva de un benchmark. La anterior se queda. |
| `check FILE` | Enumera todo lo que falta o está mal en una hoja, un benchmark o una tabla |
| `try FILE` | Prueba una respuesta en una pregunta |
| `save SHEET` | Guarda una hoja en tu biblioteca |
| `add FILE` | [Añade un benchmark terminado](#import-a-benchmark) que te ha enviado alguien |
| `export NAME --out FILE` | [Escribe una copia para compartirla](#export-a-benchmark) |

`NAME` es el nombre en tu biblioteca, un nombre con su versión como `Quiz@2`, la palabra `example` o un archivo. Sin una versión se refiere a la más reciente. Si dos benchmarks distintos tienen el mismo nombre y la misma versión, el nombre no se refiere a ninguno de los dos. En ese caso, indica la ruta del archivo, que muestra `list`.

**Leer un benchmark**

`list` tiene `--search WORDS` y `--json`. `show` tiene estas opciones:

| Opción de `show` | Qué hace |
| --- | --- |
| `--questions` | Muestra todas las preguntas con sus respuestas |
| `--question N` | Muestra una pregunta, por su ID o su número |
| `--version-of-question N` | Solo esta variante de una pregunta que tiene varias |
| `--field PART` | Muestra un texto de la pregunta y nada más: `question`, `answer` o `explanation` |
| `--hide-answers` | Omite las respuestas, las explicaciones y los criterios |
| `--seed N` | Qué preguntas de un tamaño integrado se muestran |

**Escribir un benchmark**

`new` puede leer las preguntas de una tabla que una hoja de cálculo ha guardado como CSV o TSV. La primera columna es la pregunta, la segunda la respuesta, y una tercera puede decir por qué:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opción de `new` y `edit` | Qué hace |
| --- | --- |
| `--out SHEET` | Escribe una hoja para cambiarla. Sin ella, el benchmark va directamente a tu biblioteca, y para eso necesita preguntas. |
| `--from FILE` | Toma las preguntas de una tabla. `-` las lee de la entrada estándar. |
| `--name TEXT` | El nombre del benchmark |
| `--rotating` | Pone [variantes](#several-versions-of-a-question) a cada pregunta |
| `--no-finish` | No añade la línea que pide al modelo que termine con «The answer is: X». En `edit` se usa con `--from` y vale para esas preguntas. Para las demás, cambia `ask_to_finish` en la hoja. |
| `--example` | Para `new`. Empieza con tres preguntas terminadas. |
| `--rule RULE` | Para `new`. [Cómo se califican las respuestas](#how-to-check-the-reply): `short`, `exact`, `json` o `written` |
| `--dry-run` | Para `new`. Muestra lo que se crearía y no escribe nada. |
| `--only LIST` | Para `edit`. Conserva algunas preguntas, como `1-10,15`. También valen los ID. |
| `--fixed` | Para `edit`. Conserva solo la primera variante de cada pregunta. |

En `new` y `save`, `--next-version` toma la siguiente versión libre cuando tu biblioteca ya tiene esta. Si no ha cambiado nada desde la versión más reciente, no se guarda nada. En `add`, `--keep-both` añade un benchmark aunque haya otro con el mismo nombre y la misma versión. A partir de entonces, solo la ruta del archivo dice a cuál de los dos te refieres, y el comando nombra las dos rutas. Si añades una versión más alta, el nombre solo lleva a esa, y el comando indica cómo llegar a la anterior.

Un benchmark que se llama `quick`, `standard` o `thorough`, como un tamaño integrado, necesita también su versión, como `quick@1`.

`try` necesita `--question N` y la respuesta: `--answer TEXT`, o `--answer-file FILE` para una larga. Una pregunta con varias variantes admite también `--version-of-question N`.

Una hoja se explica a sí misma en sus primeras líneas. Tiene los campos `name`, `version`, `author`, `source` y `license` para el benchmark entero, y una lista de preguntas. Cada pregunta necesita `question` y `answer`. Los campos `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` se pueden omitir.

### Comandos del marketplace

Sirven para buscar y descargar benchmarks que comparte la gente, o para crear una lista compartida propia. Tres comandos leen una lista, y otros tres solo trabajan con archivos de tu ordenador.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` muestra los benchmarks que se ofrecen, cada uno con su nombre corto, versión, título, resumen, número de preguntas, idioma, condiciones y autoría.
- `show NAME` describe un benchmark, con su autoría, sus versiones y su primera pregunta. Nombra una autoría anterior o unas condiciones anteriores cuando el archivo las tiene.
- `get NAME` descarga un benchmark, lo verifica y lo añade a [tu biblioteca](#your-library), donde también lo encuentra la aplicación. Hacerlo dos veces no cambia nada.

`NAME` puede llevar una versión, como `read-sql@1`. Sin ella obtienes la más reciente.

> Estos tres leen cada vez la lista de `api.modelshot.dev`, a no ser que añadas `--offline` a `list` o `show`. El servidor ve la dirección de tu red, como cualquier sitio web. No envían ninguna clave, instantánea ni benchmark, y no cuestan nada.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--search WORDS` | Todos | Para `list`. Deja los benchmarks cuya descripción contiene todas las palabras. |
| `--language NAME` | Todos | Para `list`. Deja un solo idioma, por su código o su nombre en inglés, como `es` o `Spanish`. |
| `--topic NAME` | Todos | Para `list`. Deja un solo tema. Repítela para varios a la vez. |
| `--topics` | Desactivado | Para `list`. Muestra los idiomas y los temas con el número de benchmarks. |
| `--sort ORDER` | `newest` | Para `list`. Empieza por los más recientes, `newest`, o en un marketplace con cuentas por `downloads` o `rating`. |
| `--json` | Desactivado | Para `list`. Escribe la lista para otros programas. |
| `--version V` | La más reciente | Para `show` y `get`. Elige una versión anterior, como `NAME@V`. |
| `--questions` | Desactivado | Para `show`. Descarga el benchmark, muestra los créditos del archivo y todas las preguntas con su respuesta esperada, y no guarda nada. |
| `--offline` | Desactivado | Para `list` y `show`. Lee la copia de la última lista y no contacta con nadie. |
| `--out FILE` | Tu biblioteca | Para `get`. Escribe un archivo nuevo en lugar de añadirlo a la biblioteca. |
| `--keep-both` | Desactivado | Para `get`. Lo añade aunque tu biblioteca tenga otro benchmark con este nombre y esta versión. Solo la ruta del archivo dice entonces a cuál te refieres. |
| `--from PLACE` | El marketplace de Modelshot | Para los tres. Lee otro marketplace, una dirección `https` o una carpeta. Tiene prioridad sobre la variable `MODELSHOT_MARKETPLACE`. |

Prueba un benchmark con una simulación antes de preguntar a un modelo real:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**Una lista propia**

Un marketplace es una carpeta que contiene el archivo `index.json` y una carpeta `listings` con un archivo por cada benchmark. Puede estar en un disco compartido o en un servidor web con una dirección `https`. Estos comandos la llenan y no envían nada. Aquí, `my-quiz` es un benchmark de tu biblioteca:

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

`prepare` toma un benchmark, añade la descripción y escribe un archivo nuevo. El benchmark queda como está.

| Opción de `prepare` | Valor predeterminado | Qué es |
| --- | --- | --- |
| `--title TEXT` | Obligatorio | El título en la lista, de 3 a 80 caracteres |
| `--summary TEXT` | Obligatorio | Qué pone a prueba, de 20 a 280 caracteres |
| `--author NAME` | El del benchmark | El nombre que ve todo el mundo, de 2 a 200 caracteres |
| `--topics LIST` | Obligatorio | De uno a cinco temas separados por comas, cada uno de 2 a 24 letras, cifras o guiones. Las mayúsculas y los acentos se cambian por letras sencillas, y los espacios por guiones. |
| `--language CODE` | `en` | El idioma de las preguntas, un código de dos o tres letras minúsculas. `mul` significa varios idiomas. |
| `--name NAME` | El del benchmark | Otro nombre corto |
| `--version V` | La del benchmark | Otra versión |
| `--own-work` | Desactivado | Omite una autoría anterior que nombra el benchmark, porque eras tú |
| `--terms NAME` | Las del benchmark, o `CC-BY-4.0` | Las [condiciones de reutilización](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` o `Apache-2.0`. Si el benchmark tiene otras, se quedan en el archivo y en la lista, excepto `Private` y `Check original terms`. |
| `--out FILE` | Obligatorio sin `--dry-run` | Nombre del archivo nuevo |
| `--dry-run` | Desactivado | Lo comprueba todo y no escribe nada |

`prepare` rechaza un texto que parezca una clave de API. Una línea que empieza por **Check before you share it** señala una dirección de correo o una carpeta de un ordenador personal, con el número de la pregunta. También señala una autoría y unas condiciones que ya tenía el benchmark. Las condiciones anteriores siguen valiendo, así que compártelo solo si lo permiten. El archivo se guarda de todos modos. Si hay algo mal, corrige el benchmark y prepáralo otra vez con un nombre nuevo.

`accept FILE` verifica otra vez el archivo preparado, lo copia en la carpeta y actualiza la lista. `index` escribe otra vez la lista a partir de los archivos, por ejemplo después de que hayas eliminado uno de ellos.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--catalog FOLDER` | Obligatorio | La carpeta del marketplace, para `accept` e `index`. Tiene que existir. |
| `--check` | Desactivado | Para `index`. No cambia nada y termina con el código de salida 1 si un archivo o la lista no están en orden. |

Los dos comandos siguen estas reglas:

- Una versión publicada no cambia nunca. Pon una versión nueva a un benchmark corregido en el [editor](#version-and-credits).
- Un nombre corto pertenece a quien lo usó primero.
- Dos benchmarks con nombres cortos distintos no pueden tener el mismo título, ni las mismas preguntas y respuestas en el mismo orden.

> Un archivo publicado contiene todas las preguntas y respuestas esperadas. Quitarlo de la carpeta no afecta a las copias que ya tiene la gente.

### Comandos de la cuenta del marketplace

Estos comandos hacen en la terminal lo que hacen con una cuenta las páginas del marketplace. Comparten la sesión con la aplicación, así que basta con iniciarla una vez.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

El último comando todavía no publica nada. Dice dónde se leen las condiciones y qué fecha tienen. Repítelo con esa fecha, como en `--accept-terms 2026-12-22`, para aceptarlas y confirmar que puedes compartir el archivo.

| Comando | Qué hace |
| --- | --- |
| `login` | Muestra un código para [iniciar sesión](#sign-in-to-a-marketplace) y espera |
| `logout` | Cierra la sesión aquí, o en todos tus ordenadores con `--everywhere` |
| `account` | Muestra los benchmarks, las valoraciones y los avisos de [tu cuenta](#marketplace-account) |
| `publish FILE` | [Publica](#publish-a-benchmark) un archivo que ha escrito `prepare` |
| `withdraw NAME VERSION` | Retira una versión, con `--yes` |
| `ratings NAME` | Muestra las valoraciones de un benchmark |
| `rate NAME` | Lo [valora](#rate-a-shared-benchmark) con `--stars N`, y con un comentario en `--text`. Sin `--text`, un comentario anterior se mantiene, y `--text ""` lo elimina. |
| `unrate NAME` | Elimina tu valoración. Si la moderación la ha ocultado, solo desaparece el texto. |
| `report NAME` | [Avisa](#report-a-shared-benchmark) de un problema con `--reason` y `--detail` |
| `unreport NUMBER` | Elimina tu aviso. `account` muestra su número. |
| `delete-account` | Elimina la cuenta y lo que ha publicado, con `--yes` |
| `moderate` | El trabajo de la [moderación](#moderation-page) |

| Opción | Qué hace |
| --- | --- |
| `--accept-terms DATE` | Acepta las condiciones de esta fecha en `publish` |
| `--accept-remarks` | Publica con las direcciones de correo o las rutas personales que se han encontrado. Una clave lo detiene siempre. |
| `--version VERSION` | Avisa sobre esta versión o la oculta. Sin ella, un aviso es sobre la más reciente. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` u `other` |
| `--detail TEXT` | Lo que debería saber la moderación, con al menos 10 caracteres |
| `--nameless` | No incluye tu nombre de GitHub en el aviso |
| `--yes` | Confirma `withdraw`, `delete-account` y `moderate close-account`. Sin ella solo dicen qué ocurriría. |
| `--from ADDRESS` | Usa otro marketplace, por su dirección `https`. Los comandos que propone un mensaje la llevan entonces también. |

La moderación usa primero `moderate list`. `moderate read NAME VERSION` muestra los créditos del archivo y todas las preguntas y, al final, el comando que aprueba exactamente ese archivo, con su `--sha256`. `moderate hide NAME` necesita `--version` o `--every-version`, y el motivo en `--note`. También cierra los avisos abiertos sobre lo que oculta. `moderate ratings NAME` muestra el número de cada cuenta, que `moderate hide-rating NAME` recibe en `--account`. Modelshot no puede deshacer una ocultación, y ninguno de los dos comandos vuelve a preguntar. `moderate close-reports NAME VERSION` cierra los avisos hasta el número que hay en `--report`. `moderate close-account NUMBER` necesita `--yes`.

> Si lees **The answer did not arrive, so this may have been done.**, la conexión se ha cortado después de que saliera tu solicitud. Míralo con `account` antes de repetirla. Después de `delete-account` no inicies sesión para mirarlo, porque eso crearía una cuenta nueva.

### Comandos de claves y modelos

Sirven para guardar la clave de un proveedor en la nube, ver qué modelos ofrece un proveedor y dar un nombre a los modelos y ajustes que usas a menudo.

**Qué clave usa una ejecución**

Sin ninguna opción, una ejecución toma la clave de la variable de entorno del proveedor, un valor con nombre que la terminal pasa a los programas que inicia. Si no hay ninguna, toma la clave que has guardado aquí o en la aplicación. Las variables son `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` y `OPENROUTER_API_KEY`.

> Una clave guardada no da ningún permiso. Una ejecución con un proveedor en la nube necesita `--allow-remote` cada vez.

| Valor de `--key-from` | De dónde viene la clave |
| --- | --- |
| `auto` | De la variable o, si no la hay, de la clave guardada |
| `env` | Solo de la variable |
| `saved` | Solo de la clave guardada |
| `ask` | La escribes tú. No se muestra ni se guarda. |
| `stdin` | De una línea de la entrada estándar |

**Guardar una clave**

`key` conserva una clave en el almacén de contraseñas de tu sistema, el mismo lugar que [usa](#remember-a-key) la aplicación. Funciona en Windows, y en Linux con GNOME Keyring. En macOS no se guarda nada, así que usa la variable o `--key-from ask`.

| Comando | Qué hace |
| --- | --- |
| `key list` | Dice qué clave usaría una ejecución con cada proveedor. No abre ni contacta nada. |
| `key save PROVIDER` | Pide la clave, no la muestra y la guarda. `--stdin` la lee de la entrada estándar, y `--from-env` toma la de la variable. |
| `key check PROVIDER` | Pregunta al proveedor si acepta la clave. No se envía ninguna pregunta de un benchmark. |
| `key unlock` | Abre el almacén de contraseñas, si tu sistema lo tenía bloqueado |
| `key forget PROVIDER` | Elimina la clave guardada. El almacén tiene una por proveedor, así que esto vale también para tus otras carpetas de datos. La clave en sí sigue funcionando hasta que la elimines en el proveedor. |

**Modelos de un proveedor**

```sh
modelshot models --provider ollama
```

`models` muestra la [lista](#models-of-a-provider) que da el proveedor. `--search WORDS` deja algunos, `--model ID` dice si uno está en la lista, y `--json` la escribe para otros programas. `key check` y `models` solo contactan con un proveedor en la nube con `--allow-remote`. Envían la clave y ninguna pregunta.

**Modelos guardados**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` tiene `list`, `add`, `edit` y `delete`. Cambian también los [modelos guardados](#saved-models) de la aplicación.

| Opción | Qué hace |
| --- | --- |
| `--name NAME` | Para `add` y `edit`. Un nombre corto que eliges tú. |
| `--endpoint URL` | Para `add` y `edit`. La dirección de un servidor de este ordenador. |
| `--from SNAPSHOT` | Para `add`. Guarda el modelo de una instantánea. |
| `--id ID` | Para `edit`. Otro ID de modelo. |
| `--unset WORD` | Para `edit`. Quita el `name` o el `endpoint`. |
| `--provider NAME` | Para `list`. Solo los modelos de este proveedor. |
| `--json` | Para `list`. La escribe para otros programas. |

**Perfiles de ajustes**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` tiene `list`, `show`, `add`, `edit`, `copy` y `delete`. `add` y `edit` admiten las opciones de ajustes de una [instantánea](#capture-and-repeat-commands), desde `--system` hasta `--max-requests`. `edit` admite además `--name` para un nombre nuevo y `--unset` para un ajuste que vuelve a su valor predeterminado. `add` puede partir de una instantánea con `--from SNAPSHOT`, y `--with-system-prompt` toma también su prompt del sistema. `show` con `--provider` y `--model`, o con `--saved-model`, dice qué pediría una ejecución a ese modelo.

Si lees que no se puede leer `saved.json`, `modelshot saved reset` aparta el archivo y empieza una lista vacía.

### Comandos para diseñar estudios

Estos comandos te ayudan a planificar un estudio cuidadoso. Comprueban si los niveles de dificultad se comportan como estaba previsto, estiman cuántas preguntas necesitas y ponen a prueba la protección para los programas recibidos.

`calibrate` te ayuda a ver si el nivel 3 es de verdad más difícil que el nivel 1. Agrupa las puntuaciones de las preguntas nuevas por habilidad y nivel. Dale varias instantáneas del mismo modelo con los mismos ajustes y el mismo número de intentos. Una pregunta que aparece dos veces cuenta una sola vez.

```sh
modelshot calibrate latest
```

| Opción de `calibrate` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Qué calificaciones se usan: `deterministic`, `ai` o `human` |
| `--json` | Desactivado | Escribe la puntuación de cada pregunta para otros programas, sin su texto |

Un margen del 95 % aparece solo en un grupo con al menos 12 preguntas calificadas cuyas puntuaciones no son todas iguales. Si no, lees **95% interval unavailable**. Unas pocas instantáneas dicen poco sobre los niveles en general. Un benchmark con preguntas fijas no tiene preguntas nuevas, así que no hay nada que agrupar.

`power` te ayuda a decidir cuántas preguntas necesitas. Estima con qué frecuencia notaría una comparación un cambio real. Tú indicas lo que esperas:

| Opción de `power` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--pairs N` | Obligatorio | Número de preguntas repetidas, de 1 a 256 |
| `--discordance N` | Obligatorio | Parte de las preguntas que cambia en cualquiera de los dos sentidos, más de 0 y hasta 1 |
| `--effect N` | Obligatorio | Parte perdida menos parte ganada, o al revés. No puede ser mayor que la discordancia. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Aquí cambia el 30 % de 50 respuestas, y un sentido supera al otro en 15 puntos porcentuales. El resultado es 40,67 %. Un estudio de este tamaño pasaría por alto un cambio así más a menudo de lo que lo encontraría. Un efecto negativo da el mismo resultado que uno positivo. La estimación supone un intento por pregunta, correcto o incorrecto, y preguntas independientes.

`sandbox` no tiene opciones. Comprueba si este ordenador puede ejecutar programas en Rust escritos por un modelo en un contenedor aislado, que necesita Docker en Linux. Muestra el nombre de la imagen necesaria, que es el sistema preparado que hay dentro del contenedor. Modelshot no la descarga nunca por su cuenta. Si falta algo, el comando lo nombra y termina con el código de salida 1. Las ejecuciones sin `--execute-code` no la necesitan. Consulta [Ejecución de código](#code-execution).

## Cuando algo va mal

### La aplicación no se abre

Qué hacer si no aparece ninguna ventana, o si la aplicación se cierra al momento. Tus instantáneas guardadas no están afectadas.

Abre la aplicación desde una terminal y lee la última línea. Nombra lo que falta.

```sh
modelshot-desktop
```

Si tienes la aplicación como paquete, abre la terminal en su carpeta. En Linux escribe `./modelshot-desktop`, y en un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La línea empieza por `Modelshot desktop`. En Windows, la aplicación no muestra nada en la terminal, así que ejecuta `.\modelshot.exe init` en PowerShell. Eso muestra los mensajes sobre la carpeta de datos.

| La línea contiene | Qué hacer |
| --- | --- |
| **A graphical session is required.** | La terminal no tiene pantalla, por ejemplo en un ordenador remoto. Abre la aplicación desde el escritorio, o usa la [línea de comandos](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instala los paquetes de más abajo. |
| **MODELSHOT_HOME must be an absolute path** | La variable contiene una ruta corta como `work`. Escríbela entera, como `/home/ana/work`, o quita la variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | El sistema no indica ninguna carpeta personal. Define la variable. Consulta [Carpeta de datos](#data-folder). |
| **local storage error** | No se puede crear o leer la carpeta de datos. El resto de la línea da el motivo, como un permiso que falta o un disco lleno. |
| **Failed to open connection to X server** | La variable `DISPLAY` nombra una pantalla que no responde. Abre la aplicación desde una terminal de tu escritorio. |
| Otro texto con **winit** o **glutin** | El controlador gráfico o la sesión de escritorio tienen un problema. Actualiza el controlador. En Linux, instala también los paquetes de más abajo. |

En Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

En Windows, la aplicación necesita Direct3D 12. Si allí no aparece ninguna ventana, actualiza Windows y el controlador gráfico.

Si el sistema dice que el programa no se puede ejecutar, es posible que el paquete sea para otro procesador u otro sistema. Toma el que corresponde al tuyo. Los paquetes no están firmados por un editor verificado, así que tu sistema puede advertirte. Deja activada su protección, y no descartes nunca una advertencia de que la aplicación está dañada o es dañina. Compara el paquete con su suma de verificación en la [página de versiones publicadas](https://github.com/occarjlg6/modelshot/releases), o compila la aplicación desde el código fuente.

Si la ventana se abre pero tiene mal aspecto, con un texto demasiado grande o demasiado pequeño, pulsa Ctrl y `0`. Consulta [Tamaño del texto](#text-size). Para devolver todo el aspecto a su estado inicial, usa [Restablecer ajustes](#restore-defaults).

Si la ventana se abre con un mensaje, la aplicación funciona:

- **La instantánea fijada falta o ha cambiado, así que ahora no hay ninguna fijada. Elige una referencia en «Instantáneas».** El archivo se ha movido, eliminado o editado. Fija otra [referencia](#baseline).
- **No se ha podido leer preferences.json. Modelshot se ha iniciado con los valores predeterminados sin conexión.** Consulta [Preferencias dañadas](#damaged-preferences).
- **No se ha podido abrir**, y después el nombre de un archivo que has abierto junto con la aplicación. Consulta [Un archivo no se abre](#a-file-does-not-open).

### Una ejecución no empieza

Qué hacer si el botón para iniciar una ejecución sigue gris, o si aparece un mensaje en lugar de una ejecución. En los dos casos no se ha enviado ninguna pregunta y no se ha cobrado nada.

Si el botón principal está gris, la línea de debajo dice qué falta:

| Línea debajo del botón | Qué hacer |
| --- | --- |
| **Introduce un identificador de modelo para continuar.** | Escribe el [nombre](#model-identifier) exacto que usa el proveedor, o elígelo con **Cargar modelos**. |
| **Introduce un nombre de modelo para importar respuestas.** | Escribe el nombre del modelo que ha dado las respuestas. |
| **Corrige el problema de arriba para continuar.** | El motivo está en rojo en el formulario. |
| **Corrige el problema que se indica junto a este panel para continuar.** | El motivo está en rojo junto al panel. |
| **Faltan una clave de API y tu autorización.** | Introduce la [clave de API](#api-key) y marca la casilla para [autorizar la ejecución](#authorize-a-run). La línea solo nombra lo que falta. |
| **Corrige el intervalo para continuar.** | Escribe el [intervalo](#interval) como un número y una unidad, como `30m`. |
| **La referencia y el modelo deben ser los dos reales o los dos simulados.** | Una programación compara cada ejecución con la referencia. Elige un modelo del mismo tipo que la [referencia](#baseline), u otra referencia. |
| **Las importaciones de respuestas no se pueden programar. Elige otro proveedor.** | Este texto ocupa el lugar del botón. Una programación necesita un modelo que responda por sí solo. |

Si un texto en rojo nombra un valor, ese valor está fuera de sus límites, por ejemplo **La temperatura debe estar entre 0 y 2.** Escribe los decimales con un punto, como en `0.7`. Los campos opcionales pueden quedar vacíos. Los valores están en **Ajustes avanzados** o en la página anterior a la ejecución. Otros textos en rojo:

- Un texto que empieza por **La dirección del servidor debe ser http://** significa que la [dirección del servidor](#server-address) tiene una ruta como `/v1`, o que nombra otro ordenador. Escríbela como `http://127.0.0.1:8080`.
- **El prompt del sistema supera los 16 KiB.** Acorta el [prompt del sistema](#system-prompt). 16 KiB son unas 16.000 letras normales.
- **La semilla debe ser un número entero de 0 a 18446744073709551615.** También puedes dejar vacía la [semilla](#seed).
- **No es un identificador de modelo de Google Gemini. Escríbelo sin «models/» delante.** Escribe solo el nombre.
- **No se usan ni se guardan datos que contienen una credencial de proveedor** significa que tu clave de API está en una pregunta, un nombre o un prompt del sistema. Quítala de ahí.
- **No se puede generar una pregunta distinta** significa que con este número no se ha podido crear otra pregunta. Usa otra [semilla](#seed).

Si el mensaje es sobre la clave de API:

| Mensaje | Qué hacer |
| --- | --- |
| **Esto parece una clave de OpenRouter, no de OpenAI.** | Elige el proveedor al que pertenece la clave. |
| **Esta clave no está completa. Cópiala otra vez, sin espacios.** | Falta una parte de la clave, o se ha copiado algo más con ella. |
| **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** | El proveedor ha rechazado la clave. Mira en tu cuenta si todavía existe. |

Si no aparece la lista de modelos, puedes iniciar la ejecución de todos modos. **Cargar modelos** solo te ayuda a elegir un nombre, y en su lugar puedes escribir el nombre exacto.

| Mensaje | Qué hacer |
| --- | --- |
| **No hay respuesta en http://127.0.0.1:8080. Inicia el servidor o cambia su dirección en «Ajustes avanzados».** | El [servidor](#server-address) de este ordenador no está en marcha, o usa otro puerto. |
| **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.** | Comprueba tu conexión, y un cortafuegos o un proxy si los tienes. |
| **OpenAI está limitando las solicitudes. Espera un momento y vuelve a intentarlo.** | Espera, o escribe el nombre. |
| **OpenAI no permite consultar la lista de modelos con esta clave. Aun así, puedes escribir el ID exacto.** | La clave tiene permisos limitados. Puede que aun así funcione para una ejecución. |
| **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** | Desactiva la clave en los ajustes de ese servidor. |
| **La lista de Ollama está vacía. Aun así, puedes escribir un ID exacto.** | Allí no hay ningún modelo instalado. Instala uno antes. |

Si la clave no se puede recordar, sigue sirviendo hasta que cierras la aplicación. Así puedes iniciar la ejecución y mirar esto más tarde. El almacén de contraseñas es el programa de tu sistema que guarda las contraseñas. Consulta [Recordar una clave](#remember-a-key).

| Mensaje | Qué hacer |
| --- | --- |
| **Tu clave está guardada. El almacén de contraseñas está bloqueado.** | Elige **Desbloquear** e introduce la contraseña que te pide tu sistema, o escribe la clave para esta sesión. |
| **El almacén de contraseñas ha seguido bloqueado, así que la clave no se ha guardado.** | Marca otra vez la casilla e introduce la contraseña en la ventana de tu sistema. |
| **En este ordenador no responde ningún almacén de contraseñas, así que la clave no se ha guardado.** | En Linux, Modelshot necesita GNOME Keyring en tu sesión de escritorio. Sin él, introduce la clave cada vez que abras la aplicación. |
| **Tu almacén de contraseñas no tiene contraseña, así que guardaría la clave como texto legible. La clave no se ha guardado.** | Pon una contraseña al almacén en los ajustes de tu sistema y marca otra vez la casilla. |
| **No se ha podido leer tu clave guardada.** | Introduce otra vez la clave. |

Estos mensajes pueden aparecer después de elegir el botón:

- **No se ha podido iniciar un cliente HTTPS verificado.** Los certificados de tu sistema no se pueden usar, así que no es posible una conexión segura. Actualiza tu sistema.
- **Los archivos de este disco no se pueden bloquear, así que dos programas podrían cambiar el mismo a la vez.** Usa una [carpeta de datos](#data-folder) de un disco de este ordenador, no de un disco de red.
- **Ya hay una ejecución en curso.** Espera a que termine, o detenla.

Estos mensajes aparecen solo en una terminal:

- **remote access requires explicit --allow-remote** te pide permiso para enviar las preguntas y para pagar.
- **there is no key for OpenAI** y **OPENAI_API_KEY is set, but its text is too short to be a key** vienen con las maneras de dar una clave. Consulta [Comandos de claves y modelos](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** y el motivo significan que la variable contiene otra cosa. En ese caso no se usa ninguna otra clave. Corrige la variable o quítala.
- **select --provider explicitly for this model** significa que tu valor predeterminado es una simulación. Indica también el proveedor.
- **specify --model when switching providers** nombra la opción que tienes que añadir. **this snapshot was taken at** y una dirección te piden que digas con `--endpoint` si debe volver a responder el mismo servidor.
- **a simulation sends no requests** y una opción significan que tu modelo es una simulación, que no admite ajustes. Elige un modelo real, o quita esa opción. **reasoning-effort is unsupported by this provider** también te pide que la quites.
- **is the short name of a model you saved** te pide `--saved-model` en lugar de `--model`. Si te refieres a otro modelo que tiene exactamente este ID, añade también `--provider`. El mensaje nombra entonces el comando que lo guarda.
- **this name is taken by** y un archivo que termina en `.pending` significan que una ejecución anterior con este nombre se interrumpió, o que sigue en marcha. [Recupérala](#export-and-history-commands) y elimina ese archivo, o elige otro nombre.
- **cannot save a file in the folder** y el motivo aparecen a menudo antes de la primera solicitud, y después **Nothing was sent**. Libera espacio, o elige otra carpeta. Después de una solicitud, el mensaje dice qué se conserva y qué se ha perdido.
- **The judge answered, but its verdict could not be kept.** Ningún archivo lo ha admitido, y la solicitud puede haber costado dinero. **The last answer is lost** dice lo mismo de la última respuesta de una ejecución, y el comando que viene detrás guarda las respuestas anteriores a esa. **no answer of this run is kept** significa que no queda nada que guardar.
- **the output could not be written** y un motivo, como un disco lleno, significan que se ha cortado el texto para la pantalla o para tu archivo. Si el mensaje nombra una instantánea, esa está guardada. Si no nombra ninguna, no se ha creado ninguna instantánea.
- **the snapshot could not be saved in the file you named, so it is in your history** significa que no se ha perdido ninguna respuesta. El mensaje nombra el archivo.
- **the run ended early, because the file for its answers took no more** significa a menudo que el disco está lleno. Las respuestas que habían llegado están guardadas. Libera espacio y crea una nueva instantánea.
- **the snapshot is saved in** un archivo, **but the file with the answers of its run could not be moved away** significa que no falta nada. Elimina el archivo que termina en `.pending`.
- **the schedule ended after 1 of 3 runs** y un motivo aparecen cuando `watch` termina antes de tiempo. El mensaje nombra entonces el comando que continúa con las ejecuciones que quedan. Añade las demás opciones que habías puesto. Si se ha agotado el importe de `--stop-at`, no hay ningún comando así.

### Las solicitudes fallan

Qué significa que un proveedor o un servidor dé un error en lugar de una respuesta. Una solicitud que ha fallado deja una respuesta sin calificación, que no cuenta nunca como incorrecta.

Si no ha llegado completa ninguna respuesta, el mensaje empieza por **No se ha podido calificar ninguna respuesta.** y da el motivo del primer fallo:

| Motivo | Qué hacer |
| --- | --- |
| **El proveedor no ha aceptado la clave de API (HTTP 401).** | La clave es incorrecta o está revocada, o no puede usar este modelo. HTTP 403 y HTTP 400 API_KEY_INVALID significan lo mismo. Introduce otra [clave de API](#api-key). |
| **El servidor local pide una contraseña o una clave (HTTP 401).** | Desactiva eso en el servidor. Modelshot no envía ninguna clave a un servidor de este ordenador. |
| **El proveedor ha rechazado la solicitud por su límite de frecuencia.** | Es el código HTTP 429. Has enviado demasiadas solicitudes en poco tiempo, o se ha agotado la cuota o el saldo de tu cuenta. Espera, o mira tu cuenta. |
| **No se ha encontrado el modelo o la dirección (HTTP 404).** | Comprueba letra por letra el [identificador del modelo](#model-identifier). |
| **El proveedor ha devuelto un error (HTTP 500).** | Los números a partir de 500 indican un problema del proveedor. Vuelve a intentarlo más tarde. Si es un servidor de este ordenador, mira qué dice el propio servidor. 400 significa a menudo que el modelo no admite una opción, como la [temperatura](#temperature) o el [esfuerzo de razonamiento](#reasoning-effort). Deja vacía la opción. |
| **No se ha podido conectar con el proveedor.** | Comprueba tu conexión a internet. |
| **El servidor local no ha respondido.** | Inicia el servidor de este ordenador, y compara su puerto con la [dirección del servidor](#server-address). |
| **El modelo no ha respondido a tiempo.** | Aumenta el [Tiempo de espera](#timeout), o comprueba que el servidor no esté sobrecargado. |
| **Las respuestas se han cortado al llegar al límite de tokens de salida.** | Aumenta el [límite de tokens de salida](#output-token-cap). Un modelo que piensa antes de responder necesita más espacio. |
| **El proveedor ha comunicado una negativa en lugar de una respuesta.** | El modelo o un filtro se ha negado. Puede que otro modelo responda. |
| **Lo recibido no se ha podido leer como una respuesta.** | Comprueba que has elegido el proveedor adecuado para este servidor. |
| **El proveedor no ha confirmado que su respuesta estuviera completa.** | Lee las respuestas en **Respuestas**. El servidor las termina de una manera poco habitual. |
| **La respuesta repetía una credencial, así que se ha descartado.** | La respuesta contenía tu clave. Crea una clave nueva y revoca la antigua. |

Si solo han fallado algunas solicitudes, abre la instantánea, elige **Respuestas** y después **Sin calificar**. Junto a cada respuesta hay un estado, como **Tiempo agotado** o **Límite del proveedor**. [Estados de las respuestas](#response-statuses) los explica todos. **Sin calificar** muestra también las respuestas completas que esperan una [evaluación](#review-an-answer).

El número HTTP es un código que viene en la respuesta del servidor. Lo encuentras en **Metadatos de la respuesta**, debajo de una respuesta, después de la palabra `finish`, como en `HTTP 429`.

Modelshot desiste pronto para que un problema no cueste más. Las preguntas que quedan figuran entonces como **No enviada**. Una terminal dice además **Modelshot gave up after earlier failures**, cuántas solicitudes no se han enviado y por qué. Con `--stop-at`, una ejecución termina también cuando no se conoce el coste de su última solicitud, y la línea empieza por **The last request failed and its cost is not known** o **The provider did not report the whole cost of the last request**. Modelshot desiste:

- después de HTTP 401, 403 o 400 API_KEY_INVALID
- después de una respuesta que repite tu clave
- después del mismo fallo tres veces seguidas, si es **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** o **Error del proveedor**
- si el proveedor pide una espera de más de 30 segundos o más larga que tu tiempo de espera

Lo que ha llegado antes del fallo se queda en la instantánea. Resuelve el problema y crea una nueva instantánea, o [vuelve a comprobar](#recheck) la misma referencia. Con [Reintentos](#retries), una solicitud se repite sola después de un fallo breve, pero cada intento puede cobrarse.

> Una solicitud que ha agotado el tiempo de espera o se ha detenido puede cobrarse de todos modos. Mira la página de uso de tu proveedor antes de repetir una ejecución.

Si una ejecución ha terminado sin una instantánea:

- **La ejecución no se ha guardado como instantánea. Resuelve el problema y elige «Recuperar sin conexión» en «Instantáneas» para guardar las respuestas que se conservan.** La primera parte del mensaje nombra el problema, como un disco lleno, y dice si se ha perdido la última respuesta.
- **Se ha interrumpido una ejecución** en la página de instantáneas significa que la aplicación se cerró durante una ejecución. **Recuperar sin conexión** guarda las respuestas que llegaron y no envía nada. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si una programación termina antes de tiempo, el mensaje empieza por **La programación se ha detenido.** Las ejecuciones anteriores están guardadas.

| Motivo | Qué significa |
| --- | --- |
| **No se ha podido calificar ninguna respuesta.** | En la última ejecución no ha llegado completa ninguna respuesta. El motivo viene detrás y se explica en la tabla de arriba. Resuelve el problema e inicia otra vez la [programación](#schedule). |
| **La ejecución ha fallado o se ha detenido antes de tiempo.** | En la última ejecución han llegado algunas respuestas, pero Modelshot ha desistido antes del final. Abre su instantánea, resuelve el problema e inicia otra vez la programación. |
| **El gasto comunicado por el proveedor ha llegado al umbral de parada de la sesión.** | Se ha llegado al importe de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd). |
| **El proveedor no ha comunicado todo el coste de la última ejecución, así que la parada por gasto no puede funcionar.** | Faltaba un cargo, o hay otra cuenta que paga una parte. Mira el coste en tu cuenta antes de volver a empezar. |

Si lees **El marketplace no está disponible**, no se ha podido leer la lista de benchmarks. Viene de `api.modelshot.dev` y necesita una conexión a internet. La página da el motivo, como **Comprueba la conexión a internet y vuelve a intentarlo.** o **Ha recibido demasiadas solicitudes. Vuelve a intentarlo dentro de unos minutos.** Elige **Reintentar** cuando la causa haya desaparecido. Los benchmarks que has descargado antes funcionan sin conexión. Consulta [Página del marketplace](#marketplace-page).

### Un archivo no se abre

Qué significa el mensaje cuando Modelshot rechaza un archivo. Verifica cada archivo antes de mostrarlo, y el propio archivo queda como está.

Ninguna herramienta repara una instantánea dañada, así que ten una [copia de seguridad](#back-up-or-move-your-data).

El mensaje empieza por **No se ha podido abrir** y el nombre del archivo. En una terminal empieza por **cannot read** y da el motivo con menos palabras, como **The file was changed or damaged after it was saved.** Con una instantánea, la aplicación añade uno de estos:

| Mensaje | Qué significa y qué hacer |
| --- | --- |
| **Ese archivo no existe.** | Se ha movido, ha cambiado de nombre o se ha eliminado. Si la lista todavía lo muestra, elige **Reconstruir índice** en **Herramientas**. |
| **El SHA-256 de la instantánea no coincide.** | El contenido ha cambiado después de guardarlo, porque alguien lo ha editado o porque la copia está dañada. Copia otra vez el archivo desde su origen. |
| **Documento JSON no válido.** | El archivo está cortado, o no es una instantánea. |
| **JSON de la instantánea no válido** | Faltan partes del archivo o son desconocidas. Puede venir de una versión más reciente de Modelshot. |
| **Esquema o versión de las reglas de calificación no admitidos.** o **Versión del benchmark no admitida.** | Lo ha escrito una versión más reciente. Actualiza Modelshot. |
| **Datos guardados, casos de ejecución, configuración o puntuación incoherentes.** | Las partes del archivo no concuerdan entre sí. No te fíes de sus puntuaciones. |
| **Las preguntas guardadas no coinciden con las del generador.** | Las preguntas no son las que da esta semilla. No te fíes de sus puntuaciones. |
| **La instantánea supera el límite de 64 MiB.** | El archivo es demasiado grande para abrirlo. |
| **Error al leer o escribir la instantánea** | El disco o el sistema no ha permitido leerla. El resto de la línea da el motivo, como un permiso que falta. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | El archivo contiene una clave de API que usas en este ordenador. Puede que la hayan visto otras personas, así que revoca esa clave en su proveedor. |

Un archivo de tu carpeta `snapshots` que no supera la verificación aparece como **Instantánea no válida** en la página de instantáneas. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si sueltas un archivo sobre la ventana, puede aparecer uno de estos mensajes:

- **Espera a que termine esta ejecución y vuelve a soltar el archivo.** Hay una ejecución en curso.
- **Guarda o cancela esta evaluación y vuelve a soltar el archivo.** Está abierto el formulario **Evaluar respuesta**.

Con un archivo de una ejecución interrumpida:

- **Esta ejecución sigue en marcha. Espera a que termine o detenla.** Está en otra ventana o en una terminal.
- **Las respuestas de este archivo no se pueden leer.** Está dañado, o lo ha creado una versión más reciente de Modelshot. Actualiza Modelshot, o mueve el archivo a otro sitio.
- **Esta es una instantánea terminada, así que no hay nada que recuperar.** Ábrela como cualquier otra. En una terminal, `modelshot inspect` con su nombre la lee.
- **Esta ejecución ya no está a la espera.** Ha terminado, o ya la ha recuperado otra ventana.

Otro tipo de archivo es la hoja de respuestas. Es el archivo que rellenas para una [importación de respuestas](#manual-import). Junto a ella hay un segundo archivo con el mismo nombre y la terminación `.private.json`, que es el archivo privado de soluciones.

| Mensaje | Qué hacer |
| --- | --- |
| **Hace falta el archivo** y después un nombre que termina en `.private.json` | Falta el archivo privado de soluciones. Ponlo junto a la hoja, con el nombre completo de la hoja delante, como `sheet.json.private.json`. |
| **el archivo privado de soluciones que está junto a ella no se corresponden** | Los dos archivos vienen de hojas distintas. Usa la pareja que se guardó a la vez. |
| **debe tener 12 entradas, pero tiene 11** | Se ha quitado o añadido una entrada. Vuelve a poner las entradas originales. |
| **en la entrada 2 (replay-002) de la hoja de respuestas no coincide la pregunta, el prompt o el intento, o la respuesta supera los 32 KiB** | Vuelve a poner la pregunta de esta entrada y su lugar, o acorta la respuesta. |
| **campo desconocido** u otro texto con una línea y una columna | Hay un error de escritura en ese lugar, a menudo unas comillas o una coma que faltan. |

Si no puedes arreglar la hoja, prepara otra. La misma [semilla](#seed) y los mismos ajustes dan las mismas preguntas, así que puedes copiar en ella tus respuestas.

Cuando guardas un archivo, **ya existe. Elige otro nombre de archivo para conservar el original** o **El informe ya existe. Elige otro nombre de archivo.** significa que el nombre está ocupado. Modelshot no sustituye nunca un archivo existente por un resultado. **No se ha podido guardar el informe** va seguido del motivo.

### Dos instantáneas no se pueden comparar

Una comparación solo es justa si las dos instantáneas hicieron las mismas preguntas de la misma manera. Si no es así, Modelshot la rechaza y muestra qué es distinto.

La página dice entonces **Estas instantáneas no se pueden emparejar, porque no hicieron las mismas preguntas de la misma manera.** La tabla de debajo marca cada línea con **Igual** o **Diferente**:

| Línea | Qué tiene que coincidir |
| --- | --- |
| **Respuestas** | Las dos **Simuladas** o las dos **Reales** |
| **Benchmark** | El mismo benchmark y la misma versión, el tamaño, el nivel y las tareas adicionales |
| **Semilla de las repetidas** | El mismo número. Decide qué preguntas se hacen. |
| **Intentos** | El mismo número de intentos por pregunta |
| **Reglas de calificación** | La misma versión de las reglas que dan los puntos |

Qué hacer:

- Si lo distinto es **Respuestas**, elige dos instantáneas del mismo tipo. Una simulación no dice nada sobre un modelo real.
- Si es otra línea, abre la instantánea más antigua y elige [Volver a comprobar](#recheck). Se hacen otra vez las mismas preguntas, y la instantánea que obtienes se puede comparar.

El modelo y sus ajustes pueden ser distintos. Una comparación muestra esas diferencias en su pestaña **Análisis**, en **Ajustes distintos**. Consulta [Limitaciones de una comparación](#limits-of-a-comparison).

Si no hay ninguna tabla, uno de los archivos es de la primera versión de Modelshot. Un archivo así no tiene **Volver a comprobar**. Crea una nueva instantánea y úsala como referencia. Si los dos archivos son de la primera versión, la página dice **Abre «Exportar informe» para comparar sin conexión los dos ejemplos en formato antiguo.** El informe los compara. Consulta [Exportar un informe](#export-a-report). En una terminal, `modelshot compare` también los compara.

En un formulario, antes de una ejecución, puedes leer:

- **Una simulación no se puede comparar con una ejecución real.** Aun así puedes crear esta instantánea y leerla, pero no compararla con la [referencia](#baseline) fijada.
- **La referencia tiene respuestas reales. Una simulación no puede repetirla.** Elige un modelo real para esta programación.
- **La referencia es una simulación. Primero crea una instantánea con OpenAI y después prográmala.** El mensaje nombra el proveedor que has elegido. **Crear esa instantánea** abre el formulario con tu modelo.

Estos mensajes aparecen solo en una terminal:

- **incompatible runs: simulation and real results cannot be combined** significa que una de las dos es una simulación.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** tiene la misma causa y la misma solución que la tabla de arriba.
- **cannot compare different snapshot schemas** significa que una de las dos es de la primera versión.
- **no comparable replay answers. Regression check is inconclusive.** Las preguntas coinciden, pero ninguna pareja tiene dos calificaciones.
- **observed a lower replay task score.** Es el resultado que has pedido con `--fail-on-regression`, no un defecto.

### Un benchmark no se acepta

Qué corregir si Modelshot rechaza un benchmark que escribes, importas o descargas. Un benchmark es un conjunto de preguntas con sus respuestas esperadas.

Mientras escribes un benchmark, el [editor de benchmarks](#benchmark-editor) indica el problema junto al campo o la pregunta:

| Mensaje | Qué hacer |
| --- | --- |
| **Ponle un nombre al benchmark.** | Rellena el nombre. Necesita al menos una letra de la A a la Z o una cifra. |
| **Selecciona al menos una pregunta.** | Marca una pregunta de la lista, o escribe una. |
| **Un benchmark admite hasta 50 preguntas. Quita algunas.** | Reparte las preguntas entre dos benchmarks. |
| **Esto pregunta lo mismo que la pregunta 3.** | Cambia o quita una de las dos. |
| **Añade la respuesta correcta.** | La [calificación de la respuesta](#how-to-check-the-reply) necesita algo con lo que comparar. |
| **Esto no se puede calificar como respuesta corta. Escríbelo en una línea.** | La forma de calificar elegida lee una sola línea, y una respuesta que solo tiene signos puede coincidir con una respuesta vacía. Acorta la respuesta, o elige otra forma de calificar. |
| **Acorta la pregunta a 96 KiB.** | El texto es demasiado largo. Los límites son 8 KiB para la respuesta, 4 KiB para la explicación y 1 KiB para cada criterio. |
| **Escribe de 3 a 128 variantes de esta pregunta.** | Consulta [Variantes de una pregunta](#several-versions-of-a-question). |
| **Indica qué debe hacer una buena respuesta.** | Una pregunta que evalúa una persona o un modelo juez necesita de 1 a 12 criterios. |
| **Escribe la respuesta en JSON, como {"ciudad": "París"}.** | Usa de 1 a 12 campos con nombre entre llaves. |
| **Tu biblioteca ya tiene esta versión. Escribe otra.** | Sube el número. Consulta [Versión y créditos](#version-and-credits). |
| **Rellena los cuatro créditos, cada uno en una línea.** | La autoría, la licencia, la fuente y cómo has elegido las preguntas. |

Un KiB son 1024 letras normales. Las letras con acento y otros alfabetos ocupan más.

Con preguntas de una hoja de cálculo:

- **Guarda la hoja de cálculo como CSV y elige ese archivo, o copia sus dos columnas y pégalas en un benchmark nuevo.** Modelshot no lee directamente el archivo de un programa de hojas de cálculo. CSV es un formato de texto sencillo en el que pueden guardar los programas de hojas de cálculo.
- **Cada línea necesita una pregunta y su respuesta. Copia las dos columnas a la vez.** Ninguna línea de las que has pegado tiene las dos cosas.
- **Este archivo ocupa más de 1 MiB. Un benchmark admite hasta 50 preguntas, así que deja solo las filas de esas preguntas.**

Consulta [Preguntas de una hoja de cálculo](#questions-from-a-spreadsheet).

Con un archivo de benchmark, el mensaje nombra el archivo, y después vienen **benchmark no válido:** y el motivo. Estas palabras solo significan que el benchmark incumple una regla. Pide un archivo corregido a quien lo ha escrito, o corrígelo tú:

| Mensaje | Qué significa |
| --- | --- |
| **indica un nombre, una versión y de 1 a 50 familias** | Falta el nombre o la versión, tiene más de 64 signos o contiene signos que no son letras, cifras, `-`, `_` ni `.`, o el número de preguntas es incorrecto. Una familia es una pregunta con sus variantes. |
| **se esperaba el esquema 1 y un identificador único para cada pregunta** | Dos preguntas tienen el mismo ID, o el archivo lo ha escrito una versión más reciente de Modelshot. |
| **indica autoría, licencia, fuente y selección, cada una en una sola línea** | Un crédito está vacío o tiene un salto de línea. |
| **prompt duplicado, o campo vacío o demasiado grande** | Dos preguntas son iguales, un campo está vacío o un texto es demasiado largo. |
| **la dificultad debe ser 1, 2 o 3** y otros parecidos | El tema, la habilidad o el nivel de una pregunta falta o no está permitido, o no lo está el número de sus variantes. Un nivel es 1, 2 o 3. Todas las preguntas tienen una sola variante, o todas tienen de 3 a 128. |
| **BBEH requiere un manifiesto con versión** | El archivo tiene una pregunta que se califica como [respuesta corta](#how-to-check-the-reply), pero no tiene créditos. |
| **las preguntas evaluadas por criterios necesitan de 1 a 12 criterios explícitos** | Una pregunta para un juez no tiene criterios o tiene demasiados. |
| **json_fields espera un objeto con 1 a 12 campos con nombre** | La respuesta esperada no es una lista de valores con nombre. |
| **las variantes json_fields de una familia deben usar los mismos nombres de campo** | Las variantes de una pregunta tienen nombres de campo distintos en sus respuestas esperadas. |
| **no se admite contenido ejecutable en un archivo de benchmark** | Un benchmark solo puede contener texto, nunca un programa. |
| **el SHA-256 del archivo de benchmark de la comunidad no coincide** | El archivo ha cambiado después de guardarlo. Consigue otra vez el original. |
| **Supera el límite de 4 MiB** | El archivo es demasiado grande. Divídelo en dos benchmarks. |

Un texto como **campo desconocido**, **falta el campo** o **JSON no válido o tipo de campo inesperado** viene con una línea y una columna. Señala un error de escritura en el archivo. También se rechaza un archivo que contiene tu clave de API.

En tu biblioteca y en el marketplace:

- **Este archivo no se puede leer** señala en [tu biblioteca](#your-library) un benchmark que se ha dañado o ha cambiado. Impórtalo o descárgalo otra vez.
- **Este benchmark no se puede usar: es distinto del que hay en la lista. Actualiza la lista y vuelve a intentarlo.** El archivo ha cambiado después de leer la lista. Elige **Actualizar** en la [Página del marketplace](#marketplace-page).
- **3 benchmarks necesitan una versión más reciente de Modelshot.** No aparecen en la lista. Los demás funcionan como siempre.

Un benchmark aceptado tiene la forma correcta. Eso no significa que sus respuestas esperadas sean correctas, así que [prueba una respuesta](#try-an-answer) y mira una [vista previa](#preview-a-benchmark) antes de usarlo.
