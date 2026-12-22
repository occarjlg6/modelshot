"""Build the "text-to-json" listing: pull stated fields out of messy messages.

Each message is rendered from the data below and each reference is computed from
the same data, so the two cannot disagree. Run: python3 catalog/authoring/text_to_json.py
"""
import json
from datetime import date, datetime, timedelta

from listing import problem, write

KINDS = {
    "string": str,
    "integer": int,
    "boolean": bool,
    "array of strings": list,
    "string or null": (str, type(None)),
    "integer or null": (int, type(None)),
}
PROBLEMS = []


def money(cents):
    return f"{cents // 100}.{cents % 100:02d}"


def day(d, weekday=True):
    text = f"{d.day} {d:%B} {d.year}"
    return f"{d:%A} {text}" if weekday else text


def extract(id, skill, level, intro, message, fields, rationale, computed=(), says=None, silent=None):
    """Add one question. `fields` holds (key, type, meaning, value) in prompt order.

    Text values must occur word for word in the message, except for the keys in
    `computed` (dates, times and labels that the reader has to work out). Every
    true, false or null needs either the words that settle it, in `says`, or the
    words that must be missing from the message, in `silent`.
    """
    says, silent = says or {}, silent or {}
    assert 4 <= len(fields) <= 8, id
    keys = {key for key, *_ in fields}
    assert not says.keys() & silent.keys() and says.keys() | silent.keys() <= keys, id
    assert all(words in message for words in says.values()), id
    assert not any(word in message.lower() for words in silent.values() for word in words), id
    for key, kind, _, value in fields:
        assert isinstance(value, KINDS[kind]), (id, key)
        assert isinstance(value, bool) == (kind == "boolean"), (id, key)
        if value is None or isinstance(value, bool):
            assert key in says or value is None and key in silent, (id, key)
        if key in computed:
            continue
        for text in value if isinstance(value, list) else [value]:
            assert not isinstance(text, str) or text in message, (id, key, text)
    listed = "\n".join(f"- {key} ({kind}): {meaning}" for key, kind, meaning, _ in fields)
    prompt = (
        f"{intro}\n\n--- start ---\n{message.strip()}\n--- end ---\n\n"
        f"Return one JSON object with exactly these keys:\n{listed}\n\n"
        "Copy names and codes exactly as they are written. "
        "Answer only with the JSON object: no code fence and no text before or after it."
    )
    reference = json.dumps({key: value for key, _, _, value in fields}, ensure_ascii=False)
    PROBLEMS.append(problem(id, "data", skill, level, "json_fields", prompt, reference, rationale))


# ---------------------------------------------------------------- level 1

def stationery_order():
    lines = [(3, "sketchbooks"), (2, "pencil tins")]
    arrive = date(2027, 5, 14)
    wanted = " and ".join(f"{n} {what}" for n, what in lines)
    total = sum(n for n, _ in lines)
    extract(
        "stationery-order", "order-email", 1,
        "A small stationery shop received this email.",
        f"""
Hi there,

this is Ingrid Solheim. Please send me {wanted}. My order number is PK-2071. \
Could you wrap everything as a gift? It has to arrive on {day(arrive)}.
I don't have a discount code this time.

Thanks,
Ingrid
""",
        [
            ("customer", "string", "first name and surname", "Ingrid Solheim"),
            ("order_number", "string", "the order number", "PK-2071"),
            ("total_items", "integer", "the sum of all quantities ordered", total),
            ("gift_wrap", "boolean", "true if gift wrapping is requested", True),
            ("delivery_date", "string", "the requested arrival date as YYYY-MM-DD", arrive.isoformat()),
            ("discount_code", "string or null", "the discount code, or null if there is none", None),
        ],
        f"The quantities add up to {' + '.join(str(n) for n, _ in lines)} = {total}. "
        "The email says there is no discount code, so that field is null.",
        computed=("delivery_date",),
        says={"gift_wrap": "Could you wrap everything as a gift?", "discount_code": "I don't have a discount code"},
    )


