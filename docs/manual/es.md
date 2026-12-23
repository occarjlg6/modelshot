# Manual de Modelshot

Pulsa F1 o haz clic en un signo de interrogación de la aplicación para abrir la sección de ese control. Los atajos se indican con Ctrl. En macOS, usa Comando.

## Introducción

### Descripción general

Modelshot ejecuta un benchmark con un modelo de lenguaje y guarda las preguntas, las respuestas y las puntuaciones en una instantánea. Al volver a comprobarla se ve si la puntuación cambia con el tiempo.

Cada ejecución tiene dos grupos de preguntas. Las **Repetidas** son idénticas en todas las comprobaciones, así que cada respuesta se compara con una anterior. Las **Nuevas** cambian en cada ejecución. Los benchmarks con preguntas fijas solo tienen repetidas.

Una puntuación más baja no demuestra que el modelo haya cambiado. También influyen el muestreo, los ajustes y las respuestas que faltan. Consulta [Cómo interpretar los cambios de puntuación](#interpreting-score-changes).

Las instantáneas se quedan en este ordenador. Las preguntas solo salen de él si usas un modelo en la nube o un servidor local que las reenvíe. Consulta [Datos enviados a los proveedores](#data-sent-to-providers).

### Inicio rápido

Compara dos instantáneas simuladas. El ejemplo funciona sin conexión, sin cuenta y sin clave de API.

1. Selecciona **Nueva instantánea**. Deja **Simulación**, **Todas correctas** y **Rápido**.
2. Selecciona **Crear instantánea**.
3. Selecciona **Volver a comprobar** y después **Cambiar modelo**. Elige **Algunas incorrectas** y selecciona **Crear instantánea**.
4. Selecciona **Ver 2 respuestas con cambios** para comparar cada respuesta con la anterior.

Las dos puntuaciones bajan del 100,0 % al 66,7 %. La prueba exacta da **No concluyente**, porque perder dos respuestas de seis puede deberse al azar.

Para probar un modelo real, elige un [proveedor](#provider) y [revisa las solicitudes](#review-requests). Las ejecuciones en la nube pueden facturarse.

En la terminal: `modelshot demo`.

### Visita guiada

Ocho pasos por una comparación simulada. La visita no envía ninguna solicitud.

Iníciala desde la página de bienvenida, desde **Herramientas** o desde la [página de ajustes](#settings-page). Avanza con las teclas de flecha y sal con Esc. Al terminar recuperas la instantánea abierta, el formulario y la [referencia](#baseline).

Los dos archivos de ejemplo se guardan en `examples`, dentro de la [carpeta de datos](#data-folder), y no aparecen en tu lista de instantáneas.

En la terminal: `modelshot demo` crea el mismo ejemplo.

### Primeros pasos

Lista de tareas de la página de instantáneas: visita guiada, primera instantánea, primera comprobación y primer benchmark propio.

Desaparece al completar las cuatro o al guardar la sexta instantánea. **Ocultar** la quita antes. Para recuperarla, activa **Primeros pasos** en la [página de ajustes](#settings-page).

En la terminal: `modelshot snapshot`, `modelshot recheck latest` y `modelshot benchmark new --out quiz.json`.

### Interfaz de Modelshot

La barra lateral da acceso a todas las páginas y muestra las últimas instantáneas. Un marcador señala la referencia.

- **Programación** muestra **Activa** mientras hay una programación en espera, y un recuento como **3/12** durante una ejecución.
- En ventanas estrechas, la [barra lateral](#sidebar) se reduce a iconos. Pasa el puntero sobre un icono para ver su nombre.
- Durante una ejecución iniciada por ti solo están disponibles el manual y el botón de contraer. Las ejecuciones programadas no bloquean la aplicación.
- Al guardar un archivo, **Mostrar en su carpeta** abre su ubicación.

En la terminal: `modelshot --help` muestra los comandos. La aplicación y la terminal usan los mismos archivos.

### Atrás y adelante

Recorre las últimas 50 páginas, instantáneas, pestañas y secciones del manual de la sesión. Conserva los formularios y los filtros.

Usa las flechas situadas junto a Modelshot, Alt+Izquierda y Alt+Derecha, o los botones laterales del ratón. En macOS, las teclas son Comando+Izquierda y Comando+Derecha. En un campo de texto mueven el cursor.

Volver atrás nunca inicia una ejecución ni recupera una autorización. La navegación se desactiva durante una ejecución iniciada por ti y mientras haya un diálogo abierto.

### Búsqueda

Busca páginas, ajustes, instantáneas, modelos, benchmarks, secciones del manual y respuestas de la instantánea abierta. Funciona sin conexión.

Pulsa Ctrl+K o Ctrl+F, escribe parte del nombre y pulsa Intro. Al elegir un ajuste, se muestra sin modificarlo. Al elegir una acción, se ejecuta, pero la búsqueda nunca envía preguntas ni autoriza una ejecución.

Las respuestas solo se buscan en la instantánea abierta, a partir de dos letras y con un máximo de 50 resultados.

En la terminal: `modelshot find SNAPSHOT WORDS` busca respuestas, `modelshot history --search WORDS` busca instantáneas y `modelshot manual WORDS` busca en la ayuda.

### Ayuda contextual

Abre el manual en la sección de un control, sin activar el control.

- Pasa el puntero sobre un signo de interrogación para leer un resumen, o haz clic en él para abrir la sección.
- Mantén pulsada la tecla Ctrl para resaltar los controles que tienen ayuda y haz clic en uno.
- Pulsa F1 para ver la ayuda del control activo o de la página actual.

El manual se abre junto a la página, o sobre ella si la ventana mide menos de unos 1160 puntos de ancho. **Leer manual completo** lo muestra como página y **Guardar como PDF…** lo exporta.

En la terminal: `modelshot manual WORDS`, o `--help` después de cualquier comando.

### Cerrar Modelshot

Modelshot pide confirmación si al cerrarlo se pierde una ejecución, una programación o texto sin guardar.

Durante una ejecución, espera a la solicitud en curso y guarda su respuesta. **Cerrar ahora** cierra de inmediato. Las respuestas recibidas antes se pueden [recuperar](#interrupted-damaged-and-duplicate-files) en el siguiente inicio.

> Una solicitud ya enviada a un proveedor en la nube puede completarse y facturarse igualmente.

Al cerrar termina la [programación](#schedule) y se borran de la memoria las [claves de API](#api-key) sin guardar. Los datos del formulario de una instantánea solo se conservan con [Guardar como predeterminado](#save-defaults).

En macOS, Comando+Q y el cierre de sesión cierran la aplicación sin pedir confirmación. En el siguiente inicio se recupera un benchmark sin guardar, pero no las evaluaciones, las valoraciones ni los avisos.

En la terminal: Ctrl+C una vez termina la solicitud en curso y guarda las respuestas. Dos veces sale de inmediato.

### Glosario

Términos con un significado propio en Modelshot.

| Término | Significado |
| --- | --- |
| Instantánea | Una ejecución guardada: preguntas, respuestas, ajustes y calificaciones |
| [Referencia](#baseline) | La instantánea fijada con la que se comparan las demás |
| [Comprobación](#recheck) | Una nueva ejecución con las preguntas repetidas de una instantánea guardada |
| [Repetidas](#replay-score) | Preguntas que se repiten palabra por palabra en cada comprobación |
| [Nuevas](#fresh-score) | Preguntas que se generan o eligen de nuevo en cada ejecución |
| Puntuación máxima | Todos los puntos de una pregunta |
| [Cobertura](#graded-coverage) | Proporción de las respuestas previstas que tienen calificación |
| [Solo formato](#format-only-answers) | Contenido correcto en un formato incorrecto. Cuenta como error. |
| [Prueba exacta, p](#interpreting-score-changes) | Probabilidad de un reparto al menos así de desigual si las mejoras y las pérdidas fueran igual de probables |
| [Intento](#attempts-per-task) | Una respuesta a una pregunta |
| [Modelo juez](#ai-judge) | Un modelo que califica respuestas abiertas |
| [Volver a calificar](#regrade-offline) | Aplicar de nuevo las reglas automáticas a las respuestas guardadas |
| [Semilla](#seed) | Número que determina las preguntas generadas |
| [Variante de una pregunta](#question-versions) | Una de las versiones de un mismo problema |

## Instantáneas guardadas

### Página de instantáneas

Muestra las instantáneas guardadas con las puntuaciones de las repetidas y de las nuevas. Primero aparece la referencia y después las más recientes.

- Una puntuación con una etiqueta como **4/6 calificadas** está incompleta y solo incluye las respuestas calificadas. Un guion indica que no hay preguntas de ese grupo.
- El marcador fija una [referencia](#baseline). Las demás filas ofrecen entonces **Comparar con la referencia**.
- El icono de carpeta [abre un archivo](#open-a-snapshot-file) de otra carpeta.

Para eliminar una instantánea, borra su archivo. En **Detalles** encontrarás la ruta, junto a **Archivo**. Modelshot no puede restaurar archivos borrados.

En la terminal: `modelshot history` muestra la lista de instantáneas y `modelshot inspect SNAPSHOT` muestra una.

### Abrir un archivo de instantánea

Abre una instantánea de cualquier carpeta. Primero se verifica el archivo, que nunca se modifica.

Pulsa Ctrl+O, arrastra el archivo a la ventana o pasa su ruta a `modelshot-desktop`. En Linux con Wayland no se pueden arrastrar archivos. El límite es de 64 MiB.

Los archivos abiertos no se añaden a la lista. Para añadir uno, cópialo en `snapshots`, dentro de la [carpeta de datos](#data-folder).

La verificación detecta cambios en el contenido y vuelve a calcular las calificaciones automáticas. No demuestra quién creó el archivo ni que las respuestas sean de un modelo. Consulta [El archivo no se abre](#a-file-does-not-open).

En la terminal: `modelshot inspect FILE`.

### Historial de puntuaciones

Representa las puntuaciones de las repetidas y de las nuevas a lo largo del tiempo. Requiere al menos dos instantáneas completas y comparables.

Una serie comparte proveedor, modelo, ajustes, benchmark, intentos y reglas de calificación. Cambiar el tiempo de espera o el máximo de solicitudes inicia otra serie. Se excluyen las instantáneas parciales, recuperadas, evaluadas o calificadas de nuevo.

Los puntos siguen el orden de las ejecuciones con separación uniforme, sin reflejar el tiempo transcurrido. Selecciona un punto para abrir su instantánea.

En la terminal: `modelshot trend`, o `modelshot trend SNAPSHOT` para otra serie.

### Referencia

La instantánea con la que se comparan las demás y la opción predeterminada de las programaciones nuevas. Fijarla no modifica el archivo.

Selecciona el marcador en **Instantáneas** o encima de una instantánea abierta. Al [volver a comprobar](#recheck) una instantánea, esta queda fijada. Una programación activa conserva la referencia con la que empezó.

- Una referencia parcial puede sesgar todas las comparaciones. Es preferible una completa.
- Un archivo de fuera de la carpeta de datos solo queda fijado hasta que cierres Modelshot.
- Si el archivo se mueve, se modifica o se borra, deja de haber referencia.

En la terminal: `modelshot baseline SNAPSHOT` la fija, `modelshot baseline` la muestra y `modelshot baseline --clear` deja de fijarla.

### Etiquetas «Simulada» y «Parcial»

Las etiquetas junto al nombre del modelo indican el origen de las respuestas y si falta alguna calificación.

| Etiqueta | Significado |
| --- | --- |
| **Simulada** | Respuestas preparadas, no de un modelo real. No se puede comparar con ejecuciones reales. |
| **Parcial** | Falta la calificación de al menos una respuesta prevista. La puntuación cubre las demás y puede estar sesgada en cualquier sentido. |
| **Recuperada** | Procede de una ejecución interrumpida y todas sus respuestas están calificadas. |

Para ver lo que falta, abre **Respuestas** y selecciona **Sin calificar**. Modelshot no puede repetir solo esas preguntas. Corrige la causa y crea una instantánea nueva.

En la terminal: las etiquetas son `SIMULATED` y `PARTIAL`.

### Ejecuciones interrumpidas y archivos dañados o duplicados

La página de instantáneas avisa de las ejecuciones sin terminar, los archivos que no superan la verificación y las copias de una misma instantánea.

- **Se ha interrumpido una ejecución**: las respuestas recibidas están en un archivo `.pending`. **Recuperar sin conexión** las convierte en una instantánea sin enviar nada. Es posible que se haya facturado la primera solicitud sin respuesta.
- **Instantánea no válida**: el archivo está dañado, se ha editado, supera los 64 MiB o procede de una versión más reciente. Sigue en el disco, pero no en la lista. [Ábrelo](#a-file-does-not-open) para ver el error exacto.
- **Archivos duplicados, contados una sola vez**: abre la fila para ver las rutas.

Si la ejecución sigue activa en otra ventana o terminal, espera a que termine o detenla allí antes de recuperarla.

En la terminal: `modelshot history` muestra estos archivos y `modelshot recover FILE` recupera una ejecución.

## Crear una instantánea

### Nueva instantánea

Ejecuta un benchmark con un modelo y guarda el resultado. De forma predeterminada usa una simulación, sin conexión y gratuita.

1. Elige un [proveedor](#provider) y un [modelo](#model-identifier).
2. Elige un [benchmark](#benchmark-size).
3. Cambia los [ajustes avanzados](#advanced-settings) si lo necesitas.
4. Selecciona **Revisar instantánea**, comprueba los [límites](#review-requests) e inicia la ejecución. Las simulaciones empiezan directamente con **Crear instantánea**.

Para probar por primera vez un modelo en la nube, fija el [Máximo de solicitudes](#max-requests) en 2. Se envían como mucho dos solicitudes, que pueden facturarse, y la instantánea queda como **Parcial**.

Para comparar con un resultado anterior, usa [Volver a comprobar](#recheck). Una instantánea nueva hace otras preguntas.

En la terminal: `modelshot snapshot`.

### Proveedor

El servicio o programa que ejecuta el modelo. Determina adónde se envían las preguntas y quién puede facturarlas.

| Proveedor | Se ejecuta en | Requisitos |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | La nube | [Clave de API](#api-key) |
| **OpenRouter** | La nube, en servidores de otros proveedores | [Clave de API](#api-key) |
| **Ollama** | Este ordenador | El servidor en marcha y un modelo instalado |
| **Servidor local** | Este ordenador | Un servidor con una API compatible con OpenAI que acepte solicitudes sin clave |
| **Simulación** | Este ordenador | Ninguno. Las respuestas están [preparadas](#simulated-responses). |
| **Importación de respuestas** | Donde quieras | [Respuestas que recoges tú](#manual-import) |

Al cambiar de proveedor se mantienen el benchmark y los ajustes de las solicitudes, y se retira la autorización. Solo OpenRouter comunica el coste de cada solicitud.

OpenRouter se ha probado con modelos reales. Las conexiones directas con Anthropic, OpenAI y Google Gemini solo se han probado con respuestas preparadas.

En la terminal: `modelshot snapshot --provider NAME`, con `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` o `mock`.

### Clave de API

Autentica las solicitudes a un proveedor en la nube. Modelshot solo envía la clave a ese proveedor y nunca la escribe en sus propios archivos.

Para añadirla, selecciona **Obtener clave**, créala en la web del proveedor y pégala en el campo. Una suscripción a un chat puede no incluir acceso a la API. La clave permanece en memoria hasta que seleccionas **Quitar clave** o cierras Modelshot, salvo que la [guardes](#remember-a-key).

La clave también puede venir de una variable de entorno: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` u `OPENROUTER_API_KEY`. La del campo tiene prioridad. Los archivos `.env` no se leen.

**Clave lista** significa que hay una clave. **Clave aceptada** significa que el proveedor ha devuelto su lista de modelos con ella.

> No escribas una clave en ningún otro sitio. Los nombres de los modelos y los prompts del sistema se guardan en la instantánea, y no todas las claves se pueden reconocer.

En la terminal: `modelshot snapshot --key-from ask` pide la clave. Sin esa opción, se usa la variable de entorno y, si no existe, la clave guardada.

### Guardar una clave

Guarda la clave en el almacén de contraseñas del sistema operativo. Si no la guardas, se borra al cerrar Modelshot.

| Sistema | Almacén |
| --- | --- |
| Windows | Administrador de credenciales de Windows |
| Linux | GNOME Keyring, protegido con contraseña |
| macOS | No compatible. Usa una variable de entorno. |

Selecciona **Guardar esta clave de forma segura en …** debajo de la clave. En la aplicación, una clave guardada tiene prioridad sobre una variable de entorno. Desmarca la casilla para borrar la copia guardada.

> Los programas que se ejecutan con tu cuenta podrían leer el almacén. No guardes claves en una cuenta compartida.

En Linux, Modelshot comprueba que el archivo del llavero esté cifrado antes de guardar. Si el almacén está bloqueado, selecciona **Desbloquear**. Si no tiene contraseña o no está disponible, la clave solo sirve para esta sesión.

En la terminal: `modelshot key save PROVIDER`, `modelshot key list` y `modelshot key forget PROVIDER`.

### Identificador del modelo

El nombre exacto del modelo en la API del proveedor. Puede ser distinto del nombre que aparece en un chat.

- **OpenRouter** usa `VENDOR/MODEL`.
- **Google Gemini** usa el nombre sin `models/`.
- **Ollama** y **Servidor local** usan el nombre del modelo instalado.

Selecciona **Cargar modelos** para elegir uno de la [lista](#model-list). Un nombre que no esté en ella se envía tal como lo escribas. Si es incorrecto, falla con **Error del proveedor**.

Un alias puede apuntar más adelante a un modelo más reciente. La instantánea registra también el modelo y la versión que comunica el proveedor.

Longitud: de 1 a 256 bytes.

En la terminal: `modelshot snapshot --provider ollama --model llama3.2`.

### Lista de modelos

Carga los modelos del proveedor. Si es un proveedor en la nube, envía la clave, pero ninguna pregunta del benchmark.

Selecciona **Cargar modelos**, escribe para filtrar y pulsa Intro. La lista se mantiene en memoria hasta que cambies la clave o la dirección.

- **Obsoleto** y **Se retira** señalan modelos que pueden dejar de responder. Pasa el puntero por encima para ver la fecha.
- **Otros usos (imágenes, sonido, lotes)** agrupa modelos que probablemente no sirvan.
- Una clave puede permitir usar un modelo y no consultar la lista. En ese caso, escribe el identificador.

Esta consulta no cuenta para el [Máximo de solicitudes](#max-requests). Los proveedores no indican si es gratuita.

En la terminal: `modelshot models --provider PROVIDER`, con `--allow-remote` si es un proveedor en la nube.

### Modelos guardados

Modelos guardados para reutilizar su proveedor, identificador y dirección del servidor. No incluyen claves de API.

Selecciona **Guardar este modelo** debajo del identificador y **Elige un modelo guardado** encima de los proveedores. **Gestionar…** abre la lista para cambiar nombres o eliminar entradas. Las instantáneas existentes no cambian.

La lista admite hasta 200 modelos y se guarda como texto sin cifrar en `saved.json`, dentro de la [carpeta de datos](#data-folder).

En la terminal: `modelshot saved model list` y `modelshot snapshot --saved-model NAME`.

### Respuestas simuladas

Respuestas preparadas que muestran cómo funciona la puntuación sin usar ningún modelo.

| Opción | Resultado | Nombre en la terminal |
| --- | --- | --- |
| **Todas correctas** | Todas las respuestas obtienen la puntuación máxima | `mock:perfect` |
| **Algunas incorrectas** | Dos de cada seis respuestas son incorrectas | `mock:regressed` |
| **Faltan algunas** | Faltan dos de cada seis respuestas y la instantánea queda como **Parcial** | `mock:flaky` |

En la terminal: `modelshot snapshot --model mock:regressed`.

### Tamaño del benchmark

El número de preguntas. Con más preguntas se detectan cambios más pequeños, pero la ejecución tarda más y puede costar más.

| Tamaño | Repetidas y nuevas | Entrada aproximada |
| --- | --- | --- |
| **Rápido** | 6 y 6 | 14.000 tokens |
| **Estándar** | 25 y 25 | 95.000 tokens |
| **Exhaustivo** | 50 y 50 | 240.000 tokens |

**Rápido** sirve para probar la conexión. Tiene muy pocas preguntas para calcular un intervalo del 95 %, y la prueba exacta solo alcanza su umbral si las seis respuestas repetidas cambian en el mismo sentido.

Las preguntas tratan de programación, matemáticas, razonamiento, seguimiento de instrucciones y contexto, y se generan en este ordenador a partir de una [semilla](#seed).

**Propio** usa un benchmark de [tu biblioteca](#your-library) o de un archivo. Una comprobación mantiene el tamaño de la ejecución original.

En la terminal: `modelshot snapshot --preset standard`, o `--pack NAME` para un benchmark propio.

### Ajustes avanzados

Límites de las solicitudes, parámetros de generación y opciones de las preguntas. La lista depende del proveedor y del benchmark.

Las [tareas adicionales](#extra-tasks) y la [dificultad](#difficulty) solo se aplican a los benchmarks integrados. El [esfuerzo de razonamiento](#reasoning-effort) se aplica a OpenAI, OpenRouter y al servidor local. Las comprobaciones y las programaciones mantienen las preguntas, así que solo muestran los ajustes de las solicitudes.

Un borde rojo señala un valor no válido. Los decimales admiten punto o coma.

En la terminal: `modelshot snapshot --help` muestra todos los ajustes.

### Tareas adicionales

Añade a un benchmark integrado una pregunta repetida y una nueva de otro tipo.

| Tarea | El modelo debe | Quién califica |
| --- | --- | --- |
| **Texto evaluado por criterios** | Explicar una norma en texto libre | [Una persona o un modelo juez](#review-an-answer) |
| **Programa en Rust** | Escribir un programa en Rust | Pruebas en un [contenedor](#code-execution) |
| **Reparación de varios archivos** | Corregir dos errores en tres archivos | Una regla automática, sin ejecutar código |

Una respuesta que se queda sin calificar deja la instantánea como **Parcial**. Una tarea adicional calificada elimina el intervalo de las nuevas, porque forma un grupo de una sola pregunta.

En la terminal: añade `--writing`, `--code` o `--repository` a `modelshot snapshot`.

### Dificultad

Los niveles altos usan listas más largas, más reglas y documentos más extensos.

**Mixta** combina los tres niveles. Si las puntuaciones se quedan cerca del 0 % o del 100 %, elige otro nivel para que se noten los cambios. Una sola pregunta de nivel 3 puede tener 32.000 tokens de entrada. Con el nivel 3, **Rápido** tiene unos 64.000 en lugar de 14.000.

Valor predeterminado: **Mixta**. Valores: **Mixta**, 1, 2 o 3. Solo se pueden comparar instantáneas con la misma dificultad.

En la terminal: `modelshot snapshot --difficulty 2`.

### Intentos por pregunta

Hace cada pregunta varias veces, en solicitudes separadas. La puntuación de la pregunta es la media de sus intentos calificados.

Los intentos muestran cuánto varían las respuestas con los mismos ajustes. También multiplican las solicitudes: con 3 intentos, **Rápido** envía 36 en lugar de 12. La prueba exacta solo está disponible con un intento.

Valor predeterminado: 1. Rango: de 1 a 10.

En la terminal: `modelshot snapshot --repeats 3`.

### Semilla

Determina las preguntas generadas. La semilla no se envía al modelo ni hace que sus respuestas sean reproducibles.

Deja el campo vacío para tomar la semilla del reloj. La misma semilla da las mismas preguntas si coinciden el tamaño, la dificultad, las tareas adicionales y el generador de Modelshot.

En una comprobación, **Semilla de las nuevas** solo afecta a las preguntas nuevas. Si fuera a repetir preguntas anteriores, Modelshot usa otra semilla y registra las dos.

Valor predeterminado: **Automática**. Rango: números enteros de 0 a 18446744073709551615.

En la terminal: `modelshot snapshot --seed 42`.

### Perfiles de ajustes

Un conjunto de ajustes de las solicitudes, con nombre, para reutilizarlo con otros modelos.

Un perfil contiene el [Límite de tokens de salida](#output-token-cap), el [Máximo de solicitudes](#max-requests), los [Reintentos](#retries), el [Tiempo de espera](#timeout), la [Temperatura](#temperature), el [Top p](#top-p), el [Esfuerzo de razonamiento](#reasoning-effort) y, si lo incluyes, el [Prompt del sistema](#system-prompt). No contiene el modelo, el benchmark, el límite de gasto ni ninguna clave.

Selecciona **Guardar como perfil…** para guardar los ajustes actuales. Al aplicar un perfil se restablecen los ajustes que no define, salvo el prompt del sistema, y se retira la autorización.

> Si un perfil incluye instrucciones para el modelo, se envían con cada solicitud y se guardan en cada instantánea.

La aplicación y la terminal comparten hasta 200 perfiles en `saved.json`.

En la terminal: `modelshot saved profile list` y `modelshot snapshot --saved-profile NAME`.

### Dirección del servidor

La dirección de Ollama o de tu servidor local. Tiene que estar en este ordenador.

Solo se admite `http`. Valores predeterminados: `http://127.0.0.1:11434` para Ollama y `http://127.0.0.1:8080` para el servidor local. Indica otro puerto como en `http://127.0.0.1:1234`, sin una ruta como `/v1`. También sirven `localhost` y `[::1]`.

Selecciona **Cargar modelos** para probar la conexión.

En la terminal: `modelshot snapshot --endpoint URL`.

### Límite de tokens de salida

La longitud máxima de una respuesta, en tokens. Una respuesta que llega al límite queda cortada y no se califica.

Algunos proveedores cuentan como salida el razonamiento oculto. Si las respuestas salen cortadas o vacías, prueba con 4096. Un límite mayor aumenta el posible coste de cada solicitud.

Valor predeterminado: 512. Rango: de 1 a 32.768.

En la terminal: `modelshot snapshot --max-output-tokens 2048`.

### Reintentos

Repite una solicitud tras un fallo de conexión, un tiempo de espera agotado, un límite del proveedor o un error del servidor. Las respuestas incorrectas nunca se repiten.

> Cada reintento puede facturarse y cuenta para el [Máximo de solicitudes](#max-requests).

Modelshot espera 0,5, 1 y 2 segundos, o más si el proveedor lo pide. Si pide más de 30 segundos o más que el [tiempo de espera](#timeout), la ejecución se detiene. [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd) desactiva los reintentos.

Valor predeterminado: 0. Rango: de 0 a 3.

En la terminal: `modelshot snapshot --retries 2`.

### Tiempo de espera

La espera máxima de una respuesta, en segundos. Una solicitud que la supera se queda sin respuesta y sin calificar.

Auméntala para modelos de razonamiento lentos o para un modelo local que tenga que cargarse antes. El proveedor puede completar y facturar una solicitud que aquí ya ha agotado el tiempo.

Valor predeterminado: 90. Rango: de 1 a 900.

En la terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperatura

Controla cuánto varían las respuestas. Los valores bajos son más constantes, pero 0 no garantiza respuestas idénticas.

Deja el campo vacío para usar el valor del proveedor. Algunos modelos rechazan este ajuste. Mantenlo igual entre instantáneas, porque puede cambiar las puntuaciones.

Valor predeterminado: no se envía. Rango: de 0 a 2, o de 0 a 1 en Anthropic.

En la terminal: `modelshot snapshot --temperature 0`.

### Top p

Limita el muestreo a los tokens más probables cuyas probabilidades suman este valor.

Deja el campo vacío para usar el valor del proveedor. Algunos modelos rechazan este ajuste o su combinación con la [Temperatura](#temperature).

Valor predeterminado: no se envía. Rango: de 0 a 1.

En la terminal: `modelshot snapshot --top-p 0.9`.

### Esfuerzo de razonamiento

Cuánto razona un modelo de razonamiento antes de responder. Los niveles altos tardan más y pueden consumir más tokens facturables.

Solo se envía a OpenAI, OpenRouter y al servidor local. Un modelo puede rechazar un nivel o ignorarlo sin avisar. Si las respuestas salen cortadas, aumenta el [Límite de tokens de salida](#output-token-cap).

Valor predeterminado: no se envía. Valores: **minimal**, **low**, **medium**, **high** y **xhigh**.

En la terminal: `modelshot snapshot --reasoning-effort low`.

### Prompt del sistema

Define las instrucciones que se envían antes de cada pregunta. Usa las de tu aplicación para probar el modelo en las mismas condiciones.

Las instrucciones pueden cambiar las puntuaciones. Un prompt como «explica siempre tu respuesta» choca con las preguntas que solo piden un número. Además, añade tokens de entrada a cada solicitud.

> El prompt se guarda íntegro en la instantánea. No incluyas claves ni datos privados.

Al cambiar de proveedor, este ajuste no se envía hasta que selecciones **Enviarlo aquí también**.

Valor predeterminado: vacío. Límite: 16 KiB.

En la terminal: `modelshot snapshot --system TEXT` o `--system-file FILE`.

### Guardar como predeterminado

Guarda las opciones actuales como valores predeterminados de las instantáneas nuevas, en la aplicación y en la terminal.

Se guardan el proveedor, el modelo, la dirección del servidor, el tamaño del benchmark, las tareas adicionales, los intentos y el límite de tokens de salida.

No se guardan los demás ajustes, las claves de API ni las autorizaciones. Para esos ajustes, usa un [perfil](#settings-profiles).

En la terminal: `modelshot config --provider PROVIDER --model MODEL` los guarda y `modelshot config` los muestra.

### Preguntas de una ejecución

Cada solicitud contiene una sola pregunta, sin las respuestas anteriores. Primero se envían las repetidas y después las nuevas.

| Habilidad | Tarea |
| --- | --- |
| **Iteradores de Rust** | Indicar la salida de un programa |
| **Razonamiento con enteros** | Calcular un número |
| **Precedencia** | Ordenar letras a partir de pistas |
| **Restricciones de JSON** | Devolver una lista filtrada y ordenada en JSON |
| **Búsqueda en dos pasos** | Encontrar un valor a través de dos tablas |
| **Normativa ficticia** | Aplicar reglas inventadas a un caso |

**Revisar preguntas** muestra los prompts exactos antes de la ejecución. Las respuestas esperadas quedan ocultas. En una programación solo se pueden ver las repetidas, porque las nuevas se eligen en cada ejecución.

En la terminal: `modelshot snapshot --dry-run --show-questions`.

### Datos enviados a los proveedores

Indica adónde van las preguntas. Los proveedores en la nube solo las reciben después de que autorices una ejecución.

| Destino | Qué ocurre |
| --- | --- |
| **Se queda en este ordenador** | Simulación. No se envía nada. |
| **Tú recoges las respuestas** | Importación de respuestas. Modelshot no envía nada. |
| **Va a un servidor de este ordenador** | Ollama o servidor local. El servidor puede reenviar las preguntas a un servicio en la nube sin que Modelshot lo sepa. |
| **Va a Anthropic** u otro proveedor | Conexión cifrada con el proveedor. OpenRouter pasa las preguntas a otro servidor. |

Una solicitud contiene el identificador del modelo, una pregunta, el prompt del sistema y los parámetros de generación. Las respuestas esperadas, las reglas de calificación y las semillas nunca se envían al modelo que se prueba. El [modelo juez](#ai-judge) sí recibe la respuesta esperada y los criterios.

Ningún servidor de Modelshot recibe preguntas, respuestas ni claves de una ejecución. Para otras conexiones, consulta [Información privada](#private-information).

En la terminal: la línea que empieza por `Goes to` en `modelshot snapshot --dry-run`.

### Ejecución de código

Ejecuta los programas en Rust que escribe el modelo para calificarlos. Cada uno se ejecuta en un contenedor de Docker sin red ni acceso a tus archivos.

> Los contenedores comparten el núcleo del sistema y no son una barrera perfecta. No actives esta opción si no aceptas ese riesgo.

Requiere Docker en este ordenador con contenedores de Linux. Modelshot no descarga la imagen. En Linux o macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

En Windows, escribe el digest justo después de `sha256:`.

Selecciona **Ejecutar los programas en Rust solo con límites de Docker verificados** antes de cada ejecución. El permiso nunca se guarda. Sin él, los programas se guardan sin calificar y no se pueden ejecutar más tarde.

Límites: 1 procesador, 768 MiB de memoria, 15 segundos para compilar y 3 segundos para ejecutar. Los errores del programa puntúan cero. Si se agota el tiempo o falla Docker, la respuesta queda sin calificar.

En la terminal: `modelshot sandbox` comprueba Docker y `modelshot snapshot --execute-code` lo permite en una ejecución.

### Importación de respuestas

Califica respuestas que recoges fuera de Modelshot, por ejemplo en un chat.

1. Elige **Importación de respuestas** y un benchmark, y selecciona **Preparar hoja de respuestas…**.
2. Envía cada `prompt` de la hoja en una conversación nueva.
3. Sustituye `null` en `answer` por la respuesta, como cadena JSON: `\n` para un salto de línea, `\"` para unas comillas y `\\` para una barra invertida.
4. Escribe un **Nombre del modelo**, selecciona **Importar respuestas…** y elige la hoja.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Conserva el archivo `.private.json` junto a la hoja. Contiene las respuestas esperadas, así que no se lo des al modelo.

Una respuesta que sigue siendo `null` queda como **Sin respuesta** y no se califica. Una cadena vacía cuenta como incorrecta. No cambies otros campos ni el orden. El límite es de 32 KiB por respuesta.

Este método no se puede programar. [Volver a comprobar](#recheck) prepara una hoja nueva.

En la terminal: `modelshot prepare --out FILE` y `modelshot import FILE --model NAME`.

## Revisar y ejecutar

### Revisar solicitudes

Muestra el máximo de solicitudes y de tokens de salida de una ejecución, y una estimación de los tokens de entrada. Todavía no se ha enviado nada.

- **Solicitudes**: preguntas × intentos × (1 + reintentos), con el [Máximo de solicitudes](#max-requests) como tope.
- **Tokens de salida**: solicitudes × [límite de tokens de salida](#output-token-cap).
- **Tokens de entrada**: estimación del plan completo con todos los reintentos. Limitar las solicitudes no la reduce.

Modelshot no conoce los precios. Para estimar el coste, multiplica los tokens de entrada y de salida por las tarifas del proveedor. En una programación, las solicitudes incluyen todas las ejecuciones y los tokens, solo una.

**Detalles de la solicitud y preguntas** muestra los ajustes que se enviarán y los prompts completos. **Sin definir** señala los ajustes que decide el proveedor, cuyos valores pueden cambiar.

En la terminal: añade `--dry-run` a `modelshot snapshot`, `modelshot recheck` o `modelshot watch`. Con `--show-questions` muestra también los prompts.

### Máximo de solicitudes

El número máximo de solicitudes de una ejecución, con los reintentos incluidos. No limita el coste.

Las preguntas que exceden el máximo quedan como **Límite de la ejecución** y la instantánea, como **Parcial**. Las repetidas se envían primero, así que un máximo bajo puede dejar fuera todas las nuevas. En una programación se aplica a cada ejecución.

Las comprobaciones y las programaciones heredan el máximo. Quítalo después de una prueba.

Valor predeterminado: vacío, el plan completo. Rango: números enteros a partir de 1.

En la terminal: `modelshot snapshot --max-requests 20`.

### Detener al llegar a este coste comunicado (USD)

Detiene la ejecución cuando los cargos comunicados por OpenRouter alcanzan este importe. La última solicitud puede superarlo.

> No es un límite garantizado. Fija un límite de gasto en tu cuenta del proveedor.

La ejecución también se detiene si falta un cargo, lo que incluye cualquier solicitud fallida, o si OpenRouter indica que se factura aparte en una cuenta vinculada. Los [reintentos](#retries) se desactivan.

En una programación, el importe cubre todas las ejecuciones juntas. Una comprobación empieza con el importe de la ejecución que repite. Si esa ejecución era programada, es el saldo que quedaba en ese momento.

Valor predeterminado: vacío, sin límite. Rango: más de 0, con un máximo de 18 decimales.

En la terminal: `modelshot snapshot --stop-at 0.50`.

### Autorizar una ejecución

Permite enviar las preguntas a un proveedor en la nube y pagar la ejecución. El permiso nunca se guarda.

Introduce una [clave de API](#api-key) y marca la casilla. En una programación, una sola autorización cubre todas las ejecuciones. Se retira si cambias un límite o la clave, o si sales de la página.

> Modelshot no puede garantizar cuánto costará una ejecución. Fija un límite de gasto en tu cuenta del proveedor antes de empezar.

Solo OpenRouter comunica el coste de cada solicitud, y puede ser incompleto. Con otros proveedores, consulta tu cuenta.

Los servidores locales y las simulaciones no necesitan autorización.

En la terminal: `--allow-remote` autoriza un `modelshot snapshot`, o toda la programación en `modelshot watch`.

### Progreso de la ejecución

Las solicitudes se envían de una en una. Puedes detener una ejecución y conservar las respuestas recibidas.

**Detener tras esta solicitud** espera a la solicitud en curso, que puede facturarse, y marca las demás como **Cancelada**.

Una ejecución se detiene sola cuando:

- tres solicitudes seguidas fallan de la misma forma, reintentos incluidos
- el proveedor rechaza la clave, o una respuesta la contiene
- el proveedor pide una espera mayor de la que admiten los [Reintentos](#retries)
- alcanza el [Máximo de solicitudes](#max-requests) o el importe de [Detener al llegar a este coste comunicado (USD)](#stop-after-reported-usd)

Cada respuesta de un modelo real se escribe en el disco al llegar, así que una ejecución interrumpida se puede [recuperar](#interrupted-damaged-and-duplicate-files).

En la terminal: Ctrl+C detiene la ejecución después de la solicitud en curso.

## Repetir y programar

### Volver a comprobar

Ejecuta de nuevo el benchmark de una instantánea y compara los dos resultados. Las preguntas repetidas son idénticas y las nuevas cambian.

1. Abre la instantánea y selecciona **Volver a comprobar**.
2. Para comparar modelos, selecciona **Cambiar modelo**. Si no, mantén el modelo y sus ajustes.
3. Comprueba los límites heredados e inicia la ejecución. Las ejecuciones en la nube necesitan una autorización nueva.

La instantánea que repites pasa a ser la [referencia](#baseline). El benchmark, la dificultad, las tareas adicionales y los intentos no cambian, porque la comparación lo exige.

Una ejecución real no se puede comparar con una simulación.

En la terminal: `modelshot recheck SNAPSHOT`.

### Programación

Repite una instantánea a intervalos fijos mientras Modelshot está abierto. Cada ejecución guarda una instantánea.

1. En **Instantánea que repetir**, elige la referencia.
2. Define el [intervalo](#interval), el [número de ejecuciones](#number-of-runs) y la [primera ejecución](#first-run).
3. Selecciona **Revisar programación**, comprueba los límites y selecciona **Iniciar programación**.

Una sola autorización cubre todas las ejecuciones. La clave se mantiene en memoria hasta que termina la programación.

> Al cerrar Modelshot termina la programación. Modelshot no puede despertar el ordenador ni impedir que entre en suspensión.

No se pueden mezclar respuestas simuladas y reales. Para programar un modelo real a partir de una referencia simulada, selecciona antes **Crear esa instantánea**. Las respuestas importadas no se pueden programar.

En la terminal: `modelshot watch SNAPSHOT --every 6h`.

### Intervalo

El tiempo entre el inicio de dos ejecuciones. Las ejecuciones nunca se solapan.

Elige un valor de la lista o escribe un número entero con su unidad: `s`, `m`, `h`, `d` o `w` (semanas), por ejemplo `90m`. Si un inicio coincide con otra ejecución, se omite. Después de una suspensión del ordenador, se inicia una ejecución atrasada y se omiten las demás.

Valor predeterminado: `24h`. Rango: de 1 segundo a 365 días.

En la terminal: `modelshot watch SNAPSHOT --every 6h`.

### Número de ejecuciones

Cuántas veces se ejecuta la programación, incluida la primera ejecución si es inmediata.

Siete ejecuciones de **Rápido** envían hasta 84 solicitudes sin reintentos. La página de revisión muestra el total.

Valor predeterminado: 7. Rango: de 1 a 100.000.

En la terminal: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### Primera ejecución

Inicia la primera ejecución de inmediato, en lugar de esperar un intervalo.

Las siguientes mantienen la hora del día en que inicias la programación.

Valor predeterminado: desactivado.

En la terminal: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Programación activa

Muestra el próximo inicio y el progreso de la programación. El resto de la aplicación sigue disponible.

La primera ejecución se compara con la referencia y cada una de las siguientes, con la anterior. Para comparar cualquiera de ellas con la referencia, ábrela y selecciona **Comparar**.

Una ejecución programada espera a que termine la que hayas iniciado tú. Solo puede haber una programación activa. **Detener programación** termina la solicitud en curso y guarda su respuesta.

La programación termina antes de tiempo si una ejecución no recibe ninguna respuesta completa, si quedan preguntas sin enviar o si el [límite de gasto](#stop-after-reported-usd) se alcanza o no se puede comprobar. Alcanzar el [Máximo de solicitudes](#max-requests) no la termina.

En la terminal: `modelshot watch` muestra el próximo inicio. Ctrl+C lo detiene.

## Resultados

### Página de resultados

Muestra una instantánea o la comparación de dos. La cabecera indica el modelo, el proveedor y la hora en UTC.

- **Resumen** (tecla 1): puntuaciones, mapa de respuestas y advertencias.
- **Respuestas** (tecla 2): cada pregunta con su respuesta y su calificación.
- **Detalles** o **Análisis** (tecla 3): ajustes y puntuaciones por grupo.

Cambia entre **Esta instantánea** y **Comparar** en la parte superior. El marcador fija la instantánea abierta como [referencia](#baseline). **Compartir** crea una [imagen](#share-an-image) y **Exportar informe**, un [archivo](#export-a-report).

En la terminal: `modelshot inspect SNAPSHOT` o `modelshot compare BASELINE LATEST`.

### Comparar dos instantáneas

Compara una instantánea con otra anterior del mismo benchmark. El modelo y los ajustes de las solicitudes pueden ser distintos.

Selecciona **Comparar** y elige las instantáneas en **Referencia** y **Última**. La referencia que elijas aquí queda fijada. Al terminar una [comprobación](#recheck), su comparación se abre sola.

Si las dos no se pueden comparar, una tabla marca con **Diferente** lo que no coincide:

| Fila | Qué debe coincidir |
| --- | --- |
| **Respuestas** | Las dos simuladas o las dos reales |
| **Benchmark** | Benchmark y versión, tamaño, dificultad y tareas adicionales |
| **Semilla de las repetidas** | La semilla de las preguntas repetidas |
| **Intentos** | Los intentos por pregunta |
| **Reglas de calificación** | La versión de las reglas de calificación |

Para obtener una pareja válida, abre la instantánea anterior y selecciona **Volver a comprobar**.

Las instantáneas del primer formato de archivo solo se pueden comparar entre sí, mediante **Exportar informe**, y no se pueden volver a comprobar.

En la terminal: `modelshot compare baseline latest`.

### Puntuación de las repetidas

La puntuación media de las preguntas que son idénticas en todas las comprobaciones. Es la que conviene seguir a lo largo del tiempo.

La puntuación de una pregunta son los puntos obtenidos entre los puntos posibles, con la media de sus intentos calificados. Todas las preguntas calificadas pesan lo mismo. Las que no tienen calificación quedan fuera, así que lee la puntuación junto con su [cobertura](#graded-coverage).

Una comparación solo usa los intentos calificados con el mismo método en las dos ejecuciones. **Todas las respuestas calificadas:** muestra la puntuación de cada ejecución por separado si es distinta.

Los cambios se expresan en puntos porcentuales (**pp**). Con seis preguntas, la puntuación baja 16,7 pp si una respuesta pierde todos sus puntos.

En la terminal: `modelshot inspect SNAPSHOT` y `modelshot compare BASELINE LATEST`.

### Puntuación de las nuevas

La puntuación media de las preguntas que cambian en cada ejecución. Indica si un cambio se mantiene más allá de las preguntas repetidas.

Las respuestas nuevas no tienen equivalente en la ejecución anterior. La comparación las agrupa por categoría, habilidad y dificultad, y pondera cada grupo por su número de preguntas previstas. Un grupo solo cuenta si tiene calificaciones en las dos ejecuciones y todas son del mismo método.

No hay prueba exacta para las nuevas. El intervalo del 95 % requiere al menos 12 preguntas calificadas en cada ejecución, al menos dos en cada grupo y ninguna pregunta común a las dos ejecuciones. **Exhaustivo** lo cumple sin tareas adicionales, y **Estándar**, solo con una [dificultad](#difficulty) fija. Tampoco hay intervalo si las puntuaciones apenas varían.

En la terminal: `modelshot compare BASELINE LATEST --fresh` muestra también las respuestas nuevas.

### Cobertura de respuestas calificadas

La proporción de las respuestas previstas que tienen calificación. Las que no la tienen no cuentan como incorrectas.

Con **4/6 calificadas** y una puntuación del 100,0 %, se desconocen dos resultados. La puntuación puede estar sesgada en cualquier sentido.

Las causas habituales son las [solicitudes fallidas](#response-statuses), las respuestas abiertas que esperan una [evaluación](#review-an-answer) y los programas que [no se ejecutaron](#code-execution).

En la terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Errores solo de formato

Cuenta las respuestas con el contenido correcto en un formato incorrecto. En la puntuación siguen siendo incorrectas.

Con **Texto exacto** y **Campos JSON**, Modelshot extrae la respuesta final sin tener en cuenta la esperada, por ejemplo de un texto en negrita, un bloque de código o la última línea, y después compara las dos.

- **Solo formato**: la respuesta extraída coincide.
- **Poco clara**: no se ha podido extraer una única respuesta final, como en «42 o 43».

Si el recuento aumenta entre dos ejecuciones, revisa esas respuestas antes de interpretar la bajada como una pérdida de capacidad.

En la terminal: `modelshot inspect SNAPSHOT` muestra los recuentos y `--skills` los desglosa por habilidad.

### Cómo interpretar los cambios de puntuación

La prueba exacta indica si las mejoras y las pérdidas de las repetidas pueden deberse al azar. El intervalo del 95 % estima el tamaño del cambio.

**Prueba exacta.** La prueba de McNemar cuenta las respuestas que han alcanzado o perdido la puntuación máxima. El valor p es la probabilidad de un reparto al menos así de desigual, en cualquier sentido, si las mejoras y las pérdidas fueran igual de probables.

| Resultado | Significado |
| --- | --- |
| **Poco probable si nada ha cambiado** | p es igual o inferior al **Umbral del 5 %**. |
| **No concluyente** | p lo supera. Puede que el benchmark sea demasiado pequeño para detectar el cambio. |
| **Sin datos para la prueba** | Ninguna respuesta ha alcanzado ni perdido la puntuación máxima. |
| **Sin prueba exacta** | Hay varios intentos por pregunta, ninguna respuesta comparable o una copia recalificada de la misma ejecución. |

Los repartos mínimos que alcanzan el umbral son 6 a 0, 8 a 1 y 10 a 2. Nueve pérdidas y ninguna mejora dan p = 0,0039.

**Intervalo exploratorio del 95 %.** Se calcula con 4000 remuestreos bootstrap de las preguntas repetidas e incluye las puntuaciones parciales. Si contiene el cero, el sentido del cambio es incierto. Requiere al menos 12 preguntas comparables y cierta variación entre ellas.

Lo que el resultado no indica:

- p no es la probabilidad de que nada haya cambiado, y un valor p pequeño no prueba que el modelo haya cambiado. Los ajustes y el enrutamiento también influyen en las respuestas.
- **No concluyente** no significa que nada haya cambiado.
- El umbral vale para una sola comparación. Con muchas comprobaciones, algunas quedan por debajo por azar.
- Las preguntas del mismo tipo pueden fallar juntas, y entonces los indicios parecen más sólidos de lo que son.

En la terminal: `modelshot compare BASELINE LATEST` muestra el resultado, los recuentos y p.

### Mapa de respuestas

Un marcador por respuesta, en filas por categoría. Selecciona un marcador para abrir la respuesta.

| Marcador | Significado |
| --- | --- |
| Rojo con flecha hacia abajo | **Ha bajado de puntuación** respecto a la referencia |
| Verde con flecha hacia arriba | **Ha subido de puntuación** |
| Ámbar con guion | **Ha perdido la calificación** |
| Gris con signo más | **Ahora calificada** |
| Gris con dos flechas | **Otro método de calificación**, así que las puntuaciones no se comparan |
| Verde claro con marca de verificación | **Puntuación máxima** |
| Rojo claro con aspa | **Por debajo del máximo** |
| Borde rojo con líneas | [Solo formato](#format-only-answers) |
| Borde discontinuo | **Sin calificar** |

La leyenda cuenta intentos y el resumen cuenta preguntas, así que las cifras pueden ser distintas. Con el teclado, usa Tab, las flechas e Intro.

En la terminal: `modelshot inspect SNAPSHOT --list`.

### Respuestas

Muestra las respuestas de una instantánea, o las repetidas de una comparación, con filtros por resultado.

**Con cambios** muestra las respuestas en las que ha cambiado la puntuación, la calificación o el método. **Buscar respuestas** busca en los ID, las categorías y las habilidades. Para buscar en el texto de las respuestas, usa la [búsqueda](#search).

Muévete con Arriba y Abajo, o con K y J. Arrastra el separador para cambiar el ancho de la lista.

En la terminal: `modelshot inspect SNAPSHOT --list`, con `--only below` o `--only ungraded`.

### Detalles de una respuesta

La pregunta, la respuesta esperada, la respuesta recibida y el motivo de cada punto perdido.

En una comparación, **Antes** y **Después** resaltan las diferencias. **Motivo de la puntuación** desglosa los puntos por regla. Con **Texto exacto** y **Campos JSON** separa **Contenido** de **Formato**, y **Leída como** muestra la respuesta que se ha extraído.

- **Metadatos de la respuesta**: estado, modelo comunicado, latencia, tokens y coste.
- **Pruebas y diagnóstico**: los casos de prueba de un programa y los errores del entorno aislado.
- **Original e historial de evaluaciones**: las calificaciones anteriores.

Una respuesta completa sin puntuación espera una [evaluación](#review-an-answer), o su programa no se ha [ejecutado](#code-execution).

En la terminal: `modelshot inspect SNAPSHOT --task ID`, con `--text` para ver los textos completos.

### Estados de las respuestas

Lo que ha pasado con cada solicitud. Solo se califican las respuestas completas, y las solicitudes fallidas no cuentan como incorrectas.

| Estado | Causa |
| --- | --- |
| **Completa** | Ha llegado la respuesta entera. |
| **Sin respuesta** | La hoja de respuestas no la incluía. |
| **Tiempo agotado** | No ha llegado dentro del [tiempo de espera](#timeout). |
| **Límite del proveedor** | El proveedor limita las solicitudes. |
| **Error de conexión** | Ha fallado la conexión. |
| **Error del proveedor** | El proveedor ha devuelto un error. |
| **Negativa a responder** | El proveedor ha comunicado una negativa o un filtro. |
| **Cortada** | Se ha alcanzado el [límite de tokens de salida](#output-token-cap) o el contexto del modelo. |
| **Límite de la ejecución** | Se ha alcanzado el [Máximo de solicitudes](#max-requests) o el [límite de gasto](#stop-after-reported-usd). |
| **Cancelada** | Has detenido la ejecución antes de esta pregunta. |
| **Interrumpida** | La ejecución ha terminado antes de guardar la respuesta. |
| **No enviada** | La ejecución se ha detenido tras fallos anteriores. |
| **Descartada** | La respuesta contenía tu clave de API. |
| **Sin confirmar** | El servidor no ha confirmado que la respuesta esté completa. |
| **Respuesta no válida** | La respuesta no se ha podido leer o supera los 32 KiB. |

> Una solicitud fallida puede haberse facturado, sobre todo tras **Tiempo agotado** o **Interrumpida**.

Para las soluciones, consulta [Las solicitudes fallan](#requests-fail).

En la terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Calificación

Cómo se asignan los puntos. La mayoría de las respuestas las califica una regla, y las abiertas, una persona o un modelo juez.

| Regla | Puntos |
| --- | --- |
| **Texto exacto** | 1 si coinciden todos los caracteres |
| **Campos JSON** | 1 por el conjunto de claves y 1 por cada valor correcto |
| **Respuesta corta** | 1 si coincide la respuesta final |
| **Respuesta abierta** | 1 por cada criterio que se cumple |
| **Programa en Rust** | 1 por ejecutarse correctamente y 1 por cada una de las 30 pruebas |

Las preguntas integradas de JSON y de normativa usan **Campos JSON**, y las demás, **Texto exacto**. Las reglas se detallan en [Método de calificación](#grading-method).

**Respuesta corta (BBEH v1)** es una regla antigua que se mantiene para que los benchmarks existentes sigan siendo comparables. Solo acepta una respuesta sola en la primera línea, o después de las palabras exactas `The answer is` o `The final answer is`, sin negrita.

En la terminal: `modelshot inspect SNAPSHOT --task ID` muestra los puntos por regla.

### Evaluar una respuesta

Califica una respuesta abierta o sustituye una calificación automática. La evaluación se guarda en una instantánea nueva y la original no cambia.

1. Selecciona en **Respuestas** una respuesta **Completa**.
2. Selecciona **Evaluar esta respuesta**, o **Evaluar respuesta** si ya tiene calificación.
3. Escribe tu nombre y, para cada criterio, **Cumple** o **No cumple** con un motivo.
4. Selecciona **Guardar evaluación**.

Una respuesta sin criterios recibe la puntuación máxima o cero. En una comparación, evalúa la misma pregunta en las dos ejecuciones, porque no se comparan calificaciones de métodos distintos.

> Tu nombre y tus motivos se guardan en la instantánea y aparecen en los informes completos.

En la terminal: `modelshot review SNAPSHOT` muestra las respuestas pendientes y `--task ID` abre una.

### Datos del archivo

El origen de la instantánea, el coste comunicado y la verificación del archivo.

- **Creada**: cuándo se creó, se evaluó o se volvió a calificar, en UTC.
- **Plan**: preguntas por grupo y dificultad. **6 repetidas (2/2/2)** tiene dos de cada nivel.
- **Gasto**: el coste comunicado. Si no está disponible o es incompleto, consulta tu cuenta del proveedor.
- **Tipo**: primera ejecución, comprobación, evaluación, recalificación o recuperación.
- **Integridad**: **SHA-256 verificado** significa que el contenido coincide con su suma de verificación. No indica quién creó el archivo.

En la terminal: `modelshot inspect SNAPSHOT` muestra estos datos y `modelshot verify SNAPSHOT` verifica el archivo.

### Volver a calificar sin conexión

Aplica de nuevo las reglas automáticas a las respuestas guardadas. No envía solicitudes ni ejecuta código.

Solo se guarda una instantánea nueva si cambia alguna calificación. Las evaluaciones se conservan y las respuestas que faltan siguen sin calificación.

En la terminal: `modelshot regrade SNAPSHOT`.

### Modelo juez

Un segundo modelo que califica respuestas abiertas. Se usa desde la terminal, y la aplicación muestra sus evaluaciones y su coste.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> El modelo juez recibe la pregunta, la respuesta esperada, los criterios y la respuesta. Si está en la nube, necesita `--allow-remote` y puede facturar cada solicitud.

El texto de una respuesta puede confundir al modelo juez, así que lee sus motivos en **Motivo de la puntuación**. Una evaluación que no se puede usar deja la calificación como estaba. Su coste se muestra aparte del coste de la ejecución.

En la terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Puntuación por habilidad

La puntuación y la cobertura de cada habilidad en una instantánea.

**Variación por pregunta** es la diferencia media entre el mejor y el peor intento de una pregunta. Requiere varios [intentos](#attempts-per-task).

En **Rápido**, cada fila es una sola pregunta. No saques conclusiones sobre una habilidad a partir de ella.

**Posible efecto techo · todo al máximo** y **Posible efecto suelo · todo a cero** señalan habilidades con al menos 12 preguntas en las que no se vería un cambio en uno de los sentidos.

En la terminal: `modelshot inspect SNAPSHOT --skills`.

### Modelo y configuración

Lo que se pidió al proveedor y lo que el proveedor comunicó.

**Ajustes solicitados** contiene los ajustes de la ejecución. **Sin definir** señala los ajustes que decidió el proveedor.

**Datos devueltos** contiene el modelo, la versión, el servidor y los tokens que comunicó el proveedor. Con Ollama incluye el digest y la cuantización del archivo del modelo. La **Latencia** la mide Modelshot e incluye los reintentos. **Sin comunicar** no significa cero ni desactivado.

Que los nombres y las versiones coincidan no demuestra que las dos ejecuciones usaran el mismo modelo.

En la terminal: `modelshot inspect SNAPSHOT`.

### Cambios por tipo de pregunta

Compara cada categoría de las dos instantáneas, con su cambio, su intervalo y su prueba exacta.

Una categoría solo cuenta las respuestas comparables, así que su puntuación puede diferir de la que tiene en cada ejecución. Un punto hueco no tiene intervalo. Pasa el puntero por encima para ver el motivo.

Usa p para **Repetidas, todas**. Para una sola categoría, usa el valor de la columna **Holm**, corregido por probar varias categorías a la vez. No corrige las comprobaciones repetidas.

En la terminal: `modelshot compare BASELINE LATEST --details`.

### Limitaciones de una comparación

Reúne lo que puede sesgar una comparación: calificaciones que faltan, ajustes distintos y preguntas nuevas que coinciden.

Antes de dar por bueno un cambio, revisa la cobertura, los ajustes distintos y las respuestas con cambios. Después [vuelve a comprobar](#recheck) más adelante para ver si se mantiene.

| Advertencia | Significado |
| --- | --- |
| **SIMULADA** | Respuestas preparadas, no de un modelo real. |
| **PARCIAL** | Respuestas calificadas en la referencia ya no tienen calificación. |
| **Se han excluido** | Número de respuestas que no se han podido comparar. |
| **Orden invertido** | La referencia y la última están intercambiadas. |
| **La segunda ejecución no procede directamente** | La última no es una comprobación de esta referencia. Las preguntas coinciden igualmente. |
| **Las dos instantáneas contienen las mismas respuestas** | Una es una copia recalificada o evaluada, así que no hay prueba ni intervalo. |
| **El modelo juez o su configuración no son los mismos** | Dos modelos juez pueden calificar de forma distinta la misma respuesta. |
| **Las dos ejecuciones no las ha evaluado la misma persona** | Dos personas pueden calificar de forma distinta la misma respuesta. |
| **Algunos prompts de las nuevas coinciden** | Algunas preguntas nuevas están en las dos ejecuciones, así que las nuevas no tienen intervalo. |
| **El número de operaciones de las nuevas difiere** | Ha cambiado la composición de las preguntas nuevas. Guíate por las repetidas. |
| **Las puntuaciones de las repetidas y las de las nuevas han divergido más** | La diferencia ha crecido al menos 5 puntos. Eso solo no indica que el modelo conociera las preguntas. |

**Ajustes distintos** muestra los valores de las dos ejecuciones. **Operaciones de las nuevas por nivel de dificultad** cuenta los tipos de preguntas nuevas de cada una.

En la terminal: `modelshot compare BASELINE LATEST --details`. La opción `--method` compara un solo método de calificación.

### Exportar un informe

Guarda una instantánea o una comparación como un único archivo HTML que se abre sin conexión en cualquier navegador.

| Opción | Contenido |
| --- | --- |
| **Datos completos** | Preguntas, respuestas, ajustes, costes y evaluaciones |
| **Solo datos agregados** | Puntuaciones, cobertura y advertencias, sin textos ni nombres |

> Un informe completo contiene todo lo que hay en la instantánea. Comprueba que no incluya datos privados antes de compartirlo. Las puntuaciones de un informe agregado también pueden identificar una ejecución.

**Incluir historial** añade las puntuaciones de instantáneas anteriores comparables. A partir de un informe no se puede volver a comprobar, así que conserva la instantánea.

En la terminal: `modelshot export SNAPSHOT`, con `--redact` para el informe agregado.

### Compartir una imagen

Crea un PNG del resultado, sin preguntas ni respuestas. No se sube nada.

Selecciona **Compartir** y después **Copiar imagen**, **Guardar imagen…** o **Copiar texto**. La imagen muestra las puntuaciones, el número de preguntas, el intervalo si lo hay, el modelo, los ajustes y la hora. Siempre está en inglés.

- Un resultado simulado lleva la marca **SIMULATED, NO REAL MODEL**.
- El nombre de un benchmark propio se oculta, salvo que marques **Mostrar el nombre del benchmark**.
- No aparecen la dirección del servidor, los costes ni los nombres de quienes evaluaron.

En Linux, pega la imagen antes de cerrar Modelshot.

En la terminal: `modelshot share SNAPSHOT`, con `--baseline BASELINE` para una comparación y `--copy` para el portapapeles.

## Benchmarks

### Página de benchmarks

Muestra los tamaños integrados, tu biblioteca y un ejemplo público.

Selecciona un benchmark para ver sus preguntas. **Nuevo benchmark** abre el [editor](#new-benchmark), **Importar benchmark…** abre un [archivo](#import-a-benchmark) y **Explorar el marketplace** muestra los [benchmarks compartidos](#marketplace-page).

En la terminal: `modelshot benchmark list`.

### Tu biblioteca

Los benchmarks guardados en este ordenador, con una entrada por versión.

Selecciona una entrada para previsualizarla, ejecutarla, editarla o exportarla. Para eliminarla, borra su archivo `.modelshot-pack` de `benchmarks`, dentro de la [carpeta de datos](#data-folder). Las instantáneas conservan su propia copia de las preguntas.

En la terminal: `modelshot benchmark list` y `modelshot benchmark add FILE`.

### Importar un benchmark

Abre un archivo de benchmark o una tabla de preguntas. Primero se verifica el archivo, y nunca se ejecuta código que contenga.

| Archivo | Resultado |
| --- | --- |
| `.modelshot-pack` | Abre una [vista previa](#preview-a-benchmark). **Añadir a la biblioteca** guarda una copia. Límite: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Importa las filas](#import-from-a-spreadsheet) como preguntas. Límite: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | No compatibles. Guarda antes la tabla como CSV. |

Un archivo con errores se rechaza y se indica el motivo. El mensaje **el SHA-256 del archivo de benchmark de la comunidad no coincide** significa que el archivo cambió después de guardarse, y **este benchmark necesita una versión más reciente de Modelshot.**, que tienes que actualizar Modelshot.

Una suma de verificación válida no indica quién escribió las preguntas, si las respuestas son correctas ni si puedes compartirlas.

En la terminal: `modelshot benchmark add FILE`.

### Ejemplo público

30 preguntas de razonamiento publicadas en BIG-Bench Extra Hard: aritmética en varios pasos, razonamiento espacial y orden de acontecimientos.

Son más difíciles que las integradas. Una ejecución usa entre 32.000 y 36.000 tokens de entrada. Las preguntas no cambian, así que no hay puntuación de las nuevas.

- Las preguntas se califican con [Respuesta corta (BBEH v1)](#grading). Añade un [prompt del sistema](#system-prompt) como `End your reply with one line in this form: The answer is: X` y mantenlo en todas las ejecuciones.
- Es posible que los modelos hayan visto estas preguntas durante su entrenamiento. La selección no es oficial y es pequeña, así que sus puntuaciones no son comparables con las publicadas.

Licencia: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Las preguntas espaciales incluyen texto de [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, con [licencia MIT](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Conserva los dos avisos si compartes las preguntas.

En la terminal: `modelshot snapshot --pack example`.

### Previsualizar un benchmark

Muestra las preguntas, las respuestas esperadas, los métodos de calificación y los créditos. No se envía nada.

**Usar en nueva instantánea** elige el benchmark para una ejecución y **Editar** abre una copia en el [editor](#benchmark-editor). **Fuente y verificación** muestra el origen y la suma de verificación.

Para ejecutar solo algunas preguntas, selecciona **Editar**, desmarca las demás y selecciona **Guardar como versión nueva**.

En la terminal: `modelshot benchmark show NAME --questions`.

### Exportar un benchmark

Guarda un benchmark en un archivo para llevarlo a otro ordenador. No se sube nada.

Abre la vista previa y selecciona **Compartir una copia** › **Exportar benchmark…**. La otra persona selecciona **Importar benchmark…**.

> El archivo contiene todas las preguntas y respuestas esperadas en texto sin cifrar. Comprueba que no incluya datos privados. Las preguntas que se hacen públicas pueden acabar en los datos de entrenamiento de los modelos.

En la terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Página del marketplace

Muestra benchmarks compartidos por otras personas. Consultarlos y descargarlos es gratis y no requiere cuenta.

Selecciona una fila para ver los detalles. **Descargas** representa los últimos 30 días. La valoración media requiere al menos cinco valoraciones. Ninguna de las dos indica que las respuestas sean correctas.

> El servidor `api.modelshot.dev` recibe tu dirección de red y las solicitudes de listas y archivos. Cuenta las descargas por día sin registrar quién las hace. No se envía ninguna clave de API, instantánea ni benchmark tuyo.

La lista se guarda para usarla sin conexión y se vuelve a cargar cuando tiene más de un día. **Actualizar** la carga en el momento. No se envía ninguna solicitud hasta que abres esta página.

Para usar otra lista, asigna a `MODELSHOT_MARKETPLACE` una carpeta o una dirección `https` antes de iniciar Modelshot. Consulta [Comandos del marketplace](#marketplace-commands).

En la terminal: `modelshot marketplace list`.

### Buscar un benchmark compartido

Filtra la lista por texto, idioma y tema, en este ordenador.

La búsqueda abarca el título, la descripción, el autor, los temas y las habilidades, pero no las preguntas. Tienen que coincidir todas las palabras, y los acentos no importan. La lista se puede ordenar por fecha, descargas o valoración.

En la terminal: `modelshot marketplace list --search WORDS`, con `--topic NAME`, `--language en` o `--sort recent-downloads`.

### Detalles del benchmark

El autor, la licencia, las habilidades y una pregunta de muestra de un benchmark compartido.

- **Autor** es el nombre que ha escrito quien lo publica. **Publicado por** es la cuenta de GitHub.
- **Ver todas las preguntas** las muestra con sus respuestas esperadas. Léelas antes de fiarte de una puntuación.
- **Autor anterior** indica el origen de un benchmark adaptado, cuya licencia sigue vigente.

En la terminal: `modelshot marketplace show NAME`.

### Descargar un benchmark compartido

Comprueba que el archivo coincida con la lista y lo guarda en tu biblioteca.

Selecciona **Descargar** y después **Usar en nueva instantánea**. A partir de entonces el benchmark también funciona sin conexión. Una versión nueva se guarda junto a la anterior. Solo se pueden comparar instantáneas de la misma versión.

Si el archivo no coincide con la lista, no se guarda nada. Selecciona **Actualizar** e inténtalo de nuevo. Si sigue sin coincidir, [avisa del problema](#report-a-shared-benchmark).

En la terminal: `modelshot marketplace get NAME`.

## Publicar y valorar benchmarks

### Iniciar sesión en un marketplace

Inicia sesión con GitHub para publicar y valorar benchmarks. Modelshot nunca ve tu contraseña.

1. Selecciona **Marketplace** › **Iniciar sesión** › **Continuar con GitHub**.
2. Selecciona **Copiar el código y abrir GitHub** y pega el código en `https://github.com/login/device`.
3. Autoriza **Modelshot Marketplace** y vuelve a la aplicación.

> Introduce solo un código que hayas pedido tú. Un código de otra persona le da acceso en tu nombre.

El marketplace recibe tu nombre de GitHub, el número de la cuenta y su fecha de registro. La aplicación y la terminal comparten la sesión, que dura 90 días. **Cerrar todas las sesiones** cierra todas.

En la terminal: `modelshot marketplace login` y `modelshot marketplace logout`.

### Cuenta del marketplace

Tus benchmarks publicados, tus valoraciones y tus avisos firmados, con su estado.

- **Retirar…** impide nuevas descargas de una versión. Las copias ya descargadas permanecen y el número de versión no se puede reutilizar.
- **Eliminar tu cuenta** elimina definitivamente tu nombre, tus valoraciones y tus benchmarks publicados. Los nombres de los benchmarks que fueron públicos quedan reservados. Los archivos de este ordenador no se tocan.

En la terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` y `modelshot marketplace delete-account`.

### Publicar benchmark

Hace público un benchmark, con todas sus preguntas y respuestas esperadas. Solo se envía al seleccionar el botón de publicar.

> Elimina antes los datos personales y confidenciales. Retirar una versión no borra las copias que otros hayan descargado.

1. Guarda el benchmark en [tu biblioteca](#your-library).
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

Tus primeras versiones esperan la aprobación de un moderador. Una versión publicada no se puede cambiar. Para corregirla, publica una versión superior. Límites: 1 MB por archivo, 10 MB por cuenta y 10 versiones al día.

En la terminal: `modelshot marketplace prepare` crea el archivo y `modelshot marketplace publish` lo envía.

### Valorar un benchmark compartido

De una a cinco estrellas y un comentario opcional, públicos con tu nombre de GitHub.

Tu cuenta de GitHub debe tener al menos 30 días, y no puedes valorar tu propio trabajo. Puedes cambiar o eliminar la valoración más adelante. Las valoraciones nuevas pueden tardar unos diez minutos en aparecer.

En la terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` y `modelshot marketplace ratings`.

### Avisar de un problema en un benchmark

Avisa a los moderadores de respuestas incorrectas, trabajo copiado, datos privados o contenido dañino. No hace falta cuenta.

Selecciona **Avisar de un problema**, elige un motivo e indica la pregunta. Quien publicó el benchmark no ve quién envía el aviso. Si has iniciado sesión, desmarca **Enviarlo con mi nombre de GitHub** para no incluir tu nombre. Los avisos sin nombre no se pueden eliminar después.

En la terminal: `modelshot marketplace report` y `modelshot marketplace unreport`.

### Página de moderación

Permite aprobar benchmarks nuevos y gestionar los avisos. Solo la ven los moderadores.

- **Pendiente de aprobación**: lee todas las preguntas para activar **Aprobar**. La aprobación solo cubre el archivo que has leído.
- **Avisos**: **Ocultarlo…** retira la versión y cierra sus avisos. **Cerrar avisos** la mantiene pública.
- **Cerrar cuenta…** oculta todo lo que ha publicado la cuenta y la bloquea.

> Estas decisiones no se pueden deshacer. La persona afectada ve el motivo que escribas.

En la terminal: `modelshot marketplace moderate`.

## Crear un benchmark

### Nuevo benchmark

Escribe tus propias preguntas. La opción elegida define cómo se califica la primera, y cada pregunta se puede cambiar después.

| Opción | Para |
| --- | --- |
| **Respuestas cortas** | Palabras, números u opciones, como `Paris`, `85` o `B` |
| **Respuestas abiertas** | Texto libre que califica una persona o un modelo juez |
| **Respuestas en JSON** | Varios valores a la vez |

**Pegar preguntas desde una hoja de cálculo** importa una [tabla](#import-from-a-spreadsheet). **Editar un ejemplo** abre tres preguntas terminadas.

En la terminal: `modelshot benchmark new --out quiz.json`.

### Editor de benchmarks

Permite escribir y modificar preguntas en este ordenador. Un benchmark admite hasta 50.

1. Escribe un **Nombre** con letras de la A a la Z, cifras, guiones, guiones bajos o puntos.
2. Escribe cada [pregunta con su respuesta](#question-and-answer) y elige un [Método de calificación](#grading-method).
3. Comprueba respuestas de ejemplo en [Probar una respuesta](#test-an-answer).
4. Selecciona [Guardar benchmark](#save-a-benchmark).

Todas las preguntas pesan lo mismo. Usa al menos 6 para que la [prueba exacta](#interpreting-score-changes) pueda alcanzar su umbral, y al menos 12 para obtener un intervalo del 95 %.

El borrador se mantiene al cambiar de página, pero no queda guardado hasta que lo guardes. Las preguntas sin marcar no se incluyen en la versión guardada.

En la terminal: `modelshot benchmark edit NAME --out quiz.json` y después `modelshot benchmark save quiz.json`.

### Pregunta y respuesta

El texto que se envía al modelo y la respuesta que se usa para calificar.

El modelo solo ve la pregunta y el [prompt del sistema](#system-prompt). Incluye todos los datos, la unidad, el redondeo y la forma de la respuesta.

| Incompleta | Completa |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Explicación (opcional)** aparece en los resultados debajo de la respuesta esperada.

> Cualquiera que tenga el benchmark, una instantánea o un informe completo puede leer las respuestas y las explicaciones.

Límites: 96 KiB por pregunta, 8 KiB por respuesta y 4 KiB por explicación.

En la terminal: los campos `question`, `answer` y `explanation` de la hoja. Consulta [Comandos de benchmarks](#benchmark-commands).

### Método de calificación

La regla que califica una pregunta. Cada pregunta puede tener la suya, y todas pesan lo mismo.

**Respuesta corta** localiza la respuesta final y la compara. Reconoce `The answer is: 42`, `Answer: 42`, `\boxed{42}` y sus equivalentes en español, francés, alemán, portugués e italiano. Sin una marca así, la respuesta tiene que estar sola en la primera o en la última línea, o en una frase simple como `The capital of France is Paris.`

| Esperada | Respuesta | ¿Puntúa? |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Sí |
| `Paris` | `The answer is: Paris, France` | No, sobra una palabra |
| `Velázquez` | `The answer is: Velazquez` | No, falta la tilde |
| `42` | `The answer is: 42 or 43` | No, hay dos respuestas |
| `42` | `The answer is: 42. No, wait: 41` | No, se retracta |
| `1000` | `The answer is: 1,000` | Sí |
| `0.25` | `The answer is: 1/4` | Sí, mismo valor |
| `08:30` | `The answer is: 8:30 AM` | Sí |
| `85 minutes` | `85` | No, salvo que la pregunta indique la unidad |
| `85 minutes` | `1 hour 25 minutes` | Sí, salvo que la pregunta pida minutos |
| `B` | El texto de la opción B | Sí |
| `3.10` como versión | `3.1` | No |

No importan las mayúsculas, el punto final, la negrita ni el formato de números y fechas. Si la pregunta pide una forma concreta, como `YYYY-MM-DD`, solo vale esa. En la respuesta esperada, escribe los miles sin separador y los decimales con punto.

**Pedir al modelo que termine con «The answer is: …»** añade esa instrucción a la pregunta, en inglés. Desmárcala si tu pregunta ya indica cómo terminar.

**Texto exacto** exige que coincidan todos los caracteres, incluidos mayúsculas, espacios y saltos de línea. Pide al modelo que responda solo con la respuesta.

**Campos JSON** espera un único objeto JSON, sin bloque de código ni otro texto. El conjunto correcto de claves vale un punto, y cada valor correcto, otro. `135`, `135.0` y `"135"` son valores distintos, y el orden de las claves no importa. Un objeto tiene de 1 a 12 campos.

Una respuesta de tipo **Respuesta abierta** se califica después, por una [persona](#review-an-answer) o un [modelo juez](#ai-judge). Escribe de 1 a 12 criterios que se puedan responder con sí o no, como `Names the two causes`.

En la terminal: el campo `rule` de la hoja, con `short`, `exact`, `json` o `written`.

### Probar una respuesta

Califica una respuesta de ejemplo con la regla de la pregunta. El ejemplo no se envía ni se guarda.

Prueba respuestas correctas escritas de varias formas y también otras incorrectas pero verosímiles. Si una correcta falla, precisa más la pregunta o cambia el [método de calificación](#grading-method).

No está disponible para **Respuesta abierta**. En una pregunta con variantes, prueba la **Variante 1**.

En la terminal: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Tema, nivel e ID

Etiquetas que agrupan las preguntas en los resultados. No se envían al modelo ni afectan a la calificación.

| Campo | Uso | Valor predeterminado |
| --- | --- | --- |
| **Tema** | Agrupa las puntuaciones por materia | `general` |
| **Habilidad** | Subdivide un tema | `general` |
| **Nivel** | Tu estimación: 1 fácil, 2 media, 3 difícil | 2 |
| **ID** | Identifica la pregunta en archivos y comandos | `question-1` |

En la terminal: los campos `topic`, `skill`, `level` e `id` de la hoja.

### Importar desde una hoja de cálculo

Añade preguntas desde una tabla con la pregunta en una columna y la respuesta en la siguiente.

1. Selecciona **Pegar desde una hoja de cálculo** y pega las dos columnas, o selecciona **Elegir archivo CSV…**.
2. Comprueba la vista previa y selecciona **Añadir**.

La tercera columna se guarda como explicación, sea cual sea su encabezado. No se envía al modelo, así que las opciones de respuesta tienen que formar parte de la pregunta.

- Los archivos de Excel, Numbers y OpenDocument hay que guardarlos antes como CSV en UTF-8.
- Se reconocen encabezados como `Question` y `Answer`, o `Pregunta` y `Respuesta`. Una columna con números de fila se descarta.
- Escribe entre comillas dobles las celdas que contengan un separador o un salto de línea.
- Las filas sin pregunta o sin respuesta se descartan y se indica cuántas son.

Con **Respuesta abierta**, la segunda columna contiene los criterios. Con **Campos JSON**, contiene el objeto JSON.

En la terminal: `modelshot benchmark new --from FILE`.

### Variantes de una pregunta

Varias versiones de cada pregunta, para que una comprobación también pueda hacer preguntas nuevas.

Actívalas en **Más opciones** › **Escribir variantes de cada pregunta**. Se aplica a todo el benchmark. Una variante se repite en cada ejecución y otra cambia y cuenta como [nueva](#fresh-score), así que cada ejecución envía el doble de solicitudes.

Escribe de 3 a 128 variantes de la misma dificultad que solo cambien los datos. Con tres, las dos variantes nuevas se alternan.

En la terminal: `modelshot benchmark new --rotating --out quiz.json`.

### Versión y créditos

El número de versión y el autor, la fuente, la licencia y el método de selección del benchmark.

Cada cambio guardado necesita una **Versión** nueva, y el editor propone la siguiente. Las instantáneas de versiones distintas no se pueden comparar, aunque solo cambien los créditos.

Completa los créditos antes de compartir el benchmark. Si has adaptado preguntas, cita al autor original y comprueba que la licencia lo permita.

En la terminal: los campos `version`, `author`, `source`, `license` y `selection` de la hoja.

### Guardar un benchmark

Comprueba el borrador y lo guarda en tu biblioteca como una versión nueva.

Si falta algo, el editor marca el campo y **Ir al problema** te lleva a él. Las versiones guardadas nunca se sobrescriben.

- **La coma puede indicar miles o decimales. Escribe el número sin coma, o con un punto para los decimales.** Escribe `1234` o `1.234` en lugar de `1,234`.
- **Esto no se puede calificar como respuesta corta.** Usa una sola línea o cambia el [Método de calificación](#grading-method).
- **Un benchmark admite hasta 50 preguntas. Quita algunas.** Divídelo en varios.

La comprobación se limita a la forma y no dice si tus respuestas son correctas. Corrígelas antes de empezar una serie, porque una versión nueva inicia otra.

En la terminal: `modelshot benchmark check FILE` y `modelshot benchmark save FILE`.

## Ajustes y herramientas

### Página de ajustes

Idioma, aspecto e inicio de la aplicación. Los cambios se aplican al momento y no afectan a las instantáneas ni a las solicitudes.

Los ajustes de una ejecución están en [Nueva instantánea](#new-snapshot). Para conservarlos, usa [Guardar como predeterminado](#save-defaults).

En la terminal: `modelshot config` contiene los valores predeterminados de una ejecución. Los ajustes de esta página solo se aplican a la aplicación.

### Idioma

El idioma de la aplicación y del manual. El predeterminado es el inglés, sea cual sea el idioma del sistema.

Las preguntas y las respuestas conservan el idioma en que se escribieron. Los archivos guardados, los informes y la terminal usan el inglés. Las preguntas que se envían a un modelo no cambian con este ajuste.

### Tamaño del texto

Aumenta o reduce el texto y los controles, del 80 % al 200 %. El valor predeterminado es 110 %.

Usa Ctrl con `+`, `-` o la rueda del ratón, y Ctrl+`0` para restablecerlo. **Automático** elige un tamaño según la altura de la pantalla.

### Tema

Modo claro, modo oscuro o el tema del sistema. En Linux, esta última opción siempre usa colores claros.

### Barra lateral

Muestra los nombres junto a los iconos si hay espacio, o solo los iconos. Ctrl+B alterna entre las dos opciones.

Si los nombres no vuelven a aparecer, ensancha la ventana, reduce el [Tamaño del texto](#text-size) o cierra el manual.

### Reducir movimiento

Desactiva las animaciones. Esta opción está desactivada de forma predeterminada y no sigue el ajuste del sistema.

### Página de inicio

La página que se abre al iniciar Modelshot. De forma predeterminada es la lista de instantáneas.

### Restaurar tamaño de la ventana

Abre la ventana con su último tamaño. Si está desactivado, la aplicación usa un tamaño predeterminado para la pantalla.

### Restablecer ajustes

Restablece de una vez todos los ajustes de esta página, sin pedir confirmación.

Se conservan las instantáneas, los benchmarks, las claves, la referencia, los modelos y perfiles guardados y los valores predeterminados de una ejecución.

En la terminal: `modelshot config --reset` restablece, en cambio, los valores predeterminados de una ejecución.

### Menú Herramientas

Abre archivos, inicia la visita guiada y el ejemplo sin conexión, reconstruye el índice y muestra la versión y la licencia.

**Ejecutar ejemplo sin conexión** compara dos instantáneas simuladas. Se guardan en `examples`, dentro de la [carpeta de datos](#data-folder), y se pueden borrar.

En la terminal: `modelshot demo`, `modelshot history --rebuild` y `modelshot --version`.

### Atajos de teclado

Los atajos dependen del carácter que escribe la tecla, así que funcionan con cualquier distribución de teclado. Ninguno inicia una ejecución.

| Acción | Teclas |
| --- | --- |
| Nueva instantánea | Ctrl+N |
| Buscar | Ctrl+K o Ctrl+F |
| Instantáneas, Benchmarks, Programación, Marketplace | De Ctrl+1 a Ctrl+4 |
| Abrir un archivo | Ctrl+O |
| Ajustes | Ctrl+, |
| Atrás y adelante | Alt+Izquierda y Alt+Derecha |
| Pestañas de un resultado | 1, 2 y 3 |
| Respuesta siguiente y anterior | Abajo o J, Arriba o K |
| Barra lateral | Ctrl+B |
| Tamaño del texto | Ctrl+`+`, Ctrl+`-` y Ctrl+`0` |
| Ayuda del control activo | F1 |
| Lista de atajos | Ctrl+/ |

En macOS usa Comando, también para ir atrás y adelante. Si tu teclado no tiene una tecla para `/`, escribe el carácter como siempre: en un teclado español, el último atajo es Ctrl+Mayús+7.

### Reconstruir índice

Lee de nuevo todos los archivos de instantáneas y reconstruye la lista. Los archivos no se modifican.

Úsalo si falta una instantánea en la lista o si la aplicación muestra **El índice no está disponible. Se leen directamente los archivos locales.** Solo aparecen los archivos `.modelshot` que están directamente en `snapshots`.

En la terminal: `modelshot history --rebuild`.

## Archivos y privacidad

### Carpeta de datos

Donde Modelshot guarda las instantáneas, los benchmarks y los ajustes. Desinstalar la aplicación no la borra.

| Sistema | Ubicación |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, o dentro de `XDG_DATA_HOME` |

| Nombre | Contenido |
| --- | --- |
| `snapshots` | Un archivo por instantánea |
| `benchmarks` | Tu biblioteca |
| `exports` | Informes, imágenes y hojas de respuestas |
| `examples`, `recovered` | Ejemplos simulados y archivos de ejecuciones recuperadas |
| `marketplace` | Lista guardada y sesión |
| `preferences.json`, `saved.json`, `interface.json` | Valores predeterminados, modelos y perfiles guardados, y ajustes de la aplicación |
| `history.sqlite3` | Índice de la lista, que se puede reconstruir |

Para usar otra carpeta, asigna una ruta completa a `MODELSHOT_HOME` antes de iniciar la aplicación o un comando:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

En PowerShell, usa `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

En la terminal: `modelshot paths`.

### Copia de seguridad y traslado de datos

Copia la carpeta de datos con Modelshot cerrado. No hay copia de seguridad automática.

Para cambiar de ordenador, instala la misma versión o una más reciente, iníciala una vez, ciérrala y copia los archivos en su carpeta de datos.

- No copies `marketplace`, porque su archivo de sesión da acceso a tu cuenta, ni `history.sqlite3`, que se reconstruye.
- Las claves de API guardadas están en el almacén de contraseñas del sistema. Introdúcelas de nuevo en el otro ordenador.
- Mantén la carpeta en un disco local. Algunas unidades de red no admiten los bloqueos de archivos que necesita una ejecución.

> Los archivos no están cifrados. Quien pueda leer la copia puede leer las preguntas y las respuestas.

En la terminal: `modelshot verify FILE` verifica una instantánea copiada.

### Información privada

Modelshot no recopila datos de uso. Tus datos se quedan en este ordenador, salvo en las conexiones que se indican aquí.

| Acción | Qué se envía |
| --- | --- |
| Ejecución en la nube | Preguntas, prompt del sistema, ajustes y clave, al proveedor |
| Servidor local | Preguntas, prompt del sistema y ajustes. El servidor puede reenviarlos. |
| **Cargar modelos** | Una solicitud de la lista, con la clave si es un proveedor en la nube |
| [Modelo juez](#ai-judge) | Pregunta, respuesta esperada, criterios y respuesta, al proveedor del modelo juez |
| **Marketplace** | Solicitudes de listas y archivos, y lo que publiques, valores o denuncies |

Las instantáneas, los informes y los benchmarks son archivos sin cifrar. Una instantánea contiene las preguntas, las respuestas, el prompt del sistema, los ajustes y los costes. Solo un [informe agregado](#export-a-report) los omite.

Modelshot se niega a guardar o enviar textos en los que reconoce una de tus claves de API, y descarta las respuestas que contienen una. Solo reconoce claves completas, así que revoca cualquier clave que pueda haberse expuesto.

Comunica las vulnerabilidades en privado desde la [página de seguridad](https://github.com/occarjlg6/modelshot/security).

### Preferencias dañadas

Si no se puede leer un archivo de ajustes, Modelshot lo conserva y empieza con los valores predeterminados. Las instantáneas no se ven afectadas.

Para `preferences.json`, selecciona **Conservar archivo antiguo y restablecer valores**. Para `saved.json`, selecciona **Detalles** › **Conservar archivo antiguo y empezar de cero**. El archivo antiguo pasa a una carpeta dentro de la [carpeta de datos](#data-folder), donde puedes abrirlo con un editor de texto. Un `interface.json` dañado se sustituye sin avisar.

En la terminal: `modelshot config --reset` y `modelshot saved reset`.

## Línea de comandos

### Conceptos básicos de la línea de comandos

El comando modelshot ejecuta benchmarks y lee los mismos archivos que la aplicación. No necesita un escritorio gráfico.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` explica todas las opciones de un comando. El mismo texto está en la [referencia de comandos](https://modelshot.dev/docs/command-line/reference/), en inglés.

**Nombres de instantáneas.** Donde un comando admite `SNAPSHOT`, indica un archivo, los primeros caracteres de un ID (al menos cuatro), `latest` o `baseline`.

**Permiso.** Los proveedores en la nube requieren `--allow-remote`. Los comandos no piden confirmación. Usa `--dry-run` para ver antes las solicitudes.

**Archivos.** Los archivos existentes nunca se sobrescriben. Sin `--out`, las instantáneas se guardan en la [carpeta de datos](#data-folder).

**Códigos de salida**

| Código | Significado |
| --- | --- |
| 0 | Correcto. Una ejecución se considera correcta si hay al menos una respuesta completa. |
| 1 | Ha fallado el comando o una comprobación solicitada. |
| 2 | Argumentos no válidos. |
| 130 | Detenido con Ctrl+C, o se ha cerrado el programa que leía la salida. |

Los resultados van a la salida estándar. Los errores y el progreso, a la salida de error estándar.

**Variables de entorno**

| Variable | Uso |
| --- | --- |
| `MODELSHOT_HOME` | Ruta completa de la [carpeta de datos](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Carpeta o dirección `https` de otro [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [Claves de API](#api-key) |

### Comandos de configuración

Preparan la carpeta de datos, definen los valores predeterminados de las instantáneas nuevas y muestran el manual.

| Comando | Uso |
| --- | --- |
| `init` | Crea la carpeta de datos y muestra su ruta |
| `paths` | Muestra dónde se guardan los archivos. `--only snapshots` muestra una sola ruta. |
| `config` | Muestra o cambia los [valores predeterminados](#save-defaults). `--reset` los restablece. |
| `demo` | Crea y compara dos instantáneas simuladas |
| `manual` | Muestra una sección, busca en el manual o lo guarda con `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Comandos para crear y repetir instantáneas

Ejecutan un benchmark una vez, repiten una instantánea o la repiten de forma programada.

| Comando | Uso |
| --- | --- |
| `snapshot` | Ejecuta un benchmark y guarda el resultado |
| `recheck SNAPSHOT` | Lo ejecuta de nuevo y muestra la comparación |
| `watch SNAPSHOT` | Lo repite a intervalos mientras la terminal está abierta |
| `prepare` | Crea una hoja de respuestas para la [importación manual](#manual-import) |
| `import` | Califica una hoja completada |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` permite enviar las preguntas a un proveedor en la nube, que puede facturarlas. En `watch` cubre todas las ejecuciones.

`recheck` y `watch` heredan los ajustes y los límites de la instantánea. `--unset NAME` quita uno de ellos. Si cambias de proveedor, indica también `--model`. En ese caso el prompt del sistema se descarta, salvo que añadas `--keep-system-prompt`.

`watch` necesita `--runs` con un proveedor en la nube. Termina tras la última ejecución, al alcanzar `--stop-at` o cuando falla una ejecución.

`prepare --baseline SNAPSHOT` repite las preguntas de una instantánea. Conserva el archivo `.private.json` junto a la hoja.

### Comandos para ver resultados

Muestran, comparan, buscan y verifican instantáneas. Funcionan sin conexión y no modifican nada.

| Comando | Uso |
| --- | --- |
| `inspect SNAPSHOT` | Ajustes, puntuaciones y respuestas |
| `compare BASELINE LATEST` | Qué ha cambiado, con la prueba exacta |
| `find` | Busca en preguntas y respuestas |
| `verify` | Verifica la suma, las preguntas y las calificaciones automáticas |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

En scripts, `compare --fail-on-regression` termina con el código de salida 1 si alguna pregunta repetida ha bajado de puntuación, si ninguna se puede comparar o si una instantánea es una copia recalificada de la otra. Basta una sola respuesta perdida, sean cuales sean el valor p y `--threshold`. Sin esta opción, una puntuación más baja también termina con 0.

`--threshold` define el cambio mínimo que te importa. El valor predeterminado es 0.05, es decir, 5 puntos porcentuales.

### Comandos para calificar y evaluar

Vuelven a calificar respuestas guardadas, con una regla, una persona o un modelo juez. El resultado es una instantánea nueva.

| Comando | Uso |
| --- | --- |
| `regrade` | Aplica de nuevo las reglas automáticas, sin conexión |
| `review SNAPSHOT` | Muestra las respuestas que esperan a una persona, abre una o la califica |
| `judge` | Envía una respuesta abierta a un [modelo juez](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Indica un `--mark` por criterio, en orden. `--verdict FILE` los lee de un archivo JSON.

> `judge` envía la pregunta, la respuesta esperada, los criterios y la respuesta. Un modelo juez en la nube necesita `--allow-remote` y puede facturar la solicitud.

Si la evaluación del modelo juez no se puede usar, se guarda su respuesta, se mantiene la calificación y el código de salida es 1.

### Comandos de exportación e historial

Crean informes e imágenes, muestran la lista de instantáneas y recuperan ejecuciones interrumpidas.

| Comando | Uso |
| --- | --- |
| `export SNAPSHOT` | Crea un [informe](#export-a-report) en HTML o JSON. `--redact` omite textos y nombres. |
| `share SNAPSHOT` | Crea una [imagen](#share-an-image). `--copy` la copia al portapapeles. |
| `history` | Muestra la lista de instantáneas. `--json` incluye los ID y las rutas completas. |
| `baseline` | Fija la [referencia](#baseline) |
| `trend` | Muestra cómo ha variado la puntuación de una serie |
| `recover` | Guarda las respuestas de una [ejecución interrumpida](#interrupted-damaged-and-duplicate-files), sin enviar nada |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

`trend` necesita al menos tres ejecuciones para describir un patrón. Indica la pendiente por ejecución, el mayor salto y la mayor caída desde un máximo anterior, en puntos porcentuales. Son descripciones, no pruebas estadísticas.

### Comandos de benchmarks

Crean, comprueban y guardan benchmarks. Todos funcionan sin conexión.

| Comando | Uso |
| --- | --- |
| `benchmark list` | Muestra la biblioteca, los tamaños integrados y el ejemplo público |
| `benchmark show NAME` | Describe un benchmark. `--questions` muestra las preguntas. |
| `benchmark new` | Crea una hoja, o importa una tabla con `--from FILE` |
| `benchmark edit NAME` | Empieza una versión nueva |
| `benchmark check FILE` | Indica lo que falta |
| `benchmark try FILE` | Califica una respuesta de ejemplo |
| `benchmark save FILE` | Guarda una hoja en la biblioteca |
| `benchmark add FILE` | Añade a la biblioteca un benchmark terminado |
| `benchmark export NAME` | Crea una copia para compartir |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Una hoja es un archivo JSON que se modifica con un editor de texto. Cada pregunta necesita `question` y `answer`, o `criteria` si es de respuesta abierta. `rule`, `explanation`, `topic`, `skill`, `level` e `id` son opcionales.

`NAME` se refiere a la versión más reciente. Para otra, escribe `Quiz@2`.

### Comandos del marketplace

Permiten buscar, descargar, publicar y valorar benchmarks compartidos, o mantener una lista para un equipo.

| Comando | Uso |
| --- | --- |
| `marketplace list`, `show`, `get` | Consultar la lista, leer los detalles y [descargar](#download-a-shared-benchmark). No hace falta cuenta. |
| `marketplace login`, `logout`, `account` | [Iniciar sesión](#sign-in-to-a-marketplace), cerrarla y ver tu cuenta |
| `marketplace prepare`, `publish`, `withdraw` | [Publicar](#publish-a-benchmark) una versión o retirarla |
| `marketplace ratings`, `rate`, `unrate` | Leer, enviar y eliminar [valoraciones](#rate-a-shared-benchmark) |
| `marketplace report`, `unreport` | Enviar y eliminar un [aviso](#report-a-shared-benchmark) |
| `marketplace delete-account` | Elimina la cuenta y todo lo que ha publicado |
| `marketplace accept`, `index` | Mantienen una lista en una carpeta |
| `marketplace moderate` | Para moderadores: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` y `close-account` |

Para publicar, prepara un archivo y envíalo. El primer `publish` muestra la dirección y la fecha de las condiciones, y no envía nada. Repítelo con `--accept-terms DATE` para aceptarlas y publicar.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` y `moderate hide-rating` actúan de inmediato y no se pueden deshacer. `withdraw`, `delete-account` y `moderate close-account` solo muestran lo que harían hasta que añades `--yes`.

**Una lista para un equipo.** Un marketplace puede ser una carpeta en una unidad compartida o en un servidor web. Añade a ella archivos preparados y asigna su ruta o su dirección `https` a `MODELSHOT_MARKETPLACE` en cada ordenador.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Comandos de claves y modelos

Gestionan las claves, los modelos y los perfiles desde la terminal.

| Comando | Uso |
| --- | --- |
| `key list` | Muestra qué clave usaría cada proveedor |
| `key save PROVIDER` | Guarda una clave en el [almacén de contraseñas](#remember-a-key) |
| `key check PROVIDER` | Pregunta al proveedor si acepta la clave |
| `key unlock` | Desbloquea el almacén de contraseñas |
| `key forget PROVIDER` | Borra la clave guardada. Si se ha expuesto, revócala en la web del proveedor. |
| `models --provider PROVIDER` | Muestra los modelos de un proveedor |
| `saved model` | `list`, `add`, `edit` y `delete` para los [modelos guardados](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` y `delete` para los [perfiles de ajustes](#settings-profiles) |
| `saved reset` | Aparta un `saved.json` dañado |

`--key-from` elige la clave de una ejecución: `auto` (la variable de entorno y después la clave guardada), `env`, `saved`, `ask` (la pide sin mostrarla) o `stdin`.

No escribas una clave como argumento, porque queda en el historial del shell.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Comandos para diseñar estudios

Ayudan a decidir el número de preguntas y a comprobar los niveles de dificultad.

| Comando | Uso |
| --- | --- |
| `calibrate` | Puntuaciones de las nuevas por habilidad y nivel, para ver si los niveles altos han sido más difíciles |
| `power` | Con qué frecuencia una comparación de este tamaño detectaría un cambio real |
| `sandbox` | Comprueba si Docker puede ejecutar [programas en Rust](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Con 50 preguntas, un 30 % de respuestas que cambian y 15 puntos porcentuales de diferencia entre pérdidas y mejoras, la potencia es del 40,67 %. Un estudio de este tamaño no detectaría el cambio más de la mitad de las veces. El cálculo supone preguntas independientes con un intento cada una.

## Solución de problemas

### La aplicación no se inicia

Inicia la aplicación desde una terminal y lee la última línea, que indica la causa.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Mensaje | Solución |
| --- | --- |
| **A graphical session is required.** | Iníciala en una sesión de escritorio o usa la [línea de comandos](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Instala los paquetes que se indican abajo. |
| **MODELSHOT_HOME must be an absolute path** | Asigna una ruta completa o elimina la variable. |
| **cannot save a file in the folder** | Comprueba los permisos y el espacio libre. |
| **winit** o **glutin** | Actualiza el controlador gráfico. En Linux, instala además los paquetes de abajo. |

En Debian o Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

En Windows se requiere Direct3D 12. Sin tarjeta gráfica, por ejemplo en una máquina virtual, la ventana responde con lentitud.

Los paquetes no están firmados. Si el sistema avisa de software dañado o peligroso, no ignores el aviso. Compara la suma de verificación con la de la [página de versiones](https://github.com/occarjlg6/modelshot/releases).

### La ejecución no empieza

El mensaje que aparece debajo del botón o en la terminal indica qué falta. No se ha enviado ninguna pregunta.

| Mensaje | Solución |
| --- | --- |
| **Tu servidor local pide una clave, y Modelshot no envía ninguna a los servidores locales.** | Desactiva la clave del servidor local. |
| **No se ha podido conectar con OpenAI. Comprueba la conexión a internet y vuelve a intentarlo.** | Detrás de un proxy, define `HTTPS_PROXY`, por ejemplo como `http://proxy.example:8080`. No se admiten scripts de proxy. |
| **Los archivos de este disco no se pueden bloquear, así que dos programas podrían cambiar el mismo a la vez.** | Mueve la [carpeta de datos](#data-folder) a un disco local. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | Quita la clave de API de la pregunta, del nombre o del prompt del sistema. |
| **La referencia y el modelo deben ser los dos reales o los dos simulados.** | Elige otro modelo u otra [referencia](#baseline). |
| **the key in OPENAI_API_KEY cannot be used** | Corrige o elimina la variable. No se prueba ninguna otra clave. |
| **remote access requires explicit --allow-remote** | Añade `--allow-remote` para autorizar las solicitudes y su coste. |
| **a simulation sends no requests** | Elige un modelo real o quita el ajuste. |

Si no se puede guardar una clave, consulta [Guardar una clave](#remember-a-key).

### Las solicitudes fallan

Una solicitud fallida deja su pregunta sin calificar. Abre una respuesta sin calificar para ver el estado y el código HTTP.

| Código o estado | Causa y solución |
| --- | --- |
| HTTP 400 | El modelo rechaza un ajuste o su nombre es incorrecto. Comprueba el [identificador](#model-identifier) y vacía [temperatura](#temperature), [top p](#top-p) y [esfuerzo de razonamiento](#reasoning-effort). |
| HTTP 401 o 403 | La clave es incorrecta, está revocada o no tiene acceso al modelo. Un servidor local debe aceptar solicitudes sin clave. |
| HTTP 404 | El modelo o la dirección no existen. |
| HTTP 429, **Límite del proveedor** | Espera, o comprueba la cuota y el saldo de tu cuenta. |
| HTTP 5xx | Error del proveedor. Inténtalo más tarde o consulta el registro del servidor local. |
| **Tiempo agotado** | Aumenta el [Tiempo de espera](#timeout). |
| **Error de conexión** | Comprueba la conexión, o que el servidor local esté en marcha en la [dirección del servidor](#server-address). |
| **Cortada** | Aumenta el [Límite de tokens de salida](#output-token-cap). Si el contexto del modelo está lleno, usa uno mayor: hasta 8000 tokens para **Rápido** y 35.000 para los demás tamaños y para el nivel 3. |
| **Descartada** | La respuesta contenía tu clave. Sustituye la clave y revisa el servidor. |

La ejecución se detiene tras tres fallos iguales seguidos, y de inmediato si se rechaza la clave. Las respuestas recibidas se conservan. Cuando hayas resuelto el problema, [vuelve a comprobar](#recheck) o crea una instantánea nueva.

> Las solicitudes que agotaron el tiempo o se detuvieron pueden haberse facturado. Consulta tu cuenta antes de repetir una ejecución.

### El archivo no se abre

El archivo no se ha podido leer o no ha superado la verificación. Modelshot no lo modifica ni puede repararlo.

| Mensaje | Causa y solución |
| --- | --- |
| **El SHA-256 de la instantánea no coincide.** | El contenido cambió después de guardarse. Copia de nuevo el original. |
| **El archivo no es una instantánea o está dañado.** | Es otro tipo de archivo o una copia incompleta. |
| **Este archivo es de una versión más reciente de Modelshot. Actualiza Modelshot.** | Instala la versión actual. |
| **Datos guardados, casos de ejecución, configuración o puntuación incoherentes.** | Las calificaciones no se corresponden con las respuestas. No te fíes de las puntuaciones. |
| **Las preguntas guardadas no coinciden con las del generador.** | Las preguntas no se corresponden con la semilla. No te fíes de las puntuaciones. |
| **Error al leer o escribir la instantánea** | El disco o los permisos. El mensaje indica el motivo. |
| **No se usan ni se guardan datos que contienen una credencial de proveedor** | El archivo contiene una de tus claves de API. Revócala en la web del proveedor. |

En una hoja de respuestas, mantén el archivo que termina en `.private.json` en la misma carpeta y con su nombre original. Si una entrada no coincide, restaura su pregunta y su orden originales.
