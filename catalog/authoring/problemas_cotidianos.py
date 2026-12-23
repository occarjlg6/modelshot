"""Problemas cotidianos: word problems in Spanish with one numeric answer.

Every answer is computed with exact fractions and checked by a second route
(simulation, unit by unit count or brute force). Prompts are built from the same
data. No randomness, so every run writes the same file.
"""
from fractions import Fraction as F
from math import ceil, floor

from listing import PLAIN_ES, problem, write

PROBLEMS = []

# `bbeh_v1`, the rule of version 1, reads "1.170" as 1.17, so every form rules out a
# thousands separator.
EUROS = ("un número en euros con dos decimales, sin el símbolo € ni separador de miles, "
         "y con punto como separador decimal")
ENTERO = "un número entero, sin unidades ni separador de miles"
CENTESIMAS = ("un número con dos decimales, sin unidades ni separador de miles, "
              "y con punto como separador decimal")
DECIMAS = ("un número con un decimal, sin unidades ni separador de miles, "
           "y con punto como separador decimal")
DECIMALS = {EUROS: 2, ENTERO: 0, CENTESIMAS: 2, DECIMAS: 1}


def fixed(value, decimals):
    """Exact value with a point and a fixed number of decimals. Never rounds."""
    scaled = F(value) * 10 ** decimals
    assert scaled.denominator == 1 and scaled >= 0, value
    digits = str(scaled.numerator).rjust(decimals + 1, "0")
    return digits if decimals == 0 else f"{digits[:-decimals]}.{digits[-decimals:]}"


def es(value):
    """Shortest exact number, written with a decimal comma."""
    for decimals in range(8):
        if (F(value) * 10 ** decimals).denominator == 1:
            return fixed(value, decimals).replace(".", ",")
    raise AssertionError(f"Not a finite decimal: {value}")


def eur(value):
    value = F(value)
    return (es(value) if value.denominator == 1 else fixed(value, 2).replace(".", ",")) + " €"


def thousands(value):
    return f"{value:,}".replace(",", " ")


def clock(minutes):
    return f"{minutes // 60}:{minutes % 60:02d}"


def add(id, level, skill, text, form, answer, check, rationale, category="math"):
    """`answer` and `check` come from two different calculations."""
    assert F(answer) == F(check), (id, answer, check)
    prompt = (f"{text}\n\nPuedes razonar antes. Termina con una sola línea con la forma: "
              f"The answer is: X\nX es {form}.{PLAIN_ES}")
    PROBLEMS.append(problem(id, category, skill, level, "short_v1", prompt,
                            fixed(answer, DECIMALS[form]), rationale))


# ---------------------------------------------------------------- level 1

price, first, second = F(120), 25, 10
mid = price * (100 - first) / 100
total = mid * (100 - second) / 100
add("abrigo-dos-descuentos", 1, "descuentos",
    f"Un abrigo marcado a {eur(price)} tiene un {first} % de descuento en las rebajas. "
    f"Además, por tener la tarjeta de la tienda, en caja te aplican otro {second} % sobre el "
    "precio ya rebajado. ¿Cuánto pagas por el abrigo?",
    EUROS, total, price - price * first / 100 - mid * second / 100,
    f"Con el primer descuento el abrigo queda en {eur(mid)}; el {second} % de esa cantidad son "
    f"{eur(mid - total)}, así que se pagan {eur(total)}.")

people, grams, guests = 4, 320, 7
add("lentejas-siete-personas", 1, "proporciones",
    f"Una receta de lentejas para {people} personas lleva {grams} g de lentejas, 2 zanahorias y "
    f"1 cebolla. Quieres prepararla para {guests} personas manteniendo las proporciones. "
    "¿Cuántos gramos de lentejas necesitas?",
    ENTERO, F(grams, people) * guests, grams + F(grams, people) * (guests - people),
    f"A cada persona le tocan {es(F(grams, people))} g, y {es(F(grams, people))} × {guests} = "
    f"{es(F(grams, people) * guests)} g.")

start, monthly, goal = 240, 85, 1000
months, saved = 0, start
while saved < goal:
    months, saved = months + 1, saved + monthly
