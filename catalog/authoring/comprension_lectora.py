"""Comprensión lectora: short original texts in Spanish with one question each.

The right option cannot be computed, so each question carries the sentences that
prove it. The script checks that every quoted sentence is in the text, that the
text has 90 to 200 words and that the correct letters are balanced. Where the
text gives dates, points or rules, the answer is also worked out in code.
"""
from datetime import date, timedelta

from listing import PLAIN_ES, problem, write

LETTERS = "ABCD"
PROBLEMS, ANSWERS, LONGEST = [], [], []


def add(id, level, skill, intro, text, question, letter, right, wrong, quotes, why):
    """`right` goes under `letter`; `wrong` fills the other letters in order."""
    text = "\n\n".join(" ".join(part.split()) for part in text.strip().split("\n\n"))
    words = len(text.split())
    assert 90 <= words <= 200, (id, words)
    for quote in quotes:
        assert quote in text, (id, quote)
    options = list(wrong)
    options.insert(LETTERS.index(letter), right)
    assert len(set(options)) == 4, id
    listed = "\n".join(f"{mark}) {option}" for mark, option in zip(LETTERS, options))
    prompt = (f"{intro}\n\n{text}\n\n{question}\n\n{listed}\n\n"
              "Puedes razonar antes. Termina con una sola línea con la forma: The answer is: X\n"
              "X es solo la letra de la opción correcta (A, B, C o D)." + PLAIN_ES)
    evidence = " / ".join(f"«{quote.rstrip('.')}»" for quote in quotes)
    PROBLEMS.append(problem(id, "language", skill, level, "short_v1", prompt, letter,
                            f"El texto dice: {evidence}. {why}"))
    ANSWERS.append(letter)
    LONGEST.append(len(right) == max(map(len, options)))


add("aviso-pintura-escalera", 1, "inferencia",
    "Lee este aviso colgado en el portal de un edificio.",
    """
    Aviso a los vecinos: del lunes 4 al viernes 8 se pintará la escalera del portal 2. Durante esos
    días se podrá entrar y salir con normalidad, pero os rogamos que no os apoyéis en las paredes ni
    dejéis bicicletas o carritos en los rellanos.

    El ascensor funcionará como siempre, salvo el miércoles por la mañana: se pintarán las puertas de
    cada planta y estará parado hasta las 14:00. Quien tenga prevista una mudanza o la entrega de un
    mueble deberá avisar al portero, Anselmo, con al menos dos días de antelación, para que pueda
    proteger el suelo. Los paquetes pequeños no necesitan aviso.

    Los trasteros se pintarán más adelante y anunciaremos la fecha en este mismo tablón. Disculpad las
    molestias.
    """,
    "Según el aviso, ¿cuál de estas personas tiene que avisar al portero?", "C",
    "Una vecina a la que le traen un sofá ese jueves.",
    ["Un vecino que espera un paquete pequeño ese martes.",
     "Un vecino que suele usar el ascensor los miércoles por la mañana.",
     "Una vecina que guarda cajas en su trastero."],
    ["Quien tenga prevista una mudanza o la entrega de un mueble deberá avisar al portero"],
    "Un sofá es un mueble; en los otros tres casos no hace falta avisar.")

add("correo-material-feria", 1, "referencia-pronombre",
    "Lee este correo de trabajo.",
    """
    Hola, equipo:

    Os resumo cómo queda lo de la feria. La furgoneta ya está reservada y Farid la recogerá el jueves a
    las ocho. La lona del estand llegó ayer con una esquina rota; la imprenta nos ha prometido otra, pero
    no estará lista a tiempo, así que llevaremos la del año pasado, que está en el almacén. La mesa
    plegable también está allí, detrás de las cajas de folletos.

    Oksana, ¿puedes medirla antes de mañana? Necesito saber si cabe en la furgoneta sin quitarle las
    patas. Si no cabe, pediremos una a la organización, que las alquila por poco dinero. De los folletos
    no os preocupéis: los llevo yo en mi coche.

    Gracias a todos,

    Renata
    """,
    "¿Qué tiene que medir Oksana?", "A",
    "La mesa plegable.",
    ["La lona del año pasado.", "La furgoneta.", "La lona de la esquina rota."],
    ["Necesito saber si cabe en la furgoneta sin quitarle las patas."],
    "De todo lo que se nombra, lo único que tiene patas y debe caber en la furgoneta es la mesa.")