def cafe_receipt():
    lines = [(2, "Mint tea", 320), (1, "Carrot cake", 475), (3, "Cheese roll", 290)]
    total = sum(n * price for n, _, price in lines)
    printed = "\n".join(f"{n} x {what:<14}{money(n * price):>7}" for n, what, price in lines)
    extract(
        "cafe-receipt", "receipt", 1,
        "This is the text of a cafe receipt.",
        f"""
RECEIPT C-0418
Table 7          Served by: Oluwaseun
------------------------
{printed}
------------------------
{'TOTAL':<18}{money(total):>7}
Paid by card
Points earned today: 17
Thank you and see you soon!
""",
        [
            ("receipt_number", "string", "the receipt number", "C-0418"),
            ("table", "integer", "the table number", 7),
            ("items", "array of strings", "the product names in printed order, without quantity or price",
             [what for _, what, _ in lines]),
            ("total_cents", "integer", "the total in cents, so 5.20 would be 520", total),
            ("paid_by_card", "boolean", "true if the bill was paid by card", True),
            ("tip_cents", "integer or null", "the tip in cents, or null if the receipt shows no tip", None),
        ],
        f"The line amounts add up to the printed total of {money(total)}, which is {total} cents. "
        "No tip is printed, so that field is null, and the points are not needed.",
        says={"table": "Table 7 ", "paid_by_card": "Paid by card"},
        silent={"tip_cents": ["tip", "gratuity"]},
    )


def night_baker():
    start, hours, pay = date(2027, 9, 1), 32, 1650
    languages = ["English", "Portuguese"]
    extract(
        "night-baker-job", "job-posting", 1,
        "Read this job posting and fill in a record for a job board.",
        f"""
NIGHT BAKER WANTED

Brindlemoor Bakery is growing and needs one more pair of hands from {day(start, weekday=False)}. \
You will work {hours} hours a week, every other weekend included, and earn {money(pay)} per hour. \
You speak {' and '.join(languages)}. A driving licence is not necessary, as the bakery is next to \
the tram stop. There is no closing date: we stop looking when we have found the right person.

Write to jobs@example.com and tell us about your favourite bread.
""",
        [
            ("employer", "string", "the name of the business", "Brindlemoor Bakery"),
            ("start_date", "string", "the first working day as YYYY-MM-DD", start.isoformat()),
            ("hours_per_week", "integer", "the weekly working hours", hours),
            ("hourly_pay_cents", "integer", "the pay per hour in cents, so 9.80 would be 980", pay),
            ("languages", "array of strings", "the languages required, in the order mentioned", languages),
            ("weekend_work", "boolean", "true if the job includes any weekend work", True),
            ("driving_licence_required", "boolean", "true if a driving licence is required", False),
            ("closing_date", "string or null",
             "the last day to apply as YYYY-MM-DD, or null if there is none", None),
        ],
        f"Every field is stated directly: {money(pay)} per hour is {pay} cents, every other weekend counts "
        "as weekend work, and the posting says there is no closing date.",
        computed=("start_date",),
        says={"weekend_work": "every other weekend included",
              "driving_licence_required": "A driving licence is not necessary",
              "closing_date": "There is no closing date"},
    )


def bicycle_service():
    old, new, price = datetime(2027, 3, 9, 10, 0), datetime(2027, 3, 11, 15, 30), 4500
    extract(
        "bicycle-service-moved", "appointment", 1,
        "A bicycle workshop sent this message to a customer.",
        f"""
Dear Mr Okonkwo,

we are sorry, but we have to move your bicycle service.

Old appointment: {day(old)} at {old:%H:%M}
New appointment: {day(new)} at {new:%H:%M}

Linnea will look after your bicycle. The price stays at {money(price)}, and you pay when you \
pick the bicycle up. Please bring the key of your lock.
""",
        [
            ("customer_surname", "string", "the surname of the customer, without a title", "Okonkwo"),
            ("date", "string", "the date that is valid now, as YYYY-MM-DD", new.date().isoformat()),
            ("time", "string", "the time that is valid now, as HH:MM on the 24-hour clock", f"{new:%H:%M}"),
            ("mechanic", "string or null", "the first name of the mechanic, or null if nobody is named", "Linnea"),
            ("price_cents", "integer", "the price in cents, so 12.00 would be 1200", price),
            ("already_paid", "boolean", "true if the customer has already paid", False),
        ],
        f"Only the new appointment counts: {day(new)} at {new:%H:%M}. "
        "Payment happens at pick-up, so nothing has been paid yet.",
        computed=("date",),
        says={"already_paid": "you pay when you pick the bicycle up"},
    )


# ---------------------------------------------------------------- level 2