add("hucha-bicicleta", 1, "ahorro",
    f"Naiara tiene {start} € en una hucha y al final de cada mes añade {monthly} €, sin sacar "
    f"nunca nada. Quiere comprarse una bicicleta de {goal} €. ¿Cuántas aportaciones mensuales "
    "tiene que hacer, como mínimo, para poder pagarla con el dinero de la hucha?",
    ENTERO, ceil(F(goal - start, monthly)), months,
    f"Le faltan {goal - start} €. Con {months - 1} aportaciones llega a {saved - monthly} €, que no "
    f"bastan, y con {months} llega a {saved} €.")

leave, arrive = 17 * 60 + 48, 20 * 60 + 13
add("duracion-tren-directo", 1, "horarios",
    f"Un tren sale de Valdeluna a las {clock(leave)} y llega a Puerto Arín a las {clock(arrive)} "
    "del mismo día, sin cambio de hora entre las dos ciudades. ¿Cuántos minutos dura el viaje?",
    ENTERO, arrive - leave, sum(1 for _ in range(leave, arrive)),
    f"De las {clock(leave)} a las {clock(arrive)} pasan {(arrive - leave) // 60} horas y "
    f"{(arrive - leave) % 60} minutos, es decir, {arrive - leave} minutos.")

cash, fee, rate = F(250), F(4), F("11.35")
crowns = (cash - fee) * rate
add("cambio-a-coronas", 1, "cambio-de-moneda",
    f"Antes de un viaje, Yusuf entrega {eur(cash)} en una oficina de cambio. La oficina descuenta "
    f"primero una comisión fija de {eur(fee)} y cambia el resto a {es(rate)} coronas por euro. "
    "¿Cuántas coronas recibe?",
    CENTESIMAS, crowns, cash * rate - fee * rate,
    f"Se cambian {eur(cash - fee)}, y {es(cash - fee)} × {es(rate)} = {fixed(crowns, 2).replace('.', ',')} coronas.")

# ---------------------------------------------------------------- level 2

dishes = {"Amara": F("14.50"), "Bruno": F(16), "Chidi": F("12.50"), "Daniela": F(18), "Emre": F("14.50")}
shared = [(F(32), list(dishes)), (F(21), ["Amara", "Bruno", "Daniela"]), (F("5.50"), ["Chidi", "Daniela"])]
pays = {who: dish + sum(cost / len(group) for cost, group in shared if who in group)
        for who, dish in dishes.items()}
everything = sum(dishes.values()) + sum(cost for cost, _ in shared)
add("cuenta-de-la-cena", 2, "repartir-gastos",
    "Cinco amigos cenan juntos y cada uno paga su plato: "
    + ", ".join(f"{who} ({eur(dish)})" for who, dish in list(dishes.items())[:-1])
    + f" y Emre ({eur(dishes['Emre'])}). Además, piden entrantes para los cinco por {eur(shared[0][0])}, "
    f"una botella de vino de {eur(shared[1][0])} que beben solo Amara, Bruno y Daniela, y una tarta de "
    f"{eur(shared[2][0])} que comen a medias Chidi y Daniela. Lo compartido se divide a partes iguales "
    "entre quienes lo han tomado. ¿Cuánto le toca pagar a Daniela en total?",
    EUROS, pays["Daniela"], everything - sum(v for who, v in pays.items() if who != "Daniela"),
    f"Daniela paga su plato ({eur(dishes['Daniela'])}), un quinto de los entrantes "
    f"({eur(shared[0][0] / 5)}), un tercio del vino ({eur(shared[1][0] / 3)}) y media tarta "
    f"({eur(shared[2][0] / 2)}): {eur(pays['Daniela'])}.")

used, blocks, last_rate, fixed_fee, tax = 315, [(100, F("0.12")), (150, F("0.16"))], F("0.22"), F("8.70"), 21
energy = (blocks[0][0] * blocks[0][1] + blocks[1][0] * blocks[1][1]
          + (used - blocks[0][0] - blocks[1][0]) * last_rate)