add("cronica-verbena-a-oscuras", 2, "orden-de-sucesos",
    "Lee esta crónica de una fiesta de pueblo.",
    """
    La verbena de Villar del Soto empezó anoche con casi una hora de retraso. A las diez menos veinte,
    mientras se montaba el puesto de churros, alguien soltó un cable y la plaza se quedó a oscuras. Hubo
    que llamar al electricista, que estaba cenando en el pueblo de al lado.

    Mientras lo esperaban, Benedicta, la presidenta de la peña, leyó el pregón con una linterna en la
    mano, entre aplausos y alguna broma. La orquesta, que había probado el sonido a media tarde sin ningún
    problema, no pudo tocar la primera canción hasta que volvió la luz. Para entonces ya no quedaban
    churros: la churrera, previsora, había traído una bombona de gas y los hizo a la luz de los faros de
    un coche. El baile terminó a las tres y, según cuentan, el electricista fue el último en dejar la
    pista.
    """,
    "¿Qué opción presenta los hechos en el orden en que ocurrieron?", "B",
    "Prueba de sonido, apagón, pregón, primera canción.",
    ["Apagón, prueba de sonido, pregón, primera canción.",
     "Prueba de sonido, pregón, apagón, primera canción.",
     "Apagón, pregón, prueba de sonido, primera canción."],
    ["La orquesta, que había probado el sonido a media tarde sin ningún problema",
     "Mientras lo esperaban, Benedicta, la presidenta de la peña, leyó el pregón"],
    "La prueba fue por la tarde, el apagón a las diez menos veinte, el pregón durante la espera y la "
    "música al volver la luz.")

# The winner is worked out from the rules, with the same hands that the text shows.
HANDS = {"Hamza": ["faro", "faro", 9, 9, 8], "Nuria": ["faro", 8, 6, 3, 2],
         "Dragan": [9, 9, 7, 4, 2], "Leire": [9, 8, 6, 4, 2]}


def points(hand):
    lights = hand.count("faro")
    return sum(card for card in hand if card != "faro") + (10 if lights == 1 else lights)


alive = {who: (points(hand), -hand.count("faro")) for who, hand in HANDS.items() if points(hand) <= 30}
winner = max(alive, key=alive.get)
assert list(alive.values()).count(alive[winner]) == 1
assert {who: points(hand) for who, hand in HANDS.items()} == {"Hamza": 28, "Nuria": 29, "Dragan": 31, "Leire": 29}
add("juego-siete-faros", 3, "aplicar-reglas",
    "Lee las reglas de este juego de cartas.",
    """
    Siete Faros es un juego para tres, cuatro o cinco personas. La baraja tiene cartas numeradas del 1 al
    9, varias de cada número, y siete cartas de faro. Cada jugador recibe cinco cartas y, en su turno,
    puede cambiar una por la primera del mazo. Después de tres turnos, todos enseñan la mano y suman sus
    puntos.

    Las cartas numeradas valen lo que marcan. Un faro vale 10 puntos si es el único de la mano; si hay dos
    o más, cada uno vale solo 1. Quien pasa de 30 puntos queda eliminado de la ronda y, entre los demás,
    gana el que tenga más puntos. En caso de empate, gana quien tenga menos faros. El ganador reparte las
    cartas de la ronda siguiente.
    """,
    "Al acabar una ronda, estas son las manos:\n"
    + "\n".join(f"- {who}: {', '.join(map(str, hand[:-1]))} y {hand[-1]}" for who, hand in HANDS.items())
    + "\n\n¿Quién reparte las cartas de la ronda siguiente?", "D",
    winner, [who for who in HANDS if who != winner],
    ["En caso de empate, gana quien tenga menos faros.", "El ganador reparte las cartas de la ronda siguiente."],
    f"Dragan suma {points(HANDS['Dragan'])} y queda eliminado, Hamza suma {points(HANDS['Hamza'])}, y Nuria "
    f"y Leire empatan a {points(HANDS['Leire'])}; Leire no tiene faros y gana.")