def garden_order():
    # name -> [first quantity, final quantity, unit price in cents]
    lines = {
        "clay pots": [12, 15, 450],
        "bags of compost": [6, 6, 825],
        "watering cans": [3, 0, 1190],
        "packets of bean seeds": [20, 20, 175],
    }
    delivery = 900
    listed = "\n".join(f"- {n} {what} at {money(price)} each" for what, (n, _, price) in lines.items())
    kept = [what for what, (_, n, _) in lines.items() if n]
    dropped = [what for what, (_, n, _) in lines.items() if not n]
    goods = sum(n * price for _, n, price in lines.values())
    first, final, _ = lines["clay pots"]
    extract(
        "garden-order-corrected", "order-email", 2,
        "This order arrived by email. Record what the customer wants in the end.",
        f"""
Good morning,

please prepare this order for our community garden:

{listed}

Two changes after talking to the others: we need {final} clay pots, not {first}. And please leave out \
the {dropped[0]} completely, we found some in the shed.

Delivery is {money(delivery)} for the whole order, as always.

Best wishes,
Rashid Tolibzoda
""",
        [
            ("contact", "string", "first name and surname of the sender", "Rashid Tolibzoda"),
            ("products", "array of strings",
             "the products still ordered, in list order, worded as in the list between the quantity and \"at\"",
             kept),
            ("cancelled", "array of strings", "the products no longer wanted, worded in the same way", dropped),
            ("clay_pots", "integer", "the final number of clay pots", final),
            ("goods_cents", "integer",
             "the price of all goods still ordered, without delivery, in cents (7.30 would be 730)", goods),
            ("total_cents", "integer", "the same amount plus delivery, in cents", goods + delivery),
        ],
        "The goods are " + " + ".join(f"{n} x {money(p)}" for _, n, p in lines.values() if n)
        + f" = {money(goods)}. Adding {money(delivery)} for delivery gives {money(goods + delivery)}.",
    )


def printer_chat():
    opened = datetime(2027, 2, 3, 9, 2)
    ticket, wrong, right = 58213, "E-47", "E-41"
    talk = [
        (0, "Leilani Kahale", "Hello, our label printer stopped working this morning."),
        (0, "System", f"Ticket {ticket} opened."),
        (5, "Tomasz (support)", "Sorry to hear that. Which error code is on the display?"),
        (7, "Leilani Kahale", f"It says {wrong}."),
        (8, "Tomasz (support)", f"I have no {wrong} in my list. Could you look again, please?"),
        (11, "Leilani Kahale", f"You are right, the light was bad. It is {right}."),
        (12, "Tomasz (support)",
         "Thank you, that is a blocked roller. If cleaning does not help, I will order a new roller for you. "
         "Please open the cover, wipe the roller and close it again."),
        (24, "Leilani Kahale", "Done. It prints again, wonderful!"),
        (26, "Tomasz (support)", "Great, then no new roller is needed. Have a nice day."),
        (27, "System", f"Ticket {ticket} closed."),
    ]
    chat = "\n".join(f"[{opened + timedelta(minutes=m):%H:%M}] {who}: {text}" for m, who, text in talk)
    reply = next(m for m, who, _ in talk if "support" in who)
    closed = next(m for m, _, text in talk if text.endswith("closed."))
    extract(
        "printer-support-chat", "support-chat", 2,
        "Summarise this support chat as a record for the ticket system.",
        chat,
        [
            ("ticket", "integer", "the ticket number", ticket),
            ("customer", "string", "first name and surname of the customer", "Leilani Kahale"),
            ("error_code", "string", "the code that was really on the display", right),
            ("first_reply_minutes", "integer",
             "minutes from the customer's first message to the first message from support", reply),
            ("open_minutes", "integer", "minutes from the opening to the closing of the ticket", closed),
            ("solved", "boolean", "true if the printer works at the end", True),
            ("part_ordered", "string or null", "the spare part that was ordered, or null if none was", None),
        ],
        f"The customer corrects {wrong} to {right}. Support first writes {reply} minutes after the first message, "
        f"the ticket closes after {closed} minutes, and the new roller was never ordered.",
        says={"solved": "It prints again", "part_ordered": "no new roller is needed"},
    )


