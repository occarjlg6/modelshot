# Manual de Modelshot

Pulsa F1 o haz clic en el signo de interrogación de un control para abrir su ayuda. En macOS, usa Comando en los atajos con Ctrl.

## Introducción

### Descripción general

Modelshot hace tus preguntas a un modelo de lenguaje, califica las respuestas y las guarda como una comprobación. Al volver a comprobar otro día, verás si el modelo responde peor y en qué preguntas.

Tus preguntas son las mismas en cada comprobación. En la terminal y en los archivos, una comprobación se llama snapshot y una colección de preguntas, benchmark.

Una puntuación más baja no demuestra que el modelo haya cambiado. También influyen el muestreo, los ajustes y las respuestas que faltan. Consulta [Cómo interpretar los cambios de puntuación](#interpreting-score-changes).

Modelshot mide el modelo a través de la API de un proveedor o de un servidor local. No ve los cambios que solo afectan a una aplicación, como Claude Code, Codex o Antigravity, o solo a su suscripción.

Las comprobaciones se guardan en este ordenador. Las preguntas solo salen de él si compruebas un modelo en la nube o un servidor local que las reenvía. Consulta [Datos enviados a los proveedores](#data-sent-to-providers).

### Inicio rápido

Compara dos comprobaciones simuladas. El ejemplo funciona sin conexión, sin cuenta y sin clave de API.

1. Selecciona **Ver un ejemplo** en la página de inicio o en **Menú**.
2. Lee la primera línea: **Ha empeorado**. Antes acertaba 22 de 25 preguntas y ahora, 15.
3. Selecciona una pregunta para comparar las dos respuestas con la correcta.

Las 25 preguntas tratan de los mensajes de una tienda en línea. **Estadística** muestra el mismo resultado con detalle: la puntuación baja del 91,7 % al 73,4 %, ocho respuestas correctas pasan a ser incorrectas y una incorrecta, a correcta, y la prueba exacta indica **Cambio detectado** (p = 0,039).

Para comprobar un modelo real, selecciona **Añadir un modelo** y sigue los [tres pasos](#new-check). Los proveedores en la nube pueden cobrar la comprobación.

En la terminal: `modelshot demo`.

### Visita guiada

La visita consta de ocho pasos y usa una comparación simulada. No se envían solicitudes.

Iníciala desde la página de inicio, desde **Menú** o desde la [página de ajustes](#settings-page). Avanza con las teclas de flecha y sal con Esc. Al terminar, vuelven la comprobación abierta, el formulario y la [comprobación anterior](#earlier-check).

Los dos archivos de ejemplo se guardan en `examples`, dentro de la [carpeta de datos](#data-folder), y no aparecen en tu lista de comprobaciones.

En la terminal: `modelshot demo` crea el mismo ejemplo.

### Primeros pasos

Una lista de la página con todas las comprobaciones: la visita, la primera comprobación, la primera repetición y la primera colección de preguntas propia.

La lista desaparece tras completar las tareas o guardar la sexta comprobación. Puedes seleccionar **Ocultar** antes y reactivar **Primeros pasos** en la [página de ajustes](#settings-page).

En la terminal: `modelshot snapshot`, `modelshot recheck latest` y `modelshot benchmark new --out quiz.json`.

### Tus modelos

La página de inicio muestra cada modelo que has comprobado, con su último resultado.

Cada tarjeta compara la primera comprobación del modelo con la última: cuántas respuestas eran correctas **Antes** y cuántas lo son **Ahora**, y si la [prueba exacta](#interpreting-score-changes) detecta un cambio. Selecciona la tarjeta para abrir el [resultado](#result), o su papelera para [eliminar el modelo](#delete-a-model).

**Añadir un modelo** empieza una [nueva comprobación](#new-check). El botón situado bajo las tarjetas abre [Todas las comprobaciones](#all-checks). Si has hecho otras preguntas al mismo modelo, esas comprobaciones tienen su propia tarjeta.

En la terminal: `modelshot history`.

### Menú

Lleva a todo lo que no está en la página actual: la búsqueda, todas las comprobaciones, las colecciones de preguntas, el marketplace, la programación, la visita guiada, el manual y los ajustes.

Mientras está en curso una comprobación que has iniciado, solo se puede abrir el manual. Las comprobaciones programadas no bloquean la aplicación, y la barra situada junto al menú muestra su progreso.

Si prefieres una barra lateral siempre visible, cambia la [navegación](#navigation).

En la terminal: `modelshot --help` muestra los comandos. La aplicación y la terminal usan los mismos archivos.

### Interfaz de Modelshot

La barra superior contiene el nombre de la aplicación, que lleva a tus modelos, las flechas para ir atrás y adelante y el menú.

Lo que se necesita con menos frecuencia permanece cerrado hasta que lo abres:

- **Más opciones**, en una [nueva comprobación](#new-check), contiene los límites, los ajustes de las solicitudes y otras preguntas.
- **Más**, en un [resultado](#result), contiene la programación, la estadística, las imágenes y los informes.
- Después de guardar un archivo, **Mostrar en su carpeta** abre su ubicación.

Con la [barra lateral](#navigation) activada, un marcador señala la [comprobación anterior](#earlier-check), y **Programación** muestra **Activa** mientras hay una programación en marcha.

En la terminal: `modelshot --help` muestra los comandos. La aplicación y la terminal usan los mismos archivos.

### Atrás y adelante

El historial de la sesión conserva hasta 50 páginas, comprobaciones, pestañas y secciones del manual. Los formularios y los filtros se mantienen al navegar.

Usa las flechas situadas junto a Modelshot, Alt+Izquierda y Alt+Derecha, o los botones laterales del ratón. En macOS, las teclas son Comando+Izquierda y Comando+Derecha. En un campo de texto mueven el cursor.

Volver atrás no inicia comprobaciones ni restablece autorizaciones. No puedes navegar mientras está en curso una comprobación que has iniciado o hay un cuadro de diálogo abierto.

### Búsqueda

Busca páginas, ajustes, comprobaciones, modelos, colecciones de preguntas, secciones del manual y respuestas de la comprobación abierta. Funciona sin conexión.

Pulsa Ctrl+K o Ctrl+F, escribe parte del nombre y pulsa Intro. Si eliges un ajuste, se muestra sin cambios. Si eliges una acción, se ejecuta. La búsqueda nunca envía preguntas ni autoriza comprobaciones.

Para buscar respuestas, escribe al menos dos letras. Se muestran hasta 50 resultados de la comprobación abierta.

En la terminal: `modelshot find SNAPSHOT WORDS` busca respuestas, `modelshot history --search WORDS` busca comprobaciones y `modelshot manual WORDS` busca en la ayuda.

### Ayuda contextual

Consulta la sección del manual de un control sin activarlo.

- Pasa el puntero sobre un signo de interrogación para leer un resumen, o haz clic en él para abrir la sección.
- Mantén pulsada la tecla Ctrl para resaltar los controles que tienen ayuda y haz clic en uno.
- Pulsa F1 para ver la ayuda del control activo o de la página actual.

El manual se abre en un panel lateral o, en ventanas de menos de unos 1160 puntos de ancho, sobre la página. **Leer manual completo** lo abre a página completa y **Guardar como PDF…** lo exporta.

En la terminal: `modelshot manual WORDS`, o `--help` después de cualquier comando.

### Cerrar Modelshot

Al cerrar Modelshot, se pide confirmación si se va a interrumpir una comprobación o una programación o si hay texto sin guardar.

Durante una comprobación, Modelshot espera a que termine la solicitud en curso y guarda la respuesta. Si eliges **Cerrar ahora**, puedes [recuperar](#interrupted-damaged-and-duplicate-files) las respuestas ya recibidas la próxima vez que abras la aplicación.

> El proveedor en la nube puede completar y facturar las solicitudes ya enviadas.

Al cerrar Modelshot, termina la [programación](#schedule) y se borran de la memoria las [claves de API](#api-key) sin guardar. Los datos del formulario de una comprobación solo se conservan con [Guardar como predeterminado](#save-defaults).

En macOS, Comando+Q y el cierre de sesión cierran la aplicación sin pedir confirmación. En el siguiente inicio se recupera una colección de preguntas sin guardar, pero no las evaluaciones, las valoraciones ni los avisos.

En la terminal: pulsa Ctrl+C una vez para terminar la solicitud y guardar las respuestas o dos veces para salir de inmediato.

### Glosario

Términos con un significado propio en Modelshot.

| Término | Significado |
| --- | --- |
| Comprobación | Las preguntas, las respuestas, los ajustes y las calificaciones de un día. En la terminal, snapshot. |
| Colección de preguntas | Una lista de preguntas con sus respuestas. En la terminal, benchmark. |
| [Antes](#earlier-check) | La comprobación con la que se compara un resultado. En la terminal, baseline. |
| Correcta | La respuesta ha obtenido todos los puntos de su pregunta, lo que la terminal llama full credit |
| Incorrecta | La respuesta ha obtenido menos puntos, aunque una parte sea correcta |
| [Repetidas](#replay-score) | Preguntas que se repiten palabra por palabra en cada comprobación |
| [Nuevas](#fresh-score) | Preguntas distintas en cada comprobación |
| [Cobertura](#graded-coverage) | Proporción de las respuestas previstas que tienen calificación |
| [Solo formato](#format-only-answers) | Contenido correcto con un formato incorrecto. Se califica como incorrecta. |
| [Prueba exacta, p](#interpreting-score-changes) | Probabilidad de un reparto tan desigual como el observado o más, si ganar y perder fueran igual de probables |
| [Intento](#attempts-per-task) | Una respuesta a una pregunta |
| [Juez](#ai-judge) | Un modelo que califica respuestas abiertas |
| [Volver a calificar](#regrade-offline) | Aplicar de nuevo las reglas automáticas a las respuestas guardadas |
| [Semilla](#seed) | Número que determina las preguntas generadas |
| [Variante de una pregunta](#question-versions) | Una de varias formas del mismo problema |

## Comprobaciones guardadas

### Todas las comprobaciones

Muestra las comprobaciones guardadas con sus puntuaciones de preguntas repetidas y nuevas, de la más reciente a la más antigua.

- Una puntuación como **4/6 calificadas** es incompleta y solo incluye las respuestas calificadas. Un guion indica que no hay preguntas de ese grupo.
- El marcador elige la comprobación con la que [se comparan las próximas](#earlier-check). Pasa al principio de la lista y las demás filas ofrecen **Comparar con la comprobación anterior**.
- El icono de carpeta [abre un archivo](#open-a-check-file) de otra carpeta.

Para eliminar una sola comprobación, borra su archivo. En **Detalles** encontrarás la ruta, junto a **Archivo**. Para eliminar todas las de un modelo, consulta [Eliminar un modelo](#delete-a-model). Modelshot no puede restaurar archivos borrados.

En la terminal: `modelshot history` muestra la lista de comprobaciones y `modelshot inspect SNAPSHOT` muestra una.

### Eliminar un modelo

Quita un modelo de la página de inicio y borra los archivos de todas las comprobaciones de su tarjeta.

Selecciona la papelera de la tarjeta, o abre el resultado y elige **Más** › **Eliminar modelo…**. Un diálogo indica cuántas comprobaciones se van a eliminar. No se puede deshacer, y los archivos no pasan por la papelera del sistema.

- Las comprobaciones del mismo modelo con otras preguntas están en otra tarjeta y se conservan.
- También se conservan los [modelos guardados](#saved-models), las colecciones de preguntas, las claves de API y los informes exportados.
- No se puede eliminar un modelo con una [programación activa](#active-schedule). Detenla primero.

En la terminal: `modelshot delete MODEL` muestra las comprobaciones del modelo con todas las colecciones de preguntas. Añade `--yes` para eliminarlas, o `--benchmark NAME` para elegir una colección.

### Abrir un archivo de comprobación

Puedes abrir una comprobación de cualquier carpeta. Modelshot verifica el archivo sin modificarlo.

Pulsa Ctrl+O, arrastra el archivo a la ventana o pasa su ruta a `modelshot-desktop`. En Linux con Wayland no se pueden arrastrar archivos. El límite es de 64 MiB.

Los archivos abiertos no se añaden a la lista. Para añadir uno, cópialo en `snapshots`, dentro de la [carpeta de datos](#data-folder).

La verificación detecta cambios en el contenido y vuelve a calcular las calificaciones automáticas. No demuestra quién creó el archivo ni que las respuestas sean de un modelo. Consulta [El archivo no se abre](#a-file-does-not-open).

En la terminal: `modelshot inspect FILE`.

### Historial de puntuaciones

El gráfico muestra la evolución de las puntuaciones de las preguntas repetidas y nuevas. Se necesitan al menos dos comprobaciones completas y comparables.

Las comprobaciones de cada serie comparten proveedor, modelo, ajustes, colección de preguntas, número de intentos y reglas de calificación. Cambiar el tiempo de espera o el máximo de solicitudes inicia otra serie. Se excluyen las comprobaciones parciales, recuperadas, evaluadas o calificadas de nuevo.

La distancia entre los puntos es siempre la misma, sin tener en cuenta el tiempo transcurrido. Selecciona un punto para abrir su comprobación.

En la terminal: `modelshot trend`, o `modelshot trend SNAPSHOT` para otra serie.

### Comprobación anterior

La comprobación con la que se comparan las nuevas. También es la que repite una programación nueva.

En un resultado se llama **Antes**. Modelshot la elige por sí mismo: [Volver a comprobar](#check-again) compara con la comprobación que repite. Para elegir otra, selecciona el marcador en **Todas las comprobaciones** o sobre una comprobación abierta. El archivo no cambia, y una programación activa conserva la comprobación con la que empezó.

- Una comprobación parcial puede sesgar todas las comparaciones. Es preferible una completa.
- Un archivo de fuera de la carpeta de datos solo queda elegido hasta que cierras Modelshot.
- Si el archivo se mueve, se modifica o se borra, no queda ninguna comprobación elegida.

En la terminal: `modelshot baseline SNAPSHOT` la elige, `modelshot baseline` la muestra y `modelshot baseline --clear` no deja ninguna.

### Etiquetas «Simulada» y «Parcial»

Escribe tus propias preguntas y la respuesta que cuenta como correcta para cada una. Cada comprobación hace las mismas.

| Etiqueta | Significado |
| --- | --- |
| **Simulada** | Respuestas preparadas, no de un modelo real. No se puede comparar con comprobaciones reales. |
| **Parcial** | Falta al menos una calificación. La puntuación solo incluye las demás y puede estar sesgada al alza o a la baja. |
| **Recuperada** | Procede de una comprobación interrumpida y todas sus respuestas están calificadas. |

Para ver lo que falta, abre **Respuestas** y selecciona **Sin calificar**. Modelshot no puede repetir solo esas preguntas. Corrige la causa y vuelve a comprobar.

En la terminal: las etiquetas son `SIMULATED` y `PARTIAL`.

### Comprobaciones interrumpidas y archivos dañados o duplicados

La página con todas las comprobaciones avisa de las que no terminaron, los archivos que no superan la verificación y las copias de una misma comprobación.

- **Se ha interrumpido una comprobación**: las respuestas recibidas están en un archivo `.pending`. **Recuperar sin conexión** las convierte en una comprobación sin enviar nada. Es posible que se haya facturado la primera solicitud sin respuesta.
- **Archivo dañado**: el archivo está dañado, se ha editado, supera los 64 MiB o procede de una versión más reciente. Sigue en el disco, pero no en la lista. [Ábrelo](#a-file-does-not-open) para ver el error exacto.
- **Archivos duplicados, contados una sola vez**: abre la fila para ver las rutas.

Si la comprobación sigue activa en otra ventana o terminal, espera a que termine o detenla allí antes de recuperarla.

En la terminal: `modelshot history` muestra estos archivos y `modelshot recover FILE` recupera una comprobación.

## Comprobar un modelo

### Nueva comprobación

Hace tus preguntas a un modelo y guarda las respuestas. Tiene tres pasos.

1. **Modelo**: elige el [proveedor](#provider) y el [modelo](#model-identifier), y pega la [clave de API](#api-key) si hace falta.
2. **Preguntas**: escribe [tus preguntas](#your-questions) con sus respuestas correctas, o elige otras en **Más opciones**.
3. **Comprobar**: acepta lo que se envía y lo que puede costar, y selecciona **Comprobar ahora**.

No se envía nada antes del último paso. En **Más opciones** están los [límites](#review-requests), los [ajustes de las solicitudes](#advanced-settings) y [Guardar como predeterminado](#save-defaults). Los números de la parte superior permiten volver a un paso.

Para probar por primera vez un modelo en la nube, fija el [Máximo de solicitudes](#max-requests) en 2. Se envían como máximo dos solicitudes, que el proveedor puede facturar. La comprobación se marca como **Parcial**.

Para repetir una comprobación, usa [Volver a comprobar](#check-again).

En la terminal: `modelshot snapshot`.

### Tus preguntas

Las preguntas que hace Modelshot y la respuesta que cuenta como correcta en cada una. Todas las comprobaciones hacen las mismas.

Escribe una pregunta y su respuesta en cada fila, o copia dos columnas de una hoja de cálculo y pégalas en el primer campo. **Usar 25 preguntas de ejemplo** rellena la lista con preguntas de prueba. Una colección admite hasta 50.

- Pide una sola respuesta corta: un número, una palabra o una opción. La compara la regla de [respuesta corta](#grading-method).
- Incluye todos los datos que necesita el modelo. Solo ve la pregunta.
- Con menos de 6 preguntas, cualquier cambio puede ser azar. Con 25, solo se detectan bajadas grandes.

Las preguntas se guardan en [tu biblioteca](#your-library) al iniciar la comprobación. Para cambiarlas después, abre el resultado y selecciona **Más** › **Cambiar las preguntas**. Si las cambias, empieza una serie nueva, porque solo se pueden comparar comprobaciones con las mismas preguntas.

Para preguntas con varios valores, respuestas abiertas o variantes, usa el [editor de colecciones](#question-set-editor).

En la terminal: `modelshot benchmark new --out quiz.json` y después `modelshot benchmark save quiz.json`.

### Proveedor

El servicio o programa que ejecuta el modelo. Determina adónde se envían las preguntas y quién puede facturarlas.

| Proveedor | Se ejecuta en | Requisitos |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | La nube | [Clave de API](#api-key) |
| **OpenRouter** | La nube, en servidores de otros proveedores | [Clave de API](#api-key) |
| **Ollama** | Este ordenador | El servidor en marcha y un modelo instalado |
| **Servidor local** | Este ordenador | Un servidor con una API compatible con OpenAI que acepte solicitudes sin clave |
| **Simulación** | Este ordenador | Ninguno. Las respuestas están [preparadas](#simulated-responses). |
| **Importación de respuestas** | Fuera de Modelshot | [Respuestas que recoges tú](#manual-import) |

Al cambiar de proveedor se mantienen la colección de preguntas y los ajustes de las solicitudes, y se retira la autorización. Solo OpenRouter comunica el coste de cada solicitud.

OpenRouter se ha probado con modelos reales. Las conexiones directas con Anthropic, OpenAI y Google Gemini solo se han probado con respuestas preparadas.

En la terminal: `modelshot snapshot --provider NAME`, con `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` o `mock`.

### Clave de API

Autentica las solicitudes a un proveedor en la nube. Modelshot solo envía la clave a ese proveedor y nunca la escribe en sus propios archivos.

Para añadirla, selecciona **Obtener clave**, créala en la web del proveedor y pégala en el campo. La suscripción a un servicio de chat no siempre incluye acceso a la API. La clave permanece en memoria hasta que seleccionas **Quitar clave** o cierras Modelshot, salvo que la [guardes](#remember-a-key).

También puedes usar una de estas variables de entorno: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` u `OPENROUTER_API_KEY`. La clave del campo tiene prioridad. Modelshot no lee archivos `.env`.

**Clave lista** indica que hay una clave disponible. **Clave aceptada** confirma que el proveedor ha devuelto la lista de modelos al usarla.

> No incluyas la clave en otros campos. Los nombres de los modelos y los prompts del sistema se guardan en la comprobación y Modelshot no detecta todas las claves.

En la terminal: `modelshot snapshot --key-from ask` pide la clave. Sin esa opción, se usa la variable de entorno y, si no existe, la clave guardada.

### Guardar una clave

Guarda la clave en el almacén de contraseñas del sistema operativo. Si no la guardas, se borra al cerrar Modelshot.

| Sistema | Almacén |
| --- | --- |
| Windows | Administrador de credenciales de Windows |
| Linux | GNOME Keyring, protegido con contraseña |
| macOS | No compatible. Usa una variable de entorno. |

Selecciona **Guardar esta clave de forma segura en …** debajo de la clave. En la aplicación, una clave guardada tiene prioridad sobre una variable de entorno. Desmarca la casilla para borrar la copia guardada.

> Otros programas que se ejecuten con tu cuenta pueden leer el almacén. No guardes claves en una cuenta compartida.

En Linux, Modelshot comprueba que el archivo del llavero esté cifrado antes de guardar. Si el almacén está bloqueado, selecciona **Desbloquear**. Si no tiene contraseña o no está disponible, la clave solo sirve para esta sesión.

En la terminal: `modelshot key save PROVIDER`, `modelshot key list` y `modelshot key forget PROVIDER`.

### Identificador del modelo

El nombre exacto del modelo en la API del proveedor. Puede ser distinto del nombre que aparece en un chat.

- **OpenRouter** usa `VENDOR/MODEL`.
- **Google Gemini** usa el nombre sin `models/`.
- **Ollama** y **Servidor local** usan el nombre del modelo instalado.

Selecciona **Cargar modelos** para elegir uno de la [lista](#model-list). También puedes escribir un identificador que no aparezca en ella. Se envía tal cual. Si es incorrecto, verás **Error del proveedor**.

El modelo al que apunta un alias puede cambiar con el tiempo. La comprobación registra también el modelo y la versión que comunica el proveedor.

Longitud: de 1 a 256 bytes.

En la terminal: `modelshot snapshot --provider ollama --model llama3.2`.

### Lista de modelos

Consulta la lista de modelos disponibles. Si el proveedor está en la nube, Modelshot envía la clave, pero ninguna pregunta de la colección.

Selecciona **Cargar modelos**, escribe para filtrar y pulsa Intro. La lista se mantiene en memoria hasta que cambies la clave o la dirección.

- **Obsoleto** y **Se retira** señalan modelos que pueden dejar de responder. Pasa el puntero por encima para ver la fecha.
- **Otros usos (imágenes, sonido, lotes)** agrupa modelos que probablemente no admitan estas preguntas.
- Algunas claves permiten usar un modelo sin dar acceso a la lista. En ese caso, escribe el identificador.

Esta consulta no cuenta para el [Máximo de solicitudes](#max-requests). Los proveedores no indican si es gratuita.

En la terminal: `modelshot models --provider PROVIDER`, con `--allow-remote` si es un proveedor en la nube.

### Modelos guardados

Guarda el proveedor, el identificador y la dirección del servidor para reutilizarlos. Las claves de API quedan fuera.

Pulsa **Guardar este modelo** bajo el identificador. Para reutilizarlo, pulsa **Elige un modelo guardado** sobre los proveedores. En **Gestionar…** puedes cambiar nombres o eliminar entradas sin alterar las comprobaciones.

La lista admite hasta 200 modelos y se guarda como texto sin cifrar en `saved.json`, dentro de la [carpeta de datos](#data-folder).

En la terminal: `modelshot saved model list` y `modelshot snapshot --saved-model NAME`.

### Respuestas simuladas

Usa respuestas preparadas para ver cómo se calculan las puntuaciones sin consultar a un modelo real.

| Opción | Resultado | Nombre en la terminal |
| --- | --- | --- |
| **Todas correctas** | Todas las respuestas son correctas | `mock:perfect` |
| **Algunas incorrectas** | Dos de cada seis respuestas son incorrectas | `mock:regressed` |
| **Faltan algunas** | Faltan dos de cada seis respuestas y la comprobación queda como **Parcial** | `mock:flaky` |

Al repetir el ejemplo sin conexión, **Modelo de ejemplo** vuelve a dar las respuestas preparadas del ejemplo.

En la terminal: `modelshot snapshot --model mock:regressed`.

### Tamaño de la colección

El número de preguntas integradas. Con más preguntas se detectan cambios más pequeños, pero la comprobación tarda más y puede costar más.

| Tamaño | Repetidas y nuevas | Entrada aproximada |
| --- | --- | --- |
| **Rápido** | 6 y 6 | 14.000 tokens |
| **Estándar** | 25 y 25 | 95.000 tokens |
| **Exhaustivo** | 50 y 50 | 240.000 tokens |

Usa **Rápido** para probar una conexión. Con las seis preguntas predeterminadas por grupo, ninguna puntuación tiene un intervalo del 95 %. La prueba exacta solo alcanza su umbral si las seis respuestas repetidas pasan de correctas a incorrectas, o las seis al revés.

Modelshot genera las preguntas en este ordenador a partir de una [semilla](#seed). Cubren programación, matemáticas, razonamiento, seguimiento de instrucciones y uso del contexto.

Elige el tamaño en **Más opciones**, en el segundo paso de una [nueva comprobación](#new-check). Una comprobación repetida conserva el tamaño de la primera.

En la terminal: `modelshot snapshot --preset standard`, o `--pack NAME` para una colección de preguntas propia.

### Ajustes avanzados

Límites de las solicitudes, parámetros de generación y opciones de las preguntas. La lista depende del proveedor y de la colección de preguntas.

Las [tareas adicionales](#extra-tasks) y la [dificultad](#difficulty) se aplican a las preguntas integradas. El [esfuerzo de razonamiento](#reasoning-effort) se aplica a todas las conexiones, excepto Google Gemini. Las comprobaciones repetidas y programadas conservan las preguntas, así que solo muestran los ajustes de las solicitudes.

Un borde rojo señala un valor no válido. Los decimales admiten punto o coma.

En la terminal: `modelshot snapshot --help` muestra todos los ajustes.

### Tareas adicionales

Cada tarea adicional añade dos preguntas a las integradas, una repetida y otra nueva.

| Tarea | El modelo debe | Quién califica |
| --- | --- | --- |
| **Texto evaluado por criterios** | Explicar una norma en texto libre | [Una persona o un modelo juez](#review-an-answer) |
| **Programa en Rust** | Escribir un programa en Rust | Pruebas en un [contenedor](#code-execution) |
| **Reparación de varios archivos** | Corregir dos errores en tres archivos | Una regla automática, sin ejecutar código |

Una respuesta sin calificar hace que la comprobación se marque como **Parcial**. Cada tarea adicional forma un grupo de una sola pregunta. Si se incluye en la [comparación de preguntas nuevas](#fresh-score), no se calcula el intervalo.

En la terminal: añade `--writing`, `--code` o `--repository` a `modelshot snapshot`.

### Dificultad

A mayor dificultad, las listas y los documentos son más largos y hay más reglas.

**Mixta** combina los tres niveles. Si las puntuaciones rondan el 0 % o el 100 %, cambia de nivel para detectar mejor las diferencias. Una sola pregunta de nivel 3 puede tener 32.000 tokens de entrada. Con el nivel 3, **Rápido** tiene unos 64.000 en lugar de 14.000.

Valor predeterminado: **Mixta**. Valores: **Mixta**, 1, 2 o 3. Solo se pueden comparar comprobaciones con la misma dificultad.

En la terminal: `modelshot snapshot --difficulty 2`.

### Intentos por pregunta

Cada intento se envía en una solicitud independiente. La puntuación de cada pregunta es la media de los intentos calificados.

Los intentos muestran cuánto varían las respuestas con los mismos ajustes. Con 3 intentos, **Rápido** requiere 36 solicitudes en lugar de 12. La prueba exacta solo está disponible con un intento.

Valor predeterminado: 1. Rango: de 1 a 10.

En la terminal: `modelshot snapshot --repeats 3`.

### Semilla

Determina las preguntas generadas. La semilla no se envía al modelo ni hace que sus respuestas sean reproducibles.

Si dejas el campo vacío, se usa la hora del sistema. Con la misma semilla se generan las mismas preguntas si coinciden tamaño, dificultad, tareas adicionales y generador de Modelshot.

Al volver a comprobar, **Semilla de las nuevas** solo afecta a las preguntas nuevas. Si la semilla genera preguntas ya usadas, Modelshot elige otra y registra ambas.

Valor predeterminado: **Automática**. Rango: números enteros de 0 a 18446744073709551615.

En la terminal: `modelshot snapshot --seed 42`.

### Perfiles de ajustes

Cada perfil agrupa los ajustes de las solicitudes bajo un nombre para que puedas reutilizarlos con otros modelos.

Un perfil contiene el [Límite de tokens de salida](#output-token-cap), el [Máximo de solicitudes](#max-requests), los [Reintentos](#retries), el [Tiempo de espera](#timeout), la [Temperatura](#temperature), el [Top p](#top-p), el [Esfuerzo de razonamiento](#reasoning-effort) y, si lo incluyes, el [Prompt del sistema](#system-prompt). No contiene el modelo, la colección de preguntas, el umbral de gasto ni ninguna clave.

Selecciona **Guardar como perfil…** para guardar los ajustes actuales. Al aplicar un perfil, se anula la autorización y se restablecen los ajustes que el perfil no define, salvo el prompt del sistema.

> Si un perfil incluye instrucciones para el modelo, se envían con cada solicitud y se guardan en cada comprobación.

La aplicación y la terminal comparten hasta 200 perfiles en `saved.json`.

En la terminal: `modelshot saved profile list` y `modelshot snapshot --saved-profile NAME`.

### Dirección del servidor

Ollama o el servidor local deben ejecutarse en este ordenador.

Solo se admite `http`. Valores predeterminados: `http://127.0.0.1:11434` para Ollama y `http://127.0.0.1:8080` para el servidor local. Para cambiar de puerto, escribe una dirección como `http://127.0.0.1:1234`. Omite las rutas como `/v1`. También se admiten `localhost` y `[::1]`.

Selecciona **Cargar modelos** para probar la conexión.

En la terminal: `modelshot snapshot --endpoint URL`.

### Límite de tokens de salida

Fija la longitud máxima de cada respuesta en tokens. Las respuestas cortadas al alcanzar el límite quedan sin calificar.

Algunos proveedores incluyen el razonamiento interno en los tokens de salida. Con un límite bajo, las respuestas de un modelo que razona pueden quedar cortadas o vacías. Aumentar el límite puede encarecer cada solicitud. Con Ollama también requiere más memoria, porque la respuesta completa tiene que caber en el contexto.

Valor predeterminado: 4096. Rango: de 1 a 32.768.

En la terminal: `modelshot snapshot --max-output-tokens 8192`.

### Reintentos

Modelshot reintenta la solicitud si falla la conexión, se agota el tiempo de espera o falla el servidor. Una respuesta incorrecta nunca genera un reintento.

> Cada reintento puede facturarse y cuenta para el [Máximo de solicitudes](#max-requests).

Los reintentos se espacian medio segundo, un segundo y dos segundos, salvo que el proveedor exija más. Si la espera supera los 30 segundos o el [tiempo de espera](#timeout), la comprobación se detiene. [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd) desactiva los reintentos.

Un límite del proveedor no necesita reintentos, porque la comprobación [espera y continúa](#check-progress).

Valor predeterminado: 0. Rango: de 0 a 3.

En la terminal: `modelshot snapshot --retries 2`.

### Tiempo de espera

Tiempo máximo para recibir una respuesta, en segundos. Si se agota, la solicitud queda sin respuesta y sin calificación.

Aumenta el tiempo de espera si el modelo necesita más tiempo para razonar o cargarse en el servidor local. El proveedor puede completar y facturar la solicitud aunque se haya agotado el plazo.

Valor predeterminado: 90. Rango: de 1 a 900.

En la terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Una temperatura baja suele reducir la variación entre respuestas. El valor 0 tampoco garantiza respuestas idénticas.

Deja el campo vacío para usar el valor del proveedor. Algunos modelos rechazan este ajuste. Mantenlo igual entre comprobaciones, porque puede cambiar las puntuaciones.

Valor predeterminado: no se envía. Rango: de 0 a 2, o de 0 a 1 en Anthropic.

En la terminal: `modelshot snapshot --temperature 0`.

### Top p

El muestreo se limita a los tokens más probables hasta que su probabilidad acumulada alcanza el valor indicado.

Deja el campo vacío para usar el valor del proveedor. Algunos modelos rechazan este ajuste o su combinación con la [Temperatura](#temperature).

Valor predeterminado: no se envía. Rango: de 0 a 1.

En la terminal: `modelshot snapshot --top-p 0.9`.

### Esfuerzo de razonamiento

Regula el esfuerzo que dedica el modelo a razonar antes de responder. Los niveles altos requieren más tiempo y pueden consumir más tokens facturables.

**none** pide una respuesta sin razonamiento. Es más rápida y barata, y la puntuación suele dejar más margen para mostrar un cambio. Una comprobación sin razonamiento no puede mostrar un cambio que solo afecte al razonamiento.

OpenAI, OpenRouter y el servidor local admiten todos los niveles. Ollama y Anthropic solo admiten **none**, y Google Gemini no admite ninguno. Un modelo puede rechazar un nivel o ignorarlo sin avisar. Si las respuestas salen cortadas, aumenta el [Límite de tokens de salida](#output-token-cap).

Valor predeterminado: no se envía. Valores: **none**, **minimal**, **low**, **medium**, **high** y **xhigh**.

En la terminal: `modelshot snapshot --reasoning-effort none`.

### Prompt del sistema

Define las instrucciones que se envían antes de cada pregunta. Usa las de tu aplicación para probar el modelo en las mismas condiciones.

Las instrucciones pueden cambiar las puntuaciones. Por ejemplo, «explica siempre tu respuesta» contradice las preguntas que solo admiten un número. Además, añade tokens de entrada a cada solicitud.

> El prompt se guarda íntegro en la comprobación. No incluyas claves ni datos privados.

Al cambiar de proveedor, el prompt del sistema solo se envía si seleccionas **Enviarlo aquí también**.

Valor predeterminado: vacío. Límite: 16 KiB.

En la terminal: `modelshot snapshot --system TEXT` o `--system-file FILE`.

### Guardar como predeterminado

Las nuevas comprobaciones usarán los ajustes actuales tanto en la aplicación como en la terminal.

Se guardan el proveedor, el modelo, la dirección del servidor, el tamaño de la colección de preguntas, las tareas adicionales, los intentos y el límite de tokens de salida.

No se guardan las claves, las autorizaciones ni los demás ajustes. Para reutilizar otros ajustes, crea un [perfil](#settings-profiles).

En la terminal: `modelshot config --provider PROVIDER --model MODEL` los guarda y `modelshot config` los muestra.

### Preguntas de una comprobación

Cada solicitud contiene una sola pregunta, sin las respuestas anteriores. Primero se envían las repetidas y después las nuevas.

| Habilidad | Tarea |
| --- | --- |
| **Iteradores de Rust** | Indicar la salida de un programa |
| **Razonamiento con enteros** | Calcular un número |
| **Precedencia** | Ordenar letras a partir de pistas |
| **Restricciones de JSON** | Devolver una lista filtrada y ordenada en JSON |
| **Búsqueda en dos pasos** | Encontrar un valor a través de dos tablas |
| **Normativa ficticia** | Aplicar reglas inventadas a un caso |

En **Más opciones** › **Detalles de la solicitud y preguntas** puedes leer los prompts exactos antes de una comprobación. Las respuestas esperadas permanecen ocultas. Una programación solo puede mostrar las preguntas repetidas, porque las nuevas se eligen en cada comprobación.

En la terminal: `modelshot snapshot --dry-run --show-questions`.

### Datos enviados a los proveedores

El destino de cada solicitud depende del proveedor. Modelshot solo envía preguntas a proveedores en la nube si autorizas la comprobación.

| Destino | Qué ocurre |
| --- | --- |
| **Se queda en este ordenador** | Simulación. No se envía nada. |
| **Tú recoges las respuestas** | Importación de respuestas. Modelshot no envía nada. |
| **Va a un servidor de este ordenador** | Ollama o servidor local. El servidor puede reenviar las preguntas a un servicio en la nube sin que Modelshot lo detecte. |
| **Va a Anthropic** u otro proveedor | Conexión cifrada con el proveedor. OpenRouter pasa las preguntas a otro servidor. |

Una solicitud contiene el identificador del modelo, una pregunta, el prompt del sistema y los parámetros de generación. Las respuestas esperadas, las reglas de calificación y las semillas nunca se envían al modelo que se prueba. El [modelo juez](#ai-judge) sí recibe la respuesta esperada y los criterios.

Ningún servidor de Modelshot recibe preguntas, respuestas ni claves de una comprobación. Para otras conexiones, consulta [Información privada](#private-information).

En la terminal: consulta la línea que empieza por `Goes to` en la salida de `modelshot snapshot --dry-run`.

### Ejecución de código

Para calificar los programas en Rust generados por el modelo, Modelshot ejecuta cada uno en un contenedor de Docker sin red ni acceso a tus archivos.

> Los contenedores comparten el núcleo del sistema y no garantizan un aislamiento total. Activa esta opción solo si aceptas el riesgo.

Requiere Docker en este ordenador con contenedores de Linux. Modelshot no descarga la imagen. En Linux o macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

En Windows, escribe el digest justo después de `sha256:`.

Selecciona **Ejecutar los programas en Rust solo con límites de Docker verificados** antes de cada comprobación. El permiso nunca se guarda. Sin él, los programas se guardan sin calificar y no se pueden ejecutar más tarde.

Límites: 1 procesador, 768 MiB de memoria, 15 segundos para compilar y 3 segundos para ejecutar. Los errores del programa puntúan cero. Si se agota el tiempo o falla Docker, la respuesta queda sin calificar.

En la terminal: `modelshot sandbox` verifica Docker y `modelshot snapshot --execute-code` autoriza la ejecución en una comprobación.

### Importación de respuestas

Importa y califica las respuestas obtenidas fuera de Modelshot, por ejemplo, en un chat.

1. Elige **Importación de respuestas** y una colección de preguntas, y selecciona **Preparar hoja de respuestas…**.
2. Envía cada `prompt` de la hoja en una conversación nueva.
3. En `answer`, sustituye `null` por la respuesta entre comillas dobles. Usa `\n` para los saltos de línea, `\"` para las comillas y `\\` para las barras invertidas.
4. Escribe un **Nombre del modelo**, selecciona **Importar respuestas…** y elige la hoja.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Conserva el archivo `.private.json` junto a la hoja. Contiene las respuestas esperadas. Nunca lo envíes al modelo.

Si dejas `null`, la pregunta se marca como **Sin respuesta** y queda sin calificar. Una cadena vacía cuenta como respuesta incorrecta. Respeta el orden y los demás campos. Cada respuesta admite hasta 32 KiB.

Las importaciones de respuestas no se pueden programar. [Volver a comprobar](#check-again) prepara una hoja nueva.

En la terminal: `modelshot prepare --out FILE` y `modelshot import FILE --model NAME`.

## Revisar y empezar

### Revisar solicitudes

Lo máximo que puede enviar una comprobación: solicitudes, tokens de salida y una estimación de los tokens de entrada. Está entre las opciones del último paso, y una programación lo muestra antes de empezar.

- **Solicitudes**: preguntas × intentos × (1 + reintentos), con el [Máximo de solicitudes](#max-requests) como tope.
- **Tokens de salida**: solicitudes × [límite de tokens de salida](#output-token-cap).
- **Tokens de entrada**: estimación del plan completo con todos los reintentos. Limitar las solicitudes no la reduce.

En una programación, las solicitudes incluyen todas las comprobaciones, pero los tokens corresponden a una sola. Aplica por separado las tarifas de entrada y de salida del proveedor y multiplica el coste estimado de una comprobación por el número de comprobaciones.

**Detalles de la solicitud y preguntas** muestra los ajustes que se enviarán y los prompts completos. **Sin definir** indica que el proveedor elige el valor y puede cambiarlo.

En la terminal: añade `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Con `--show-questions` muestra también los prompts.

### Máximo de solicitudes

Limita el número de solicitudes por comprobación, incluidos los reintentos. El coste no tiene un límite garantizado.

Las preguntas que exceden el máximo quedan como **Límite propio**, y la comprobación, como **Parcial**. Las repetidas se envían primero. Un máximo bajo puede excluir todas las nuevas. En una programación, el límite se aplica a cada comprobación.

Las comprobaciones repetidas y programadas heredan el límite. Quítalo después de una prueba.

Valor predeterminado: vacío, el plan completo. Rango: números enteros a partir de 1.

En la terminal: `modelshot snapshot --max-requests 20`.

### Detener al llegar a este coste comunicado (USD)

Detiene la comprobación cuando los cargos comunicados por OpenRouter alcanzan este importe. La última solicitud puede superarlo.

> No es un límite garantizado. Fija un límite de gasto en tu cuenta del proveedor.

Si OpenRouter no comunica el importe o indica que se factura por separado a una cuenta vinculada, Modelshot detiene la comprobación. Una solicitud fallida puede generar un cargo. Al fijar este umbral se desactivan los [reintentos](#retries).

En una programación, el importe cubre todas las comprobaciones. Una comprobación repetida empieza con el importe de la anterior. Si esta era programada, es el saldo que quedaba en ese momento.

Valor predeterminado: vacío, sin parada automática por gasto. Rango: más de 0, con un máximo de 18 decimales.

En la terminal: `modelshot snapshot --stop-at 0.50`.

### Autorizar una comprobación

Autorizas el envío de las preguntas al proveedor en la nube y el pago de la comprobación. Modelshot nunca guarda esta autorización.

Introduce una [clave de API](#api-key), marca la casilla y selecciona **Comprobar ahora**. La casilla siempre empieza sin marcar. En una programación, una autorización cubre todas las comprobaciones. Si cambias un límite o la clave, o sales de la página, se desmarca.

> Modelshot no puede garantizar cuánto costará una comprobación. Fija un límite de gasto en tu cuenta del proveedor antes de empezar.

Solo OpenRouter comunica el coste por solicitud, que puede ser incompleto. Para otros proveedores, consulta tu cuenta.

Los servidores locales y las simulaciones no necesitan autorización.

En la terminal: `--allow-remote` autoriza una comprobación con `modelshot snapshot` o toda la programación con `modelshot watch`.

### Progreso de la comprobación

Las solicitudes se envían de una en una. Puedes detener una comprobación y conservar las respuestas recibidas.

**Parar** espera a que termine la solicitud en curso, que puede facturarse, y marca las demás como **Cancelada**.

Cuando el proveedor limita las solicitudes, la comprobación espera el tiempo que este indica, o entre 5 y 60 segundos, y vuelve a enviar la pregunta. La página muestra el tiempo que falta. Las solicitudes rechazadas no cuentan para el [Máximo de solicitudes](#max-requests).

Una comprobación se detiene por sí sola cuando:

- Tres solicitudes consecutivas fallan por el mismo motivo, incluidos los reintentos.
- El proveedor rechaza la clave o una respuesta la contiene.
- Se agota la cuota, o una pregunta tendría que esperar más de cinco minutos por un límite del proveedor.
- Tras otro error, el proveedor exige una espera superior a la que admiten los [Reintentos](#retries).
- Se alcanza el [Máximo de solicitudes](#max-requests) o el umbral de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd).

Cada respuesta de un modelo real se guarda en disco al recibirla. Si la comprobación se interrumpe, puedes [recuperar](#interrupted-damaged-and-duplicate-files) las respuestas.

En la terminal: Ctrl+C detiene la comprobación después de la solicitud en curso.

## Repetir y programar

### Volver a comprobar

Hace las mismas preguntas otro día y compara los dos resultados.

1. Abre el resultado y selecciona **Volver a comprobar**.
2. Acepta enviar las preguntas y pagar las respuestas, si el proveedor lo requiere.
3. Selecciona **Comprobar ahora**.

El modelo, sus ajustes y los límites son los de la comprobación anterior. **Cambiar modelo o ajustes** permite modificarlos. Para hacer las mismas preguntas a otro modelo, abre **Más** en el resultado y selecciona **Probar con otro modelo**.

La comprobación que repites pasa a ser la [comprobación anterior](#earlier-check). Una simulación no se puede comparar con una comprobación real.

En la terminal: `modelshot recheck SNAPSHOT`.

### Programación

Repite una comprobación a intervalos fijos mientras Modelshot está abierto. Repite la comprobación anterior que elijas.

1. En un resultado, abre **Más** y selecciona **Comprobar cada día**. O abre la página y elige una comprobación en **Comprobación que repetir**.
2. Fija el [intervalo](#interval), el [número de comprobaciones](#number-of-checks) y la [primera comprobación](#first-check).
3. Selecciona **Revisar programación**, comprueba los límites y selecciona **Iniciar programación**.

Una sola autorización cubre todas las comprobaciones. La clave se mantiene en memoria hasta que termina la programación.

> La programación termina al cerrar Modelshot. La aplicación no puede reactivar el ordenador ni impedir que entre en suspensión.

No se pueden mezclar respuestas simuladas y reales. Para programar un modelo real a partir de una comprobación simulada, selecciona antes **Preparar esa comprobación**. Las respuestas importadas no se pueden programar.

En la terminal: `modelshot watch SNAPSHOT --every 6h`.

### Intervalo

El tiempo entre el inicio de dos comprobaciones. Nunca coinciden dos a la vez.

Elige un valor de la lista o escribe un número entero con su unidad: `s`, `m`, `h`, `d` o `w` (semanas), por ejemplo `90m`. Si la comprobación anterior sigue en curso, se omite la siguiente. Al salir el ordenador del modo de suspensión, solo se inicia una de las comprobaciones pendientes.

Valor predeterminado: `24h`. Rango: de 1 segundo a 365 días.

En la terminal: `modelshot watch SNAPSHOT --every 6h`.

### Número de comprobaciones

Cuántas comprobaciones hace la programación, incluida la primera si es inmediata.

Siete comprobaciones de **Rápido** envían hasta 84 solicitudes sin reintentos. La página de revisión muestra el total.

Valor predeterminado: 7. Rango: de 1 a 100.000.

En la terminal: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primera comprobación

Inicia de inmediato la primera, en lugar de esperar un intervalo.

El intervalo de las siguientes se calcula desde el inicio de la programación.

Valor predeterminado: desactivado.

En la terminal: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Programación activa

Consulta el progreso de la programación y la hora de la próxima comprobación sin dejar de usar la aplicación.

Cada comprobación repite la que dio inicio a la programación y se compara con ella, no con la última. Así, un deterioro lento se va acumulando.

Solo puede haber una programación activa. Si has iniciado una comprobación, la programación espera a que termine. Al seleccionar **Detener programación**, se completa la solicitud en curso y se guarda la respuesta.

La programación termina si una comprobación no tiene respuestas completas o alguna figura como **No enviada** o **Descartada**. También termina si el gasto comunicado alcanza el [umbral fijado](#stop-after-reported-usd) o no se puede verificar. Alcanzar el [Máximo de solicitudes](#max-requests) por sí solo no interrumpe la programación.

En la terminal: `modelshot watch` muestra el próximo inicio. Ctrl+C lo detiene.

## Resultados

### Resultado

Lo que una comprobación dice del modelo: si responde peor que antes, cuántas respuestas son correctas y cuáles no lo son.

| Primera línea | Cuándo aparece |
| --- | --- |
| **Ha empeorado**, **Ha mejorado** | La [prueba exacta](#interpreting-score-changes) detecta un cambio en ese sentido |
| **Sin cambio claro** | La diferencia es tan pequeña que puede ser azar, o hay muy pocas preguntas |
| **Acierta 22 de 25** | No hay ninguna comprobación anterior con la que comparar |

**Ha empeorado** se refiere a las respuestas, no a la causa. También pueden influir los ajustes, el enrutamiento y el azar.

Debajo están las preguntas que antes acertaba y ahora falla, y después las que han cambiado al revés. Selecciona una pregunta para leer la respuesta correcta y lo que dijo el modelo cada vez. No se cuentan las respuestas que faltan o no tienen calificación. Una nota dice cuántas son incorrectas [solo por el formato](#format-only-answers).

**Volver a comprobar** repite las preguntas. En **Más** está el resto: la programación, otras preguntas o modelos, las imágenes, los informes y las demás pestañas.

En la terminal: `modelshot compare BASELINE LATEST`, o `modelshot inspect SNAPSHOT` para una sola comprobación.

### Estadística y detalles

Las pestañas que hay detrás del resultado. Se abren con el botón Más o con las teclas de la 1 a la 4.

- **Estadística** (tecla 2): puntuaciones, mapa de respuestas y advertencias.
- **Respuestas** (tecla 3): cada pregunta con su respuesta y su calificación.
- **Detalles** o **Análisis** (tecla 4): ajustes y puntuaciones por grupo.

Cambia entre **Esta comprobación** y **Comparar** en la parte superior. El marcador compara las [próximas comprobaciones](#earlier-check) con la que está abierta. **Compartir** crea una [imagen](#share-an-image) y **Exportar informe**, un [archivo](#export-a-report).

En la terminal: `modelshot inspect SNAPSHOT` o `modelshot compare BASELINE LATEST`.

### Comparar dos comprobaciones

Compara una comprobación con otra anterior de la misma colección de preguntas. El modelo y los ajustes de las solicitudes pueden ser distintos.

Selecciona **Comparar** y elige las comprobaciones en **Antes** y **Ahora**. La línea situada bajo el nombre del modelo indica cuándo se hizo cada una. Una comprobación que [repites](#check-again) se compara sola.

Si las dos comprobaciones no son comparables, una tabla marca lo que no coincide con **Diferente**:

| Fila | Qué debe coincidir |
| --- | --- |
| **Respuestas** | Las dos simuladas o las dos reales |
| **Colección de preguntas** | La colección y su versión, el tamaño, la dificultad y las tareas adicionales |
| **Semilla de las repetidas** | La semilla de las preguntas repetidas |
| **Intentos** | Los intentos por pregunta |
| **Reglas de calificación** | La versión de las reglas de calificación |

Para obtener dos comprobaciones comparables, abre la anterior y selecciona **Volver a comprobar**.

Las comprobaciones del primer formato de archivo solo se pueden comparar entre sí, mediante **Exportar informe**, y no se pueden volver a comprobar.

En la terminal: `modelshot compare baseline latest`.

### Puntuación de las preguntas repetidas

Es la media de las puntuaciones de las preguntas idénticas en todas las comprobaciones. Usa esta medida para seguir la evolución de los resultados.

Para cada intento se dividen los puntos obtenidos entre los posibles. La puntuación de cada pregunta es la media de sus intentos calificados. Todas las preguntas calificadas tienen el mismo peso. Como se excluyen las demás, consulta también la [cobertura](#graded-coverage).

Solo se comparan intentos calificados con el mismo método en ambas comprobaciones. Si la puntuación individual difiere de la usada en la comparación, aparece en **Todas las respuestas calificadas:**.

Las diferencias se expresan en puntos porcentuales (**pp**). Si una de seis preguntas con el mismo peso pasa de la puntuación máxima a cero y las demás mantienen su puntuación, la media baja 16,7 pp.

En la terminal: `modelshot inspect SNAPSHOT` y `modelshot compare BASELINE LATEST`.

### Puntuación de las preguntas nuevas

Mide el rendimiento en preguntas nuevas. Al volver a comprobar, la muestra de preguntas nuevas excluye todos los prompts de la comprobación anterior. Otras comprobaciones pueden compartir prompts.

Modelshot calcula la media de los intentos calificados de cada pregunta. Después agrupa las preguntas por categoría, habilidad y dificultad. Solo compara grupos con calificaciones en ambas comprobaciones y un único método de calificación entre las dos. Pondera la media de cada grupo por el número de preguntas previstas en él.

No hay prueba exacta para las preguntas nuevas. Modelshot vuelve a muestrear las preguntas de cada grupo por separado en cada comprobación.

El intervalo del 95 % requiere, por comprobación, al menos 12 preguntas calificadas entre los grupos incluidos y un mínimo de dos en cada uno. Debe haber suficiente variación dentro de los grupos. No se calcula el intervalo al comparar una comprobación con una copia con nuevas calificaciones ni si algún enunciado nuevo de la última comprobación ya figuraba en la comprobación anterior.

Si se han calificado todas las preguntas y no hay tareas adicionales, **Exhaustivo** alcanza el tamaño de muestra necesario. Con **Estándar** hay que fijar la [dificultad](#difficulty).

En la terminal: `modelshot compare BASELINE LATEST --fresh` incluye las respuestas a las preguntas nuevas de la última comprobación.

### Cobertura de respuestas calificadas

Es la proporción de respuestas previstas que se han calificado. Las demás nunca cuentan como incorrectas.

Si ves **4/6 calificadas** y un 100,0 %, solo sabes que cuatro respuestas han obtenido la puntuación máxima. Las dos restantes podrían cambiar el resultado.

Las causas habituales son las [solicitudes fallidas](#response-statuses), las respuestas abiertas que esperan una [evaluación](#review-an-answer) y los programas que [no se ejecutaron](#code-execution).

En la terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Errores solo de formato

Estas respuestas son correctas en cuanto al contenido, pero incumplen el formato exigido y se puntúan como incorrectas.

Con **Texto exacto** y **Campos JSON**, Modelshot extrae primero la respuesta final, por ejemplo, del texto en negrita, de un bloque de código o de la última línea. Solo entonces la compara con la respuesta esperada.

- **Solo formato**: la respuesta extraída coincide.
- **Poco clara**: no se ha podido extraer una única respuesta final, como en «42 o 43».

Si el recuento aumenta entre dos comprobaciones, revisa esas respuestas antes de interpretar la bajada como una pérdida de capacidad. Una comparación indica cuántas preguntas han bajado de puntuación solo por el formato y cuántas respuestas tienen el contenido correcto en cualquier formato. La puntuación no cambia.

En la terminal: `modelshot inspect SNAPSHOT` muestra los recuentos y `--skills` los desglosa por habilidad.

### Cómo interpretar los cambios de puntuación

La prueba exacta compara cuántas respuestas correctas pasan a ser incorrectas con cuántas cambian al revés. El intervalo exploratorio del 95 % estima el cambio de la puntuación media, incluidas las puntuaciones parciales.

**Prueba exacta.** La prueba de McNemar solo cuenta las respuestas que cambian entre correcta e incorrecta, y una respuesta solo es correcta con la puntuación máxima. Una bajada del 100 % al 75 % cuenta como una pérdida. Una bajada del 75 % al 50 % no cuenta.

Para un número dado de esos cambios, el valor p es la probabilidad de observar un reparto tan desigual como el obtenido o más, en cualquiera de los dos sentidos, si los pares son independientes y ganar o perder es igual de probable.

| Veredicto | Significado |
| --- | --- |
| **Cambio detectado** | p es igual o inferior al **Umbral del 5 %**. La diferencia es mayor que la que suele explicar la variación aleatoria. El [resultado](#result) indica entonces **Ha empeorado** o **Ha mejorado**. |
| **Sin cambio claro** | p es superior a 0,05. La diferencia puede deberse a la variación aleatoria. Esto no demuestra que nada haya cambiado, porque una colección pequeña puede pasar por alto una diferencia real. |
| **Sin datos para la prueba** | Ninguna respuesta ha cambiado entre correcta e incorrecta. Las puntuaciones parciales sí pueden haber cambiado. |
| **Sin prueba exacta** | Hay varios intentos por pregunta, no hay respuestas comparables o se trata de una copia de la misma comprobación con nuevas calificaciones. |

Si cinco respuestas pasan a ser incorrectas y ninguna cambia al revés, p = 0,0625. Con seis, p = 0,03125. Si se invierten los dos números, el valor p es el mismo.

**Intervalo exploratorio del 95 %.** Modelshot toma 4000 muestras bootstrap con reemplazo de las diferencias de puntuación por pregunta y calcula la media de cada muestra. Si el intervalo incluye el cero, no está claro si la media sube o baja. No se calcula para copias con nuevas calificaciones, con menos de 12 preguntas comparables o si las diferencias por pregunta apenas varían.

- p no es la probabilidad de que nada haya cambiado, y un valor p pequeño no prueba que el modelo haya cambiado. Los ajustes y el enrutamiento también influyen en las respuestas.
- El umbral del 5 % se aplica a una sola comparación. Repetir la prueba puede aumentar la probabilidad de obtener al menos un falso positivo. Esto incluye las comprobaciones de una [programación](#schedule).
- Si los errores en preguntas similares están correlacionados, la prueba puede sobrestimar la evidencia.
- Si más del 85 % de las respuestas de una comprobación son correctas, sea cual sea su formato, Modelshot lo indica. Un modelo más débil podría puntuar igual, así que un cambio puede pasar inadvertido. Usa una [dificultad](#difficulty) mayor o, si el modelo lo admite, el [esfuerzo de razonamiento](#reasoning-effort) **none**.

En la terminal: `modelshot compare BASELINE LATEST` muestra el resultado y, si están disponibles, los recuentos y el valor p.

### Cambios de modelo y de razonamiento

Dos avisos bajo un resultado: el servidor indica otro modelo, o el modelo ha razonado mucho menos o más. Ayudan a explicar un cambio y no cuentan para el resultado.

| Aviso | Cuándo aparece |
| --- | --- |
| Otro modelo | Has pedido el mismo modelo, y el servidor ha dado en algunas respuestas otro nombre u otra versión que antes. El aviso las cuenta y muestra los nombres. |
| Menos o más razonamiento | La solicitud es la misma, y los tokens de razonamiento de las mismas preguntas han cambiado al menos un 10 %. Además, han cambiado en ese sentido más preguntas de las que suele explicar la variación aleatoria. |

Razonar menos no significa responder peor, y un modelo más pequeño puede razonar más que uno grande. Lee las preguntas que han cambiado antes de sacar conclusiones.

Los nombres y los tokens son los que comunica el proveedor. Ollama y algunos servidores locales no comunican los tokens de razonamiento. Con Anthropic, el aviso necesita dos comprobaciones hechas con una versión posterior a 0.3.0-alpha.1.

En la terminal: `modelshot compare BASELINE LATEST`.

### Mapa de respuestas

Cada marcador representa una respuesta y cada fila, una categoría. Selecciona un marcador para abrir la respuesta.

En una sola comprobación, el mapa se llama **Todas las respuestas**. En una comparación se llama **Cambios por pregunta**, y las flechas indican la diferencia de cada puntuación con la anterior.

| Marcador | Significado |
| --- | --- |
| Rojo con flecha hacia abajo | **Ha bajado de puntuación** respecto a la comprobación anterior |
| Verde con flecha hacia arriba | **Ha subido de puntuación** |
| Ámbar con guion | **Ha perdido la calificación** |
| Gris con signo más | **Ahora calificada** |
| Gris con dos flechas | **Otro método de calificación**, así que las puntuaciones no se comparan |
| Verde claro con marca de verificación | **Correcta** |
| Rojo claro con aspa | **Incorrecta** |
| Borde rojo con líneas | [Solo formato](#format-only-answers) |
| Borde discontinuo | **Sin calificar** |

La leyenda cuenta intentos y el resumen, preguntas. Por eso las cifras pueden diferir. Para navegar con el teclado, usa Tab, las flechas e Intro.

En la terminal: `modelshot inspect SNAPSHOT --list`.

### Respuestas

Filtra por resultado todas las respuestas de una comprobación o las respuestas a preguntas repetidas de una comparación.

**Con cambios** muestra las respuestas en las que ha cambiado la puntuación, la calificación o el método. **Buscar respuestas** busca en los ID, las categorías y las habilidades. Para buscar en el texto de las respuestas, usa la [búsqueda](#search).

Usa las flechas arriba y abajo o las teclas K y J para recorrer la lista. Arrastra el separador para ajustar su ancho.

En la terminal: `modelshot inspect SNAPSHOT --list`, con `--only below` o `--only ungraded`.

### Detalles de una respuesta

Consulta la pregunta, la respuesta esperada, la respuesta del modelo y el motivo de cada punto perdido.

En una comparación, **Antes** y **Ahora** resaltan las diferencias. **Motivo de la puntuación** desglosa los puntos por regla. Con **Texto exacto** y **Campos JSON** separa **Contenido** de **Formato**, y **Leída como** muestra la respuesta que se ha extraído.

- **Metadatos de la respuesta**: estado, modelo comunicado, latencia, tokens y coste.
- **Pruebas y diagnóstico**: los casos de prueba de un programa y los errores del entorno aislado.
- **Original e historial de evaluaciones**: las calificaciones anteriores.

Si una respuesta completa no tiene puntuación, puede que falte una [evaluación](#review-an-answer) o que el programa no se haya [ejecutado](#code-execution).

En la terminal: `modelshot inspect SNAPSHOT --task ID`, con `--text` para ver los textos completos.

### Estados de las respuestas

Solo se califican las respuestas completas. Las solicitudes fallidas nunca cuentan como respuestas incorrectas.

| Estado | Causa |
| --- | --- |
| **Completa** | Ha llegado la respuesta entera. |
| **Sin respuesta** | La hoja no incluía ninguna respuesta para esta pregunta. |
| **Tiempo agotado** | No ha llegado dentro del [tiempo de espera](#timeout). |
| **Límite del proveedor** | Se ha superado el límite de solicitudes del proveedor. |
| **Error de conexión** | Ha fallado la conexión. |
| **Error del proveedor** | El proveedor ha devuelto un error. |
| **Negativa a responder** | El modelo se ha negado a responder o un filtro ha bloqueado la respuesta. |
| **Cortada** | Se ha alcanzado el [límite de tokens de salida](#output-token-cap) o se ha agotado el contexto del modelo. |
| **Límite propio** | Se ha alcanzado el [Máximo de solicitudes](#max-requests) o el [umbral de gasto comunicado](#stop-after-reported-usd). |
| **Cancelada** | Has detenido la comprobación antes de esta pregunta. |
| **Interrumpida** | La comprobación ha terminado antes de guardar la respuesta. |
| **No enviada** | La comprobación se ha detenido tras fallos anteriores. |
| **Descartada** | La respuesta contenía tu clave de API. |
| **Sin confirmar** | El servidor no ha confirmado que la respuesta esté completa. |
| **Respuesta no válida** | La respuesta no se ha podido leer o supera los 32 KiB. |

> El proveedor puede facturar una solicitud fallida, especialmente si aparece como **Tiempo agotado** o **Interrumpida**.

Para las soluciones, consulta [Las solicitudes fallan](#requests-fail).

En la terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Calificación

Modelshot califica automáticamente la mayoría de las respuestas. Las abiertas requieren la evaluación de una persona o de un modelo juez.

| Regla | Puntos |
| --- | --- |
| **Texto exacto** | 1 si coinciden todos los caracteres |
| **Campos JSON** | 1 por el conjunto de claves y 1 por cada valor correcto |
| **Respuesta corta** | 1 si coincide la respuesta final |
| **Respuesta abierta** | 1 por cada criterio que se cumple |
| **Programa en Rust** | 1 si el programa termina sin errores y genera una línea por prueba, más 1 por cada una de las 30 pruebas superadas |

Las preguntas integradas de JSON y de normativa usan **Campos JSON**, y las demás, **Texto exacto**. Las reglas se detallan en [Método de calificación](#grading-method).

**Respuesta corta (BBEH v1)** es una regla antigua que se mantiene para que las colecciones de preguntas existentes sigan siendo comparables. La respuesta debe aparecer sola en la primera línea o después de las palabras exactas `The answer is` o `The final answer is`, sin negrita.

En la terminal: `modelshot inspect SNAPSHOT --task ID` muestra los puntos por regla.

### Evaluar una respuesta

Califica una respuesta abierta o sustituye una calificación automática. La evaluación se guarda en una comprobación nueva y la original no cambia.

1. En **Respuestas**, elige una respuesta con el estado **Completa**.
2. Selecciona **Evaluar esta respuesta**, o **Evaluar respuesta** si ya tiene calificación.
3. Escribe tu nombre. Para cada criterio, indica **Cumple** o **No cumple** y justifica la decisión.
4. Selecciona **Guardar evaluación**.

Una respuesta sin criterios es correcta o incorrecta. En una comparación, evalúa la misma pregunta en las dos comprobaciones, porque no se comparan calificaciones obtenidas con métodos distintos.

> Tu nombre y tus motivos se guardan en la comprobación y aparecen en los informes completos.

En la terminal: `modelshot review SNAPSHOT` muestra las respuestas pendientes y `--task ID` abre una.

### Datos del archivo

El origen de la comprobación, su coste comunicado y la verificación de su archivo.

- **Creada**: cuándo se creó, se evaluó o se volvió a calificar, en UTC.
- **Plan**: preguntas por grupo y dificultad. **6 repetidas (2/2/2)** indica que hay dos preguntas de cada nivel.
- **Gasto**: el coste comunicado. Si no está disponible o es incompleto, consulta tu cuenta del proveedor.
- **Tipo**: primera comprobación, comprobación repetida, evaluación, nueva calificación o recuperación.
- **Integridad**: **SHA-256 verificado** significa que el contenido coincide con su suma de verificación. No indica quién creó el archivo.

En la terminal: `modelshot inspect SNAPSHOT` muestra estos datos y `modelshot verify SNAPSHOT` verifica el archivo.

### Volver a calificar sin conexión

Aplica de nuevo las reglas automáticas a las respuestas guardadas. No envía solicitudes ni ejecuta código.

Solo se guarda una comprobación nueva si cambia alguna calificación. Las evaluaciones se conservan y las respuestas que faltan siguen sin calificación.

En la terminal: `modelshot regrade SNAPSHOT`.

### Modelo juez

Un segundo modelo califica respuestas abiertas desde la terminal. La aplicación muestra sus evaluaciones y su coste.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> El juez recibe la pregunta, los criterios, la respuesta esperada y la del modelo. En la nube requiere `--allow-remote` y el proveedor puede facturar cada solicitud.

La respuesta puede inducir al modelo juez a error. Revisa su justificación en **Motivo de la puntuación**. Si la evaluación no es válida, se conserva la calificación anterior.

El coste de las evaluaciones se muestra aparte del coste de la comprobación. La nueva comprobación conserva las evaluaciones anteriores y sus cargos. Si sumas los totales de las copias, contarás esos cargos más de una vez.

En la terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Puntuación por habilidad

La puntuación y la cobertura de cada habilidad en una comprobación.

**Variación por pregunta** es la media de las diferencias entre el mejor y el peor intento de cada pregunta. Requiere varios [intentos](#attempts-per-task).

En **Rápido**, cada fila es una sola pregunta. No saques conclusiones sobre una habilidad a partir de ella.

**Posible efecto techo · todo al máximo** y **Posible efecto suelo · todo a cero** solo aparecen en habilidades con al menos 12 preguntas. En el primer caso, la puntuación ya no puede subir. En el segundo, ya no puede bajar.

En la terminal: `modelshot inspect SNAPSHOT --skills`.

### Modelo y configuración

Compara los ajustes solicitados con los datos que ha comunicado el proveedor.

**Ajustes solicitados** enumera los parámetros de la comprobación. **Sin definir** indica que el proveedor ha elegido el valor.

**Datos devueltos** recoge el modelo, la versión, el servidor y el uso de tokens comunicados por el proveedor. En Ollama incluye el digest y la cuantización del archivo del modelo. Modelshot mide la **Latencia** e incluye los reintentos, pero no la espera por un límite del proveedor. **Sin comunicar** no equivale a cero ni a desactivado.

Que los nombres y las versiones coincidan no demuestra que las dos comprobaciones usaran el mismo modelo.

En la terminal: `modelshot inspect SNAPSHOT`.

### Cambios por tipo de pregunta

Consulta el cambio de puntuación, el intervalo y la prueba exacta de cada categoría al comparar dos comprobaciones.

Cada categoría solo incluye respuestas comparables. Su puntuación puede diferir de la de cada comprobación. Un punto hueco indica que no hay intervalo. Pasa el puntero por encima para ver el motivo.

Para **Repetidas, todas**, consulta el valor p. Para cada categoría, usa la columna **Holm**. Esta corrección tiene en cuenta el análisis simultáneo de varias categorías, pero no las comprobaciones sucesivas.

En la terminal: `modelshot compare BASELINE LATEST --details`.

### Limitaciones de una comparación

La falta de calificaciones, las diferencias de configuración y las coincidencias entre preguntas nuevas pueden sesgar la comparación.

Revisa la cobertura, los ajustes que difieren y las respuestas que han cambiado. Más adelante, [vuelve a comprobar](#check-again) para ver si el cambio se mantiene.

| Advertencia | Significado |
| --- | --- |
| **SIMULADA** | Respuestas preparadas, no de un modelo real. |
| **PARCIAL** | Algunas respuestas calificadas en la comprobación anterior ya no tienen calificación. |
| **Se han excluido** | Número de respuestas que no se han podido comparar. |
| **Orden invertido** | La comprobación anterior y la última están intercambiadas. |
| **La segunda comprobación no procede directamente** | No ha repetido esta, pero las preguntas coinciden. |
| **Las dos comprobaciones contienen las mismas respuestas** | Una es una copia con las mismas respuestas y una nueva evaluación, así que no hay prueba ni intervalo. |
| **El modelo juez o su configuración no son los mismos** | Dos modelos juez pueden calificar de forma distinta la misma respuesta. |
| **Las dos comprobaciones no las ha evaluado la misma persona** | Dos personas pueden calificar de forma distinta la misma respuesta. |
| **Algunos prompts de las nuevas coinciden** | El enunciado de una pregunta nueva de la última comprobación ya figuraba en la comprobación anterior. Las puntuaciones de estas preguntas solo tienen valor descriptivo. |
| **El número de operaciones de las nuevas difiere** | Ha cambiado la composición de las preguntas nuevas. Guíate por las repetidas. |
| **Las puntuaciones de las repetidas y las de las nuevas han divergido más** | La diferencia ha aumentado al menos 5 puntos porcentuales. Por sí solo, este dato no indica que el modelo conociera las preguntas. |

**Ajustes distintos** muestra los valores de las dos comprobaciones. **Operaciones de las nuevas por nivel de dificultad** cuenta los tipos de preguntas nuevas de cada una.

En la terminal: `modelshot compare BASELINE LATEST --details`. La opción `--method` compara un solo método de calificación.

### Exportar un informe

Exporta una comprobación o una comparación a un archivo HTML. Para consultarlo sin conexión, ábrelo en un navegador con JavaScript activado.

| Opción | Contenido |
| --- | --- |
| **Datos completos** | Preguntas, respuestas, ajustes, costes y evaluaciones |
| **Solo datos agregados** | Puntuaciones, cobertura y advertencias, sin textos ni nombres |

> Un informe completo contiene todo lo que hay en la comprobación. Comprueba que no incluya datos privados antes de compartirlo. Las puntuaciones de un informe agregado también pueden identificar una comprobación.

**Incluir historial** añade las puntuaciones de comprobaciones anteriores comparables. Un informe no se puede repetir, así que conserva la comprobación.

En la terminal: `modelshot export SNAPSHOT`, con `--redact` para el informe agregado.

### Compartir una imagen

Crea un PNG del resultado, sin preguntas ni respuestas. No se sube nada.

Selecciona **Compartir** y después **Copiar imagen**, **Guardar imagen…** o **Copiar texto**. La imagen muestra las puntuaciones, el número de preguntas, el intervalo si lo hay, el modelo, los ajustes y la hora. Siempre está en inglés.

- Un resultado simulado lleva la marca **SIMULATED, NO REAL MODEL**.
- El nombre de tu colección de preguntas se oculta, salvo que marques **Mostrar el nombre de la colección de preguntas**.
- Se omiten la dirección del servidor, los costes y los nombres de los evaluadores.

En Linux, pega la imagen antes de cerrar Modelshot.

En la terminal: `modelshot share SNAPSHOT`, con `--baseline BASELINE` para una comparación y `--copy` para el portapapeles.

## Colecciones de preguntas

### Página de colecciones de preguntas

Muestra los tamaños integrados, tu biblioteca y un ejemplo público.

Selecciona una colección para ver sus preguntas. **Nueva colección** abre el [editor](#new-question-set), **Importar colección…** abre un [archivo](#import-a-question-set) y **Explorar el marketplace** muestra las [colecciones compartidas](#marketplace-page).

En la terminal: `modelshot benchmark list`.

### Tu biblioteca

Las colecciones de preguntas guardadas en este ordenador, con una entrada por versión.

Selecciona una entrada para previsualizarla, usarla, editarla o exportarla. Para eliminarla, borra su archivo `.modelshot-pack` de `benchmarks`, dentro de la [carpeta de datos](#data-folder). Las comprobaciones conservan su propia copia de las preguntas.

En la terminal: `modelshot benchmark list` y `modelshot benchmark add FILE`.

### Importar una colección de preguntas

Importa un archivo de colección o una tabla de preguntas. Modelshot verifica el archivo antes de abrirlo y nunca ejecuta el código que contenga.

| Archivo | Resultado |
| --- | --- |
| `.modelshot-pack` | Abre una [vista previa](#preview-a-question-set). **Añadir a la biblioteca** guarda una copia. Límite: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importa las filas](#import-from-a-spreadsheet) como preguntas. Límite: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | No compatibles. Guarda antes la tabla como CSV. |

Si el archivo se rechaza, consulta el motivo. El mensaje **el SHA-256 del archivo de preguntas de la comunidad no coincide** indica que el archivo ha cambiado desde que se guardó. Si el formato es más reciente, verás **esta colección de preguntas necesita una versión más reciente de Modelshot.**

Una suma de verificación válida no indica quién escribió las preguntas, si las respuestas son correctas ni si puedes compartirlas.

En la terminal: `modelshot benchmark add FILE`.

### Ejemplo público

30 preguntas de razonamiento publicadas en BIG-Bench Extra Hard: aritmética en varios pasos, razonamiento espacial y orden de acontecimientos.

Son más difíciles que las integradas. Una comprobación usa entre 32.000 y 36.000 tokens de entrada. Las preguntas son fijas, por lo que solo se calcula la puntuación de las repetidas.

- Las preguntas se califican con [Respuesta corta (BBEH v1)](#grading). Añade un [prompt del sistema](#system-prompt) como `End your reply with one line in this form: The answer is: …` y mantenlo en todas las comprobaciones.
- Es posible que los modelos hayan visto las preguntas durante el entrenamiento. La selección es pequeña y no es oficial. Sus puntuaciones no son comparables con las publicadas.

Licencia: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Las preguntas espaciales incluyen texto de [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, con [licencia MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Conserva los dos avisos si compartes las preguntas.

En la terminal: `modelshot snapshot --pack example`.

### Previsualizar una colección de preguntas

Muestra las preguntas, las respuestas esperadas, los métodos de calificación y los créditos. No se envía nada.

**Usar en una comprobación nueva** elige la colección para una comprobación y **Editar** abre una copia en el [editor](#question-set-editor). En **Fuente y verificación** puedes consultar el origen y la suma de verificación.

Para hacer solo algunas preguntas, selecciona **Editar**, desmarca las demás y selecciona **Guardar como versión nueva**.

En la terminal: `modelshot benchmark show NAME --questions`.

### Exportar una colección de preguntas

Guarda una colección de preguntas en un archivo para llevarla a otro ordenador. No se sube nada.

Abre la vista previa y selecciona **Compartir una copia** › **Exportar colección de preguntas…**. La otra persona selecciona **Importar colección…**.

> El archivo contiene todas las preguntas y respuestas esperadas en texto sin cifrar. Comprueba que no incluya datos privados. Las preguntas que se hacen públicas pueden acabar en los datos de entrenamiento de los modelos.

En la terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página del marketplace

Puedes consultar y descargar gratis las colecciones de preguntas que comparte la comunidad sin crear una cuenta.

Selecciona una fila para ver los detalles. **Descargas** muestra la actividad de los últimos 30 días. La media solo aparece a partir de cinco valoraciones. Ni las descargas ni las valoraciones garantizan que las respuestas sean correctas.

> El servidor `api.modelshot.dev` recibe tu dirección IP y las solicitudes de listas y archivos. Cuenta las descargas diarias sin registrar quién las hace. No se envían tus claves de API, comprobaciones ni colecciones de preguntas.

La lista se guarda para consultarla sin conexión. Si tiene más de un día, se vuelve a cargar al abrir la página. Para hacerlo antes, selecciona **Actualizar**. No se envían solicitudes hasta que abras esta página.

Para usar otra lista, asigna a `MODELSHOT_MARKETPLACE` una carpeta o una dirección `https` antes de iniciar Modelshot. Consulta [Comandos del marketplace](#marketplace-commands).

En la terminal: `modelshot marketplace list`.

### Buscar una colección compartida

Filtra la lista en tu ordenador por texto, idioma y tema.

La búsqueda abarca el título, la descripción, el autor, los temas y las habilidades, pero no las preguntas. Deben coincidir todas las palabras. La búsqueda ignora las tildes. La lista se puede ordenar por fecha, descargas o valoración.

En la terminal: `modelshot marketplace list --search WORDS`, con `--topic NAME`, `--language en` o `--sort recent-downloads`.

### Detalles de la colección de preguntas

Consulta el autor, la licencia, las habilidades y una pregunta de ejemplo de la colección de preguntas compartida.

- **Autor** muestra el nombre indicado al publicar. **Publicada por** identifica la cuenta de GitHub.
- **Ver todas las preguntas** muestra también las respuestas esperadas. Revísalas antes de interpretar las puntuaciones.
- **Autor anterior** indica el origen de una colección adaptada, cuya licencia sigue vigente.

En la terminal: `modelshot marketplace show NAME`.

### Descargar una colección compartida

Modelshot verifica que el archivo coincida con la entrada del marketplace antes de guardarlo en tu biblioteca.

Selecciona **Descargar** y después **Usar en una comprobación nueva**. Una vez descargada, la colección se puede usar sin conexión. Las versiones nuevas se guardan junto a las anteriores. Solo se pueden comparar comprobaciones de la misma versión.

Si el archivo no coincide con la lista, no se guarda nada. Selecciona **Actualizar** e inténtalo de nuevo. Si sigue sin coincidir, [avisa del problema](#report-a-shared-question-set).

En la terminal: `modelshot marketplace get NAME`.

## Publicar y valorar colecciones de preguntas

### Iniciar sesión en un marketplace

Usa tu cuenta de GitHub para publicar y valorar colecciones de preguntas. Modelshot nunca recibe la contraseña.

1. Selecciona **Marketplace** › **Iniciar sesión** › **Continuar con GitHub**.
2. Selecciona **Copiar el código y abrir GitHub** y pega el código en `https://github.com/login/device`.
3. Autoriza **Modelshot Marketplace** y vuelve a la aplicación.

> Introduce solo el código que hayas solicitado tú. Si introduces el de otra persona, le das acceso en tu nombre.

El marketplace recibe tu usuario de GitHub, el ID de la cuenta y la fecha de registro. La aplicación y la terminal comparten la sesión durante 90 días. **Cerrar todas las sesiones** desconecta todos los dispositivos.

En la terminal: `modelshot marketplace login` y `modelshot marketplace logout`.

### Cuenta del marketplace

Consulta tus colecciones de preguntas publicadas, tus valoraciones y el estado de los avisos que has enviado con tu nombre.

- **Retirar…** impide que se vuelva a descargar una versión. Las copias ya descargadas se conservan y el número de versión no se puede reutilizar.
- **Eliminar tu cuenta** elimina definitivamente tu nombre, tus valoraciones y tus colecciones de preguntas publicadas. Los nombres de las que eran públicas quedan reservados. Los archivos locales se conservan.

En la terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` y `modelshot marketplace delete-account`.

### Publicar una colección de preguntas

Al publicar una colección de preguntas, haces públicas todas las preguntas y respuestas esperadas. El archivo solo se envía al confirmar la publicación.

> Elimina antes los datos personales y confidenciales. Retirar una versión no borra las copias que otros hayan descargado.

1. Guarda la colección de preguntas en [tu biblioteca](#your-library).
2. Abre su vista previa y selecciona **Compartir una copia** › **Publicar en el marketplace…**.
3. Rellena el título, la descripción, los temas y la licencia, y marca las dos casillas.
4. Selecciona **Publicar**.

| Licencia | Condiciones |
| --- | --- |
| `CC-BY-4.0` | Atribución. Es la predeterminada. |
| `CC0-1.0` | Ninguna. |
| `CC-BY-SA-4.0` | Atribución y la misma licencia en las adaptaciones. |
| `MIT` | Conservar el aviso de copyright y de licencia. |
| `Apache-2.0` | Conservar los avisos. Incluye una concesión de patentes. |

Publica solo lo que tengas derecho a compartir. Los autores y las condiciones anteriores se conservan en el archivo.

Las primeras versiones que publiques requieren la aprobación de un moderador. Para corregir una versión ya publicada, publica otra con un número superior. Límites: 1 MB por archivo, 10 MB por cuenta y 10 versiones al día.

En la terminal: `modelshot marketplace prepare` crea el archivo y `modelshot marketplace publish` lo envía.

### Valorar una colección compartida

Las estrellas, de una a cinco, y el comentario opcional se publican con tu nombre de GitHub.

La cuenta de GitHub debe tener al menos 30 días de antigüedad. No puedes valorar tus propias colecciones. Puedes cambiar o eliminar la valoración más adelante. Las valoraciones nuevas pueden tardar unos diez minutos en aparecer.

En la terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` y `modelshot marketplace ratings`.

### Avisar de un problema en una colección

Puedes avisar a los moderadores de que hay respuestas incorrectas, contenido copiado o dañino o datos privados. No necesitas una cuenta.

Selecciona **Avisar de un problema**, elige un motivo e indica la pregunta. El aviso no revela tu identidad a quien publicó la colección de preguntas. Si has iniciado sesión, desmarca **Enviarlo con mi nombre de GitHub** para no incluir tu nombre. Los avisos sin nombre no se pueden eliminar después.

En la terminal: `modelshot marketplace report` y `modelshot marketplace unreport`.

### Página de moderación

Solo los moderadores pueden acceder a esta página para aprobar colecciones de preguntas y gestionar avisos.

- **Pendientes de aprobación**: lee todas las preguntas para activar **Aprobar**. La aprobación solo cubre el archivo que has leído.
- **Avisos**: **Ocultarla…** retira la versión y cierra sus avisos. **Cerrar avisos** la mantiene pública.
- **Cerrar cuenta…** oculta todo lo que ha publicado la cuenta y la bloquea.

> Estas decisiones no se pueden deshacer. La persona afectada ve el motivo que escribas.

En la terminal: `modelshot marketplace moderate`.

## Escribir una colección de preguntas

### Nueva colección

Abre el editor para preguntas con otros tipos de respuesta. Para respuestas cortas basta con el segundo paso de una comprobación.

La opción que elijas determina cómo se califica la primera pregunta. Después puedes cambiar cada una.

| Opción | Para |
| --- | --- |
| **Respuestas cortas** | Palabras, números u opciones, como `Paris`, `85` o `B` |
| **Respuestas abiertas** | Texto libre que califica una persona o un modelo juez |
| **Respuestas en JSON** | Varios valores a la vez |

**Pegar preguntas desde una hoja de cálculo** importa una [tabla](#import-from-a-spreadsheet). **Editar un ejemplo** abre una colección de tres preguntas.

En la terminal: `modelshot benchmark new --out quiz.json`.

### Editor de colecciones

Escribe y modifica preguntas en este ordenador. Una colección admite hasta 50.

1. Escribe un **Nombre** con letras de la A a la Z, cifras, guiones, guiones bajos o puntos.
2. Escribe cada [pregunta con su respuesta](#question-and-answer) y elige un [Método de calificación](#grading-method).
3. Comprueba cómo se califican las respuestas de ejemplo en [Probar una respuesta](#test-an-answer).
4. Selecciona [Guardar colección](#save-a-question-set).

Para que la [prueba exacta](#interpreting-score-changes) pueda alcanzar el umbral hacen falta al menos seis preguntas repetidas comparables. El intervalo requiere al menos 12. Son condiciones necesarias, pero no suficientes.

El borrador se conserva al cambiar de página. Para incorporarlo a la biblioteca, guárdalo. La nueva versión solo incluirá las preguntas marcadas.

En la terminal: `modelshot benchmark edit NAME --out quiz.json` y después `modelshot benchmark save quiz.json`.

### Pregunta y respuesta

Escribe la pregunta que recibirá el modelo y la respuesta esperada.

El modelo solo recibe la pregunta y el [prompt del sistema](#system-prompt). Especifica los datos, las unidades, el redondeo y el formato de respuesta.

| Incompleta | Completa |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Explicación (opcional)** aparece en los resultados debajo de la respuesta esperada.

> Cualquiera que tenga la colección de preguntas, una comprobación o un informe completo puede leer las respuestas y las explicaciones.

Límites: 96 KiB por pregunta, 8 KiB por respuesta y 4 KiB por explicación.

En la terminal: edita los campos `question`, `answer` y `explanation` de la hoja. Consulta [Comandos de colecciones de preguntas](#benchmark-commands).

### Método de calificación

Elige cómo calificar cada pregunta. Antes de calcular la media, Modelshot divide los puntos obtenidos en cada pregunta por el máximo posible.

Con **Respuesta corta**, Modelshot extrae la respuesta final y la compara con la esperada. Reconoce `The answer is: 42`, `Answer: 42`, `\boxed{42}` y expresiones equivalentes en español, francés, alemán, portugués e italiano. Sin esas indicaciones, escribe solo la respuesta en la primera o la última línea, o retoma el enunciado en una frase como `The capital of France is Paris.`

| Esperada | Respuesta | ¿Puntúa? |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Sí |
| `Paris` | `The answer is: Paris, France` | No, sobra una palabra |
| `Velázquez` | `The answer is: Velazquez` | No, falta la tilde |
| `42` | `The answer is: 42 or 43` | No, hay dos respuestas |
| `42` | `The answer is: 42. No, wait: 41` | No, se retracta |
| `1000` | `The answer is: 1,000` | Sí |
| `0.25` | `The answer is: 1/4` | Sí, mismo valor |
| `85` | `The answer is: $85` | Sí, salvo que la pregunta use otra moneda |
| `08:30` | `The answer is: 8:30 AM` | Sí |
| `85 minutes` | `85` | No, salvo que la pregunta indique la unidad |
| `85 minutes` | `1 hour 25 minutes` | Sí, salvo que la pregunta pida minutos |
| `B` en `A) Shark B) Dolphin` | `Dolphin` | Sí |
| `B` en `A) Shark B) Dolphin` | `A) Dolphin` | No, la letra no corresponde al texto |
| `Yes` en `What does print("Yes") show?` | `yes` | No, aquí se distinguen mayúsculas y minúsculas |
| `1/3` | `0.33` | No, el valor está redondeado |
| `3.10` como versión | `3.1` | No |

En las respuestas cortas se suelen ignorar las mayúsculas, la negrita y el punto final. La pregunta puede exigir un formato como `YYYY-MM-DD`. En la respuesta esperada, escribe los miles sin separador y los decimales con punto. En la respuesta del modelo, `1,234` puede coincidir tanto con `1234` como con `1.234`.

**Pedir al modelo que termine con «The answer is: …»** añade esa instrucción a la pregunta, en inglés. Desmárcala si tu pregunta ya indica cómo terminar.

Con **Texto exacto** deben coincidir todos los caracteres, incluidos los espacios y los saltos de línea. Pide al modelo que devuelva el texto exacto sin comentarios.

Con **Campos JSON**, la respuesta debe ser un único objeto JSON, sin texto adicional ni delimitadores de bloque de código. Define entre 1 y 12 claves. Si no falta ni sobra ninguna, se suma un punto. Cada valor correcto suma otro, aunque falten o sobren claves. El orden de las claves no importa. `135`, `135.0` y `"135"` son valores distintos.

En **Respuesta abierta**, define entre 1 y 12 criterios que se puedan evaluar con un sí o un no, como `Names the two causes`. La respuesta queda sin calificar hasta que una [persona](#review-an-answer) o un [modelo juez](#ai-judge) aplique los criterios.

En la terminal: el campo `rule` de la hoja, con `short`, `exact`, `json` o `written`.

### Probar una respuesta

Califica una respuesta de ejemplo con la regla de la pregunta. El ejemplo no se envía ni se guarda.

Prueba varias formas de escribir la respuesta correcta y algunas respuestas incorrectas pero plausibles. Si se rechaza una respuesta correcta, aclara el enunciado o cambia el [método de calificación](#grading-method).

No se admite **Respuesta abierta**. Si hay variantes, se prueba la **Variante 1**.

En la terminal: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Tema, nivel e ID

Estas etiquetas agrupan las preguntas en los resultados. No se envían al modelo ni afectan a la calificación.

| Campo | Uso | Valor predeterminado |
| --- | --- | --- |
| **Tema** | Agrupa las puntuaciones por materia | `general` |
| **Habilidad** | Subdivide un tema | `general` |
| **Nivel** | Tu estimación: 1 fácil, 2 media, 3 difícil | 2 |
| **ID** | Identifica la pregunta en archivos y comandos | `question-1` |

En la terminal: los campos `topic`, `skill`, `level` e `id` de la hoja.

### Importar desde una hoja de cálculo

Importa preguntas de una tabla con dos columnas contiguas, una para las preguntas y otra para las respuestas.

1. Selecciona **Pegar desde una hoja de cálculo** y pega las dos columnas, o selecciona **Elegir archivo CSV…**.
2. Comprueba la vista previa y selecciona **Añadir**.

Si hay una tercera columna, se guarda como explicación, sea cual sea el encabezado. El modelo no la recibe. Incluye las opciones de respuesta en la pregunta.

- Antes de importar archivos de Excel, Numbers u OpenDocument, guárdalos como CSV con codificación UTF-8.
- Se reconocen encabezados como `Question` y `Answer`, o `Pregunta` y `Respuesta`. Una columna con números de fila se descarta.
- Escribe entre comillas dobles las celdas que contengan un separador o un salto de línea.
- Modelshot descarta las filas sin pregunta o sin respuesta e indica cuántas ha descartado.

Con **Respuesta abierta**, la segunda columna contiene los criterios. Con **Campos JSON**, contiene el objeto JSON.

En la terminal: `modelshot benchmark new --from FILE`.

### Variantes de una pregunta

Define variantes para que cada comprobación incluya preguntas nuevas además de las repetidas.

Activa **Más opciones** › **Escribir variantes de cada pregunta** para toda la colección. En cada comprobación se envían dos variantes por pregunta. Una se repite y la otra cambia y cuenta como [nueva](#fresh-score). Esto duplica el número de solicitudes.

Escribe de 3 a 128 variantes de la misma dificultad. Cambia solo los datos. Si escribes tres, una se repite siempre y las otras dos se alternan.

En la terminal: `modelshot benchmark new --rotating --out quiz.json`.

### Versión y créditos

Indica la versión, el autor, la fuente, la licencia y cómo se han seleccionado las preguntas.

Para guardar cambios necesitas una **Versión** nueva. El editor propone el siguiente número. No se pueden comparar comprobaciones de versiones distintas, aunque solo hayan cambiado los créditos.

Completa los créditos antes de compartir la colección de preguntas. Si adaptas preguntas, reconoce la autoría original y comprueba que la licencia permita adaptarlas.

En la terminal: los campos `version`, `author`, `source`, `license` y `selection` de la hoja.

### Guardar una colección de preguntas

El editor valida el borrador y lo guarda en tu biblioteca como una versión nueva.

Si falta algo, el editor marca el campo y **Ir al problema** te lleva a él. Las versiones guardadas nunca se sobrescriben.

- **La coma puede indicar miles o decimales. Escribe el número sin coma, o con un punto para los decimales.** Sustituye `1,234` por `1234` (entero) o `1.234` (decimal).
- **Esto no se puede calificar como respuesta corta.** Usa una sola línea o cambia el [Método de calificación](#grading-method).
- **Una colección de preguntas admite hasta 50 preguntas. Quita algunas.** Divídela en varias.

Modelshot verifica la forma, no si tus respuestas son correctas. Corrígelas antes de empezar una serie, porque una versión nueva empieza otra.

En la terminal: `modelshot benchmark check FILE` y `modelshot benchmark save FILE`.

## Ajustes y herramientas

### Página de ajustes

Cambia el idioma, el aspecto y el inicio de la aplicación. Los cambios se aplican de inmediato sin afectar a las comprobaciones ni a las solicitudes.

Los ajustes de una comprobación están en [Nueva comprobación](#new-check). Para conservarlos, usa [Guardar como predeterminado](#save-defaults).

En la terminal: `modelshot config` muestra o cambia los valores predeterminados de las comprobaciones. Los ajustes de esta página solo afectan a la interfaz.

### Idioma

El idioma predeterminado de la aplicación y del manual es el inglés, con independencia del idioma del sistema.

Cambiar el idioma de la interfaz no traduce las preguntas ni las respuestas, ni modifica lo que recibe el modelo. Los archivos guardados, los informes y la terminal usan el inglés.

### Tamaño del texto

Ajusta el tamaño del texto y de los controles entre el 80 % y el 200 %. El valor predeterminado es el 110 %.

Usa Ctrl con `+`, `-` o la rueda del ratón, y Ctrl+`0` para restablecerlo. **Automático** elige un tamaño según la altura de la pantalla.

### Tema

Elige el tema claro, el oscuro o el del sistema. En Linux, el tema del sistema siempre usa colores claros.

### Navegación

Muestra las páginas en un menú superior o en una barra lateral siempre visible. El valor predeterminado es el menú.

La barra lateral también muestra las últimas comprobaciones y contiene el menú **Herramientas**.

### Barra lateral

Muestra los nombres junto a los iconos si hay espacio, o solo los iconos. Ctrl+B cambia entre los dos modos y, si se usa el menú, activa la barra lateral.

La barra lateral aparece si la [navegación](#navigation) está en **Barra lateral**. Si los nombres no vuelven a aparecer, ensancha la ventana, reduce el [Tamaño del texto](#text-size) o cierra el manual.

### Reducir movimiento

Las animaciones están activadas de forma predeterminada. Puedes desactivarlas aquí, al margen del ajuste del sistema.

### Página de inicio

La página que se abre al iniciar Modelshot. De forma predeterminada, es la de tus modelos.

### Restaurar tamaño de la ventana

La ventana recupera el tamaño de la última sesión. Si desactivas esta opción, el tamaño inicial se ajusta a la pantalla.

### Restablecer ajustes

Todos los ajustes de esta página vuelven a sus valores predeterminados sin pedir confirmación.

Se conservan las comprobaciones, las colecciones de preguntas, las claves, la comprobación anterior, los modelos y perfiles guardados y los valores predeterminados de una comprobación.

En la terminal: `modelshot config --reset` restablece los valores predeterminados de las comprobaciones.

### Menú Herramientas

Un menú de la barra lateral que abre archivos, inicia la visita guiada y el ejemplo sin conexión, reconstruye el índice y muestra la versión y la licencia.

Sin la barra lateral, las mismas acciones están en el [menú](#menu), en [Todas las comprobaciones](#all-checks) y en la [página de ajustes](#settings-page).

**Ver un ejemplo** compara dos comprobaciones simuladas. Se guardan en `examples`, dentro de la [carpeta de datos](#data-folder), y se pueden borrar.

En la terminal: `modelshot demo`, `modelshot history --rebuild` y `modelshot --version`.

### Atajos de teclado

Los atajos dependen del carácter, no de la posición de la tecla. Funcionan con cualquier distribución de teclado. Ninguno inicia una comprobación.

| Acción | Teclas |
| --- | --- |
| Nueva comprobación | Ctrl+N |
| Buscar | Ctrl+K o Ctrl+F |
| Tus modelos, Todas las comprobaciones, Colecciones de preguntas, Programación, Marketplace | De Ctrl+1 a Ctrl+5 |
| Abrir un archivo | Ctrl+O |
| Ajustes | Ctrl+, |
| Atrás y adelante | Alt+Izquierda y Alt+Derecha |
| Pestañas de un resultado | De 1 a 4 |
| Respuesta siguiente y anterior | Abajo o J, Arriba o K |
| Barra lateral | Ctrl+B |
| Tamaño del texto | Ctrl+`+`, Ctrl+`-` y Ctrl+`0` |
| Ayuda del control activo | F1 |
| Lista de atajos | Ctrl+/ |

En macOS usa Comando también para ir atrás y adelante. Si no hay una tecla específica para `/`, usa la combinación habitual. En un teclado español, Ctrl+Mayús+7 abre la lista de atajos.

### Reconstruir índice

Modelshot vuelve a leer los archivos de comprobaciones para reconstruir la lista sin modificarlos.

Reconstruye el índice si falta una comprobación o aparece el mensaje **El índice no está disponible. Se leen directamente los archivos locales.** Solo aparecen los archivos `.modelshot` que están directamente en `snapshots`.

En la terminal: `modelshot history --rebuild`.

## Archivos y privacidad

### Carpeta de datos

Modelshot guarda aquí las comprobaciones, las colecciones de preguntas y los ajustes. La carpeta se conserva al desinstalar la aplicación.

| Sistema | Ubicación |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, o dentro de `XDG_DATA_HOME` |

| Nombre | Contenido |
| --- | --- |
| `snapshots` | Un archivo por comprobación |
| `benchmarks` | Tu biblioteca |
| `exports` | Informes, imágenes y hojas de respuestas |
| `examples`, `recovered` | Ejemplos simulados y archivos de comprobaciones recuperadas |
| `marketplace` | Lista guardada y sesión |
| `preferences.json`, `saved.json`, `interface.json` | Valores predeterminados, modelos y perfiles guardados, y ajustes de la aplicación |
| `history.sqlite3` | Índice de comprobaciones. Se puede reconstruir. |

Para usar otra carpeta, asigna una ruta absoluta a `MODELSHOT_HOME` antes de abrir Modelshot o ejecutar un comando.

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

En PowerShell, usa `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

En la terminal: `modelshot paths`.

### Copia de seguridad y traslado de datos

Cierra Modelshot antes de copiar la carpeta de datos. No se crean copias de seguridad automáticas.

En el otro ordenador, instala la misma versión de Modelshot o una más reciente. Abre la aplicación una vez, ciérrala y copia los archivos en su carpeta de datos.

- No copies `marketplace`. El archivo de sesión da acceso a tu cuenta. Omite también `history.sqlite3`, ya que el índice se reconstruye.
- Las claves de API guardadas están en el almacén de contraseñas del sistema. Introdúcelas de nuevo en el otro ordenador.
- Mantén la carpeta en un disco local. Algunas unidades de red no admiten los bloqueos de archivos que necesita una comprobación.

> La copia no está cifrada. Cualquier persona con acceso a ella puede leer las preguntas y las respuestas.

En la terminal: `modelshot verify FILE` verifica una comprobación copiada.

### Información privada

Modelshot no recopila datos de uso. Los datos se guardan en este ordenador. La tabla indica qué se envía en cada conexión.

| Acción | Qué se envía |
| --- | --- |
| Comprobación en la nube | El proveedor recibe las preguntas, el prompt del sistema, los ajustes y la clave de API. |
| Consulta de costes en OpenRouter | Si falta el coste y la respuesta incluye un ID de solicitud, Modelshot envía ese ID y la clave de API a OpenRouter. |
| Servidor local | Preguntas, prompt del sistema y ajustes. El servidor puede reenviarlos. |
| **Cargar modelos** | Solicitud de la lista de modelos, con la clave si el proveedor está en la nube |
| [Modelo juez](#ai-judge) | Pregunta, criterios, respuesta esperada y respuesta que se va a evaluar |
| **Marketplace** | Solicitudes de listas y archivos, publicaciones, valoraciones y avisos. |

Las comprobaciones, los informes y las colecciones de preguntas son archivos sin cifrar. Una comprobación contiene las preguntas, las respuestas, el prompt del sistema, los ajustes y los costes. Solo un [informe agregado](#export-a-report) los omite.

Modelshot bloquea el envío y el guardado de textos que contengan alguna de tus claves de API y descarta las respuestas en las que las detecta. Solo reconoce claves completas. Revoca cualquier clave que pueda haberse expuesto.

Comunica las vulnerabilidades en privado desde la [página de seguridad](https://github.com/occarjlg6/modelshot/security).

### Preferencias dañadas

Si un archivo de ajustes no se puede leer, Modelshot usa los valores predeterminados. Las comprobaciones se conservan.

Para `preferences.json`, selecciona **Conservar archivo antiguo y restablecer valores**. Para `saved.json`, selecciona **Detalles** › **Conservar archivo antiguo y empezar de cero**. En ambos casos, se conserva el original en una subcarpeta de la [carpeta de datos](#data-folder), donde puedes abrirlo con un editor de texto. Si `interface.json` está dañado, se sustituye sin previo aviso.

En la terminal: `modelshot config --reset` y `modelshot saved reset`.

## Línea de comandos

### Conceptos básicos de la línea de comandos

El comando modelshot hace las mismas preguntas y lee los mismos archivos que la aplicación. No necesita un escritorio gráfico.

Usa las palabras de los archivos: un `snapshot` es una comprobación, un `benchmark` es una colección de preguntas y el `baseline` es la comprobación anterior.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` describe las opciones de cada comando. También puedes consultarlas en la [referencia de comandos](https://modelshot.dev/docs/command-line/reference/), en inglés.

**Nombres de comprobaciones.** Para `SNAPSHOT`, usa una ruta, un prefijo único del ID de al menos cuatro caracteres, `latest` o `baseline`. Si hay un archivo con ese nombre en el directorio actual, tiene prioridad.

**Permiso.** Las comprobaciones en la nube requieren `--allow-remote` y comienzan sin pedir confirmación. Usa `--dry-run` para revisar las solicitudes antes de enviarlas.

**Archivos.** Los archivos existentes nunca se sobrescriben. Sin `--out`, las comprobaciones se guardan en la [carpeta de datos](#data-folder).

**Códigos de salida**

| Código | Significado |
| --- | --- |
| 0 | El comando se ha completado correctamente. En una comprobación basta con recibir una respuesta completa. |
| 1 | Ha fallado el comando o una de las verificaciones solicitadas. |
| 2 | Argumentos no válidos. |
| 130 | Se ha interrumpido el proceso con Ctrl+C o se ha cerrado el programa que leía la salida. |

Los resultados se escriben en la salida estándar y los mensajes de error y de progreso, en la salida de error estándar.

**Variables de entorno**

| Variable | Uso |
| --- | --- |
| `MODELSHOT_HOME` | Ruta completa de la [carpeta de datos](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Carpeta o dirección `https` de otro [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [Claves de API](#api-key) |

### Comandos de configuración

Preparan la carpeta de datos, definen los valores predeterminados de las comprobaciones nuevas y muestran el manual.

| Comando | Uso |
| --- | --- |
| `init` | Crea la carpeta de datos y muestra su ruta |
| `paths` | Enumera las rutas de los archivos. Con `--only snapshots` muestra solo la carpeta de comprobaciones. |
| `config` | Muestra o cambia los [valores predeterminados](#save-defaults). `--reset` los restablece. |
| `demo` | Crea y compara dos comprobaciones simuladas |
| `manual` | Muestra una sección, busca en el manual o lo guarda con `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Comandos para comprobar y repetir

Comprueba un modelo una vez, repite una comprobación o repítela de forma programada.

| Comando | Uso |
| --- | --- |
| `snapshot` | Hace las preguntas y guarda las respuestas |
| `recheck SNAPSHOT` | Las hace otra vez y muestra la comparación |
| `watch SNAPSHOT` | Las repite a intervalos regulares mientras la terminal siga abierta |
| `prepare` | Crea una hoja de respuestas para la [importación manual](#manual-import) |
| `import` | Califica las respuestas de una hoja ya rellenada |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` permite enviar las preguntas a un proveedor en la nube, que puede facturarlas. En `watch` cubre todas las comprobaciones.

`recheck` y `watch` heredan los ajustes y límites de la comprobación. `--unset NAME` elimina un valor heredado. Si cambias de proveedor, indica `--model`. En ese caso se omite el prompt del sistema salvo que añadas `--keep-system-prompt`.

`watch` necesita `--runs` con un proveedor en la nube. Termina tras la última comprobación, al llegar a `--stop-at` o si falla una comprobación.

`prepare --baseline SNAPSHOT` reutiliza las preguntas repetidas de la comprobación y selecciona otras nuevas si las hay. Conserva el archivo `.private.json` junto a la hoja.

### Comandos para ver resultados

Consulta, compara, busca y verifica comprobaciones sin conexión y sin modificar los archivos.

| Comando | Uso |
| --- | --- |
| `inspect SNAPSHOT` | Ajustes, puntuaciones y respuestas |
| `compare BASELINE LATEST` | Muestra los cambios y el resultado de la prueba exacta |
| `find` | Busca en preguntas y respuestas |
| `verify` | Comprueba la suma de verificación, las preguntas y las calificaciones automáticas |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

Con comprobaciones del formato actual, `compare --fail-on-regression` devuelve 1 si la [prueba exacta](#interpreting-score-changes) detecta una bajada: p es igual o inferior a 0,05 y son más las respuestas que han pasado de correctas a incorrectas que al revés. También devuelve 1 si no es posible hacer la prueba: hay varios intentos por pregunta, menos de seis preguntas repetidas comparables, la misma comprobación dos veces o una copia que solo difiere en las calificaciones. Una puntuación más baja no basta. Sin esta opción, una comparación correcta devuelve 0 aunque baje la puntuación.

`--threshold` marca los cambios de puntuación que alcanzan ese tamaño. No influye en la prueba exacta ni en el código de salida. El valor predeterminado es 0,05, equivalente a 5 puntos porcentuales.

### Comandos para calificar y evaluar

Aplica las reglas automáticas a las respuestas guardadas o añade una evaluación humana o de un modelo juez. Los cambios se guardan en una comprobación nueva.

| Comando | Uso |
| --- | --- |
| `regrade` | Aplica de nuevo las reglas automáticas, sin conexión |
| `review SNAPSHOT` | Lista las respuestas pendientes de evaluación humana, abre una de ellas o la califica |
| `judge` | Envía una respuesta abierta a un [modelo juez](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Usa `--mark` una vez por criterio, en orden, o `--verdict FILE` para leerlos de un archivo JSON.

> `judge` envía la pregunta, los criterios, la respuesta esperada y la del modelo. En la nube requiere `--allow-remote` y el proveedor puede facturar la solicitud.

Si la evaluación no es válida, se conserva la calificación anterior, se guarda la respuesta del modelo juez y el comando devuelve el código de salida 1.

### Comandos de exportación e historial

Crean informes e imágenes, muestran la lista de comprobaciones y recuperan comprobaciones interrumpidas.

| Comando | Uso |
| --- | --- |
| `export SNAPSHOT` | Crea un [informe](#export-a-report) en HTML o JSON. `--redact` omite textos y nombres. |
| `share SNAPSHOT` | Crea una [imagen](#share-an-image). `--copy` la copia al portapapeles. |
| `history` | Muestra la lista de comprobaciones. `--json` incluye los ID y las rutas completas. |
| `delete MODEL` | Muestra las comprobaciones de un [modelo](#delete-a-model). `--yes` las elimina. |
| `baseline` | Elige la [comprobación anterior](#earlier-check) |
| `trend` | Muestra cómo ha variado la puntuación de una serie |
| `recover` | Guarda las respuestas de una [comprobación interrumpida](#interrupted-damaged-and-duplicate-files), sin enviar nada |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

A partir de tres comprobaciones, `trend` muestra la pendiente por comprobación, el mayor cambio entre comprobaciones consecutivas y la mayor caída desde un máximo anterior, en puntos porcentuales. Estas medidas describen la serie sin determinar si los cambios pueden atribuirse al azar.

### Comandos de benchmarks

Crea, valida y guarda colecciones de preguntas sin conexión.

| Comando | Uso |
| --- | --- |
| `benchmark list` | Muestra la biblioteca, los tamaños integrados y el ejemplo público |
| `benchmark show NAME` | Describe una colección de preguntas. `--questions` muestra las preguntas. |
| `benchmark new` | Crea una hoja, o importa una tabla con `--from FILE` |
| `benchmark edit NAME` | Crea una versión nueva a partir de otra |
| `benchmark check FILE` | Valida el archivo e indica qué hay que corregir |
| `benchmark try FILE` | Califica una respuesta de ejemplo |
| `benchmark save FILE` | Guarda una hoja en la biblioteca |
| `benchmark add FILE` | Añade a la biblioteca una colección terminada |
| `benchmark export NAME` | Crea una copia para compartir |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Cada entrada de la hoja JSON requiere `question` y `answer`. Con `"rule": "written"`, usa `criteria` y añade una respuesta de referencia si lo deseas. Si hay varias versiones, incluye `question`, `answer` y, si procede, `explanation` en cada elemento de `versions`. Los campos `topic`, `skill`, `level` e `id` son opcionales.

`NAME` selecciona la última versión. Para otra versión, usa el formato `Quiz@2`.

### Comandos del marketplace

Permiten buscar, descargar, publicar y valorar colecciones de preguntas compartidas, o mantener una lista para un equipo.

| Comando | Uso |
| --- | --- |
| `marketplace list`, `show`, `get` | Consultar la lista, leer los detalles y [descargar](#download-a-shared-question-set). No hace falta cuenta. |
| `marketplace login`, `logout`, `account` | [Iniciar sesión](#sign-in-to-a-marketplace), cerrarla y ver tu cuenta |
| `marketplace prepare`, `publish`, `withdraw` | [Publicar](#publish-a-question-set) una versión o retirarla |
| `marketplace ratings`, `rate`, `unrate` | Leer, enviar y eliminar [valoraciones](#rate-a-shared-question-set) |
| `marketplace report`, `unreport` | Enviar y eliminar un [aviso](#report-a-shared-question-set) |
| `marketplace delete-account` | Eliminar la cuenta y todas sus publicaciones |
| `marketplace accept`, `index` | Mantener un catálogo en una carpeta |
| `marketplace moderate` | Para moderadores: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` y `close-account` |

Tras preparar el archivo, ejecuta `publish` para ver el enlace y la fecha de las condiciones sin enviar nada. Repite el comando con `--accept-terms DATE` para aceptarlas y publicar.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` y `moderate hide-rating` tienen efecto inmediato e irreversible. Sin `--yes`, los comandos `withdraw`, `delete-account` y `moderate close-account` solo muestran una vista previa de la operación.

**Una lista para un equipo.** Guarda los archivos preparados en una carpeta de una unidad compartida o de un servidor web. En cada ordenador, asigna la ruta de la carpeta o su dirección `https` a `MODELSHOT_MARKETPLACE`.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Comandos de claves y modelos

Gestionan las claves, los modelos y los perfiles desde la terminal.

| Comando | Uso |
| --- | --- |
| `key list` | Indica de dónde se obtendría la clave para cada proveedor |
| `key save PROVIDER` | Guarda una clave en el [almacén de contraseñas](#remember-a-key) |
| `key check PROVIDER` | Pregunta al proveedor si acepta la clave |
| `key unlock` | Desbloquea el almacén de contraseñas |
| `key forget PROVIDER` | Borra la clave guardada. Si se ha expuesto, revócala en la web del proveedor. |
| `models --provider PROVIDER` | Muestra los modelos de un proveedor |
| `saved model` | `list`, `add`, `edit` y `delete` para los [modelos guardados](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` y `delete` para los [perfiles de ajustes](#settings-profiles) |
| `saved reset` | Conserva una copia del archivo `saved.json` dañado e inicia una lista vacía |

Con `--key-from` eliges el origen de la clave. Los valores son `auto` (variable de entorno o, si no existe, clave guardada), `env`, `saved`, `ask` (solicita la clave sin mostrarla) y `stdin`.

Evita pasar claves como argumentos. Pueden quedar registradas en el historial de la terminal.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Comandos para diseñar estudios

Estima cuántas preguntas necesitas y comprueba si la dificultad aumenta con cada nivel.

| Comando | Uso |
| --- | --- |
| `calibrate` | Agrupa las puntuaciones de las preguntas nuevas por habilidad y nivel de dificultad |
| `power` | Estima con qué frecuencia una comparación de este tamaño detectaría un cambio real |
| `sandbox` | Comprueba si Docker puede ejecutar [programas en Rust](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Con 50 preguntas, un 30 % de respuestas que cambian y 15 puntos porcentuales de diferencia entre pérdidas y mejoras, la potencia es del 40,67 %. En más de la mitad de los estudios de este tamaño, el cambio pasaría inadvertido. El cálculo supone preguntas independientes con un intento cada una.

## Solución de problemas

### La aplicación no se inicia

Abre Modelshot desde la terminal y consulta la última línea para identificar la causa.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Mensaje | Solución |
| --- | --- |
| **A graphical session is required.** | Iníciala en una sesión de escritorio o usa la [línea de comandos](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instala los paquetes que se indican a continuación. |
| **MODELSHOT_HOME must be an absolute path** | Asigna una ruta completa o elimina la variable. |
| **cannot save a file in the folder** | Comprueba los permisos y el espacio libre. |
| **winit** o **glutin** | Actualiza el controlador gráfico. En Linux, instala también los paquetes que se indican a continuación. |

En Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Windows requiere Direct3D 12. Sin tarjeta gráfica, como en algunas máquinas virtuales, la interfaz puede responder con lentitud.

Los paquetes no están firmados. Antes de abrir uno, compara la suma de verificación con la de la [página de versiones](https://github.com/occarjlg6/modelshot/releases). En un Mac, el aviso de que Apple no ha podido verificar que «Modelshot» no contenga software malicioso significa que Apple no ha revisado la aplicación. Si la suma coincide, cierra el aviso sin mover la aplicación a la papelera y elige **Abrir igualmente** en **Ajustes del Sistema › Privacidad y seguridad**. Si el sistema indica que la aplicación está dañada o que dañará el ordenador, elimínala.

### La comprobación no empieza

El mensaje que aparece debajo del botón o en la terminal indica qué falta. No se ha enviado ninguna pregunta.

| Mensaje | Solución |
| --- | --- |
| **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** | Desactiva la autenticación por clave en el servidor local. |
| **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.** | Si usas un proxy, asigna su dirección a `HTTPS_PROXY`, por ejemplo, `http://proxy.example:8080`. No se admiten scripts de configuración de proxy. |
| **Los archivos de este disco no se pueden bloquear, así que dos programas podrían cambiar el mismo a la vez.** | Mueve la [carpeta de datos](#data-folder) a un disco local. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | Quita la clave de API de la pregunta, del nombre o del prompt del sistema. |
| **La comprobación anterior y el modelo deben ser los dos reales o los dos simulados.** | Elige otro modelo u otra [comprobación anterior](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Corrige o elimina la variable. Un valor no válido impide usar otra clave. |
| **remote access requires explicit --allow-remote** | Añade `--allow-remote` para autorizar el envío de solicitudes y los posibles cargos. |
| **a simulation sends no requests** | Elige un modelo real o quita el ajuste. |

Si no se puede guardar una clave, consulta [Guardar una clave](#remember-a-key).

### Las solicitudes fallan

Las preguntas cuya solicitud ha fallado quedan sin calificar. Abre la respuesta para consultar el estado y, si está disponible, el código HTTP.

| Código o estado | Causa y solución |
| --- | --- |
| HTTP 400 | El modelo no admite un ajuste o su nombre es incorrecto. Comprueba el [identificador](#model-identifier) y deja en blanco [temperatura](#temperature), [top p](#top-p) y [esfuerzo de razonamiento](#reasoning-effort). |
| HTTP 401 o 403 | La clave es incorrecta, está revocada o no tiene acceso al modelo. Un servidor local debe aceptar solicitudes sin clave. |
| HTTP 404 | El modelo o la dirección no existen. |
| HTTP 429, **Límite del proveedor** | La cuota está agotada o el límite dura más de [cinco minutos](#check-progress). Comprueba la cuota y el saldo de tu cuenta, o inténtalo más tarde. |
| HTTP 5xx | Error del proveedor. Inténtalo más tarde o consulta el registro del servidor local. |
| **Tiempo agotado** | Aumenta el [Tiempo de espera](#timeout). |
| **Error de conexión** | Comprueba la conexión o verifica que el servidor local esté en marcha y coincida con la [dirección del servidor](#server-address). |
| **Cortada** | Aumenta el [Límite de tokens de salida](#output-token-cap). Si se ha agotado el contexto del modelo, elige otro con una ventana de contexto mayor. Calcula hasta 12.000 tokens para **Rápido** y 40.000 para los demás tamaños y para el nivel 3. |
| **Descartada** | La respuesta contenía tu clave. Revócala, crea otra y revisa el servidor. |

La comprobación se detiene tras tres fallos consecutivos del mismo tipo o de inmediato si el proveedor rechaza la clave. Las respuestas recibidas se conservan. Tras resolver el problema, [vuelve a comprobar](#check-again) o empieza otra comprobación.

> Las solicitudes interrumpidas o con el tiempo agotado pueden haberse facturado. Consulta tu cuenta antes de repetir la comprobación.

### El archivo no se abre

El archivo no se ha podido leer o no ha superado la verificación. Modelshot no lo modifica ni puede repararlo.

| Mensaje | Causa y solución |
| --- | --- |
| **El SHA-256 de la comprobación no coincide.** | El contenido ha cambiado desde que se guardó el archivo. Vuelve a copiar el original. |
| **El archivo no es una comprobación de Modelshot o está dañado.** | Es otro tipo de archivo o una copia incompleta. |
| **Este archivo es de una versión más reciente de Modelshot. Actualiza Modelshot.** | Instala la versión actual. |
| **Datos guardados, casos de comprobación, configuración o puntuación incoherentes.** | Los datos del archivo son incoherentes. Descarta las puntuaciones. |
| **Las preguntas guardadas no coinciden con las del generador.** | Las preguntas no corresponden a la semilla. Descarta las puntuaciones. |
| **Error al leer o escribir la comprobación** | Comprueba el disco y los permisos de acceso. El mensaje indica la causa. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | El archivo contiene una de tus claves de API. Revócala en la web del proveedor. |

Conserva el archivo `.private.json` junto a la hoja de respuestas y con su nombre original. Si una entrada no coincide, restaura la pregunta y su posición original.