add("biblioteca-abre-sabados", 2, "no-se-puede-concluir",
    "Lee esta noticia de un boletín de barrio.",
    """
    Desde que la biblioteca de Las Moreras abre también los sábados, las visitas semanales han pasado de
    410 a 530. El cambio de horario llegó en septiembre, a la vez que se inauguró la sala infantil, que se
    llena casi todas las tardes.

    La directora, Shirin, explica que los sábados viene sobre todo gente joven a estudiar. «No tenemos más
    personal: hemos repartido los turnos de otra manera y ahora cerramos los lunes por la mañana», cuenta.
    El número de libros prestados, en cambio, sigue igual que antes del verano.

    En enero se decidirá si el horario nuevo se mantiene. Para entonces, el centro quiere haber preguntado
    a los usuarios qué días y qué horas les vienen mejor. Las encuestas estarán en el mostrador a partir
    del lunes.
    """,
    "¿Cuál de estas afirmaciones NO se puede concluir del texto?", "B",
    "Las visitas han subido sobre todo gracias a la sala infantil.",
    ["La biblioteca abre los sábados sin haber ampliado la plantilla.",
     "Todavía no es seguro que se siga abriendo los sábados.",
     "Han aumentado las visitas, pero no los préstamos de libros."],
    ["El cambio de horario llegó en septiembre, a la vez que se inauguró la sala infantil"],
    "Los dos cambios coincidieron y el texto no dice cuál de ellos trajo más visitas; las otras tres "
    "afirmaciones sí se deducen.")

add("luz-roja-cafetera", 2, "aplicar-reglas",
    "Lee estas instrucciones de una cafetera.",
    """
    Esta cafetera tiene una sola luz en la parte delantera. Si parpadea en verde, el agua se está
    calentando; espere a que la luz quede fija para preparar el café. Si se enciende en rojo sin parpadear,
    el depósito está vacío: llénelo hasta la marca y pulse el botón una vez.

    Si parpadea en rojo, la máquina necesita una limpieza de cal. Desde el primer aviso podrá preparar diez
    cafés más antes de que se bloquee, pero es mejor no esperar tanto. Para limpiarla, vierta el producto en
    el depósito lleno de agua, coloque una jarra bajo la salida y mantenga pulsado el botón cinco segundos.
    No use vinagre, porque estropea las juntas. Si la máquina llega a bloquearse, solo volverá a funcionar
    después de la limpieza.
    """,
    "Thiago ve que la luz parpadea en rojo por primera vez. Tiene prisa y quiere un café ahora mismo. "
    "¿Qué le permiten hacer las instrucciones?", "A",
    "Prepararse el café y dejar la limpieza para un poco más tarde.",
    ["Prepararse el café solo después de limpiar la máquina, porque está bloqueada.",
     "Prepararse el café en cuanto llene el depósito y pulse el botón una vez.",
     "Prepararse el café si antes echa un poco de vinagre en el depósito."],
    ["Desde el primer aviso podrá preparar diez cafés más antes de que se bloquee"],
    "Es el primer aviso, así que la máquina aún no está bloqueada; el depósito vacío se indica con luz "
    "roja fija.")

add("cambio-de-sala", 1, "inferencia",
    "Lee este correo entre compañeros de oficina.",
    """
    Hola, Mateus:

    ¿Te importa que pasemos la reunión del martes a la sala pequeña? La grande tiene proyector, pero ese
    día la ocupa hasta las doce el curso de primeros auxilios. Eun-ji sale hacia el aeropuerto a las once y
    media y la necesitamos en la reunión, así que no podemos retrasarla.

    En la sala pequeña no hay pantalla, pero no importa: llevaré impresos los planos, que es lo único que
    tenemos que mirar. Seremos seis y allí solo hay cinco sillas; yo puedo traer la de mi despacho. Si te
    parece bien, cambio la reserva esta misma tarde y aviso a los demás. La hora sigue siendo la misma, las
    diez y cuarto.

    Un saludo,

    Valentina
    """,
    "¿Por qué no esperan a que quede libre la sala grande?", "D",
    "Porque Eun-ji tiene que irse antes de esa hora.",
    ["Porque el proyector de la sala grande está estropeado.",
     "Porque en la sala grande no hay sillas para los seis.",
     "Porque los planos no estarán impresos hasta el martes por la tarde."],
    ["Eun-ji sale hacia el aeropuerto a las once y media y la necesitamos en la reunión"],
    "La sala grande no queda libre hasta las doce, media hora después de que ella se marche.")