def library_meeting():
    held = date(2027, 1, 18)
    follow = held + timedelta(weeks=3)
    noted, wrong, right = ["Priya", "Mateusz", "Chloe", "Yusuf"], "Chloe", "Amara"
    present = sorted(right if name == wrong else name for name in noted)
    owners = {"door sign": "Mateusz", "newsletter": "Yusuf"}
    swapped = dict(zip(owners, reversed(owners.values())))
    asked, approved = 50000, 35000
    extract(
        "library-meeting-notes", "meeting-notes", 2,
        "These are the rough notes of a meeting in a neighbourhood library.",
        f"""
Meeting of {day(held)}
Present: {', '.join(noted)}. Henrik sent his apologies.

1) Reading corner. Priya asked for {money(asked)}. After some discussion {money(approved)} was approved.
2) Door sign: {owners['door sign']} orders it. Newsletter: {owners['newsletter']} writes it.
3) Summer opening hours: long discussion, no decision. Back on the list next time.
4) Any other business: {owners['door sign']} and {owners['newsletter']} swap their two tasks from point 2.

Next meeting: same weekday, three weeks after this one.

Correction added later: {wrong} was not there, I mixed her up with {right}, who was.
""",
        [
            ("meeting_date", "string", "the date of this meeting as YYYY-MM-DD", held.isoformat()),
            ("present", "array of strings", "the first names of everybody who was really there, from A to Z", present),
            ("approved_cents", "integer",
             "the amount approved for the reading corner in cents (8.00 would be 800)", approved),
            ("door_sign", "string", "the first name of the person who orders the door sign in the end",
             swapped["door sign"]),
            ("newsletter", "string", "the first name of the person who writes the newsletter in the end",
             swapped["newsletter"]),
            ("opening_hours_decided", "boolean", "true if the summer opening hours were decided", False),
            ("next_meeting", "string or null",
             "the date of the next meeting as YYYY-MM-DD, or null if it cannot be known", follow.isoformat()),
        ],
        f"The correction replaces {wrong} with {right}, and point 4 swaps the two tasks of point 2. "
        f"Three weeks after {day(held)} is {day(follow)}.",
        computed=("meeting_date", "next_meeting"),
        says={"opening_hours_decided": "Summer opening hours: long discussion, no decision"},
    )


def delivery_note():
    # code, ordered, printed as delivered, handed over later
    rows = [("KX-118", 40, 40, 0), ("KX-204", 50, 40, 10), ("MB-330", 24, 18, 0),
            ("MB-771", 12, 12, 0), ("TR-095", 60, 45, 0)]
    broken, rest = 2, date(2027, 4, 23)
    late_code, late = next((code, extra) for code, _, _, extra in rows if extra)
    table = "\n".join(f"{code:<10}{want:>7}{got:>11}" for code, want, got, _ in rows)
    ordered = sum(want for _, want, _, _ in rows)
    delivered = sum(got + extra for _, _, got, extra in rows)
    short = [code for code, want, got, extra in rows if got + extra < want]
    extract(
        "delivery-note-shortage", "delivery-note", 2,
        "A warehouse scanned this delivery note, including the handwritten remarks at the bottom.",
        f"""
DELIVERY NOTE DN-30965

{'Code':<10}{'Ordered':>7}{'Delivered':>11}
{table}

Handwritten:
- The driver found another box with {late} pieces of {late_code} in the van and gave it to us. \
The table above was printed before that.
- {broken} pieces of MB-771 have a cracked lid. We keep them anyway.
- Whatever is still missing will come on {day(rest)}.
Received by: Tevita Moalapau
""",
        [
            ("note_number", "string", "the number of the delivery note", "DN-30965"),
            ("units_ordered", "integer", "all pieces ordered, over all codes", ordered),
            ("units_delivered", "integer",
             "all pieces received that day, over all codes, damaged pieces included", delivered),
            ("short_codes", "array of strings",
             "the codes of which fewer pieces were received than ordered, in table order", short),
            ("damaged_units", "integer", "the number of damaged pieces", broken),
            ("received_by", "string", "first name and surname of the person who received the goods", "Tevita Moalapau"),
            ("rest_date", "string or null",
             "the date for the missing pieces as YYYY-MM-DD, or null if none is given", rest.isoformat()),
        ],
        f"The extra box completes {late_code}, so {delivered} of {ordered} pieces arrived and only "
        f"{' and '.join(short)} are short. Cracked lids still count as delivered.",
        computed=("rest_date",),
    )


