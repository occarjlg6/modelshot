# Manual de Modelshot

Referencia de todas las pantallas, opciones y comandos de Modelshot. Para abrir la sección de un control en la aplicación, elige el signo de interrogación que tiene al lado o mantén pulsada la tecla Ctrl y haz clic en el control.

## Introducción

### Descripción general

Modelshot ejecuta un benchmark con un modelo de IA y guarda las preguntas, las respuestas y las puntuaciones en una instantánea. Vuelve a ejecutar el benchmark más adelante para comparar las dos instantáneas respuesta por respuesta.

Un modelo puede responder de forma distinta a la misma pregunta en dos ejecuciones, y un proveedor puede cambiar sin avisar un modelo que aloja. Las instantáneas guardan los datos necesarios para comparar ejecuciones.

1. **Crear una instantánea.** Elige un modelo y un benchmark. Modelshot envía las preguntas, califica las respuestas y lo guarda todo en un archivo. Consulta [Nueva instantánea](#new-snapshot).
2. **Volver a comprobar.** Modelshot repite las preguntas de la instantánea. La mayoría de los benchmarks añaden también preguntas nuevas del mismo tipo. Consulta [Volver a comprobar](#recheck).
3. **Comparar.** Cada respuesta que ha cambiado aparece junto a la anterior, con el motivo de su puntuación. Consulta [Página de resultados](#results-page).

Cada instantánea tiene como máximo dos puntuaciones. **Repetidas** corresponde a las preguntas que se repiten palabra por palabra, así que cada respuesta se puede emparejar con una anterior. **Nuevas** corresponde a preguntas nuevas del mismo tipo. Los benchmarks con preguntas fijas solo tienen la puntuación de las repetidas.

Limitaciones de los resultados:

- Una puntuación más baja no demuestra que el modelo haya cambiado. También pueden influir la variación aleatoria, los ajustes, las respuestas que faltan y los cambios en el servicio del proveedor. Consulta [Cómo interpretar los cambios de puntuación](#interpreting-score-changes).
- Una puntuación solo es válida para las preguntas de ese benchmark. No es una valoración general del modelo.

Puedes usar los benchmarks integrados, [crear los tuyos](#new-benchmark) o descargar uno del [Marketplace](#marketplace-page).

Los archivos se guardan en este ordenador. Las preguntas solo se envían al proveedor en la nube que autorices para una ejecución, o a un servidor local, que puede reenviarlas. Consulta [Datos enviados a los proveedores](#data-sent-to-providers) e [Información privada](#private-information).

Este manual describe la aplicación de escritorio. Las líneas que empiezan por «En la terminal» indican el comando equivalente. Consulta [Conceptos básicos de la línea de comandos](#command-line-basics).

### Inicio rápido

Crea dos instantáneas simuladas y compáralas. No hace falta cuenta, clave de API ni conexión de red, y no se cobra nada.

Mientras no haya ninguna instantánea guardada, la página **Instantáneas** muestra estas opciones:

| Opción | Resultado |
| --- | --- |
| **Hacer la visita guiada** | Muestra las pantallas principales con un ejemplo simulado. Al terminar la visita, el texto cambia a **Repetir la visita guiada**. Consulta [Visita guiada](#guided-tour). |
| **Nueva instantánea** | Abre el formulario de una instantánea. |
| **Abrir un archivo de instantánea…** | Abre un archivo existente. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Escribir tus propias preguntas** | Crea un benchmark. Consulta [Nuevo benchmark](#new-benchmark). |

Para crear y comparar dos instantáneas:

1. Elige **Nueva instantánea**. En una instalación nueva ya están seleccionados **Simulación**, **Todas correctas** y **Rápido**.
2. Elige **Crear instantánea**. El resultado muestra **Las 12 respuestas han obtenido la puntuación máxima**.
3. Elige **Volver a comprobar**, abre **Cambiar modelo**, selecciona **Algunas incorrectas** y elige **Crear instantánea**. Modelshot repite las preguntas, guarda una segunda instantánea y abre la comparación.
4. Consulta el resultado: **2 de 6 preguntas repetidas han bajado de puntuación**. La puntuación **Repetidas** ha bajado del 100,0 % al 66,7 % en las mismas preguntas. **Nuevas** muestra los mismos valores en preguntas distintas. **6/6 calificadas en cada ejecución** significa que no falta ninguna respuesta.
5. Consulta la **Prueba exacta**. El resultado es **No concluyente**, porque dos respuestas que han perdido puntos son muy pocas para descartar una variación aleatoria.
6. Elige **Ver 2 respuestas con cambios**. En cada una aparecen la pregunta, la respuesta esperada, las respuestas de **Antes** y **Después**, y **Motivo de la puntuación**. Pulsa la tecla de flecha abajo para pasar a la siguiente.
7. Elige **Análisis** para ver las puntuaciones de cada grupo de preguntas.

Estos valores son simulados y no miden un modelo real.

**Ejecutar ejemplo sin conexión**, en **Herramientas**, abre una comparación parecida sin crear instantáneas propias. Cada vez guarda dos archivos pequeños en la carpeta `examples` de tu [carpeta de datos](#data-folder). No aparecen en **Instantáneas**.

Para probar un modelo real, elige un [proveedor](#provider). Antes de que se envíe nada, una página de revisión muestra el número máximo de solicitudes. Las ejecuciones en la nube requieren además tu autorización, porque pueden cobrarse. Consulta [Revisar solicitudes](#review-requests).

En la terminal, `modelshot demo` crea el ejemplo y muestra la comparación.

### Visita guiada

Una introducción en ocho pasos a las partes principales de la aplicación, con un ejemplo simulado. No se envía ninguna solicitud ni se cobra nada.

Se puede iniciar desde:

- **Hacer la visita guiada**, en la página de bienvenida, en **Herramientas** o en [Ajustes](#settings-page).
- La misma entrada en la lista de [primeros pasos](#first-steps).
- La misma entrada en la [búsqueda](#search).

Cada paso enmarca una parte de la ventana y oscurece el resto. Al lado, una tarjeta la explica. La tarjeta tiene estos controles:

| Control | Tecla | Qué hace |
| --- | --- | --- |
| **Siguiente** | Flecha derecha o Intro | Pasa al paso siguiente. |
| **Anterior** | Flecha izquierda | Vuelve al paso anterior. El primer paso no tiene este botón. |
| **Terminar** | Flecha derecha o Intro | Termina la visita en el último paso. |
| La cruz, **Terminar la visita** | Esc | Termina la visita antes del último paso. |

**1 de 8** indica el paso actual. Durante la visita, los clics fuera de la tarjeta no tienen efecto. El signo de interrogación de la tarjeta, o la tecla F1, abre este manual.

Los pasos 1 a 4 explican una comparación: el resultado, las dos puntuaciones, la prueba exacta y el mapa de respuestas. El paso 5 abre una respuesta. El paso 6 muestra **Volver a comprobar**. Los pasos 7 y 8 muestran el formulario de una nueva instantánea y lo que indica antes de enviar nada.

Después de **Terminar** queda abierto el formulario de una nueva instantánea, con los datos que habías introducido. El ejemplo se cierra y se recuperan la instantánea y la [referencia](#baseline) que tenías. Si terminas la visita antes, vuelves a la página en la que estabas. Si no tenías nada abierto ni guardado, el ejemplo queda abierto para que puedas explorarlo.

La visita no crea instantáneas propias ni autoriza solicitudes a ningún modelo. Cada vez que empieza, guarda dos archivos pequeños en la carpeta `examples` de tu [carpeta de datos](#data-folder).

Si terminas la visita antes del último paso y tenías abierto el formulario de una comprobación, vuelves a la instantánea y no al formulario. La visita no se puede iniciar mientras esté en curso una ejecución iniciada por ti. Si sueltas un archivo en la ventana, la visita termina y el archivo se abre.

En la terminal no hay visita guiada. `modelshot demo` crea el mismo ejemplo simulado e indica qué ejecutar después.

### Primeros pasos

Una lista de cuatro tareas de introducción al principio de la página de instantáneas. Cada una se marca al completarla.

| Paso | Qué hace | Se completa cuando |
| --- | --- | --- |
| **Hacer la visita guiada** | Inicia la [visita guiada](#guided-tour). | Llegas al final y eliges **Terminar**. |
| **Crear una instantánea** | Nada. La lista solo aparece después de tu primera instantánea. | Hay una instantánea guardada. |
| **Volver a comprobarla** | Abre el formulario que repite la instantánea más reciente. No se envía ninguna pregunta hasta que inicies allí la ejecución. | Una instantánea guardada es una [comprobación](#recheck), también si procede de una programación o de la terminal. |
| **Escribir tus propias preguntas** | Abre la página de un [nuevo benchmark](#new-benchmark). | Guardas un benchmark escrito o modificado en la aplicación. |

Un texto como **2 de 4 hechos** cuenta los pasos completados. Siguen en la lista, pero ya no se pueden elegir. Un benchmark que solo has importado o descargado no cuenta como preguntas propias.

La lista aparece mientras tengas entre una y cinco instantáneas guardadas. Desaparece al completar los cuatro pasos o al guardar la sexta instantánea.

Para quitarla antes, elige **Ocultar**. Para volver a mostrarla, abre [Ajustes](#settings-page) y activa **Primeros pasos** en **Introducción**. [Restablecer ajustes](#restore-defaults) también la recupera. Ocultar la lista no cambia nada más.

En la terminal, los pasos equivalentes son `modelshot snapshot`, `modelshot recheck latest` y `modelshot benchmark new --out quiz.json`.

### Interfaz de Modelshot

La barra lateral abre las páginas de la aplicación. El área principal muestra la página actual, con el título y las acciones en la parte superior.

La barra lateral contiene, de arriba abajo:

| Elemento | Qué abre |
| --- | --- |
| **Nueva instantánea** | El formulario de una [nueva instantánea](#new-snapshot). |
| **Buscar…** | Una búsqueda única de páginas, opciones, instantáneas y respuestas. Consulta [Búsqueda](#search). |
| **Instantáneas** | Tus resultados guardados. Consulta [Página de instantáneas](#snapshots-page). |
| **Benchmarks** | Los conjuntos de preguntas. Consulta [Página de benchmarks](#benchmarks-page). |
| **Programación** | Repeticiones a intervalos fijos. **Activa** indica que hay una [programación](#active-schedule) definida. Una cuenta como **3/12** muestra las respuestas de su ejecución en curso. |
| **Marketplace** | Benchmarks compartidos por la comunidad. Consulta [Página del marketplace](#marketplace-page). |
| **Recientes** | Hasta siete de tus instantáneas más recientes, menos si la ventana es baja. |
| **Manual** | Este manual. Elígelo otra vez para cerrarlo. Consulta [Ayuda contextual](#contextual-help). |
| **Ajustes** | Tamaño del texto, colores y otras opciones. Consulta [Página de ajustes](#settings-page). |
| **Herramientas** | Un menú con archivos, la visita guiada y otras acciones. Consulta [Menú Herramientas](#tools-menu). |

Las flechas junto al nombre Modelshot sirven para ir [atrás y adelante](#back-and-forward) entre pantallas.

En **Recientes**, elige una instantánea para abrirla. La que está abierta aparece en primer lugar si es más antigua o si su archivo está en otra carpeta. Un marcador señala la [referencia](#baseline). El texto de la derecha es la antigüedad, como **ahora**, **5 min**, **3 h**, **2 d** para los días o **1 a** para los años. Deja el puntero sobre una línea para ver su benchmark, su proveedor y la hora exacta en UTC.

En una ventana estrecha, la barra lateral se reduce a una tira de iconos. Ocurre cuando a la ventana le quedan menos de 940 puntos de ancho, sin contar el manual si está abierto junto a la página. Un punto es una unidad que crece con el tamaño del texto, así que un texto más grande necesita una ventana más ancha. Deja el puntero sobre un icono para ver su nombre y sus teclas. Un punto de color indica una programación activa, y de las instantáneas recientes solo aparece la que está abierta. Cuando muestra los nombres, también puedes contraerla tú, con el botón junto al nombre Modelshot o con Ctrl y B. Consulta [Barra lateral](#sidebar).

Para ampliar o reducir toda la interfaz, mantén pulsada la tecla Ctrl y pulsa `+` o `-`. Consulta [Tamaño del texto](#text-size). En un Mac, pulsa Comando donde este manual diga Ctrl. Para otras teclas, consulta [Atajos de teclado](#keyboard-shortcuts).

Los mensajes aparecen siempre en el mismo lugar:

- Los problemas y los avisos aparecen encima de la página, y las confirmaciones en la esquina inferior derecha. Permanecen hasta que eliges la cruz, **Cerrar**, o haces otra cosa. Después de guardar un archivo, **Mostrar en su carpeta**, en la confirmación, abre la carpeta que lo contiene.
- Si no se pueden leer tus preferencias al iniciar la aplicación, un aviso ofrece **Conservar archivo antiguo y restablecer valores**. Consulta [Preferencias dañadas](#damaged-preferences).

Una ejecución iniciada por ti ocupa el lugar de la página. Hasta que termina, en la barra lateral solo funcionan **Manual** y el botón que la contrae, y la mayoría de los atajos tampoco están disponibles. Consulta [Progreso de la ejecución](#run-progress). Una ejecución programada se realiza en segundo plano y no cambia la página en la que estás.

En la terminal, `modelshot --help` muestra la lista de comandos. Leen y escriben los mismos archivos que la aplicación.

### Atrás y adelante

Vuelve a la pantalla anterior o avanza de nuevo a la siguiente. Los resultados se abren en la misma pestaña, con el mismo filtro y la misma respuesta, y un formulario conserva lo que habías escrito.

| Medio | Atrás | Adelante |
| --- | --- | --- |
| Flechas junto al nombre Modelshot | Flecha izquierda | Flecha derecha |
| Teclas | Alt y flecha izquierda | Alt y flecha derecha |
| Ratón con botones laterales | Botón lateral trasero | Botón lateral delantero |

En un Mac, pulsa Comando en lugar de Alt. Mientras escribes en un campo, estas teclas mueven el cursor. Los botones del ratón y las flechas siguen funcionando, igual que las teclas Atrás y Adelante que tienen algunos teclados.

- Cada página, instantánea, benchmark, pestaña o sección del manual es un paso. Un filtro, una respuesta o una búsqueda no lo son.
- Volver atrás nunca inicia ni repite una ejecución, ni recupera un permiso. Un formulario que vuelve a aparecer necesita de nuevo sus permisos, y la revisión previa a una ejecución no es un paso.
- Un borrador de benchmark con cambios permanece hasta que lo guardas o lo descartas.
- Sobre el manual, junto a una página o encima de ella, los botones laterales llevan a la sección anterior y a la siguiente del manual, también durante una ejecución. Junto a una página, cuando ya no queda sección en ese sentido, cambian de página, salvo durante una ejecución.
- En los demás casos no ocurre nada durante una ejecución iniciada por ti ni mientras estén abiertos un cuadro de diálogo, la búsqueda, la visita guiada o el formulario **Evaluar respuesta**. Un menú o un panel pequeño abierto, como el de **Exportar informe**, se cierra.
- Se conservan los últimos 50 pasos hasta que cierras la aplicación.

En la terminal no hay páginas ni ningún comando para esto.

### Búsqueda

Busca páginas, ajustes, instantáneas, modelos, benchmarks y respuestas. Escribe unas letras y pulsa Intro para abrir el resultado seleccionado.

Elige **Buscar…** en la barra lateral, o pulsa Ctrl y K, o Ctrl y F. En un Mac, pulsa Comando en lugar de Ctrl. Sobre la página se abre una lista con un campo de texto. Con el campo vacío, muestra las páginas, todas las instantáneas guardadas, las acciones más comunes, los temas de color y la barra lateral. Al escribir, solo quedan las coincidencias, y los nombres que contienen tus palabras aparecen primero.

| Grupo | Qué contiene |
| --- | --- |
| **Ir a** | Todas las páginas, una comparación y este manual. |
| **Ajustes** | Las opciones de una instantánea, de una programación y de la página de ajustes. Con una instantánea abierta, también **Volver a comprobar**, **Compartir**, **Exportar informe** y las partes de su resultado. |
| **Instantáneas guardadas** | Todas las instantáneas de la página **Instantáneas**, primero las más recientes, con su benchmark, su proveedor y su antigüedad. |
| **Modelos guardados** | Los modelos de tu lista. Consulta [Modelos guardados](#saved-models). |
| **Perfiles de ajustes** | Tus grupos de opciones guardados. Consulta [Perfiles de ajustes](#settings-profiles). |
| **Benchmarks** | Los integrados y los de tu biblioteca. |
| **Acciones** | Operaciones como **Nuevo benchmark**, **Abrir instantánea…** y **Reconstruir índice**. |
| **Apariencia** | **Tema claro**, **Tema oscuro** y **Tema del sistema**, que cambian los colores al momento, y **Contraer barra lateral** o **Expandir barra lateral**. |
| **En el manual** | Hasta cinco secciones de este manual que contienen el texto buscado. También puedes escribir una pregunta completa. Escribe al menos tres letras. |
| **Respuestas de la instantánea abierta** | Hasta 50 respuestas que contienen tus palabras. Escribe al menos dos letras. |

Escribe parte de un nombre. Si escribes varias palabras, todas deben aparecer en el nombre o en el texto gris que tiene al lado. Los ajustes y la página **Programación** también se encuentran con palabras relacionadas: «dinero» encuentra **Detener al llegar a este coste comunicado (USD)**. **No hay coincidencias.** significa que ninguna línea contiene todas tus palabras.

Al elegir una línea:

- Si es una página o una instantánea, se abre. Si es una acción, se ejecuta como si la hubieras elegido en su menú.
- Si es un ajuste, se abre su página en el lugar donde está, y el ajuste aparece resaltado un momento. El valor no cambia.
- Si es un ajuste que no se aplica, un texto gris indica el motivo, como **No se envían solicitudes con «Simulación (sin conexión)».** Al elegirlo se muestra la opción que tendrías que cambiar primero.
- Si es una respuesta, se abre con tus palabras resaltadas.

La búsqueda de respuestas incluye las preguntas, las respuestas esperadas y las respuestas del modelo de la última instantánea que has abierto. En una comparación incluye también lo que respondió la ejecución anterior a las preguntas comunes a las dos. No incluye las respuestas de otras instantáneas guardadas.

Las teclas de flecha arriba y abajo mueven la selección, e Intro elige la línea seleccionada. Esc, o un clic fuera de la lista, la cierra sin hacer nada.

La búsqueda funciona solo en este ordenador. Nunca envía una pregunta a un modelo ni autoriza una ejecución. No se abre mientras esté en curso una ejecución iniciada por ti ni mientras haya otro cuadro de diálogo abierto. Para buscar solo en este manual, usa su campo **Buscar en el manual**.

En la terminal, `modelshot find SNAPSHOT WORDS` busca en las respuestas de una instantánea, `modelshot history --search WORDS` en las instantáneas, `modelshot benchmark list --search WORDS` en los benchmarks y `modelshot manual WORDS` en este manual.

### Ayuda contextual

Cada control documentado en este manual enlaza con su sección. Abrir la ayuda no activa el control.

Hay tres formas de abrirla:

- Elige el signo de interrogación que hay junto a una opción o un título. Se abre la sección que lo explica. Deja el puntero sobre el signo para leer un resumen.
- Mantén pulsada un momento la tecla Ctrl, o Comando en un Mac. Se enmarcan todos los elementos de la pantalla que tienen sección, y una etiqueta como **Manual: Proveedor** indica la del elemento que hay bajo el puntero. Sin soltar la tecla, haz clic para abrirla. El control no se activa, así que puedes consultar **Crear instantánea** sin iniciar una ejecución.
- Pulsa F1. Se abre la sección del control que tiene el foco del teclado, o la de la página. La tecla Tab pasa el foco de un control al siguiente, y un contorno indica dónde está.

En una ventana ancha, a partir de unos 1160 puntos, el manual se abre junto a la página y puedes seguir trabajando en ella. En una más estrecha queda encima de la página. Haz clic fuera de él para cerrarlo. En los dos casos, el formulario conserva todo lo que has escrito o elegido. Un punto es una unidad que crece con el tamaño del texto.

Para leer el manual completo, elige **Manual** en la barra lateral. Se abre por el principio, o por la última sección que abriste, y ocupa el lugar de la página, con el contenido a la izquierda. Durante una ejecución iniciada por ti, se abre junto a ella. Al cerrarlo, la página vuelve tal como estaba.

| Control del manual | Qué hace |
| --- | --- |
| **Buscar en el manual** | Encuentra las secciones que contienen todas tus palabras. También puedes escribir una pregunta o pegar un mensaje de la aplicación. Intro abre la mejor coincidencia. |
| **Contenido** | Muestra la lista de todas las secciones. |
| **Atrás** | Vuelve a la sección anterior. Aparece después de seguir un enlace. |
| **Leer manual completo** | Muestra el manual a página completa. |
| **Leer junto a la página** | Vuelve a mostrarlo en un panel junto a la página. |
| **Guardar como PDF…** | Guarda todo el manual en un archivo para imprimirlo o compartirlo. |
| **Cerrar manual** | Lo cierra. Esc hace lo mismo, y también F1 si el manual tapa la página. |

**Leer manual completo** y **Guardar como PDF…** no están disponibles mientras hay una ejecución en curso ni mientras el manual está encima de un panel como **Evaluar respuesta**.

El manual forma parte de la aplicación, así que funciona sin conexión. Los enlaces a sitios web no se abren. Modelshot copia la dirección para que la pegues en el navegador.

Para consultar términos, abre el [Glosario](#glossary). Para los errores, consulta [Solución de problemas](#troubleshooting).

En la terminal, `--help` después de un comando explica sus opciones, y `modelshot manual WORDS` muestra una sección de este manual.

### Cerrar Modelshot

Modelshot pide confirmación si al cerrarlo termina una ejecución o una programación, o se pierde un benchmark o una evaluación sin guardar, o una publicación, una valoración o un aviso sin enviar. En los demás casos se cierra inmediatamente.

El cuadro de diálogo **¿Cerrar Modelshot?** indica todo lo que terminaría o se perdería.

- **Mantener abierto** vuelve a la página en la que estabas, sin cambios. Esc hace lo mismo.
- **Cerrar** descarta lo que indica el cuadro de diálogo y cierra la ventana. Cerrar la ventana por segunda vez hace lo mismo, cuando la pregunta lleva ya dos segundos y medio en la pantalla. No valen como respuesta un doble clic en la cruz ni una tecla que se mantiene pulsada.

En un Mac, **Salir** y Comando con Q cierran Modelshot sin esta pregunta, y también cerrar la sesión. Un benchmark sin guardar vuelve a abrirse la próxima vez que inicies Modelshot sin un archivo, y las respuestas que había recibido una ejecución se pueden [recuperar](#interrupted-damaged-and-duplicate-files). Lo demás se pierde.

**Una programación activa.** Una programación solo funciona mientras Modelshot está abierto. El cuadro de diálogo indica cuánto queda, por ejemplo **Al cerrar termina la programación. Quedan 7 ejecuciones.** Las instantáneas que ya ha creado se conservan. Para continuar otro día, vuelve a definir la [programación](#schedule).

**Una ejecución en curso.** El cuadro de diálogo dice **Al cerrar se detiene la ejecución. Las respuestas que han llegado se guardan.** Si la ejecución es de una programación, dice **Al cerrar terminan la programación y su ejecución en curso.** Después de **Cerrar**, el cuadro cambia a **Cerrando Modelshot**, y la ventana se cierra automáticamente cuando la solicitud en curso ha terminado y su respuesta está guardada. Mientras tanto:

- **Mantener abierto** deja la ventana abierta, pero la ejecución y la programación ya han terminado.
- **Cerrar ahora** no espera esa respuesta. Úsalo si un servidor no responde. Las respuestas anteriores se pueden recuperar la próxima vez que abras la aplicación. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si no se pueden guardar las respuestas, la ventana sigue abierta e indica el motivo.

**Una evaluación sin guardar.** El cuadro de diálogo dice **Tu evaluación de una respuesta todavía no está guardada.** Para guardarla, elige **Mantener abierto** y termina la [evaluación](#review-an-answer).

**Un benchmark sin guardar.** El cuadro de diálogo indica cuál, por ejemplo **Tu benchmark «Capitales» todavía no está guardado.** Esto incluye el texto de la página [Importar desde una hoja de cálculo](#import-from-a-spreadsheet) que no hayas añadido. Para guardarlo, elige **Mantener abierto** y abre **Benchmarks**, donde el borrador sigue abierto.

**Una publicación sin enviar.** El cuadro de diálogo dice **Tienes una publicación sin enviar.** Para enviarla, elige **Mantener abierto** y vuelve a [Publicar benchmark](#publish-a-benchmark), donde el formulario está como lo dejaste. Con **Cerrar** se pierde lo que habías escrito allí. El benchmark se conserva en tu biblioteca.

**Una valoración o un aviso sin enviar.** El cuadro de diálogo dice **Tienes una valoración sin enviar.** o **Tienes un aviso sin enviar.** La página de ese benchmark en el marketplace conserva el texto hasta que se cierra la ventana. Lo mismo ocurre con un motivo que un [moderador](#moderation-page) no ha enviado.

> Si cierras la ventana durante una ejecución con un proveedor en la nube, una solicitud ya enviada puede terminar de todos modos y costar dinero.

Qué se conserva y qué se pierde:

- Se conservan las instantáneas, los benchmarks guardados, los ajustes, el tamaño del texto y la [referencia](#baseline) fijada.
- Se pierde lo que has escrito en el formulario de una instantánea, salvo las opciones principales si las has guardado con [Guardar como predeterminado](#save-defaults).
- Los permisos de ejecución terminan siempre. También se pierde una clave de API que no hayas guardado con [Guardar una clave](#remember-a-key).

Si el ordenador o la aplicación se detienen durante una ejecución sin cerrarse correctamente, se conservan las respuestas que hubieran llegado de un proveedor o de un servidor local. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

En la terminal, Ctrl y C terminan una ejecución después de la solicitud en curso y guardan las respuestas. Si las pulsas dos veces, el comando termina inmediatamente, y la última línea indica qué se ha conservado.

### Glosario

Definiciones de los términos que se usan en la aplicación y en este manual. Los que tienen enlace cuentan con su propia sección.

| Término | Definición |
| --- | --- |
| Archivo de recuperación | Las respuestas guardadas de una ejecución sin terminar. |
| [Benchmark](#benchmarks-page) | Un conjunto de preguntas con respuestas esperadas. |
| [Biblioteca](#your-library) | Los benchmarks guardados en este ordenador. |
| Calificada, sin calificar | Con puntuación o sin ella. |
| [Calificar](#grading) | Dar puntos a una respuesta. |
| [Carpeta de datos](#data-folder) | La carpeta con todo lo que guarda Modelshot. |
| Categoría, habilidad | Etiquetas que agrupan las preguntas en los resultados. |
| [Cobertura](#graded-coverage) | Cuántas de las respuestas previstas están calificadas. |
| [Comprobación](#recheck) | Una repetición de una instantánea anterior. |
| Criterio | Una regla de la calificación, que vale un punto. |
| [Criterios de evaluación](#grading-method) | Las reglas para calificar una respuesta (rúbrica). |
| Ejecución | Una pasada por las preguntas. |
| [Endpoint](#server-address) | La dirección a la que se envían las solicitudes. |
| [Esfuerzo de razonamiento](#reasoning-effort) | Cuánto razonan algunos modelos antes de responder. |
| [Estado](#response-statuses) | Lo que ha ocurrido con una solicitud. |
| [Evaluación](#review-an-answer) | La calificación que das a una respuesta. |
| [Evaluación humana](#review-an-answer) | Una calificación dada por una persona. |
| [Familia](#question-versions) | Una pregunta en una o más variantes. |
| Fijar | Convertir una instantánea en la referencia. |
| Grupo | Las repetidas o las nuevas. |
| [Índice](#rebuild-index) | Una lista de tus instantáneas que se puede reconstruir. |
| Instantánea | Una ejecución guardada con sus calificaciones. |
| [Intento](#attempts-per-task) | Una de varias respuestas a una misma pregunta. |
| [Intervalo](#interval) | El tiempo entre ejecuciones programadas. |
| [Intervalo del 95 %](#interpreting-score-changes) | Un rango estimado para un cambio. |
| [Marketplace](#marketplace-page) | Un sitio web de benchmarks compartidos. |
| [Modelo guardado](#saved-models) | Un modelo de tu propia lista. |
| [Modelo juez](#ai-judge) | Un modelo que califica respuestas abiertas. |
| [Nivel](#difficulty) | La dificultad prevista, de 1 a 3. |
| [Nuevas](#fresh-score) | Preguntas nuevas del mismo tipo. |
| [Perfil de ajustes](#settings-profiles) | Un grupo de opciones guardado. |
| Pregunta | Lo que se pide al modelo, con sus reglas de calificación. |
| [Programación](#schedule) | Comprobaciones a intervalos fijos. |
| [Proveedor](#provider) | Lo que ejecuta el modelo. |
| [Prueba exacta, p](#interpreting-score-changes) | La probabilidad de que el azar dé un reparto al menos tan desigual. |
| Puntuación | La proporción media de puntos obtenidos. |
| Puntuación máxima | Todos los puntos obtenidos. |
| Punto | Una unidad de longitud que crece con el tamaño del texto. |
| [Recuperada](#simulated-and-partial-tags) | Guardada a partir de una ejecución interrumpida. |
| [Referencia](#baseline) | La instantánea con la que se comparan las demás. |
| [Repetidas](#replay-score) | Preguntas que se repiten palabra por palabra. |
| [Respuesta esperada](#evidence-for-one-answer) | La respuesta conocida, también llamada solución. |
| [Semilla](#seed) | El número que determina las preguntas generadas. |
| Servidor local | Un programa de este ordenador que ejecuta modelos. |
| [Simulada](#simulated-and-partial-tags) | Con respuestas predefinidas, sin un modelo real. |
| [Solo formato](#right-answers-in-the-wrong-format) | Contenido correcto en un formato incorrecto. |
| [Tamaño predefinido](#benchmark-size) | Un tamaño integrado, como **Rápido**. |
| Última | La instantánea que se compara con la referencia. |
| [Variante](#question-versions) | Una versión de una pregunta dentro de una familia. |
| [Volver a calificar](#regrade-offline) | Calificar de nuevo respuestas guardadas. |

## Instantáneas guardadas

### Página de instantáneas

Muestra todas las instantáneas guardadas en este ordenador, primero las más recientes, con las puntuaciones de las repetidas y de las nuevas. Selecciona una fila para abrir la instantánea.

Si no hay instantáneas guardadas, en su lugar aparece una página de bienvenida. Consulta [Inicio rápido](#quickstart).

En la parte superior de la página:

| Control | Qué hace |
| --- | --- |
| **3 en este ordenador** | Indica cuántas hay en la lista. Deja el puntero encima para ver la carpeta. |
| **Buscar instantáneas** | Busca tu texto en los nombres de los modelos, los proveedores y los benchmarks. Si no hay coincidencias, **Borrar búsqueda** restablece la lista. |
| El icono de la carpeta | Abre un archivo de cualquier carpeta. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Comparar** | Muestra dos instantáneas una junto a otra. Consulta [Comparar dos instantáneas](#compare-two-snapshots). |
| **Nueva instantánea** | Abre el formulario de una instantánea. El botón solo aparece aquí mientras la barra lateral muestra iconos. |

A continuación aparecen los avisos sobre [archivos sin terminar o dañados](#interrupted-damaged-and-duplicate-files), la lista de [primeros pasos](#first-steps), el [historial de puntuaciones](#score-history) y las filas. Las filas se agrupan en **Últimas 24 horas**, **Últimos 7 días**, **Últimos 30 días** y **Anteriores**. La [referencia](#baseline), la instantánea con la que se comparan las demás, tiene su propio grupo al principio. Se llama **Referencia, de otra carpeta** si su archivo no está entre los guardados, y **Referencia, su archivo ya no está aquí** si el archivo ha desaparecido.

Cada fila muestra:

- Un símbolo para el origen de las respuestas. Dos letras representan un proveedor, como **An** para Anthropic u **Ol** para Ollama. Un ordenador representa cualquier otro servidor de este ordenador, un matraz una simulación y una hoja las respuestas importadas.
- El nombre del modelo, con las etiquetas **Simulada**, **Parcial** o **Recuperada** cuando corresponden. Consulta [Etiquetas «Simulada» y «Parcial»](#simulated-and-partial-tags).
- El benchmark, el proveedor y la antigüedad, o la fecha a partir de 30 días. Deja el puntero encima para ver la hora exacta en UTC, que puede ser distinta de tu hora local.
- Las puntuaciones **Repetidas** y **Nuevas**. En una ventana ancha, una barra pequeña muestra la misma puntuación. El texto **6/6 calificadas** cuenta las respuestas en las que se basa. Si faltan respuestas, la cuenta aparece primero, como **4/6 calificadas**, y debajo la puntuación de esas. Una raya significa que la instantánea no tiene preguntas de ese grupo.

Al final de cada fila, el marcador fija la instantánea como referencia, y el marcador relleno deja de fijarla. Si hay una referencia, las demás filas tienen también las dos flechas, **Comparar con la referencia**.

La aplicación no elimina instantáneas. Para quitar una, ábrela, elige **Detalles** y consulta su ruta junto a **Archivo**. Elimina ese archivo y desaparecerá de la lista.

> Modelshot no puede recuperar un archivo eliminado. Conserva una copia si puedes volver a necesitarlo.

En la terminal, `modelshot history` muestra la lista de instantáneas y `modelshot inspect SNAPSHOT` muestra una.

### Abrir un archivo de instantánea

Abre un archivo de instantánea de cualquier carpeta, como una copia de seguridad o un archivo de otra persona. El archivo se lee y no se modifica.

Puedes abrir un archivo de estas formas:

- **Abrir instantánea…** en **Herramientas**, o Ctrl y O. En un Mac, pulsa Comando y O.
- El icono de la carpeta en la [página de instantáneas](#snapshots-page), o **Abrir un archivo de instantánea…** en la página de bienvenida.
- Soltar el archivo en la ventana. Si sueltas varios, solo se abre el primero. En una sesión de Wayland, en Linux, la ventana no recibe los archivos que sueltas.
- Iniciar la aplicación con la ruta del archivo, como en esta línea para una terminal.

```sh
modelshot-desktop before.modelshot
```

El selector de archivos empieza en tu carpeta `snapshots` y muestra archivos de todo tipo. Los archivos de instantánea suelen terminar en `.modelshot`. Un archivo que termina en `.modelshot-pack` es un benchmark, no una instantánea. Puedes elegirlo o soltarlo del mismo modo, y se abre en la página **Benchmarks**. Consulta [Importar un benchmark](#import-a-benchmark).

Antes de mostrar nada, Modelshot verifica que el archivo esté completo y vuelve a calcular las puntuaciones automáticas a partir de las respuestas guardadas. No se envía nada ni se ejecuta ningún programa que contenga el archivo. Si falla alguna verificación, un mensaje encima de la página indica el motivo, y lo que tenías abierto sigue abierto. El tamaño máximo es de 64 MiB. Consulta [El archivo no se abre](#a-file-does-not-open).

Si la verificación es correcta, el archivo está completo y sus puntuaciones corresponden a sus respuestas. Eso no demuestra quién creó el archivo ni que un modelo diera realmente esas respuestas.

La instantánea se abre en **Esta instantánea**. Si usas el selector de archivos mientras hay una comparación en la pantalla, el archivo pasa a ser la instantánea posterior de esa comparación.

El archivo se queda donde está y no se añade a la lista de **Instantáneas**. Para incluirlo, cópialo en la carpeta `snapshots` de tu [carpeta de datos](#data-folder), con un nombre que no esté en uso y que termine en `.modelshot`.

No puedes soltar un archivo mientras esté en curso una ejecución iniciada por ti ni mientras haya una [evaluación](#review-an-answer) abierta. En ese caso, un mensaje te pide que vuelvas a soltarlo más tarde. Una ejecución programada no lo impide.

Los archivos de la primera versión de Modelshot se abren en una vista más sencilla. Se pueden leer y exportar, pero no volver a comprobar.

En la terminal, `modelshot inspect FILE` muestra un archivo. También puedes indicar una instantánea con los primeros caracteres de su ID, con `latest` o con `baseline`.

### Historial de puntuaciones

Muestra la evolución de las puntuaciones de las instantáneas comparables. El gráfico aparece en la página de instantáneas cuando se pueden comparar al menos dos instantáneas completas.

El título indica el modelo y una cuenta como **2 instantáneas comparables**. La línea continua con puntos rellenos es **Repetidas**, la puntuación de las preguntas repetidas. La línea discontinua con puntos huecos es **Nuevas**, la puntuación de las preguntas nuevas. El último valor de cada una está a la derecha. Un benchmark que repite todas sus preguntas no tiene la línea de las nuevas. Donde las dos puntuaciones son casi iguales, el punto hueco se convierte en un anillo alrededor del relleno.

La escala va del 0 % al 100 %. Las fechas de abajo son las de la primera y la última ejecución, en UTC.

Deja el puntero sobre un punto para ver las puntuaciones, cuántas respuestas están calificadas y la hora. Elige el punto para abrir esa instantánea. Un halo claro señala la que está abierta. El gráfico requiere un puntero. Con el teclado, abre las mismas instantáneas desde la lista de abajo.

Las instantáneas son comparables cuando coinciden el proveedor, el modelo, sus ajustes, el benchmark, las preguntas repetidas, el número de intentos y las reglas de calificación. Un cambio en cualquiera de ellos inicia una serie nueva, incluso en el tiempo de espera o en el límite de solicitudes. Un cambio en **Detener al llegar a este coste comunicado (USD)** no la inicia.

El gráfico no incluye:

- Instantáneas parciales o recuperadas, porque las respuestas que faltan podrían mover la línea.
- Instantáneas creadas por una [evaluación](#review-an-answer), por un [modelo juez](#ai-judge) o al [volver a calificar](#regrade-offline).
- Archivos de la primera versión de Modelshot.

El gráfico corresponde a la instantánea más reciente que no quede excluida. Si es la primera de su tipo, no aparece ningún gráfico, aunque otras más antiguas formen una serie. Para continuar una serie, [vuelve a comprobar](#recheck) con los mismos ajustes.

Los puntos están a la misma distancia, en el orden de las ejecuciones. La distancia entre dos puntos no indica cuánto tiempo ha pasado. Una línea que baja no demuestra que el modelo haya cambiado.

En la terminal, `modelshot trend` muestra las ejecuciones comparables con la instantánea más reciente, con las dos puntuaciones y los cambios de una ejecución a otra. `modelshot trend SNAPSHOT` hace lo mismo con otra instantánea.

### Referencia

La instantánea con la que se comparan las demás. Solo hay una referencia fijada a la vez, y fijarla no modifica el archivo.

Elige una instantánea completa, sin la etiqueta **Parcial**, del modelo que quieres seguir. Conserva la misma mientras quieras medir respecto al mismo punto.

Fijar una instantánea es convertirla en la referencia. Puedes hacerlo con:

- El marcador de una fila de la [página de instantáneas](#snapshots-page), o el de la parte superior de una instantánea abierta.
- La lista **Referencia** en el título de una comparación. Consulta [Comparar dos instantáneas](#compare-two-snapshots).
- La opción **Instantánea que repetir** de la página [Programación](#schedule). Ofrece las 12 instantáneas más recientes, y **Elegir archivo…** permite usar una de cualquier carpeta. Si ya hay una referencia, **Elegir otra** muestra esta lista y **Mantener la actual** la conserva.
- Una [comprobación](#recheck). La instantánea de **Preguntas que repetir** pasa a ser la referencia cuando se guarda la ejecución nueva, también si la has detenido antes de tiempo. Si sales del formulario sin ejecutar nada, se recupera la referencia anterior.

Un marcador relleno señala la referencia. Para dejar de fijarla, elige el marcador relleno de su fila en **Instantáneas**. El mismo símbolo en la parte superior de una instantánea abierta solo indica el estado.

Efectos de la referencia:

- **Comparar** muestra la instantánea abierta frente a ella, si las dos hicieron las mismas preguntas de la misma manera.
- Una programación nueva repite sus preguntas. Una programación activa sigue con la instantánea con la que empezó.
- El formulario de una nueva instantánea conserva lo que has introducido. Si habías dado allí permiso para ejecutar, se retira.

**Ejecutar ejemplo sin conexión** usa su propia referencia. Desaparece cuando abres otra instantánea o vas a otra página de la barra lateral, y se recupera la tuya si tenías una.

Mensajes sobre la referencia:

| Mensaje | Significado |
| --- | --- |
| **Referencia fijada. Abre otra instantánea para comparar o inicia una comprobación.** | Se guarda y se recupera la próxima vez que abras la aplicación. |
| **Referencia fijada para esta sesión. Al reiniciar solo se recupera si es una de tus instantáneas.** | El archivo no está en tu lista de instantáneas guardadas, así que solo es la referencia hasta que cierres la aplicación. La próxima vez no habrá ninguna. |
| **Referencia PARCIAL fijada. Las respuestas que faltan pueden sesgar las comparaciones.** | Algunas respuestas no tienen calificación. Es preferible una instantánea completa. |
| **La instantánea fijada falta o ha cambiado, así que ahora no hay ninguna fijada. Elige una referencia en «Instantáneas».** | El archivo se ha movido, eliminado o modificado desde la última vez. Fija otra. |
| **La referencia se ha cambiado en la terminal o en otra ventana.** | Esta ventana tiene ahora la misma referencia, o ninguna si allí se dejó de fijar. Un formulario para una instantánea nueva o una programación conserva la anterior hasta que salgas de él. |

Un archivo de la primera versión de Modelshot se puede fijar, pero sus preguntas no se pueden repetir. Elige una instantánea más reciente para volver a comprobar o para una programación.

En la terminal, `modelshot baseline SNAPSHOT` fija una, `modelshot baseline` la muestra y `modelshot baseline --clear` deja de fijarla. Es la misma referencia que en la aplicación, y una ventana abierta se actualiza sola. Si fijas otra allí durante una ejecución de la ventana, el resultado se sigue comparando con la instantánea que se repitió.

### Etiquetas «Simulada» y «Parcial»

Simulada significa que las respuestas son predefinidas y no se ha consultado ningún modelo. Parcial significa que algunas de las respuestas previstas no tienen calificación.

Aparecen junto al nombre del modelo en las listas, en los formularios y en la parte superior de un resultado. En una comparación, la etiqueta aparece si corresponde a cualquiera de las dos instantáneas. Deja el puntero sobre una etiqueta para ver qué significa.

**Simulada**

Las respuestas son predefinidas y proceden del proveedor **Simulación** o del ejemplo sin conexión. No miden un modelo real. Una instantánea simulada no se puede comparar con una real.

**Parcial**

Algunas de las respuestas previstas faltan o están sin calificar. Las causas habituales son:

- Hay solicitudes que han fallado, han agotado el tiempo, han recibido una negativa o se han cortado. Consulta [Estados de las respuestas](#response-statuses).
- La ejecución se ha detenido, o ha llegado a su límite de solicitudes o a su parada por gasto.
- Una respuesta importada se ha dejado vacía.
- Una respuesta abierta está pendiente de tu evaluación o de la de un modelo juez. Consulta [Evaluar una respuesta](#review-an-answer).
- Un programa escrito por el modelo se ha guardado sin ejecutarlo, o ha agotado el tiempo. Consulta [Ejecución de código](#code-execution).

Una respuesta que falta no cuenta nunca como incorrecta. No entra en la puntuación, así que una puntuación parcial puede parecer mejor o peor que la completa. Antes de fiarte del valor, comprueba la cuenta que tiene al lado, como **4/6 calificadas**. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

Para encontrar las respuestas que faltan, abre la instantánea, elige **Respuestas** y después **Sin calificar**. Modelshot no puede hacer solo las preguntas pendientes. Si han fallado solicitudes, resuelve primero la causa. Después vuelve a comprobar la referencia, o crea una nueva instantánea si todavía no tienes ninguna.

**Recuperada**

La instantánea se ha compuesto a partir de una ejecución interrumpida, y todas las respuestas tienen calificación. Se puede consultar y comparar como cualquier otra. Si faltan calificaciones, la etiqueta es **Parcial**.

Las instantáneas parciales y las recuperadas no aparecen en el [historial de puntuaciones](#score-history).

En la terminal, las listas y los resultados muestran las palabras `SIMULATED` y `PARTIAL` en los mismos sitios.

### Ejecuciones interrumpidas y archivos dañados o duplicados

Los avisos de la parte superior de la página de instantáneas indican los archivos que requieren atención. Modelshot no elimina ninguno.

**Se ha interrumpido una ejecución**

La aplicación o el ordenador se han detenido durante una ejecución. El archivo indicado debajo, que termina en `.pending`, contiene todas las respuestas que se habían guardado hasta ese momento. Solo dejan un archivo así las ejecuciones con un proveedor en la nube o con un servidor de este ordenador.

Elige **Recuperar sin conexión**. No envía ninguna solicitud. Las respuestas guardadas se convierten en una instantánea, que se abre, normalmente con la etiqueta **Parcial**. La primera pregunta sin responder recibe el estado **Interrumpida**, porque es posible que esa solicitud se haya cobrado. Las demás quedan como **Cancelada**, porque no se enviaron nunca. El archivo original pasa a la carpeta `recovered` de tu [carpeta de datos](#data-folder), y un mensaje indica dónde está.

Si no funciona, un mensaje indica el motivo:

| Mensaje | Significado |
| --- | --- |
| **Esta ejecución ya no está pendiente. Ha terminado o se ha recuperado en otra ventana, y la lista está actualizada.** | No queda nada por hacer. |
| **Esta ejecución sigue en marcha. Espera a que termine o detenla.** | Está en curso en otra ventana o en una terminal. |
| **Las respuestas de este archivo no se pueden leer.** | Está dañado o lo creó una versión más reciente de Modelshot. No se mueve de su sitio. Actualiza Modelshot o mueve el archivo a otro lugar. |

**Instantánea no válida**

El archivo no se ha podido verificar, así que no aparece en la lista y se queda en su sitio. Puede que esté cortado, que se haya editado a mano, que ocupe más de 64 MiB o que lo haya escrito una versión más reciente. Modelshot también rechaza un archivo que contenga una clave de proveedor definida en el entorno de este ordenador, es decir, en la configuración de tu sistema o de tu terminal.

Deja el puntero sobre el nombre del archivo para ver la ruta completa. [Abre el archivo](#open-a-snapshot-file) para ver el motivo exacto, y sustitúyelo por una copia de seguridad si la tienes.

**Archivos duplicados, contados una sola vez**

Dos o más archivos contienen la misma instantánea. La lista la muestra una vez, y el número entre paréntesis indica las copias adicionales. Abre la línea para ver sus rutas. Puedes conservarlas o eliminarlas.

**El índice no está disponible. Se leen directamente los archivos locales.**

La lista sigue funcionando, pero puede tardar más en cargarse. Las instantáneas no se ven afectadas. Consulta [Reconstruir índice](#rebuild-index).

Los avisos se actualizan cuando mueves, sustituyes o eliminas uno de estos archivos.

En la terminal, `modelshot history` indica estos archivos, y `modelshot recover FILE` guarda las respuestas de una ejecución interrumpida.

## Crear una instantánea

### Nueva instantánea

Ejecuta un benchmark con un modelo y guarda las preguntas, las respuestas y las puntuaciones en una instantánea. En el formulario se eligen el modelo, el benchmark y los ajustes de las solicitudes.

Abre la página con **Nueva instantánea** en la barra lateral, o con Ctrl y N. En un Mac, pulsa Comando en lugar de Ctrl. La primera vez ya están seleccionados **Simulación**, **Todas correctas** y **Rápido**, así que puedes crear una instantánea sin cuenta, sin conexión y sin coste.

Partes del formulario:

- **Modelo** determina quién responde. Consulta [Proveedor](#provider) e [Identificador del modelo](#model-identifier).
- **Benchmark** determina qué se pregunta. Consulta [Tamaño del benchmark](#benchmark-size).
- **Ajustes avanzados** contiene el resto de las opciones. Para una primera instantánea puedes dejarlo cerrado. Consulta [Ajustes avanzados](#advanced-settings).
- **Revisar preguntas** muestra todas las preguntas antes de que se hagan. Con un proveedor en la nube, o con un servidor local y un benchmark integrado, está en la página siguiente. Consulta [Preguntas de una ejecución](#questions-in-a-run).

El panel situado junto al formulario, o debajo en una ventana estrecha, resume lo que has elegido.

- El número grande cuenta las preguntas. Una celda rellena es una pregunta que **se repite en cada comprobación**. Una celda vacía es una pregunta **nueva en cada comprobación**. Las respuestas a las preguntas repetidas se pueden comparar una por una. Las demás muestran si un resultado se mantiene con preguntas que el modelo no había recibido antes.
- Debajo de las celdas se indica quién recibe las preguntas. Consulta [Datos enviados a los proveedores](#data-sent-to-providers).
- Con algunas opciones aparece aquí una casilla para los programas que escribe el modelo. Consulta [Ejecución de código](#code-execution).

El botón del final del panel depende del proveedor:

| Proveedor | Botón | Qué hace |
| --- | --- | --- |
| Simulación | **Crear instantánea** | Se ejecuta al momento, en este ordenador |
| En la nube, Ollama o Servidor local | **Revisar instantánea** | Abre la revisión. Todavía no se envía ninguna pregunta. |
| Importación de respuestas | **Preparar hoja de respuestas…** e **Importar respuestas…** | Consulta [Importación de respuestas](#manual-import) |

Si el botón está gris, una línea cercana indica qué falta:

- **Introduce un identificador de modelo para continuar.** El nombre del modelo está vacío.
- **Escribe el nombre de un modelo en lugar de una clave de API para continuar.** Has escrito la clave en el campo del nombre.
- **Introduce un nombre de modelo para importar respuestas.** La importación necesita una etiqueta que identifique las respuestas.
- **Corrige el problema de arriba para continuar.** El recuadro rojo lo explica.
- Una frase en rojo indica un ajuste que no se puede usar, por ejemplo una temperatura superior a 2.

Para obtener las primeras respuestas reales de un proveedor en la nube:

1. Elige el proveedor en **En la nube** y pega tu clave en **Clave de API**. Consulta [Clave de API](#api-key).
2. Elige **Cargar modelos** y selecciona un modelo de la lista. Consulta [Lista de modelos](#model-list).
3. Mantén **Rápido** y elige **Revisar instantánea**.
4. Introduce un número pequeño, como 2, en [Máximo de solicitudes](#max-requests), da tu consentimiento e inicia la ejecución. La instantánea será **Parcial**, pero muestra por poco dinero si funcionan la clave, el modelo y la conexión.
5. Crea una instantánea sin ese límite y úsala para las comprobaciones posteriores.

Con **Ollama** o **Servidor local**, inicia antes ese programa. El resto es igual, sin clave.

Una instantánea simulada no se puede comparar con una real, así que tu primera instantánea real empieza una serie aparte. Si intentas programar comprobaciones reales de una instantánea simulada, la página Programación ofrece **Crear esa instantánea**. Abre este formulario con el proveedor, el modelo y la dirección del servidor que habías introducido allí. Los demás ajustes no se trasladan.

El formulario conserva lo que has introducido mientras la aplicación está abierta. Una [comprobación](#recheck) tiene su propio formulario, y **Empezar una nueva** lleva desde allí a este, tal como lo dejaste. Para empezar con estos datos la próxima vez, usa [Guardar como predeterminado](#save-defaults).

Cuando termina la ejecución, se abre el resultado. El archivo está en la carpeta `snapshots` de tu [carpeta de datos](#data-folder). Para volver a medir el modelo más adelante, elige **Volver a comprobar** en el resultado. Una segunda instantánea creada con este formulario normalmente recibe otras preguntas, y entonces las dos no se pueden comparar.

En la terminal, `modelshot snapshot` crea una instantánea con tus valores predeterminados. Cada parte del formulario tiene allí su opción.

### Proveedor

El servicio o el programa local que ejecuta el modelo. Del proveedor depende adónde se envían las preguntas y si las solicitudes pueden cobrarse.

Los proveedores del grupo **En la nube** son servicios en línea. El formulario los señala con **pueden hacer cargos en tu cuenta**. Necesitas una cuenta en ellos y una [clave de API](#api-key).

- **Anthropic**, conocida por Claude, **OpenAI**, conocida por ChatGPT, y **Google Gemini** ofrecen los modelos de su propia empresa.
- **OpenRouter** reenvía la solicitud a uno de muchos servidores. La instantánea guarda cuál ha respondido, si OpenRouter lo comunica. OpenRouter es el único proveedor que puede comunicar el coste de cada solicitud, así que solo con él puedes usar [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd).

**En este ordenador** contiene cuatro opciones que no necesitan clave de API:

- **Simulación** genera respuestas predefinidas. No se consulta ningún modelo. Consulta [Respuestas simuladas](#simulated-responses).
- **Ollama** es un programa independiente que ejecuta modelos en tu ordenador. Instálalo, descarga un modelo e inícialo antes de usarlo. La instantánea guarda la suma de verificación del archivo del modelo y su cuantización, si Ollama indica el mismo archivo antes y después de una respuesta. Una pregunta larga y su respuesta necesitan más contexto del que Ollama suele dar a un modelo. Modelshot le pide entonces uno más largo, y el modelo ocupa más memoria mientras está cargado.
- **Servidor local** es cualquier otro programa de este ordenador que ofrezca un endpoint compatible con OpenAI. Modelshot nunca le envía una clave, así que no se puede usar un servidor que la exija.
- **Importación de respuestas** sirve para respuestas que recoges tú, por ejemplo de la ventana de un chat. Consulta [Importación de respuestas](#manual-import).

Deja el puntero sobre una opción para ver qué significa. En una comprobación, en una programación y durante una ejecución, **Simulación** se llama **Simulación (sin conexión)**. Fuera de estas opciones, **Servidor local** se llama **Local compatible con OpenAI**.

Una llave al final de una opción indica que Modelshot tiene una [clave de API](#api-key) de ese proveedor. Un candado indica que la clave está guardada, pero que todavía no se puede leer, por ejemplo porque el almacén de contraseñas está bloqueado. Ninguno de los dos indica que el proveedor haya aceptado la clave.

Modelshot solo envía texto. No activa ninguna herramienta, así que el modelo no puede buscar en la web ni ejecutar programas a través de Modelshot.

Al cambiar de proveedor, algunos datos se retiran y otros se conservan:

| Dato | Qué ocurre |
| --- | --- |
| Identificador del modelo, dirección del servidor, prompt del sistema | Pertenecen al proveedor para el que los escribiste. Se retiran del formulario con él y se recuperan cuando vuelves a elegirlo, mientras la aplicación esté abierta. |
| Clave de API | Cada proveedor tiene la suya. No se envía a ningún otro y se recupera cuando vuelves a elegirlo. |
| Consentimiento para enviar y pagar, permiso para ejecutar código | Se retiran. Tienes que volver a darlos. |
| Benchmark, intentos, semilla, límites, temperatura y los demás ajustes | Se conservan. |

Un valor que se conserva puede no ser válido para el otro proveedor. Por ejemplo, una temperatura de 1,5 es demasiado alta para **Anthropic**, y una frase en rojo lo indica. Si usas un [perfil de ajustes](#settings-profiles), también se aplica al proveedor siguiente, con su propio prompt del sistema si lo tiene.

Las conexiones con la nube se han probado con respuestas preparadas, no con solicitudes de pago. En la primera ejecución en la nube, usa un valor bajo en [Máximo de solicitudes](#max-requests).

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Simulación | Una de las ocho opciones | Sí | Sí |

En la terminal, añade `--provider NAME` a `modelshot snapshot` o `modelshot recheck`. Los nombres son `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` y `mock`.

### Clave de API

Autentica las solicitudes a un proveedor en la nube. Modelshot envía la clave solo a ese proveedor y nunca la escribe en sus propios archivos.

Las claves se crean en el sitio web del proveedor. **Obtener clave**, encima del campo, abre la página correspondiente en el navegador. Una suscripción a un chat no siempre incluye acceso a la API. Crea una clave exclusiva para Modelshot, para poder revocarla por separado, y define un límite de gasto en el proveedor.

Pégala en el campo **Clave de API**, que aparece al elegir un proveedor en la nube. Muestra puntos en lugar del texto. El campo está también en los formularios de una comprobación y de una programación, y en la página de revisión. Cada proveedor tiene su propia clave.

Uso de la clave:

| Lugar | Qué hace Modelshot con la clave |
| --- | --- |
| Memoria de la aplicación | La conserva hasta que eliges **Quitar clave** o cierras Modelshot, también después de una ejecución. |
| El proveedor al que pertenece | Se la envía por una conexión cifrada con **Cargar modelos**, con Intro en el campo de la clave del formulario y con cada solicitud de una ejecución que has autorizado. Con **OpenRouter**, también para consultar el coste de una solicitud. |
| Cualquier otro proveedor, o un servidor de este ordenador | Nunca se la envía. |
| Instantáneas, informes, preferencias, modelos y perfiles guardados | Nunca la escribe allí. |
| Almacén de contraseñas del sistema | Solo si marcas una casilla. Consulta [Guardar una clave](#remember-a-key). |

Escribir o pegar una clave no envía nada. Si la cambias o la quitas, tienes que volver a dar tu consentimiento para una ejecución. Una programación toma su propia copia de la clave al empezar y la conserva en memoria hasta que termina, aunque quites la clave del campo. Las copias del portapapeles quedan fuera del control de Modelshot.

También puedes definir una variable de entorno antes de iniciar Modelshot. En ese caso, el campo muestra puntos y la línea de debajo indica, por ejemplo, **Se usa OPENAI_API_KEY del entorno**. Con **Cambiar** puedes pegar otra clave para esta sesión. Un valor que contenga un espacio, o que empiece como la clave de otro proveedor, no se usa nunca, y la línea lo indica.

| Proveedor | Variable de entorno |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

Una clave en el campo tiene prioridad sobre la variable. Si cambias una variable, reinicia Modelshot. Los archivos `.env` no se leen.

La línea de debajo del campo indica el estado:

- **Aún no hay clave.** Una ejecución con este proveedor necesita una.
- **Clave lista**: una ejecución usaría esta clave. Modelshot todavía no ha cargado la lista de modelos con ella. La línea puede añadir de dónde procede: una variable de entorno, el almacén de contraseñas o esta sesión.
- **Clave aceptada**: el proveedor ha enviado su lista de modelos. Esto no demuestra que tu cuenta tenga saldo.
- **La clave está incompleta o contiene espacios. Cópiala otra vez.** Tiene menos de 8 caracteres o contiene un espacio.
- **Esto parece una clave de Anthropic, no de OpenAI.** Elige el otro proveedor o pega la otra clave.
- **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** El proveedor la ha rechazado.

Una ejecución se detiene inmediatamente si el proveedor rechaza la clave con `HTTP 401` o `HTTP 403`, y las preguntas restantes figuran como **No enviada**. `401` suele indicar una clave incorrecta o revocada, y `403` la falta de un permiso. Google responde `HTTP 400 API_KEY_INVALID`, y la ejecución también se detiene. Un proveedor puede rechazarla con otro número, y entonces la ejecución se detiene después de tres fallos.

> Pega una clave solo en este campo. No la escribas como identificador del modelo ni en un prompt del sistema, porque se guardan en la instantánea. Modelshot no guarda ningún texto que contenga una clave que tiene disponible, pero no puede reconocer todas las claves.

Si una respuesta repite tu clave, Modelshot la descarta y detiene la ejecución. Consulta también [Las solicitudes fallan](#requests-fail).

En la terminal, una ejecución toma la clave de la variable de entorno del proveedor o, si no está definida, la que hayas guardado. `modelshot snapshot --key-from ask` pide una y no la conserva al terminar.

### Guardar una clave

Guarda una clave de API en el almacén de contraseñas del sistema operativo. La clave solo se guarda si seleccionas esta opción, y nunca se escribe en un archivo de Modelshot.

Pega primero la clave. Después marca **Guardar esta clave de forma segura en GNOME Keyring** debajo del campo. En Windows, la casilla dice **Guardar esta clave de forma segura en el Administrador de credenciales de Windows**. Está vacía hasta que la marcas, y cada proveedor tiene la suya. La página de revisión muestra la clave sin esta casilla. La próxima vez que se inicie, Modelshot leerá la clave y la pondrá en el campo, donde tiene prioridad sobre una variable de entorno. Mientras no haya ninguna casilla marcada, Modelshot no abre el almacén de contraseñas.

| Sistema | Dónde se guarda la clave |
| --- | --- |
| Linux | En GNOME Keyring, si está configurado, en marcha y tiene contraseña. Modelshot rechaza cualquier otro almacén, como KWallet o KeePassXC, porque no puede verificar cómo escriben sus archivos. |
| Windows | En el Administrador de credenciales de Windows, solo para este ordenador. No se sincroniza con una cuenta de trabajo. |
| macOS | En ningún sitio. La casilla no aparece. Un Mac vincula una clave guardada a la firma del programa. La firma de Modelshot cambia con cada versión, así que cada actualización podría volver a pedirte la contraseña. |

Sin la casilla, pega la clave cada vez que abras la aplicación o define una variable de entorno. Consulta [Clave de API](#api-key).

El almacén guarda la clave cifrada. Quien obtenga tu disco, una copia de seguridad o una copia de tus archivos no puede leerla sin tu contraseña. La protección depende de esa contraseña, que suele ser la que usas para iniciar sesión. En Windows, una cuenta sin contraseña no protege la clave, y Modelshot no puede detectarlo.

No protege la clave de un programa que se ejecute con tu propia cuenta, porque ese programa puede pedírsela al almacén igual que Modelshot. Tampoco la protege de un administrador del ordenador.

> Deja la casilla sin marcar en una cuenta que compartas con otras personas.

En Linux, Modelshot pone a prueba el almacén antes de guardar cada clave. Primero guarda un valor inventado, examina los archivos del almacén y elimina el valor. La clave solo se guarda si se ha escrito un archivo cifrado en el que el valor no se puede leer. En tu lista de contraseñas, la entrada se llama `Modelshot: Anthropic API key`, o lo mismo con otro proveedor.

Para eliminar una clave guardada:

- Desmarca la casilla. La copia guardada se elimina, y la clave del campo funciona hasta que cierres Modelshot.
- Elige **Quitar y eliminar** junto al campo. También vacía el campo.

Mensajes que pueden aparecer debajo de la casilla:

- **Opcional. Una clave sin guardar se pierde al cerrar Modelshot.** La casilla está vacía y no se guarda nada.
- **Guardada y cifrada. Desmarca la casilla para eliminarla.** El almacén contiene la misma clave que el campo.
- **Todavía hay guardada una clave anterior. Marca la casilla para sustituirla.** Has escrito otra clave. **Usarla** recupera la guardada, y **Eliminarla** la elimina.
- **Tu clave está guardada. El almacén de contraseñas está bloqueado.** Elige **Desbloquear**. El sistema puede pedirte la contraseña. Modelshot nunca abre por su cuenta un almacén bloqueado.
- **No hay ningún almacén de contraseñas disponible en este ordenador, así que la clave no se ha guardado.** Otras frases que terminan igual dan otro motivo. La clave funciona hasta que cierres Modelshot, y no se ha guardado nada.
- **Tu almacén de contraseñas no tiene contraseña, así que guardaría la clave como texto legible. La clave no se ha guardado.** Ponle una contraseña al almacén y vuelve a marcar la casilla.
- **Nada indica que tu almacén de contraseñas vaya a cifrar la clave, así que no se ha guardado. Modelshot solo puede verificar GNOME Keyring.** Probablemente usas otro almacén.
- **Tu almacén de contraseñas ya no tiene contraseña, así que esta clave se puede leer en su archivo. Desmarca la casilla para eliminarla.** La contraseña se quitó más tarde. Valora también sustituir la clave en tu proveedor.
- **No se ha podido eliminar la copia guardada.** El resto del texto indica dónde eliminarla a mano.
- **Otro programa ha guardado una clave más reciente, así que no se ha eliminado nada.** Una terminal u otra ventana de Modelshot ha sustituido la clave. Para eliminar la más reciente, elige **Eliminarla**.

El archivo `kept-keys.json` de tu [carpeta de datos](#data-folder) enumera los proveedores para los que has marcado la casilla. No contiene ninguna clave.

En la terminal, `modelshot key save PROVIDER` guarda una clave en el mismo sitio, `modelshot key list` muestra cuáles están guardadas y `modelshot key forget PROVIDER` elimina una.

### Identificador del modelo

El nombre del modelo que espera la API del proveedor. Modelshot lo envía con cada solicitud y lo guarda en la instantánea.

Escríbelo o selecciónalo en la lista que envía el proveedor. Consulta [Lista de modelos](#model-list). El nombre que aparece en la ventana de un chat suele ser otro.

- **OpenRouter** usa nombres con la forma `VENDOR/MODEL`.
- **Google Gemini** necesita el nombre solo, sin `models/` delante.
- **Ollama** y **Servidor local** usan los nombres de los modelos que has instalado en ellos.
- En **Importación de respuestas**, el campo se llama **Nombre del modelo**. Sirve cualquier etiqueta.

En una comprobación o en una programación, ya aparece el nombre de la instantánea anterior. **Cambiar modelo** abre el campo.

Sin la lista, Modelshot no verifica el nombre antes de una ejecución. Un nombre equivocado suele dar el estado **Error del proveedor**, y la ejecución se detiene después de tres fallos idénticos. Con la lista, un nombre que no está en ella muestra **No está en la lista de OpenAI. Se envía exactamente como lo has escrito.** Aun así puedes usarlo.

Algunos nombres son alias que un proveedor puede asignar a un modelo más reciente en cualquier momento. Por eso Modelshot guarda también el nombre y la versión que comunica cada respuesta. Consulta [Modelo y configuración](#model-and-configuration).

Para volver a usar el mismo modelo sin escribirlo, elige **Guardar este modelo** debajo del campo. Consulta [Modelos guardados](#saved-models).

> No escribas nunca aquí una clave de API, porque el nombre se envía y se guarda con la instantánea. Un texto que empieza como una clave conocida se rechaza con **Esto parece una clave de API.** Modelshot no puede reconocer todas las claves.

Un nombre que no se puede usar muestra **No es un identificador de modelo. Es demasiado largo o tiene un carácter oculto.** o, con Google, **No es un identificador de modelo de Google Gemini.** y cómo corregirlo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío | De 1 a 256 bytes, aproximadamente el mismo número de letras | Sí | Sí |

En la terminal, indícalo con `--model`, como en `modelshot snapshot --provider ollama --model llama3.2`.

### Lista de modelos

Pide al proveedor la lista de modelos disponibles. No se envía ninguna pregunta del benchmark.

Elige **Cargar modelos** junto al identificador del modelo. Con un proveedor en la nube necesitas antes una [clave de API](#api-key), y esta solicitud envía la clave a ese proveedor. Pulsar Intro en el campo de la clave hace lo mismo. Modelshot nunca pide la lista por su cuenta, ni al escribir ni al abrir una página. **Cancelar** deja de esperar, y **Actualizar** vuelve a pedirla.

La lista se abre debajo o encima del campo. Escribe parte del nombre para filtrarla, muévete con las teclas de flecha y pulsa Intro, o haz clic en una fila. La flecha de la derecha del campo vuelve a abrirla. No se selecciona ningún modelo automáticamente.

Los datos que muestran cada fila y la línea de debajo del campo dependen del proveedor:

| Proveedor | Datos además del identificador |
| --- | --- |
| Anthropic | Nombre, día de publicación, tokens de entrada, día de retirada |
| OpenAI | Día de publicación, día de retirada |
| Google Gemini | Nombre, tokens de entrada |
| OpenRouter | Nombre, día de publicación, tokens de entrada, día de retirada |
| Ollama y Servidor local | Solo el identificador |

Cada dato aparece solo si el proveedor lo comunica. Los tokens de entrada son el tamaño de la ventana de contexto. **Obsoleto** o un día de retirada significa que el proveedor prevé retirar el modelo, y entonces una comprobación posterior puede fallar. Si no cabe el día en una fila, solo aparece **Se retira**, y el día se muestra al dejar el puntero encima. Elige otro modelo si quieres seguirlo durante mucho tiempo.

Si el proveedor da fechas, los modelos más recientes aparecen primero. Los que probablemente no responden con texto a una sola pregunta están al final, en **Otros usos (imágenes, sonido, lotes)**. La lista tiene como máximo 5000 entradas. Si es más larga, puedes escribir el nombre exacto de cualquier otro modelo.

La solicitud no cuenta para el [Máximo de solicitudes](#max-requests). Los proveedores no indican si es gratuita. La lista se conserva solo en memoria y no forma parte de ninguna instantánea. Si modificas la clave o la dirección del servidor, se descarta.

Si no funciona:

- **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** Corrige la clave.
- **OpenAI no permite consultar la lista de modelos con esta clave. Aun así, puedes escribir el ID exacto.** Es posible que la clave sirva para hacer preguntas.
- **OpenAI está limitando las solicitudes. Espera un momento y vuelve a intentarlo.**
- **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.**
- **OpenAI no ha respondido a tiempo. Vuelve a intentarlo.** Modelshot espera 20 segundos a un proveedor en la nube y 5 segundos a un servidor local.
- **Ningún servidor ha respondido en** y una dirección significa que tu servidor local no está en marcha o usa otra dirección. Consulta [Dirección del servidor](#server-address).
- **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** Desactiva ese requisito en el servidor.

Estas listas se han probado con servidores simulados, no con cuentas reales.

En la terminal, `modelshot models --provider PROVIDER` muestra la misma lista.

### Modelos guardados

Una lista local de los modelos que usas con frecuencia. Al seleccionar una entrada se rellenan el proveedor, el identificador del modelo y la dirección del servidor.

Introduce un modelo en el formulario y elige **Guardar este modelo** debajo del identificador. La línea cambia a **Guardado en este ordenador**, y **Editar…**, al lado, abre la entrada. Puedes guardar modelos de todos los proveedores salvo **Simulación** e **Importación de respuestas**. No se guarda ninguna clave.

Cuando hay alguno guardado, aparece una lista encima de los proveedores. Muestra el modelo guardado que está en el formulario, o **Elige un modelo guardado**. Seleccionar uno no envía nada. Cambia el proveedor, el identificador y la dirección del servidor, y retira tu consentimiento, así que tienes que volver a revisar la ejecución. El benchmark, la semilla y los ajustes se conservan. Un prompt del sistema escrito para otro proveedor no se traslada.

**Gestionar…**, junto a la lista, abre la ventana **Modelos guardados**. También se puede abrir desde la [búsqueda](#search).

- **Usar** pone el modelo en el formulario. El que ya está allí lleva la marca **En el formulario**.
- **Editar** abre la entrada. **Alias (opcional)** es un nombre corto propio de 80 caracteres como máximo, que la lista muestra delante del identificador. Termina con **Guardar cambios**.
- La cruz elimina la entrada inmediatamente, sin pedir confirmación. **Deshacer** la recupera mientras no hagas otra cosa ni cierres la ventana.

Puedes guardar hasta 200 modelos. Editar o eliminar uno no cambia ninguna instantánea.

- **Este modelo ya está guardado.** La lista ya contiene el mismo proveedor, identificador y dirección.
- **Otro modelo de este proveedor tiene el mismo alias.** Elige otro alias.
- **Esta entrada se ha modificado en otro programa. Vuelve a abrir la lista.** Otro proceso de Modelshot ha cambiado la entrada.
- **Esto contiene lo que parece una clave de API, y aquí nunca se guarda ninguna. Quítala.** Has escrito una clave como identificador o como alias. No se ha guardado. Escribe ahí el nombre del modelo, y la clave en su [propio campo](#api-key).
- **No se han podido guardar tus modelos y perfiles:** El resto de la línea indica el motivo, como un disco lleno o la falta de un permiso. No ha cambiado nada.

Las entradas se guardan como texto legible en el archivo `saved.json` de tu [carpeta de datos](#data-folder). También contiene tus [perfiles de ajustes](#settings-profiles). La línea de comandos usa el mismo archivo.

Si el archivo está dañado, aparece **No se pueden leer los modelos y perfiles guardados.** Todo lo demás funciona, y no se escribe nada encima del archivo. **Detalles** explica el problema. **Conservar archivo antiguo y empezar de cero** mueve el archivo a una carpeta cuyo nombre empieza por `saved-before-reset-` y crea una lista vacía.

En la terminal, `modelshot saved model list` los muestra, y `modelshot snapshot --saved-model NAME` usa uno.

### Respuestas simuladas

Selecciona las respuestas predefinidas de la simulación. No se consulta ningún modelo, así que las puntuaciones solo ilustran cómo funciona Modelshot.

- **Todas correctas** da la respuesta esperada a todas las preguntas.
- **Algunas incorrectas** da una respuesta incorrecta a la primera y a la tercera de cada seis preguntas. Con **Rápido**, 4 de 12 respuestas son incorrectas, y las dos puntuaciones son del 66,7 %.
- **Faltan algunas** deja sin respuesta las dos primeras de cada seis preguntas. Reciben los estados **Tiempo agotado** y **Límite del proveedor**. La puntuación de las demás respuestas sigue siendo del 100 %, pero la instantánea es **Parcial**. Por eso conviene consultar el número de respuestas calificadas que aparece junto a una puntuación.

Para ver una comparación completa, crea una instantánea con **Todas correctas**, elige **Volver a comprobar** en el resultado y crea otra con **Algunas incorrectas**. La opción está en **Cambiar modelo**.

Dos tipos de [tareas adicionales](#extra-tasks) no reciben calificación al principio, ni siquiera con **Todas correctas**. Necesitan un evaluador o un contenedor.

Todas estas instantáneas llevan la etiqueta **Simulada** y no se pueden comparar con una real. En los detalles, en los informes y en la línea de comandos, las tres opciones se llaman `perfect`, `regressed` y `flaky`.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Todas correctas | Una de las tres opciones | Sí | Sí |

En la terminal, usa `modelshot snapshot --model mock:perfect`, `mock:regressed` o `mock:flaky`.

### Tamaño del benchmark

Define el número de preguntas de la ejecución. Los benchmarks más grandes tardan más, pueden costar más y pueden detectar cambios más pequeños.

| Opción | Preguntas | Entrada aproximada |
| --- | --- | --- |
| **Rápido** | 6 repetidas y 6 nuevas | 14.000 tokens |
| **Estándar** | 25 repetidas y 25 nuevas | 95.000 tokens |
| **Exhaustivo** | 50 repetidas y 50 nuevas | 240.000 tokens |

Las preguntas repetidas se mantienen en todas las comprobaciones, y las nuevas son distintas cada vez. La estimación supone dificultad mixta y un intento, sin contar las respuestas. Las [tareas adicionales](#extra-tasks) se suman al número de la opción.

Usa **Rápido** para verificar que una conexión funciona, y un tamaño mayor para seguir un modelo a lo largo del tiempo. Con suficientes preguntas, una comparación muestra también un intervalo de incertidumbre. Con dificultad **Mixta**, **Estándar** puede darlo para las preguntas repetidas y **Exhaustivo** también para las nuevas. **Rápido** no da ninguno. Consulta [Cómo interpretar los cambios de puntuación](#interpreting-score-changes).

Elige el tamaño antes de tu primera instantánea. Una [comprobación](#recheck) conserva el tamaño y las preguntas repetidas, y así las dos instantáneas se pueden comparar.

**Propio** usa tus propias preguntas. La opción abre una lista:

- Todos los benchmarks de [tu biblioteca](#your-library), con su versión y su número de preguntas. Si dos parecen iguales, cada uno indica también lo que lo distingue, como el autor o la licencia. Elige uno para usarlo.
- **Escribir benchmark nuevo** lleva a la página de benchmarks. Consulta [Nuevo benchmark](#new-benchmark).
- **Elegir archivo…** usa un archivo de benchmark de cualquier carpeta. Su nombre termina en `.modelshot-pack`. No se añade a tu biblioteca.

La opción muestra entonces el nombre y el número de preguntas, y una línea debajo dice **Elige un tamaño predefinido para dejar de usarlo.** Si las preguntas tienen variantes, la línea también lo indica. Consulta [Variantes de una pregunta](#question-versions). [Tareas adicionales](#extra-tasks), [Dificultad](#difficulty) y [Guardar como predeterminado](#save-defaults) solo se aplican a los tamaños predefinidos y desaparecen. **Revisar preguntas**, en el formulario, muestra todas las preguntas del archivo con cualquier proveedor.

Modelshot lee el archivo cuando lo eliges. Si lo modificas después, vuelve a elegirlo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Rápido | Un tamaño predefinido o un benchmark propio | Solo un tamaño predefinido | Sí |

En la terminal, usa `modelshot snapshot --preset quick`, `standard` o `thorough`. `--pack NAME` usa un benchmark propio.

### Ajustes avanzados

Tareas adicionales, intentos, límites y ajustes de generación. Los valores predeterminados son adecuados para una primera instantánea.

Las opciones visibles dependen del proveedor y del benchmark:

| Opción | Se muestra en |
| --- | --- |
| [Tareas adicionales](#extra-tasks), [Dificultad](#difficulty) | Una nueva instantánea con un benchmark integrado |
| [Intentos por pregunta](#attempts-per-task) | Una nueva instantánea |
| [Semilla](#seed) | Una nueva instantánea, o una comprobación con el nombre **Semilla de las nuevas**, salvo que las preguntas del benchmark sean fijas |
| [Dirección del servidor](#server-address) | Ollama y Servidor local |
| [Perfil de ajustes](#settings-profiles), [Límite de tokens de salida](#output-token-cap), [Reintentos](#retries), [Tiempo de espera](#timeout), [Temperatura](#temperature), [Top p](#top-p), [Prompt del sistema](#system-prompt) | Proveedores en la nube, Ollama y Servidor local |
| [Esfuerzo de razonamiento](#reasoning-effort) | OpenAI, OpenRouter y Servidor local |
| [Guardar como predeterminado](#save-defaults) | Una nueva instantánea con un benchmark integrado |

Una programación repite las preguntas de su referencia, así que solo ofrece los ajustes de las solicitudes. La línea no aparece si no se aplica ninguna de estas opciones.

En un campo numérico, usa los botones de menos y más, haz clic en él para escribir un valor, o arrástralo. Un texto que no es un número entero, como `4k`, deja el valor como estaba. Un campo de texto con un contorno rojo contiene un valor que no se puede usar.

Si la línea está cerrada, puede ocultar un valor incorrecto. En ese caso, el botón está gris y un mensaje rojo cercano indica el problema, por ejemplo **La temperatura debe estar entre 0 y 2.** Abre la línea para corregirlo.

En la terminal, `modelshot snapshot --help` muestra todos los ajustes.

### Tareas adicionales

Añade tareas más largas a un benchmark integrado. Cada una añade dos preguntas: una repetida y una nueva.

- **Texto evaluado por criterios** pide una explicación corta según la normativa inventada de una empresa, y vale 3 puntos. Tiene que calificarla una persona o un segundo modelo. Hasta entonces muestra **A la espera de que una persona o un modelo juez la evalúe por criterios.** Consulta [Evaluar una respuesta](#review-an-answer).
- **Programa en Rust** pide un programa completo en Rust, y vale 31 puntos. Modelshot solo lo califica si permites que se ejecute en un contenedor. Consulta [Ejecución de código](#code-execution).
- **Reparación de varios archivos** muestra tres archivos pequeños de Rust con dos errores y pide las correcciones y los resultados. Vale 6 puntos. Modelshot la califica al momento y no ejecuta código.

Una respuesta sin calificación convierte la instantánea en **Parcial** y la excluye del [historial de puntuaciones](#score-history), aunque la evalúes más tarde. Añade las dos primeras tareas solo si vas a calificarlas.

Una tarea adicional calificada también elimina el intervalo de incertidumbre de la puntuación de las nuevas, porque no hay una segunda pregunta de su tipo.

Con dificultad **Mixta**, todas son de nivel 1 en **Rápido**, de nivel 2 en **Estándar** y de nivel 3 en **Exhaustivo**. Una [dificultad](#difficulty) fija también se aplica a ellas.

En la lista de preguntas se llaman **Explicación fundamentada**, **Entrada estándar en Rust** y **Reparación de un repositorio de Rust**. En la puntuación, cada una cuenta como una pregunta, independientemente de sus puntos.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Todas desactivadas | Activada o desactivada, cada una | Sí | Sí |

En la terminal, añade `--code`, `--writing` o `--repository` a `modelshot snapshot`.

### Dificultad

Define la dificultad de las preguntas de un benchmark integrado, de 1 a 3. Los niveles más altos usan listas más largas, más reglas y documentos más largos.

- **Mixta** alterna los tres niveles. **Rápido** tiene entonces dos preguntas de cada nivel entre las repetidas y dos entre las nuevas. Mantenla si no tienes un motivo para cambiarla.
- **1** usa textos cortos. Todas las preguntas de **Rápido** juntas ocupan unos 2500 tokens.
- **2** es intermedio, con unos 14.000 tokens.
- **3** contiene textos largos en los que hay que buscar. Todas las preguntas de **Rápido** juntas ocupan unos 64.000 tokens, y una sola puede tener 32.000. Tarda más, cuesta más con un proveedor de pago y tiene que caber en la ventana de contexto del modelo.

Elige un nivel fijo si un modelo resuelve todo con **Mixta**, o casi nada. Una puntuación que siempre es del 100 % o del 0 % no puede mostrar un cambio.

Los niveles describen cómo se construyen las preguntas. No se ha medido su dificultad para personas ni para modelos. El nivel 3 no es tres veces más difícil que el nivel 1.

Una [comprobación](#recheck) conserva la dificultad. Las instantáneas con dificultades distintas no se pueden comparar.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Mixta | Mixta, 1, 2 o 3 | No | Sí |

En la terminal, usa `modelshot snapshot --difficulty 2`.

### Intentos por pregunta

El número de veces que se hace cada pregunta en una ejecución. Con varios intentos se ve cuánto varían las respuestas con ajustes idénticos.

Un modelo puede responder a la misma pregunta de dos maneras distintas. Con un solo intento no se distingue un error estable de uno casual. Con varios, la puntuación de una pregunta es la media de sus intentos calificados, y los resultados muestran la variación por pregunta. Consulta [Puntuación por habilidad](#scores-by-skill).

El número multiplica las solicitudes, el tiempo y el posible coste. **Rápido** con 3 intentos envía 36 solicitudes en lugar de 12. El panel indica entonces **3 intentos por pregunta, 36 en total.**

Cada intento es una solicitud independiente. El modelo no ve sus respuestas anteriores.

Un intento basta para una primera impresión. También es el único valor con el que una comparación muestra la prueba exacta. Una comprobación conserva el número, porque las instantáneas con números distintos no se pueden comparar.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 1 | De 1 a 10 | Sí | Sí |

En la terminal, usa `modelshot snapshot --repeats 3`.

### Semilla

Determina qué preguntas se generan. La misma semilla produce las mismas preguntas.

Deja el campo vacío. Muestra **Automática**, y la semilla es la fecha y la hora actuales.

Escribe un número si otra persona debe recibir exactamente las mismas preguntas, o para probar dos modelos con ellas. Por ejemplo, `42` da siempre las mismas preguntas con el mismo tamaño, las mismas tareas adicionales y la misma dificultad, mientras no cambie la versión del generador de preguntas.

La semilla no se envía nunca al modelo y no hace que las respuestas se repitan.

En una comprobación, el campo se llama **Semilla de las nuevas**. Solo determina las preguntas nuevas, porque las repetidas no cambian. Si con tu semilla se repite una pregunta anterior, Modelshot usa otra. En ese caso, un mensaje indica las dos semillas.

Un benchmark propio cuyas preguntas tienen una sola variante no usa semilla. La instantánea muestra sus semillas en [Modelo y configuración](#model-and-configuration).

Si el texto no es válido, el campo tiene un contorno rojo y el panel muestra **La semilla debe ser un número entero de 0 a 18446744073709551615.** Corrige el número o vacía el campo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Automática | Vacío, o un número entero de 0 a 18446744073709551615 | No | Sí |

En la terminal, usa `modelshot snapshot --seed 42`.

### Perfiles de ajustes

Un conjunto con nombre de límites de solicitudes y ajustes de generación. Aplica un perfil para usar los mismos ajustes con distintos modelos.

Un perfil contiene estos valores:

- [Límite de tokens de salida](#output-token-cap), [Máximo de solicitudes](#max-requests), [Reintentos](#retries) y [Tiempo de espera](#timeout)
- [Temperatura](#temperature), [Top p](#top-p) y [Esfuerzo de razonamiento](#reasoning-effort)
- un [prompt del sistema](#system-prompt), si lo incluyes

No contiene el modelo, la dirección del servidor, el benchmark, los intentos, la semilla, la parada por gasto, claves ni permisos.

Para crear uno, define los valores en el formulario y elige **Guardar como perfil…** en **Ajustes avanzados**. La ventana se abre con los valores del formulario. Introduce un **Nombre del perfil** de 80 caracteres como máximo, revisa los valores y elige **Guardar perfil**. Un campo que vacíes mantiene el valor predeterminado que muestra. **Incluir un prompt del sistema** está desactivado al principio. Si lo activas, el texto se envía con cada solicitud que use el perfil y se guarda en cada instantánea, así que no incluyas nunca una clave en él.

Para usar uno, elígelo en la lista **Perfil de ajustes**. Se aplican todos los valores del perfil, y lo que el perfil no incluye vuelve a su valor predeterminado. Hay dos excepciones. Se conserva un prompt del sistema que hayas escrito, salvo que el perfil incluya el suyo, y también [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd). Tu consentimiento se retira, y no se envía nada.

La lista muestra el estado del formulario:

- **Ajustes predeterminados** significa que todos los valores son los predeterminados. Elígelo para volver a ellos.
- **Ajustes personalizados** significa que has cambiado valores sin usar un perfil.
- Un nombre indica ese perfil. Si después cambias un valor, al nombre le sigue **modificado**.

Las líneas de debajo de la lista indican el efecto de la elección, por ejemplo **Parcial: como máximo, 5 de las 12 preguntas e intentos previstos.** o **Anthropic no admite esfuerzo de razonamiento, así que se omite.** Léelas, porque un perfil también puede quitar o subir un límite que habías definido.

**Gestionar…** abre la ventana **Perfiles de ajustes**. También se puede abrir desde la [búsqueda](#search). **Nuevo perfil** crea uno con los campos vacíos. Selecciona un perfil para ver sus valores. **Usar este perfil** los pone en el formulario. También puedes elegir **Editar**, **Duplicar** y **Eliminar**. **Deshacer** recupera un perfil eliminado mientras no hagas otra cosa ni cierres la ventana. Si editas un perfil en uso, el formulario se actualiza.

Puedes guardar hasta 200 perfiles. Se guardan como texto legible en el archivo `saved.json` de tu [carpeta de datos](#data-folder). La línea de comandos usa los mismos. [Guardar como predeterminado](#save-defaults) no guarda qué perfil has usado. **Simulación** e **Importación de respuestas** no envían solicitudes, así que un perfil no tiene efecto con ellas.

En la terminal, `modelshot saved profile list` los muestra, y `modelshot snapshot --saved-profile NAME` usa uno.

### Dirección del servidor

La dirección de un servidor local de modelos. Solo es necesaria si el servidor no usa su dirección predeterminada.

El campo **Dirección del servidor en este ordenador** aparece con **Ollama** y **Servidor local**. Déjalo vacío si la dirección que muestra en gris es correcta:

- `http://127.0.0.1:11434` para Ollama
- `http://127.0.0.1:8080` para Servidor local

El número del final es el puerto. El servidor suele mostrarlo al iniciarse. Si el tuyo indica 1234, escribe `http://127.0.0.1:1234`. El servidor de llama.cpp usa el 9931 desde su versión 0.7.0, LM Studio usa el 1234 y vLLM el 8000.

Se admiten tres formatos. Sustituye `PORT` por un número de 1 a 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

No incluyas ninguna ruta, como `/v1`, ni la barra del final. Modelshot añade el resto. Se rechazan las direcciones de otro ordenador o de internet, y también `https`. En ese caso, un mensaje que empieza por **La dirección del servidor debe ser http://** muestra un ejemplo correcto.

Para verificar la dirección, elige **Cargar modelos**. Si aparece una lista, el servidor responde. Consulta [Lista de modelos](#model-list).

La dirección pertenece a su proveedor. Si eliges otro, se retira del formulario y se recupera cuando vuelves al primero.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| La dirección habitual | Una dirección de este ordenador | Sí | Solo si escribes una |

En la terminal, usa `modelshot snapshot --endpoint URL`.

### Límite de tokens de salida

El número máximo de tokens de salida por respuesta. Una respuesta que llega al límite se corta.

En inglés, un token equivale a unas cuatro letras, así que 512 tokens son unas 2000 letras. La mayoría de las respuestas de los benchmarks son mucho más cortas.

Una respuesta que llega al límite recibe el estado **Cortada**. Modelshot conserva el texto, pero no lo califica.

Sube el límite si aparece ese estado. Es frecuente con modelos que razonan antes de responder, porque muchos proveedores cuentan el razonamiento oculto como salida. Un modelo así puede agotar todo el límite sin devolver ningún texto. En ese caso, prueba con 4096.

Un límite más alto también aumenta lo máximo que puede costar una ejecución. La página de revisión muestra el límite multiplicado por el número de solicitudes como **tokens de salida como máximo**.

Los botones cambian el valor de 128 en 128.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 512 | De 1 a 32.768 | Sí | Sí |

En la terminal, usa `modelshot snapshot --max-output-tokens 2048`.

### Reintentos

El número máximo de veces que se repite una solicitud después de un fallo temporal. Una respuesta incorrecta nunca se reintenta.

Se reintenta una solicitud después de una conexión perdida, un tiempo agotado, una respuesta que indica que has enviado demasiadas solicitudes o un error interno del servidor. El primer reintento espera medio segundo, el segundo un segundo y el tercero dos segundos. Si el proveedor pide una pausa más larga, Modelshot espera ese tiempo. Una pausa de más de 30 segundos, o más larga que tu [tiempo de espera](#timeout), termina la ejecución.

Usa 1 o 2 con una conexión o un proveedor que falla de vez en cuando. Deja 0 si prefieres que falte una respuesta a enviar una segunda solicitud. El resultado muestra cuántos reintentos se han usado.

> Una solicitud que ha fallado se puede cobrar de todos modos, y también cada reintento.

Los reintentos también cuentan para el [Máximo de solicitudes](#max-requests).

Después de tres fallos idénticos seguidos, contando todas las preguntas, la ejecución se detiene y las restantes figuran como **No enviada**. Los reintentos también cuentan. No cuentan las respuestas no válidas o cortadas ni las negativas. Cuando ya ha llegado alguna respuesta, tampoco cuenta una pregunta demasiado larga para el modelo o para la memoria de tu ordenador. Con 2 o 3 reintentos, una sola pregunta que falla siempre de la misma manera termina la ejecución.

Un valor en [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd) desactiva los reintentos.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 0 | De 0 a 3 | No | Sí |

En la terminal, usa `modelshot snapshot --retries 2`.

### Tiempo de espera

El número de segundos que se espera cada respuesta. Una respuesta que agota el tiempo cuenta como respuesta que falta, no como incorrecta.

El campo se llama **Tiempo de espera (s)**. Modelshot pide la respuesta completa de una vez, así que normalmente no empieza a llegar hasta que está terminada. El estado es **Tiempo agotado** si al acabar el tiempo no ha empezado a llegar nada, o si la respuesta empieza a llegar y después se detiene durante ese mismo tiempo. Un proveedor también puede comunicar que se ha agotado su propio tiempo.

Auméntalo para un modelo local lento o para uno que razona mucho tiempo antes de responder. Si varias respuestas tienen el estado **Tiempo agotado**, prueba con 300. Un modelo local también puede necesitar más tiempo para la primera pregunta, mientras se carga.

Con un tiempo de espera largo, una ejecución tarda más en terminar si se ha perdido la conexión. Después de tres tiempos agotados seguidos, la ejecución se detiene.

Un proveedor puede terminar y cobrar una respuesta que Modelshot ya no espera.

Los botones cambian el valor de 10 en 10.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 90 | De 1 a 900 segundos | No | Sí |

En la terminal, usa `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controla la aleatoriedad de la salida del modelo. Los valores bajos dan respuestas más uniformes, y los altos, más variadas.

Deja el campo vacío. Muestra **Predeterminado**, Modelshot no envía ninguna temperatura y decide el proveedor. Es lo adecuado para probar el modelo como se usa habitualmente.

Escribe `0` para que las respuestas varíen tan poco como permita el modelo. No es una garantía. Muchos modelos pueden dar respuestas distintas también con 0.

Algunos modelos no admiten una temperatura. En ese caso, las solicitudes fallan con **Error del proveedor**. Modelshot nunca cambia el valor por su cuenta para evitarlo. Vacía el campo y vuelve a iniciar la ejecución.

Mantén el mismo valor en las instantáneas que quieras comparar. Un cambio de temperatura puede cambiar la puntuación sin que cambie el modelo.

Escribe los decimales con punto o con coma, como en `0.7` o `0,7`. Un valor que no se puede usar muestra uno de estos mensajes:

- **La temperatura debe ser un número de 0 a 2.**
- **La temperatura debe estar entre 0 y 2.**
- **Anthropic admite una temperatura entre 0 y 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | De 0 a 2, con Anthropic de 0 a 1 | No | Sí |

En la terminal, usa `modelshot snapshot --temperature 0`.

### Top p

Limita el muestreo a los tokens más probables cuya probabilidad conjunta alcanza este valor. El valor 1 no aplica ninguna restricción.

Por ejemplo, con `0.9`, el modelo elige en cada paso solo entre los tokens más probables que juntos suman el 90 %.

Deja el campo vacío. Muestra **Predeterminado**, Modelshot no envía ningún valor y decide el proveedor.

Para influir en la variación de las respuestas, cambia la [Temperatura](#temperature) o este valor, pero no los dos. De lo contrario, no se puede saber cuál ha tenido efecto. Algunos modelos no admiten uno de ellos, o no admiten los dos a la vez, y las solicitudes fallan.

Mantén el mismo valor en las instantáneas que quieras comparar.

Escribe los decimales con punto o con coma. Un valor que no se puede usar muestra **Top p debe ser un número de 0 a 1.** o **Top p debe estar entre 0 y 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | De 0 a 1 | No | Sí |

En la terminal, usa `modelshot snapshot --top-p 0.9`.

### Esfuerzo de razonamiento

Define cuánto razonan antes de responder los modelos que lo admiten. Los valores más altos tardan más y normalmente usan más tokens que se cobran.

El campo solo aparece con **OpenAI**, **OpenRouter** y **Servidor local**. A los demás proveedores no se les envía ningún esfuerzo, aunque el formulario conserve un valor anterior o un [perfil de ajustes](#settings-profiles) contenga uno.

- **Predeterminado** no envía nada, y decide el proveedor.
- **minimal**, **low**, **medium**, **high** y **xhigh** piden cada vez más razonamiento.

No todos los modelos admiten este ajuste, ni los cinco valores. Si el tuyo no lo admite, el proveedor puede rechazar la solicitud o ignorar el ajuste. Modelshot no puede detectar si se ha ignorado.

El razonamiento oculto puede contar para el [límite de tokens de salida](#output-token-cap). Si al aumentar el esfuerzo aparecen respuestas **Cortadas**, sube el límite. Si aparece **Tiempo agotado**, aumenta el [tiempo de espera](#timeout).

Dos instantáneas con esfuerzos distintos mezclan el efecto del ajuste con cualquier cambio del modelo. Mantén el mismo valor para seguir un solo modelo.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Predeterminado, no se envía | Predeterminado o uno de los cinco niveles | No | Sí |

En la terminal, usa `modelshot snapshot --reasoning-effort low`.

### Prompt del sistema

Una instrucción que se envía al modelo con cada pregunta, como un papel o una regla. Úsala para probar un modelo en las condiciones de tu propia aplicación.

Déjalo vacío para probar el modelo sin instrucciones. Rellénalo si tu aplicación envía siempre la misma instrucción y quieres saber cómo responde el modelo con ella.

Una instrucción puede bajar las puntuaciones sin que el modelo falle. Las preguntas exigen formatos exactos, como un número solo. Si el texto dice «explica siempre tu respuesta», es posible que respuestas correctas no cumplan el formato exigido.

El texto se envía con cada pregunta y suma tokens de entrada cada vez. Una instrucción de 400 letras añade unos 100 tokens a cada solicitud.

> El texto completo se guarda en cada instantánea, legible para cualquiera que obtenga el archivo. No incluyas contraseñas, claves ni datos privados.

La página de revisión vuelve a mostrarlo en **Prompt del sistema incluido**.

Un prompt del sistema solo se envía al proveedor para el que lo escribiste. Si eliges otro, el texto se retira del formulario, y una línea indica, por ejemplo, **El prompt del sistema era para Anthropic. OpenAI no lo recibe.** Elige **Enviarlo aquí también** si el otro proveedor puede recibirlo. Si vuelves al primer proveedor, el texto se recupera.

Para conservar un prompt del sistema para ejecuciones posteriores, inclúyelo en un [perfil de ajustes](#settings-profiles).

Un texto demasiado largo muestra **El prompt del sistema supera los 16 KiB.** Uno que contiene lo que parece una clave de API se rechaza, porque el prompt se envía y se guarda con la instantánea.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío | Hasta 16 KiB, unas 16.000 letras | No | Sí |

En la terminal, usa `modelshot snapshot --system TEXT`, o `--system-file FILE` si es más largo.

### Guardar como predeterminado

Guarda las opciones principales del formulario como valores predeterminados para las instantáneas nuevas. Las claves de API y los permisos no se guardan nunca.

| Se guarda | No se guarda |
| --- | --- |
| Proveedor e identificador del modelo | Dificultad y semilla |
| Tamaño del benchmark y tareas adicionales | Reintentos y tiempo de espera |
| Intentos por pregunta | Temperatura, top p y esfuerzo de razonamiento |
| Límite de tokens de salida | Prompt del sistema y perfil de ajustes elegido |
| Dirección del servidor, con un servidor local | Máximo de solicitudes y parada por gasto |

Un mensaje lo confirma: **Se han guardado el modelo, la dirección del servidor, el benchmark, las tareas adicionales, los intentos y el límite de tokens. Las claves y los permisos no se guardan nunca.**

El identificador del modelo no puede estar vacío. Si lo está, aparece **Introduce un nombre de modelo antes de guardar estos valores predeterminados.** y no se guarda nada. **No se han podido guardar tus valores predeterminados:** va seguido del motivo, como un disco lleno o la falta de un permiso.

Para conservar varios modelos, o ajustes como la temperatura, usa [Modelos guardados](#saved-models) y [Perfiles de ajustes](#settings-profiles). Una clave de API solo se conserva con su propia casilla. Consulta [Guardar una clave](#remember-a-key).

Las opciones se guardan en el archivo `preferences.json` de tu [carpeta de datos](#data-folder). La línea de comandos usa el mismo archivo.

El botón está al final de **Ajustes avanzados**. No aparece con un benchmark propio, en una comprobación o una programación, ni mientras el archivo de preferencias está dañado. Consulta [Preferencias dañadas](#damaged-preferences).

En la terminal, `modelshot config --provider PROVIDER --model MODEL` las guarda, y `modelshot config` las muestra.

### Preguntas de una ejecución

Los benchmarks integrados ponen a prueba seis habilidades, y cada pregunta tiene una sola respuesta conocida. La mitad de las preguntas se repite en cada comprobación y la otra mitad es nueva.

Las que se repiten se llaman **Repetidas**. Son iguales palabra por palabra, así que cada respuesta se puede comparar con la anterior. Las demás se llaman **Nuevas**. Muestran si un resultado se mantiene con preguntas que no estaban en la instantánea anterior. El panel situado junto al formulario las representa con celdas rellenas y vacías.

Las seis habilidades se alternan:

- **Iteradores de Rust** pregunta qué muestran unas pocas líneas de un programa.
- **Razonamiento con enteros** pide un cálculo. En el nivel 3 se llama **Flujo de inventario** y sigue las existencias de un almacén durante ocho días.
- **Precedencia** pide el orden de unas letras a partir de unas pistas.
- **Restricciones de JSON** pide filtrar y ordenar una lista y devolverla en un formato exacto.
- **Búsqueda en dos pasos** pide encontrar un valor en un texto largo a través de una segunda tabla.
- **Normativa ficticia** pide aplicar unas reglas inventadas a un caso.

Los números, los textos y las reglas se generan, así que el conocimiento general no ayuda.

Primero van todas las preguntas repetidas y después todas las nuevas. Modelshot envía una pregunta cada vez y espera la respuesta. Cada solicitud contiene una sola pregunta. El modelo no ve las demás preguntas ni sus respuestas anteriores.

**Revisar preguntas** abre la lista. Con un proveedor en la nube o un servidor local y un benchmark integrado, está en la página de revisión, dentro de **Detalles de la solicitud y preguntas**. La primera línea resume el plan, por ejemplo **12 preguntas · niveles 1/2/3 · 6 repetidas (2/2/2) · 6 nuevas (2/2/2) · 12 intentos previstos**. Los números entre paréntesis indican las preguntas de los niveles 1, 2 y 3.

Debajo aparece cada pregunta con su nombre, como `replay-001`, su habilidad y su texto completo. **Mostrar todo el texto**, o un botón que indica el número de líneas, despliega las largas, y **Mostrar menos** las contrae. La lista contiene exactamente lo que se va a preguntar. Si cambias el formulario, las preguntas pueden cambiar. Las respuestas esperadas no se muestran.

En una programación, la lista se llama **Detalles del benchmark** e indica **Las preguntas repetidas son siempre las mismas. Las nuevas se eligen al empezar la ejecución.** Con un benchmark integrado solo muestra las preguntas repetidas. Con un benchmark propio muestra todas las variantes que puede usar una ejecución.

Las preguntas de un benchmark propio son las de su archivo. Consulta [Variantes de una pregunta](#question-versions).

En la terminal, `modelshot snapshot --dry-run --show-questions` las muestra y no envía nada.

### Datos enviados a los proveedores

Muestra el destino de los prompts antes de que se envíe nada. El destino depende solo del proveedor seleccionado.

El formulario separa los proveedores en dos grupos. Los de **En la nube** son servicios en línea y **pueden hacer cargos en tu cuenta**. Los de **En este ordenador** no necesitan clave de API. El panel situado junto al formulario indica el destino del proveedor elegido:

| Texto del panel | Proveedor | Quién recibe las preguntas |
| --- | --- | --- |
| **Se queda en este ordenador** | Simulación | Nadie. Las respuestas son predefinidas. No se envía ni se cobra nada. |
| **Tú recoges las respuestas** | Importación de respuestas | Quien tú decidas. Modelshot no envía nada. Lo que pegas en un chat va al servicio que hay detrás. |
| **Va a un servidor de este ordenador** | Ollama, Servidor local | Solo ese servidor. Podría reenviar el texto a internet, por ejemplo si ofrece modelos en la nube. Modelshot no puede detectarlo, así que usa un servidor de confianza. |
| **Va a Anthropic**, o el nombre de otro proveedor en la nube | En la nube | Esa empresa, por una conexión cifrada con su dirección fija. OpenRouter reenvía las preguntas a otro servidor. |

Cada solicitud a un modelo contiene:

- el identificador del modelo y el texto de una pregunta
- tu [prompt del sistema](#system-prompt), si has introducido uno
- el límite de tokens de salida, y la temperatura, top p o el esfuerzo de razonamiento si los has definido
- tu [clave de API](#api-key), solo con proveedores en la nube y solo para el proveedor al que pertenece

Las respuestas esperadas, las reglas de calificación, las pruebas ocultas y las semillas no se envían nunca al modelo que pones a prueba. Si más tarde usas un [modelo juez](#ai-judge), ese segundo modelo recibe una respuesta abierta con su pregunta, su respuesta esperada y sus reglas. Ningún servidor de Modelshot recibe las preguntas, las respuestas ni las claves de una ejecución.

Otras solicitudes no contienen ninguna pregunta:

- **Cargar modelos** pide a un proveedor o a un servidor local su lista de modelos. A un proveedor en la nube le envía tu clave. Consulta [Lista de modelos](#model-list).
- Con **OpenRouter**, Modelshot puede hacer una segunda consulta para obtener el coste de una solicitud.
- Con **Ollama**, pide la lista de modelos instalados antes y después de una pregunta. Al empezar una ejecución, y después de una pregunta o una respuesta que no ha cabido, pide también el contexto que tiene el modelo cargado.
- El [Marketplace](#marketplace-page) carga su lista pública, y un benchmark cuando lo lees o lo descargas allí. No se envía ninguna clave.
- Con una [cuenta del marketplace](#marketplace-account), lo que publicas, valoras o escribes, y los avisos de problemas, se envían allí cuando pulsas el botón correspondiente. Un benchmark publicado es público, con todas sus preguntas y respuestas.

En la terminal, añade `--dry-run` a `modelshot snapshot` y consulta la línea que empieza por `Goes to`. No se envía nada.

### Ejecución de código

Ejecuta los programas escritos por el modelo en un contenedor aislado para calificarlos. Si la ejecución de código está desactivada, los programas se guardan sin calificación.

Solo la tarea adicional **Programa en Rust** pide estos programas. Consulta [Tareas adicionales](#extra-tasks). La casilla está junto al formulario con **Simulación**, si el benchmark tiene esa tarea, y siempre con **Importación de respuestas**, porque una hoja de respuestas puede contener programas. Con los demás proveedores, y en todas las programaciones, está en la página de revisión si el benchmark tiene la tarea.

La casilla **Ejecutar los programas en Rust solo con límites de Docker verificados** está vacía cada vez que abres la aplicación. Se vuelve a vaciar cuando sales de la página, cambias un límite o la clave, o inicias una ejecución. No se guarda nunca.

Un programa escrito por un modelo puede contener cualquier cosa, así que Modelshot nunca lo ejecuta directamente en tu ordenador. Necesita Docker, que ejecuta software en contenedores aislados de tus archivos. Para prepararlo:

1. Instala Docker en este ordenador, con contenedores de Linux. Se rechaza un Docker de otro ordenador.
2. Descarga la única imagen que acepta Modelshot. Modelshot nunca la descarga por su cuenta.
3. Verifica el resultado con `modelshot sandbox`. Indica la imagen y después `Docker is ready`, o `no Rust program can run here` con el motivo.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

Estas líneas son para una terminal en Linux o macOS. En Windows, escribe el número largo directamente después de `sha256:`.

Cada programa tiene su propio contenedor, sin red y sin acceso a tus archivos. Puede usar un procesador, 768 MiB de memoria, 15 segundos para compilarse y 3 segundos para ejecutarse.

- Un programa que no compila, que termina con un error o que imprime más de 16 KiB no recibe puntos.
- Un programa que tarda demasiado no recibe calificación. La respuesta muestra **Se ha agotado el tiempo del entorno aislado. Sin puntuación de corrección.**
- Si la casilla estaba vacía, el programa se guarda sin calificación. La respuesta muestra **En esta ejecución no estaba permitido ejecutar código, así que este programa se ha guardado sin ejecutarlo.**
- Si Docker no estaba preparado o ha fallado, tampoco hay calificación. La respuesta muestra **El entorno aislado no estaba disponible o ha fallado, así que este programa no tiene puntuación. El diagnóstico indica el motivo.**

**Pruebas y diagnóstico**, debajo de la respuesta, contiene los detalles. Si Docker no estaba preparado, enumera lo que hace falta. Si el programa se ha ejecutado, contiene todas las pruebas. En ese caso, Modelshot lo ejecuta una vez más con entradas pequeñas, para encontrar un ejemplo sencillo de un error. Eso no cambia la puntuación. Si la salida o los mensajes ocupan más de 16 KiB, solo se guarda el principio, y una línea lo indica.

Decídelo antes de la ejecución. Un programa que se ha guardado sin ejecutarlo no se puede ejecutar más tarde. Solo puede calificarlo una persona. Consulta [Evaluar una respuesta](#review-an-answer).

> Un contenedor no es una barrera perfecta. Comparte el núcleo de su sistema con otros programas, y nadie ha certificado esta protección de forma independiente. En caso de duda, deja la casilla vacía.

En la terminal, `modelshot sandbox` indica si se pueden ejecutar programas en este ordenador, y `modelshot snapshot --execute-code` los ejecuta en una sola instantánea.

### Importación de respuestas

Califica respuestas recogidas fuera de Modelshot, por ejemplo en un chat. Modelshot exporta las preguntas a un archivo e importa el archivo rellenado.

1. Elige **Importación de respuestas** y un benchmark. **Rápido** son 12 respuestas que hay que recoger.
2. Elige **Preparar hoja de respuestas…** y guarda el archivo. El cuadro de diálogo empieza en la carpeta `exports` y propone el nombre `answers.json`, o el siguiente que esté libre, como `answers-2.json`. Junto a él se crea un segundo archivo, `answers.json.private.json`.
3. Abre `answers.json` en un editor de texto. Dale al modelo un `prompt` cada vez, preferiblemente en un chat nuevo para cada uno, para que las respuestas anteriores no influyan.
4. Sustituye cada `null` por la respuesta, entre comillas dobles. Guarda el archivo.
5. Vuelve al formulario, elige **Importación de respuestas**, introduce un **Nombre del modelo** y elige **Importar respuestas…**. Selecciona `answers.json`.

Ejemplo de una entrada rellenada:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Escribe un salto de línea como `\n`, unas comillas dobles como `\"` y una barra invertida como `\\`. Deja `null` donde no tengas respuesta. Esa entrada recibe el estado **Sin respuesta** y ninguna calificación. Unas comillas vacías cuentan como respuesta y se califican como incorrectas.

No cambies nada más en el archivo, ni siquiera el orden o las preguntas. Cada respuesta puede ocupar hasta 32 KiB.

> El archivo que termina en `.private.json` contiene las respuestas esperadas. Consérvalo junto a la hoja, y no se lo des nunca al modelo ni a nadie que responda.

Las preguntas proceden de estos dos archivos, no de lo que muestre el formulario al importar. Si la hoja contiene un programa que calificar, marca su casilla antes de importar. Consulta [Ejecución de código](#code-execution).

Mensajes posibles:

- **Hoja de respuestas guardada. Conserva en este ordenador el archivo .private.json que la acompaña y comparte solo prompts sueltos.** La hoja está lista.
- **ya existe. Elige otro nombre de archivo para conservar el original.** No se ha escrito nada.
- **no coincide la pregunta, el prompt o el intento, o la respuesta supera los 32 KiB.** El principio de la frase indica la entrada que tienes que corregir.
- **JSON no válido o tipo de campo inesperado** y un número de línea señalan un error de escritura, a menudo unas comillas dobles que faltan o un salto de línea que no está escrito como `\n`.
- **Hace falta el archivo** y un nombre que termina en `.private.json` significan que el segundo archivo no está junto a la hoja.
- **el archivo privado de soluciones que está junto a ella no se corresponden** significa que los dos archivos proceden de hojas distintas. Usa los dos que se guardaron a la vez.
- **debe tener 12 entradas, pero tiene 11** significa que se ha quitado o añadido una entrada.

Modelshot no puede verificar quién ha dado las respuestas. Para repetir una instantánea de este tipo, elige **Volver a comprobar** y prepara allí una hoja. No se puede hacer con una programación.

En la terminal, `modelshot prepare --out FILE` escribe la hoja, y `modelshot import FILE --model NAME` la lee.

## Revisar y ejecutar

### Revisar solicitudes

Muestra el número máximo de solicitudes y de tokens antes de una ejecución. No se envía ninguna pregunta hasta que inicias la ejecución.

Se abre con **Revisar instantánea** o **Revisar programación**. La página aparece con los proveedores en la nube y los servidores locales, y en todas las programaciones. No aparece con una instantánea simulada suelta ni con [Importación de respuestas](#manual-import). En la parte superior está la nota **Todavía no se ha enviado ninguna pregunta**. **Atrás** vuelve al formulario con todo lo que habías introducido.

Debajo del modelo y su proveedor aparecen tres cantidades. Con **Rápido** son:

- **12 solicitudes como máximo** es el número de preguntas multiplicado por los intentos. Cada reintento que permitas suma otra vez el mismo número, así que con 1 reintento son 24. El [Máximo de solicitudes](#max-requests) puede reducirlo.
- **6144 tokens de salida como máximo** es ese número multiplicado por el [límite de tokens de salida](#output-token-cap). La mayoría de las respuestas son mucho más cortas.
- **tokens de entrada** es una estimación de lo que se envía, con el prompt del sistema y todos los reintentos posibles. Cuenta un token por cada cifra o signo, uno por cada seis letras de una palabra y uno por cada dos letras de un código. El número real suele ser algo menor. La diferencia es mayor con código y con idiomas distintos del inglés. Un límite de solicitudes no reduce este número.

Una programación muestra el número de ejecuciones, las solicitudes de todas ellas y los tokens de salida de una. La entrada estimada de una ejecución está en **Detalles de la solicitud y preguntas**. Una programación simulada muestra **0 solicitudes**, porque no se envía nada.

Modelshot no muestra ningún precio, porque no dispone de los de los proveedores. Para estimar de forma aproximada lo máximo que puede costar, consulta los precios de entrada y de salida del proveedor. Multiplica cada cantidad de tokens por su precio y suma los resultados. En una programación, multiplica la suma por el número de ejecuciones.

El resto de la página:

- **Destino** es la dirección de un servidor local.
- **Límites** contiene el [Máximo de solicitudes](#max-requests) y, con OpenRouter, [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd). Los dos se pueden cambiar aquí.
- **Prompt del sistema incluido** muestra la instrucción completa. La línea solo aparece si has escrito una.
- **Detalles de la solicitud y preguntas** muestra los ajustes y todas las preguntas. Consulta [Detalles de la solicitud](#request-details).

El panel lateral depende del proveedor:

- **Autorizar** aparece con los proveedores en la nube. Pide la clave y tu consentimiento. Consulta [Autorizar una ejecución](#authorize-a-run).
- **Preparada** aparece con los servidores locales y las simulaciones. Indica adónde van las preguntas. Con un servidor local indica también **El servidor local no indica ningún cargo.** Modelshot no puede detectar si ese servidor reenvía las preguntas a un servicio de pago.
- **Ejecución de código** aparece si el benchmark contiene programas. Consulta [Ejecución de código](#code-execution).

**Crear instantánea** inicia la ejecución, e **Iniciar programación** inicia una programación. Si un recuadro rojo explica un problema, el panel dice **Corrige el problema que se indica junto a este panel para continuar.** Corrige el límite en esta página, o elige **Atrás** y corrige el formulario.

En la terminal, añade `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Muestra la revisión y no envía nada.

### Máximo de solicitudes

El número máximo de solicitudes de una ejecución, incluidos los reintentos. No es un límite de gasto, porque el coste de cada solicitud varía.

El campo está en la página de revisión, en **Límites**. Déjalo vacío para hacer todas las preguntas. En ese caso muestra **Plan completo**.

Usa un número pequeño para una primera prueba. Con `2`, Modelshot envía dos solicitudes que muestran si funcionan la clave, el modelo y los ajustes. Las demás preguntas figuran como **Límite de la ejecución**, y la instantánea recibe la etiqueta **Parcial**.

Si el número no alcanza para todo el plan, un recuadro rojo indica hasta dónde llega, por ejemplo **PARCIAL · Como máximo 2/12 preguntas (2 repetidas + 0 nuevas), 2/12 intentos. Los reintentos consumen solicitudes. Un límite de solicitudes no limita el coste.** Aun así puedes iniciar la ejecución. Primero se hacen las preguntas repetidas, las que se mantienen en todas las comprobaciones.

Cada [reintento](#retries) cuenta como una solicitud, así que una ejecución también puede llegar al límite sin que aparezca ese recuadro. En una programación, el número se aplica a cada ejecución y no al conjunto.

Una comprobación y una programación empiezan con el número de la instantánea que repiten. Por eso, vacía el campo después de una prueba. Un [perfil de ajustes](#settings-profiles) también puede contener el número. Un cambio en la página de revisión retira tu consentimiento.

Un valor incorrecto muestra **El máximo de solicitudes debe ser un número entero positivo.** o **El límite de solicitudes debe ser al menos 1.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío, el plan completo | Un número entero a partir de 1 | No | Sí |

En la terminal, usa `modelshot snapshot --max-requests 20`.

### Detener al llegar a este coste comunicado (USD)

Detiene la ejecución cuando los costes comunicados por OpenRouter llegan a este importe en dólares estadounidenses. La última solicitud puede superarlo, así que no es un límite garantizado.

El campo está en la página de revisión, en **Límites**. Solo aparece con **OpenRouter**, porque ningún otro proveedor comunica el coste de cada solicitud.

Modelshot suma los costes después de cada respuesta. Con `0.50`, la ejecución se detiene antes de la siguiente pregunta cuando se han comunicado 0,50 USD o más. Las preguntas restantes figuran como **Límite de la ejecución**.

La ejecución también se detiene si falta un coste, o si OpenRouter indica que otra cuenta tuya paga una parte. Modelshot no estima ningún importe. Una solicitud que ha fallado no tiene coste comunicado, así que un solo fallo termina la ejecución. En ese caso, aumentar el importe no ayuda.

Si se define un importe, se desactivan los [reintentos](#retries).

En una programación, el importe se aplica al conjunto de las ejecuciones, y la página dice **El umbral en USD se aplica a toda la programación.** Cada ejecución empieza con lo que han dejado las anteriores.

Una comprobación empieza con el importe de la instantánea que repite. Si esa instantánea procede de una programación, es el saldo con el que empezó su ejecución, que puede ser muy pequeño. La página dice entonces **Este importe viene de la referencia. En una programación es el saldo que quedaba para su última ejecución.** Comprueba el importe antes de empezar.

> Para tener un límite firme, define también uno en tu cuenta del proveedor.

Escribe los céntimos con punto o con coma, como en `0.05`. Un importe como `1.500` se rechaza, porque podría significar dos cosas. Un valor incorrecto muestra **El umbral de parada debe ser un importe positivo en USD, como 0,05.** o **El importe de la parada por gasto debe ser mayor que cero USD.** Un cambio retira tu consentimiento.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Vacío, sin parada | Más de 0, con un máximo de 18 decimales | No | Sí, como **Parada por gasto** |

En la terminal, usa `modelshot snapshot --stop-at 0.50`.

### Detalles de la solicitud

Muestra los ajustes de las solicitudes, los límites y todas las preguntas de la ejecución.

Abre **Detalles de la solicitud y preguntas** en la página de revisión:

- **Entrada** es el tamaño estimado, en tokens, de todo lo que se puede enviar, con el prompt del sistema y todos los reintentos posibles. La estimación no incluye el texto que un proveedor añade a cada pregunta.
- **Límites** muestra el [tiempo de espera](#timeout), los [reintentos](#retries) y el límite de solicitudes.
- **Parada por gasto** muestra el importe al que se detiene la ejecución, si has definido uno. Se verifica después de cada respuesta.
- **Temperatura**, **Top p** y **Esfuerzo de razonamiento** aparecen si los has definido.
- **Límite de salida** es el [límite de tokens de salida](#output-token-cap).
- **Herramientas** indica **Desactivadas**. El modelo no puede buscar en la web ni ejecutar programas a través de Modelshot.
- **Sin definir** enumera los ajustes que no se envían. Los decide el proveedor, que puede cambiarlos más adelante.

Para cambiar un ajuste, elige **Atrás**. En esta página solo se pueden cambiar los valores de **Límites**.

**Revisar preguntas** muestra cada pregunta completa. En una programación se llama **Detalles del benchmark** y solo muestra lo que se conoce antes de la ejecución. Con un benchmark integrado son las preguntas que se repiten, porque las demás se generan en cada ejecución. Con un benchmark propio son todas las variantes de sus preguntas. Consulta [Preguntas de una ejecución](#questions-in-a-run).

Los mismos ajustes se guardan con las respuestas. Consulta [Modelo y configuración](#model-and-configuration).

En la terminal, `modelshot snapshot --dry-run --show-questions` los muestra.

### Autorizar una ejecución

Tu consentimiento para enviar las preguntas a un proveedor en la nube y pagar las respuestas. Se requiere en cada ejecución o programación y no se guarda nunca.

El panel **Autorizar** de la página de revisión requiere:

1. Una clave en **Clave de API**. Si ya has escrito o guardado una para este proveedor, o está definida en el entorno, se usa esa. La línea de debajo del campo indica cuál es. Consulta [Clave de API](#api-key).
2. Una marca en **Autorizo el envío de estos prompts y el pago de esta ejecución.** En una programación dice **Autorizo el envío de prompts y el pago de todas las ejecuciones de esta programación.** En ese caso, un solo consentimiento vale para todas sus ejecuciones.

El botón permanece gris hasta que se cumplen las dos condiciones. La línea de debajo indica qué falta: **Falta una clave de API.**, **Falta tu autorización.** o **Faltan una clave de API y tu autorización.**

La casilla se vacía cuando cambias un límite o la clave, o sales de la página. Por eso, márcala en último lugar.

Una nota indica lo que se sabe del coste:

- Con Anthropic, OpenAI y Google Gemini empieza por **Gasto exacto no disponible.** No comunican el coste de cada solicitud, así que consulta la página de facturación de tu cuenta.
- OpenRouter comunica el coste de cada solicitud. Pueden faltar algunos costes, y las cuentas vinculadas de otras empresas pueden cobrar aparte.

> Modelshot no puede garantizar lo que costará una ejecución. Antes de empezar, define un límite de gasto en tu cuenta del proveedor.

Si hay una programación activa con el mismo proveedor, el panel dice **La programación en marcha usa su propia copia de la clave con la que empezó, hasta que la detengas.** Cambiar aquí la clave no afecta a esa programación.

Los servidores locales y las simulaciones no requieren clave ni consentimiento.

En la terminal, `modelshot snapshot --allow-remote` da el permiso solo para esa ejecución. Con `modelshot watch` vale para toda la programación.

### Progreso de la ejecución

Muestra el progreso de la ejecución en curso. Si detienes la ejecución, se conservan las respuestas recibidas hasta ese momento.

La página muestra el proveedor, el modelo, una celda por cada respuesta, **Respuesta 5 de 12** y el tiempo transcurrido. Las preguntas se envían de una en una. La barra lateral y los atajos no están disponibles hasta que termina la ejecución, salvo **Manual** y F1, que abren este manual junto a ella, y el botón y las teclas que contraen la barra lateral. Puedes minimizar la ventana.

**Detener tras esta solicitud** termina la ejecución. Una solicitud que esté en curso puede terminar de todos modos, y su respuesta se guarda. Con un proveedor en la nube puede costar dinero. Si Modelshot está esperando antes de un reintento, la espera termina inmediatamente y no se envía nada más. Las preguntas que no se han hecho reciben el estado **Cancelada**, y aparece **Ejecución detenida. Las respuestas que han llegado están guardadas en esta instantánea.** Si no ha llegado ninguna, el mensaje es **La ejecución se ha detenido antes de que llegara ninguna respuesta. En la instantánea, todas las preguntas figuran sin respuesta.**

Si cierras la ventana, Modelshot pide confirmación. **Cerrar** detiene la ejecución igual que este botón, termina también una programación activa y cierra la ventana cuando las respuestas están guardadas. Consulta [Cerrar Modelshot](#closing-modelshot).

Una ejecución también termina antes de tiempo automáticamente:

- después de tres fallos iguales seguidos, si son **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** o **Error del proveedor**. Cada reintento también cuenta. Cuando ya ha llegado alguna respuesta, no cuenta una pregunta demasiado larga.
- cuando el proveedor rechaza la clave, o una respuesta la contiene
- cuando el proveedor pide una pausa de más de 30 segundos, o más larga que tu tiempo de espera
- al llegar al límite de [Máximo de solicitudes](#max-requests) o de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd)

En todos los casos se guarda la instantánea, y el estado de cada pregunta sin respuesta indica el motivo. Consulta [Estados de las respuestas](#response-statuses).

Al terminar la ejecución se abre su resultado. Después de una comprobación se abre la comparación con la instantánea anterior. Si no ha llegado completa ninguna respuesta, un mensaje rojo dice **No se ha podido calificar ninguna respuesta.** con el motivo, por ejemplo **El proveedor no ha aceptado la clave de API (HTTP 401).** Termina con **Todo lo recibido está guardado en «Instantáneas».** Si han llegado algunas respuestas antes de detenerse la ejecución, el mensaje empieza por el motivo, como **La ejecución se ha detenido tras fallos anteriores**, e indica cuántas solicitudes no se han enviado. Consulta [Las solicitudes fallan](#requests-fail).

Con un proveedor en la nube o un servidor local, cada respuesta se escribe inmediatamente en un archivo. Si se interrumpe la corriente, o la instantánea no se puede guardar al final, puedes recuperar las respuestas que hubieran llegado. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Las ejecuciones de una programación se realizan en segundo plano. Consulta [Programación activa](#active-schedule).

En la terminal se muestra una línea por cada respuesta, y Ctrl y C terminan la ejecución después de la solicitud en curso.

## Repetir y programar

### Volver a comprobar

Repite las preguntas de una instantánea guardada y compara las respuestas.

1. Abre una instantánea y elige **Volver a comprobar** en la parte superior.
2. Comprueba **Modelo al que preguntar**. Normalmente no hace falta cambiarlo.
3. Elige **Revisar instantánea** y continúa como con una nueva instantánea. Un proveedor en la nube necesita otra vez tu clave y tu consentimiento. Una simulación empieza inmediatamente con **Crear instantánea**.
4. Al terminar la ejecución se abre la comparación. Consulta [Comparar dos instantáneas](#compare-two-snapshots).

Las [preguntas repetidas](#glossary) se mantienen palabra por palabra. Las nuevas son otras, y ninguna estaba en la instantánea que repites. Un benchmark con preguntas fijas las repite todas.

La página **Volver a comprobar instantánea** muestra:

- **Preguntas que repetir** indica la instantánea, con su hora y las etiquetas **Parcial** y **Simulada**.
- **Modelo al que preguntar** dice **El mismo modelo de la referencia.** o **No es el modelo de la referencia. El resultado comparará dos modelos.** La referencia es la instantánea que repites. La línea indica también si has quitado su prompt del sistema.
- **Cambiar modelo** permite hacer las mismas preguntas a otro modelo. Con un proveedor en la nube, debajo aparece el campo **Clave de API**. Si eliges otro proveedor, no se trasladan el nombre del modelo, la [dirección del servidor](#server-address) ni el [prompt del sistema](#system-prompt) de la instantánea anterior. Para usar el prompt también con el otro proveedor, elige **Enviarlo aquí también**.
- **Ajustes avanzados** empieza con los ajustes de la instantánea anterior, incluido su prompt del sistema. No los cambies si quieres ver diferencias del modelo y no de los ajustes. **Semilla de las nuevas** determina las preguntas nuevas. Consulta [Semilla](#seed).

La [página de revisión](#review-requests) recupera los límites de la instantánea anterior, incluido un [Máximo de solicitudes](#max-requests) pequeño que proceda de una prueba. No puedes cambiar el benchmark, las tareas adicionales, la dificultad ni el número de intentos, porque entonces las dos instantáneas no se podrían comparar.

La referencia cambia cuando termina la ejecución. La instantánea repetida queda fijada como [referencia](#baseline), también si has detenido la ejecución antes de tiempo o si no ha llegado completa ninguna respuesta. Un ejemplo o un archivo de otra carpeta ocupa ese lugar solo hasta que cierras Modelshot. Si sales de esta página antes de la ejecución, con **Empezar una nueva** o abriendo otra página, se recupera la referencia anterior. El formulario de una nueva instantánea queda como lo dejaste.

En una comparación, **Volver a comprobar** repite la instantánea **Última**. Para medir siempre respecto a la misma referencia, abre esa instantánea y vuelve a comprobarla allí.

**Una simulación no se puede comparar con una ejecución real.** aparece si mezclas las dos. Puedes ejecutarla igualmente, pero no obtienes ninguna comparación.

Una instantánea de [Importación de respuestas](#manual-import) genera una nueva hoja de respuestas en lugar de una ejecución. Los archivos de la primera versión de Modelshot no tienen **Volver a comprobar**.

Una sola comprobación con una puntuación más baja no demuestra que el modelo haya cambiado. Consulta [Advertencias](#caveats).

En la terminal, `modelshot recheck SNAPSHOT` repite una instantánea. También se admiten los nombres `latest` y `baseline`.

### Programación

Repite una instantánea a intervalos fijos, por ejemplo una vez al día durante una semana. Modelshot debe seguir abierto mientras la programación esté activa.

Una programación es útil para seguir un modelo del que dependes sin tener que iniciar cada comprobación. Abre **Programación** en la barra lateral, o pulsa Ctrl y 3.

Si no hay ninguna referencia fijada, la página muestra **Instantánea que repetir**. Elige una de la lista. Contiene las 12 instantáneas más recientes, y la que eliges queda fijada como [referencia](#baseline). Para usar una más antigua, fíjala antes en la [página de instantáneas](#snapshots-page). **Elegir archivo…** abre una instantánea de otra carpeta, que es la referencia hasta que cierras Modelshot. La misma opción aparece si la instantánea fijada es de la primera versión de Modelshot, porque no se puede repetir. Si no hay ninguna instantánea guardada, aparece **Primero crea una instantánea**.

Después rellena **Programar nuevas ejecuciones** de arriba abajo:

- **Preguntas que repetir** muestra la referencia. **Elegir otra** vuelve a abrir la lista, y **Mantener la actual** la cierra.
- **Modelo al que preguntar** y **Cambiar modelo** funcionan como en una [comprobación](#recheck).
- **Periodicidad** tiene tres opciones: [Intervalo](#interval), [Número de ejecuciones](#number-of-runs) y [Primera ejecución](#first-run).
- **Ajustes avanzados** contiene los ajustes de las solicitudes, para los proveedores en la nube y los servidores locales. Empiezan con los de la referencia.
- **Detalles del benchmark** muestra las preguntas de una simulación o de un benchmark propio. En los demás casos está en la página de revisión.

El panel cuenta las preguntas y muestra el plan, por ejemplo **7 ejecuciones, una cada día** y **Primera ejecución dentro de 1 día, la última dentro de 7 días.** Elige **Revisar programación**, comprueba las cantidades y elige **Iniciar programación**. Con un proveedor en la nube, un consentimiento y una clave valen para toda la programación, que conserva en memoria su propia copia de la clave hasta que se detiene. Si abres otra página antes de iniciarla, el modelo y los ajustes vuelven a ser los de la referencia.

Cada ejecución mantiene las preguntas repetidas y genera otras nuevas que no estaban en la ejecución anterior. Se guarda como cualquier otra instantánea. La referencia no cambia, así que puedes comparar con ella todas las ejecuciones.

Una programación no puede mezclar respuestas simuladas y reales. En ese caso, la página indica el motivo:

- **La referencia es una simulación. Primero crea una instantánea con OpenAI y después prográmala.** El nombre es el de tu proveedor. **Crear esa instantánea** abre el formulario, con el modelo que habías elegido.
- **La referencia tiene respuestas reales. Una simulación no puede repetirla.** Elige un modelo real u otra instantánea que repetir.

**Las importaciones de respuestas no se pueden programar. Elige otro proveedor.** aparece con [Importación de respuestas](#manual-import).

> Una programación termina al cerrar la aplicación. Modelshot no instala nada que funcione en segundo plano, no se inicia automáticamente y no impide la suspensión del ordenador. Desactiva la suspensión automática si una ejecución tiene que ser puntual.

Si una programación ha terminado mientras estabas en otra página, aquí se indica cómo, hasta que cierres el mensaje o inicies otra. Consulta [Programación activa](#active-schedule).

La línea de comandos tiene un comando equivalente que no necesita la aplicación. Consulta [Comandos para crear y repetir instantáneas](#capture-and-repeat-commands).

En la terminal, `modelshot watch SNAPSHOT --every 6h` mantiene la programación mientras el comando está en marcha.

### Intervalo

El tiempo entre el inicio de una ejecución programada y el de la siguiente. Los intervalos más cortos envían más solicitudes.

La opción se llama **Intervalo**. Elige **1 hora**, **6 horas**, **1 día** o **1 semana**, o escribe otro en el campo contiguo. Escribe un número entero y una letra, sin espacio:

- `s` para segundos
- `m` para minutos
- `h` para horas
- `d` para días
- `w` para semanas

Por ejemplo, `30m` es cada 30 minutos y `2d` es cada dos días. `1.5h` no se admite, pero `90m` sí.

Con un modelo de pago, empieza por un día. Una ejecución cada hora envía 24 veces más solicitudes.

Si una ejecución dura más que el intervalo, las ejecuciones perdidas se omiten y no se recuperan. La siguiente empieza a la siguiente hora prevista. Nunca hay dos ejecuciones a la vez.

Mientras el ordenador está en suspensión, no empieza ninguna ejecución. Si había una prevista en ese tiempo, empieza aproximadamente medio minuto después de que el ordenador se reactive. Las demás ejecuciones perdidas se omiten, y las siguientes mantienen su hora habitual. También se omite una ejecución prevista mientras había otra en curso, incluso si el ordenador estuvo en suspensión en ese tiempo. La página [Programación](#active-schedule) muestra cuándo empieza la próxima.

Un valor incorrecto muestra **Introduce un intervalo de entre 1 segundo y 365 días, como 30m, 6h o 7d.** El botón sigue gris, y la línea de debajo dice **Corrige el intervalo para continuar.**

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| `24h` | De 1 segundo a 365 días | No | No |

En la terminal, usa `modelshot watch SNAPSHOT --every 6h`, con `s`, `m`, `h`, `d` o `w` después del número.

### Número de ejecuciones

El número de instantáneas que crea la programación antes de terminar. Determina el número máximo de solicitudes que se pueden cobrar.

La opción se llama **Ejecuciones**. La primera ejecución cuenta, también con **Empezar ahora**. El panel dibuja un punto por cada ejecución, hasta 12, y un número como **+18** para las demás.

Con **Intervalo** en **1 día** y 7 ejecuciones, la programación dura una semana. Con **Rápido** son 7 veces 12, es decir, 84 solicitudes como máximo sin reintentos. La página de revisión muestra este total antes de empezar.

Todas las programaciones tienen un final. Para continuar después de la última ejecución, inicia otra.

Unas pocas ejecuciones muestran cuánto varía la puntuación mientras no ha cambiado nada. Sin ese dato no se puede valorar una bajada posterior.

Después de la última ejecución aparece **La programación ha terminado. Sus 7 ejecuciones están guardadas en «Instantáneas».** Eso no indica que se hayan calificado todas las respuestas. Busca la etiqueta **Parcial** en la lista de esa página.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| 7 | De 1 a 100.000 | No | No |

En la terminal, usa `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primera ejecución

Inicia la primera ejecución inmediatamente o después de un intervalo. En los dos casos cuenta para el número de ejecuciones.

- Con **Empezar ahora** marcado, la primera ejecución empieza al elegir **Iniciar programación**. Úsalo si la referencia es antigua, o para ver inmediatamente si funciona la conexión.
- Sin esa marca, la primera ejecución empieza después de un intervalo. Con **Intervalo** en **1 día**, es mañana a la misma hora. Úsalo si acabas de crear la referencia.

El panel muestra el efecto. Con 7 ejecuciones, una cada día, indica **Primera ejecución ahora, la última dentro de 6 días.** o **Primera ejecución dentro de 1 día, la última dentro de 7 días.**

No se puede indicar una hora del día. Para que haya una ejecución todas las mañanas a las nueve, inicia la programación a las nueve.

| Valor predeterminado | Valores admitidos | Se conserva con «Guardar como predeterminado» | Se guarda en la instantánea |
| --- | --- | --- | --- |
| Desactivado | Activado o desactivado | No | No |

En la terminal, `modelshot watch SNAPSHOT --every 6h --start-now` empieza inmediatamente.

### Programación activa

Muestra la hora de inicio de la próxima ejecución y el número de ejecuciones iniciadas. El resto de la aplicación se puede usar mientras la programación está activa.

Mientras hay una programación activa, la página **Programación** tiene la etiqueta **Activa** y muestra:

- **Próxima ejecución**, por ejemplo **dentro de 5 h 59 min**, o **En curso** y **Respuesta 4 de 12** durante una ejecución
- una fila de puntos para las 12 primeras ejecuciones, rellenos los de las que se han iniciado
- la cuenta, por ejemplo **2 de 7 ejecuciones iniciadas, una cada 6 horas**
- **Modelo**, que es el proveedor y el modelo
- **Se compara con**, que es la instantánea que repite la ejecución actual o la próxima: al principio la referencia, después la ejecución anterior
- **Clave de API**, si la programación conserva una copia de tu clave
- **Parada por gasto**, que es el importe que queda, si has definido [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd)

En la barra lateral, la palabra que aparece junto a **Programación** indica el estado desde cualquier página. **Activa** significa que la programación espera su próxima ejecución. Una cuenta como **3/12** significa que hay una ejecución en curso y que han llegado 3 de 12 respuestas. **Deteniendo** significa que has detenido la programación y que su última solicitud sigue en curso. Si la barra lateral solo muestra iconos, un punto sustituye a la palabra.

Los resultados se guardan en **Instantáneas** y no cambian la página en la que estás. Para ver qué ha cambiado, abre uno y elige **Comparar**. Se compara con la referencia.

**Detener programación** la termina en cualquier momento. Una ejecución en curso termina después de la solicitud actual, y sus respuestas se guardan en **Instantáneas**. Para modificar una programación, detenla e inicia otra. Solo puede haber una a la vez.

Entre dos ejecuciones puedes crear otras instantáneas. Si una sigue en curso a la hora de una ejecución programada, la programada espera. Si intentas iniciar una durante una ejecución programada, solo aparece **Ya hay una ejecución en curso.** Una ejecución iniciada por ti puede fallar o detenerse sin que termine la programación.

Si cierras Modelshot, aparece **¿Cerrar Modelshot?** con lo que terminaría, como el número de ejecuciones que quedan. **Mantener abierto** vuelve atrás, y **Cerrar** termina la programación. Si hay una ejecución en curso, la ventana sigue abierta hasta que se guardan las respuestas que han llegado, y después se cierra automáticamente. Consulta [Cerrar Modelshot](#closing-modelshot). La ventana se puede minimizar.

La programación también termina por sí sola. El mensaje aparece en la página **Programación** y, si estás en otra, también en ella.

- **La programación ha terminado. Sus 7 ejecuciones están guardadas en «Instantáneas».** Se han hecho todas las ejecuciones.
- **La programación se ha detenido.** Ha ocurrido un problema, que se indica a continuación.

| Texto que sigue a «La programación se ha detenido» | Significado |
| --- | --- |
| **El gasto comunicado por el proveedor ha llegado al umbral de parada de la sesión.** | Se ha agotado el importe en dólares estadounidenses. |
| **El proveedor no ha comunicado todo el coste de la última ejecución, así que la parada por gasto no puede funcionar.** | Faltaba un coste, o hay otra cuenta que paga una parte. Consulta el coste en tu cuenta antes de volver a empezar. |
| **La ejecución ha fallado o se ha detenido antes de tiempo. Comprueba el estado de las respuestas y la dirección del servidor antes de volver a empezar.** | No ha llegado completa ninguna respuesta, no se han enviado algunas preguntas, o una respuesta contenía tu clave de API y se ha descartado. |
| **No se ha podido calificar ninguna respuesta.** | Ha fallado toda la ejecución. A continuación aparece el motivo, como una clave rechazada. |

En los dos últimos casos, abre la instantánea más reciente y consulta sus [estados](#response-statuses). Consulta también [Las solicitudes fallan](#requests-fail). Las preguntas que quedan fuera por el [Máximo de solicitudes](#max-requests) no terminan una programación.

En la terminal, una línea muestra cuándo empieza la próxima ejecución, y Ctrl y C terminan la programación.

## Resultados

### Página de resultados

Muestra las puntuaciones de una instantánea o la comparación de dos, con acceso a todas las respuestas.

Una [instantánea](#glossary) es el registro guardado de una ejecución. Esta página se abre cuando termina una ejecución iniciada por ti, o cuando abres una instantánea. Si muestra **No hay ninguna instantánea abierta**, elige **Mostrar instantáneas** y selecciona una.

En la parte superior de la página:

- El nombre del modelo, el proveedor y la hora. La hora está en UTC, así que puede no coincidir con tu reloj. Deja el puntero sobre el nombre para verlo entero.
- **Simulada** señala respuestas predefinidas. **Parcial** señala una ejecución con respuestas que faltan o que están sin calificar. **Recuperada** señala una ejecución que se ha recompuesto después de una interrupción y tiene todas las calificaciones. Consulta [Etiquetas «Simulada» y «Parcial»](#simulated-and-partial-tags).
- **Volver a comprobar** abre el formulario para hacer otra vez las mismas preguntas. Consulta [Volver a comprobar](#recheck).
- **Compartir** crea una imagen para una publicación. Consulta [Compartir una imagen](#share-an-image).
- **Exportar informe** guarda el resultado en un solo archivo. Consulta [Exportar un informe](#export-a-report).
- El símbolo de marcador fija esta instantánea como [referencia](#baseline). En la propia referencia, elegirlo no cambia nada. Se deja de fijar en la [página de instantáneas](#snapshots-page).
- **Esta instantánea** y **Comparar** cambian entre una y dos instantáneas. Consulta [Comparar dos instantáneas](#compare-two-snapshots).

Debajo hay tres pestañas. Pulsa `1`, `2` o `3` para cambiar de pestaña cuando no estés escribiendo.

- **Resumen** contiene la conclusión principal, las puntuaciones y un mapa de todas las respuestas.
- **Respuestas** contiene el detalle de cada una. El número de al lado cuenta todas las respuestas o, en una comparación, las que han cambiado. Consulta [Respuestas](#answers).
- **Detalles** contiene los datos y los ajustes guardados. En una comparación se llama **Análisis** y contiene las cifras de cada tipo de pregunta.

La primera línea de **Resumen** es la conclusión, por ejemplo **3 de 12 respuestas han quedado por debajo del máximo** o **Las 12 respuestas han obtenido la puntuación máxima**. La puntuación máxima son todos los puntos. La línea solo cuenta las respuestas que tienen calificación. **Ninguna respuesta tiene puntuación todavía** significa que no hay nada calificado. **2 respuestas pendientes de tu evaluación** significa que hay respuestas abiertas que necesitan una [evaluación](#review-an-answer). El botón situado junto a la línea, como **Ver 3 respuestas**, **Ver 2 respuestas sin calificar** o **Evaluar 2 respuestas**, abre las que conviene leer primero.

Debajo están las dos puntuaciones, la de las [repetidas](#replay-score) y la de las [nuevas](#fresh-score), y después **Esta ejecución** y el [mapa de respuestas](#answer-map).

**Esta ejecución** indica el **Benchmark**, el número de **Preguntas** y el **Gasto**. En las ejecuciones simuladas, el gasto es **Ninguno, simulación**. Solo OpenRouter comunica lo que ha costado una solicitud. Con cualquier otro proveedor en la nube aparece **Gasto exacto no disponible**. Eso no significa que la ejecución haya sido gratuita, así que consulta allí tu cuenta. Con un servidor de este ordenador aparece **El servidor local no indica ningún cargo**.

En una comparación, [Prueba exacta](#interpreting-score-changes) ocupa el lugar de **Esta ejecución**, y la página añade [Advertencias](#caveats). **Volver a comprobar** y el marcador usan entonces la última instantánea.

Una instantánea de la primera versión de Modelshot no tiene pestañas. Muestra sus respuestas y su **Datos del archivo** en una sola página. Puedes leerla y exportarla, pero no volver a comprobarla.

En la terminal, `modelshot inspect SNAPSHOT` muestra una instantánea y `modelshot compare BASELINE LATEST` muestra dos.

### Comparar dos instantáneas

Compara dos instantáneas del mismo benchmark. La referencia es el punto de partida, y la última instantánea se compara con ella.

El método más fiable es [volver a comprobar](#recheck). La comprobación repite palabra por palabra las preguntas repetidas y añade otras nuevas. La comparación se abre cuando termina la ejecución. Si no ha llegado ninguna respuesta completa, solo se muestra la nueva instantánea.

Para comparar instantáneas que ya tienes:

1. Elige **Comparar** en la [página de instantáneas](#snapshots-page), o el selector **Comparar** en un resultado abierto.
2. En **Referencia**, abre la lista y elige la instantánea anterior. Al hacerlo, también queda fijada como referencia.
3. En **Última**, elige la posterior.

Cada lista empieza por la instantánea más reciente. Cada fila indica el modelo, el benchmark y la hora, porque solo se pueden comparar dos ejecuciones con las mismas preguntas. Dos instantáneas del mismo segundo muestran además el principio de su ID. Un campo muestra **Selecciona una instantánea guardada** mientras no hayas elegido nada, y una lista vacía muestra **Todavía no hay instantáneas guardadas.** Cuando ya hay una referencia, el símbolo **Comparar con la referencia** de cualquier otra fila de la página de instantáneas abre la comparación directamente.

Para cambiar después cualquiera de las dos, elige el título de la comparación, que tiene una flecha pequeña junto al nombre del modelo. Debajo se abren las dos listas. Se cierran cuando eliges una instantánea o haces clic en otro sitio.

Los botones de carpeta, **Elegir archivo de la referencia…** y **Elegir archivo de la última…**, abren un archivo de otra ubicación. Si lo usas como referencia, solo queda fijado hasta que cierras la aplicación.

La primera línea de la comparación cuenta las preguntas repetidas, por ejemplo **2 de 6 preguntas repetidas han bajado de puntuación**. Si alguna ha bajado, la línea cuenta esas, aunque otras hayan subido. La línea siguiente indica el resto. También indica cuántas respuestas quedan excluidas porque están pendientes de tu [evaluación](#review-an-answer), han perdido la calificación o se han calificado de otra manera que antes. El botón abre las respuestas que han cambiado. **Sin puntuaciones comparables en las repetidas** significa que ninguna pregunta repetida se ha calificado de la misma manera en las dos. **Las mismas respuestas, calificadas de nuevo** significa que una instantánea es una copia de la otra, evaluada o calificada de nuevo. En ese caso el modelo solo ha respondido una vez, así que una puntuación distinta no dice nada de él.

Puede aparecer uno de estos avisos en un recuadro ámbar: **Has elegido la misma instantánea en los dos lados.** o **Cobertura parcial. Las puntuaciones y los cambios usan solo lo que está calificado en las dos ejecuciones. Las respuestas que faltan pueden sesgarlos.**

Puedes comparar modelos y ajustes distintos, pero las preguntas tienen que ser las mismas y haberse hecho de la misma manera. Si no es así, aparece **Estas instantáneas no se pueden emparejar, porque sus preguntas o la forma de hacerlas no son las mismas.** Una tabla marca entonces cada parte como **Igual** o **Diferente**:

| Parte | Qué tiene que coincidir |
| --- | --- |
| **Respuestas** | Las dos simuladas o las dos reales. |
| **Benchmark** | Tamaño, nivel, tareas adicionales, archivo de benchmark y generador. |
| **Semilla de las repetidas** | El número que determinó las preguntas repetidas. |
| **Intentos** | Cuántas veces se hizo cada pregunta. |
| **Reglas de calificación** | La versión de esas reglas. |

El generador es la parte de Modelshot que escribe las preguntas integradas. Dos textos de **Benchmark** pueden parecer iguales y aun así ser distintos, por ejemplo en las tareas adicionales.

Estas diferencias no se pueden corregir en los archivos guardados. Abre una de las dos instantáneas y elige **Volver a comprobar**. Consulta [Las instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

Si no hay ninguna tabla, uno de los archivos es de la primera versión de Modelshot. No se puede comparar con uno más reciente, así que crea una nueva instantánea como punto de partida. Si los dos archivos son de la primera versión, **Exportar informe** los compara en un archivo.

En la terminal, usa `modelshot compare BASELINE LATEST`, por ejemplo `modelshot compare baseline latest`.

### Puntuación de las repetidas

La puntuación media de las preguntas que se repiten palabra por palabra en cada comprobación. Es la puntuación que se compara a lo largo del tiempo, porque cada respuesta se empareja con una anterior a la misma pregunta.

La puntuación se calcula así:

- Una respuesta obtiene una parte de sus puntos. Con 3 de 4 puntos obtiene un 75 %.
- Una pregunta que se ha hecho varias veces obtiene la media de sus intentos calificados.
- La puntuación es la media de todas las preguntas que tienen calificación. Todas las preguntas tienen el mismo peso.

Si una ejecución está incompleta, primero aparece el recuento y después la puntuación: **4/6 calificadas** en letra grande y, debajo, en ámbar, **100,0 % en las respuestas calificadas**. La barra solo ocupa entonces la proporción de respuestas con calificación, y una línea discontinua representa el resto. **No hay puntuación sin una respuesta calificada** significa que no hay nada con lo que calcular la media. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

En una comparación de dos ejecuciones completas también aparecen:

- el cambio en puntos porcentuales, escrito **pp**, con un signo más o menos. De 100,0 % a 64,0 % son −36,0 pp.
- un símbolo: una flecha hacia abajo si ha bajado, una flecha hacia arriba si ha subido, un signo igual si no hay cambio
- la puntuación anterior, como **Antes: 100,0 %**, y una barra de 0 a 100 % con una marca en esa puntuación. La parte perdida aparece en rojo y la ganada, en verde.

Si a una de las dos ejecuciones le faltan calificaciones, el propio cambio aparece en letra grande. Debajo se indican las puntuaciones anterior y posterior, y en cuántas preguntas se basan, como **en las 5 preguntas calificadas de la misma manera en las dos ejecuciones**. Si cada pregunta se ha hecho varias veces, la línea cuenta los intentos. Se excluyen las respuestas que solo están calificadas en una ejecución. Si la puntuación de cada ejecución por separado es otra, aparece en **Todas las respuestas calificadas:**. Para comparar, usa la primera pareja de puntuaciones.

También se excluye una respuesta calificada con otro método que antes, por ejemplo por una persona en lugar de la calificación automática.

En un benchmark pequeño, la puntuación cambia a saltos grandes. Con seis preguntas repetidas, perder una pregunta supone unos 17 puntos. Lee [Cómo interpretar los cambios de puntuación](#interpreting-score-changes) antes de fiarte de una diferencia.

En la terminal, `modelshot inspect SNAPSHOT` y `modelshot compare BASELINE LATEST` la muestran, siempre con el número de respuestas calificadas.

### Puntuación de las nuevas

La puntuación media de las preguntas que se generan o se seleccionan de nuevo en cada ejecución. Muestra si un resultado se mantiene con preguntas que no estaban en la instantánea anterior.

Las preguntas nuevas siguen los mismos patrones que las repetidas, con otros números y otras palabras. En un benchmark de un archivo son otras variantes de sus preguntas. La puntuación se calcula y se muestra como la [puntuación de las repetidas](#replay-score), también cuando faltan respuestas.

Lee las dos puntuaciones juntas. Si bajan las dos, la bajada no se limita a las preguntas repetidas. Si solo baja una, la causa puede estar en unas pocas preguntas concretas, así que lee primero esas respuestas.

Las preguntas nuevas de dos ejecuciones suelen ser distintas, así que ninguna respuesta tiene pareja con la que compararse. La comparación usa en su lugar grupos de la misma categoría, habilidad y nivel, y da más peso a los grupos más grandes. Excluye los grupos que no tienen ninguna respuesta calificada en uno de los lados o que se han calificado con métodos distintos. Si se excluye algún grupo, aparece **en las habilidades calificadas de la misma manera en las dos ejecuciones**. Si no queda ninguno, aparece una raya con **Ninguna habilidad está calificada de la misma manera en las dos ejecuciones**.

Ten en cuenta:

- No hay prueba exacta para las nuevas, y a menudo falta el intervalo de incertidumbre. El intervalo requiere al menos 12 preguntas calificadas en cada lado y dos en cada grupo. **Rápido** nunca tiene tantas, y **Estándar** solo con un [nivel](#difficulty) fijo. Una [tarea adicional](#extra-tasks) calificada elimina el intervalo con cualquier tamaño, porque es un grupo de una sola pregunta.
- Si las dos instantáneas tienen por casualidad algunas preguntas nuevas en común, los valores solo describen esas ejecuciones.
- Un benchmark con preguntas fijas no tiene preguntas nuevas, así que esta puntuación no aparece.

Sin tareas adicionales, **Rápido** tiene 6 preguntas nuevas, **Estándar** tiene 25 y **Exhaustivo** tiene 50. Consulta [Tamaño del benchmark](#benchmark-size).

En la terminal aparece debajo de la puntuación de las repetidas. `modelshot compare BASELINE LATEST --fresh` muestra también las respuestas de las nuevas.

### Cobertura de respuestas calificadas

La proporción de respuestas previstas que tienen calificación. Las que faltan y las que están sin calificar no entran en la puntuación, así que una puntuación alta con poca cobertura puede ser engañosa.

El texto situado junto a cada puntuación tiene este significado:

| Texto | Significado |
| --- | --- |
| **25/25 calificadas** | Todas las respuestas previstas tienen calificación. |
| **4/6 calificadas** en letra grande | Dos de seis no tienen calificación. La puntuación de las otras cuatro está debajo. |
| **6/6 calificadas en cada ejecución** | En una comparación: las dos ejecuciones están completas. |
| **6/6 calificadas antes, 4/6 después** | En una comparación: a la última instantánea le faltan dos calificaciones. |

Los números cuentan respuestas. Una pregunta con tres intentos cuenta tres veces. Un símbolo de advertencia y un texto en ámbar significan que falta al menos una calificación, y la instantánea tiene la etiqueta **Parcial**.

Un ejemplo: de 12 respuestas previstas, 8 son correctas y 4 no han llegado. La puntuación de las respuestas calificadas es 100 %. Con las 12 respuestas podría haber sido cualquier valor entre 67 % y 100 %.

Una respuesta no tiene calificación por uno de estos tres motivos:

- No ha llegado, o no ha llegado completa. Consulta [Estados de las respuestas](#response-statuses).
- Es una respuesta abierta que nadie ha evaluado todavía. Consulta [Evaluar una respuesta](#review-an-answer).
- Es un programa que no se ha ejecutado o que ha tardado demasiado. Consulta [Ejecución de código](#code-execution).

Las respuestas que faltan no se vuelven a pedir más tarde. Corrige la causa y crea una nueva instantánea. Las instantáneas parciales no aparecen en el [historial de puntuaciones](#score-history).

En la terminal, cada puntuación aparece junto al número de respuestas calificadas y previstas. `modelshot inspect SNAPSHOT --only ungraded --list` enumera las respuestas sin calificación.

### Aciertos con formato incorrecto

El número de respuestas con el contenido correcto que solo han perdido puntos por el formato, por ejemplo un número en negrita cuando la pregunta pide únicamente el número. La puntuación no cambia.

Modelshot vuelve a examinar cada respuesta que ha perdido puntos con **Texto exacto** o **Campos JSON**. Encuentra la respuesta final en negrita, en un bloque de código, después de **The answer is** o en la última línea de una explicación, sin usar la respuesta esperada. Solo después compara las dos.

| Línea bajo la puntuación | Significado |
| --- | --- |
| **Aciertos con formato incorrecto: 3** | En tres casos la respuesta final es la esperada. En el mapa y en la lista aparecen como **Solo formato**. |
| **Respuestas poco claras: 1** | En un caso no se puede determinar con seguridad cuál es la respuesta final, como en **42 or 43**, **not 42**, **42 milliseconds** o **I do not know**, o el final da un valor distinto del principio. Nunca cuenta como correcta. En la lista aparece como **Poco clara**. |

Cada línea aparece solo si hay algo que contar. Una [respuesta corta](#grading) no se revisa por segunda vez, porque su forma no resta puntos.

En una comparación, cada línea muestra los números de las dos ejecuciones. Si la puntuación baja mientras el primer número sube, los puntos perdidos pueden deberse al formato y no al contenido. Lee esas respuestas antes de sacar conclusiones.

Las respuestas poco claras solo se cuentan en el benchmark integrado y con **Campos JSON**. Ahí, todas las demás respuestas que perdieron puntos dan otro resultado. En un benchmark de un archivo, Modelshot no sabe qué formato tiene un texto exacto, así que una respuesta sin contar puede ser incorrecta o poco clara.

En la terminal, `modelshot inspect SNAPSHOT` muestra los dos números junto a las puntuaciones, por ejemplo **25/25 graded, 3 format-only misses, 1 unclear**, para toda la ejecución y para cada categoría. `--skills` los muestra para cada habilidad y `modelshot compare BASELINE LATEST`, para las dos ejecuciones.

### Cómo interpretar los cambios de puntuación

Presenta una prueba exacta y un intervalo del 95 % para las preguntas repetidas. Un valor p pequeño indica que ese reparto es poco probable por azar, no que el modelo haya cambiado.

Un modelo puede responder de forma distinta con los mismos ajustes. La sección **Prueba exacta** aparece junto a las puntuaciones de una comparación y solo se refiere a las repetidas.

La prueba exacta es la prueba de McNemar. Cuenta las respuestas que han pasado de la puntuación máxima a una menor, o al revés, y calcula p: la probabilidad de un reparto al menos tan desigual, en cualquiera de los dos sentidos, si ganar y perder fueran igual de probables. Con nueve perdidas y ninguna ganada, p es 0,0039 y aparece como **el 0,39 % de las veces (p = 0,0039).** Con dos perdidas y ninguna ganada, p es 0,5. El punto de la escala marca p.

| Veredicto | Significado |
| --- | --- |
| **Poco probable si nada ha cambiado** | p es del 5 % o menos, a la izquierda de la línea discontinua **Umbral del 5 %**. |
| **No concluyente** | No se puede descartar la variación aleatoria. |
| **Sin datos para la prueba** | Ninguna respuesta ha pasado de la puntuación máxima a una menor ni al revés. |
| **Sin prueba exacta** | Cada pregunta se ha hecho varias veces, ninguna se ha calificado de la misma manera en las dos ejecuciones o las dos instantáneas contienen las mismas respuestas. |

Los repartos más pequeños que quedan por debajo del umbral son 6 a 0, 8 a 1 y 10 a 2. Con seis preguntas repetidas, las seis tienen que cambiar en el mismo sentido. Usa **Estándar** o **Exhaustivo** para detectar cambios más pequeños.

El **Intervalo exploratorio del 95 %** estima cuánto depende el cambio medio de las preguntas seleccionadas. Es un intervalo bootstrap con 4000 remuestreos de las preguntas comparadas. Si todo el intervalo está por debajo de cero, casi todos los remuestreos muestran una bajada. Si incluye el cero, el sentido del cambio es incierto. **Sin intervalo del 95 %** indica el motivo: menos de 12 preguntas comparadas, o muy poca variación en los cambios.

**Poco probable si nada ha cambiado** no significa:

- Que se haya cambiado el modelo. Los ajustes, la carga del proveedor y el enrutamiento de las solicitudes también pueden afectar a las respuestas.
- Que p sea la probabilidad de que no haya cambiado nada.
- Que el cambio sea grande o permanente.

**No concluyente** no significa que no haya cambiado nada. Puede que el benchmark sea demasiado pequeño para detectar el cambio.

Las preguntas del mismo tipo pueden fallar juntas, así que la prueba puede exagerar la evidencia. Si comparas muchas veces, hasta una de cada 20 comparaciones queda por debajo del umbral aunque no haya cambiado nada.

La prueba no tiene en cuenta los cambios entre puntuaciones parciales, como de 75 % a 50 %. El intervalo sí los incluye, así que los dos resultados pueden no coincidir.

En la terminal, `modelshot compare BASELINE LATEST` muestra el mismo veredicto con p y los recuentos en los que se basa.

### Mapa de respuestas

Muestra todas las respuestas como símbolos, agrupadas por categoría. Selecciona un símbolo para abrir la respuesta.

La tarjeta se llama **Todas las respuestas**. Cada fila es una categoría, y cada columna corresponde a **Repetidas** o **Nuevas**. La puntuación aparece delante de los símbolos, y en una comparación aparecen la anterior y la posterior. En ese caso, un símbolo relleno indica una diferencia con la referencia.

| Símbolo | Aspecto | Significado |
| --- | --- | --- |
| **Ha bajado de puntuación** | Rojo relleno, flecha hacia abajo | Menos puntos que en la referencia. |
| **Ha subido de puntuación** | Verde relleno, flecha hacia arriba | Más puntos que en la referencia. |
| **Ha perdido la calificación** | Ámbar relleno, raya | Calificada en la referencia, sin calificar ahora. |
| **Ahora calificada** | Gris relleno, signo más | Sin calificar en la referencia, calificada ahora. |
| **Otro método de calificación** | Gris relleno, dos flechas | Calificada en las dos ejecuciones, pero con otro método, por ejemplo antes por una regla y ahora por una persona. Las dos puntuaciones no se comparan. |
| **Puntuación máxima** | Verde pálido, marca de verificación | Todos los puntos. |
| **Por debajo del máximo** | Rojo pálido, cruz | Al menos un punto perdido. |
| **Solo formato** | Contorno rojo, líneas de texto | Contenido correcto en un formato incorrecto. Aun así pierde puntos. |
| **Sin calificar** | Contorno ámbar discontinuo, raya | Sin puntuación. No cuenta como incorrecta. Una respuesta abierta pendiente de tu [evaluación](#review-an-answer) también tiene este aspecto, incluso si tenía calificación en la referencia. |
| **Misma puntuación** | Gris, signo igual | Aparece junto a una puntuación, nunca en el mapa. |

Con muchas respuestas, los símbolos se reducen y pierden sus iconos. Entonces, un triángulo hacia abajo indica que la respuesta ha bajado de puntuación, uno hacia arriba que ha subido, un círculo relleno que ha perdido la calificación, un anillo que ahora está calificada y un rombo que se ha calificado con otro método. Un cuadrado pálido indica la puntuación máxima, y uno con contorno una puntuación por debajo del máximo. Un contorno con una línea dentro indica un fallo solo de formato, y uno discontinuo una respuesta sin calificar.

La línea situada encima del mapa explica los símbolos que aparecen y los cuenta, por ejemplo **2 han bajado de puntuación** o **2 han perdido la calificación**. Los fallos solo de formato aparecen allí como **con fallo solo de formato**, y las respuestas con otro método como **calificadas de otra manera**.

Deja el puntero sobre un símbolo para ver el ID de la pregunta, la habilidad y la puntuación. Elígelo para leer la respuesta. Con el teclado, pulsa Tab hasta que un símbolo del mapa tenga un contorno, muévete con las teclas de flecha y pulsa Intro.

En una comparación:

- Una respuesta repetida con la misma puntuación que antes tiene un símbolo pálido o con contorno, que muestra esa puntuación.
- La columna de las nuevas muestra solo la **última ejecución**. Un símbolo de esa columna se abre en **Esta instantánea**, porque no tiene una respuesta anterior.
- El mapa cuenta respuestas, mientras que la primera línea de la página cuenta preguntas. Los números difieren cuando las preguntas tienen varios intentos o cuando una respuesta se ha calificado con otro método que antes.

En la terminal, `modelshot inspect SNAPSHOT --list` muestra una línea por cada respuesta.

### Advertencias

Enumera las advertencias de la comparación actual. Una puntuación más baja puede tener varias causas y no demuestra que el modelo haya cambiado.

La lista aparece junto al mapa de respuestas o, en una ventana estrecha, debajo de él. Contiene lo que se ha detectado en estos dos archivos, como datos simulados, respuestas excluidas o preguntas nuevas que están en las dos ejecuciones. [Limitaciones de una comparación](#limits-of-a-comparison) explica cada línea.

Hay una advertencia que siempre se aplica: **Una sola comparación no basta para concluir que un modelo ha cambiado de forma duradera. Vuelve a comprobar para ver si la diferencia se mantiene.**

Si hay ajustes distintos, la lista incluye una línea como **Hay 2 ajustes distintos entre las dos ejecuciones.** Selecciona **Ver ajustes** para abrirlos en la pestaña **Análisis**, en **Ajustes distintos**.

Para investigar una puntuación más baja:

1. Comprueba la [cobertura](#graded-coverage). Las respuestas que faltan pueden cambiar una puntuación.
2. Comprueba los ajustes distintos. Un límite de salida más bajo puede cortar respuestas.
3. Lee las respuestas que han cambiado. Un error de formato no es lo mismo que una respuesta incorrecta.
4. Comprueba la [prueba exacta](#interpreting-score-changes).
5. Comprueba si las [nuevas](#fresh-score) han cambiado en el mismo sentido.
6. Vuelve a comprobar en otro momento.

Comunica lo observado, no una causa. «Nueve de 25 preguntas repetidas han bajado de puntuación en esta fecha con estos ajustes» es algo que respaldan los archivos. «El modelo ha empeorado» no lo es.

En la terminal, `modelshot compare BASELINE LATEST` muestra las mismas advertencias.

### Respuestas

Muestra la lista de respuestas junto a la que está seleccionada. Usa los filtros, la búsqueda y las teclas de flecha para pasar de una respuesta a otra.

Los filtros están debajo del campo de búsqueda. Cada uno indica su número de respuestas:

| Filtro | Qué muestra |
| --- | --- |
| **Con cambios** | Solo en una comparación: otra puntuación, una calificación ganada o perdida, u otro método de calificación. |
| **Por debajo del máximo** | Respuestas que han perdido al menos un punto. |
| **Sin calificar** | Respuestas sin puntuación. |
| **Todas** | Todas las respuestas. |

**Por debajo del máximo** y **Sin calificar** solo aparecen cuando hay respuestas de ese tipo. La lista se abre con el primer filtro de esta tabla que contenga alguna. Si eliges otro, se mantiene hasta que abras otra instantánea.

Una comparación solo muestra las respuestas repetidas, porque las preguntas nuevas son distintas en cada ejecución. Para leer las respuestas de las nuevas, elige **Esta instantánea**.

**Buscar respuestas** busca en los ID de las preguntas, las categorías y las habilidades, no en el texto de las respuestas. En tu propio benchmark también encuentra las primeras palabras de una pregunta, que son su nombre en la lista. El texto se mantiene hasta que lo borras, abres otra instantánea o eliges una respuesta en **Resumen**. Si una respuesta que esperas no está en la lista, comprueba primero este campo. Cuando no hay coincidencias, aparece **Ninguna respuesta coincide** y puedes elegir **Borrar búsqueda**. Si es solo el filtro lo que oculta las coincidencias, aparece **Ninguna respuesta coincide con este filtro** y puedes elegir **Buscar en todas las respuestas**.

Cada fila muestra el símbolo, la habilidad, la puntuación o **Sin calificar**, y el ID de la pregunta. Si las preguntas se han hecho varias veces, después del ID aparece el intento, como **intento 2**, o **2/3** en una lista estrecha. Una nota breve indica lo que tiene de especial: la puntuación anterior, como **antes: 100,0 %**, **Ahora sin calificar**, **Ahora calificada**, **Otro método de calificación**, **Solo formato**, **Poco clara**, **Por evaluar**, **Sin calificar** o un [estado de la respuesta](#response-statuses). **Por evaluar** señala una respuesta abierta pendiente de tu [evaluación](#review-an-answer).

Para moverte por la lista:

- Pulsa la flecha hacia abajo o J para ir a la respuesta siguiente, y la flecha hacia arriba o K para ir a la anterior. Mientras escribes en el campo de búsqueda, solo funcionan las flechas.
- También puedes usar los dos botones de flecha situados encima del detalle, **Respuesta siguiente** y **Respuesta anterior**. A su lado, **3 de 12** es tu posición en la lista.

Arrastra la línea que separa la lista del detalle para dar más espacio a una de las dos partes. El ancho se conserva. Haz doble clic en la línea para recuperar el ancho inicial. Con el teclado, pulsa Tab hasta que la línea quede marcada y después la flecha izquierda o derecha.

En la terminal, `modelshot inspect SNAPSHOT --list` las enumera. Añade `--only below` o `--only ungraded` para ver solo una parte. `modelshot compare BASELINE LATEST --only changed` muestra las que han cambiado.

### Detalle de una respuesta

Muestra la pregunta, la respuesta esperada, la respuesta del modelo y el motivo de cada punto perdido.

Las primeras líneas indican la habilidad, la categoría, el ID de la pregunta y, si hay varios, el intento. Debajo de ellas:

- **Pregunta** es el texto que se ha enviado al modelo.
- **Respuesta esperada** es la respuesta correcta conocida. El modelo nunca la ha recibido. El texto gris de debajo la explica.
- **Respuesta del modelo** es lo que se ha recibido, exactamente como está guardado. Los signos que el modelo ha usado para la negrita, los títulos o el código aparecen tal cual, sin convertirse en formato. Una línea larga continúa en la siguiente si la ventana es demasiado estrecha. **Texto vacío** significa que no tenía ningún carácter.
- **Motivo de la puntuación** enumera cada regla con sus puntos, como **1/1 Respuesta exacta**. Cuando se ha perdido un punto, también muestra qué se esperaba y qué se ha encontrado.

Puedes seleccionar cualquier parte de estos textos, y cada uno tiene un botón que lo copia entero. Un texto de más de 24 líneas o de unas 3200 letras aparece acortado hasta que eliges **Mostrar las 40 líneas** o **Mostrar todo el texto**. **Mostrar menos** lo vuelve a acortar.

Junto a **Motivo de la puntuación** se indica quién ha calificado la respuesta: **Calificación automática**, **Evaluación humana** o **Modelo juez**. Consulta [Calificación](#grading).

En una comparación, **Antes** y **Después** aparecen uno al lado del otro con sus puntuaciones, o uno debajo del otro si hay poco espacio. Las líneas que difieren tienen un fondo de color y una barra a la izquierda, y las palabras que difieren tienen un fondo más intenso. El color no afecta a la puntuación. Si no hay ninguna diferencia, aparece **Las dos respuestas son idénticas, carácter por carácter.** Un cambio que no se ve tiene su propia línea: **Las palabras son idénticas. Solo difieren los saltos de línea, como uno al final.**

Si no se ha recibido nada, aparecen **Sin respuesta** y el [estado](#response-statuses). Una respuesta cortada o sin confirmar se muestra, pero **Sin puntuación** indica que está excluida. En una respuesta completa, **Sin puntuación** indica uno de estos motivos:

| Mensaje | Significado |
| --- | --- |
| **A la espera de que una persona o un modelo juez la evalúe por criterios.** | Una respuesta abierta necesita una [evaluación](#review-an-answer). |
| **En esta ejecución no estaba permitido ejecutar código, así que este programa se ha guardado sin ejecutarlo.** | La casilla de [ejecución de código](#code-execution) no estaba marcada. |
| **El entorno aislado no estaba disponible o ha fallado, así que este programa no tiene puntuación. El diagnóstico indica el motivo.** | El entorno protegido para los programas, que necesita Docker, no estaba preparado o ha fallado. Consulta [Ejecución de código](#code-execution). |
| **Se ha agotado el tiempo del entorno aislado. Sin puntuación de corrección.** | El programa ha tardado demasiado. |

Algunas partes están plegadas. Elige una línea para desplegarla:

- **28 criterios más han perdido puntos** y **3 criterios han obtenido todos los puntos** acortan una lista larga de reglas.
- **Metadatos de la respuesta** contiene el estado, el nombre del modelo, la versión y el número de solicitud recibidos, el tiempo en milisegundos, los tokens, los intentos anteriores que han fallado y el cargo comunicado, si lo hay. Los tokens son los fragmentos de texto que cuentan los proveedores. **desconocido** significa que el proveedor no ha dado el dato.
- **Pruebas y diagnóstico** contiene los casos de prueba de un programa. Encima aparece el caso más sencillo que ha fallado, como **Caso fallido más pequeño, puntuable** o **Caso fallido más pequeño, de diagnóstico**. Los casos de diagnóstico son pruebas adicionales que nunca cambian la puntuación.
- **Original e historial de evaluaciones** contiene todas las calificaciones anteriores.
- **Respuestas del juez no utilizables (calificación sin cambios)** contiene las respuestas de un [modelo juez](#ai-judge) que no se han podido usar.

Una respuesta completa pendiente de calificación tiene el botón **Evaluar esta respuesta**. En **Esta instantánea**, una que ya tiene calificación muestra **Evaluar respuesta**. Consulta [Evaluar una respuesta](#review-an-answer).

En la terminal, `modelshot inspect SNAPSHOT --task ID` muestra este detalle. `--text` muestra la pregunta y las respuestas tal como se escribieron, y `--field answer` solo uno de estos textos.

### Estados de las respuestas

El resultado de cada solicitud y el motivo por el que una respuesta puede no tener calificación. Las solicitudes fallidas nunca se califican como respuestas incorrectas.

| Estado | Qué ha pasado | Qué puedes hacer |
| --- | --- | --- |
| **Completa** | La respuesta ha llegado entera. | Nada. Si no tiene calificación, consulta [Detalle de una respuesta](#evidence-for-one-answer). |
| **Sin respuesta** | La hoja de respuestas no tenía ninguna aquí. | Rellénala y vuelve a importarla. Consulta [Importación de respuestas](#manual-import). |
| **Tiempo agotado** | La respuesta ha tardado demasiado. | Aumenta el [Tiempo de espera](#timeout). |
| **Límite del proveedor** | Has enviado solicitudes con más frecuencia de la que permite el proveedor. | Espera o aumenta los [Reintentos](#retries). |
| **Error de conexión** | La solicitud ha fallado por el camino. | Comprueba la red o tu servidor local. |
| **Error del proveedor** | El proveedor ha devuelto un error. | Lee su código, como `HTTP 500`, en **Metadatos de la respuesta**. |
| **Negativa a responder** | El proveedor ha comunicado una negativa o un filtro. | Lee el texto, si lo hay. |
| **Cortada** | Se ha cortado en el límite de salida, o en el tamaño que admite el modelo. | Aumenta el [Límite de tokens de salida](#output-token-cap). Si han llegado menos tokens que ese límite, el modelo necesita un contexto más largo. |
| **Límite de la ejecución** | No se ha enviado. La ejecución ha llegado a un límite establecido por ti. | Aumenta el [Máximo de solicitudes](#max-requests) o el [límite en USD](#stop-after-reported-usd). |
| **Cancelada** | La ejecución se ha detenido antes de esta pregunta. | Deja que termine la próxima ejecución. |
| **Interrumpida** | La ejecución ha terminado antes de que se guardara la respuesta. | Repite la ejecución. |
| **No enviada** | La ejecución se ha detenido después de fallos anteriores. | Busca la causa en las respuestas anteriores que han fallado. |
| **Descartada** | La respuesta contenía tu clave de API y no se ha conservado. | Comprueba el servidor y el prompt del sistema. Plantéate usar una clave nueva. |
| **Sin confirmar** | Un servidor local no ha indicado que la respuesta estuviera completa. | Lee el texto. Se conserva, pero no se califica. |
| **Respuesta no válida** | La respuesta no tenía texto utilizable o superaba los 32 KiB, unas 32.000 letras. O bien un proveedor en la nube la ha terminado de una manera que Modelshot no reconoce. | Lee el texto, si lo hay. Comprueba la [dirección](#server-address) de un servidor local. |

Un límite en USD también detiene la ejecución después de una solicitud cuyo coste no se ha comunicado, o que se ha cobrado en una cuenta vinculada. En ese caso, aumentar el límite no sirve. El mensaje que aparece al terminar indica cuál de las dos cosas ha ocurrido. Una cuenta vinculada es una clave propia que has introducido en la página de OpenRouter.

El detalle de una respuesta, **Metadatos de la respuesta** y el [Datos del archivo](#record) usan un nombre más largo para cuatro de ellos: **Omitida por el límite de solicitudes o la parada por gasto**, **No enviada tras fallos anteriores**, **Repetía una credencial (respuesta descartada)** y **Motivo de finalización desconocido (sin confirmar que esté completa)**.

La ejecución se detiene después de una clave rechazada, una respuesta descartada o tres fallos iguales seguidos. Solo cuentan como fallos de este tipo **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** y **Error del proveedor**. Después de **Respuesta no válida**, **Cortada** o **Negativa a responder** continúa con la pregunta siguiente. Cuando ya ha llegado alguna respuesta, continúa también después de una pregunta que no cabe en el contexto del modelo, o para la que al ordenador le falta memoria. También se detiene cuando el proveedor pide una espera de más de 30 segundos, o mayor que tu tiempo de espera. Las preguntas restantes pasan a **No enviada**, también cuando la causa ha sido un límite de solicitudes.

> Una solicitud que ha fallado puede haberse cobrado de todos modos. Esto se aplica sobre todo a **Tiempo agotado** e **Interrumpida**.

El estado de un archivo guardado no se puede cambiar. Corrige la causa y después vuelve a comprobar o crea una nueva instantánea. [Las solicitudes fallan](#requests-fail) explica las causas en detalle.

En la terminal, `modelshot inspect SNAPSHOT --only ungraded` muestra el estado de cada respuesta sin calificación y el motivo que ha dado el proveedor.

### Calificación

La mayoría de las respuestas se califican con reglas fijas, así que la misma respuesta obtiene siempre la misma puntuación. Las respuestas abiertas las evalúa una persona o un modelo juez.

Cada pregunta tiene una de estas reglas:

| Regla | Puntos | Cómo se obtienen |
| --- | --- | --- |
| **Texto exacto** | 1 | Los mismos caracteres que la respuesta esperada. Un espacio o una palabra de más hacen perder el punto. |
| **Campos JSON** | 1 por el formato, 1 por campo | Exactamente los campos que se pedían, cada uno con el valor correcto. |
| **Respuesta corta** | 1 | La respuesta final del modelo es correcta, como en «The answer is: 42». Sin palabras así, la respuesta tiene que estar sola en la primera línea o en la última, o en una frase que repita la pregunta. Las mayúsculas y el formato de un número no importan. La unidad que nombra la pregunta puede faltar, y una opción cuenta con su letra o con su texto. |
| **Respuesta abierta** | 1 por criterio | Una persona o un modelo juez indica que se cumple. |
| **Programa en Rust** | 31 | El programa se ejecuta, y cada uno de los 30 casos de prueba es correcto. |

JSON es una forma estricta de escribir valores con nombre, como `{"total": 7}`. Algunos benchmarks del marketplace usan **Respuesta corta**, y también pueden usarla [tus propias preguntas](#grading-method). Rust es un lenguaje de programación. Un programa que no se puede compilar o que se detiene con un error no obtiene ningún punto. Un programa que no se ha ejecutado no tiene calificación.

**Respuesta corta (BBEH v1)** es la primera versión de esa regla. El [Ejemplo público](#public-example) y las versiones anteriores de los benchmarks compartidos la mantienen, para que sus puntuaciones sigan siendo comparables. Lee lo que sigue a `The answer is` o a `The final answer is`, con dos puntos o sin ellos y escrito exactamente así, o bien una primera línea que sea solo la respuesta. Con ella, `Answer: 42` y `**The answer is:** 42` no obtienen ningún punto, y `1,000` no es igual que `1000`.

**Sin puntuación** en lugar de los puntos significa que no había nada que calificar o que todavía no la ha evaluado nadie. Esa respuesta no entra en la media. Consulta [Cobertura de respuestas calificadas](#graded-coverage).

En el benchmark integrado, las preguntas de JSON y de normativa usan **Campos JSON**, y las demás usan **Texto exacto**. Las [tareas adicionales](#extra-tasks) añaden una reparación de código con campos JSON, una respuesta abierta y un programa en Rust. La puntuación de una respuesta son sus puntos divididos entre los puntos posibles.

Una respuesta puede tener el contenido correcto y perder puntos por el formato, por ejemplo un número correcto entre marcas de código. Los puntos no se recuperan, porque la pregunta pedía ese formato. Con **Texto exacto** y **Campos JSON**, una línea debajo de **Motivo de la puntuación** distingue las dos cosas, como **Contenido correcto · Formato incorrecto**, e indica el motivo:

- **correcto** o **incorrecto** después de **Contenido** indica si el contenido de la respuesta era correcto.
- Después de **Formato**, indica si el formato era correcto.
- **poco claro** significa que la respuesta no da un único resultado final.
- **sin verificar** significa que esta verificación no ha podido determinarlo.

**Leída como** cita la respuesta final que se ha encontrado, si el texto contiene algo más. Si el contenido es correcto, la respuesta queda marcada como **Solo formato** y [se cuenta junto a la puntuación](#right-answers-in-the-wrong-format).

Una [evaluación](#review-an-answer) sustituye a la calificación automática. La original se conserva en el archivo.

En la terminal, `modelshot inspect SNAPSHOT --task ID` muestra cada regla y sus puntos.

### Evaluar una respuesta

Registra tu propia evaluación de una respuesta. Úsala para las respuestas abiertas, que no tienen puntuación automática, o para sustituir una calificación automática.

1. Abre la instantánea, elige **Esta instantánea**, después **Respuestas**, y selecciona la respuesta. En una comparación también puedes evaluar una respuesta pendiente. Al guardar, sales de la comparación y se abre la nueva instantánea.
2. Elige **Evaluar esta respuesta** si está pendiente de calificación, o **Evaluar respuesta** si ya tiene una. Solo tienen este botón las respuestas con el estado **Completa**. En una ventana ancha, el formulario muestra al lado la respuesta del modelo, la pregunta y la respuesta esperada.
3. Escribe tu nombre o tus iniciales en **Nombre del evaluador**.
4. En cada criterio, elige **No cumple** o **Cumple**. Al principio no hay nada seleccionado.
5. Escribe el motivo en el campo de debajo, **Justificación (obligatoria)**, por ejemplo la frase decisiva.
6. Elige **Guardar evaluación**.

Una pregunta de respuesta abierta tiene sus propios criterios, que valen un punto cada uno. Cualquier otra pregunta tiene solo uno: **¿La respuesta cumple todo lo que pide la pregunta, incluido el formato?** En ese caso, tu veredicto da la puntuación máxima o ninguna.

Al guardar se crea una nueva instantánea y se abre. Aparece **Evaluación guardada en una instantánea nueva. La anterior queda como estaba.** La calificación original se conserva con la respuesta en **Original e historial de evaluaciones**. La lista mantiene su filtro y su búsqueda. En **Sin calificar** pasa a la siguiente respuesta pendiente, así que puedes evaluarlas una tras otra. Cada evaluación crea una instantánea más, y la más reciente contiene todas tus evaluaciones.

Lo que has escrito no se pierde por accidente. Esc solo cierra el formulario mientras está vacío. Si ya has escrito algo, sigue abierto y muestra **Guarda esta evaluación o elige «Cancelar» para descartarla.** **Cancelar** lo cierra y descarta lo que has escrito. Al cerrar Modelshot, antes se pide confirmación.

> Tu nombre y tus justificaciones se guardan en la instantánea y aparecen en los informes completos.

Si falta algo, un mensaje indica qué es: **Introduce el nombre del evaluador (hasta 256 bytes).**, **Indica si la respuesta cumple el criterio 1.** o **Indica el motivo en el criterio 1 (hasta 2048 bytes).** Un byte equivale más o menos a una letra. Un nombre o un motivo que parece una clave de API se rechaza, porque se guardaría en la instantánea.

Una comparación solo empareja respuestas calificadas con el mismo método. Si evalúas una respuesta en una instantánea, evalúa la misma en la otra. Las instantáneas con alguna evaluación no aparecen en el [historial de puntuaciones](#score-history).

En la terminal, `modelshot review SNAPSHOT` enumera las respuestas pendientes de tu evaluación, y `modelshot review SNAPSHOT --task ID` muestra una y cómo calificarla.

### Datos del archivo

Metadatos de la instantánea: modelo, fecha, número de solicitudes y coste conocido.

| Línea | Significado |
| --- | --- |
| **Proveedor** | El servicio o programa que ha recibido las preguntas. |
| **Creada** | Cuándo se creó la instantánea, en UTC. Después de una evaluación o de una nueva calificación, es la hora de ese paso. |
| **Respuestas** | Cuántas respuestas tiene cada [estado](#response-statuses). |
| **Plan** | Las preguntas por grupo y nivel, y las respuestas previstas. |
| **Gasto** | El coste, en la medida en que se ha comunicado. |
| **Facturación** | Qué comunica este proveedor y qué no. |
| **Tipo** | Cómo se ha creado la instantánea. |
| **Integridad** | Si el contenido coincide con su suma de verificación. |
| **Archivo** | Dónde está el archivo. |

**Plan** muestra el número de preguntas. En **6 repetidas (2/2/2)**, los tres números son las preguntas de nivel 1, 2 y 3. **sin nuevas · benchmark fijo** significa que el benchmark no tiene preguntas nuevas.

**Gasto** muestra **Gasto exacto no disponible** si un proveedor en la nube no ha comunicado nada, y **El servidor local no indica ningún cargo** con un servidor de este ordenador. Solo OpenRouter comunica lo que ha costado una solicitud, por ejemplo **Coste comunicado por OpenRouter para 2 respuestas: 0,0024 USD**. El importe puede ser una suma parcial. **total no disponible** significa que algunos intentos no tenían un cargo comunicado, o que una cuenta vinculada puede cobrar aparte. En una ejecución simulada muestra **Ninguno. Las respuestas simuladas no se cobran nunca.**

**Tipo** es uno de estos:

- **Primera ejecución**: una primera instantánea, que no repite ninguna anterior.
- **Comprobación**: una repetición de una instantánea anterior.
- **Evaluación**: una persona o un modelo juez ha evaluado al menos una respuesta.
- **Nueva calificación**: las respuestas guardadas se han vuelto a calificar.
- **Evaluación fallida**: un modelo juez no ha dado ningún veredicto utilizable.
- **Recuperación**: guardada a partir de una ejecución interrumpida.
- **Ejemplo**: escrita por la primera versión de Modelshot.

**SHA-256 verificado** significa que el contenido coincide con la suma de verificación guardada con él, así que el archivo no se ha dañado ni ha cambiado por accidente. No demuestra quién ha escrito el archivo ni que las respuestas sean reales. Quien altera un archivo a propósito puede calcular otra suma de verificación.

La pestaña **Resumen** muestra una versión breve de estos datos en **Esta ejecución**, con el nombre del **Benchmark** y el número de **Preguntas**. Debajo de la lista, **Volver a calificar sin conexión** verifica otra vez las puntuaciones. Consulta [Volver a calificar sin conexión](#regrade-offline).

En la terminal, `modelshot inspect SNAPSHOT` empieza con estos datos. `modelshot verify SNAPSHOT` verifica el contenido y las calificaciones automáticas.

### Volver a calificar sin conexión

Vuelve a calificar las respuestas guardadas y compara el resultado con las puntuaciones guardadas. No se envía ninguna solicitud.

El botón está en **Detalles**, debajo de [Datos del archivo](#record). El resultado normal es este mensaje: **Al volver a calificar sin conexión se han confirmado todas las puntuaciones guardadas. No hay cambios que guardar.** Significa que cada puntuación automática se deduce de la respuesta guardada y de las reglas.

Solo se guarda una nueva instantánea si cambia alguna puntuación. No debería ocurrir, porque Modelshot hace la misma verificación cada vez que abre un archivo y rechaza los que tienen otras puntuaciones.

Volver a calificar no implica:

- preguntar otra vez al modelo
- volver a ejecutar un programa guardado. Se usa la salida registrada.
- cambiar una [evaluación](#review-an-answer) ni preguntar a un [modelo juez](#ai-judge)

Para calificar una respuesta que no tiene calificación, consulta [Estados de las respuestas](#response-statuses) y [Evaluar una respuesta](#review-an-answer). Volver a calificar no puede añadirla.

El comando `modelshot regrade` hace lo mismo. Guarda un archivo nuevo si ha cambiado alguna calificación, o siempre con `--out`. Consulta [Comandos para calificar y evaluar](#grading-and-review-commands).

En la terminal, usa `modelshot regrade SNAPSHOT`.

### Modelo juez

Un segundo modelo que evalúa respuestas abiertas. La aplicación muestra sus veredictos y su coste, pero un modelo juez solo se puede iniciar desde la línea de comandos.

La sección aparece en **Detalles** solo si se ha usado un modelo juez. Tiene estas líneas:

- **Juez** es el proveedor del modelo juez. El nombre del modelo está con la respuesta, en **Original e historial de evaluaciones**.
- **Respuestas** cuenta las que ha dado y cuántas han llegado **sin veredicto utilizable**.
- **Gasto** es el coste comunicado, como **Coste comunicado:** y el importe. **(parcial)** significa que una parte se desconoce. **Gasto exacto del juez no disponible** significa que no se ha comunicado nada.
- **Facturación** indica qué comunica este proveedor y qué no.

Este gasto es independiente del gasto del modelo que pones a prueba. Una instantánea evaluada también contiene los costes anteriores del modelo juez de la instantánea de la que procede, así que no sumes los importes de las dos.

El comando evalúa una sola respuesta abierta cada vez:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` es la instantánea, y `replay-007` es el ID de la pregunta en la lista de [Respuestas](#answers). El modelo juez recibe la pregunta, la respuesta esperada, los criterios y la respuesta. Un proveedor en la nube también necesita `--allow-remote`. El resultado es una nueva instantánea. Consulta [Comandos para calificar y evaluar](#grading-and-review-commands).

> Un modelo juez de un proveedor en la nube recibe tu pregunta y su respuesta esperada, y el proveedor puede cobrarte cada solicitud.

El veredicto es la opinión de otro modelo. Puede ser erróneo, y el texto de la respuesta puede inducirlo a error. Lee tú algunas de sus justificaciones. Están en **Motivo de la puntuación**, con la indicación **Modelo juez**.

Si la respuesta del modelo juez no se puede usar, se mantiene la calificación anterior y el comando termina con un error. Aun así, se guarda junto a la respuesta evaluada, en **Respuestas del juez no utilizables (calificación sin cambios)**.

En la terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` pide la evaluación a un modelo. Solo se puede iniciar desde la terminal.

### Puntuación por habilidad

La puntuación de cada habilidad en una instantánea. Muestra si los puntos perdidos se concentran en una sola.

Forma parte de la pestaña **Detalles**. En una comparación, su lugar lo ocupa [Cambios por tipo de pregunta](#changes-by-task-group).

| Columna | Significado |
| --- | --- |
| **Habilidad** | La categoría y la habilidad, como Razonamiento / Precedencia. |
| **Grupo** | **Repetidas** o **Nuevas**. |
| **Puntuación** | La media de las preguntas calificadas. Una raya significa que no hay ninguna. |
| **Calificadas** | Respuestas calificadas y previstas. En ámbar si faltan algunas. |
| **Variación por pregunta** | Solo con varios intentos: cuánto se diferencian las puntuaciones de una misma pregunta. |

Después del recuento puede aparecer **1 fallo solo de formato** o **1 poco clara**. Consulta [Aciertos con formato incorrecto](#right-answers-in-the-wrong-format).

Para calcular la variación, Modelshot resta en cada pregunta la puntuación más baja de la más alta y hace la media de esas diferencias. Con 0,0 %, cada pregunta que se ha hecho varias veces ha obtenido siempre la misma puntuación. Una variación alta significa que una respuesta suelta de este modelo es poco informativa. Una raya significa que ninguna pregunta tiene dos respuestas calificadas.

Con **Rápido**, cada fila contiene una sola pregunta. Una puntuación baja o máxima corresponde ahí a una respuesta, no a una habilidad. La nota **Las puntuaciones extremas pueden limitar la sensibilidad.** debajo de la tabla significa que una puntuación del 100 % no puede mostrar una mejora, ni una del 0 % una bajada.

Debajo de una habilidad con al menos 12 preguntas en un grupo, todas calificadas, pueden aparecer dos notas:

- **Posible efecto techo · todo al máximo**: las preguntas pueden ser demasiado fáciles para mostrar una mejora.
- **Posible efecto suelo · todo a cero**: las preguntas pueden ser demasiado difíciles para mostrar una bajada.

El benchmark integrado tiene menos preguntas por habilidad, así que estas notas solo aparecen con un benchmark de un archivo. En ese caso, puedes incluir en el archivo preguntas más difíciles o más fáciles para detectar más cambios. Las ejecuciones simuladas nunca las muestran.

En la terminal, `modelshot inspect SNAPSHOT --skills` muestra esta tabla.

### Modelo y configuración

Los ajustes solicitados, y el modelo y la versión que ha comunicado el proveedor. Úsalo para encontrar diferencias de configuración entre dos ejecuciones.

Forma parte de la pestaña **Detalles** y tiene dos grupos.

**Ajustes solicitados** contiene lo que has elegido:

| Línea | Significado |
| --- | --- |
| **Modelo** | El [identificador del modelo](#model-identifier) que has escrito. |
| **Tipo de sistema** | Qué se ha puesto a prueba: **API**, **Modelo local**, **Simulación**, **Aplicación de usuario final**, **Agente** o **Desconocido**. |
| **Endpoint** | La [dirección](#server-address) de un servidor local, si la has indicado. |
| **Límites** | [Tiempo de espera](#timeout), [reintentos](#retries) y [límite de solicitudes](#max-requests). |
| **Parada por gasto** | El [coste comunicado en USD](#stop-after-reported-usd) tras el que se detiene la ejecución, si lo has definido. |
| **Temperatura**, **Top p**, **Esfuerzo de razonamiento** | Los ajustes que has elegido. |
| **Límite de salida**, **Prompt del sistema** | La respuesta más larga que has permitido, y tu texto delante de cada pregunta. |
| **Herramientas** | Si el modelo podía usar otros programas. Modelshot nunca lo permite. |
| **Sin definir** | Ajustes que has dejado vacíos, así que ha decidido el proveedor. |
| **Intentos**, **Semillas** | Cuántas veces se ha hecho cada pregunta, y los números que han determinado las preguntas. |

Un benchmark de un archivo añade **Benchmark** y, si el archivo los contiene, **Autor**, **Licencia**, **Fuente**, **Selección** y **SHA-256**. Los cuatro primeros son declaraciones de su autor. **SHA-256** es una suma de verificación del contenido del archivo, que Modelshot verifica.

**Datos devueltos** contiene lo que ha indicado el proveedor y lo que ha medido Modelshot:

| Línea | Significado |
| --- | --- |
| **Modelo**, **Versión**, **Servidor** | El modelo que ha respondido, su versión y el servicio que lo ha ejecutado, según el proveedor. |
| **Huella** | Un código que algunos proveedores envían para identificar su configuración actual. |
| **Suma de verificación local** | La suma de verificación de un archivo de modelo en Ollama. |
| **Cuantización** | Cómo está comprimido el archivo del modelo, por ejemplo `Q4_K_M`. Solo Ollama la comunica. |
| **Latencia** | El tiempo por respuesta en milisegundos. |
| **Reintentos usados** | Solicitudes que se han tenido que repetir. |
| **Tokens de entrada**, **Tokens de salida**, **Tokens de razonamiento** | Los fragmentos de texto que ha contado el proveedor, y en cuántas respuestas. |
| **Sin comunicar** | Todo lo demás que nadie ha indicado. No significa cero ni desactivado. |

Si las respuestas proceden de varias versiones o servidores, sus líneas se repiten.

En **Latencia**, la mitad de las respuestas ha tardado como máximo la **mediana**, y 95 de cada 100 han tardado como máximo **p95**. El tiempo incluye los reintentos y las pausas entre ellos.

Los ajustes tienen sus propias secciones: [Temperatura](#temperature), [Top p](#top-p), [Límite de tokens de salida](#output-token-cap), [Esfuerzo de razonamiento](#reasoning-effort), [Prompt del sistema](#system-prompt) y [Semilla](#seed).

En una comparación, la pestaña **Análisis** enumera las diferencias en **Ajustes distintos**. Consulta [Limitaciones de una comparación](#limits-of-a-comparison).

Un proveedor puede mantener el nombre de un modelo y cambiar lo que hay detrás. Que coincidan el nombre, la versión o la huella no demuestra que haya respondido el mismo modelo.

En la terminal, `modelshot inspect SNAPSHOT` enumera lo que se ha solicitado y lo que ha comunicado el proveedor.

### Cambios por tipo de pregunta

Las puntuaciones anterior y posterior de cada categoría, con todos los cambios en una misma escala. Muestra a qué categorías se debe una diferencia.

Es la parte principal de la pestaña **Análisis** en una comparación. **Repetidas, todas** y **Nuevas, todas** abarcan todo el benchmark, y las categorías aparecen debajo de cada una.

| Columna | Significado |
| --- | --- |
| **Antes**, **Después** | Las dos puntuaciones. Los números pequeños son las respuestas calificadas y las previstas, en ámbar si faltan algunas. |
| **Cambio** | La diferencia en puntos porcentuales. |
| El gráfico | Un punto en el cambio. Una barra muestra el intervalo del 95 %. No aparece en una ventana muy estrecha. |
| **Prueba exacta** | p para las repetidas. En una categoría también aparece **Holm** debajo. |

**Antes** y **Después** solo usan lo que está calificado con el mismo método en las dos ejecuciones. Por eso pueden no coincidir con las puntuaciones que muestra cada instantánea por separado. Una raya significa que ninguna pregunta de este grupo se ha calificado de la misma manera en las dos.

Un punto rojo indica una bajada, uno verde una subida y uno gris que no hay cambio. Un punto hueco no tiene intervalo. Los motivos habituales son muy pocas preguntas, respuestas que apenas varían o preguntas nuevas que estaban en las dos ejecuciones. Deja el puntero sobre una fila para ver el motivo.

La prueba exacta y el intervalo se explican en [Cómo interpretar los cambios de puntuación](#interpreting-score-changes). En estadística, la prueba se llama prueba exacta de McNemar. Cuenta las respuestas que han pasado de la puntuación máxima a una menor, o al revés. Una raya significa que no hay prueba. Es el caso de todas las nuevas, de las preguntas que se han hecho varias veces y de dos instantáneas con las mismas respuestas.

Con varias categorías, una de ellas puede quedar por debajo del umbral del 5 % por azar. **Holm** es p después de una corrección para ese efecto, que lleva el nombre de su autor. Nunca es menor que p. Para una categoría, usa **Holm**. Para **Repetidas, todas**, usa p.

Un ejemplo de una ejecución simulada con **Estándar**: **Repetidas, todas** ha bajado 36,0 pp con p = 0,0039. La categoría Código ha perdido sus cinco preguntas, lo que da p = 0,0625 y Holm 0,3125. Es decir, la bajada general sería rara por azar, pero cinco preguntas son muy pocas para tener certeza sobre esa categoría por sí sola.

Decide qué quieres comprobar antes de ver los resultados. Elegir el mayor cambio entre muchas filas exagera su importancia.

En la terminal, `modelshot compare BASELINE LATEST --skills` muestra las puntuaciones de cada habilidad en las dos instantáneas.

### Limitaciones de una comparación

Enumera las condiciones de los dos archivos que pueden sesgar la comparación. Comprueba cada una antes de interpretar una diferencia.

Está en la pestaña **Análisis**, en **Interpretación**, junto a la tabla o, si la ventana no es ancha, debajo de ella. Primero indica cuántas respuestas se han emparejado, como **25/25 intentos de las repetidas emparejados.**, y por qué falta un intervalo. Los motivos habituales son muy pocas preguntas o respuestas que apenas varían. Un [tamaño](#benchmark-size) mayor, como **Exhaustivo**, puede proporcionar suficientes preguntas. No sirve con [tareas adicionales](#extra-tasks) calificadas, porque cada una forma un grupo de las nuevas con una sola pregunta.

Después, **Limitaciones de esta comparación** enumera las que se aplican:

| Advertencia | Significado |
| --- | --- |
| **SIMULADA** | Respuestas predefinidas. Las puntuaciones no miden un modelo real. |
| **PARCIAL** | Hay respuestas que antes tenían calificación y ahora no. |
| **Se han excluido** | El número de respuestas que no se han podido comparar. |
| **La misma instantánea en los dos lados** | Has elegido dos veces la misma instantánea. |
| **Orden invertido** | La referencia y la última están al revés. Intercámbialas. |
| **La segunda ejecución no procede directamente** | La última no se ha creado como comprobación de esta misma referencia. Aun así, las preguntas coinciden. |
| **Hay un historial de evaluaciones** | Una persona o un modelo juez ha evaluado una respuesta en uno de los archivos. Lee esas respuestas. |
| **Las dos instantáneas contienen las mismas respuestas** | Una es una copia de la otra, evaluada o calificada de nuevo. El modelo solo ha respondido una vez, así que no hay prueba ni intervalo. |
| **El modelo juez o su configuración no son los mismos** | Otro modelo juez, o el mismo con otra configuración, puede puntuar de otra manera la misma respuesta. |
| **Las dos ejecuciones no las ha evaluado la misma persona** | Dos personas pueden puntuar de otra manera la misma respuesta. Los nombres de **Nombre del evaluador** son distintos. |
| **Algunos prompts de las nuevas coinciden** | Algunas preguntas nuevas estaban en las dos ejecuciones, así que las nuevas no tienen intervalo. |
| **El número de operaciones de las nuevas difiere** | La combinación de preguntas nuevas ha cambiado. Consulta [Operaciones de las nuevas](#fresh-operations). |
| **los grupos de las nuevas con métodos de calificación mezclados** | Se han excluido los grupos calificados de maneras distintas. |
| **Las puntuaciones de las repetidas y las de las nuevas han divergido más** | La distancia entre las dos puntuaciones ha crecido 5 puntos o más. |

La última advertencia usa la palabra «contaminación». Significa que un modelo ha visto antes las preguntas, por ejemplo durante su entrenamiento. Que la distancia crezca no lo demuestra por sí solo.

Si se han excluido grupos, puedes comparar con un solo método de calificación mediante `modelshot compare` y su opción `--method`. La aplicación no ofrece esa opción.

Otra línea cuenta las bajadas de puntuación en las que solo el formato era incorrecto, por ejemplo **3/9 intentos de las repetidas que han bajado de puntuación tienen el contenido correcto, pero incumplen el formato. Las puntuaciones estrictas no cambian.** Consulta [Aciertos con formato incorrecto](#right-answers-in-the-wrong-format).

**Ajustes distintos** enumera cada ajuste con su valor en las dos ejecuciones, como una temperatura que estaba sin definir y ahora es 0,2. Un ajuste distinto puede explicar una puntuación distinta. En la lista solo falta [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd), que cada instantánea muestra como **Parada por gasto** si se ha definido. Si difieren el prompt del sistema, la versión de la aplicación o el nombre del modelo devuelto, solo se menciona, sin los valores. Si el proveedor no comunica nada, Modelshot no puede detectar un cambio por su parte.

**Operaciones de las nuevas por nivel de dificultad** aparece al final de la lista. Consulta [Operaciones de las nuevas](#fresh-operations).

Una lista vacía no garantiza que la comparación sea fiable. Los archivos no muestran todo lo que puede ser distinto, como la carga del servicio.

En la terminal, `modelshot compare BASELINE LATEST --details` las enumera.

### Operaciones de las nuevas

Cuenta las preguntas nuevas de cada tipo en las dos ejecuciones. Una combinación distinta puede cambiar la puntuación de las nuevas sin que haya cambiado el modelo.

Una operación es una variedad de un tipo de pregunta. Las preguntas con números enteros, por ejemplo, piden una ecuación, una mediana o un número de parejas. La lista está al final de la pestaña **Análisis**, en **Operaciones de las nuevas por nivel de dificultad**, y tiene este aspecto:

- **Razonamiento con enteros N1 / mediana · de 1 a 1**

Esto significa: nivel 1, una pregunta de este tipo en la referencia y una en la última. De **N1** a **N3** son los [niveles](#difficulty).

Cómo interpretarla:

- Lo normal es que los números sean iguales. Una comprobación prevé las mismas variedades y solo cambia los números y las palabras que contienen.
- Los números pueden ser distintos en instantáneas de una versión anterior de Modelshot. En ese caso, **El número de operaciones de las nuevas difiere dentro de los niveles** también aparece entre las [limitaciones](#limits-of-a-comparison). Da entonces más valor a la puntuación de las repetidas.

Que los números sean iguales no demuestra que los dos conjuntos tuvieran la misma dificultad. La lista solo incluye las preguntas integradas que tienen variedades. No aparece con un benchmark de un archivo.

En la terminal, `modelshot compare BASELINE LATEST --details` también muestra estos recuentos.

### Exportar un informe

Guarda una instantánea o una comparación como un archivo HTML autónomo. Tú eliges cuánto texto privado incluye.

1. Abre el resultado y elige **Exportar informe**. El botón no aparece mientras dos instantáneas no se puedan comparar.
2. Elige **Datos completos** o **Solo datos agregados**.
3. Abre **Instantáneas seleccionadas** para comprobar qué se incluye.
4. Elige **Exportar instantánea en HTML…** o **Exportar comparación en HTML…**, y después una carpeta y un nombre. Los dos ya están rellenados, así que también puedes guardar directamente.

La carpeta es `exports`, dentro de tu [carpeta de datos](#data-folder). El nombre es la hora de la exportación en UTC, por ejemplo `modelshot-2026-12-22T14-05-09.123Z.html`. Así, cada informe tiene su propio nombre y los nombres se ordenan por hora. Puedes escribir otro. Si no pones `.html`, se añade.

La confirmación empieza por **Informe guardado en** e indica el archivo. Un archivo que ya existe nunca se sustituye. En ese caso, escribe otro nombre.

| Opción | Qué contiene el archivo |
| --- | --- |
| **Datos completos** | Preguntas, respuestas esperadas, respuestas del modelo, ajustes, coste y evaluaciones. |
| **Solo datos agregados** | Puntuaciones, cobertura, número de respuestas por estado y, en una comparación, las advertencias y lo que ha cambiado entre las ejecuciones. |

Al principio está seleccionada la opción **Datos completos**.

> Un informe completo contiene prompts, respuestas, ajustes y justificaciones de las evaluaciones, todo ello privado. Lee tú el archivo antes de enviárselo a nadie.

**Solo datos agregados** excluye el modelo, el coste y todos los textos. De un ajuste que ha cambiado da el nombre y no los valores, por ejemplo **Changed between the runs: the model, the system prompt.** De un benchmark de un archivo solo da los totales, sin los nombres de sus categorías. Las puntuaciones se mantienen, y alguien que conozca el benchmark podría reconocer la ejecución.

**Incluir historial** está disponible con **Datos completos** y al principio está desactivado. Añade las puntuaciones y las fechas de instantáneas completas anteriores con el mismo benchmark, el mismo modelo y los mismos ajustes, pero no sus respuestas. El informe dibuja un gráfico con ellas. La casilla aparece en gris con **Todavía no hay historial que añadir.** si hay menos de dos instantáneas de ese tipo. Las instantáneas evaluadas, calificadas de nuevo, recuperadas y parciales no tienen historial.

El informe es una sola página, en inglés, con **Overview**, **Metrics** y **Evidence**, y un botón **Print report**. En **Evidence** puedes buscar y filtrar las respuestas. **Solo datos agregados** no tiene esa parte. El informe no carga nada de internet, pero necesita JavaScript, la parte de una página web que es un programa. Sin JavaScript, por ejemplo en algunas vistas previas, aparecen una línea que pide activarlo y títulos sin resultados. Guarda el archivo y ábrelo en un navegador.

Un informe es solo para leerlo. Modelshot no puede abrirlo ni volver a comprobarlo, así que conserva también la instantánea. Para obtener un archivo JSON, usa el comando `modelshot export`. Consulta [Comandos de exportación e historial](#export-and-history-commands).

En la terminal, `modelshot export SNAPSHOT` lo guarda, y `--redact` deja solo los totales.

### Compartir una imagen

Crea una imagen de un resultado para una publicación. Muestra las puntuaciones y cómo se han medido, nunca las preguntas ni las respuestas. No se sube nada.

1. Abre una instantánea o una comparación y elige **Compartir**. La vista previa es la imagen exacta.
2. Elige **Claro** u **Oscuro**. Al principio, la imagen usa el tema de tu ventana.
3. Elige **Copiar imagen** y pégala en tu publicación, o elige **Guardar imagen…** para obtener un archivo PNG.

**Compartir** no aparece mientras dos instantáneas no se puedan comparar, ni con archivos de la primera versión. Hace falta al menos una respuesta calificada. Una instantánea y su copia evaluada o calificada de nuevo no forman una comparación que se pueda compartir, porque el modelo solo ha respondido una vez. Para compartir una comparación, abre primero **Comparar**. **Esta instantánea** comparte solo la que está abierta.

> En Linux, pega la imagen antes de cerrar Modelshot. En la mayoría de los sistemas, la imagen copiada se pierde al cerrar la ventana.

En sitios web como Reddit, una publicación con imagen se crea a partir de un archivo, así que guarda la imagen y súbela. Haz lo mismo donde no se acepte una imagen pegada. Si el sistema no tiene un portapapeles para imágenes, una línea lo indica, y **Guardar imagen…** sigue funcionando. El nombre del archivo es la hora en UTC, y un archivo que ya existe nunca se sustituye.

**Copiar texto** copia el mismo resultado en palabras. Inclúyelo también en la publicación o en un comentario, porque algunas personas no pueden ver las imágenes.

| Parte de la imagen | Qué indica |
| --- | --- |
| Frase de la parte superior | Cuántas respuestas han obtenido la puntuación máxima y, debajo, cuántas más eran [correctas con formato incorrecto](#right-answers-in-the-wrong-format) o no tienen calificación. En una comparación, el resultado de la prueba. Muestra **No clear difference** (sin diferencia clara) cuando la [prueba exacta](#interpreting-score-changes) no encuentra ninguna, **Same score** (misma puntuación) cuando ninguna pregunta ha ganado ni perdido puntos, y **not tested** (sin prueba) cuando cada pregunta se ha hecho varias veces. |
| Puntuación | La media, con el número de respuestas calificadas. En una instantánea con respuestas sin calificar es un intervalo, como de 64 a 100 %, porque esas respuestas podrían ser correctas o incorrectas. Una comparación solo cuenta las respuestas calificadas de la misma manera en las dos ejecuciones e indica cuántas son, como **16 of 25 questions graded alike in both runs**. |
| Escala | El cambio y su intervalo del 95 %, en una comparación con al menos 12 preguntas comparadas cuyos cambios varían. |
| Cuadrados | Uno por cada respuesta, con los símbolos del [mapa de respuestas](#answer-map). Una comparación solo muestra las preguntas repetidas, y un cuadrado discontinuo es una respuesta excluida porque no se ha calificado de la misma manera en las dos ejecuciones. |
| Líneas de la parte inferior | El benchmark, el número de preguntas si es una sola instantánea, los intentos, si ha calificado una regla, un modelo juez o una persona, el proveedor, los ajustes del modelo, la versión del modelo que ha comunicado el servidor, la versión de Modelshot y la fecha y la hora en UTC. En una comparación, también los aciertos con formato incorrecto de cada ejecución, contados aparte en las preguntas repetidas y en las nuevas, las puntuaciones de las preguntas nuevas y qué más ha cambiado entre las ejecuciones, como el prompt del sistema o el modelo juez. |

El número de preguntas y el intervalo no se pueden ocultar, porque una imagen se ve a menudo sin la publicación. Las respuestas simuladas llevan siempre la etiqueta **SIMULATED, NO REAL MODEL** (simulada, sin modelo real). Después de evaluar o volver a calificar una instantánea, la fecha y la hora son las de las nuevas calificaciones y llevan delante **graded**.

**Reported model version** (versión del modelo comunicada) distingue dos modelos con el mismo nombre. En Ollama es el principio de la suma de verificación, que `ollama list` muestra como ID, y la cuantización. En otros servidores es el nombre que llega con las respuestas. La línea no aparece si el servidor no comunica ninguna versión o solo repite el nombre que has pedido. En una comparación, **not recorded** (sin registrar) ocupa el lugar de la versión que falta.

La imagen nunca contiene preguntas, respuestas, el texto de un prompt del sistema, direcciones de servidores, carpetas, semillas, costes ni el nombre de un evaluador o un modelo juez. Si el nombre de un modelo es el de su archivo, solo se muestra el nombre del archivo. Los caracteres que no tiene la fuente de la imagen, como los chinos o los japoneses, se sustituyen por **…**, y un nombre de modelo formado solo por ellos aparece como **Model name not displayable**. La imagen está en inglés en todos los idiomas de Modelshot, como los informes.

**Mostrar el nombre del benchmark** aparece con un benchmark de un archivo. Está activado con el [Ejemplo público](#public-example) y con los benchmarks del [marketplace](#find-a-shared-benchmark), si has abierto su lista en este ordenador. Está desactivado con cualquier otro, como uno que has escrito o modificado, y la imagen indica entonces **A custom benchmark, name not shown**.

En la terminal, `modelshot share SNAPSHOT` guarda la imagen, `--baseline BASELINE` muestra el cambio y `--copy` la copia en el portapapeles. `--text` muestra el resultado en palabras.

## Benchmarks

Un benchmark es un conjunto de preguntas con respuestas esperadas. Este capítulo trata los benchmarks integrados, tu biblioteca, y la importación y exportación de archivos.

Para escribir tus propias preguntas, consulta [Nuevo benchmark](#new-benchmark).

### Página de benchmarks

Enumera los benchmarks integrados, los de tu biblioteca y un ejemplo público. Explorarlos no envía ninguna solicitud.

Elige **Benchmarks** en la barra lateral, o pulsa Ctrl y 2. Tareas habituales:

| Lo que quieres hacer | Qué elegir |
| --- | --- |
| Medir un modelo sin escribir nada | **Rápido**, **Estándar** o **Exhaustivo** |
| Preguntar sobre tu propio tema o trabajo | **Nuevo benchmark** |
| Usar preguntas que están en una hoja de cálculo | **Nuevo benchmark** y después **Pegar preguntas desde una hoja de cálculo** |
| Abrir un archivo que te ha enviado alguien | **Importar benchmark…** |
| Encontrar benchmarks compartidos por la comunidad | **Explorar el marketplace** |
| Usar o cambiar un benchmark guardado | Su fila en **Tu biblioteca** |
| Ver cómo es un benchmark terminado | **BIG-Bench Extra Hard** |

La página tiene tres listas:

- **Integrados** contiene [preguntas que genera el propio Modelshot](#built-in-benchmarks). Al elegir una fila se abre una nueva instantánea con ellas.
- **Tu biblioteca** contiene [los benchmarks que has guardado en este ordenador](#your-library). Al elegir una fila [se muestra su contenido](#preview-a-benchmark).
- **Ejemplo público** contiene [preguntas publicadas que se incluyen con la aplicación](#public-example).

Puedes visitar otras páginas y volver. El benchmark que estás leyendo o escribiendo sigue ahí. Para salir de uno que solo estás leyendo, elige **Atrás**, o elige otra vez **Benchmarks** en la barra lateral. Mientras escribes un benchmark, esta página muestra tu borrador en lugar de las listas. **Atrás** sale de él, y antes pide confirmación si se va a perder algo.

En la terminal, `modelshot benchmark list` los enumera.

### Benchmarks integrados

Tres conjuntos de preguntas que se generan en tu ordenador: Rápido, Estándar y Exhaustivo. Solo se diferencian en el número de preguntas.

| Fila | Preguntas | Repetidas y nuevas |
| --- | --- | --- |
| **Rápido** | 12 | 6 y 6 |
| **Estándar** | 50 | 25 y 25 |
| **Exhaustivo** | 100 | 50 y 50 |

Las preguntas son de código, matemáticas, razonamiento, instrucciones y contexto. Las repetidas son las mismas en cada [comprobación](#recheck). Las nuevas cambian cada vez, así que un modelo no puede sabérselas de memoria. Consulta [Puntuación de las repetidas](#replay-score) y [Puntuación de las nuevas](#fresh-score).

Al elegir una fila se abre [Nueva instantánea](#new-snapshot) con ese tamaño seleccionado. No se inicia ni se envía nada. Si allí estaba seleccionado un benchmark tuyo, lo sustituye el integrado. Las [tareas adicionales](#extra-tasks) activadas en ese formulario se suman a los números de arriba.

Empieza con **Rápido** para ver cómo funciona todo. Con más preguntas, la ejecución tarda más y cuesta más con un proveedor de pago, pero es más fácil detectar cambios pequeños. [Tamaño del benchmark](#benchmark-size) te ayuda a decidir.

Estas preguntas no son un archivo. Modelshot las genera a partir de un número llamado [semilla](#seed). Por eso no puedes abrirlas, editarlas ni exportarlas en esta página. Aun así, puedes leer cada pregunta antes de una ejecución, en el formulario de una nueva instantánea o en la página que te pide permiso. Consulta [Preguntas de una ejecución](#questions-in-a-run) y [Detalles de la solicitud](#request-details).

En la terminal, `modelshot benchmark show quick`, `standard` o `thorough` describe uno.

### Tu biblioteca

Los benchmarks guardados en este ordenador. Selecciona uno para ver sus preguntas, usarlo en una instantánea, editarlo o compartirlo.

Hay tres formas de añadir un benchmark:

- Escribes uno y eliges **Guardar benchmark**. Consulta [Guardar un benchmark](#save-a-benchmark).
- Abres un archivo o el ejemplo público y eliges **Añadir a la biblioteca**. El mensaje es **Guardado en tu biblioteca.**
- Descargas uno del [marketplace](#marketplace-page).

Mientras no hay ninguno, la lista muestra **Todavía no tienes benchmarks propios**.

Una fila muestra el nombre, la versión, el número de preguntas y cuánto hace que se escribió el archivo. Si dos filas coinciden en estos datos, cada una indica además lo que la distingue: el autor o, si es el mismo, la licencia o, si también coincide, el principio del SHA-256 del archivo. La vista previa contiene todos estos datos, en **Fuente y verificación** o debajo del aviso de que falta una suma de verificación. El benchmark más reciente aparece primero. Las otras versiones con el mismo nombre van a continuación, así que se mantienen juntas. Guardar un cambio nunca sustituye la versión anterior. Añade otra fila.

| Control | Qué hace |
| --- | --- |
| Una fila | Vuelve a leer el archivo, lo verifica y [muestra su contenido](#preview-a-benchmark). |
| **Actualizar** | Vuelve a leer la carpeta al momento. La lista también recoge por sí sola cualquier cambio en la carpeta, como un benchmark que descargas en la terminal. |
| **Explorar el marketplace** | Abre la [lista pública](#marketplace-page) de benchmarks compartidos por la comunidad. |

**Este archivo no se puede leer** aparece en una fila si el archivo está dañado o se ha modificado a mano. Su nombre en la lista es entonces el nombre del archivo. Elige la fila para ver el motivo y búscalo en [El benchmark no se acepta](#a-benchmark-is-not-accepted).

Cada benchmark es un archivo de la carpeta `benchmarks`, dentro de tu [carpeta de datos](#data-folder). La página no tiene ningún botón para eliminarlo. Elimina el archivo de esa carpeta y desaparecerá de la lista. Un archivo `.modelshot-pack` que copies en la carpeta aparece en la lista.

Cada instantánea conserva su propia copia de las preguntas y respuestas que ha usado. Por eso puedes eliminar aquí un benchmark y seguir leyendo, comparando y volviendo a comprobar las instantáneas creadas con él.

En la terminal, `modelshot benchmark list` muestra la biblioteca y `modelshot benchmark add FILE` añade un benchmark.

### Importar un benchmark

Abre un archivo de benchmark o un archivo CSV con preguntas. Se muestra el contenido antes de guardar nada, y no se ejecuta ningún código.

1. En la página **Benchmarks**, elige **Importar benchmark…**. También puedes escribir `import` en la [Búsqueda](#search) y pulsar Intro. O suelta el archivo sobre la ventana y sigue en el paso 3, salvo en una sesión de Wayland en Linux.
2. La ventana **Importar benchmark** se abre en tu carpeta de descargas o, si no existe, en tu carpeta personal. Después de la primera vez, se abre en la última carpeta que has usado, hasta que cierras Modelshot. Selecciona el archivo y elige **Abrir**.
3. Revisa lo que se abre y decide ahí si quieres conservarlo.

Lo que se abre depende de la extensión del archivo:

| Extensión | Qué ocurre |
| --- | --- |
| `.modelshot-pack` | Se abre la [vista previa](#preview-a-benchmark). Elige **Añadir a la biblioteca** para conservar el benchmark, o **Usar en nueva instantánea** para ejecutarlo sin conservarlo. Si vuelves atrás sin elegir ninguna de las dos opciones, no se conserva nada. |
| `.csv`, `.tsv` o `.txt` | Se abre la página [Importar desde una hoja de cálculo](#import-from-a-spreadsheet) con las preguntas encontradas. Si estás escribiendo un benchmark, se añaden a ese. |
| `.xlsx`, `.xls`, `.ods` o `.numbers` | No se pueden abrir. El mensaje te pide que guardes la hoja de cálculo como CSV, o que copies sus dos columnas y las pegues. CSV es un formato de texto sencillo que pueden crear todos los programas de hojas de cálculo. |

La ventana solo muestra las carpetas y los archivos de los dos primeros tipos. Para ver todos los archivos, abre la lista de la parte inferior derecha y elige **Todos los archivos**.

Modelshot lee los archivos como texto y nunca ejecuta nada de ellos. Un archivo de benchmark puede tener hasta 4 MiB, unos cuatro millones de letras, y un archivo de texto hasta 1 MiB. Un archivo se rechaza si incumple una regla, si se ha modificado después de guardarlo o si contiene una clave de API que Modelshot tiene disponible en esta sesión. [El benchmark no se acepta](#a-benchmark-is-not-accepted) explica los mensajes.

Un archivo de benchmark lleva una suma de verificación, un código corto que se calcula a partir de su contenido. Si la suma coincide, el contenido no ha cambiado por el camino. Eso no demuestra quién lo ha escrito, que las respuestas sean correctas ni que puedas pasárselo a otros.

En la terminal, usa `modelshot benchmark add FILE`.

### Ejemplo público

Un benchmark de 30 preguntas de razonamiento publicadas que se incluye con la aplicación. Es más difícil que los benchmarks integrados.

La fila es **BIG-Bench Extra Hard**. Al elegirla se abre la [vista previa](#preview-a-benchmark) y no se descarga nada. Su nombre en la vista previa, en una nueva instantánea y en los resultados es `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, o BBEH, es una colección pública de preguntas difíciles. Esta selección tiene 10 de aritmética en varios pasos, 10 de posiciones en el espacio y 10 de orden en el tiempo. Todas son de nivel 3 y se califican con la primera versión de la regla de respuesta corta, [Respuesta corta (BBEH v1)](#grading). Cada instantánea hace las mismas 30, y cada una vale 3,33 puntos de una puntuación sobre 100.

Antes de ejecutarlo con un modelo real, ten en cuenta:

- Las preguntas son largas. Una ejecución envía entre 32.000 y 36.000 [tokens](#glossary) de texto, sin contar las respuestas. El número depende del modelo. Un proveedor de pago los cobra.
- Un modelo puede necesitar una respuesta larga para resolver una pregunta. Una respuesta cortada no recibe calificación. Si ocurre, aumenta el [límite de tokens de salida](#output-token-cap).
- Las preguntas no piden una línea que diga `The answer is:`, pero la calificación busca exactamente esas palabras, sin negrita. Sin ellas, solo puede ser correcta una respuesta cuya primera línea sea el resultado y nada más. Escribe `End your reply with one line in this form: The answer is: X` en el [prompt del sistema](#system-prompt) y mantenlo igual en todas las ejecuciones.
- Las preguntas son públicas. Un modelo puede haberlas visto durante su entrenamiento, así que una puntuación alta puede deberse a la memoria.
- La selección es pequeña y no es oficial. No compares su puntuación con resultados publicados ni la interpretes como una medida de la capacidad general.

Las preguntas pertenecen a sus autores y se comparten con la licencia [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Si modificas una copia o se la pasas a alguien, conserva el autor, la licencia y el texto sobre la fuente. Las preguntas de razonamiento espacial contienen texto de [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, con la [licencia MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). El benchmark no incluye esa licencia: añade su texto a la copia que entregues. El texto sobre la fuente pide que las preguntas no se incluyan en datos de entrenamiento.

En la terminal, `modelshot benchmark show example` lo describe, y `modelshot snapshot --pack example` lo usa.

### Previsualizar un benchmark

Muestra el autor, todas las preguntas, las respuestas esperadas y los métodos de calificación de un benchmark antes de usarlo. No se envía ninguna solicitud.

La página **Benchmark** se abre cuando eliges una fila de tu biblioteca o el ejemplo público, abres un archivo de benchmark o guardas uno que has escrito. También muestra las preguntas de un benchmark del marketplace.

| Botón | Qué hace |
| --- | --- |
| **Usar en nueva instantánea** | Abre [Nueva instantánea](#new-snapshot) con este benchmark seleccionado. Todavía no se inicia ni se envía nada. |
| **Añadir a la biblioteca** | Conserva una copia en este ordenador. El botón no aparece cuando este mismo benchmark ya está en [tu biblioteca](#your-library). |
| **Editar** | Abre una copia en el [editor](#benchmark-editor), para modificarla o para tomar solo algunas de sus preguntas. Esta versión queda como está. |
| **Atrás** | Vuelve al marketplace si vienes de allí. En caso contrario, vuelve a tu borrador si estás escribiendo uno o, si no, a las listas. |

La página muestra, de arriba abajo:

- El nombre, la versión y el número de preguntas.
- El autor y la licencia.
- Si cada instantánea hace las mismas preguntas, o si repite una variante de cada pregunta y hace otra que cambia. Consulta [Variantes de una pregunta](#question-versions).
- **Fuente y verificación**, cerrado al principio: de dónde proceden las preguntas, cómo se han seleccionado, un número llamado **Semilla de muestreo** y la suma de verificación. La semilla es un número que algunos autores usan para seleccionar preguntas. Aparece como **sin especificar** si no hay ninguna. **SHA-256 verificado** significa que el contenido coincide con su suma de verificación. No demuestra quién lo ha escrito.
- **Compartir una copia**, cerrado al principio: el botón para [exportar](#export-a-benchmark) el benchmark y el botón para [publicarlo](#publish-a-benchmark). El segundo aparece después de visitar por primera vez la página **Marketplace**.
- **Preguntas**: una fila por pregunta, con su primera línea y cómo se califica la respuesta. Elige una fila para abrirla.

Una fila abierta muestra el tema, la habilidad, el nivel y el ID de la pregunta. La habilidad se omite si es igual que el tema. A continuación aparecen la pregunta completa tal como la recibe el modelo, la respuesta correcta y la explicación. El modelo solo recibe la pregunta. Una pregunta que evalúa una persona también muestra sus **Criterios**. Los dos botones de la derecha copian la pregunta y la respuesta. Los textos largos aparecen cortados, con un enlace para mostrarlos enteros.

**Este archivo no tiene suma de verificación propia. Comprueba el autor y la licencia.** aparece con un archivo que ha escrito otro programa sin créditos. Puedes usarlo tal como está. Si eliges **Editar** y lo guardas, recibe créditos y una suma de verificación. Rellena antes los créditos, porque el editor solo puede poner ahí `Unknown` y `Check original terms`.

Después de **Usar en nueva instantánea**, el nombre del benchmark aparece en la cuarta opción de **Benchmark** en el formulario. Las [tareas adicionales](#extra-tasks), la [dificultad](#difficulty) y [Guardar como predeterminado](#save-defaults) solo se aplican a las preguntas integradas, así que están ocultas. Para dejar de usar tu benchmark, elige un tamaño integrado. El formulario no conserva el benchmark al cerrar Modelshot, así que añádelo a tu biblioteca.

Para ejecutar solo una parte de un benchmark grande, elige **Editar**, desmarca las casillas de las preguntas que no quieres y elige **Guardar como versión nueva**.

> Si estás escribiendo otro benchmark y no lo has guardado, **Editar** no se abre. Tu borrador sin guardar vuelve a la pantalla y pregunta **¿Descartar los cambios sin guardar?** Elige **Seguir editando** y guarda antes el borrador si lo necesitas.

En la terminal, usa `modelshot benchmark show NAME --questions`.

### Exportar un benchmark

Guarda un benchmark en un archivo que se puede importar en otro ordenador. El archivo no se sube a ningún sitio.

1. Abre la [vista previa](#preview-a-benchmark) del benchmark. Si es un borrador tuyo, primero tienes que [guardarlo](#save-a-benchmark).
2. Abre **Compartir una copia** y elige **Exportar benchmark…**.
3. La ventana **Exportar benchmark** propone la carpeta `exports`, dentro de tu [carpeta de datos](#data-folder), y un nombre formado por el nombre y la versión del benchmark, como `Capitals-1.modelshot-pack`. Puedes escribir otro. Si no pones la extensión `.modelshot-pack`, Modelshot la añade.
4. Elige **Guardar**. El mensaje **Benchmark guardado en** indica dónde está el archivo.

Tú decides cómo hacer llegar el archivo. La otra persona lo abre con [Importar benchmark…](#import-a-benchmark). Si prefieres ofrecérselo a todo el mundo, consulta [Compartir tu propio benchmark](#share-your-own-benchmark).

Un archivo que ya existe nunca se sustituye. Si el nombre está ocupado, **Guardar** sigue en gris, y al dejar el puntero sobre el botón aparece **Ya existe un archivo con este nombre**. En ese caso, escribe otro nombre. El nombre propuesto siempre está libre en la carpeta `exports`. Si vuelves a exportar la misma versión, se añade un número, como en `Capitals-1-2.modelshot-pack`.

Si escribes un nombre ocupado sin su extensión, la ventana se cierra y un mensaje encima de la página indica **ya existe. Elige otro nombre de archivo para conservar el original.** Vuelve a elegir **Exportar benchmark…** y escribe otro nombre.

> El archivo incluye todas las preguntas, respuestas correctas, explicaciones y criterios de evaluación, además de tus créditos, en texto legible. Comprueba que no contenga información privada. Comprueba también que puedes compartir lo que has copiado de otros.

El archivo no contiene tus claves de API, tus ajustes ni ninguna respuesta o resultado de un modelo. Si el texto del benchmark contiene una clave de API que Modelshot tiene disponible en esta sesión, la exportación se rechaza.

Cuando un benchmark es público, sus respuestas pueden acabar en el entrenamiento de un modelo. No compartas una prueba que quieras usar con confianza durante mucho tiempo.

En la línea de comandos, `--pack` acepta el mismo archivo. Consulta [Comandos para crear y repetir instantáneas](#capture-and-repeat-commands).

En la terminal, usa `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página del marketplace

Una lista pública de benchmarks de la comunidad. Consulta sus descripciones y descárgalos a tu biblioteca, gratis y sin cuenta.

Un benchmark es un conjunto de preguntas con respuestas esperadas. Para abrir la lista, elige **Marketplace** en la barra lateral o pulsa Ctrl y 4. También puedes abrirla con **Explorar el marketplace** en la página [Benchmarks](#benchmarks-page).

Cada fila muestra el título de un benchmark, el autor, la fecha, el idioma y una descripción breve. En un marketplace con cuentas, el nombre de GitHub de quien lo ha publicado aparece junto al autor con una @, o solo si ambos nombres coinciden. La etiqueta **En tu biblioteca** señala los que ya tienes. Los últimos que se han añadido aparecen primero. Un benchmark con varias versiones tiene una sola fila, para la versión más reciente. Muestra el día de la primera versión y el de la actualización. En una ventana estrecha solo muestra la actualización, y al colocar el puntero encima aparece el otro día. Elige una fila para [ver sus detalles](#benchmark-details).

| Columna | Qué muestra |
| --- | --- |
| **Preguntas** | Cuántas preguntas tiene el benchmark, con un cuadrado para cada una. Un contorno es una pregunta fácil; un relleno suave, una media; y un relleno intenso, una difícil. En una ventana estrecha solo se muestra el número, junto a la fecha. |
| **Descargas** | Cuántas veces se ha descargado en los últimos 30 días, con una barra por día. Un día sin descargas muestra solo la línea, y un día anterior a la publicación, solo un punto. Todas las filas tienen la misma escala, indicada encima. Una barra que la supera tiene un corte cerca del extremo, y el número más alto aparece al lado o encima. Coloca el puntero sobre una barra para ver la fecha y el número. |
| **Valoración** | La media y el número de valoraciones. La media aparece cuando hay al menos 5. |

Solo un marketplace con cuentas conoce las descargas y las valoraciones. La columna **Valoración** no aparece hasta que alguien ha valorado un benchmark. Las descargas indican cuántas veces se ha descargado un benchmark, no lo bueno que es.

| Botón | Qué hace |
| --- | --- |
| **Actualizar** | Vuelve a leer la lista pública inmediatamente. Muestra **Cargando…** hasta que llega la lista. |
| **Reintentar** | Aparece cuando no se ha podido leer la lista, y la vuelve a pedir. |
| **Mostrar 60 más** | Aparece debajo de las filas si coinciden más de 60 benchmarks. El número es menor cerca del final. |
| **Publicar benchmark** | Abre el formulario para [publicar uno de los tuyos](#publish-a-benchmark). |
| **Iniciar sesión** o **Tu cuenta** | Abre la página para [iniciar sesión](#sign-in-to-a-marketplace), o [tu cuenta](#marketplace-account). |

Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que allí no aparecen los dos últimos.

Modelshot no lee nada del marketplace antes de que abras esta página. Al abrirla, pide la lista si no tiene ninguna o si la última tiene más de un día. Guarda la última lista en la carpeta `marketplace`, dentro de tu [carpeta de datos](#data-folder), así que también puedes leer la página sin conexión. Puedes eliminar esa carpeta en cualquier momento. Si has iniciado sesión en un marketplace, al eliminarla se cierra tu sesión en este ordenador.

> La lista, los archivos y las valoraciones proceden de `api.modelshot.dev`, el servidor del marketplace. Este servidor ve tu dirección de red y lo que pides, y cuenta cuántas veces se descarga cada benchmark cada día, pero no quién lo descarga. Explorar la lista no envía ninguna clave, instantánea ni benchmark tuyos.

| Mensaje | Significado |
| --- | --- |
| **El marketplace no está disponible** | No se ha podido leer la lista y no hay ninguna copia anterior. El texto de debajo indica el motivo. |
| **Comprueba la conexión a internet y vuelve a intentarlo.** | La dirección no ha respondido. Si hay una lista anterior, sigue en la página, con una frase como **Lista actualizada hace 1 día.** Después de 30 días indica la fecha. |
| **Este benchmark no está publicado o se ha quitado.** | La dirección ha respondido, pero el archivo no está allí. |
| **Ha recibido demasiadas solicitudes. Vuelve a intentarlo dentro de unos minutos.** | Espera antes de volver a elegir el botón. |
| **3 benchmarks necesitan una versión más reciente de Modelshot.** | Estos no se muestran. Los demás funcionan con normalidad. |
| **Todavía no hay nada aquí** | Se ha leído la lista, pero no contiene ningún benchmark que esta versión pueda mostrar. |

Un equipo puede mantener su propia lista. Asigna a la variable `MODELSHOT_MARKETPLACE` una dirección `https` o una carpeta antes de iniciar la aplicación. En lugar de **api.modelshot.dev**, la última línea de la página indica entonces el sitio web, o que la lista procede de una carpeta de este ordenador. [Compartir tu propio benchmark](#share-your-own-benchmark) explica cómo crear esa carpeta.

En la terminal, `modelshot marketplace list` muestra la misma lista.

### Buscar un benchmark compartido

Filtra el marketplace por texto, idioma y tema. El filtrado se hace en tu ordenador y no envía ninguna solicitud.

| Control | Qué hace | Al principio |
| --- | --- | --- |
| **Buscar benchmarks** | Muestra solo los benchmarks que contienen todas las palabras que escribes | Vacío |
| **Cualquier idioma** | Muestra solo un idioma de las preguntas | Todos los idiomas |
| **Cualquier tema** | Muestra solo un tema, como **Planificación** | Todos los temas |
| **Más recientes** | Cambia el orden a **Más descargados, 30 días**, **Más descargados, total** o **Mejor valorados**. Solo aparece en un marketplace con cuentas, y **Mejor valorados** solo cuando hay valoraciones. | Más recientes |

La búsqueda lee el título, la descripción, el autor, el idioma en inglés, los temas, las habilidades y el nombre corto de cada benchmark. No lee las preguntas. No importan el orden de las palabras, las mayúsculas ni los acentos, y basta con parte de una palabra. Por ejemplo, `sql english` encuentra un benchmark sobre SQL en inglés, y `comprension` encuentra un título con la palabra «comprensión».

El número que sigue a un idioma o a un tema indica cuántos benchmarks de toda la lista lo tienen. Los demás filtros no cambian ese número. Los temas con más benchmarks aparecen primero, y se ofrecen 40 como máximo. Cada lista solo aparece si hay más de un idioma o tema para elegir.

Los tres filtros se combinan. Una fila solo se muestra si los cumple todos. **No hay coincidencias** significa que ningún benchmark los cumple. Usa menos palabras, o elige **Quitar filtros** para volver a verlo todo.

Los filtros se mantienen mientras consultas un benchmark y vuelves. Se vacían la próxima vez que inicias la aplicación.

En el orden **Más descargados, total**, los números de la columna **Descargas** cuentan todas las descargas. Las barras siguen mostrando los últimos 30 días.

En la terminal, usa `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` o `--sort recent-downloads`.

### Detalles del benchmark

Muestra el autor, el número y la dificultad de las preguntas, las descargas, las valoraciones, la licencia y una pregunta de ejemplo de un benchmark antes de descargarlo.

| Parte | Qué indica |
| --- | --- |
| **Autor** | El nombre que ha dado el autor. Nadie lo ha verificado. |
| **Publicado por** | La persona de GitHub que ha enviado el benchmark. |
| **Publicado el** | El día de la primera versión. |
| **Versión** | La versión más reciente. Si hubo una anterior, aparece al lado el día de la actualización. |
| **Preguntas** | Cuántas hay, y cuántas considera el autor fáciles, medias y difíciles. Son los [niveles](#difficulty) 1, 2 y 3. |
| **Descargas** | Cuántas veces se ha descargado el benchmark en los últimos 30 días y en total. Cada barra es un día. Coloca el puntero encima para ver la fecha y el número. |
| **Valoración** | La media, si hay al menos 5 valoraciones, y cuántas personas han dado cada número de estrellas. |
| **Habilidades evaluadas** | De qué tratan las preguntas, con las palabras del autor. |
| **Pregunta de ejemplo** | Una pregunta tal como la recibe un modelo, sin su respuesta. Si es larga, aparece cortada. El botón situado junto al título la copia. |
| **Calificación** | Cómo obtienen sus puntos las respuestas. Un benchmark puede usar más de un método. |

En **Detalles** aparece el resto:

| Línea | Qué indica |
| --- | --- |
| **Autor** | El texto completo, si es demasiado largo para el espacio que hay bajo el título. |
| **Idioma** | El idioma de las preguntas. |
| **Temas** | Hasta cinco palabras elegidas por el autor. Sirven para [filtrar](#find-a-shared-benchmark) la lista. |
| **Preguntas** | Una de estas dos frases. **Las mismas en cada instantánea.** significa que una comprobación repite todas las preguntas y no añade ninguna nueva. **Cada una tiene variantes, así que una comprobación puede hacer otras nuevas.** significa que cada pregunta existe en varias variantes, así que también obtienes una [puntuación de las nuevas](#fresh-score). |
| **Licencia** | Qué puedes hacer con el texto. Consulta [Compartir tu propio benchmark](#share-your-own-benchmark). Las condiciones que ya tenían las preguntas se siguen aplicando y también aparecen aquí. |
| **Autor anterior** | Quién escribió antes las preguntas, si el archivo lo indica. |
| **Tamaño** | El tamaño del archivo. |

Los métodos de calificación son los que puedes elegir cuando [escribes un benchmark](#grading-method):

| En Calificación | Qué cuenta |
| --- | --- |
| **Texto exacto** | La respuesta completa del modelo tiene que ser la esperada, letra por letra. |
| **Campos JSON** | La respuesta es una lista de valores con nombre, y cuenta cada valor. |
| **Respuesta corta** | Solo cuenta la respuesta final, así que un modelo puede razonar antes. |
| **Respuesta abierta** | Cada respuesta la evalúas tú, o un modelo juez, según sus criterios. |

Las opiniones de otras personas aparecen en **Valoraciones**. Con una cuenta también puedes [valorar](#rate-a-shared-benchmark) el benchmark allí. Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que faltan **Publicado por**, **Descargas**, **Valoración** y **Valoraciones**.

- **Ver todas las preguntas** abre todas las preguntas con sus respuestas esperadas en la [vista previa](#preview-a-benchmark). Si el benchmark no está en tu biblioteca, Modelshot descarga el archivo para mostrarlas y no lo conserva. **Atrás** vuelve a esta página.
- **Descargar** añade el benchmark a tu biblioteca. Consulta [Descargar un benchmark compartido](#download-a-shared-benchmark).
- **Avisar de un problema** informa a los moderadores de una respuesta incorrecta, un texto copiado o datos privados. Consulta [Avisar de un problema en un benchmark](#report-a-shared-benchmark). El botón no aparece en una lista propia.
- **Atrás** vuelve a la lista.

Modelshot verifica que el archivo esté intacto. No puede verificar que todas las respuestas sean correctas, que una pregunta sea justa ni que el texto pertenezca al autor. Lee las preguntas antes de fiarte de una puntuación.

En la terminal, usa `modelshot marketplace show NAME`, y `modelshot marketplace ratings NAME` para ver las estrellas y los comentarios.

### Descargar un benchmark compartido

Verifica el archivo con los datos de la lista del marketplace y añade el benchmark a tu biblioteca. La descarga no inicia ninguna ejecución.

1. Abre el benchmark en el marketplace y elige **Descargar**. El botón muestra **Descargando…** hasta que llega el archivo. Mientras tanto puedes salir de la página. Si después falla la descarga, el mensaje indica el benchmark: **No se ha guardado en tu biblioteca: Leer consultas SQL.**
2. Espera al mensaje **está en tu biblioteca**, que empieza por el título del benchmark.
3. Elige **Usar en nueva instantánea**, que sustituye a **Descargar**. Abre [Nueva instantánea](#new-snapshot) con este benchmark seleccionado. No elige ningún modelo, no concede ningún permiso ni envía ninguna pregunta.

Después, el benchmark funciona sin conexión. También está en [Tu biblioteca](#your-library).

Antes de guardar nada, Modelshot compara la suma de verificación del archivo con la de la lista. Una suma de verificación es un código que revela si un archivo ha cambiado. El archivo puede tener como máximo 4 MiB, tiene que coincidir con su descripción y tiene que superar las mismas verificaciones que un [benchmark importado](#import-a-benchmark). Contiene preguntas, respuestas y reglas de calificación, nunca un programa.

**Comando para la terminal**, en la misma página, es el comando que descarga este benchmark en una terminal. El botón situado al lado lo copia. Abre **Nombre y verificación**, debajo, para ver tres datos:

- El nombre corto, como `read-sql`. Lo usa la [línea de comandos](#marketplace-commands), y tu biblioteca y tus instantáneas lo muestran en lugar del título.
- La versión.
- **SHA-256**, la suma de verificación de la lista.

La suma de verificación detecta un archivo dañado o sustituido. No demuestra quién ha escrito el benchmark.

Si el autor publica una versión nueva, la página vuelve a ofrecer **Descargar**. La versión nueva se añade a tu biblioteca como una segunda entrada, y la antigua se conserva. Dos instantáneas solo se pueden comparar si las dos han usado la misma versión, así que conserva la antigua mientras quieras repetirla.

| Mensaje | Qué hacer |
| --- | --- |
| **es distinto del que hay en la lista. Actualiza la lista y vuelve a intentarlo.** | Vuelve atrás, elige **Actualizar** y descárgalo otra vez. Si el mensaje se repite, el archivo no es el que describe la lista. No lo uses. |
| **su contenido no coincide con su descripción.** | No lo uses, y [avisa del problema](#report-a-shared-benchmark). |
| **el archivo es más grande de lo esperado.** | Haz lo mismo. No se ha guardado nada. |
| **necesita una versión más reciente de Modelshot.** | Instala una versión más reciente. |
| **Comprueba la conexión a internet y vuelve a intentarlo.** | No se ha guardado nada. Vuelve a elegir **Descargar** más tarde. |

> Una ejecución con un proveedor en la nube envía las preguntas del benchmark a ese proveedor y puede costar dinero. La descarga en sí no hace ninguna de las dos cosas.

En la terminal, usa `modelshot marketplace get NAME`.

### Compartir tu propio benchmark

Comparte un benchmark tuyo como archivo o añádelo a una lista que lee un equipo. Modelshot nunca lo publica por ti, así que nada se hace público sin una acción tuya.

Hay tres opciones:

- **El marketplace.** Cualquiera que lo use puede encontrar tu benchmark, y lo publicas desde la aplicación. Consulta [Publicar benchmark](#publish-a-benchmark).
- **Un archivo para personas que conoces.** Abre el benchmark en [Tu biblioteca](#your-library) y elige **Compartir una copia** y después **Exportar benchmark…**. Envía el archivo como prefieras. Los demás lo abren con **Importar benchmark…**. Consulta [Exportar un benchmark](#export-a-benchmark).
- **Una lista propia.** Una carpeta en un disco compartido o en un servidor web funciona como marketplace. Los pasos están más abajo.

Para crear una lista propia necesitas la [línea de comandos](#command-line-basics):

1. Exporta el benchmark. Vuelve a leer todas sus preguntas, respuestas, explicaciones y criterios.
2. Crea una carpeta vacía para la lista, por ejemplo `my-marketplace`.
3. Describe el benchmark con `modelshot marketplace prepare`. Indica un título, un resumen, temas, tu nombre como autor y una licencia.
4. Añade el archivo descrito con `modelshot marketplace accept`. El benchmark queda entonces en la lista.
5. Pide a los demás que asignen a `MODELSHOT_MARKETPLACE` la carpeta o su dirección `https`. Encontrarán el benchmark en **Marketplace**.

[Comandos del marketplace](#marketplace-commands) contiene un ejemplo y todas las opciones.

La licencia indica a los demás qué pueden hacer con tu texto. Elige una de estas cinco:

| Licencia | Qué permite |
| --- | --- |
| `CC-BY-4.0` | Cualquiera puede usarlo y modificarlo si reconoce la autoría. Es la predeterminada. |
| `CC0-1.0` | Cualquiera puede usarlo y modificarlo sin condiciones. |
| `CC-BY-SA-4.0` | Como la primera, y los cambios que se compartan necesitan la misma licencia. |
| `MIT` | Pensada para software. El aviso de derechos de autor tiene que mantenerse. |
| `Apache-2.0` | Pensada para software, con permiso para usar patentes. |

Aplica una licencia solo a un texto que hayas escrito tú o que tengas permiso para compartir. Si el archivo ya indica un autor o una licencia, Modelshot los conserva junto a los tuyos. **Privado** y **Comprueba las condiciones originales** no son licencias, así que la tuya las sustituye.

> Cualquiera que pueda leer la lista puede leer todas las preguntas, respuestas esperadas, explicaciones y criterios, y también tu nombre de autor, la fuente y la licencia. Quien haya descargado una copia la conserva aunque quites el benchmark.

Tus instantáneas, resultados, claves y otros benchmarks no forman parte del archivo. `prepare` rechaza un texto que parezca una clave de API y señala las direcciones de correo y las carpetas de un ordenador personal. No puede detectar todo lo que es privado, así que lee tú el texto.

Ten en cuenta dos cosas antes de compartir:

- Las respuestas de un benchmark público pueden acabar en el entrenamiento de un modelo. En ese caso, el benchmark mide la memoria. No publiques una prueba que quieras usar con confianza durante mucho tiempo.
- Con otro nombre de autor u otra licencia, la copia compartida pasa a ser un benchmark distinto. Sus instantáneas no se pueden comparar con las de tu primer archivo. Descarga la copia compartida y usa esa a partir de entonces.

En la terminal, `modelshot marketplace prepare BENCHMARK` describe un benchmark y crea el archivo que publica una lista. `modelshot marketplace accept` lo añade a una carpeta. `modelshot marketplace publish` lo envía a un marketplace con cuentas, como explica el capítulo siguiente.

## Publicar y valorar benchmarks

Con una cuenta en el marketplace puedes publicar tus propios benchmarks, valorar los de otras personas y ver tus avisos. Este capítulo abarca desde el primer inicio de sesión hasta el trabajo de un moderador. Para buscar, leer y descargar un benchmark nunca hace falta una cuenta.

Una [lista propia](#share-your-own-benchmark) no tiene cuentas, así que allí no aparecen los botones de este capítulo. Aun así, puedes buscar y descargar sus benchmarks.

### Iniciar sesión en un marketplace

Inicia sesión con tu cuenta de GitHub, en la página de GitHub y con un código corto. Modelshot nunca ve tu contraseña.

1. En la página **Marketplace**, elige **Iniciar sesión** y después **Continuar con GitHub**. Aparece un código.
2. Elige **Copiar el código y abrir GitHub**. El navegador abre `https://github.com/login/device`. Pega allí el código.
3. GitHub muestra qué aplicación solicita acceso. Continúa solo si indica **Modelshot Marketplace** y si acabas de iniciar este proceso tú. Solo pide tus datos públicos.
4. Vuelve a Modelshot. La página continúa automáticamente.

> Nunca introduzcas un código que te haya enviado otra persona. Con él, esa persona tendría una sesión iniciada en tu nombre.

El marketplace recibe tu nombre de GitHub, el ID de tu cuenta y su fecha de creación. Los demás ven tu nombre junto a lo que publicas y valoras. Si GitHub rechaza el código o ha caducado, vuelve a elegir **Continuar con GitHub** para obtener uno nuevo.

La sesión dura 90 días, también en la terminal del mismo ordenador. Los datos de la sesión son un archivo privado de la carpeta `marketplace`, dentro de tu [carpeta de datos](#data-folder), y solo se envían al marketplace que los ha emitido. Si inicias sesión en la terminal con la ventana abierta, elige en ella **Iniciar sesión** o **Actualizar** para usar la misma sesión.

**Cerrar sesión**, en **Tu cuenta**, termina la sesión en este ordenador, incluso sin conexión. Se descartan las publicaciones, las valoraciones y los avisos sin enviar, y si hay alguno se pide confirmación. Si has iniciado sesión en varios ordenadores, la página lo indica y ofrece **Cerrar todas las sesiones**. Úsalo si pierdes un ordenador o lo compartes. Si la respuesta no llega, la página indica que puede que ya se haya hecho, y vuelve a leer tu cuenta para mostrar su estado actual.

En la terminal: `modelshot marketplace login`, `modelshot marketplace logout` y `modelshot marketplace logout --everywhere`.

### Cuenta del marketplace

La página de tu cuenta muestra los benchmarks, las valoraciones y los avisos que llevan tu nombre en el marketplace, y te permite retirarlos.

Elige **Tu cuenta** en la página **Marketplace**. Tiene hasta tres listas:

- **Tus benchmarks** contiene todas las versiones que has enviado, con su estado. **Pendiente de aprobación** significa que una persona todavía tiene que leerla. **Oculto por un moderador** aparece con el motivo.
- **Tus valoraciones** contiene tus estrellas y tus comentarios.
- **Tus avisos** contiene los avisos que has enviado con tu nombre, y si un moderador los ha cerrado.

**Eliminar…**, junto a una valoración o un aviso, pide confirmación antes de eliminar nada. Si un moderador ha ocultado una valoración, en su lugar aparece **Eliminar comentario…**, que conserva las estrellas ocultas.

**Retirar…** retira una versión. Ya nadie puede descargarla, pero quien tenga una copia la conserva. Una versión que ha sido pública sigue en tu lista y no se puede volver a usar, así que una corrección necesita un número de versión más alto, como 1.1 después de 1.0. Una valoración que ha ocultado un moderador también sigue en la lista después de eliminarla.

**Eliminar tu cuenta** elimina tu nombre, tus valoraciones y todos los benchmarks que has publicado allí, de forma inmediata y definitiva. Los nombres de los benchmarks que han sido públicos siguen ocupados, también para ti, para que nadie pueda hacerse pasar por ti. En este ordenador no cambia nada. **Datos que se conservan** abre la página del marketplace que enumera el resto. Si no llega ninguna respuesta, Modelshot vuelve a consultar tu cuenta. Si ya no existe, se abre la página **Iniciar sesión** y advierte de que iniciar sesión crearía una cuenta nueva.

Si un moderador ha cerrado tu cuenta, todavía puedes verla y eliminar su contenido. Ya no puedes publicar ni valorar. La página de las condiciones explica cómo reclamar.

En la terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` y `modelshot marketplace delete-account`.

### Publicar benchmark

Publica uno de tus benchmarks en el marketplace, donde cualquiera puede leer todas las preguntas y respuestas, descargarlo y valorarlo.

Nada sale de este ordenador hasta que eliges **Publicar** al final.

> Quien haya descargado una copia la conserva. Vuelve a leer tus preguntas antes de publicar, y busca nombres, direcciones y texto que pertenezca a tu empresa o a tus clientes.

1. Guarda el benchmark en [tu biblioteca](#your-library).
2. En la página **Marketplace**, elige **Publicar benchmark** y selecciónalo en la lista. **Publicar en el marketplace…**, en **Compartir una copia** de un benchmark, lleva al mismo formulario.
3. Descríbelo. Las búsquedas usan el título, la frase sobre lo que pone a prueba y los temas.
4. Elige qué pueden hacer con él los demás, marca las dos casillas y elige **Publicar**.

| Campo | Qué admite |
| --- | --- |
| **Título** | De 3 a 80 caracteres, sin espacios al principio ni al final. Ningún otro benchmark puede tener el mismo. |
| **Descripción** | De 20 a 280 caracteres |
| **Temas, separados por comas** | De 1 a 5, como `math, everyday life` |
| **Idioma de las preguntas** | El idioma en que están escritas. Al principio es inglés, y se puede filtrar por él. |
| **Autor, visible para todos** | Un nombre a tu elección. Tu nombre de GitHub aparece en cualquier caso como el de quien lo publica. |
| **Licencia** | Qué pueden hacer los demás con el texto. Consulta [las cinco que puedes elegir](#share-your-own-benchmark). |
| **Nombre** y **Versión** | Letras sin acentos, cifras, guiones, guiones bajos y puntos. El nombre te pertenece una vez publicado. |

**Revisa lo siguiente.** enumera direcciones de correo, rutas personales y texto que parece una clave. Una clave impide la publicación. También la impide una clave de API que hayas introducido desde que iniciaste Modelshot, sea cual sea su aspecto. Lo demás tienes que valorarlo tú. Ninguna verificación lo detecta todo.

Si el benchmark indica otro autor u otra licencia, esos créditos se conservan en el archivo, y el formulario lo indica. Marca **Este trabajo es mío** solo si el nombre anterior también es tuyo.

Hasta que una persona apruebe uno de tus benchmarks, todo lo que envías queda pendiente, con un máximo de tres versiones a la vez. Encontrarás la respuesta en **Tu cuenta**. Después, los nuevos se publican inmediatamente, a menos que un moderador haya tenido que ocultar antes algo tuyo o las mismas preguntas.

Una versión publicada nunca cambia. Para corregirla, vuelve a publicar el benchmark con el mismo nombre y un número de versión más alto, como 1.1 después de 1.0. Una cuenta puede publicar 10 versiones al día y ocupar 10 MB en total, y un solo archivo puede ocupar 1 MB.

En la terminal: `modelshot marketplace prepare` crea el archivo y `modelshot marketplace publish` lo envía. Consulta [Comandos de la cuenta del marketplace](#marketplace-account-commands).

### Valorar un benchmark compartido

Valora un benchmark con una a cinco estrellas y explica brevemente qué estaba bien o mal. Tu valoración ayuda a otras personas a elegir, y es pública con tu nombre de GitHub.

Abre un benchmark en la página **Marketplace** y baja hasta **Valoraciones**. Elige las estrellas, escribe si quieres un comentario de hasta 500 caracteres y elige **Publicar mi valoración**. Puedes cambiarla en cualquier momento. **Eliminar…** pide confirmación antes de eliminarla.

- Valora solo benchmarks que hayas usado. Las estrellas valoran las preguntas, no el modelo que las ha respondido.
- No puedes valorar tu propio benchmark.
- Tu cuenta de GitHub debe tener al menos 30 días.
- Un moderador puede ocultar un comentario que incumpla las condiciones. El motivo aparece en su lugar y en **Tu cuenta**.

La lista de benchmarks muestra una valoración nueva en unos diez minutos. La media necesita al menos 5 valoraciones, porque una sola dice poco. **Mejor valorados** deja al final los benchmarks que tienen menos de 5. Entre los demás también tiene en cuenta cuántas hay, así que unas pocas muy buenas pesan menos que muchas buenas.

Las valoraciones son opiniones. Lee tú las preguntas antes de fiarte de una puntuación.

En la terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` y `modelshot marketplace ratings`.

### Avisar de un problema en un benchmark

Informa a los moderadores de una respuesta incorrecta, un trabajo copiado, datos privados o algo dañino. Puedes hacerlo sin cuenta, y quien ha publicado el benchmark no sabe quién ha enviado el aviso.

Abre el benchmark en la página **Marketplace**, elige **Avisar de un problema** al final, selecciona el motivo y explica el problema. Indica la pregunta para que se pueda encontrar. **Enviar aviso** está disponible a partir de 10 caracteres.

Si has iniciado sesión, tu aviso lleva tu nombre de GitHub, que solo ven los moderadores. Desmarca **Enviarlo con mi nombre de GitHub** para no incluirlo. Puedes eliminar un aviso con tu nombre en **Tu cuenta**. Uno sin tu nombre no se puede eliminar, porque no hay forma de saber que es tuyo.

Una persona lee todos los avisos. Un aviso respondido se elimina 90 días después.

Una lista propia no tiene ese botón, así que informa a la persona que la mantiene.

En la terminal: `modelshot marketplace report` y `modelshot marketplace unreport`.

### Página de moderación

Los moderadores leen los benchmarks nuevos antes de que se publiquen y responden a los avisos de otras personas. Nadie más ve esta página.

Elige **Moderación** en **Tu cuenta**. La página tiene dos listas.

**Pendientes de aprobación** contiene todo lo que procede de cuentas sin ningún benchmark aprobado. Los siguientes de una cuenta solo quedan pendientes aquí si un moderador ha tenido que ocultar antes algo suyo o las mismas preguntas. **Ver todas las preguntas** abre el benchmark, y solo entonces puedes elegir **Aprobar**. Se publica exactamente el archivo que has leído. Si quien lo publica lo ha cambiado mientras tanto, la página lo indica y tienes que volver a leerlo. No puedes aprobar uno cuyo título o cuyas preguntas ya tenga otro benchmark público. **Rechazar…** pide el motivo, y Modelshot no puede deshacerlo.

**Avisos** contiene los avisos abiertos, agrupados por versión. **Ocultarlo…** retira el benchmark del marketplace y cierra los avisos abiertos sobre lo que oculta. Elige **Ocultar todas las versiones** si el problema está en todas. **Cerrar avisos** los da por respondidos y no cambia nada más.

Modelshot no puede deshacerlo. Un benchmark oculto solo vuelve a aparecer si quien lo publica envía una versión corregida y tú la apruebas.

**Ocultar…**, junto a una valoración del marketplace, oculta esa valoración. Modelshot tampoco puede deshacerlo.

Un motivo tiene al menos 10 caracteres y lo lee la persona afectada. Indica cuál es el problema y qué lo corregiría.

**Cerrar cuenta…** oculta todo lo que ha publicado y valorado una cuenta y cierra los avisos abiertos sobre ella. Esa persona ya no puede participar. Modelshot no puede deshacerlo. Úsalo en casos de abuso repetido o grave. Aquí no puedes cerrar tu propia cuenta.

En la terminal: `modelshot marketplace moderate`, con `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` y `close-account`.

## Crear un benchmark

Crea un benchmark con tus propias preguntas y respuestas esperadas. Modelshot lo ejecuta, califica las respuestas y lo repite en cada comprobación.

Basta con una pregunta y su respuesta. Todo lo demás tiene un valor predeterminado que puedes cambiar más tarde. [Editor de benchmarks](#benchmark-editor) explica paso a paso cómo crear el primero.

### Nuevo benchmark

Selecciona el método de calificación adecuado para la mayoría de tus preguntas, importa preguntas de una hoja de cálculo o parte de un ejemplo.

Se abre con **Nuevo benchmark** en la página [Benchmarks](#benchmarks-page). También puedes llegar de otras tres formas: con **Escribir benchmark nuevo**, en la opción **Propio** de una nueva instantánea, con **Escribir tus propias preguntas** en una página **Instantáneas** vacía o entre los [Primeros pasos](#first-steps) abiertos, y con **Nuevo benchmark** en la [Búsqueda](#search).

En **Método de calificación** hay tres opciones:

| Opción | Cuándo elegirla | Cómo se califican las respuestas |
| --- | --- | --- |
| **Respuestas cortas** | La respuesta es una palabra, un número o una letra, como `Paris`, `85` o `B` | **Respuesta corta** |
| **Respuestas abiertas** | Pides una redacción, un resumen, una traducción o un correo | **Respuesta abierta** |
| **Respuestas en JSON** | Otro programa va a leer la respuesta, o quieres varios valores a la vez | **Campos JSON** |

La primera opción es adecuada para la mayoría de las preguntas. Es la que menos trabajo exige, porque Modelshot califica todas las respuestas por ti.

La opción solo determina cómo se califica la primera pregunta. Puedes cambiar el método de cada pregunta con [Método de calificación](#grading-method), que también ofrece **Texto exacto**.

En **Importar o partir de un ejemplo** hay dos más:

| Opción | Qué se abre |
| --- | --- |
| **Pegar preguntas desde una hoja de cálculo** | Una página para dos columnas, la pregunta y su respuesta, o para un archivo CSV. Consulta [Importar desde una hoja de cálculo](#import-from-a-spreadsheet). Las preguntas se califican como respuesta corta. |
| **Editar un ejemplo** | Un benchmark con el nombre **Everyday questions** y tres preguntas con sus respuestas. Léelas, sustitúyelas por las tuyas o guárdalas como están para ver cómo funciona. |

Para pegar preguntas que quieres evaluar tú, elige primero **Respuestas abiertas** y después **Pegar desde una hoja de cálculo** en el formulario que se abre. La segunda columna contiene entonces lo que debe cumplir una buena respuesta.

**Atrás** vuelve a la lista de benchmarks. Si tienes un borrador sin guardar, aparece en lugar de esta página. Guárdalo o sal de él antes de empezar otro.

En la terminal, `modelshot benchmark new --out quiz.json` crea una hoja que rellenas con tu propio editor.

### Editor de benchmarks

Edita el nombre, las preguntas, las respuestas esperadas y los métodos de calificación de un benchmark. No se envía nada a ningún modelo.

Sigue estos pasos una vez con el ejemplo. No tienen ningún coste.

1. En la página **Benchmarks**, elige **Nuevo benchmark** y después **Respuestas cortas**.
2. Escribe un **Nombre**, por ejemplo `Delivery desk`.
3. En **Pregunta**, pega el primer texto de abajo. En **Respuesta correcta**, escribe `Wednesday`.
4. En **Probar una respuesta**, escribe `The answer is: wednesday.` Aparece **Correcta. Puntuación máxima.**
5. Elige **Añadir pregunta**. Pega el segundo texto de abajo y escribe `135` como respuesta correcta.
6. Elige **Guardar benchmark**. Si falta algo, la página [indica qué es y te lleva allí](#save-a-benchmark).
7. Elige **Usar en nueva instantánea**. Elige **Simulación** como proveedor y **Todas correctas** en **Respuestas simuladas**. Después elige **Crear instantánea**. Es gratis y no envía nada. Todas las respuestas son correctas, porque la simulación copia las tuyas. Esto demuestra que el benchmark funciona, no que tus respuestas sean correctas.
8. Para medir un modelo real, crea otra instantánea con un [proveedor](#provider) distinto. Las preguntas se muestran antes de enviar nada.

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

La página se llama **Nuevo benchmark** mientras escribes uno nuevo, y **Editar benchmark** cuando modificas uno que ya tienes. Tiene estas partes:

| Parte | Qué hace |
| --- | --- |
| **Nombre** | El nombre del benchmark en tu biblioteca, en una nueva instantánea y en los resultados. |
| **Preguntas** | Una fila por pregunta. Elige una fila para abrirla o cerrarla. Su nombre es la primera línea de la pregunta. |
| **Subir** | La flecha de una fila sube la pregunta un puesto. Una instantánea hace las preguntas en este orden. |
| **Quitar** | La cruz de una fila quita la pregunta. **Deshacer**, debajo de la lista, la devuelve a su sitio. Puedes deshacer varias, empezando por la última. |
| **Añadir pregunta** | Añade al final una pregunta vacía y la abre. Se califica como la pregunta anterior. |
| **Pegar desde una hoja de cálculo** | Añade [muchas preguntas a la vez](#import-from-a-spreadsheet). |
| **Más opciones** | Contiene [Versión y créditos](#version-and-credits) y las [variantes de una pregunta](#question-versions). |

En el archivo, un nombre puede tener letras de la A a la Z, cifras, guiones, guiones bajos y puntos, hasta 64 caracteres en total. Puedes escribir cualquier nombre. Si hay que adaptarlo, la línea de debajo muestra cómo quedará, por ejemplo **Se mostrará como «Historia-de-Espana».** para `Historia de España`.

Cuando editas un benchmark con dos o más preguntas, cada fila tiene una casilla. Solo pasan a la versión nueva las preguntas marcadas. **Seleccionar todas** y **Quitar selección** cambian todas las casillas, y el recuento de al lado, como **3 de 3 seleccionadas**, muestra el resultado. Una pregunta sin marcar sigue en el borrador, pero no se buscan errores en ella. Un mensaje indica cuántas excluye la versión nueva. La versión anterior conserva todas las preguntas.

Un benchmark admite hasta 50 preguntas. Al llegar a 50, desaparecen los botones para añadir más.

¿Cuántas necesitas? Todas las preguntas tienen el mismo peso, así que con 2 preguntas un fallo cuesta la mitad de la puntuación, y con 20 cuesta 5 puntos de 100. Cuando [comparas dos instantáneas](#interpreting-score-changes), menos de 6 preguntas nunca pueden mostrar que un cambio es poco probable por azar. Un intervalo para el cambio requiere al menos 12. Prevé, por tanto, 12 o más.

> Un borrador no se guarda hasta que guardas el benchmark. Se mantiene si visitas otras páginas. Si eliges **Atrás** con cambios sin guardar, aparece **¿Descartar los cambios sin guardar?** Elige **Seguir editando** para continuar, o **Descartar borrador** para abandonarlo. Al cerrar la ventana también se pide confirmación. Consulta [Cerrar Modelshot](#closing-modelshot).

En la terminal, `modelshot benchmark edit NAME --out quiz.json` escribe las preguntas en una hoja para modificarlas en tu propio editor, y `modelshot benchmark save quiz.json` lo guarda.

### Pregunta y respuesta

Cada pregunta tiene un prompt, una respuesta esperada y una explicación opcional. Solo se envía al modelo el prompt.

**Pregunta** es todo lo que recibe el modelo, junto con un [prompt del sistema](#system-prompt) si lo has definido. El modelo no sabe nada de ti, de tus otras preguntas ni de ejecuciones anteriores. Por eso, una buena pregunta:

- Da todos los datos necesarios, con sus unidades.
- Tiene una sola respuesta correcta, que has comprobado tú.
- Indica cómo redondear, qué hacer en caso de empate y en qué formato escribir la respuesta.
- Se parece al trabajo que quieres que haga el modelo.
- Es lo bastante difícil para que algunos modelos fallen. Si todas las respuestas son correctas, un modelo mejor no puede demostrarlo.

Por ejemplo, `When does the parcel arrive?` es poco precisa, porque el modelo no sabe cuándo ha salido el paquete. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` sí se puede responder.

El nombre del segundo campo depende de [cómo se califica la respuesta](#grading-method):

| Campo | Se usa con | Qué escribir |
| --- | --- | --- |
| **Respuesta correcta** | **Respuesta corta** | Solo la respuesta, en una línea, como `Wednesday` o `135` |
| **Respuesta exacta** | **Texto exacto** | La respuesta completa, letra por letra |
| **Respuesta correcta, en JSON** | **Campos JSON** | Un objeto JSON, como `{"city": "Paris"}` |
| **Respuesta de ejemplo (opcional)** | **Respuesta abierta** | Un ejemplo que ayuda a la persona que evalúa |

Modelshot compara cada respuesta del modelo con este texto, excepto en el último caso, donde decide una persona. Si el texto es erróneo, las respuestas correctas parecen incorrectas, y Modelshot no puede detectarlo. Calcúlalo dos veces o pregunta a otra persona.

**Explicación (opcional)** es una nota, como `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` Los resultados la muestran debajo de la respuesta esperada, así que meses después puedes ver por qué ha fallado una respuesta sin volver a resolver la pregunta. Si la dejas vacía, los resultados muestran **El autor no ha dado ninguna explicación.** en su lugar.

Una pregunta puede tener hasta 96 KiB, una respuesta hasta 8 KiB y una nota hasta 4 KiB. Un KiB son 1024 bytes. Una letra normal ocupa un byte y una con acento dos, así que 96 KiB son unas 98.000 letras normales. No puede haber dos preguntas iguales en un benchmark.

> Cuando ejecutas el benchmark, cada pregunta se envía al proveedor que eliges. La respuesta y la nota se quedan en tu ordenador, pero puede leerlas cualquiera que reciba el archivo de benchmark, una instantánea creada con él o un informe completo de esa instantánea. No incluyas nombres, contraseñas ni otros datos privados.

Hay una excepción. El [modelo juez](#ai-judge), que inicias tú desde la línea de comandos, recibe la pregunta, la respuesta del modelo, tu respuesta y los criterios de evaluación.

En la terminal, la hoja tiene los campos `question`, `answer` y `explanation`. Consulta [Comandos de benchmarks](#benchmark-commands).

### Método de calificación

Define cómo se califica la respuesta: respuesta corta, texto exacto, campos JSON o respuesta abierta. Cada pregunta puede usar un método distinto.

| Opción | Cuándo usarla | Puntos |
| --- | --- | --- |
| **Respuesta corta** | Una palabra, un número o una letra, también después de una explicación larga | 1 o ninguno |
| **Texto exacto** | Un código o una frase fija, cuando lo que se pone a prueba es el propio formato | 1 o ninguno |
| **Campos JSON** | Varios valores a la vez | 1 por el formato y 1 por cada valor correcto |
| **Respuesta abierta** | Redacciones, resúmenes, traducciones y otros textos libres | 1 por cada criterio que indicas |

Los puntos de una pregunta se dividen entre los que puede obtener, así que todas las preguntas tienen el mismo peso. Un benchmark nuevo empieza con el método que has elegido en [Nuevo benchmark](#new-benchmark), y una pregunta nueva con el de la anterior. Prueba tu elección con [Probar una respuesta](#test-an-answer).

**Respuesta corta** lee la respuesta final del modelo. El modelo puede anunciarla, como en `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` o `\boxed{42}`. También valen las mismas palabras en español, francés, alemán, portugués e italiano, como `Respuesta: 42`. Si el modelo no anuncia ninguna, la respuesta tiene que estar sola en la primera línea o en la última, o en una frase que no diga nada más o que solo repita la pregunta, como `So it is 42.` o `The capital of France is Paris.` También cuenta lo que el modelo dice después de su respuesta. Una respuesta nueva, como `Corrected answer: 43`, sustituye a la anterior. Si el modelo solo se retracta, o da dos respuestas sin decir cuál es la final, no cuenta ninguna. Una respuesta con una condición, como en `If you count both days, the answer is 43`, solo cuenta si no hay otra.

| Respuesta correcta | Respuesta del modelo | Resultado |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Correcta |
| `Paris` | `Paris` | Correcta |
| `Paris` | `**Answer:** Paris` | Correcta |
| `Paris` | `Many people would say Paris` | Sin puntos, la respuesta no está sola |
| `Paris` | `The answer is: Paris, France` | Sin puntos, hay otra palabra |
| `42` | `$\boxed{42}$` | Correcta, así señala LaTeX una respuesta |
| `42` | `The answer is: 42 or 43` | Sin puntos, hay dos respuestas |
| `42` | `The answer is: 42. No, wait: 41` | Sin puntos, el modelo se retracta |
| `85` | `The answer is: 85.0` | Correcta, los números son iguales |
| `1000` | `The answer is: 1,000` | Correcta, el separador de millares no importa |
| `10.5` | `The answer is: 10,5` | Correcta, el signo decimal no importa |
| `0.25` | `The answer is: 1/4` | Correcta, los valores son iguales |
| `7` | `The answer is: seven` | Correcta, los números con palabras cuentan hasta el veinte |
| `08:30` | `The answer is: 8:30` | Correcta, el primer cero no importa |
| `08:30` | `The answer is: 8:30 AM` | Correcta, es la misma hora |
| `15 March 2024` | `The answer is: March 15, 2024` | Correcta, es la misma fecha |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Correcta, es la misma lista |
| `Velázquez` | `The answer is: Velazquez` | Sin puntos, falta el acento |

No importan las mayúsculas, el punto final, la negrita, los signos de LaTeX, el formato de un número ni un `about` delante de él. Los números cuentan por su valor, así que `1/4` y `25%` valen para `0.25`. Un valor redondeado es otro, así que `0.33` no vale para `1/3`. Los números escritos con palabras cuentan hasta el veinte: `seven` vale para `7`, pero `forty-two` no vale para `42`. Las fechas y las horas cuentan en cualquier forma habitual, así que `8:30 PM` vale para `20:30`. Si tu pregunta pide una, como en `Use the form YYYY-MM-DD.`, solo cuenta esa. `5/4/2024` puede ser en abril o en mayo, así que tiene que estar escrita igual. Sí importan los acentos y las palabras de más, y `1:25` no es `85 minutes`. Indica en tu pregunta qué forma y qué idioma esperas. `1,234` y `1.234` son más de mil en unos países y un número decimal en otros, así que una respuesta del modelo con cualquiera de los dos vale para `1234` y para `1.234`. En tu propia respuesta, escribe los miles sin separador y los decimales con un punto. Si tu respuesta es un número como `1.234`, un mensaje avisa de que se lee como un número decimal.

Con las unidades, las opciones y las frases completas también cuenta tu pregunta:

| Pregunta | Respuesta correcta | Respuesta del modelo | Resultado |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Correcta, la pregunta nombra la unidad |
| `How long does it take?` | `85` | `85 minutes` | Correcta, tu respuesta no lleva unidad y decide el número |
| `How long does it take?` | `85 minutes` | `85` | Sin puntos, la pregunta no nombra ninguna unidad |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | Sin puntos, la pregunta usa kilómetros |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Correcta, es la misma cantidad |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | Sin puntos, la pregunta pide minutos |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Correcta, es el texto de la opción B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | Sin puntos, A es otra opción |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Correcta, la frase repite la pregunta |
| `Where is the key?` | `kitchen` | `in the kitchen` | Correcta, las palabras pequeñas de delante no importan |
| `What does print("Yes") show?` | `Yes` | `yes` | Sin puntos, en la salida de un programa cuentan las mayúsculas |
| `Which version is installed?` | `3.10` | `3.1` | Sin puntos, una versión no es un número decimal |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Correcta, las soluciones pueden ir en cualquier orden |

Por eso, nombra la unidad en tu pregunta, como en `How many minutes?` o `Give the price in euros.` Si la pregunta deja abierta la unidad, escríbela en tu respuesta, porque si no solo se comprueba el número. Escribe las opciones como una lista, cada una con su letra o su número, como `A) Shark`.

**Pedir al modelo que termine con «The answer is: …»** añade una línea después de tu pregunta: `End your reply with one line in this form: The answer is: X`. Así, el modelo sabe dónde poner su respuesta y puede explicarse antes. Deja la casilla marcada a menos que tu pregunta ya lo pida. La línea forma parte de la pregunta, así que se envía, se guarda y aparece en la vista previa. Está en inglés, aunque tu pregunta no lo esté. La casilla está marcada en una pregunta nueva, y también en una que cambias de otro método a **Respuesta corta**.

**Texto exacto** exige los mismos caracteres y nada más, con las mismas mayúsculas, espacios y saltos de línea. Para `Wednesday`, la respuesta `Wednesday` es correcta. `wednesday`, `Wednesday.`, `"Wednesday"` y `It is Wednesday` no obtienen ningún punto. Termina tu pregunta con una frase como `Reply with the weekday and nothing else.` Si tu texto empieza o termina con un espacio o una línea vacía, un mensaje lo indica, porque la respuesta del modelo también debe tenerlo.

**Campos JSON** es para datos. JSON es una forma de escribir entre llaves valores con nombre, y cada valor con nombre es un campo. Si la respuesta correcta es `{"chairs": 3, "total": 135}`, una respuesta puede obtener 3 puntos:

| Respuesta | Puntos | Por qué |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 de 3 | El orden no importa |
| `{"chairs": 3, "total": 120}` | 2 de 3 | Un valor es incorrecto |
| `{"chairs": 3, "total": "135"}` | 2 de 3 | Un número entre comillas es texto, no un número |
| `{"chairs": 3, "total": 135.0}` | 2 de 3 | `135` y `135.0` cuentan como distintos |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 de 3 | Al formato le sobra un campo |
| `{"chairs": 3}` | 1 de 3 | Se pierden el formato y un valor |
| `The order is {"chairs": 3, "total": 135}` | 0 de 3 | Hay texto alrededor del objeto |

Tres acentos graves alrededor del objeto, que muchos modelos añaden, también hacen perder todos los puntos. Por eso, indica los campos en tu pregunta y termínala con `Return only the JSON object, without a code block.` El texto de un valor debe coincidir letra por letra, incluidas las mayúsculas, y dentro de una lista cuenta el orden. Tu respuesta necesita de 1 a 12 campos. Sus nombres pueden tener hasta 64 caracteres: letras de la A a la Z, cifras, guiones, guiones bajos y puntos.

**Respuesta abierta** no da ninguna puntuación por sí sola. Modelshot recoge las respuestas, y tú puntúas cada una después con [Evaluar una respuesta](#review-an-answer), o con el [modelo juez](#ai-judge) desde la línea de comandos. Hasta entonces, la respuesta no tiene calificación y no entra en la media. En **Criterios**, escribe un criterio en cada campo, como `Names the two causes` o `Has fewer than 100 words`. **Añadir criterio** añade un campo, hasta 12, y la cruz quita uno. Cada criterio puede tener hasta 1 KiB. Escribe criterios que se puedan responder con sí o no, para que dos personas lleguen al mismo resultado.

En la terminal lo indica el campo `rule` de la hoja, con `short`, `exact`, `json` o `written`. `modelshot benchmark new --rule exact --out quiz.json` crea una hoja con esta regla. Con `--from FILE` aplica la regla a todas las preguntas del archivo.

### Probar una respuesta

Califica una respuesta de prueba con las mismas reglas que una ejecución. La respuesta de prueba no se envía ni se guarda.

El campo aparece en todas las preguntas que califica el propio Modelshot. No aparece con **Respuesta abierta**. El resultado se muestra cuando están rellenadas tu propia respuesta y la que pruebas.

| Mensaje | Significado |
| --- | --- |
| **Correcta. Puntuación máxima.** | Esta respuesta obtiene todos los puntos. |
| **Sin puntos. La respuesta final es distinta.** | Modelshot ha leído una respuesta que no es la tuya. Busca una palabra de más o un acento que falta. |
| **Sin puntos. Solo cambia la unidad.** y qué hacer | El número es el tuyo, pero solo una de las dos respuestas lleva unidad. Nombra la unidad en tu pregunta. |
| **Sin puntos. El modelo da más de una respuesta final.** | El modelo se corrige, como en `42. Actually, 41.`, y Modelshot no puede saber qué respuesta cuenta. |
| **Sin puntos. El texto tiene que ser solo la respuesta o terminar con «The answer is: …».** | El texto es una frase, y Modelshot no puede saber qué parte es la respuesta. |
| **Sin puntos. El texto es distinto, contando los espacios y los signos.** | Con **Texto exacto** cuenta cada carácter. |
| **Sin puntos. Debe ser un solo objeto JSON con exactamente estos campos.** | Con **Campos JSON**, hay otro texto, o falta o sobra un campo. |
| **2 de 3 puntos. total debería ser 135.** | Con **Campos JSON**, este valor es distinto. Los demás obtienen sus puntos. |

Consulta los puntos de cada método en [Método de calificación](#grading-method).

No pruebes solo la respuesta perfecta. Por ejemplo:

- Tu propia respuesta dentro de una frase completa.
- La respuesta con su unidad, o sin su acento.
- Una respuesta incorrecta parecida. Debe fallar.

Si una buena respuesta no obtiene puntos, cambia la pregunta para que pida un formato más claro, o elige otro método de calificación.

El campo admite una respuesta de varias líneas, así que puedes pegarla tal como la escribió el modelo. En un benchmark con [variantes](#question-versions), tu respuesta se compara con la de **Variante 1**.

En la terminal, usa `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Tema, nivel e ID

Etiquetas que agrupan las preguntas en los resultados. No se envían al modelo ni afectan a la calificación.

Abre **Tema, nivel e ID** al final de una pregunta. Puedes dejarlo todo como está. Es útil cuando un benchmark tiene preguntas de distintos tipos.

| Campo | Para qué sirve | Al principio |
| --- | --- | --- |
| **Tema** | La materia, como `history`. Los resultados muestran la puntuación y los cambios de cada tema. | `general` |
| **Habilidad** | Lo que la pregunta pide que haga el modelo, como `dates`. [Puntuación por habilidad](#scores-by-skill) muestra una línea por cada combinación de tema y habilidad. | `general` |
| **ID** | Un nombre para esta pregunta concreta en el archivo de benchmark y en la vista previa. No puede haber dos preguntas con el mismo. | `question-1`, `question-2`, etc. |
| **Nivel** | La dificultad que le asignas: 1 si es fácil, 2 si es media, 3 si es difícil. | 2 |

Asigna el mismo tema a las preguntas relacionadas, escrito siempre igual. Dos o tres temas con varias preguntas cada uno dan más información que diez temas con una.

Nadie comprueba el nivel. Una pregunta de nivel 3 vale lo mismo que una de nivel 1. En un benchmark con [variantes de cada pregunta](#question-versions), las preguntas que cambian y tienen el mismo tema, habilidad y nivel se comparan como un solo grupo.

No suele hacer falta cambiar un ID. Una pregunta conserva su ID cuando editas el benchmark. Si quitas una pregunta, una versión posterior puede asignar su ID a otra. La lista de respuestas muestra la primera línea de una pregunta, no su ID.

El tema, la habilidad y el ID pueden tener hasta 64 caracteres: letras de la A a la Z, cifras, guiones, guiones bajos y puntos. Puedes escribir cualquier texto. Si hay que adaptar una etiqueta, debajo del campo se muestra cómo quedará, por ejemplo **Se guarda como Historia-de-Espana.**

En la terminal, la hoja tiene los campos `topic`, `skill`, `level` e `id`.

### Importar desde una hoja de cálculo

Importa preguntas y respuestas desde dos columnas de una hoja de cálculo o desde un archivo CSV. El resultado se muestra antes de añadir las preguntas.

1. En tu hoja de cálculo, selecciona dos columnas: la pregunta y su respuesta correcta. Una tercera columna puede explicar por qué la respuesta es correcta.
2. Cópialas y pégalas en el cuadro de esta página.
3. Revisa la lista que aparece debajo de **3 preguntas encontradas**, o del número que corresponda. Muestra las cinco primeras.
4. Elige **Añadir 3 preguntas**. El botón indica cuántas se van a añadir.

La página se abre con **Pegar preguntas desde una hoja de cálculo** cuando empiezas un benchmark, o con **Pegar desde una hoja de cálculo** debajo de tus preguntas. Ese botón no aparece en un benchmark con [variantes de una pregunta](#question-versions), y un archivo CSV que abras entonces se rechaza, porque tiene una sola variante de cada pregunta.

**Elegir archivo CSV…** lee un archivo en lugar de pegar el texto. CSV es un formato de texto sencillo que pueden guardar todos los programas de hojas de cálculo. Se admiten los archivos que terminan en `.csv`, `.tsv` o `.txt`, de hasta 1 MiB. Si tu programa ofrece CSV en UTF-8, elígelo para que los acentos se conserven como los has escrito. Un archivo de Excel, Numbers u OpenDocument no se puede leer directamente. Guárdalo antes como CSV. El texto del archivo aparece en el cuadro, donde puedes corregirlo. Si has escrito o pegado allí otro texto, añádelo o bórralo antes. Hasta entonces no se abre ningún archivo, porque sustituiría tu texto.

Cómo se leen las líneas:

- Una línea de la hoja de cálculo es una pregunta. Se omiten las líneas vacías, y también una primera línea como `sep=;`, que algunos programas escriben para Excel.
- Las columnas se separan con tabuladores, comas o puntos y coma, con un espacio detrás o sin él. Si hay un tabulador, se usan los tabuladores, a menos que una coma o un punto y coma encaje claramente mejor, por ejemplo porque divide los encabezados, o en un archivo `.csv` porque divide todas las líneas y el tabulador no. Sin tabuladores, Modelshot usa el signo que divide la mayor parte de las líneas en dos o tres columnas.
- Una celda que contiene el signo de separación o un salto de línea tiene que estar entre comillas dobles. Los programas de hojas de cálculo lo hacen automáticamente.
- La primera línea se omite si sus dos primeras celdas son encabezados, como `Question` y `Answer`, `Prompt` y `Expected`, o `Pregunta` y `Respuesta`. Si los encabezados ponen primero la respuesta, como `Answer` y `Question`, las dos columnas se intercambian. Cualquier otro encabezado se toma por una pregunta, así que quítalo. Hasta cinco líneas con una sola celda situadas encima de los encabezados, como un título, se omiten y se cuentan. Una coma o un punto y coma que crea más celdas que encabezados pertenece a una frase, así que esa línea se omite y se cuenta.
- Una primera columna que solo numera las preguntas no se incluye. Su encabezado es `No`, `Nr`, `#`, `ID` o una palabra parecida, o bien todas las celdas debajo de otro encabezado están vacías o contienen un número como `1` o `q-1`. Si no hay encabezados, tiene que numerar las líneas, como 1, 2 y 3. Cuando se omite una columna así, aparece **La primera columna, «No», no se incluye. Si las preguntas necesitan ese contenido, añádelo a ellas.**
- Una tercera columna es la explicación de por qué la respuesta es correcta, sea cual sea su encabezado. Con otro encabezado, como `Options` o `Topic`, aparece **La columna «Options» se lee como la explicación y no se envía al modelo. Si las preguntas la necesitan, inclúyela en su texto.**
- Puede haber dos columnas que sean la respuesta, como `Solution` y `Answer`. En ese caso, la solución pasa a ser la explicación. Con `Answer` y `Correct answer` no se puede saber, así que no se toma ninguna línea.
- Si una columna con otro encabezado, como `Topic` u `Options`, está delante de la pregunta o entre la pregunta y su respuesta y contiene textos, tampoco se toma ninguna línea. Modelshot no puede saber si las preguntas la necesitan. Lo mismo ocurre con `Input`, `Question` y `Answer`. Escribe ese texto en las preguntas y vuelve a copiar las columnas.

Las preguntas nuevas se califican como la última pregunta de tu borrador, y como **Respuesta corta** si no hay ninguna. Con **Campos JSON**, la segunda columna tiene que contener objetos JSON. Con **Respuesta abierta**, la segunda columna es lo que debe cumplir una buena respuesta.

En las respuestas cortas, **Pedir al modelo que termine con «The answer is: …»** añade una línea a cada pregunta, para que Modelshot encuentre el resultado en una respuesta larga. Al principio está activado. Desactívalo si tus preguntas ya lo piden. Consulta [Método de calificación](#grading-method).

| Mensaje | Significado |
| --- | --- |
| **Cada línea debe tener una pregunta y su respuesta. Copia las dos columnas a la vez.** | No se ha encontrado ninguna pregunta. A menudo se ha copiado una sola columna. |
| **Se omite 1 línea sin pregunta o sin respuesta: «¿Capital?».** | Una de las dos celdas está vacía, o la línea es un título situado encima de los encabezados. El mensaje cita la primera línea de ese tipo. |
| **Se ha omitido 1 línea con demasiadas columnas. Copia solo la pregunta, la respuesta y la explicación.** | Modelshot no adivina qué columna contiene la respuesta ni si la pregunta necesita otra. Una celda que contiene el signo de separación tiene que estar entre comillas dobles. |
| **Un benchmark admite hasta 50 preguntas. Se añaden las primeras 50.** | Las demás se omiten. El número es menor si tu borrador ya tiene preguntas. |

Añadirlas todavía no guarda nada. Las preguntas aparecen cerradas en tu lista, donde puedes abrir y modificar cada una. Si el benchmark no tiene nombre, recibe el del archivo. Una pregunta que aparece dos veces se añade dos veces, y al [guardar](#save-a-benchmark) se indica cuáles son iguales. **Atrás** vuelve sin añadir nada y conserva tu texto. El formulario muestra entonces **3 preguntas pegadas todavía no se han añadido.** o, si es un archivo, **3 preguntas del archivo todavía no se han añadido.** Elige **Mostrar** para volver a ellas o **Descartar** para descartarlas. El benchmark no se puede guardar hasta que decidas qué hacer con ellas. Si has empezado por esta página, **Atrás** pide confirmación antes de que se pierda tu texto.

En la terminal, `modelshot benchmark new --from FILE` lee un archivo CSV, y `modelshot benchmark new --from - --name NAME` lee las líneas que pegas. Los dos comandos guardan las preguntas en tu biblioteca. Con `--out SHEET` crean una hoja que todavía puedes modificar.

### Variantes de una pregunta

Define tres o más variantes de cada pregunta con datos distintos. Cada instantánea repite una variante y añade otra que cambia.

La casilla **Escribir variantes de cada pregunta** está en **Más opciones**. Al principio está desactivada y se aplica a todo el benchmark.

| Qué cambia | Desactivada | Activada |
| --- | --- | --- |
| Lo que escribes para cada pregunta | 1 variante | De 3 a 128 variantes |
| Lo que pregunta una instantánea por cada pregunta | 1 variante | 2 variantes |
| Lo que es igual en cada comprobación | Todas las preguntas | Una variante de cada pregunta |
| Lo que es distinto en cada comprobación | Nada | Otra variante de cada pregunta |

Déjala desactivada en tu primer benchmark. Hay menos que escribir, la ejecución es más corta y siempre comparas respuestas a las mismas preguntas.

Actívala si mides muchas veces el mismo modelo y quieres saber si una buena puntuación se mantiene con preguntas que no acaba de ver. Los resultados muestran entonces dos puntuaciones. La [puntuación de las repetidas](#replay-score) corresponde a la variante que se repite, y la [puntuación de las nuevas](#fresh-score) a la que cambia. A cambio, hay que escribir más y se envía el doble de solicitudes: 10 preguntas pasan a ser 20 en cada instantánea.

Cuando la activas, tu texto pasa a ser **Variante 1**, y cada pregunta recibe otras dos variantes vacías. **Añadir variante** añade una. **Quitar variante** quita una inmediatamente, sin posibilidad de recuperarla, y no aparece mientras una pregunta tenga solo 3. Cada variante tiene su propia pregunta, respuesta y nota. El método de calificación, los criterios para un evaluador, el tema, la habilidad, el nivel y el ID son comunes. Con **Campos JSON**, todas las variantes necesitan los mismos nombres de campo.

Cambia los datos y mantén lo que se pide. Por ejemplo, con la pregunta sobre el paquete que llega 3 días laborables después:

| Variante | El paquete sale el | Respuesta correcta |
| --- | --- | --- |
| **Variante 1** | viernes | `Wednesday` |
| **Variante 2** | lunes | `Thursday` |
| **Variante 3** | jueves | `Tuesday` |

Las variantes deben tener la misma dificultad. Si una es más difícil, la puntuación cambia aunque el modelo no haya cambiado, y Modelshot no puede detectarlo.

La [semilla](#seed) de la primera instantánea decide qué variante se repite. No siempre es **Variante 1**. Una [comprobación](#recheck) la vuelve a preguntar y elige una variante cambiante que no estaba en la instantánea anterior. Con 3 variantes, la cambiante alterna entre las otras dos. Escribe más para una serie larga.

Si vuelves a desactivar la casilla, solo se guarda **Variante 1** de cada pregunta. Las demás siguen en el borrador hasta que guardas o sales, por si cambias de idea.

En la terminal, `modelshot benchmark new --rotating --out quiz.json` crea una hoja con variantes.

### Versión y créditos

El número de versión y el autor, la fuente, la selección y la licencia de un benchmark. Los créditos son opcionales hasta que lo compartes.

Abre **Más opciones** debajo de las preguntas para verlos.

**Versión** es importante después de un cambio. Una puntuación solo tiene sentido junto con las preguntas en las que se basa, así que cada cambio guardado recibe su propia versión. Un benchmark nuevo empieza con `1`. Cuando [editas](#preview-a-benchmark) uno, Modelshot rellena la siguiente que está libre en tu biblioteca: `2` después de `1`, `1.10` después de `1.9`, y `beta-2` después de `beta`. Puedes escribir otra. Puede tener hasta 64 caracteres: letras de la A a la Z, cifras, guiones, guiones bajos y puntos. Si hay que adaptarla, la línea de debajo indica **Se guarda como** y muestra cómo quedará.

Las cuatro notas acompañan al benchmark, también cuando lo compartes:

| Campo | Qué escribir | Al principio |
| --- | --- | --- |
| **Autor** | Quién ha escrito las preguntas. Indica también el primer autor si has copiado algo. | `Local author` |
| **Origen de las preguntas** | Un libro, un examen o una dirección web, o que las has escrito tú | `Original` |
| **Licencia** | Qué pueden hacer los demás con ellas, como `Private` o el nombre de una licencia, por ejemplo `CC BY 4.0` | `Private` |
| **Método de selección** | Por qué estas preguntas y no otras, como `The ten we get most often` | `Manual` |

No cambian nada en la forma de poner a prueba un modelo. Rellénalas antes de compartir el benchmark y, a ser posible, antes de la primera instantánea. También te servirán si abres el archivo un año después.

**Licencia** es una nota, no una protección. No impide nada a quien tenga el archivo. Modelshot no puede saber si tienes derecho a compartir un texto, así que compruébalo tú.

Cuando editas un benchmark, las tres primeras notas se conservan. **Método de selección** cambia a `Manual selection or edit from SHA-256` y un código largo. El código es la suma de verificación de la versión de la que has partido, así que un lector puede ver de dónde procede la tuya. Puedes completarlo o escribir otra cosa.

Ninguna de las cuatro puede estar vacía, y cada una puede tener hasta 4096 bytes, más o menos el mismo número de letras. No admiten saltos de línea. Un salto pegado se convierte en un espacio. La [vista previa](#preview-a-benchmark) muestra el autor y la licencia debajo del nombre, y las otras dos en **Fuente y verificación**.

Esta parte también contiene la casilla de las [variantes de una pregunta](#question-versions). Son variantes de una misma pregunta dentro del mismo benchmark. No tienen relación con el número de versión.

En la terminal, la hoja tiene los campos `version`, `author`, `source`, `license` y `selection`.

### Guardar un benchmark

Valida el benchmark y lo guarda en tu biblioteca. Si falta algo, Modelshot indica el problema y enlaza con el campo.

El botón de la parte superior de la página es **Guardar benchmark** cuando es nuevo y **Guardar como versión nueva** cuando editas uno. Si está todo, se abre la [vista previa](#preview-a-benchmark) del benchmark terminado con el mensaje **Guardado en tu biblioteca.** Desde allí puedes usarlo en una nueva instantánea.

Si falta algo, una línea en la parte superior indica cuántos problemas hay y muestra el primero. Por ejemplo: **Corrige 3 problemas antes de guardar. Nombre. Ponle un nombre al benchmark.** Cada campo que hay que corregir tiene un borde rojo con un mensaje debajo, y su pregunta tiene un símbolo de advertencia en la lista. El cursor ya está en el primero. Cuando lo corriges, su mensaje desaparece, e **Ir al problema** lleva al siguiente. Cuando aparezca **Ya no falta nada.**, vuelve a elegir el botón.

| Mensaje | Qué hacer |
| --- | --- |
| **Ponle un nombre al benchmark.** | Escribe un nombre. |
| **Usa al menos una letra de la A a la Z o una cifra.** | Un nombre, tema, habilidad o ID solo tiene signos o letras que el archivo no admite. Añade una letra sin acento o una cifra. |
| **Escribe la pregunta.** | Una pregunta está vacía. Rellénala o quítala. |
| **Esta pregunta es igual que la pregunta 1.** | Hay dos preguntas iguales. Cambia o quita una. |
| **Esta variante repite otra de la misma pregunta.** | Cambia los datos en una de las variantes. |
| **Añade la respuesta correcta.** | Solo puede faltar en una pregunta que evalúas tú. |
| **Esto no se puede calificar como respuesta corta.** y qué hacer | La respuesta tiene un salto de línea, o solo signos que la calificación no compara. Escríbela en una sola línea, o usa otro [método de calificación](#grading-method). |
| **Una respuesta corta tiene hasta 500 caracteres. Para una más larga, elige «Texto exacto».** | Acorta la respuesta, o usa [Texto exacto](#grading-method). |
| **La coma puede indicar miles o decimales. Escribe el número sin coma, o con un punto para los decimales.** | `1,234` se puede leer de dos maneras. Escribe `1234` o `1.234`. |
| **Escribe solo la respuesta, sin «The answer is».** | Esas palabras señalan el resultado en la respuesta de un modelo, así que no pueden formar parte de él. |
| **2 preguntas pegadas todavía no se han añadido.** | Has salido de la página [Importar desde una hoja de cálculo](#import-from-a-spreadsheet) sin añadirlas. **Mostrar** vuelve a ellas. **Descartar** las descarta. |
| **Escribe la respuesta en JSON, como {"ciudad": "París"}.** | Comprueba las llaves, las comillas y las comas. |
| **El mismo campo aparece dos veces. Deja solo uno.** | Dos campos tienen el mismo nombre, así que solo podría contar uno. |
| **Usa de 1 a 12 campos.** | Quita algunos, o pídelos en una segunda pregunta. |
| **Cambia el nombre del campo** y algo más | El nombre de un campo tiene un espacio, un acento u otro signo, o es demasiado largo. |
| **El número de** un campo **es demasiado largo para compararlo con exactitud. Ponlo entre comillas.** | Escríbelo como texto, y pide también texto al modelo. |
| **Usa los mismos nombres de campo en todas las variantes.** | Compáralos con **Variante 1**. |
| **Escribe de 3 a 128 variantes de esta pregunta.** | La pregunta tiene muy pocas [variantes](#question-versions) o demasiadas. Elige **Añadir variante**, o quita algunas. |
| **Añade un criterio.** | Un criterio está vacío. Rellénalo o quítalo con su cruz. |
| **La pregunta 1 tiene el mismo ID.** | Cambia uno de los dos en [Tema, nivel e ID](#topic-level-and-id). |
| **Selecciona al menos una pregunta.** | No hay ninguna casilla marcada. Marca alguna. |
| **Añade una pregunta.** | La lista está vacía. Elige **Añadir pregunta**. |
| **Un benchmark admite hasta 50 preguntas. Quita algunas.** | Escribe las demás en un segundo benchmark. |
| **Ponle una versión, como 1.** | La versión está vacía, o no tiene ninguna letra sin acento ni ninguna cifra. |
| **Tu biblioteca ya tiene esta versión. Escribe otra.** | Ya existe un benchmark con este nombre y esta versión. Cambia uno de los dos datos. |
| **Rellena los cuatro créditos, cada uno en una línea.** | Una de las [cuatro notas](#version-and-credits) está vacía o supera los 4096 bytes. |
| **Acorta** y un tamaño | Un texto es demasiado largo. Los tamaños máximos son 96 KiB para una pregunta, 8 KiB para una respuesta, 4 KiB para una nota y 1 KiB para un criterio. |

Encima de la página pueden aparecer en rojo otros dos mensajes. **el archivo de benchmark supera los 4 MiB** significa que todo el benchmark tiene demasiado texto, unos cuatro millones de letras, así que divídelo en dos. **datos que contienen una credencial de proveedor** significa que una de tus claves de API está en alguna parte del texto. Quítala.

Al guardar se crea un archivo en la carpeta `benchmarks`, dentro de tu [carpeta de datos](#data-folder). Contiene las preguntas, las respuestas, las notas, los criterios de evaluación, las etiquetas y los créditos como texto legible. No incluye lo que has escrito en [Probar una respuesta](#test-an-answer) ni las preguntas sin marcar.

Una versión guardada nunca cambia. **Guardar como versión nueva** crea un segundo archivo junto al primero, aunque no hayas cambiado nada. Si la versión anterior usaba [Respuesta corta (BBEH v1)](#grading), la nueva usa la regla actual de respuesta corta, y una línea encima de las preguntas lo dice. Si el formulario de una nueva instantánea estaba usando la versión anterior, pasa a usar la nueva, y el mensaje es **Guardado en tu biblioteca. «Nueva instantánea» usa ahora esta versión.** Tus instantáneas conservan las preguntas con las que se crearon.

Las instantáneas creadas con dos versiones no se pueden comparar, por pequeño que sea el cambio, aunque sea un solo crédito. Por eso, corrige tus preguntas antes de empezar una serie larga. Consulta [Las instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

Modelshot verifica el formato de lo que has escrito, pero no puede detectar una respuesta incorrecta ni una pregunta poco clara. Lee cada pregunta en la vista previa como si fueras el modelo. ¿Puedes responder solo con el texto, y tu respuesta es la que aparece debajo?

En la terminal, `modelshot benchmark check FILE` indica todo lo que falta, y `modelshot benchmark save FILE` lo guarda.

## Ajustes y herramientas

### Página de ajustes

Define el aspecto y el comportamiento de inicio de la aplicación. Estos ajustes no afectan a las instantáneas ni a las solicitudes.

Para abrirla, elige **Ajustes** cerca del final de la barra lateral, o pulsa Ctrl y `,`. En un Mac, pulsa Comando en lugar de Ctrl.

Cada cambio se aplica inmediatamente y se guarda para el próximo inicio. No hay ningún botón para guardar, como indica la nota situada junto al título: **Se guardan al cambiarlos**.

| Ajuste | Qué cambia |
| --- | --- |
| **Idioma** | El idioma de los menús, las explicaciones y los resultados. Consulta [Idioma](#language). |
| **Tamaño del texto** | El tamaño del texto y de los controles. Consulta [Tamaño del texto](#text-size). |
| **Tema** | Colores claros u oscuros. Consulta [Tema](#theme). |
| **Barra lateral** | Nombres o solo iconos en el borde izquierdo. Consulta [Barra lateral](#sidebar). |
| **Reducir movimiento** | Si los controles se desvanecen y se deslizan. Consulta [Reducir movimiento](#reduce-motion). |
| **Página de inicio** | La página que aparece al iniciar la aplicación. Consulta [Página de inicio](#startup-page). |
| **Restaurar tamaño de la ventana** | Si la ventana se abre con el último tamaño. Consulta [Restaurar tamaño de la ventana](#restore-window-size). |
| **Visita guiada** | **Hacer la visita guiada** muestra la aplicación con un ejemplo simulado. Consulta [Visita guiada](#guided-tour). |
| **Primeros pasos** | Muestra u oculta la lista de introducción en la página de instantáneas. Consulta [Primeros pasos](#first-steps). |
| **Carpeta de datos** | Muestra dónde están tus archivos. **Copiar ruta** copia esa ubicación para que puedas pegarla en un gestor de archivos o en una terminal. Consulta [Carpeta de datos](#data-folder). |

**Restablecer ajustes**, en la parte superior derecha, devuelve a su estado inicial el aspecto y el inicio de la aplicación. Consulta [Restablecer ajustes](#restore-defaults).

El proveedor, el modelo y las opciones de una ejecución no están en esta página. Se eligen en el formulario de una [nueva instantánea](#new-snapshot), donde **Guardar como predeterminado** conserva algunos de ellos. Consulta [Guardar como predeterminado](#save-defaults). Los comandos de una terminal no usan los ajustes de esta página.

Mientras haya en curso una ejecución iniciada por ti, **Ajustes** y **Herramientas** no están disponibles hasta que termine. Aun así, puedes cambiar el tamaño del texto con el teclado. Una ejecución programada no bloquea la página.

Si un recuadro rojo muestra **Estos ajustes se mantienen hasta que cierres Modelshot. No se han podido guardar**, el resto de la línea indica el motivo, como un disco lleno o un permiso que falta. Corrígelo y vuelve a cambiar cualquier ajuste.

En la terminal, `modelshot config` muestra y cambia los valores predeterminados de una ejecución. Los demás ajustes solo cambian el aspecto de la ventana.

### Idioma

El idioma de la aplicación: inglés, español, francés, alemán, portugués o italiano. Modelshot se inicia en inglés en todos los ordenadores, sea cual sea el idioma de tu sistema.

Para elegir otro, abre **Ajustes** y selecciónalo en la lista situada junto a **Idioma**, en **Apariencia**. Mientras no tengas ninguna instantánea, los seis idiomas aparecen también al final de la página **Instantáneas**. Cada uno aparece con su nombre en el propio idioma, así que puedes encontrar el tuyo aunque no entiendas el resto de la página. El cambio se aplica inmediatamente.

Cambia los menús, los botones, las explicaciones, los mensajes y el formato de las fechas y los números. En un campo numérico, como **Temperatura**, puedes escribir una coma o un punto delante de los decimales. No cambia lo siguiente:

- Lo que recibe un modelo. Una pregunta con otras palabras es otra pregunta, y ya no podrías comparar sus respuestas con las anteriores.
- Las preguntas, las respuestas, las evaluaciones y los nombres, que siguen en el idioma en que se escribieron.
- Las instantáneas y los archivos exportados, que contienen sus notas en inglés. Así, un archivo significa lo mismo en todos los ordenadores.

Para preguntar a un modelo en tu propio idioma, [escribe un benchmark](#new-benchmark) en ese idioma.

En la terminal, todo está en inglés, para que un script lea las mismas palabras en todos los ordenadores. No hay ningún comando para cambiarlo.

### Tamaño del texto

Ajusta el tamaño del texto y de los controles entre el 80 % y el 200 %. El valor predeterminado es el 110 %.

Aumenta el tamaño si tienes que acercarte a la pantalla para leer. Todo lo demás crece en proporción.

Se elige en **Apariencia**, dentro de **Ajustes**:

- **Automático** elige un tamaño según la altura de la pantalla. Está desactivado de forma predeterminada. Si desmarcas la casilla, el tamaño se queda en el número que se muestra.
- Los botones menos y más cambian el tamaño al siguiente paso del 10 %. También desactivan **Automático**.

Puedes cambiar el tamaño en todas las páginas, también durante una ejecución:

| Acción | Teclas o gesto |
| --- | --- |
| Cambiar el tamaño paso a paso | Mantén pulsada la tecla Ctrl y gira la rueda del ratón, o pellizca en un panel táctil |
| Aumentar el texto | Ctrl y `+` |
| Reducir el texto | Ctrl y `-` |
| Volver al 110 % | Ctrl y `0` |

En un Mac, pulsa Comando en lugar de Ctrl. Después de cada uno de estos cambios, el nuevo tamaño aparece un momento en la parte superior de la ventana.

Con **Automático**, el tamaño depende de la altura de la pantalla en las unidades que usa tu sistema. En una pantalla con ampliación del sistema, este número es menor que el número de píxeles.

| Altura de la pantalla | Tamaño |
| --- | --- |
| Menos de 800 | 110 % |
| De 800 a 1299 | 120 % |
| De 1300 a 1899 | 140 % |
| 1900 o más | 160 % |

Se tiene en cuenta la pantalla en la que se ha abierto la ventana. Si mueves la ventana a otra pantalla y el texto no resulta adecuado, elige tú un tamaño. Si el sistema no informa sobre la pantalla, **Automático** significa 120 %.

Un texto grande necesita más espacio. En una ventana pequeña, la barra lateral pasa a mostrar iconos y, si aun así falta espacio, las barras de desplazamiento permiten llegar al resto de la página. Si prefieres un texto grande y los nombres en la barra lateral, ensancha la ventana.

En la terminal, el tamaño de las letras es el de tu terminal, así que no hay ningún comando para esto.

### Tema

Define el modo claro, el modo oscuro o el modo del sistema operativo.

| Opción | Aspecto |
| --- | --- |
| **Sistema** | El modo claro u oscuro de Windows o macOS, también cuando cambia. Es el valor predeterminado. |
| **Claro** | Texto oscuro sobre una página clara. |
| **Oscuro** | Texto claro sobre una página oscura. |

En Linux, la aplicación no recibe el ajuste del sistema, así que **Sistema** significa allí siempre colores claros. Elige **Oscuro** si lo prefieres.

El cambio se ve inmediatamente y se conserva para el próximo inicio. Puedes hacerlo en tres sitios:

- **Ajustes**, en **Apariencia**.
- **Herramientas**, también en **Apariencia**.
- La [búsqueda](#search), donde los tres se llaman **Tema del sistema**, **Tema claro** y **Tema oscuro**.

En la terminal, los colores son los de tu terminal, así que no hay ningún comando para esto.

### Barra lateral

Muestra la barra lateral con nombres e iconos, o solo con iconos para dejar más espacio a la página.

| Opción | Aspecto |
| --- | --- |
| **Automático** | Nombres e iconos mientras quepan en la ventana, y solo iconos en una ventana estrecha. Es el valor predeterminado. |
| **Solo iconos** | Siempre solo los iconos. |

**Contraer barra lateral**, el botón situado junto al nombre Modelshot, elige **Solo iconos**. **Expandir barra lateral**, encima de los iconos, vuelve a **Automático**. Ctrl y B hacen lo mismo. En un Mac, pulsa Comando en lugar de Ctrl. La elección se conserva al reiniciar.

Con **Automático**, un [tamaño del texto](#text-size) mayor y este manual junto a la página también ocupan espacio. Por eso los nombres pueden desaparecer aunque no hayas cambiado la ventana. Ensancha la ventana, elige un texto más pequeño o cierra el manual para volver a verlos. Mientras tanto no hay botón, y Ctrl y B eligen **Automático** y muestran qué hace falta.

Mientras solo se muestran iconos:

- Deja el puntero sobre un icono para ver su nombre.
- Las flechas para ir [atrás y adelante](#back-and-forward) no se muestran. Las teclas y los botones del ratón siguen funcionando.
- La lista **Recientes** con tus últimas instantáneas se reduce a la que está abierta. La [página de instantáneas](#snapshots-page) sigue mostrándolas todas.
- Una [programación](#active-schedule) activa aparece como un punto en su icono.

Elige **Solo iconos** si quieres una página ancha para respuestas largas y ya conoces los iconos.

En la terminal no hay barra lateral ni ningún comando para ella.

### Reducir movimiento

Desactiva las transiciones, como los interruptores que se deslizan y los paneles que se desvanecen. De forma predeterminada está desactivado.

Actívalo si el movimiento en la pantalla te cansa o te molesta. Los controles cambian entonces sin transición, y los cuadrados que muestran el progreso de una ejecución dejan de parpadear.

No cambia nada más. Modelshot no lee el ajuste equivalente de tu sistema operativo, así que activa este aunque uses aquel.

En la terminal no se mueve nada, así que no hay ningún comando para esto.

### Página de inicio

La página que Modelshot abre al iniciarse.

| Opción | Adecuada si sobre todo quieres |
| --- | --- |
| **Instantáneas** | Leer y comparar resultados anteriores. Es el valor predeterminado. |
| **Nueva instantánea** | Preguntar directamente a un modelo. Solo abre el formulario. No se envía nada antes de que inicies tú una ejecución. |
| **Benchmarks** | Escribir o editar tus propias preguntas. |

La opción se aplica a partir del próximo inicio. La página actual sigue abierta.

Si inicias Modelshot al abrir un archivo, se muestra ese archivo en lugar de la página de inicio.

En la terminal, cada comando va directamente a su resultado, así que no hay página de inicio.

### Restaurar tamaño de la ventana

Abre la ventana con el tamaño que tenía al cerrar Modelshot. De forma predeterminada está activado.

Modelshot conserva el ancho, el alto y si la ventana ocupaba toda la pantalla. No conserva la posición, porque tu sistema decide dónde aparece una ventana. Si el último tamaño no cabe en la pantalla, la ventana se abre más pequeña.

Si lo desactivas, se elimina el tamaño guardado. A partir de entonces, la aplicación se inicia siempre con el tamaño inicial habitual, que es amplio y se ajusta a tu pantalla.

Desactívalo, por ejemplo, si compartes un ordenador o si cambias a menudo entre una pantalla grande y una pequeña.

En la terminal, el tamaño de la ventana lo controla tu terminal, así que no hay ningún comando para esto.

### Restablecer ajustes

Restablece los ajustes de aspecto e inicio. Las instantáneas, los benchmarks y las claves de API no se ven afectados.

El botón está en la parte superior derecha de **Ajustes**. Se aplica inmediatamente, sin preguntar. El mensaje **Se han restablecido los valores predeterminados de la interfaz.** lo confirma. No hay ningún botón para deshacerlo, pero puedes volver a elegir cada ajuste.

| Vuelve a su estado inicial | Valor |
| --- | --- |
| [Idioma](#language) | Inglés |
| [Tamaño del texto](#text-size) | 110 % |
| [Tema](#theme) | **Sistema** |
| [Barra lateral](#sidebar) | **Automático** |
| [Reducir movimiento](#reduce-motion) | Desactivado |
| [Página de inicio](#startup-page) | **Instantáneas** |
| [Restaurar tamaño de la ventana](#restore-window-size) | Activado |
| [Primeros pasos](#first-steps) | Visibles hasta la quinta instantánea o hasta completar todos los pasos |
| Ancho de la lista de respuestas | El ancho inicial |

El botón no modifica tus instantáneas ni benchmarks, la [referencia](#baseline) fijada, tus [modelos guardados](#saved-models), tus [perfiles de ajustes](#settings-profiles), una clave guardada ni lo que se ha conservado con [Guardar como predeterminado](#save-defaults).

Para que el formulario de una nueva instantánea recupere sus valores iniciales, cámbialos allí y vuelve a elegir **Guardar como predeterminado**.

En la terminal, `modelshot config --reset` restablece los valores predeterminados de una ejecución. No hay ningún comando para el aspecto de la ventana.

### Menú Herramientas

Acciones que no pertenecen a una sola página: abrir un archivo, iniciar la visita guiada, crear el ejemplo sin conexión, reconstruir el índice y cambiar el tema.

Elige **Herramientas** al final de la barra lateral.

| Opción | Qué hace |
| --- | --- |
| **Abrir instantánea…** | Abre una instantánea de cualquier carpeta. Ctrl y O hace lo mismo. Aquí también puedes elegir un archivo de benchmark. Consulta [Abrir un archivo de instantánea](#open-a-snapshot-file). |
| **Hacer la visita guiada** | Muestra las partes principales de la aplicación en un minuto aproximadamente, con un ejemplo simulado. Consulta [Visita guiada](#guided-tour). |
| **Ejecutar ejemplo sin conexión** | Crea dos instantáneas simuladas y las abre como una comparación. |
| **Reconstruir índice** | Vuelve a leer todas las instantáneas guardadas y crea una lista nueva. Consulta [Reconstruir índice](#rebuild-index). |
| **Sistema**, **Claro**, **Oscuro** | Eligen los colores. Consulta [Tema](#theme). |
| **Atajos de teclado** | Muestra la lista de teclas. Consulta [Atajos de teclado](#keyboard-shortcuts). |
| **Acerca de Modelshot** | Muestra la versión, el copyright y la licencia de Modelshot. **Licencia y código fuente** abre su página de GitHub en tu navegador. **Licencia de la tipografía** abre la licencia del tipo de letra que se usa en la pantalla. |

**Ejecutar ejemplo sin conexión** no necesita cuenta, clave de API ni conexión de red. Sus dos instantáneas tienen 12 preguntas cada una. La primera solo tiene respuestas correctas y la segunda tiene algunas incorrectas, así que muestra cómo se ve una bajada. Las preguntas son siempre las mismas.

Cada ejemplo se guarda en una carpeta propia dentro de `examples`, en tu [carpeta de datos](#data-folder). No se añade a tus instantáneas guardadas. Para ver más tarde uno de sus archivos, elige **Abrir instantánea…**. Puedes eliminar estas carpetas en cualquier momento.

El ejemplo tiene su propia [referencia](#baseline). Desaparece cuando vas a otra página de la barra lateral o abres otra instantánea. Si habías fijado una tuya, entonces se recupera.

Mientras haya en curso una ejecución iniciada por ti, el menú no está disponible hasta que termine. Una ejecución programada no lo bloquea.

En la terminal, cada opción es un comando independiente, como `modelshot manual`, `modelshot paths` o `modelshot --version`.

### Atajos de teclado

Atajos para abrir páginas, recorrer los resultados y cambiar el tamaño del texto. Ningún atajo inicia una ejecución ni concede un permiso.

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
| Atrás, adelante | Alt y flecha izquierda, Alt y flecha derecha |

| Al leer resultados | Teclas |
| --- | --- |
| Resumen, Respuestas o la última pestaña | 1, 2 o 3 |
| Respuesta siguiente | Flecha hacia abajo o J |
| Respuesta anterior | Flecha hacia arriba o K |
| Moverse por el mapa de respuestas | Las cuatro teclas de flecha |
| Abrir la respuesta marcada del mapa | Intro |

| Interfaz | Teclas |
| --- | --- |
| Control siguiente | Tab |
| Control anterior | Mayús y Tab |
| Usar el control marcado | Espacio |
| Desplazarse por una página | Re Pág, Av Pág, Inicio o Fin |
| Texto más grande, más pequeño o predeterminado | Ctrl y `+`, `-` o `0` |
| Texto más grande o más pequeño | Ctrl y la rueda del ratón |
| Contraer o expandir la barra lateral | Ctrl y B |
| Ajustes | Ctrl y `,` |
| Cerrar un panel | Esc |
| Mostrar la lista de atajos | Ctrl y `/` |

| Ayuda | Teclas |
| --- | --- |
| Ayuda del control en uso o de la página | F1 |
| Ayuda de un control | Ctrl y un clic en él |

Un contorno marca el control en el que está el teclado. Si mantienes pulsada un momento la tecla Ctrl, aparece un contorno alrededor de todo lo que tiene una explicación. Consulta [Ayuda contextual](#contextual-help).

Ten en cuenta también:

- Las teclas 1, 2, 3, J y K no hacen nada mientras escribes en un campo. Las flechas hacia arriba y hacia abajo siguen moviendo la lista de respuestas mientras buscas en ella.
- La línea que separa la lista de respuestas de la respuesta también es un control. Llega a ella con Tab y pulsa la flecha izquierda o derecha para cambiar el ancho de la lista. También puedes arrastrarla. Un doble clic recupera su ancho inicial.
- Para ir [atrás y adelante](#back-and-forward) en un Mac, pulsa Comando y una flecha. En un campo, estas teclas mueven el cursor.
- En un Mac, Comando y W cierran la ventana, y Comando y M la minimizan.
- Las teclas de la primera tabla, y las de **Ajustes** y de la lista de atajos, no responden mientras haya en curso una ejecución iniciada por ti. Tampoco responden mientras estén abiertos el formulario **Evaluar respuesta**, un cuadro de diálogo de archivos, la búsqueda u otro cuadro de diálogo, ni mientras este manual esté sobre la página como panel. Ctrl y B dejan de responder en los mismos casos, salvo durante una ejecución.
- Un atajo depende del carácter que escribe la tecla, sea cual sea la distribución del teclado. En un teclado español, Ctrl y `/` son Ctrl, Mayús y 7. Con otro alfabeto, como el griego o el ruso, cuenta la tecla que ocupa el mismo lugar que en un teclado estadounidense.
- Las teclas 1 a 4 y 0 cuentan como números aunque necesiten Mayús para escribirlos, como en Francia. Si una de ellas escribe `+`, `-` o `/`, como en Chequia, usa el teclado numérico para ese signo.
- Durante la [visita guiada](#guided-tour), las flechas izquierda y derecha cambian de paso y Esc la termina.

En la terminal, el único atajo es Ctrl y C, que termina una ejecución de forma ordenada.

### Reconstruir índice

Vuelve a leer todos los archivos de instantáneas y crea de nuevo el índice que usa la lista de instantáneas. Las instantáneas no se modifican.

La lista recoge los cambios de la carpeta `snapshots` mientras la aplicación está abierta, incluidas las instantáneas que guarda un comando en una terminal. Reconstruye el índice en dos casos:

- La lista sigue sin coincidir con los archivos del disco.
- La página de instantáneas muestra **El índice no está disponible. Se leen directamente los archivos locales.** El índice está dañado o no se puede abrir. La lista sigue funcionando, pero puede tardar más en cargarse.

Elige **Herramientas** y después **Reconstruir índice**. Con muchos archivos o archivos grandes, puede tardar un rato. Al final aparece uno de estos dos mensajes:

- **Se han vuelto a leer los archivos de instantáneas y se ha reconstruido el historial.** La lista está actualizada.
- **Se han vuelto a leer los archivos de instantáneas. No se ha podido escribir el índice, así que se leen cada vez.** La lista es correcta, pero no se puede escribir en la [carpeta de datos](#data-folder). Comprueba los permisos de esa carpeta y el espacio libre del disco.

Modelshot también lee la carpeta en cada inicio y después de cada cambio, así que rara vez hace falta reconstruirlo. La lista solo incluye los archivos que están directamente en `snapshots` y cuyo nombre termina en `.modelshot`.

Durante el proceso se verifican todos los archivos. Uno que no supera la verificación aparece como **Instantánea no válida** y no se mueve. La misma instantánea con dos nombres cuenta una sola vez. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

El índice es el archivo `history.sqlite3` de la carpeta de datos. Contiene nombres de archivos, horas, proveedores, nombres de modelos, nombres de benchmarks y puntuaciones, pero no preguntas ni respuestas. Un índice dañado no se elimina. Recibe un nombre nuevo que empieza por `history-damaged`.

Reconstruir el índice no puede recuperar una instantánea cuyo archivo ya no existe. Para eso necesitas una [copia de seguridad](#back-up-or-move-your-data).

En la terminal, `modelshot history --rebuild` hace lo mismo y muestra la lista.

## Archivos y privacidad

### Carpeta de datos

La carpeta que contiene tus instantáneas, benchmarks, informes y ajustes. Desinstalar la aplicación no la elimina.

Para ver dónde está, abre **Ajustes** y busca **Carpeta de datos** en **Archivos**. Ahí aparece la ruta, y **Copiar ruta** la copia. Pégala en la barra de direcciones de un gestor de archivos o en una terminal.

| Sistema | Ubicación habitual |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

En Linux, la variable `XDG_DATA_HOME` puede cambiar su ubicación. En Windows y macOS se sigue usando la carpeta de una versión preliminar, si existe.

| En la carpeta | Qué contiene |
| --- | --- |
| `snapshots` | Tus instantáneas, un archivo por cada una. Un archivo que termina en `.pending` corresponde a una ejecución en curso o a una interrumpida. |
| `benchmarks` | Los benchmarks de [tu biblioteca](#your-library), también los que has descargado. |
| `exports` | La ubicación propuesta para los informes y otros archivos que guardas. |
| `examples` | Parejas de instantáneas simuladas de la visita guiada y de **Ejecutar ejemplo sin conexión**. Puedes eliminarlas. |
| `recovered` | Archivos de ejecuciones interrumpidas, que se conservan después de **Recuperar sin conexión**. |
| `marketplace` | La última lista del [marketplace](#marketplace-page) y los [datos de tu sesión](#sign-in-to-a-marketplace). Si la eliminas, se cierra tu sesión en este ordenador. |
| `preferences.json` | Lo que se ha conservado con [Guardar como predeterminado](#save-defaults) para el formulario de una nueva instantánea. |
| `saved.json` | Tus [modelos guardados](#saved-models) y [perfiles de ajustes](#settings-profiles). |
| `interface.json` | Las opciones de la [página de ajustes](#settings-page) y el tamaño de la ventana. |
| `kept-keys.json` | Los nombres de los proveedores cuya clave guarda tu sistema. Nunca contiene una clave. |
| `baseline.id` | Qué instantánea es la [referencia](#baseline) fijada. |
| `unsaved-benchmark.json` | El benchmark que estabas escribiendo cuando Modelshot se cerró sin preguntar. Se abre la próxima vez que inicies Modelshot sin otro archivo, y entonces este desaparece. |
| `history.sqlite3` | El [índice](#rebuild-index), una lista que se puede volver a crear. |
| `.lock` | Un archivo vacío. Sirve para que la aplicación y la terminal se turnen cuando las dos cambian algo. |

Las carpetas y los archivos se crean cuando hacen falta por primera vez, así que puede que en la tuya haya menos.

Los nombres que empiezan por `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` o `unreadable-benchmark` son archivos antiguos que no se han podido leer. Modelshot los conserva en lugar de eliminarlos. Lo mismo ocurre con un archivo de `benchmarks` que termina en `.damaged`. Puedes eliminarlos cuando no necesites su contenido.

En Linux y macOS, Modelshot crea sus carpetas y archivos de forma que solo tu cuenta de usuario pueda leerlos. En Windows se aplican los permisos de la carpeta que la contiene.

Para usar otra carpeta, asigna a la variable `MODELSHOT_HOME` una ruta completa antes de iniciar la aplicación o un comando. Los dos la usan. Así puedes mantener separados distintos proyectos:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

En PowerShell para Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

En la terminal, `modelshot paths` muestra dónde están tus archivos, y `modelshot paths --only data` muestra solo esta carpeta.

### Copia de seguridad y traslado de datos

Copia la carpeta de datos para hacer una copia de seguridad de tus instantáneas o para trasladarlas a otro ordenador. Modelshot no crea copias de seguridad.

Para hacer una copia de seguridad:

1. Espera a que terminen todas las ejecuciones y cierra la aplicación.
2. Busca la [carpeta de datos](#data-folder). **Copiar ruta**, en **Ajustes**, copia su ubicación.
3. Copia la carpeta completa en un lugar privado, como un disco que solo uses tú.

Los archivos que has guardado en otras carpetas no están incluidos. Cópialos también.

Si no quieres copiarlo todo, elige en esta lista:

| Copia | Para conservar |
| --- | --- |
| `snapshots` y `baseline.id` | Tus resultados y la [referencia](#baseline) fijada |
| `benchmarks` | Tus propias preguntas y las descargadas |
| `exports` | Los informes y otros archivos que has guardado allí |
| `preferences.json` y `saved.json` | Los valores predeterminados, los modelos y los perfiles de ajustes guardados |
| `interface.json` | El tamaño del texto, el tema y las demás opciones de **Ajustes** |

Nunca necesitas `history.sqlite3` ni `marketplace`. Modelshot vuelve a crear el primero y la lista, y puedes volver a iniciar sesión. No incluyas `marketplace` en una copia que puedan abrir otras personas, porque contiene los [datos de tu sesión](#sign-in-to-a-marketplace) durante 90 días como máximo.

Las claves de API no están en la carpeta. Si has [guardado una clave](#remember-a-key), está en el almacén de contraseñas de tu sistema, y una copia de la carpeta no la incluye. Vuelve a introducir tus claves en el otro ordenador.

Para trasladar los datos a otro ordenador o restaurar una copia de seguridad:

1. Instala allí Modelshot e inícialo una vez, para que exista la carpeta de datos. Después ciérralo.
2. Copia tus archivos en las mismas ubicaciones dentro de esa carpeta. No sustituyas un archivo que todavía necesites.
3. Inicia la aplicación. Las instantáneas aparecen en la lista.

La misma instantánea con dos nombres cuenta una sola vez. Para verificar un archivo, indica su ruta en este comando:

```sh
modelshot verify before.modelshot
```

Una versión anterior de Modelshot puede rechazar archivos de una más reciente, así que instala la misma versión o una posterior.

Mantén la propia carpeta de datos en un disco de este ordenador. Una ejecución con un modelo real necesita bloquear allí un archivo, y algunos discos de red no lo permiten. Una carpeta que se copia en un servicio en la nube envía allí tus preguntas y respuestas.

> Una copia de seguridad no está cifrada. Quien pueda abrirla puede leer todas las preguntas y respuestas que contiene.

### Información privada

Describe qué datos se quedan en este ordenador, qué datos se envían a otros y qué pueden revelar tus archivos. Modelshot no recopila datos de uso.

Solo sale algo de este ordenador en estos casos:

| Cuándo | Qué se envía y a quién |
| --- | --- |
| Una ejecución con un proveedor en la nube | Las preguntas, tu prompt del sistema, los ajustes y tu clave de API, a ese proveedor. A OpenRouter también se le pregunta cuánto ha costado una respuesta. |
| Una ejecución con un servidor de este ordenador | Las preguntas, tu prompt del sistema y los ajustes, a ese servidor. El servidor puede reenviarlos, y Modelshot no puede verlo. |
| **Cargar modelos**, o Intro en el campo **Clave de API** | Una solicitud de la lista de modelos, al proveedor o servidor que has elegido. Un proveedor en la nube también recibe tu clave. No se envía ninguna pregunta. |
| Un modelo juez, iniciado en una terminal | La pregunta, la respuesta esperada, los criterios y la respuesta, al modelo juez que indicas |
| **Marketplace** | Una solicitud de la lista, o del archivo y las valoraciones del benchmark que eliges, a `api.modelshot.dev` o a la lista que usas en su lugar. El servidor ve tu dirección de red. |
| Una cuenta en el marketplace | Tu inicio de sesión, y lo que publicas, valoras, escribes o comunicas en un aviso cuando pulsas el botón que lo envía, al mismo servidor |
| Un enlace como **Obtener clave** | Tu navegador web abre la página. |

Ninguna pregunta se envía a un proveedor en la nube antes de que lo permitas. Consulta [Datos enviados a los proveedores](#data-sent-to-providers), [Modelo juez](#ai-judge) y [Página del marketplace](#marketplace-page). Un informe guardado no carga nada de la red cuando lo abres.

Los archivos no están cifrados. Cualquiera que pueda abrirlos puede leerlos, también en una copia de seguridad.

| Archivo | Qué puede revelar |
| --- | --- |
| Instantánea, o un archivo que termina en `.pending` | Preguntas, respuestas esperadas, respuestas, prompt del sistema, ajustes y costes comunicados |
| Benchmark | Preguntas, respuestas esperadas y explicaciones |
| `saved.json` | Los nombres de tus modelos, las direcciones de servidores y los prompts del sistema de tus perfiles |
| `preferences.json` y el índice | Nombres de archivos, horas, puntuaciones, nombres de modelos y la dirección del servidor |
| Archivo de la sesión en `marketplace` | Tu nombre de GitHub. Quien tenga el archivo puede usar tu cuenta del marketplace hasta que cierres la sesión, durante 90 días como máximo. |
| Hoja de respuestas | Las preguntas y las respuestas que has escrito |
| Archivo que termina en `.private.json` | Las respuestas esperadas de una hoja de respuestas |
| Informe completo | Casi todo el contenido de la instantánea |

Un informe con **Solo datos agregados** excluye las preguntas, las respuestas, los nombres y los ajustes. Aun así, unos totales pequeños pueden revelar algo, así que léelo antes de compartirlo. Consulta [Exportar un informe](#export-a-report).

Una [clave de API](#api-key) nunca se escribe en un archivo de Modelshot. Se queda en memoria hasta que cierras la aplicación. Si marcas la casilla para [guardar la clave](#remember-a-key), la conserva el almacén de contraseñas de tu sistema. Eso protege la clave si alguien copia tu disco, pero no de otro programa que se ejecute con tu cuenta. Consulta [Guardar una clave](#remember-a-key).

Modelshot también busca en tus textos y archivos las claves que tiene disponibles:

- Si una respuesta repite tu clave, la respuesta se descarta.
- Una ejecución cuyas preguntas o cuyo prompt del sistema contienen la clave no empieza.
- Se rechazan un benchmark, un modelo guardado, un perfil de ajustes o unos valores predeterminados que contengan la clave.
- Un informe que contiene una clave no se guarda, tanto si la has escrito tú como si la ha guardado Modelshot o está en una [variable de entorno](#api-key).
- Una instantánea que contiene la clave de una variable de entorno no se abre. En las instantáneas no se busca una clave que hayas escrito ni una que haya guardado Modelshot.

Solo se detecta una clave completa de al menos 8 caracteres, no una parte de ella ni una forma modificada. Una clave guardada no se detecta mientras el almacén de contraseñas está bloqueado. Por eso, nunca escribas una clave en una pregunta, un identificador de modelo, un prompt del sistema ni un comando. Si otras personas pueden haber visto una clave, revócala en el sitio web del proveedor.

Antes de quitar Modelshot de un ordenador, desmarca **Guardar esta clave de forma segura en …** en cada proveedor. De lo contrario, el almacén de contraseñas conserva las [claves guardadas](#remember-a-key).

La suma de verificación de una instantánea muestra que el archivo no se ha alterado por accidente. No demuestra quién lo ha escrito.

Si encuentras un problema de seguridad, no lo describas en la lista pública de problemas. Comunícalo en la [página de seguridad](https://github.com/occarjlg6/modelshot/security).

### Preferencias dañadas

No se puede leer el archivo de preferencias, y Modelshot usa los valores predeterminados sin conexión. Las instantáneas no se ven afectadas, y el archivo dañado se conserva.

Encima de todas las páginas aparece este mensaje: **No se ha podido leer preferences.json. Modelshot se ha iniciado con los valores predeterminados sin conexión.** La causa habitual es un cambio hecho a mano, un valor fuera de sus límites, un disco dañado o un archivo de una versión más reciente.

Puedes trabajar con normalidad. El formulario de una nueva instantánea empieza con una simulación, así que no se envía nada por error. Hasta que resuelvas el problema, el formulario no muestra **Guardar como predeterminado**, y los comandos que usan los valores predeterminados, como `modelshot snapshot`, se detienen con **cannot read preferences.json safely.**

Para resolverlo:

1. Detén una ejecución o una programación, si hay alguna activa. El botón no está disponible hasta entonces.
2. Elige **Conservar archivo antiguo y restablecer valores** en el mensaje.
3. Lee la nota que aparece. Después de **Se han restablecido los valores predeterminados sin conexión. Los ajustes anteriores están guardados en** se indica la ubicación del archivo antiguo.
4. Vuelve a rellenar el formulario de una [nueva instantánea](#new-snapshot) y elige **Guardar como predeterminado**. El botón está en **Ajustes avanzados**.

El archivo antiguo se mueve a una carpeta cuyo nombre empieza por `preferences-before-reset`, dentro de la [carpeta de datos](#data-folder). Puedes abrirlo con un editor de texto para consultar tus valores anteriores. El formulario también vuelve a su estado inicial, así que termina la instantánea que estés preparando antes de elegir el botón.

Los valores predeterminados sin conexión son:

| Ajuste | Valor |
| --- | --- |
| Proveedor y modelo | Simulación, todas correctas |
| Tamaño del benchmark | Rápido |
| Intentos por pregunta | 1 |
| Límite de tokens de salida | 512 |
| Tareas adicionales y dirección del servidor | Ninguna |

Otros dos archivos pueden dañarse de la misma manera:

- Con `saved.json` dañado, el formulario muestra **No se pueden leer los modelos y perfiles guardados.** Elige **Detalles** y después **Conservar archivo antiguo y empezar de cero**. El archivo antiguo se mueve a una carpeta cuyo nombre empieza por `saved-before-reset`, y tus listas de modelos y perfiles guardados vuelven a estar vacías. Puedes escribir un identificador de modelo sin ellas.
- Con `interface.json` dañado, las opciones de **Ajustes** vuelven a sus valores predeterminados sin ningún mensaje. Vuelve a elegirlas. El archivo antiguo se conserva con un nombre que empieza por `interface-damaged`.

En la terminal, `modelshot config --reset` hace lo mismo con las preferencias, y `modelshot saved reset` con los modelos y perfiles guardados. Si la aplicación está abierta, reiníciala después.

## Línea de comandos

### Conceptos básicos de la línea de comandos

La herramienta de línea de comandos ofrece las funciones de la aplicación en una terminal. Usa los mismos archivos y funciona en sistemas sin escritorio gráfico.

El comando forma parte del paquete de la aplicación. En esa carpeta, escribe `./modelshot` en Linux y macOS o `.\modelshot.exe` en PowerShell en lugar de `modelshot`. Desde el código fuente, ejecuta `cargo fetch --locked` y después `cargo install --path crates/modelshot-cli --frozen`.

Para empezar, escribe estos comandos. No necesitan ninguna clave ni envían nada:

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
| `inspect`, `compare`, `find`, `verify` | [Comandos para ver resultados](#reading-commands) |
| `regrade`, `review`, `judge` | [Comandos para calificar y evaluar](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Comandos de exportación e historial](#export-and-history-commands) |
| `benchmark` | [Comandos de benchmarks](#benchmark-commands) |
| `marketplace` | [Comandos del marketplace](#marketplace-commands) |
| `key`, `models`, `saved` | [Comandos de claves y modelos](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Comandos para diseñar estudios](#study-design-commands) |

`modelshot help` y `modelshot --help` enumeran todos los comandos por grupos, además de las variables y los códigos de salida que aparecen más abajo. `modelshot snapshot --help` explica las opciones de un comando, y `modelshot --version` muestra la versión y la licencia.

Las palabras en mayúsculas representan valores. Escribe los decimales como `0.7` o `0,7`, y los números enteros como `1000` o `1,000`. Un `\` al final de una línea significa que el comando continúa en la línea siguiente. En PowerShell, omítelo y escribe todo el comando en una sola línea.

**La aplicación y la terminal**

Todo lo que puedes hacer en la ventana también puedes hacerlo aquí. La mayoría de las secciones de este manual tienen una línea que empieza por «En la terminal» e indica el comando. Las instantáneas, los benchmarks, los valores predeterminados, los modelos guardados, los perfiles de ajustes, las claves guardadas y la referencia fijada son compartidos, así que un cambio en un lado aparece en el otro. Una ventana abierta no recoge los valores predeterminados ni las claves guardadas hasta que la vuelves a abrir.

**Permisos y claves**

- Una ejecución empieza en cuanto pulsas Intro. Ningún comando pide confirmación, así que todos funcionan en un script.
- Un proveedor en la nube solo se usa con `--allow-remote`. Un servidor de este ordenador no necesita esa opción.
- No escribas una clave en un comando, porque las terminales guardan una lista de lo que has escrito. Si lo haces, el comando se rechaza o no encuentra nada, y no repite la clave. En ese caso, crea una nueva en el proveedor. Lo único que no se verifica es un nombre para `--out`. Una clave procede de una variable de entorno o de las que has [guardado](#key-and-model-commands).

**Archivos**

- Un resultado nunca sustituye a un archivo. Si un nombre está ocupado, aparece **already exists. Choose a new filename to preserve the original** (ya existe, elige otro nombre).
- La carpeta de destino tiene que existir. Solo `demo` crea su carpeta.
- Se rechaza un nombre con la extensión de otro tipo de archivo, como `answers.csv` para una instantánea o `quiz.modelshot` para una hoja. La extensión `.json` sirve para todos, excepto para una copia de `benchmark export` y el PDF de `manual`. Un nombre sin extensión se queda como está, o recibe la habitual cuando este capítulo lo indica.
- `export` y `benchmark export` también admiten una carpeta y eligen el nombre. Cualquier otro comando que guarda una instantánea, una hoja o un benchmark indica que **is a folder** (es una carpeta) y muestra un nombre completo.
- Sin `--out`, una nueva instantánea se guarda en tu carpeta `snapshots`. Si no se puede escribir el archivo cuando termina la ejecución, por ejemplo porque otro ha ocupado su nombre, las respuestas se quedan junto a él en un archivo que termina en `.pending`, y el mensaje indica el comando que las guarda. Si ese archivo tampoco existe ya, la instantánea se guarda en tu carpeta `snapshots`, y el mensaje indica la ubicación.

**Salida y códigos de salida**

Los resultados van a la salida estándar, el texto que un script puede guardar en un archivo con `>`. El motivo de un fallo y el progreso de una ejecución real van a la salida de error, que se queda en la pantalla.

| Código de salida | Significado |
| --- | --- |
| 0 | El comando ha terminado correctamente. Esto incluye una ejecución en la que faltan algunas respuestas, siempre que haya llegado completa al menos una. |
| 1 | El comando ha fallado, o no se ha superado una verificación solicitada. El motivo empieza por `modelshot:`. |
| 2 | No se ha entendido el comando, por ejemplo por una opción incorrecta. El motivo empieza por `error:`, o por `modelshot:` si puede que hayas escrito una clave. |
| 130 | Has detenido una ejecución con Ctrl y C, o se ha cerrado el programa que leía su salida. |

Un código 1 no siempre significa que no se haya guardado nada. Si no ha llegado completa ninguna respuesta de un modelo real, o si un modelo juez no ha dado ninguna calificación utilizable, primero se guarda el resultado y se indica su archivo.

**Detener una ejecución**

Ctrl y C termina una ejecución después de la solicitud en curso y guarda las respuestas que han llegado. Púlsalo una segunda vez para salir inmediatamente. La última línea indica entonces qué queda:

- **The answers so far are kept.** Se conservan las respuestas recibidas hasta ese momento. El comando que aparece a continuación, `modelshot recover` con un archivo, las guarda.
- **No answer had arrived.** No había llegado ninguna respuesta. Puedes eliminar el archivo que se indica. Aun así, la última solicitud puede haber costado dinero.
- **Nothing was saved.** No se ha guardado nada. Se había enviado una solicitud a un modelo juez, que puede haber costado dinero.
- **The snapshot is saved in** y un archivo. La ejecución ya había terminado, y la instantánea está guardada en él.

Si pasas la salida a otro programa, como `head`, y ese programa se cierra, la ejecución termina como después del primer Ctrl y C. En Windows, una ejecución solo lo detecta antes de su primera solicitud.

En Windows, cerrar la ventana de la terminal termina la ejecución en el acto. Después, `modelshot recover` guarda las respuestas que habían llegado.

Para que un `watch` largo continúe después de cerrar la terminal, inícialo con `nohup` en Linux y macOS. En Linux, el comando `kill` con el número del proceso lo detiene y guarda las respuestas. En macOS, el proceso termina inmediatamente, y `modelshot recover` guarda las respuestas.

**Variables para las carpetas**

| Variable | Qué cambia |
| --- | --- |
| `MODELSHOT_HOME` | La [carpeta de datos](#data-folder). Necesita una ruta completa. Sin ella se usa la carpeta habitual de tu sistema. |
| `MODELSHOT_MARKETPLACE` | La ubicación del [marketplace](#marketplace-page), una dirección `https` o una carpeta. Sin ella, Modelshot usa el suyo, en `https://api.modelshot.dev/v1/`. |

La aplicación también lee las dos variables. Asígnales un valor antes de iniciarla. Por ejemplo, este comando crea en Linux y macOS una segunda carpeta de datos, separada de la tuya:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Identificar una instantánea

Los comandos que leen una instantánea admiten un archivo, los primeros caracteres de su ID, la instantánea más reciente o la referencia fijada.

| Lo que escribes | Qué instantánea es |
| --- | --- |
| `before.modelshot` | Ese archivo, esté donde esté |
| `63152ef1` | La de tu carpeta `snapshots` cuyo ID empieza así. Bastan cuatro caracteres si ningún otro ID empieza por ellos. |
| `latest` | La más reciente de tu carpeta `snapshots` |
| `baseline` | La que has [fijado](#baseline) |

`modelshot history` muestra el ID de cada instantánea. Escribe `./` delante de un archivo cuyo nombre empieza por un guion. Un archivo con uno de estos nombres en la carpeta actual de la terminal tiene prioridad sobre una instantánea guardada. En este capítulo y en la ayuda, `SNAPSHOT` representa cualquiera de estos nombres.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` fija una instantánea de tu carpeta `snapshots`, como el marcador situado junto a cada instantánea en la aplicación. Si el archivo está en otra ubicación, cópialo primero allí. Sin un nombre muestra la que está fijada, y `--clear` deja de fijarla.

### Comandos de configuración

Crea la carpeta de datos, cambia los valores predeterminados de las nuevas instantáneas y lee este manual. Estos comandos funcionan sin conexión.

`init` crea la [carpeta de datos](#data-folder) y muestra dónde está. Cualquier otro comando también la crea cuando la necesita. `paths` solo muestra las ubicaciones de tus archivos. Para un script, `modelshot paths --only snapshots` muestra una sola ruta y nada más. Los otros nombres son `data`, `preferences`, `index`, `benchmarks`, `saved` y `exports`.

`config` muestra tus valores predeterminados. Con una opción los cambia, también para la aplicación:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Opción de `config` | Al principio | Qué hace |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Proveedor](#provider). Si lo cambias, indica también `--model`. |
| `--model NAME` | `perfect` | [Identificador del modelo](#model-identifier) |
| `--saved-model NAME` | Ninguno | Un modelo que has [guardado](#saved-models), en lugar de las dos opciones anteriores. Su nombre corto solo funciona aquí, no con `--model`. |
| `--endpoint URL` | `usual` | [Dirección del servidor](#server-address) de Ollama o de otro servidor de este ordenador. `usual` vuelve a la habitual. |
| `--preset NAME` | `quick` | [Tamaño del benchmark](#benchmark-size): `quick`, `standard` o `thorough` |
| `--repeats N` | 1 | [Intentos por pregunta](#attempts-per-task), de 1 a 10 |
| `--max-output-tokens N` | 512 | [Límite de tokens de salida](#output-token-cap), de 1 a 32768 |
| `--code`, `--writing`, `--repository` | `false` | Si las nuevas instantáneas incluyen estas [tareas adicionales](#extra-tasks). Escribe `true` o `false` después de la opción. |
| `--reset` | Desactivado | Aparta el archivo antiguo y restablece los valores predeterminados sin conexión. Úsalo solo, sin otras opciones. |

`mock` es el nombre de la [simulación](#simulated-responses).

| Opción de `demo` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--out FOLDER` | Carpeta nueva dentro de `modelshot-runs` | La carpeta para la pareja, que todavía no debe existir. La pareja no se añade a tus instantáneas guardadas. La ubicación habitual está dentro de la carpeta actual de la terminal. |
| `--seed N` | 42 | Qué preguntas se usan |
| `--legacy` | Desactivado | Crea el ejemplo de tres preguntas de la primera versión |

`manual` sin nada más enumera las secciones de este manual. `modelshot manual seed` muestra una sección, y con otras palabras hace una búsqueda.

| Opción de `manual` | Qué hace |
| --- | --- |
| `--search` | Enumera las secciones que contienen estas palabras, aunque sean el nombre de una |
| `--all` | Muestra el manual completo |
| `--out FILE` | Guarda el manual completo como archivo PDF. El nombre tiene que terminar en `.pdf`. |

### Comandos para crear y repetir instantáneas

Ejecuta un benchmark, repite una vez una instantánea guardada o repítela a intervalos.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

Son simulaciones. Antes de una ejecución real, añade `--dry-run`. Muestra a qué proveedor se enviarían las preguntas, los ajustes, el número máximo de solicitudes y si hay una clave. No envía nada. Con el nombre de tu modelo:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Con un proveedor en la nube, `--allow-remote` en lugar de `--dry-run` envía las preguntas y puede costar dinero.

**Preguntas de una instantánea**

Tus valores predeterminados son los que muestra `modelshot config`. Una pregunta repetida aparece igual en cada comprobación, y una nueva se sustituye por otra del mismo tipo.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--preset NAME` | El tuyo | [Tamaño](#benchmark-size): `quick`, `standard` o `thorough` |
| `--seed N` | Según el reloj | [Semilla](#seed), un número entero que determina las preguntas |
| `--repeats N` | El tuyo | [Intentos](#attempts-per-task) por pregunta, de 1 a 10 |
| `--difficulty N` | Mixta | [Nivel](#difficulty) 1, 2 o 3 para todas las preguntas |
| `--code` | El tuyo | Añade dos [programas en Rust](#extra-tasks) que hay que escribir, uno entre las repetidas y otro entre las nuevas. `--no-code` los omite cuando los añaden tus valores predeterminados. |
| `--writing` | El tuyo | Añade dos [respuestas abiertas](#extra-tasks), que tiene que evaluar una persona o un modelo juez. Lo contrario es `--no-writing`. |
| `--repository` | El tuyo | Añade dos [tareas de repositorio](#extra-tasks). Lo contrario es `--no-repository`. |
| `--pack NAME` | Ninguno | Usa un [benchmark](#benchmark-commands) de tu biblioteca, un archivo o `example` en lugar de las preguntas integradas. De las opciones anteriores, solo `--seed` y `--repeats` se pueden usar con ella. `--benchmark` es la misma opción. |

**Modelo, para los tres comandos**

`recheck` y `watch` usan los valores de la instantánea que indicas en lugar de tus valores predeterminados. Si cambias de proveedor, indica también `--model`. Los ajustes y los límites se aplican al nuevo proveedor. No se mantienen el prompt del sistema, el importe de `--stop-at` ni los ajustes que el nuevo proveedor no admite, y el programa los enumera.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--provider NAME` | El tuyo | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` o `gemini` |
| `--model NAME` | El tuyo | [Identificador del modelo](#model-identifier). Una simulación es `mock:perfect`, `mock:regressed` o `mock:flaky`. |
| `--saved-model NAME` | Ninguno | Un modelo que has [guardado](#saved-models), en lugar de las dos opciones anteriores. Su nombre corto solo funciona aquí, no con `--model`. |
| `--endpoint URL` | El tuyo | [Dirección del servidor](#server-address) para `ollama` y `compatible`. Una comprobación te pide que repitas una dirección que no sea ni la habitual ni la predeterminada. |
| `--saved-profile NAME` | Ninguno | Usa los ajustes de un [perfil](#settings-profiles). Una opción que escribes tiene prioridad sobre él. |
| `--default-settings` | Desactivado | Usa los ajustes habituales en lugar de los de la instantánea o los de tus valores predeterminados. Se mantienen el prompt del sistema y el importe de `--stop-at`. |
| `--system TEXT` | Ninguno | [Prompt del sistema](#system-prompt). Con un texto vacío no se envía ninguno. |
| `--system-file FILE` | Ninguno | Lo mismo desde un archivo de texto, de hasta 16 KiB |
| `--temperature N` | No se envía | [Temperatura](#temperature), de 0 a 2, o de 0 a 1 para `anthropic` |
| `--top-p N` | No se envía | [Top p](#top-p), de 0 a 1 |
| `--reasoning-effort WORD` | No se envía | [Esfuerzo de razonamiento](#reasoning-effort): `minimal`, `low`, `medium`, `high` o `xhigh`. Solo para `openai`, `openrouter` y `compatible`. |
| `--max-output-tokens N` | El tuyo | [Límite de tokens de salida](#output-token-cap), de 1 a 32768 |
| `--timeout-seconds N` | 90 | [Tiempo de espera](#timeout) de cada solicitud, de 1 a 900 segundos |
| `--retries N` | 0 | [Reintentos](#retries) después de una solicitud fallida, de 0 a 3 |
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
| `--unset NAME` | Ninguno | Prescinde de un ajuste de la instantánea: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` o `stop-at`. Repítela para varios. También tiene prioridad sobre un perfil, y no se puede combinar con la opción que define el mismo ajuste. |
| `--fresh-seed N` | Según el reloj | Semilla de las preguntas nuevas, para `recheck`. Si repite preguntas anteriores, se usa y se muestra otra. |
| `--every TIME` | Obligatorio | [Intervalo](#interval) de `watch`, un número entero con `s`, `m`, `h`, `d` o `w`, como `30m`. De `1s` a `365d`. |
| `--runs N` | Sin límite | [Número de ejecuciones](#number-of-runs) de `watch`. Obligatorio para un proveedor en la nube. |
| `--start-now` | Desactivado | Inicia inmediatamente la primera ejecución de `watch`, en lugar de esperar al primer intervalo |

**Ejecutar y guardar**

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--dry-run` | Desactivado | Muestra el plan y se detiene |
| `--show-questions` | Desactivado | Con `--dry-run`, muestra el prompt del sistema y todas las preguntas como las recibiría el modelo. En `watch` son las preguntas repetidas, porque las nuevas se eligen al empezar cada ejecución. |
| `--execute-code` | Desactivado | [Ejecuta los programas en Rust recibidos](#code-execution) en un contenedor aislado |
| `--out FILE` | Carpeta `snapshots` | Dónde se guarda. No se aplica a `watch`, que siempre usa esa carpeta. |

`recheck` también muestra una comparación después de guardar, a menos que solo una de las dos sea una simulación. `watch` muestra una línea de comparación después de cada ejecución.

`watch` funciona mientras su terminal está abierta. Omite una ejecución que empezaría mientras la anterior sigue en curso. Termina después de la última ejecución, cuando se alcanza el importe de `--stop-at`, o cuando una ejecución falla o se detiene antes de tiempo.

### Comandos para importar respuestas

Crea una hoja de respuestas para un modelo al que Modelshot no puede acceder, e importa la hoja rellenada para calificarla.

1. Crea la hoja. Un segundo archivo, `sheet.json.private.json`, contiene las respuestas esperadas. Mantén los dos juntos y no muestres el segundo al modelo.
2. Haz cada `prompt` en una conversación nueva y pon la respuesta en su `answer`, entre comillas. Dentro, escribe un salto de línea como `\n`, unas comillas como `\"` y una barra invertida como `\\`. Deja `null` donde no tengas respuesta.
3. Importa la hoja.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` admite las opciones de preguntas de [snapshot](#capture-and-repeat-commands), como `--preset`, `--writing` y `--pack`, y estas otras:

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--out FILE` | Obligatorio | Nombre de la hoja nueva |
| `--baseline SNAPSHOT` | Ninguno | Repite las preguntas de una instantánea y añade otras nuevas |

Con `--baseline`, la opción `--seed` solo determina las preguntas nuevas. Las demás opciones de preguntas se rechazan.

| Opción de `import` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--model NAME` | Obligatorio | El nombre que se guarda para el modelo. `--saved-model NAME` lo toma de uno guardado. |
| `--subject NAME` | `unknown` | De dónde proceden las respuestas: `consumer` para una aplicación de chat, `local` para un modelo de tu ordenador, `agent` para un programa que trabaja en varios pasos, `api` para una conexión directa, o `unknown`. Es una nota y no cambia las calificaciones. |
| `--execute-code` | Desactivado | [Ejecuta los programas en Rust recibidos](#code-execution) |
| `--out FILE` | Carpeta `snapshots` | Dónde se guarda la instantánea |

Una entrada de la hoja tiene este aspecto, aquí abreviada. Modifica solo la última línea:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Una respuesta puede tener como máximo 32 KiB. Una respuesta que se queda en `null` recibe el estado **Sin respuesta**, no se califica como incorrecta. No cambies el orden de las entradas. Una hoja creada con `--baseline` se importa como una comprobación, así que puedes compararla con esa instantánea, a menos que sea una simulación. La aplicación hace lo mismo en [Importación de respuestas](#manual-import).

Ninguno de los dos comandos envía nada. Lo que escribes en la página de un modelo se envía a su proveedor.

### Comandos para ver resultados

Muestra una instantánea, verifica su integridad y compara dos instantáneas. Estos comandos no envían solicitudes ni modifican archivos.

- `inspect` muestra los ajustes, las puntuaciones y todas las preguntas con su respuesta y su calificación.
- `compare` indica qué ha cambiado entre dos instantáneas y con cuánta certeza. La más antigua va primero. Muestra las respuestas que han cambiado, y `--details` muestra el resto.
- `find` busca palabras en las preguntas y las respuestas.
- `verify` comprueba la suma de verificación, las preguntas y las puntuaciones automáticas.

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
| `--only KIND` | Muestra un tipo de respuesta: `below` (por debajo del máximo), `ungraded` (sin calificar), `waiting` (pendiente de una persona), `all` (todas) o, en una comparación, `changed` (con cambios) |
| `--failures` | Omite las respuestas con la puntuación máxima. En una comparación muestra las respuestas repetidas por debajo del máximo y las que han perdido la calificación. |
| `--search WORDS` | Muestra las preguntas con estas palabras en su ID, categoría, habilidad o título. La categoría y la habilidad también se pueden combinar, como `programming/rust-iterators`. |
| `--text` | Muestra la pregunta, la respuesta esperada y la respuesta tal como se escribieron, con sus saltos de línea |
| `--field PART` | Con `--task`, muestra un solo texto y nada más, para un archivo u otro programa: `question`, `expected`, `answer` o, en una comparación, `before` |
| `--skills` | Muestra la puntuación de cada habilidad en lugar de las respuestas |
| `--method NAME` | Cuenta solo las calificaciones `deterministic`, `ai` o `human` |

`deterministic` corresponde a las reglas automáticas, `ai` a un modelo juez y `human` a una persona. Consulta [Calificación](#grading). Una respuesta sin una calificación de ese tipo cuenta entonces como sin calificar.

Si las preguntas de tu propio benchmark cambian, cada una tiene una variante repetida y otra nueva. Su número corresponde entonces a las dos, así que el programa te pide que indiques una, como `replay-001` o `fresh-001`.

| Opción de `compare` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--details` | Desactivado | Lo muestra todo: las puntuaciones y las [pruebas](#changes-by-task-group) de cada categoría, cómo ha ido cada ejecución, los ajustes distintos y las respuestas que no han cambiado |
| `--diff` | Desactivado | Muestra línea por línea en qué se diferencian las dos respuestas a una pregunta |
| `--fresh` | Desactivado | Muestra también las respuestas a las preguntas nuevas de la instantánea más reciente. No tienen una respuesta anterior. |
| `--threshold N` | 0.05 | El cambio más pequeño que te importaría, de 0 a 1. El valor 0.05 son 5 puntos porcentuales. |
| `--fail-on-regression` | Desactivado | Termina con el código de salida 1 si alguna pregunta repetida ha bajado de puntuación, si no se puede comparar ninguna o si las dos instantáneas contienen las mismas respuestas |

`--fail-on-regression` es para scripts. Basta con que una sola respuesta pierda puntos, algo que puede deberse solo al azar. No demuestra que el modelo haya cambiado. Consulta [Cómo interpretar los cambios de puntuación](#interpreting-score-changes). Sin esta opción, un mal resultado también termina con 0.

`find` muestra las respuestas que contienen todas las palabras, en mayúsculas o minúsculas y con acentos o sin ellos. También busca en la pregunta y en su nombre, y basta con parte de una palabra más larga. Con `--baseline SNAPSHOT` también busca en las respuestas de una instantánea anterior, y `--limit N` cambia cuántas muestra, 50 si no se indica.

`verify` admite una o varias instantáneas. Muestra una línea con **Verified** por cada una, o indica cuál es el problema. No puede determinar quién ha escrito el archivo.

`inspect` y `compare` también leen los ejemplos de la primera versión, los archivos de `modelshot demo --legacy`. Con ellos, no uses ninguna opción, excepto `--failures` y `--fail-on-regression` de `compare`.

Si aparece **incompatible runs**, consulta [Las instantáneas no se pueden comparar](#two-snapshots-cannot-be-compared).

### Comandos para calificar y evaluar

Califica respuestas o repite una calificación. El resultado se guarda como una nueva instantánea, y la original no se modifica.

- `regrade` vuelve a aplicar las reglas automáticas a las respuestas guardadas. Guarda un archivo nuevo si ha cambiado una calificación, o siempre con `--out`. Consulta [Volver a calificar sin conexión](#regrade-offline).
- `review` añade la calificación de una persona. Consulta [Evaluar una respuesta](#review-an-answer).
- `judge` envía una respuesta abierta a un segundo modelo para que la evalúe. Consulta [Modelo juez](#ai-judge).

`review` funciona en tres pasos. Enumera las respuestas pendientes de una persona, muestra una con sus criterios y guarda tus veredictos:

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

Un veredicto es `pass` (cumple) o `fail` (no cumple), dos puntos y el motivo, que puede tener hasta 2048 bytes, unas 2000 letras. Una respuesta abierta necesita uno por cada criterio, en el mismo orden. Cualquier otra respuesta necesita un solo veredicto en total, que tiene prioridad sobre la calificación automática. La respuesta debe estar completa.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--task ID` | Obligatorio para `judge` | La pregunta que se lee o se califica, para `review` y `judge`. Admite los mismos nombres que `inspect`. |
| `--attempt N` | 1 | Qué intento, para `review` y `judge` |
| `--reviewer NAME` | Obligatorio para calificar | Quién hace la evaluación, para `review`. El nombre se guarda en la instantánea. |
| `--mark MARK` | Ninguno | Un veredicto, para `review`. Repite la opción por cada criterio. |
| `--verdict FILE` | Ninguno | Los veredictos en un archivo, como alternativa, de hasta 64 KiB, o `-` para la entrada estándar |
| `--offline` | Siempre activado | Para `regrade`. No tiene ningún efecto, porque `regrade` nunca envía nada. |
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

`judge` solo acepta una respuesta abierta completa. También admite las [opciones del modelo](#capture-and-repeat-commands), desde `--provider` hasta `--key-from`. Indica el modelo juez con `--provider` y `--model`, o con `--saved-model`. Una simulación no puede ser modelo juez. Un proveedor en la nube necesita `--allow-remote` y su clave. Con `--dry-run` muestra qué se enviaría y qué falta todavía, y no envía nada.

> Un modelo juez recibe la pregunta, las reglas de calificación, la respuesta esperada y la respuesta. Cada solicitud a un proveedor en la nube puede costar dinero.

Si la respuesta del modelo juez no es una calificación utilizable, la nueva instantánea conserva esa respuesta y la calificación anterior, y el comando termina con el código de salida 1.

### Comandos de exportación e historial

Exporta informes, crea una imagen para una publicación, enumera las instantáneas guardadas y recupera las respuestas de una ejecución interrumpida.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Opción de `export` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Ninguno | Añade una comparación con esta instantánea anterior |
| `--format NAME` | Según el nombre del archivo, o `html` | `html` para leer en un navegador, `json` para otros programas |
| `--redact` | Desactivado | Omite preguntas, respuestas, nombres y ajustes |
| `--with-history` | Desactivado | Añade las puntuaciones de instantáneas anteriores comparables de tu lista. No se puede combinar con `--redact` ni `--method`. |
| `--method NAME` | La calificación válida más reciente | Usa solo las calificaciones `deterministic`, `ai` o `human`. Con `ai` y `human`, el informe omite las respuestas que no tienen una calificación de ese tipo. Una comparación sí incluye las respuestas que solo la tienen en una de las dos ejecuciones. |
| `--out FILE` | Consulta más abajo | El informe nuevo, o una carpeta para él. A un nombre sin `.html` ni `.json` se le añade la extensión. |

Sin `--out`, el informe de una instantánea que has indicado por su archivo se guarda junto a ese archivo. Cualquier otro se guarda en la carpeta `exports` de tu carpeta de datos.

> Un informe completo contiene todas las preguntas y respuestas. Lee [Información privada](#private-information) antes de compartir uno.

`--with-history` necesita al menos dos ejecuciones completas del mismo modelo y las mismas preguntas en tu carpeta `snapshots`, incluida esta. De lo contrario, el informe se guarda sin el gráfico del historial, y un mensaje lo indica.

`share` crea [una imagen de un resultado](#share-an-image) para una publicación. No contiene ninguna pregunta ni respuesta.

| Opción de `share` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--baseline SNAPSHOT` | Ninguno | Muestra el cambio respecto a esta instantánea anterior |
| `--copy` | Desactivado | Copia la imagen, lista para pegar |
| `--text` | Desactivado | Muestra el mismo resultado en palabras |
| `--dark` | Desactivado | Dibuja la imagen sobre una página oscura |
| `--benchmark-name WHEN` | `show` para el ejemplo y para los benchmarks del marketplace, `hide` en los demás casos | `show` incluye en la imagen el nombre de un benchmark de un archivo, `hide` lo omite |
| `--out FILE` | Consulta más abajo | El archivo PNG nuevo, o una carpeta para él |

Sin `--out`, `--copy` ni `--text`, la imagen se guarda en la misma ubicación que un informe. En Linux, una imagen copiada sigue disponible hasta que copias otra cosa, también después de que termine el comando. Sin escritorio no hay portapapeles, y un mensaje lo indica. En ese caso, guarda la imagen en un archivo.

| Opción de `history` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--search WORDS` | Todas | Enumera las instantáneas cuyo modelo, proveedor, benchmark, tipo y fecha contienen todas estas palabras |
| `--model NAME` | Todos los modelos | Enumera las de un solo modelo. Escribe el nombre exacto. |
| `--since TIME` | Todas | Enumera las que se han guardado desde entonces: una antigüedad como `7d`, o una fecha como `2026-12-01` |
| `--last N` | Todas | Enumera solo las más recientes, tantas como indiques |
| `--json` | Desactivado | Muestra la lista para otros programas, con el ID y la ruta completos de cada instantánea |
| `--threshold N` | 0.05 | Cuánto tiene que variar la puntuación de las repetidas para considerarse un cambio, de 0 a 1 |
| `--rebuild` | Desactivado | Primero [reconstruye el índice](#rebuild-index) |

La lista muestra las instantáneas de tu carpeta `snapshots`, empezando por la más antigua. Cada una tiene una línea con el principio de su ID, la hora, las puntuaciones y el modelo. `inspect` y `--json` muestran la ruta de un archivo. No aparecen las instantáneas que has guardado en otra ubicación con `--out`. Los archivos que no se pueden leer, las copias y las ejecuciones interrumpidas tienen sus propias líneas.

`trend` sigue las ejecuciones con el mismo modelo, los mismos ajustes y las mismas preguntas, y muestra cómo ha variado la puntuación de una a otra. Sin un nombre usa la ejecución completa más reciente. Tiene las opciones `--threshold` y `--json`. No explica por qué ha variado una puntuación. A partir de tres ejecuciones, debajo de la lista aparecen tres números en puntos porcentuales:

- **change per run** es cuánto varía la puntuación de media de una ejecución a la siguiente, si todas las ejecuciones se consideran una línea recta.
- **largest step** es la mayor variación entre dos ejecuciones consecutivas.
- **largest fall from an earlier high** es la mayor distancia de una puntuación por debajo de la mejor anterior.

Las últimas palabras comparan estos números con `--threshold`, en este orden. **abrupt change** (cambio brusco) significa que la mayor variación lo alcanza. **gradual change** (cambio gradual) significa que no lo alcanza ninguna variación por sí sola, pero sí el cambio por ejecución, sumado desde la primera ejecución hasta la última. **fall from an earlier high** (bajada desde un máximo anterior) significa que solo lo alcanza la mayor bajada. En los demás casos aparece **below threshold** (por debajo del umbral).

`recover` guarda las respuestas de una ejecución interrumpida. Si el programa o el ordenador se detiene durante una ejecución con un modelo real, un archivo que termina en `.pending` se queda en la carpeta `snapshots`, o junto al archivo que habías indicado con `--out`. `modelshot recover` enumera los que hay en tu carpeta. Con el nombre de un archivo, o con el nombre que indicaste en `--out`, crea una instantánea a partir de él:

```sh
modelshot recover capture-1700000000000-4242.pending
```

No se vuelve a enviar nada. La nueva instantánea es parcial. La primera pregunta sin respuesta aparece como **Interrumpida**, y las demás como **Cancelada**. Un archivo `.pending` de tu carpeta `snapshots` se mueve a la carpeta `recovered`. Con `--keep` o `--out` se queda donde está, y `modelshot recover` lo sigue mostrando en la lista. Uno situado junto a un archivo de `--out` se queda allí. Elimínalo después de guardar sus respuestas, porque hasta entonces ninguna ejecución puede usar ese nombre. `--out FILE` indica dónde se guarda la instantánea. La solicitud que estaba en curso al final todavía puede cobrarse. Un archivo dañado aparece en la lista con el motivo y sin ningún comando. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

### Comandos de benchmarks

Crea benchmarks en un editor de texto, prueba respuestas y gestiona los benchmarks de tu biblioteca. Estos comandos no envían ninguna solicitud.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` crea una hoja, un archivo `.json` con tus preguntas. Ábrela en cualquier editor de texto, modifícala y guárdala. `check` indica todo lo que falta. `try` indica si una respuesta contaría como correcta, y por qué. `save` convierte la hoja en un benchmark terminado de tu biblioteca.

| Comando | Qué hace |
| --- | --- |
| `list` | Muestra los tamaños integrados, el ejemplo público y [tu biblioteca](#your-library) |
| `show NAME` | Describe un benchmark. `--questions` muestra todas sus preguntas. |
| `new` | Empieza un benchmark, vacío, a partir del ejemplo o de una hoja de cálculo |
| `edit NAME` | Crea una versión nueva de un benchmark. La anterior se conserva. |
| `check FILE` | Enumera todo lo que falta o es incorrecto en una hoja, un benchmark o una tabla |
| `try FILE` | Prueba una respuesta en una pregunta |
| `save SHEET` | Guarda una hoja en tu biblioteca |
| `add FILE` | [Añade un benchmark terminado](#import-a-benchmark) que te ha enviado alguien |
| `export NAME --out FILE` | [Crea una copia para compartirla](#export-a-benchmark) |

`NAME` es el nombre en tu biblioteca, un nombre con su versión como `Quiz@2`, la palabra `example` o un archivo. Sin una versión, corresponde a la más reciente. Si dos benchmarks distintos tienen el mismo nombre y la misma versión, el nombre no corresponde a ninguno de los dos. En ese caso, indica la ruta del archivo, que muestra `list`.

**Leer un benchmark**

`list` admite `--search WORDS` y `--json`. Las opciones de `show` son:

| Opción de `show` | Qué hace |
| --- | --- |
| `--questions` | Muestra todas las preguntas con sus respuestas |
| `--question N` | Muestra una pregunta, por su ID o su número |
| `--version-of-question N` | Solo esta variante de una pregunta que tiene varias |
| `--field PART` | Muestra un texto de la pregunta y nada más: `question`, `answer` o `explanation` |
| `--hide-answers` | Omite las respuestas, las explicaciones y los criterios |
| `--seed N` | Qué preguntas de un tamaño integrado se muestran |

**Escribir un benchmark**

`new` puede leer las preguntas de una tabla que una hoja de cálculo ha guardado como CSV o TSV. La primera columna es la pregunta, la segunda la respuesta, y una tercera puede contener la explicación:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Opción de `new` y `edit` | Qué hace |
| --- | --- |
| `--out SHEET` | Crea una hoja para modificarla. Sin esta opción, el benchmark se guarda directamente en tu biblioteca, y para eso necesita preguntas. |
| `--from FILE` | Toma las preguntas de una tabla. `-` las lee de la entrada estándar. |
| `--name TEXT` | El nombre del benchmark |
| `--rotating` | Añade [variantes](#question-versions) a cada pregunta |
| `--no-finish` | No añade la línea que pide al modelo que termine con «The answer is: X». En `edit` se usa con `--from` y se aplica a esas preguntas. Para las demás, cambia `ask_to_finish` en la hoja. |
| `--example` | Para `new`. Parte de tres preguntas terminadas. |
| `--rule RULE` | Para `new`. [Cómo se califican las respuestas](#grading-method): `short`, `exact`, `json` o `written` |
| `--dry-run` | Para `new`. Muestra lo que se crearía y no escribe nada. |
| `--only LIST` | Para `edit`. Conserva algunas preguntas, como `1-10,15`. También se admiten los ID. |
| `--fixed` | Para `edit`. Conserva solo la primera variante de cada pregunta. |

En `new` y `save`, `--next-version` usa la siguiente versión libre cuando tu biblioteca ya tiene esta. Si no ha cambiado nada desde la versión más reciente, no se guarda nada. En `add`, `--keep-both` añade un benchmark aunque haya otro con el mismo nombre y la misma versión. A partir de entonces, solo la ruta del archivo indica a cuál de los dos te refieres, y el comando muestra las dos rutas. Si añades una versión más alta, el nombre por sí solo corresponde a esa, y el comando indica cómo llegar a la anterior.

Un benchmark que se llama `quick`, `standard` o `thorough`, como un tamaño integrado, también necesita su versión, como `quick@1`.

`try` necesita `--question N` y la respuesta: `--answer TEXT`, o `--answer-file FILE` si es larga. Una pregunta con varias variantes también admite `--version-of-question N`.

Las primeras líneas de una hoja explican cómo usarla. Contiene los campos `name`, `version`, `author`, `source` y `license` para todo el benchmark, y una lista de preguntas. Cada pregunta necesita `question` y `answer`. Los campos `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` e `id` se pueden omitir.

### Comandos del marketplace

Busca y descarga benchmarks compartidos por la comunidad, o crea tu propia lista compartida. Tres comandos leen una lista, y otros tres solo trabajan con archivos de tu ordenador.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` muestra los benchmarks disponibles, cada uno con su nombre corto, versión, título, resumen, autor, fecha, número de preguntas, idioma y licencia. En un marketplace con cuentas también muestra el nombre de GitHub de quien lo ha publicado, la valoración y las descargas, y dibuja los últimos 30 días como una fila de bloques. Todas las filas tienen la misma escala, indicada debajo de la lista.
- `show NAME` describe un benchmark, con su autor, sus versiones, las habilidades evaluadas y su primera pregunta. Dibuja las descargas de los últimos 30 días como una fila de bloques con su propia escala. Un guion es un día sin descargas, y un punto, un día anterior a la publicación. Indica un autor anterior o una licencia anterior cuando el archivo los contiene.
- `get NAME` descarga un benchmark, lo verifica y lo añade a [tu biblioteca](#your-library), donde también lo encuentra la aplicación. Repetirlo no cambia nada.

`NAME` puede llevar una versión, como `read-sql@1`. Sin ella se usa la más reciente.

> Estos tres comandos leen la lista de `api.modelshot.dev` cada vez, a menos que añadas `--offline` a `list` o `show`. El servidor ve tu dirección de red, como cualquier sitio web. No envían ninguna clave, instantánea ni benchmark, y no cuestan nada.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--search WORDS` | Todos | Para `list`. Muestra solo los benchmarks cuya descripción contiene todas las palabras. |
| `--language NAME` | Todos | Para `list`. Muestra solo un idioma, por su código o su nombre en inglés, como `es` o `Spanish`. |
| `--topic NAME` | Todos | Para `list`. Muestra solo un tema. Repite la opción para varios a la vez. |
| `--topics` | Desactivado | Para `list`. Muestra los idiomas y los temas con el número de benchmarks. |
| `--sort ORDER` | `newest` | Para `list`. El orden: `newest` (los más recientes), `recent-downloads` (los más descargados en los últimos 30 días), `downloads` (los más descargados en total) o `rating` (los mejor valorados, con los que tienen menos de 5 valoraciones al final). Todos menos `newest` necesitan un marketplace con cuentas. |
| `--json` | Desactivado | Para `list`. Muestra la lista para otros programas. |
| `--version V` | La más reciente | Para `show` y `get`. Elige una versión anterior, como `NAME@V`. |
| `--questions` | Desactivado | Para `show`. Descarga el benchmark, muestra los créditos del archivo y todas las preguntas con su respuesta esperada, y no guarda nada. |
| `--offline` | Desactivado | Para `list` y `show`. Lee la copia de la última lista y no contacta con nadie. |
| `--out FILE` | Tu biblioteca | Para `get`. Crea un archivo nuevo en lugar de añadirlo a la biblioteca. |
| `--keep-both` | Desactivado | Para `get`. Lo añade aunque tu biblioteca tenga otro benchmark con este nombre y esta versión. Solo la ruta del archivo indica entonces a cuál te refieres. |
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

`prepare` toma un benchmark, añade la descripción y crea un archivo nuevo. El benchmark no se modifica.

| Opción de `prepare` | Valor predeterminado | Qué es |
| --- | --- | --- |
| `--title TEXT` | Obligatorio | El título en la lista, de 3 a 80 caracteres |
| `--summary TEXT` | Obligatorio | Qué pone a prueba, de 20 a 280 caracteres |
| `--author NAME` | El del benchmark | El nombre visible para todos, de 2 a 200 caracteres |
| `--topics LIST` | Obligatorio | De uno a cinco temas separados por comas, cada uno de 2 a 24 letras, cifras o guiones. Las mayúsculas y los acentos se sustituyen por letras sencillas, y los espacios por guiones. |
| `--language CODE` | `en` | El idioma de las preguntas, un código de dos o tres letras minúsculas. `mul` significa varios idiomas. |
| `--name NAME` | El del benchmark | Otro nombre corto |
| `--version V` | La del benchmark | Otra versión |
| `--own-work` | Desactivado | Omite un autor anterior que indica el benchmark, porque ese autor eres tú |
| `--terms NAME` | La del benchmark, o `CC-BY-4.0` | La [licencia](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` o `Apache-2.0`. Si el benchmark tiene otras, se conservan en el archivo y en la lista, excepto `Private` y `Check original terms`. |
| `--out FILE` | Obligatorio sin `--dry-run` | Nombre del archivo nuevo |
| `--dry-run` | Desactivado | Lo verifica todo y no escribe nada |

`prepare` rechaza un texto que parezca una clave de API. Una línea que empieza por **Check before you share it** señala una dirección de correo o una carpeta de un ordenador personal, con el número de la pregunta. También señala un autor y una licencia que ya tenía el benchmark. Las condiciones anteriores se siguen aplicando, así que compártelo solo si lo permiten. El archivo se guarda de todos modos. Si hay algún error, corrige el benchmark y vuelve a prepararlo con un nombre nuevo.

`accept FILE` vuelve a verificar el archivo preparado, lo copia en la carpeta y actualiza la lista. `index` vuelve a crear la lista a partir de los archivos, por ejemplo después de eliminar uno.

| Opción | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--catalog FOLDER` | Obligatorio | La carpeta del marketplace, para `accept` e `index`. Tiene que existir. |
| `--check` | Desactivado | Para `index`. No cambia nada y termina con el código de salida 1 si un archivo o la lista no están en orden. |

Los dos comandos aplican estas reglas:

- Una versión publicada nunca cambia. Asigna una versión nueva a un benchmark corregido en el [editor](#version-and-credits).
- Un nombre corto pertenece a su primer autor.
- Dos benchmarks con nombres cortos distintos no pueden tener el mismo título, ni las mismas preguntas y respuestas en el mismo orden.

> Un archivo publicado contiene todas las preguntas y respuestas esperadas. Quitarlo de la carpeta no afecta a las copias que ya tienen otras personas.

### Comandos de la cuenta del marketplace

Estos comandos hacen en la terminal lo mismo que las páginas del marketplace con una cuenta. Comparten la sesión con la aplicación, así que basta con iniciarla una vez.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

El último comando todavía no publica nada. Indica dónde se leen las condiciones y qué fecha tienen. Repítelo con esa fecha, como en `--accept-terms 2026-12-22`, para aceptarlas y confirmar que puedes compartir el archivo.

| Comando | Qué hace |
| --- | --- |
| `login` | Muestra un código para [iniciar sesión](#sign-in-to-a-marketplace) y espera |
| `logout` | Cierra la sesión aquí, o en todos tus ordenadores con `--everywhere` |
| `account` | Muestra los benchmarks, las valoraciones y los avisos de [tu cuenta](#marketplace-account) |
| `publish FILE` | [Publica](#publish-a-benchmark) un archivo creado con `prepare` |
| `withdraw NAME VERSION` | Retira una versión, con `--yes` |
| `ratings NAME` | Muestra cuántas personas han dado cada número de estrellas y las últimas valoraciones con sus comentarios |
| `rate NAME` | Lo [valora](#rate-a-shared-benchmark) con `--stars N`, y con un comentario en `--text`. Sin `--text`, un comentario anterior se mantiene, y `--text ""` lo elimina. |
| `unrate NAME` | Elimina tu valoración. Si un moderador la ha ocultado, solo se elimina el texto. |
| `report NAME` | [Avisa](#report-a-shared-benchmark) de un problema con `--reason` y `--detail` |
| `unreport NUMBER` | Elimina tu aviso. `account` muestra su número. |
| `delete-account` | Elimina la cuenta y lo que ha publicado, con `--yes` |
| `moderate` | El trabajo de los [moderadores](#moderation-page) |

| Opción | Qué hace |
| --- | --- |
| `--accept-terms DATE` | Acepta las condiciones de esta fecha en `publish` |
| `--accept-remarks` | Publica con las direcciones de correo o las rutas personales que se han encontrado. Una clave siempre lo impide. |
| `--version VERSION` | Avisa sobre esta versión o la oculta. Sin esta opción, un aviso se refiere a la más reciente. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` u `other` |
| `--detail TEXT` | Lo que deben saber los moderadores, con al menos 10 caracteres |
| `--nameless` | No incluye tu nombre de GitHub en el aviso |
| `--yes` | Confirma `withdraw`, `delete-account` y `moderate close-account`. Sin esta opción, solo indican qué ocurriría. |
| `--from ADDRESS` | Usa otro marketplace, por su dirección `https`. Los comandos que propone un mensaje también la incluyen entonces. |

Los moderadores usan primero `moderate list`. `moderate read NAME VERSION` muestra los créditos del archivo y todas las preguntas y, al final, el comando que aprueba exactamente ese archivo, con su `--sha256`. `moderate hide NAME` necesita `--version` o `--every-version`, y el motivo en `--note`. También cierra los avisos abiertos sobre lo que oculta. `moderate ratings NAME` muestra el número de cada cuenta, que `moderate hide-rating NAME` recibe en `--account`. Modelshot no puede deshacer una ocultación, y ninguno de los dos comandos pide confirmación. `moderate close-reports NAME VERSION` cierra los avisos hasta el número indicado en `--report`. `moderate close-account NUMBER` necesita `--yes`.

> Si aparece **The answer did not arrive, so this may have been done.**, la conexión se ha cortado después de enviar tu solicitud, así que puede que ya se haya aplicado. Compruébalo con `account` antes de repetirla. Después de `delete-account`, no inicies sesión para comprobarlo, porque eso crearía una cuenta nueva.

### Comandos de claves y modelos

Guarda claves de API, enumera los modelos de un proveedor y guarda modelos y perfiles con un nombre.

**Qué clave usa una ejecución**

Sin ninguna opción, una ejecución toma la clave de la variable de entorno del proveedor. Si no hay ninguna, toma la clave que has guardado aquí o en la aplicación. Las variables son `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` y `OPENROUTER_API_KEY`.

> Una clave guardada no concede ningún permiso. Una ejecución con un proveedor en la nube necesita `--allow-remote` cada vez.

| Valor de `--key-from` | De dónde procede la clave |
| --- | --- |
| `auto` | De la variable o, si no existe, de la clave guardada |
| `env` | Solo de la variable |
| `saved` | Solo de la clave guardada |
| `ask` | La escribes tú. No se muestra ni se guarda. |
| `stdin` | De una línea de la entrada estándar |

**Guardar una clave**

`key` guarda una clave en el almacén de contraseñas de tu sistema, el mismo que [usa](#remember-a-key) la aplicación. Funciona en Windows, y en Linux con GNOME Keyring. En macOS no se guarda nada, así que usa la variable o `--key-from ask`.

| Comando | Qué hace |
| --- | --- |
| `key list` | Indica qué clave usaría una ejecución con cada proveedor. No abre nada ni contacta con nadie. |
| `key save PROVIDER` | Pide la clave, no la muestra y la guarda. `--stdin` la lee de la entrada estándar, y `--from-env` toma la de la variable. |
| `key check PROVIDER` | Pregunta al proveedor si acepta la clave. No se envía ninguna pregunta de un benchmark. |
| `key unlock` | Abre el almacén de contraseñas, si tu sistema lo tenía bloqueado |
| `key forget PROVIDER` | Elimina la clave guardada. El almacén tiene una por proveedor, así que esto también afecta a tus otras carpetas de datos. La clave en sí sigue funcionando hasta que la elimines en el proveedor. |

**Modelos de un proveedor**

```sh
modelshot models --provider ollama
```

`models` muestra la [lista](#model-list) que devuelve el proveedor. `--search WORDS` muestra solo algunos, `--model ID` indica si uno está en la lista, y `--json` la muestra para otros programas. `key check` y `models` solo contactan con un proveedor en la nube con `--allow-remote`. Envían la clave, pero ninguna pregunta.

**Modelos guardados**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` tiene `list`, `add`, `edit` y `delete`. También cambian los [modelos guardados](#saved-models) de la aplicación.

| Opción | Qué hace |
| --- | --- |
| `--name NAME` | Para `add` y `edit`. Un nombre corto a tu elección. |
| `--endpoint URL` | Para `add` y `edit`. La dirección de un servidor de este ordenador. |
| `--from SNAPSHOT` | Para `add`. Guarda el modelo de una instantánea. |
| `--id ID` | Para `edit`. Otro ID de modelo. |
| `--unset WORD` | Para `edit`. Quita el `name` o el `endpoint`. |
| `--provider NAME` | Para `list`. Solo los modelos de este proveedor. |
| `--json` | Para `list`. La muestra para otros programas. |

**Perfiles de ajustes**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` tiene `list`, `show`, `add`, `edit`, `copy` y `delete`. `add` y `edit` admiten las opciones de ajustes de una [instantánea](#capture-and-repeat-commands), desde `--system` hasta `--max-requests`. `edit` también admite `--name` para un nombre nuevo y `--unset` para un ajuste que vuelve a su valor predeterminado. `add` puede partir de una instantánea con `--from SNAPSHOT`, y `--with-system-prompt` también toma su prompt del sistema. `show` con `--provider` y `--model`, o con `--saved-model`, indica qué solicitaría una ejecución a ese modelo.

Si aparece que no se puede leer `saved.json`, `modelshot saved reset` aparta el archivo y empieza una lista vacía.

### Comandos para diseñar estudios

Comprueba si los niveles de dificultad se comportan como está previsto, estima cuántas preguntas necesitas y prueba el entorno aislado que ejecuta el código.

`calibrate` ayuda a ver si el nivel 3 es realmente más difícil que el nivel 1. Agrupa las puntuaciones de las preguntas nuevas por habilidad y nivel. Indica varias instantáneas del mismo modelo con los mismos ajustes y el mismo número de intentos. Una pregunta que aparece dos veces cuenta una sola vez.

```sh
modelshot calibrate latest
```

| Opción de `calibrate` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Qué calificaciones se usan: `deterministic`, `ai` o `human` |
| `--json` | Desactivado | Muestra la puntuación de cada pregunta para otros programas, sin su texto |

Solo aparece un intervalo del 95 % en un grupo con al menos 12 preguntas calificadas cuyas puntuaciones no son todas iguales. De lo contrario, aparece **95% interval unavailable**. Unas pocas instantáneas indican poco sobre los niveles en general. Un benchmark con preguntas fijas no tiene preguntas nuevas, así que no hay nada que agrupar.

`power` ayuda a decidir cuántas preguntas necesitas. Estima con qué frecuencia detectaría una comparación un cambio real. Tú indicas lo que esperas:

| Opción de `power` | Valor predeterminado | Qué hace |
| --- | --- | --- |
| `--pairs N` | Obligatorio | Número de preguntas repetidas, de 1 a 256 |
| `--discordance N` | Obligatorio | Proporción de preguntas que cambian en cualquiera de los dos sentidos, mayor que 0 y hasta 1 |
| `--effect N` | Obligatorio | Proporción de preguntas perdidas menos la de ganadas, o al revés. No puede ser mayor que la discordancia. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

En este ejemplo cambia el 30 % de 50 respuestas, y un sentido supera al otro en 15 puntos porcentuales. El resultado es 40,67 %. Un estudio de este tamaño pasaría por alto un cambio así más veces de las que lo detectaría. Un efecto negativo da el mismo resultado que uno positivo. La estimación supone un intento por pregunta, correcto o incorrecto, y preguntas independientes.

`sandbox` no tiene opciones. Comprueba si este ordenador puede ejecutar programas en Rust escritos por un modelo en un contenedor aislado, para lo que se necesita Docker con contenedores de Linux. Muestra el nombre de la imagen necesaria, que es el sistema preparado que hay dentro del contenedor. Modelshot nunca la descarga por su cuenta. Si falta algo, el comando indica qué es y termina con el código de salida 1. Las ejecuciones sin `--execute-code` no lo necesitan. Consulta [Ejecución de código](#code-execution).

## Solución de problemas

### La aplicación no se inicia

Causas y soluciones si no aparece ninguna ventana o si la aplicación se cierra inmediatamente. Las instantáneas guardadas no se ven afectadas.

Inicia la aplicación desde una terminal y lee la última línea. Indica qué falta.

```sh
modelshot-desktop
```

Si tienes la aplicación como paquete, abre la terminal en su carpeta. En Linux escribe `./modelshot-desktop`, y en un Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. La línea empieza por `Modelshot desktop`. En Windows, escribe `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` en PowerShell. Sin la última parte, la aplicación no muestra nada ahí.

| La línea contiene | Qué hacer |
| --- | --- |
| **A graphical session is required.** | La terminal no tiene pantalla, por ejemplo en un ordenador remoto. Inicia la aplicación desde el escritorio, o usa la [línea de comandos](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instala los paquetes indicados más abajo. |
| **MODELSHOT_HOME must be an absolute path** | La variable contiene una ruta corta como `work`. Escríbela completa, como `/home/ana/work`, o elimina la variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | El sistema no indica ninguna carpeta personal. Define la variable. Consulta [Carpeta de datos](#data-folder). |
| **cannot save a file in the folder** | No se puede crear o leer la carpeta de datos. El resto de la línea indica el motivo, como un permiso que falta o un disco lleno. |
| **Failed to open connection to X server** | La variable `DISPLAY` indica una pantalla que no responde. Inicia la aplicación desde una terminal de tu escritorio. |
| Otro texto con **winit** o **glutin** | Hay un problema con el controlador gráfico o con la sesión de escritorio. Actualiza el controlador. En Linux, instala también los paquetes indicados más abajo. |

En Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

En Windows, la aplicación necesita Direct3D 12. Si no aparece ninguna ventana, actualiza Windows y el controlador gráfico. Sin tarjeta gráfica, como en muchas máquinas virtuales, el procesador dibuja la ventana y un cambio puede tardar un segundo o más en aparecer.

Si el sistema indica que el programa no se puede ejecutar, es posible que el paquete sea para otro procesador u otro sistema. Descarga el que corresponde al tuyo. Los paquetes no están firmados por un editor verificado, así que tu sistema puede mostrar una advertencia. Mantén activada su protección, y nunca ignores una advertencia de que la aplicación está dañada o es dañina. Compara el paquete con su suma de verificación en la [página de versiones publicadas](https://github.com/occarjlg6/modelshot/releases), o compila la aplicación desde el código fuente.

Si el texto es demasiado grande o demasiado pequeño, mantén pulsada la tecla Ctrl y pulsa `-` o `+`. Ctrl y `0` restablece el tamaño predeterminado. Consulta [Tamaño del texto](#text-size). Para devolver toda la interfaz a su aspecto inicial, usa [Restablecer ajustes](#restore-defaults).

Si la ventana se abre con un mensaje, la aplicación funciona:

- **La instantánea fijada falta o ha cambiado, así que ahora no hay ninguna fijada. Elige una referencia en «Instantáneas».** El archivo se ha movido, eliminado o modificado. Fija otra [referencia](#baseline).
- **No se ha podido leer preferences.json. Modelshot se ha iniciado con los valores predeterminados sin conexión.** Consulta [Preferencias dañadas](#damaged-preferences).
- **Modelshot se cerró antes de que guardaras este benchmark. Aquí lo tienes de nuevo.** El borrador está abierto en **Benchmarks**. Guárdalo o descártalo. También vuelve el texto que habías pegado desde una hoja de cálculo sin añadirlo todavía. Si puede contener una clave API, Modelshot lo deja fuera y lo indica.
- **No se ha podido abrir**, seguido del nombre de un archivo que has abierto junto con la aplicación. Consulta [El archivo no se abre](#a-file-does-not-open).

### La ejecución no empieza

Causas y soluciones si el botón de ejecución está desactivado o si aparece un mensaje en lugar de una ejecución. No se ha enviado ninguna pregunta ni se ha cobrado nada.

Si el botón principal está gris, la línea situada debajo indica qué falta:

| Línea debajo del botón | Qué hacer |
| --- | --- |
| **Introduce un identificador de modelo para continuar.** | Escribe el [nombre](#model-identifier) exacto que usa el proveedor, o elígelo con **Cargar modelos**. |
| **Introduce un nombre de modelo para importar respuestas.** | Escribe el nombre del modelo que ha dado las respuestas. |
| **Corrige el problema de arriba para continuar.** | El motivo aparece en rojo en el formulario. |
| **Corrige el problema que se indica junto a este panel para continuar.** | El motivo aparece en rojo junto al panel. |
| **Faltan una clave de API y tu autorización.** | Introduce la [clave de API](#api-key) y marca la casilla para [autorizar la ejecución](#authorize-a-run). La línea solo menciona lo que falta. |
| **Corrige el intervalo para continuar.** | Escribe el [intervalo](#interval) como un número y una unidad, como `30m`. |
| **La referencia y el modelo deben ser los dos reales o los dos simulados.** | Una programación compara cada ejecución con la referencia. Elige un modelo del mismo tipo que la [referencia](#baseline), u otra referencia. |
| **Las importaciones de respuestas no se pueden programar. Elige otro proveedor.** | Este texto sustituye al botón. Una programación necesita un modelo que responda por sí solo. |

Si un texto en rojo menciona un valor, ese valor está fuera de sus límites, como en **La temperatura debe estar entre 0 y 2.** Escribe los decimales con punto o con coma, como en `0.7` o `0,7`. Los campos opcionales pueden quedar vacíos. Los valores están en **Ajustes avanzados** o en la página anterior a la ejecución. Otros textos en rojo:

- Un texto que empieza por **La dirección del servidor debe ser http://** significa que la [dirección del servidor](#server-address) contiene una ruta como `/v1`, o que indica otro ordenador. Escríbela como `http://127.0.0.1:8080`.
- **El prompt del sistema supera los 16 KiB.** Acorta el [prompt del sistema](#system-prompt). 16 KiB son unas 16.000 letras sin acento.
- **La semilla debe ser un número entero de 0 a 18446744073709551615.** También puedes dejar vacía la [semilla](#seed).
- **No es un identificador de modelo de Google Gemini. Escríbelo sin «models/» delante.** Escribe solo el nombre.
- **No se usan ni se guardan datos que contienen una credencial de proveedor** significa que tu clave de API aparece en una pregunta, un nombre o un prompt del sistema. Quítala de ahí.
- **No se puede generar una pregunta distinta** significa que con este número no se ha podido crear otra pregunta. Usa otra [semilla](#seed).

Si el mensaje se refiere a la clave de API:

| Mensaje | Qué hacer |
| --- | --- |
| **Esto parece una clave de OpenRouter, no de OpenAI.** | Elige el proveedor al que pertenece la clave. |
| **La clave está incompleta o contiene espacios. Cópiala otra vez.** | Falta una parte de la clave, o se ha copiado algo más con ella. |
| **OpenAI no ha aceptado esta clave. Cópiala otra vez o crea una nueva.** | El proveedor ha rechazado la clave. Comprueba en tu cuenta si todavía existe. |

Si no aparece la lista de modelos, puedes iniciar la ejecución de todos modos. **Cargar modelos** solo ayuda a elegir un nombre. También puedes escribir el nombre exacto.

| Mensaje | Qué hacer |
| --- | --- |
| **Ningún servidor ha respondido en http://127.0.0.1:8080. Inicia el servidor o cambia la dirección en «Ajustes avanzados».** | El [servidor](#server-address) de este ordenador no está en marcha, o usa otro puerto. |
| **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.** | Comprueba tu conexión, y el cortafuegos o el proxy si los tienes. Modelshot usa el proxy indicado en `HTTPS_PROXY` o, si no lo hay, el que se ha escrito a mano en Windows o macOS. No lee un script de configuración. Si tu red usa uno, define tú la variable, por ejemplo con `http://proxy.example:8080`. |
| **OpenAI está limitando las solicitudes. Espera un momento y vuelve a intentarlo.** | Espera, o escribe el nombre. |
| **OpenAI no permite consultar la lista de modelos con esta clave. Aun así, puedes escribir el ID exacto.** | La clave tiene permisos limitados. Puede que aun así funcione para una ejecución. |
| **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** | Desactiva la clave en los ajustes de ese servidor. |
| **La lista de Ollama está vacía. Aun así, puedes escribir un ID exacto.** | No hay ningún modelo instalado en ese servidor. Instala uno antes. |

Si la clave no se puede guardar, sigue disponible hasta que cierras la aplicación, así que puedes iniciar la ejecución y resolverlo más tarde. Consulta [Guardar una clave](#remember-a-key).

| Mensaje | Qué hacer |
| --- | --- |
| **Tu clave está guardada. El almacén de contraseñas está bloqueado.** | Elige **Desbloquear** e introduce la contraseña que te pide tu sistema, o escribe la clave para esta sesión. |
| **El almacén de contraseñas ha seguido bloqueado, así que la clave no se ha guardado.** | Vuelve a marcar la casilla e introduce la contraseña en la ventana de tu sistema. |
| **No hay ningún almacén de contraseñas disponible en este ordenador, así que la clave no se ha guardado.** | En Linux, Modelshot necesita GNOME Keyring en tu sesión de escritorio. Sin él, introduce la clave cada vez que inicies la aplicación. |
| **Tu almacén de contraseñas no tiene contraseña, así que guardaría la clave como texto legible. La clave no se ha guardado.** | Asigna una contraseña al almacén en los ajustes de tu sistema y vuelve a marcar la casilla. |
| **No se ha podido leer tu clave guardada.** | Vuelve a introducir la clave. |

Estos mensajes pueden aparecer después de pulsar el botón:

- **No se ha podido iniciar un cliente HTTPS verificado.** Los certificados de tu sistema no se pueden usar, así que no es posible una conexión segura. Actualiza tu sistema.
- **Los archivos de este disco no se pueden bloquear, así que dos programas podrían cambiar el mismo a la vez.** Usa una [carpeta de datos](#data-folder) en un disco de este ordenador, no en un disco de red.
- **Ya hay una ejecución en curso.** Espera a que termine, o detenla.

Estos mensajes solo aparecen en una terminal:

- **remote access requires explicit --allow-remote** pide tu permiso para enviar las preguntas y para pagar.
- **there is no key for OpenAI** y **OPENAI_API_KEY is set, but its text is too short to be a key** aparecen con las formas de proporcionar una clave. Consulta [Comandos de claves y modelos](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used**, seguido del motivo, significa que la variable contiene otra cosa. En ese caso no se usa ninguna otra clave. Corrige la variable o elimínala.
- **select --provider explicitly for this model** significa que tu valor predeterminado es una simulación. Indica también el proveedor.
- **specify --model when switching providers** indica la opción que tienes que añadir. **this snapshot was taken at**, seguido de una dirección, pide que indiques con `--endpoint` si debe volver a responder el mismo servidor.
- **a simulation sends no requests**, junto con una opción, significa que tu modelo es una simulación, que no admite ajustes. Elige un modelo real, u omite esa opción. **reasoning effort is unsupported by this provider** también pide que la omitas.
- **is the short name of a model you saved** pide `--saved-model` en lugar de `--model`. Si te refieres a otro modelo que tiene exactamente este ID, añade también `--provider`. El mensaje indica entonces el comando que lo guarda.
- **this name is taken by**, seguido de un archivo que termina en `.pending`, significa que una ejecución anterior con este nombre se ha interrumpido o que todavía está en curso. [Recupérala](#export-and-history-commands) y elimina ese archivo, o elige otro nombre.
- **cannot save a file in the folder** y el motivo suelen aparecer antes de la primera solicitud, seguidos de **Nothing was sent**. Libera espacio, o elige otra carpeta. Después de una solicitud, el mensaje indica qué se conserva y qué se ha perdido.
- **The judge answered, but its verdict could not be kept.** Ningún archivo ha podido guardarlo, y la solicitud puede haber costado dinero. **The last answer is lost** indica lo mismo de la última respuesta de una ejecución, y el comando que aparece a continuación guarda las respuestas anteriores a esa. **no answer of this run is kept** significa que no queda nada que guardar.
- **the output could not be written**, seguido de un motivo como un disco lleno, significa que se ha cortado el texto para la pantalla o para tu archivo. Si el mensaje menciona una instantánea, esa está guardada. Si no menciona ninguna, no se ha creado ninguna instantánea.
- **the snapshot could not be saved in the file you named, so it is in your history** significa que no se ha perdido ninguna respuesta. El mensaje indica el archivo.
- **the run ended early, because the file for its answers took no more** suele significar que el disco está lleno. Las respuestas que habían llegado están guardadas. Libera espacio y crea una nueva instantánea. Si el mensaje dice que una instantánea admite hasta 64 MiB, usa menos preguntas o menos intentos, porque las respuestas son demasiado largas para un solo archivo.
- **the snapshot is saved in**, un archivo y **but the file with the answers of its run could not be moved away** significan que no falta nada. Elimina el archivo que termina en `.pending`.
- **the schedule ended after 1 of 3 runs**, seguido de un motivo, aparece cuando `watch` termina antes de tiempo. El mensaje indica entonces el comando que continúa con las ejecuciones restantes. Añade las demás opciones que habías indicado. Si se ha agotado el importe de `--stop-at`, no aparece ese comando.

### Las solicitudes fallan

Errores que devuelve un proveedor o un servidor local. Una solicitud fallida deja la respuesta sin calificar, y nunca se califica como incorrecta.

Si no ha llegado completa ninguna respuesta, el mensaje empieza por **No se ha podido calificar ninguna respuesta.** e indica el motivo del primer fallo:

| Motivo | Qué hacer |
| --- | --- |
| **El proveedor no ha aceptado la clave de API (HTTP 401).** | La clave es incorrecta o está revocada, o no tiene permiso para usar este modelo. HTTP 403 y HTTP 400 API_KEY_INVALID significan lo mismo. Introduce otra [clave de API](#api-key). |
| **El servidor local pide una contraseña o una clave (HTTP 401).** | Desactiva esa exigencia en el servidor. Modelshot no envía ninguna clave a un servidor de este ordenador. |
| **El proveedor ha rechazado la solicitud por su límite de frecuencia.** | Es el código HTTP 429. Has enviado demasiadas solicitudes en poco tiempo, o se ha agotado la cuota o el saldo de tu cuenta. Espera, o comprueba tu cuenta. |
| **No se ha encontrado el modelo o la dirección (HTTP 404).** | Comprueba letra por letra el [identificador del modelo](#model-identifier). |
| **El proveedor ha devuelto un error (HTTP 500).** | Los números a partir de 500 indican un problema del proveedor. Vuelve a intentarlo más tarde. Si es un servidor de este ordenador, comprueba qué indica el propio servidor. El número 400 significa que el modelo no existe con este nombre, o que no admite una opción, como la [temperatura](#temperature) o el [esfuerzo de razonamiento](#reasoning-effort). Corrige el [identificador](#model-identifier), o deja vacía la opción. |
| **La pregunta y su respuesta no caben en el contexto del modelo.** | El contexto es lo que un modelo puede abarcar de una vez. Elige un modelo con uno más largo. Modelshot pide a Ollama el contexto necesario. Si usas otro servidor en este ordenador, inícialo con un contexto más largo. Con dificultad **Mixta**, una pregunta y su respuesta necesitan hasta 8000 tokens en **Rápido** y 35.000 en **Estándar** y **Exhaustivo**. En el nivel 3, todos los tamaños necesitan 35.000. Un límite de tokens de salida superior a 512 se suma a esas cifras. |
| **No se ha podido conectar con el proveedor.** | Comprueba tu conexión a internet. |
| **El servidor local no ha respondido.** | Inicia el servidor en este ordenador y compara su puerto con la [dirección del servidor](#server-address). |
| **El modelo no ha respondido a tiempo.** | Aumenta el [Tiempo de espera](#timeout), o comprueba que el servidor no esté sobrecargado. |
| **Las respuestas se han cortado al llegar al límite de tokens de salida.** | Aumenta el [límite de tokens de salida](#output-token-cap). Un modelo que razona antes de responder necesita más espacio. |
| **Las respuestas se han cortado porque el contexto del modelo estaba lleno.** | La pregunta ha dejado muy poco espacio para la respuesta. Elige un modelo con un contexto más largo o inicia el servidor local con uno. Aumentar el límite de tokens de salida no sirve de nada. |
| **El proveedor ha comunicado una negativa en lugar de una respuesta.** | El modelo o un filtro se ha negado a responder. Puede que otro modelo responda. |
| **Lo recibido no se ha podido leer como una respuesta, o supera los 32 KiB.** | Comprueba que has elegido el proveedor adecuado para este servidor. Si la respuesta era demasiado larga, baja el [límite de tokens de salida](#output-token-cap). |
| **El proveedor no ha confirmado que su respuesta estuviera completa.** | Lee las respuestas en **Respuestas**. El servidor las termina de una forma poco habitual. |
| **La respuesta repetía una credencial, así que se ha descartado.** | La respuesta contenía tu clave. Crea una clave nueva y revoca la antigua. |

Si solo han fallado algunas solicitudes, abre la instantánea, elige **Respuestas** y después **Sin calificar**. Junto a cada respuesta aparece un estado, como **Tiempo agotado** o **Límite del proveedor**. [Estados de las respuestas](#response-statuses) explica cada uno. **Sin calificar** también muestra las respuestas completas que están pendientes de una [evaluación](#review-an-answer).

El número HTTP es un código que incluye la respuesta del servidor. Aparece en **Metadatos de la respuesta**, debajo de una respuesta, después de la palabra `finish`, como en `HTTP 429`.

La ejecución se detiene antes de tiempo cuando enviar más solicitudes solo aumentaría el coste. Las preguntas restantes aparecen entonces como **No enviada**. Si habían llegado algunas respuestas, un mensaje empieza por **La ejecución se ha detenido tras fallos anteriores**, con el número de solicitudes que no se han enviado y el motivo. Con un [límite en USD](#stop-after-reported-usd), una ejecución también termina cuando no se conoce el coste de su última solicitud. El mensaje empieza entonces por **La última solicitud ha fallado y no se conoce su coste** o **El proveedor no ha comunicado todo el coste de la última solicitud**. La ejecución se detiene:

- después de HTTP 401, 403 o 400 API_KEY_INVALID
- después de una respuesta que repite tu clave
- después del mismo fallo tres veces seguidas, si es **Tiempo agotado**, **Límite del proveedor**, **Error de conexión** o **Error del proveedor** (una pregunta demasiado larga no cuenta cuando otra ya tiene respuesta)
- si el proveedor pide una espera de más de 30 segundos o superior a tu tiempo de espera

Las respuestas que han llegado antes del fallo se conservan en la instantánea. Resuelve el problema y crea una nueva instantánea, o [vuelve a comprobar](#recheck) la misma referencia. Con [Reintentos](#retries), una solicitud se repite automáticamente después de un fallo breve, pero cada intento puede cobrarse.

> Una solicitud que ha agotado el tiempo de espera o que se ha detenido puede cobrarse de todos modos. Comprueba la página de uso de tu proveedor antes de repetir una ejecución.

Si una ejecución ha terminado sin una instantánea:

- **La ejecución no se ha guardado como instantánea. Resuelve el problema y elige «Recuperar sin conexión» en «Instantáneas» para guardar las respuestas que se conservan.** La primera parte del mensaje indica el problema, como un disco lleno, y si se ha perdido la última respuesta.
- **Se ha interrumpido una ejecución** en la página de instantáneas significa que la aplicación se cerró durante una ejecución. **Recuperar sin conexión** guarda las respuestas que llegaron y no envía nada. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si una programación termina antes de tiempo, el mensaje empieza por **La programación se ha detenido.** Las ejecuciones anteriores están guardadas.

| Motivo | Qué significa |
| --- | --- |
| **No se ha podido calificar ninguna respuesta.** | En la última ejecución no ha llegado completa ninguna respuesta. El motivo aparece a continuación y se explica en la tabla anterior. Resuelve el problema y vuelve a iniciar la [programación](#schedule). |
| **La ejecución se ha detenido tras fallos anteriores** o **La ejecución ha fallado o se ha detenido antes de tiempo.** | En la última ejecución han llegado algunas respuestas, pero la ejecución se ha detenido antes del final. Abre su instantánea, resuelve el problema y vuelve a iniciar la programación. |
| **El gasto comunicado por el proveedor ha llegado al umbral de parada de la sesión.** | Se ha alcanzado el importe de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd). |
| **El proveedor no ha comunicado todo el coste de la última ejecución, así que la parada por gasto no puede funcionar.** | Faltaba un cargo, o hay otra cuenta que paga una parte. Consulta el coste en tu cuenta antes de volver a empezar. |

Si aparece **El marketplace no está disponible**, no se ha podido leer la lista de benchmarks. La lista procede de `api.modelshot.dev` y necesita una conexión a internet. La página indica el motivo, como **Comprueba la conexión a internet y vuelve a intentarlo.** o **Ha recibido demasiadas solicitudes. Vuelve a intentarlo dentro de unos minutos.** Elige **Reintentar** cuando la causa se haya resuelto. Los benchmarks que ya habías descargado funcionan sin conexión. Consulta [Página del marketplace](#marketplace-page).

### El archivo no se abre

Mensajes que aparecen cuando un archivo no se puede verificar o leer. El archivo no se modifica.

Ninguna herramienta repara una instantánea dañada, así que conserva una [copia de seguridad](#back-up-or-move-your-data).

El mensaje empieza por **No se ha podido abrir** y el nombre del archivo. En una terminal empieza por **cannot read** e indica el motivo con menos palabras, como **The file was changed or damaged after it was saved.** Con una instantánea, la aplicación añade uno de estos:

| Mensaje | Qué significa y qué hacer |
| --- | --- |
| **Ese archivo no existe.** | Se ha movido, ha cambiado de nombre o se ha eliminado. Si la lista todavía lo muestra, elige **Reconstruir índice** en **Herramientas**. |
| **El SHA-256 de la instantánea no coincide.** | El contenido ha cambiado después de guardarse, porque se ha modificado o porque la copia está dañada. Vuelve a copiar el archivo desde su origen. |
| **El archivo no es una instantánea o está dañado.** | Es otro tipo de archivo, o le falta una parte. |
| **JSON de la instantánea no válido** | Hay partes del archivo que faltan o que no se reconocen, así que se ha modificado o está dañado. Vuelve a copiarlo desde su origen. |
| **Este archivo es de una versión más reciente de Modelshot. Actualiza Modelshot.** | Instala la versión más reciente. El archivo no está dañado. |
| **Datos guardados, casos de ejecución, configuración o puntuación incoherentes.** | Las partes del archivo no concuerdan entre sí. No te fíes de sus puntuaciones. |
| **Las preguntas guardadas no coinciden con las del generador.** | Las preguntas no son las que genera esta semilla. No te fíes de sus puntuaciones. |
| **La instantánea supera el límite de 64 MiB.** | El archivo es demasiado grande para abrirlo. |
| **Error al leer o escribir la instantánea** | El disco o el sistema no ha permitido leerla. El resto de la línea indica el motivo, como un permiso que falta. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | El archivo contiene una clave de API que usas en este ordenador. Puede que la hayan visto otras personas, así que revócala en su proveedor. |

Un archivo de tu carpeta `snapshots` que no supera la verificación aparece como **Instantánea no válida** en la página de instantáneas. Consulta [Ejecuciones interrumpidas y archivos dañados o duplicados](#interrupted-damaged-and-duplicate-files).

Si sueltas un archivo sobre la ventana, puede aparecer uno de estos mensajes:

- **Espera a que termine esta ejecución y vuelve a soltar el archivo.** Hay una ejecución en curso.
- **Guarda o cancela la evaluación de la respuesta y vuelve a soltar el archivo.** Está abierto el formulario **Evaluar respuesta**.

Con un archivo de una ejecución interrumpida:

- **Esta ejecución sigue en marcha. Espera a que termine o detenla.** Se está ejecutando en otra ventana o en una terminal.
- **Las respuestas de este archivo no se pueden leer.** Está dañado, o lo ha creado una versión más reciente de Modelshot. Actualiza Modelshot, o mueve el archivo a otra ubicación.
- **Esta es una instantánea terminada, así que no hay nada que recuperar.** Ábrela como cualquier otra. En una terminal, `modelshot inspect` con su nombre la muestra.
- **Esta ejecución ya no está pendiente.** Ha terminado, o ya se ha recuperado en otra ventana.

Otro tipo de archivo es la hoja de respuestas, el archivo que rellenas para una [importación de respuestas](#manual-import). Junto a ella hay un segundo archivo con el mismo nombre y la terminación `.private.json`, el archivo privado de soluciones.

| Mensaje | Qué hacer |
| --- | --- |
| **Hace falta el archivo**, seguido de un nombre que termina en `.private.json` | Falta el archivo privado de soluciones. Ponlo junto a la hoja, con el nombre completo de la hoja delante, como `sheet.json.private.json`. |
| **el archivo privado de soluciones que está junto a ella no se corresponden** | Los dos archivos proceden de hojas distintas. Usa los dos que se guardaron a la vez. |
| **debe tener 12 entradas, pero tiene 11** | Se ha quitado o añadido una entrada. Restaura las entradas originales. |
| **en la entrada 2 (replay-002) de la hoja de respuestas no coincide la pregunta, el prompt o el intento, o la respuesta supera los 32 KiB** | Restaura la pregunta de esta entrada y su posición, o acorta la respuesta. |
| **campo desconocido** u otro texto con una línea y una columna | Hay un error de escritura en ese lugar, a menudo unas comillas o una coma que faltan. |

Si no puedes corregir la hoja, prepara otra. La misma [semilla](#seed) y los mismos ajustes dan las mismas preguntas, así que puedes copiar en ella tus respuestas.

Cuando guardas un archivo, **ya existe. Elige otro nombre de archivo para conservar el original** o **El informe ya existe. Elige otro nombre de archivo.** significa que el nombre está ocupado. Modelshot nunca sustituye un archivo existente por un resultado. **No se ha podido guardar el informe** va seguido del motivo. En Windows, **Windows no puede dar a un archivo el nombre** significa que el nombre contiene un carácter como `:` o `?`, o que es uno reservado, como `CON`. Elige otro.

### Las instantáneas no se pueden comparar

Dos instantáneas solo se pueden comparar si se hicieron las mismas preguntas con las mismas reglas de calificación. De lo contrario, Modelshot muestra las diferencias.

La página muestra entonces **Estas instantáneas no se pueden emparejar, porque sus preguntas o la forma de hacerlas no son las mismas.** La tabla situada debajo marca cada línea con **Igual** o **Diferente**:

| Línea | Qué tiene que coincidir |
| --- | --- |
| **Respuestas** | Las dos **Simuladas** o las dos **Reales** |
| **Benchmark** | El benchmark y su versión, el tamaño, el nivel y las tareas adicionales |
| **Semilla de las repetidas** | El número. Determina qué preguntas se hacen. |
| **Intentos** | El número de intentos por pregunta |
| **Reglas de calificación** | La misma versión de las reglas que dan los puntos y los mismos [métodos de calificación](#grading-method) |

Qué hacer:

- Si es distinta la línea **Respuestas**, elige dos instantáneas del mismo tipo. Una simulación no mide un modelo real.
- Si es distinta otra línea, abre la instantánea más antigua y elige [Volver a comprobar](#recheck). Se vuelven a hacer las mismas preguntas, y la instantánea resultante se puede comparar.

El modelo y sus ajustes pueden ser distintos. Una comparación muestra esas diferencias en la pestaña **Análisis**, en **Ajustes distintos**. Consulta [Limitaciones de una comparación](#limits-of-a-comparison).

Si no hay ninguna tabla, uno de los archivos procede de la primera versión de Modelshot. Un archivo así no tiene **Volver a comprobar**. Crea una nueva instantánea y úsala como referencia. Si los dos archivos proceden de la primera versión, la página muestra **Abre «Exportar informe» para comparar sin conexión los dos ejemplos en formato antiguo.** El informe compara los dos. Consulta [Exportar un informe](#export-a-report). En una terminal, `modelshot compare` también los compara.

Estos mensajes pueden aparecer en un formulario, antes de una ejecución:

- **Una simulación no se puede comparar con una ejecución real.** Puedes crear esta instantánea y leerla, pero no compararla con la [referencia](#baseline) fijada.
- **La referencia tiene respuestas reales. Una simulación no puede repetirla.** Elige un modelo real para esta programación.
- **La referencia es una simulación. Primero crea una instantánea con OpenAI y después prográmala.** El mensaje menciona el proveedor que has elegido. **Crear esa instantánea** abre el formulario con tu modelo.

Estos mensajes solo aparecen en una terminal:

- **incompatible runs: simulation and real results cannot be combined** significa que una de las dos es una simulación.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** tiene la misma causa y la misma solución que la tabla anterior.
- **cannot compare different snapshot schemas** significa que una de las dos procede de la primera versión.
- **no comparable replay answers. Regression check is inconclusive.** Las preguntas coinciden, pero ninguna pareja tiene dos calificaciones.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** Una es una copia de la otra, evaluada o calificada de nuevo. Compara con una instantánea de otra ejecución.
- **observed a lower replay task score.** Es el resultado que has pedido con `--fail-on-regression`, no un defecto.

### El benchmark no se acepta

Errores de validación que aparecen cuando guardas, importas o descargas un benchmark.

Mientras escribes un benchmark, el [editor de benchmarks](#benchmark-editor) indica el problema junto al campo o la pregunta:

| Mensaje | Qué hacer |
| --- | --- |
| **Ponle un nombre al benchmark.** | Rellena el nombre. Necesita al menos una letra de la A a la Z o una cifra. |
| **Selecciona al menos una pregunta.** o **Añade una pregunta.** | Marca una pregunta de la lista, o escribe una. |
| **Un benchmark admite hasta 50 preguntas. Quita algunas.** | Reparte las preguntas entre dos benchmarks. |
| **Esta pregunta es igual que la pregunta 3.** | Modifica o quita una de las dos. |
| **Añade la respuesta correcta.** | La [calificación de la respuesta](#grading-method) necesita algo con lo que comparar. |
| **Esto no se puede calificar como respuesta corta.** y qué hacer | El método elegido solo lee una línea y no compara la mayoría de los signos, así que no sirve para una respuesta formada solo por signos. Acorta la respuesta, o elige otro método. |
| **La coma puede indicar miles o decimales. Escribe el número sin coma, o con un punto para los decimales.** | `1,234` es más de mil en unos países y un número decimal en otros. |
| **Acorta la pregunta a 96 KiB.** | El texto es demasiado largo. Los límites son 8 KiB para la respuesta, 4 KiB para la explicación y 1 KiB para cada criterio. |
| **Escribe de 3 a 128 variantes de esta pregunta.** | Consulta [Variantes de una pregunta](#question-versions). |
| **Añade un criterio.** | Una pregunta que evalúa una persona o un modelo juez necesita de 1 a 12 criterios. |
| **Escribe la respuesta en JSON, como {"ciudad": "París"}.** | Usa de 1 a 12 campos con nombre entre llaves. |
| **Tu biblioteca ya tiene esta versión. Escribe otra.** | Aumenta el número. Consulta [Versión y créditos](#version-and-credits). |
| **Rellena los cuatro créditos, cada uno en una línea.** | El autor, la fuente, la selección y la licencia. |

Un KiB equivale a 1024 letras sin acento. Las letras con acento y otros alfabetos ocupan más.

Si las preguntas proceden de una hoja de cálculo:

- **Guarda la hoja de cálculo como CSV y elige ese archivo, o copia sus dos columnas y pégalas en un benchmark nuevo.** Modelshot no lee directamente los archivos de los programas de hojas de cálculo. CSV es un formato de texto sencillo que esos programas pueden guardar.
- **Cada línea debe tener una pregunta y su respuesta. Copia las dos columnas a la vez.** Ninguna de las líneas que has pegado tiene las dos cosas.
- **Este archivo ocupa más de 1 MiB. Un benchmark admite hasta 50 preguntas, así que deja solo las filas de esas preguntas.**

Consulta [Importar desde una hoja de cálculo](#import-from-a-spreadsheet).

Con un archivo de benchmark, el mensaje indica el archivo, seguido de **benchmark no válido:** y el motivo. Estas palabras solo significan que el benchmark incumple una regla. Pide a su autor un archivo corregido, o corrígelo tú:

| Mensaje | Qué significa |
| --- | --- |
| **indica un nombre, una versión y de 1 a 50 preguntas** | El nombre o la versión falta, tiene más de 64 caracteres o contiene caracteres que no son letras, cifras, `-`, `_` ni `.`, o el número de preguntas es incorrecto. En la terminal, cada pregunta con sus variantes se llama familia. |
| **se esperaba el esquema 1 y un identificador único para cada pregunta** | Dos preguntas tienen el mismo ID. |
| **este benchmark necesita una versión más reciente de Modelshot.** | El archivo tiene un formato posterior que esta versión no conoce. Instala la versión más reciente. |
| **indica autor, licencia, fuente y selección, cada uno en una sola línea** | Un crédito está vacío o contiene un salto de línea. |
| **prompt duplicado, o campo vacío o demasiado grande** | Dos preguntas son iguales, un campo está vacío o un texto es demasiado largo. |
| **la dificultad debe ser 1, 2 o 3** y mensajes parecidos sobre la categoría, la habilidad o las variantes | Falta una etiqueta o no está permitida. Usa de 1 a 64 letras, cifras, guiones, guiones bajos o puntos. Todas las preguntas tienen una sola variante, o todas tienen de 3 a 128. |
| **BBEH requiere un manifiesto con versión** | El archivo tiene una pregunta con la regla [Respuesta corta (BBEH v1)](#grading), pero no tiene créditos. |
| **una respuesta corta tiene una sola línea**, **una respuesta corta tiene hasta 500 caracteres**, **una coma ante tres cifras puede indicar miles o decimales** o **ninguna respuesta de un modelo podría coincidir con esta respuesta corta** | La respuesta esperada de una pregunta no sirve para la [calificación como respuesta corta](#grading-method). |
| **las preguntas evaluadas por criterios necesitan de 1 a 12 criterios explícitos** | Una pregunta que se evalúa por criterios no tiene ninguno o tiene demasiados. |
| **json_fields espera un objeto con 1 a 12 campos con nombre** | La respuesta esperada no es una lista de valores con nombre. |
| **las variantes json_fields de una misma pregunta deben usar los mismos nombres de campo** | Las variantes de una pregunta tienen nombres de campo distintos en sus respuestas esperadas. |
| **no se admite contenido ejecutable en un archivo de benchmark** | Un benchmark solo puede contener texto, nunca un programa. |
| **el SHA-256 del archivo de benchmark de la comunidad no coincide** | El archivo ha cambiado después de guardarse. Vuelve a obtener el original. |
| **Supera el límite de 4 MiB** | El archivo es demasiado grande. Divídelo en dos benchmarks. |

Un texto como **campo desconocido**, **falta el campo** o **JSON no válido o tipo de campo inesperado** va acompañado de una línea y una columna. Señala un error de escritura en el archivo. **Valor desconocido** también puede significar que el archivo es de una versión más reciente de Modelshot, con una regla de calificación que la tuya no conoce. También se rechaza un archivo que contiene tu clave de API.

En tu biblioteca y en el marketplace:

- **Este archivo no se puede leer** señala un benchmark de [tu biblioteca](#your-library) que se ha dañado o ha cambiado. Vuelve a importarlo o a descargarlo.
- **Este benchmark no se puede usar: es distinto del que hay en la lista. Actualiza la lista y vuelve a intentarlo.** El archivo ha cambiado después de leer la lista. Elige **Actualizar** en la [Página del marketplace](#marketplace-page).
- **3 benchmarks necesitan una versión más reciente de Modelshot.** No aparecen en la lista. Los demás funcionan con normalidad.

Un benchmark aceptado tiene la forma correcta. Eso no significa que sus respuestas esperadas sean correctas, así que [prueba una respuesta](#test-an-answer) y consulta una [vista previa](#preview-a-benchmark) antes de usarlo.