add("jarrones-del-taller", 3, "referencia-pronombre",
    "Lee este relato breve.",
    """
    Al taller de cerámica llegaron el mismo día dos aprendices, Soraya y Wanjiru. La primera había jugado
    con barro desde niña; la segunda venía de una carpintería y lo medía todo dos veces. Edurne, la
    maestra, les encargó un jarrón a cada una y les dio una semana.

    Soraya acabó el suyo en dos días y se ofreció a ayudar a su compañera, que le dio las gracias, pero
    prefirió seguir sola y agotar el plazo. El viernes, al abrir el horno, uno de los dos jarrones apareció
    con una grieta de arriba abajo. Edurne lo sacó con cuidado, lo puso junto al otro y dijo: «Las prisas
    se ven en el fuego».

    Después señaló el que estaba entero y añadió que el asa era un poco gruesa, pero que aquello tenía
    arreglo. Su autora lo apuntó en una libreta, con la medida exacta al lado.
    """,
    "En la última frase, ¿a quién se refiere «Su autora»?", "C",
    "A Wanjiru.",
    ["A Soraya.", "A Edurne.", "A otra alumna que no se nombra."],
    ["Soraya acabó el suyo en dos días", "Las prisas se ven en el fuego",
     "la segunda venía de una carpintería y lo medía todo dos veces"],
    "El jarrón agrietado es el de quien tuvo prisa, Soraya, así que el entero es el de Wanjiru, que además "
    "es quien toma medidas.")

# The order is worked out from the dates that the text implies: (day, order within that day).
SWAP = date(2025, 3, 5)
MISSED, NOTICED = SWAP + timedelta(days=1), SWAP + timedelta(days=10)
FOUND = NOTICED + timedelta(days=1)
assert [day.weekday() for day in (SWAP, MISSED, NOTICED, FOUND)] == [2, 3, 5, 6]
assert (FOUND - MISSED).days == 10
assert FOUND.isocalendar().week - MISSED.isocalendar().week == 1
FACTS = [("Halina llama a la oficina de objetos perdidos.", (MISSED, 2)),
         ("Ikaika se marcha de la cafetería con un estuche que no es suyo.", (SWAP, 1)),
         ("Ikaika cuelga un cartel en el andén.", (NOTICED, 1)),
         ("Halina descubre que no tiene su violín.", (MISSED, 1))]
ordered = sorted(range(4), key=lambda n: FACTS[n][1])
sequence = ", ".join(str(n + 1) for n in ordered)
add("violin-en-la-consigna", 3, "orden-de-sucesos",
    "Lee esta crónica inventada.",
    """
    El violín apareció el domingo en la consigna de la estación de Fuentealta, y así se resolvió un misterio
    de diez días. Su dueña, Halina, lo había echado en falta el jueves de la semana anterior, al llegar a un
    ensayo y abrir un estuche lleno de partituras ajenas. Pensó que se lo habían cambiado en el tren y llamó
    enseguida a la oficina de objetos perdidos, donde no sabían nada.

    En realidad, la confusión se había producido la víspera, en una cafetería: otro músico, Ikaika, se marchó
    con el estuche de ella y dejó el suyo, que era idéntico. Él no lo notó hasta diez días después, porque en
    ese tiempo no tuvo que tocar. Dentro encontró, junto al violín, un billete de tren con destino a
    Fuentealta, así que llevó el estuche a la consigna de esa estación y colgó un cartel en el andén. Halina
    lo leyó a la mañana siguiente.
    """,
    "Estos son cuatro hechos del texto:\n"
    + "\n".join(f"{n}. {fact[0]}" for n, fact in enumerate(FACTS, 1))
    + "\n\n¿En qué orden ocurrieron, del más antiguo al más reciente?", "A",
    sequence, ["4, 2, 1, 3", "2, 3, 4, 1", "4, 1, 2, 3"],
    ["la confusión se había producido la víspera, en una cafetería",
     "Pensó que se lo habían cambiado en el tren y llamó enseguida a la oficina de objetos perdidos"],
    "El cambio fue el miércoles; el jueves Halina lo descubre y llama; el cartel llega el sábado de la "
    "semana siguiente.")