def island_trip():
    out, back = date(2027, 10, 4), date(2027, 10, 8)

    def at(hour, minute):
        return datetime(2027, 10, 4, hour, minute)

    train_dep, train_arr = at(8, 12), at(11, 47)
    ferry_dep, ferry_arr, delay = at(13, 5), at(14, 50), timedelta(minutes=40)
    codes = {"train": "RT5K2", "ferry": "FB90Q", "hotel": "HS771", "return": "FC12M"}
    current = dict(codes, ferry="FB93T")
    wait = int((ferry_dep + delay - train_arr).total_seconds()) // 60
    arrival = ferry_arr + delay
    extract(
        "island-trip", "travel-itinerary", 2,
        "A travel desk sent this itinerary. All times are local and the whole trip is in one time zone.",
        f"""
Hello Esperanza,

here is your trip to Skerrow Island:

1. Train, booking {codes['train']}, {day(out)}
   Ostermill {train_dep:%H:%M} - Port Wendel {train_arr:%H:%M}
2. Ferry, booking {codes['ferry']}, {day(out)}
   Port Wendel {ferry_dep:%H:%M} - Skerrow Island {ferry_arr:%H:%M}
3. Hotel Tidewhistle, booking {codes['hotel']}, from {day(out)} to {day(back)}
4. Ferry back, booking {codes['return']}, {day(back)}, 16:20

PLEASE NOTE, news from the ferry company today: the ferry in point 2 now leaves \
{int(delay.total_seconds()) // 60} minutes later. The crossing takes as long as before. Your booking {codes['ferry']} has been \
replaced by {current['ferry']}. The ferry back does not change.

Have a good trip!
""",
        [
            ("traveller", "string", "the first name of the traveller", "Esperanza"),
            ("train_departure", "string", "departure of the train as HH:MM", f"{train_dep:%H:%M}"),
            ("wait_minutes", "integer",
             "minutes between the arrival of the train and the departure of the first ferry, after the change", wait),
            ("island_arrival", "string", "arrival on the island as HH:MM, after the change", f"{arrival:%H:%M}"),
            ("hotel_nights", "integer", "the number of nights in the hotel", (back - out).days),
            ("bookings", "array of strings", "the booking codes that are valid now, in the order of the four points",
             list(current.values())),
            ("return_date", "string", "the date of the ferry back as YYYY-MM-DD", back.isoformat()),
        ],
        f"The ferry now leaves at {ferry_dep + delay:%H:%M}, which is {wait} minutes after the train arrives at "
        f"{train_arr:%H:%M}, and lands at {arrival:%H:%M}. The new code {current['ferry']} replaces {codes['ferry']}.",
        computed=("island_arrival", "return_date"),
    )


def fair_expenses():
    first, last = date(2027, 5, 11), date(2027, 5, 13)
    middle = first + timedelta(days=1)
    train, lunch_one, taxi, lunch_two, museum = 3860, 1420, 2200, 1275, 900
    assert taxi % 2 == 0
    transport = train + taxi // 2 + train
    claim = transport + lunch_one + lunch_two
    extract(
        "trade-fair-expenses", "expense-claim", 2,
        "An employee wrote this message to claim travel costs.",
        f"""
Hi Dagny,

here are my costs for the trade fair, {day(first)} to {day(last)}.

{first:%A}: train there {money(train)}, lunch {money(lunch_one)}.
{middle:%A}: taxi {money(taxi)} and lunch {money(lunch_two)}. I shared the taxi with Kofi, who has already given me \
his half, so please only count my half.
{last:%A}: train back {money(train)}. I also went to a museum for {money(museum)}, but that was private, so I am \
not claiming it.

I have lost the receipt for the lunch on {middle:%A}. All the other receipts are attached.

Thank you!
Devika Pallath
""",
        [
            ("claimant", "string", "first name and surname of the sender", "Devika Pallath"),
            ("first_day", "string", "the first day of the trip as YYYY-MM-DD", first.isoformat()),
            ("days", "integer", "the length of the trip in days, first and last day included", (last - first).days + 1),
            ("transport_cents", "integer",
             "the train and taxi costs that the sender claims, in cents (6.40 would be 640)", transport),
            ("claim_cents", "integer",
             "everything that the sender claims, with or without a receipt, in cents", claim),
            ("missing_receipts", "array of strings",
             "one entry per lost receipt: the English weekday, a space and the item, such as \"Monday hotel\"",
             [f"{middle:%A} lunch"]),
            ("advance_cents", "integer or null",
             "an advance payment already received from the employer, in cents, or null if none is mentioned", None),
        ],
        f"Transport is {money(train)} + {money(taxi // 2)} + {money(train)} = {money(transport)}. The two lunches bring "
        f"it to {money(claim)}, because the one without a receipt is claimed too. The museum is private, and Kofi's half is not an advance from the employer.",
        computed=("first_day", "missing_receipts"),
        silent={"advance_cents": ["advance", "prepaid", "in cash"]},
    )