per_unit = sum(blocks[0][1] if n <= 100 else blocks[1][1] if n <= 250 else last_rate
               for n in range(1, used + 1))
bill = (energy + fixed_fee) * (100 + tax) / 100
add("factura-luz-por-tramos", 2, "tarifas-por-tramos",
    f"Una compañía eléctrica cobra el consumo del mes por tramos: los primeros {blocks[0][0]} kWh a "
    f"{eur(blocks[0][1])} cada uno, los {blocks[1][0]} siguientes a {eur(blocks[1][1])} y el resto a "
    f"{eur(last_rate)}. A eso suma una cuota fija de {eur(fixed_fee)} y, sobre todo lo anterior, un "
    f"{tax} % de impuestos. Este mes has gastado {used} kWh. ¿Cuál es el total de la factura?",
    EUROS, bill, (per_unit + fixed_fee) * F(121, 100),
    f"El consumo cuesta {eur(energy)} (100, 150 y {used - 250} kWh en cada tramo). Con la cuota son "
    f"{eur(energy + fixed_fee)}, y con el {tax} % de impuestos, {eur(bill)}.")

wall, door, window = (F("5.60"), F("2.50")), (F("0.80"), F("2.10")), (F("1.20"), F("1.10"))
coats, cover, tin, tin_price = 2, 9, F("0.75"), F("11.90")
area = wall[0] * wall[1] - door[0] * door[1] - window[0] * window[1]
litres = area * coats / cover
tins = ceil(litres / tin)
enough = next(n for n in range(1, 50) if n * tin * cover >= area * coats)
add("pintar-pared-botes", 2, "superficies",
    f"Vas a pintar una pared de {es(wall[0])} m de largo y {es(wall[1])} m de alto. En ella hay una "
    f"puerta de {es(door[0])} m por {es(door[1])} m y una ventana de {es(window[0])} m por "
    f"{es(window[1])} m, que no se pintan. Quieres dar dos manos, y con un litro de pintura se cubren "
    f"{cover} m² con una mano. La pintura se vende solo en botes de {es(tin)} litros, a {eur(tin_price)} "
    "el bote. ¿Cuánto te cuesta la pintura si compras los botes justos para terminar?",
    EUROS, tins * tin_price, enough * tin_price,
    f"Quedan {es(area)} m² por pintar, {es(area * coats)} m² con las dos manos, y cada bote cubre "
    f"{es(tin * cover)} m². Hacen falta {tins} botes: {tins} × {eur(tin_price)} = {eur(tins * tin_price)}.")