# Each case is judged by a function that follows the rules of the text.
CASES = [("Omar", 8, 12, 5, 13, None, "unos pimientos que plantó en marzo"),
         ("Yara", 3, 6, 6, 18, 5, "unos tomates que trasplantó cinco días antes"),
         ("Pilar", 5, 20, 7, 7, None, "unas judías que plantó en abril"),
         ("Ewa", 4, 10, 8, 11, 3, "unas lechugas que trasplantó tres días antes")]
MONTHS = {5: "mayo", 6: "junio", 7: "julio", 8: "agosto"}


def allowed(plot, day, month, hour, age):
    if month in (7, 8):
        return hour < 9 or hour > 21
    return plot % 2 == day % 2 or (age is not None and age <= 14)


described = {who: f"{who}, de la parcela {plot}, que riega el {day} de {MONTHS[month]} a las {hour}:00 {what}."
             for who, plot, day, month, hour, _, what in CASES}
broken = [case[0] for case in CASES if not allowed(*case[1:6])]
assert broken == ["Ewa"]
add("riego-huerto-comunitario", 3, "excepcion-a-regla",
    "Lee las normas de riego de un huerto comunitario.",
    """
    De septiembre a junio, cada parcela se riega en días alternos: las de número par, los días pares del mes;
    las de número impar, los días impares. En julio y agosto se puede regar todos los días, pero solo antes
    de las 9:00 o después de las 21:00, para que el agua no se evapore.

    Las plantas recién trasplantadas quedan fuera de la regla de los días alternos durante sus dos primeras
    semanas, porque necesitan agua a diario. La norma del horario de verano, en cambio, vale para todas las
    plantas, sin excepción.

    Estas normas se refieren al agua de la manguera común. La lluvia que cada uno recoja en su bidón se puede
    usar cuando se quiera. Si alguien no puede venir el día que le toca, puede pedir a otra persona que
    riegue en su lugar.
    """,
    "Estas cuatro personas usan la manguera común. ¿Cuál de ellas incumple las normas?", "D",
    described[broken[0]], [text for who, text in described.items() if who not in broken],
    ["La norma del horario de verano, en cambio, vale para todas las plantas, sin excepción."],
    "Ewa riega en agosto a las 11:00, y que sus lechugas estén recién trasplantadas solo la libra de los "
    "días alternos. Yara sí se acoge a esa excepción en junio.")

runners, more = 312, 40
WORDS = {40: "cuarenta"}
add("carrera-de-arroyofrio", 2, "no-se-puede-concluir",
    "Lee esta crónica deportiva inventada.",
    f"""
    La carrera popular de Arroyofrío reunió el domingo a {runners} corredores, {WORDS[more]} más que el año
    pasado. Ganó Ayodele, de 19 años, que corría por primera vez una prueba de diez kilómetros. La segunda
    persona en cruzar la meta, y primera entre las mujeres, fue Maren, que ya había sido la más rápida de
    ellas en las dos ediciones anteriores.

    La organización había preparado 300 camisetas, una por corredor, así que hubo quien se quedó sin la suya
    y la recibirá por correo. Como hacía calor, se añadió un puesto de agua en el kilómetro siete, además de
    los dos de siempre. El último participante llegó cuando ya se recogían las vallas y se llevó la mayor
    ovación del día.
    """,
    "¿Cuál de estas afirmaciones NO se puede concluir del texto?", "C",
    "Ayodele no había participado antes en ninguna carrera.",
    [f"El año pasado participaron {runners - more} corredores.",
     "Maren ha sido la primera mujer en tres ediciones seguidas.",
     "En esta edición hubo tres puestos de agua."],
    ["que corría por primera vez una prueba de diez kilómetros"],
    "Era su primera carrera de esa distancia, pero pudo correr antes otras más cortas o más largas. Lo demás "
    f"sale del texto: {runners} − {more} = {runners - more}, dos ediciones más esta y dos puestos más uno.")