def cabin_chat():
    start, end, later = date(2027, 8, 20), date(2027, 8, 24), date(2027, 8, 25)
    night, cleaning, dog, deposit = 9500, 6000, 1500, 15000
    nights = (later - start).days
    total = nights * night + cleaning
    extract(
        "cabin-booking-chat", "booking-chat", 2,
        "Two people arrange a stay in a holiday cabin by chat. Record the booking as it stands at the end.",
        f"""
Obinna: Hi! Is the cabin free from {start.day} to {day(end, weekday=False)}? We are 4 adults.
Marit: Hello! Yes, it is. {money(night)} per night for the whole cabin, plus {money(cleaning)} once for cleaning.
Obinna: Perfect. Oh, my sister would like to come as well, with her two children. Is there room?
Marit: Sure, there are 8 beds. Any pets? A dog is {money(dog)} extra for the whole stay.
Obinna: Yes, one dog.
Obinna: One more question, could we stay a night longer, until the {later.day}th?
Marit: That works, the cabin is free until the {later.day + 2}th.
Obinna: Great, then until the {later.day}th, please. And my neighbour has just offered to look after the dog, so he stays at home.
Marit: Fine, no dog then. Please send {money(deposit)} as a deposit today and pay the rest when you arrive.
Obinna: Will do. See you in August!
""",
        [
            ("guest", "string", "the first name of the person who books", "Obinna"),
            ("adults", "integer", "the final number of adults", 4 + 1),
            ("children", "integer", "the final number of children", 2),
            ("check_out", "string", "the final day of departure as YYYY-MM-DD", later.isoformat()),
            ("nights", "integer", "the final number of nights", nights),
            ("dog", "boolean", "true if a dog comes along", False),
            ("total_cents", "integer", "the price of the whole stay in cents (75.00 would be 7500)", total),
            ("rest_on_arrival_cents", "integer", "what is left to pay on arrival, in cents", total - deposit),
        ],
        f"The sister is the fifth adult. {nights} nights x {money(night)} + {money(cleaning)} cleaning = {money(total)}, "
        f"without the dog. After the deposit of {money(deposit)}, {money(total - deposit)} is left.",
        computed=("check_out",),
        says={"adults": "We are 4 adults", "children": "my sister would like to come as well, with her two children",
              "dog": "no dog then"},
    )


# ---------------------------------------------------------------- level 3

def workshop_reply():
    written, event = date(2027, 6, 2), date(2027, 6, 17)
    start, end, shift = datetime(2027, 6, 17, 9, 30), datetime(2027, 6, 17, 13, 0), timedelta(minutes=30)
    before, people, speakers = 22, 26, 2
    lunch, hire = 1250, 18000
    lunches = people + speakers
    total = hire + lunches * lunch
    extract(
        "workshop-room-reply", "email-thread", 3,
        "This is a reply with the earlier message quoted below it. Record the booking that is valid after the reply.",
        f"""
Hello Bram,

thank you, almost everything in your summary is right. Three things have changed since then:
- We will be {people} people.
- We start half an hour later. The end stays the same.
- Nobody needs the projector any more.

Please keep one lunch per person and add {speakers} more for our speakers, who are not included in my number.

Kind regards,
Nomvula

On {day(written)} Bram wrote:
> Hello Nomvula,
> here is what I have noted for {day(event)}:
> Room: Heron (Kestrel, your first choice, is already taken that day)
> Time: {start:%H:%M} to {end:%H:%M}
> People: {before}
> Projector: yes, free of charge
> Lunch: {money(lunch)} per person
> Room hire: {money(hire)} for the day
> Is that correct?
> Bram
""",
        [
            ("room", "string", "the name of the booked room", "Heron"),
            ("date", "string", "the day of the event as YYYY-MM-DD", event.isoformat()),
            ("start_time", "string", "the start as HH:MM on the 24-hour clock", f"{start + shift:%H:%M}"),
            ("end_time", "string", "the end as HH:MM on the 24-hour clock", f"{end:%H:%M}"),
            ("people", "integer", "the number of people without the speakers", people),
            ("lunches", "integer", "the number of lunches to prepare", lunches),
            ("projector", "boolean", "true if a projector is still needed", False),
            ("total_cents", "integer", "room hire plus all lunches, in cents (90.00 would be 9000)", total),
        ],
        f"The reply overrides the quoted message: the start moves to {start + shift:%H:%M} and {people} + {speakers} = "
        f"{lunches} lunches are needed. {money(hire)} + {lunches} x {money(lunch)} = {money(total)}.",
        computed=("date", "start_time"),
        says={"projector": "Nobody needs the projector any more"},
    )