small, big, flour = 20, 26, 200
add("bizcocho-molde-mayor", 2, "proporciones",
    f"Una receta de bizcocho para un molde redondo de {small} cm de diámetro lleva {flour} g de harina. "
    f"Tu molde también es redondo, pero mide {big} cm de diámetro, y quieres que el bizcocho quede con la "
    "misma altura que el original. Si todos los ingredientes aumentan en la misma proporción que el "
    "volumen, ¿cuántos gramos de harina necesitas?",
    ENTERO, flour * F(big, small) ** 2, F(flour, (small // 2) ** 2) * (big // 2) ** 2,
    f"Con la misma altura, el volumen crece como el cuadrado del diámetro: ({big}/{small})² = "
    f"{es(F(big, small) ** 2)}, y {flour} × {es(F(big, small) ** 2)} = {es(flour * F(big, small) ** 2)} g.")

days, single, pass10, month_pass = 13, F("3.80"), F("29.50"), F(92)
trips = 2 * days
options = {(packs, max(0, trips - 10 * packs)): packs * pass10 + max(0, trips - 10 * packs) * single
           for packs in range(4)}
cheapest = min(min(options.values()), month_pass)
greedy = min(trips // 10 * pass10 + trips % 10 * single, (trips // 10 + 1) * pass10, month_pass)
best = min(options, key=options.get)
add("billetes-tren-mes", 2, "comparar-tarifas",
    f"Este mes Ilse irá a trabajar en tren {days} días, con un viaje de ida y otro de vuelta cada día. "
    f"Puede comprar billetes sencillos a {eur(single)}, bonos de 10 viajes a {eur(pass10)} (los viajes "
    f"que sobren se pierden) o un abono mensual sin límite de viajes por {eur(month_pass)}. Los "
    "sencillos y los bonos se pueden combinar. ¿Cuál es el gasto mínimo para hacer todos sus viajes?",
    EUROS, cheapest, greedy,
    f"Son {trips} viajes. Lo más barato son {best[0]} bonos y {best[1]} sencillos: {eur(cheapest)}. "
    f"Tres bonos cuestan {eur(3 * pass10)}; el abono, {eur(month_pass)}; y todo con sencillos, "
    f"{eur(trips * single)}.")

january, step, withdrawn = 40, 15, 300
deposits = [january + step * n for n in range(12)]
balance = 0
for number, deposit in enumerate(deposits, 1):
    balance += deposit - (withdrawn if number == 8 else 0)
add("reto-de-ahorro-creciente", 2, "ahorro",
    f"Tomasz empieza el año sin ahorros y se propone un reto: en enero guarda {january} € y cada mes "
    f"guarda {step} € más que el mes anterior. Cumple todos los meses, pero a finales de agosto saca "
    f"{withdrawn} € para reparar la lavadora. ¿Cuántos euros tiene ahorrados al terminar diciembre?",
    ENTERO, balance, F(deposits[0] + deposits[-1], 2) * 12 - withdrawn,
    f"Las aportaciones van de {deposits[0]} € en enero a {deposits[-1]} € en diciembre y suman "
    f"{sum(deposits)} €; al restar los {withdrawn} € quedan {balance} €.")

every, drops_ml, leak_days = 2, 20, 30
drops = leak_days * 24 * 60 * 60 // every
add("grifo-que-gotea", 2, "conversion-de-unidades",
    f"Un grifo mal cerrado pierde una gota cada {every} segundos, de día y de noche. Hacen falta "
    f"{drops_ml} gotas para llenar un mililitro. ¿Cuántos litros de agua se pierden en {leak_days} días "
    "completos?",
    DECIMAS, F(drops, drops_ml * 1000), F(60 // every, drops_ml) * 60 * 24 * leak_days / 1000,
    f"En {leak_days} días caen {thousands(drops)} gotas, que son {thousands(drops // drops_ml)} ml, es decir, "
    f"{es(F(drops, drops_ml * 1000))} litros.")

one_way, usage, fuel, toll = 230, F("6.5"), F("1.60"), F("7.40")
trip_cost = 2 * one_way * usage / 100 * fuel + 2 * toll
add("coche-compartido-feria", 2, "repartir-gastos",
    f"Cuatro compañeras van en coche a una feria que está a {one_way} km y vuelven por el mismo camino. "
    f"El coche gasta {es(usage)} litros cada 100 km, la gasolina cuesta {eur(fuel)} el litro y hay un "
    f"peaje de {eur(toll)} en cada sentido. Como Hoa pone el coche, las otras tres se reparten todos los "
    "gastos a partes iguales y ella no paga nada. ¿Cuánto paga cada una de las tres?",
    EUROS, trip_cost / 3, 2 * (one_way * usage * fuel / 100 + toll) / 3,
    f"Son {2 * one_way} km y {es(2 * one_way * usage / 100)} litros, {eur(trip_cost - 2 * toll)} de "
    f"gasolina. Con los dos peajes salen {eur(trip_cost)}, y entre tres, {eur(trip_cost / 3)}.")

bottles, price_a, price_b = 7, F("6.40"), F("5.20")
shop_a = (bottles - bottles // 3) * price_a
shop_b = (bottles - bottles // 2) * price_b + bottles // 2 * price_b / 2
loop_a = sum(0 if n % 3 == 0 else price_a for n in range(1, bottles + 1))
loop_b = sum(price_b / 2 if n % 2 == 0 else price_b for n in range(1, bottles + 1))
add("ofertas-detergente", 2, "comparar-tarifas",
    f"Necesitas exactamente {bottles} botellas de detergente y vas a comprarlas todas en la misma tienda. "
    f"En la tienda A cada botella cuesta {eur(price_a)} y hay un 3x2: por cada tres botellas pagas dos. "
    f"En la tienda B cada botella cuesta {eur(price_b)} y, de cada dos, la segunda sale a mitad de "
    "precio. ¿Cuántos euros te ahorras si eliges la tienda más barata en lugar de la otra?",
    EUROS, abs(shop_a - shop_b), max(loop_a, loop_b) - min(loop_a, loop_b),
    f"En A se pagan {bottles - bottles // 3} botellas, {eur(shop_a)}. En B, {bottles - bottles // 2} a "
    f"precio normal y {bottles // 2} a mitad, {eur(shop_b)}. La diferencia es {eur(abs(shop_a - shop_b))}.")

paid, coupon, cut = F(371), F(20), 15
original = (paid + coupon) * 100 / (100 - cut)
search = next(p for p in range(1, 2000) if F(p) * (100 - cut) / 100 - coupon == paid)
add("precio-original-lavadora", 2, "porcentaje-inverso",
    f"Por una lavadora has pagado {eur(paid)}. La tienda aplicó primero un {cut} % de descuento sobre el "
    f"precio de la etiqueta y después restó un cupón de {eur(coupon)}. ¿Qué precio marcaba la etiqueta?",
    EUROS, original, search,
    f"Antes del cupón eran {eur(paid + coupon)}, que es el {100 - cut} % del precio inicial: "
    f"{es(paid + coupon)} / {es(F(100 - cut, 100))} = {eur(original)}.")

# ---------------------------------------------------------------- level 3

night_price, food, petrol = F("97.20"), F("90.60"), F(66)
nights = {"jueves": ["Kofi", "Mirela"], "viernes": ["Kofi", "Lucía", "Mirela"],
          "sábado": ["Kofi", "Lucía", "Mirela"], "domingo": ["Kofi", "Lucía"]}
owed = dict.fromkeys(["Kofi", "Lucía", "Mirela"], F(0))
for group in nights.values():
    for who in group:
        owed[who] += night_price / len(group)
for who in owed:
    owed[who] += food / 3
for who in ("Kofi", "Mirela"):
    owed[who] += petrol / 2
put = {"Kofi": food, "Lucía": night_price * len(nights), "Mirela": petrol}
debt = {who: owed[who] - put[who] for who in owed}
assert sum(debt.values()) == 0 and debt["Kofi"] > 0 and debt["Mirela"] > 0 > debt["Lucía"]
add("cuentas-casa-rural", 3, "repartir-gastos",
    f"Kofi, Lucía y Mirela alquilan una casa rural por {eur(night_price)} la noche. El precio de cada "
    "noche se divide a partes iguales entre quienes durmieron allí esa noche:\n"
    + "\n".join(f"- {day}: {', '.join(group[:-1])} y {group[-1]}" for day, group in nights.items())
    + f"\n\nLucía pagó la casa entera. Kofi pagó la compra, {eur(food)}, que se divide a partes iguales "
    f"entre los tres. Mirela pagó la gasolina, {eur(petrol)}, que se divide a partes iguales solo entre "
    "Kofi y ella, porque Lucía fue en tren. Al volver ajustan cuentas y los dos que deben dinero se lo "
    "pagan directamente a la tercera persona. ¿Cuánto tiene que pagar Mirela?",
    EUROS, debt["Mirela"], -debt["Lucía"] - debt["Kofi"],
    f"A Mirela le corresponden {eur(night_price / 2 + 2 * night_price / 3)} de casa, {eur(food / 3)} de "
    f"compra y {eur(petrol / 2)} de gasolina, en total {eur(owed['Mirela'])}. Como ya puso "
    f"{eur(petrol)}, debe {eur(debt['Mirela'])}.")

euros, cut, buy, spent, multiple, sell, flat = F(600), 2, F("10.50"), 4635, 50, 12, F("3.50")
got = euros * (100 - cut) / 100 * buy
left = got - spent
back = floor(left / multiple) * multiple
largest = max(n for n in range(0, 7000, multiple) if spent + n <= got)
add("cambio-ida-y-vuelta", 3, "cambio-de-moneda",
    f"Linnea viaja a un país cuya moneda es el talo. A la ida entrega {eur(euros)} en una oficina que se "
    f"queda un {cut} % de comisión y cambia el resto a {fixed(buy, 2).replace('.', ',')} talos por euro. "
    f"Durante el viaje gasta {spent} talos. A la vuelta quiere cambiar a euros lo que le ha sobrado: la "
    f"oficina solo acepta cantidades que sean múltiplos de {multiple} talos, da 1 euro por cada {sell} "
    f"talos y del resultado descuenta {eur(flat)} fijos. Si Linnea cambia la mayor cantidad posible, "
    "¿cuántos euros recibe a la vuelta?",
    EUROS, F(back, sell) - flat, F(largest, sell) - flat,
    f"A la ida recibe {es(got)} talos y le sobran {es(left)}, de los que puede cambiar {back}. Son "
    f"{eur(F(back, sell))}, menos {eur(flat)}: {eur(F(back, sell) - flat)}.")

meeting, bus_first, bus_every, bus_takes = 11 * 60 + 30, 6 * 60 + 40, 25, 48
trains, train_takes, transfer, walk = [7 * 60 + 27 + 45 * n for n in range(6)], 66, 10, 12
plans = []
for bus in range(bus_first, 12 * 60, bus_every):
    for train in trains:
        if bus + bus_takes + transfer <= train and train + train_takes + walk <= meeting:
            plans.append((bus, train, train + train_takes + walk))
bus = max(plan[0] for plan in plans)
train, there = min((plan[1], plan[2]) for plan in plans if plan[0] == bus)
assert sum(1 for plan in plans if plan[0] == bus) == 1
last_train = max(t for t in trains if t <= meeting - walk - train_takes)
last_bus = bus_first + (last_train - transfer - bus_takes - bus_first) // bus_every * bus_every
add("ultimo-autobus-transbordo", 3, "horarios",
    f"Tienes una reunión en Monteclaro a las {clock(meeting)} y puedes llegar justo a esa hora, pero no "
    f"después. De tu pueblo sale un autobús cada {bus_every} minutos, el primero a las {clock(bus_first)}, "
    f"y tarda {bus_takes} minutos en llegar a la estación. Los trenes a Monteclaro salen a las "
    + ", ".join(clock(t) for t in trains[:-1]) + f" y {clock(trains[-1])}, y tardan 1 hora y "
    f"{train_takes - 60} minutos. Para cambiar del autobús al tren necesitas {transfer} minutos como "
    f"mínimo, y desde la estación de Monteclaro hasta la reunión hay {walk} minutos a pie. Coges el "
    "último autobús con el que llegas a tiempo. ¿Cuántos minutos pasan desde que sale ese autobús hasta "
    "que llegas a la reunión?",
    ENTERO, there - bus, last_train + train_takes + walk - last_bus,
    f"El último tren que sirve es el de las {clock(train)}, con el que llegas a las {clock(there)}. Para "
    f"cogerlo hay que estar en la estación a las {clock(train - transfer)}, así que vale el autobús de las "
    f"{clock(bus)}, pero no el de las {clock(bus + bus_every)}. De {clock(bus)} a {clock(there)} van "
    f"{there - bus} minutos.", category="reasoning")

bill_days, used, limits = 45, 384, [(120, F("0.11")), (100, F("0.17"))]
last_rate, discount, power, power_rate, tax = F("0.24"), 25, F("4.6"), F("0.09"), 21
size = [limit * F(bill_days, 30) for limit, _ in limits]
energy = size[0] * limits[0][1] + size[1] * limits[1][1] + (used - sum(size)) * last_rate
per_unit = sum(limits[0][1] if n <= size[0] else limits[1][1] if n <= sum(size) else last_rate
               for n in range(1, used + 1))
standing = power * power_rate * bill_days


def cents(value):
    """Nearest cent. Refuses values so close to a half cent that rounding is debatable."""
    assert abs(F(value) * 100 % 1 - F(1, 2)) > F(1, 20), value
    return F(floor(F(value) * 100 + F(1, 2)), 100)


exact = (energy * (100 - discount) / 100 + standing) * (100 + tax) / 100
again = per_unit * F(3, 4) * F(121, 100) + standing * F(121, 100)
add("factura-luz-45-dias", 3, "tarifas-por-tramos",
    f"Una factura de la luz abarca {bill_days} días y {used} kWh. La tarifa tiene tres tramos, con límites "
    f"pensados para 30 días: los primeros {limits[0][0]} kWh a {eur(limits[0][1])} cada uno, los "
    f"{limits[1][0]} siguientes a {eur(limits[1][1])} y el resto a {eur(last_rate)}. Si la factura abarca "
    "otro número de días, la cantidad de kWh de los dos primeros tramos se ajusta en proporción a los "
    f"días. El importe de la energía tiene un {discount} % de descuento. Después se suma la potencia: "
    f"{es(power)} kW contratados a {eur(power_rate)} por kW y día. Por último, se añade un {tax} % de "
    "impuestos sobre la suma de energía y potencia. No redondees los pasos intermedios: redondea solo el "
    "total, al céntimo más cercano. ¿Cuál es el total de la factura?",
    EUROS, cents(exact), cents(again),
    f"Para {bill_days} días los tramos son de {es(size[0])} y {es(size[1])} kWh, y la energía cuesta "
    f"{eur(energy)}. Con el descuento son {es(energy * F(3, 4))} €, más {eur(standing)} de potencia; con "
    f"impuestos, {es(exact)} €, que se redondean a {eur(cents(exact))}.")

initial, income, costs, rise, insurance, extra, target = 500, 1650, 1290, 45, 210, 900, 3900
names = ("enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre").split()
balance, history = initial, []
for month in range(1, 13):
    balance += income - costs - (rise if month >= 4 else 0)
    balance -= insurance if month % 3 == 0 else 0
    balance += extra if month in (6, 12) else 0
    history.append(balance)
reached = next(n for n, value in enumerate(history, 1) if value >= target)
closed = (initial + reached * (income - costs) - (reached - 3) * rise - reached // 3 * insurance
          + (reached >= 6) * extra)
add("meta-de-ahorro-con-pagos", 3, "ahorro",
    f"Priya tiene {initial} € ahorrados el 1 de enero. Cobra {income} € al mes y gasta {costs} € al mes, "
    f"pero desde abril, incluido, su gasto mensual es {rise} € más alto que en los tres primeros meses. "
    f"Además, en marzo, junio, septiembre y diciembre paga {insurance} € de seguro, y en junio y "
    f"diciembre recibe una paga extra de {extra} €. "
    "No tiene más ingresos ni gastos. Mira su saldo solo el último día de cada mes, con todos los cobros "
    f"y pagos del mes ya hechos. ¿Cuántos euros tiene al final del primer mes en que su saldo es de "
    f"{target} € o más?",
    ENTERO, history[reached - 1], closed,
    f"Ahorra {income - costs} € al mes hasta marzo y {income - costs - rise} € desde abril, aparte del "
    f"seguro y la paga extra. En {names[reached - 2]} acaba con {history[reached - 2]} €, todavía por "
    f"debajo de {target} €, y en {names[reached - 1]} con {history[reached - 1]} €.")

if __name__ == "__main__":
    levels = [family["difficulty"] for _, family in PROBLEMS]
    assert len(PROBLEMS) == 20 and [levels.count(n) for n in (1, 2, 3)] == [5, 10, 5]
    title = "Problemas cotidianos con números"
    summary = ("Cuentas del día a día: descuentos, facturas, recetas, viajes y ahorro. "
               "Mide si el modelo encadena varios pasos y llega al resultado exacto.")
    assert len(title) <= 60 and 60 <= len(summary) <= 200
    write(name="problemas-cotidianos", version=2, title=title, summary=summary, language="es",
          tags=["matematicas", "vida-diaria", "espanol"], problems=PROBLEMS,
          source="Original questions, generated by catalog/authoring/problemas_cotidianos.py",
          selection="Everyday problems from fixed data; every answer is computed with exact fractions "
                    "and checked by a second calculation.")