add("respuesta-taller-fotografia", 2, "inferencia",
    "Lee este correo de un centro cultural.",
    """
    Estimado Kwame:

    Gracias por mandarnos la propuesta para el taller de fotografía. La hemos leído con interés y el programa
    nos parece muy completo; de hecho, dudamos de que quepa en las cuatro tardes previstas. En nuestra aula
    caben doce personas sentadas, y tú hablas de grupos de veinte. Tampoco tenemos ordenadores, así que la
    parte de edición tendría que quedar para otra ocasión.

    Si te encaja trabajar con un grupo más reducido y centrarte en el manejo de la cámara, podríamos
    anunciarlo en el boletín de marzo, que se cierra el día 20. Escríbeme antes con una versión ajustada y lo
    vemos.

    Un saludo,

    Itziar
    """,
    "¿Qué le está diciendo Itziar a Kwame?", "B",
    "Que el taller puede salir adelante si lo recorta.",
    ["Que el taller está aceptado tal como lo propuso.",
     "Que rechazan el taller porque el tema no les interesa.",
     "Que busque un aula más grande para poder dar el taller."],
    ["Si te encaja trabajar con un grupo más reducido y centrarte en el manejo de la cámara, podríamos "
     "anunciarlo"],
    "Es un sí con condiciones: menos gente y menos contenido, en una versión ajustada antes del día 20.")

add("dos-caminos-al-puente", 2, "inferencia",
    "Lee este fragmento de un diario de excursiones.",
    """
    De la ermita salen dos caminos hacia el puente de piedra. El de la izquierda sigue el río y es casi llano;
    el de la derecha sube entre pinos hasta un collado y luego baja de golpe. Los dos miden unos seis
    kilómetros.

    El primero es el que recomiendan las guías para ir con niños, pero tiene un inconveniente: cuando llueve
    varios días seguidos, el agua lo corta a la altura del molino y hay que darse la vuelta. El otro cansa
    más, aunque se puede recorrer todo el año.

    Nosotros fuimos en febrero, después de una semana entera de lluvia, y llegamos al puente sin retroceder ni
    una vez. Allí comimos, con las piernas temblando y los calcetines secos, mientras la niebla tapaba la otra
    orilla.
    """,
    "¿Por dónde llegaron al puente?", "D",
    "Por el camino que sube entre pinos.",
    ["Por el camino que sigue el río.",
     "Por el camino del río hasta el molino y después por el de los pinos.",
     "Por un tercer camino que no aparece en las guías."],
    ["cuando llueve varios días seguidos, el agua lo corta a la altura del molino y hay que darse la vuelta",
     "después de una semana entera de lluvia, y llegamos al puente sin retroceder ni una vez"],
    "Con esa lluvia el camino del río estaba cortado, así que solo pudieron ir por el otro.")

add("nota-gata-y-tortuga", 1, "referencia-pronombre",
    "Lee esta nota para la persona que va a cuidar una casa.",
    """
    Hola, Dilnoza:

    Gracias por cuidar de la casa esta semana. Luna, la perra, se viene con nosotros, así que solo te quedan
    la gata y la tortuga. Brisa, la gata, come por la mañana y por la noche; su pienso está en el armario de
    la cocina. Canela, la tortuga, come una vez al día: lechuga o pepino, nunca pan.

    Las dos pasan el día en la terraza y se llevan bien. Eso sí, cuando apriete el sol, mete a Canela en casa
    antes de las doce, porque no sabe buscar la sombra. La otra se las arregla sola: conoce todos los rincones
    frescos.

    Petronila, la vecina del segundo, tiene una copia de las llaves por si pasa algo.

    Un beso,

    Goizane
    """,
    "En la nota, ¿a quién se refiere «La otra»?", "C",
    "A Brisa, la gata.",
    ["A Canela, la tortuga.", "A Luna, la perra.", "A Petronila, la vecina."],
    ["mete a Canela en casa antes de las doce, porque no sabe buscar la sombra. La otra se las arregla sola"],
    "Se habla de las dos que pasan el día en la terraza, la gata y la tortuga; si una es Canela, la otra es "
    "Brisa.")