def lunch_group():
    menu = {"lentil soup": 580, "falafel wrap": 740, "noodle bowl": 890, "lemonade": 250}
    orders = {}

    def put(who, *items):
        return lambda: orders.__setitem__(who, list(items))

    talk = [
        ("Aiko", "I am ordering lunch for Thursday. The menu: "
         + ", ".join(f"{dish} {money(price)}" for dish, price in menu.items()) + ".", None),
        ("Aiko", "A noodle bowl for me.", put("Aiko", "noodle bowl")),
        ("Ravi", "Falafel wrap and a lemonade, please.", put("Ravi", "falafel wrap", "lemonade")),
        ("Zofia", "Lentil soup for me.", put("Zofia", "lentil soup")),
        ("Emeka", "The same as Ravi.", lambda: orders.__setitem__("Emeka", list(orders["Ravi"]))),
        ("Lucia", "One lentil soup and one lemonade. And a second soup, I will take it home.",
         put("Lucia", "lentil soup", "lemonade", "lentil soup")),
        ("Zofia", "The noodle bowl sounds better. I will have that instead of the soup.", put("Zofia", "noodle bowl")),
        ("Ravi", "No lemonade for me after all, just the wrap.", lambda: orders["Ravi"].remove("lemonade")),
        ("Aiko", "Emeka, does yours change too?", None),
        ("Emeka", "No, I still want both things.", None),
        ("Tariq", "I have brought my own food, nothing for me, thanks.", None),
        ("Lucia", "Sorry, I have to leave early on Thursday. Please cancel everything of mine.",
         lambda: orders.pop("Lucia")),
        ("Zofia", "Then I will take one of those soups as well, on top of my bowl.",
         lambda: orders["Zofia"].append("lentil soup")),
        ("Aiko", "All noted. I will collect everything at 12:40.", None),
    ]
    for _, _, action in talk:
        if action:
            action()
    bought = [dish for items in orders.values() for dish in items]
    total = sum(menu[dish] for dish in bought)
    extract(
        "group-lunch-order", "group-chat", 3,
        "Colleagues order lunch in a group chat. Later messages change earlier ones. Work out the final order.",
        "\n".join(f"{who}: {text}" for who, text, _ in talk),
        [
            ("people", "array of strings", "the names of everybody with at least one item in the final order, from A to Z",
             sorted(orders)),
            ("lentil_soups", "integer", "the final number of lentil soups", bought.count("lentil soup")),
            ("falafel_wraps", "integer", "the final number of falafel wraps", bought.count("falafel wrap")),
            ("noodle_bowls", "integer", "the final number of noodle bowls", bought.count("noodle bowl")),
            ("lemonades", "integer", "the final number of lemonades", bought.count("lemonade")),
            ("total_cents", "integer", "the price of the final order in cents (3.10 would be 310)", total),
            ("pickup_time", "string", "when the food is collected, as HH:MM", "12:40"),
        ],
        "Final order: " + "; ".join(f"{who} {' + '.join(items)}" for who, items in sorted(orders.items()))
        + f". Together that is {money(total)}.",
    )


def shelf_invoice():
    issued, term = date(2027, 2, 26), 30
    lines = [("Oak shelves", 4, 6250), ("Wall brackets", 16, 375), ("Fitting, per hour", 3, 4800), ("Delivery", 1, 1800)]
    percent, returned, deposit = 10, 4, 12000
    price = {what: cents for what, _, cents in lines}
    table = "\n".join(f"{what:<20}{n:>3} x {money(p):>6}{money(n * p):>10}" for what, n, p in lines)
    subtotal = sum(n * p for _, n, p in lines)
    shelves = lines[0][1] * lines[0][2]
    assert shelves * percent % 100 == 0
    discount = shelves * percent // 100
    credit = returned * price["Wall brackets"]
    owed = subtotal - discount - credit - deposit
    due = issued + timedelta(days=term)
    extract(
        "shelf-invoice", "invoice", 3,
        "Work out from this invoice and its cover note what the customer still has to pay. All prices include tax.",
        f"""
Dear Ms Haugen,

please find the invoice for your new shelves below. The table shows the full prices. It does not \
yet take three things into account: the {percent}% discount we promised you on the oak shelves (only on \
those), the {returned} wall brackets you gave back, which we credit at the price in the table, and the \
deposit of {money(deposit)} that you paid in January.

INVOICE 2027-0316
Issued on {day(issued, weekday=False)}, payable within {term} days
{table}
{'Sum of the table':<32}{money(subtotal):>10}

Regards,
Joaquim, Quillhaven Joinery
""",
        [
            ("invoice_number", "string", "the invoice number", "2027-0316"),
            ("due_date", "string", f"the issue date plus {term} calendar days, as YYYY-MM-DD", due.isoformat()),
            ("discount_cents", "integer", "the discount as a positive amount in cents (4.20 would be 420)", discount),
            ("credit_cents", "integer", "the credit for the returned brackets as a positive amount in cents", credit),
            ("amount_due_cents", "integer", "what the customer still has to pay, in cents", owed),
            ("customer_reference", "string or null",
             "an order reference given by the customer, or null if there is none", None),
        ],
        f"{money(subtotal)} - {money(discount)} discount - {money(credit)} credit - {money(deposit)} deposit = "
        f"{money(owed)}. {term} days after {day(issued, weekday=False)} is {day(due, weekday=False)}.",
        computed=("due_date",),
        silent={"customer_reference": ["reference", "your order", "order number"]},
    )


def front_desk_rota():
    monday = date(2027, 6, 7)
    names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"]
    assert f"{monday:%A}" == names[0]
    rota = dict(zip(names, ["Farah", "Diego", "Mei", "Samuel", "Farah"]))
    staff = set(rota.values())
    plan = "\n".join(f"{name}: {who}" for name, who in rota.items())
    talk = [
        ("Diego", "Tuesday is difficult for me. Mei, can we swap our days?", {}),
        ("Mei", "Yes, let's do that.", {"Tuesday": "Mei", "Wednesday": "Diego"}),
        ("Samuel", "Could somebody take my shift?", {}),
        ("Farah", "I can, if somebody else does my Monday.", {}),
        ("Mei", "I will do your Monday, Farah.", {"Monday": "Mei", "Thursday": "Farah"}),
        ("Diego", "Sorry, now I cannot come on Wednesday either.", {}),
        ("Samuel", "Wednesday is fine for me, I will take it.", {"Wednesday": "Samuel"}),
        ("Samuel", "Farah, shall I do your Friday as well?", {}),
        ("Farah", "Thank you, but I will keep it.", {}),
        ("Ines (manager)", "I agree with all of these changes. One more thing: on Thursday we are closed for "
         "stocktaking, so nobody is needed at the desk that day.", {"Thursday": None}),
    ]
    for _, _, change in talk:
        rota.update(change)
    idle = sorted(staff - set(rota.values()))
    chat = "\n".join(f"{who}: {text}" for who, text, _ in talk)
    fields = [
        (name.lower(), "string or null", f"who works at the desk on {name}, or null if nobody does", who)
        for name, who in rota.items()
    ]
    fields.append(("no_shift", "array of strings",
                   "the people from the original plan who have no shift left that week, from A to Z", idle))
    extract(
        "front-desk-rota", "shift-plan", 3,
        "A team changes its weekly plan by chat. Work out who is at the front desk on each day in the end.",
        f"""
Front desk, week of {day(monday)}, one person per day:
{plan}

Chat, oldest message first:
{chat}
""",
        fields,
        "Applying the agreed changes in order gives " + ", ".join(f"{n} {w or 'nobody'}" for n, w in rota.items())
        + f". {' and '.join(idle)} gave away every shift, and the offer for Friday was declined.",
        says={"thursday": "nobody is needed at the desk that day"},
    )


for build in (stationery_order, cafe_receipt, night_baker, bicycle_service,
              garden_order, printer_chat, library_meeting, delivery_note, island_trip, fair_expenses, cabin_chat,
              workshop_reply, lunch_group, shelf_invoice, front_desk_rota):
    build()

write(
    name="text-to-json",
    version="1",
    title="Turn messy text into JSON",
    summary="Reads emails, receipts, chats and notes and returns the requested facts as clean JSON. "
            "Shows whether a model can fill in your forms without mixing up details.",
    language="en",
    tags=["extraction", "json", "office"],
    problems=PROBLEMS,
    source="Original questions, generated by catalog/authoring/text_to_json.py",
    selection="15 messages written for this set; amounts, dates and lists are computed from the data in the message, "
              "copied text must occur in it, and every yes, no or empty field is tied to the words that settle it.",
)