add("devolver-cortinas-a-medida", 2, "excepcion-a-regla",
    "Lee las condiciones de devolución de una tienda.",
    """
    Puedes devolver tu compra durante 30 días si conservas el tique, y te devolveremos el dinero. Para los
    artículos rebajados el plazo es de 15 días y el importe se entrega en un vale. Los productos hechos a
    medida, como cortinas o estores, no se pueden devolver, porque no podemos volver a venderlos.

    Nada de lo anterior se aplica a los artículos con un defecto de fabricación. Esos se admiten durante seis
    meses, sean del tipo que sean, y te devolvemos el dinero por el mismo medio con el que pagaste. Basta con
    traer el artículo y el tique; una persona del taller comprobará el fallo en el momento.

    Las tarjetas regalo no se pueden devolver ni cambiar por dinero.
    """,
    "Rashid compró hace tres semanas unas cortinas a medida, que estaban rebajadas, y conserva el tique. Al "
    "ir a colgarlas, ve que vienen mal cosidas de fábrica. ¿Qué puede hacer?", "A",
    "Devolverlas y recuperar el dinero.",
    ["Devolverlas, pero solo a cambio de un vale.",
     "Nada, porque los productos a medida no se devuelven.",
     "Nada, porque ya han pasado más de 15 días."],
    ["Nada de lo anterior se aplica a los artículos con un defecto de fabricación."],
    "Un cosido mal hecho de fábrica es un defecto, y en ese caso no cuentan ni el plazo de las rebajas ni la "
    "norma de los productos a medida.")

add("barra-de-la-merienda", 3, "no-se-puede-concluir",
    "Lee este mensaje de un grupo de voluntarios.",
    """
    Hola a todos:

    Os cuento cómo va la merienda del barrio. En la barra solo puede servir quien tenga el carné de
    manipulador de alimentos; es una norma del centro y no admite excepciones. Todos los que hicisteis el
    curso de abril lo tenéis, porque os lo dieron al terminar. Milagros y Takumi estuvieron en ese curso hasta
    el final. Zoltan no pudo ir, porque aquella semana trabajaba.

    Necesitamos al menos tres personas en la barra, así que, si alguien más tiene el carné, que me lo diga
    antes del viernes. De la música se encarga Aïssatou, que ya ha probado los altavoces. Las mesas las
    montamos el sábado a las diez; para eso no hace falta carné, solo ganas.

    Un abrazo,

    Jacinta
    """,
    "¿Cuál de estas afirmaciones NO se puede concluir del mensaje?", "B",
    "Zoltan no tiene el carné de manipulador de alimentos.",
    ["Takumi tiene el carné de manipulador de alimentos.",
     "Quien no tenga el carné no puede servir en la barra.",
     "Zoltan no necesita el carné para montar las mesas."],
    ["Todos los que hicisteis el curso de abril lo tenéis", "si alguien más tiene el carné, que me lo diga"],
    "El curso de abril da el carné, pero no es la única forma de tenerlo, así que faltar a ese curso no "
    "demuestra que Zoltan no lo tenga.")

if __name__ == "__main__":
    assert len(PROBLEMS) == 16 and all(ANSWERS.count(letter) == 4 for letter in LETTERS)
    # Picking the longest option every time must not work.
    assert sum(LONGEST) <= 5, sum(LONGEST)
    title = "Comprensión lectora con textos breves"
    summary = ("Textos cortos en español con una pregunta de cuatro opciones. Mide si el modelo distingue lo "
               "que el texto dice, lo que da a entender y lo que no se puede saber.")
    assert len(title) <= 60 and 60 <= len(summary) <= 200
    write(name="comprension-lectora", version=2, title=title, summary=summary, language="es",
          tags=["lectura", "comprension", "espanol"], problems=PROBLEMS,
          source="Original questions, generated by catalog/authoring/comprension_lectora.py",
          selection="Short texts with questions about them; the script checks that the quoted evidence is in "
                    "each text and that the correct letters are balanced.")
