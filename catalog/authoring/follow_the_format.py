"""Build the "follow-the-format" listing: arrange given data in an exact layout.

Each prompt is rendered from the data below and each reference is computed from
the same data. Run: python3 catalog/authoring/follow_the_format.py
"""
import textwrap
from datetime import date
from itertools import groupby

from listing import problem, write

ONLY = ("Write nothing else: no introduction, no surrounding quotes, no code fence, "
        "and no spaces or line breaks before or after your answer.")
PROBLEMS = []


def layout(id, skill, level, prompt, answer, rationale):
    """Add one question. `answer` is one line or a list of one to six lines."""
    lines = [answer] if isinstance(answer, str) else answer
    assert 1 <= len(lines) <= 6, id
    for line in lines:
        # Nothing invisible may decide a point: plain ASCII, no outer or double spaces.
        assert line and line == line.strip() and "  " not in line, (id, line)
        assert line.isascii() and line.isprintable(), (id, line)
    many = " Do not leave blank lines." if len(lines) > 1 else ""
    PROBLEMS.append(problem(id, "instructions", skill, level, "exact",
                            f"{prompt.strip()}\n\n{ONLY}{many}", "\n".join(lines), rationale))


def bullets(items):
    return "\n".join(f"- {item}" for item in items)


# ---------------------------------------------------------------- level 1

def fruit_bar_list():
    fruits = ["pear", "fig", "mango", "plum", "lychee", "quince"]
    layout(
        "fruit-list-with-bars", "list-joining", 1,
        f"""
Here is a list of fruits: {', '.join(fruits)}.

Write the same fruits in the same order on one line, all in capital letters. Between two fruits put a \
space, a vertical bar (|) and a space. Put no bar at the beginning or at the end of the line.
""",
        " | ".join(fruits).upper(),
        f"The {len(fruits)} fruits keep their order, turn into capitals and are separated by {len(fruits) - 1} bars.",
    )


def backwards_sentence():
    words = "the small boat crossed the quiet lake before sunrise".split()
    layout(
        "sentence-backwards", "word-order", 1,
        f"""
Take this sentence and write its words in reverse order, from the last word to the first:

{' '.join(words)}

Keep the letters inside each word as they are, use only lowercase letters, put one space between words and \
add no punctuation.
""",
        " ".join(reversed(words)),
        f"The {len(words)} words are read from right to left, starting with \"{words[-1]}\" and ending with "
        f"\"{words[0]}\". The spelling of each word does not change.",
    )


def recipe_steps():
    steps = ["Rinse the rice", "Chop the onions", "Heat the oil", "Add the stock", "Stir and serve"]
    first = 8
    layout(
        "recipe-steps-numbered", "numbered-lines", 1,
        f"""
These are the last steps of a recipe, separated by semicolons:

{'; '.join(steps)}

Write each step on its own line, in the same order. Start each line with the step number, always written \
with two digits, followed by a closing round bracket and one space, and then the step exactly as given. The first of \
these steps has number {first}, the next one {first + 1}, and so on. Put no full stop at the end of a line.
""",
        [f"{n:02d}) {step}" for n, step in enumerate(steps, first)],
        f"The numbers run from {first:02d} to {first + len(steps) - 1}, and only the numbers below 10 need a leading zero.",
    )


def club_acronyms():
    clubs = ["Harbour Lights Choir", "Friends of the Old Mill", "Society for Paper and Ink",
             "Northern Kite and Balloon League"]
    skipped = {"of", "the", "for", "and"}
    short = ["".join(w[0] for w in club.split() if w not in skipped).upper() for club in clubs]
    layout(
        "club-acronyms", "acronyms", 1,
        f"""
Make an abbreviation for each of these clubs:

{bullets(clubs)}

Take the first letter of every word, but skip the words "of", "the", "for" and "and". Use capital letters \
without full stops. Write the abbreviations on one line in the order of the list, separated by a comma and one space.
""",
        ", ".join(short),
        "Leaving out the four small words, the initials are "
        + "; ".join(f"{s} for {club}" for s, club in zip(short, clubs)) + ".",
    )


def bus_times():
    times = [(7, 5, "am"), (12, 30, "am"), (12, 10, "pm"), (6, 45, "pm"), (11, 20, "am")]
    clock = [f"{h % 12 + (12 if half == 'pm' else 0):02d}:{m:02d}" for h, m, half in times]
    layout(
        "bus-times-24-hours", "time-format", 1,
        f"""
Convert these departure times to the 24-hour clock:

{', '.join(f'{h}:{m:02d} {half}' for h, m, half in times)}

Write every time as HH:MM with two digits for the hour and two for the minutes. Keep the order given, do not \
sort. Write all times on one line, separated by single spaces, without commas. Remember that 12:00 am is \
midnight (00:00) and 12:00 pm is noon (12:00).
""",
        " ".join(clock),
        "Times after noon gain 12 hours, except those that begin with 12. "
        f"So 12:30 am becomes {clock[1]} and 12:10 pm becomes {clock[2]}.",
    )


# ---------------------------------------------------------------- level 2

def quiz_ranking():
    points = {"Tomoko": 41, "Bashir": 38, "Annika": 45, "Aroha": 38, "Declan": 41, "Beatriz": 38}
    order = sorted(points, key=lambda name: (-points[name], name))
    assert len(set(points.values())) < len(points) - 1
    layout(
        "quiz-ranking-ties", "sorting", 2,
        f"""
Results of a quiz evening:

{bullets(f'{name}: {n} points' for name, n in points.items())}

Write a ranking with one line per person. The highest score comes first. People with the same score are \
listed alphabetically by name, from A to Z. Each line has the form

NUMBER. NAME (POINTS)

where NUMBER is simply the line number (1, 2, 3 and so on, even when scores are equal), and POINTS is only the \
number, without the word "points".
""",
        [f"{i}. {name} ({points[name]})" for i, name in enumerate(order, 1)],
        "Sorting by score puts Annika first. Equal scores are ordered by name, so "
        + " and ".join(", ".join(name for name in order if points[name] == score) for score in (41, 38))
        + " appear in alphabetical order.",
    )


def shelf_labels():
    toys = [("Giraffe", 7, "1.25"), ("Ox", 112, "0.8"), ("Elk", 45, "12.05")]

    def label(name, shelf, kilos):
        whole, _, part = kilos.partition(".")
        grams = int(whole) * 1000 + int(part.ljust(3, "0"))
        code = f"{name[:3].upper().ljust(3, 'X')}-{shelf:04d}-{grams:05d}"
        assert len(code) == 14
        return code

    codes = [label(*toy) for toy in toys]
    layout(
        "toy-shelf-labels", "fixed-width-code", 2,
        f"""
A toy shop labels its wooden animals with a 14-character code. It has three parts, joined by hyphens:

1. the first three letters of the name in capitals; a shorter name is filled up with the letter X at the end
2. the shelf number, filled up with zeros on the left to four digits
3. the weight in grams, filled up with zeros on the left to five digits (1 kg is 1000 g)

Write the codes for these animals, one per line, in this order:

{bullets(f'{name}, shelf {shelf}, {kilos} kg' for name, shelf, kilos in toys)}
""",
        codes,
        "In grams the weights are " + ", ".join(str(int(code[-5:])) for code in codes)
        + f". Filling every part to its fixed width gives {', '.join(codes)}.",
    )


def dotted_menu():
    menu = [("Soup", "4.50"), ("Grilled fish", "13.20"), ("Rice pudding", "5.00"), ("Tea", "2.80")]
    width = 24
    lines = [f"{dish}{'.' * (width - len(dish) - len(price))}{price}" for dish, price in menu]
    assert {len(line) for line in lines} == {width}
    layout(
        "menu-with-dots", "fixed-width-line", 2,
        f"""
Set this small menu as a list with dotted lines:

{bullets(f'{dish}, {price}' for dish, price in menu)}

Each line must be exactly {width} characters long. It starts with the name of the dish and ends with its price. \
The gap between them is filled completely with full stops, with no spaces next to the dots. The space inside a \
name counts as one character. Keep the order, one dish per line.
""",
        lines,
        f"The number of dots is {width} minus the length of the name and of the price: "
        + ", ".join(f"{line.count('.') - 1} for {dish}" for line, (dish, _) in zip(lines, menu)) + ".",
    )


def vowel_swap():
    table = {"a": "e", "e": "i", "i": "o", "o": "u", "u": "a"}
    text = "our train to the coast leaves at nine"
    swapped = text.translate(str.maketrans(table))
    changed = sum(c in table for c in text)
    layout(
        "vowel-swap-table", "letter-replacement", 2,
        f"""
Rewrite the text below with this replacement table:

{chr(10).join(f'{old} becomes {new}' for old, new in table.items())}

Replace every letter of the original text at most once: a letter that is the result of a replacement is not \
replaced again. All other letters and the spaces stay as they are. Write the new text on one line in lowercase.

Text: {text}
""",
        swapped,
        f"Each of the {changed} vowels is looked up once in the table, so \"train\" becomes "
        f"\"{swapped.split()[1]}\" and \"leaves\" becomes \"{swapped.split()[5]}\".",
    )


def room_filter():
    rooms = [("Maple", 12, True), ("Cedar", 30, False), ("Willow", 11, True), ("Alder", 18, True), ("Hazel", 12, False),
             ("Birch", 25, True), ("Rowan", 8, True), ("Aspen", 14, True), ("Linden", 16, False)]
    least = 12
    fit = sorted(name for name, seats, lift in rooms if seats >= least and lift)
    layout(
        "rooms-two-conditions", "filtering", 2,
        f"""
An office building has these meeting rooms:

{bullets(f"{name}: {seats} seats, {'lift' if lift else 'stairs only'}" for name, seats, lift in rooms)}

Which rooms have at least {least} seats and can also be reached by lift? A room with exactly {least} seats is large \
enough. Write only the names of these rooms on one line, sorted from A to Z and separated by a semicolon without any \
spaces.
""",
        ";".join(fit),
        f"{len(fit)} rooms meet both conditions. Maple has exactly {least} seats and counts, Willow has one seat too few, "
        "and Cedar, Hazel and Linden have no lift.",
    )


def ticket_digits():
    tickets = ["4071536", "9350284", "2618097"]

    def total(ticket):
        return sum(int(d) * (3 if i % 2 == 0 else 1) for i, d in enumerate(ticket))

    checks = [-total(t) % 10 for t in tickets]
    assert all((total(t) + c) % 10 == 0 for t, c in zip(tickets, checks)) and 0 in checks
    layout(
        "ticket-check-digit", "checksum", 2,
        f"""
Every ticket number gets a check digit, found like this:

1. Multiply the digits from left to right by 3, 1, 3, 1, 3, 1, 3 and add up the seven results.
2. The check digit is the smallest number from 0 to 9 that has to be added to this sum to reach a multiple of 10. \
If the sum already is a multiple of 10, the check digit is 0.

Do this for the ticket numbers {tickets[0]}, {tickets[1]} and {tickets[2]}. Write one line per ticket, in this \
order: the ticket number, a hyphen and the check digit, without spaces.
""",
        [f"{t}-{c}" for t, c in zip(tickets, checks)],
        "The weighted sums are " + ", ".join(str(total(t)) for t in tickets)
        + ", so the check digits are " + ", ".join(map(str, checks)) + ".",
    )


def parcel_dates():
    days = [("3 February 2027", date(2027, 2, 3)), ("November 21, 2026", date(2026, 11, 21)),
            ("the last day of February 2027", date(2027, 2, 28)), ("12 Jan 2027", date(2027, 1, 12)),
            ("December 9, 2026", date(2026, 12, 9))]
    for text, day in days:
        if "last day" not in text:
            assert str(day.year) in text and str(day.day) in text and f"{day:%b}" in text
    assert date.fromordinal(days[2][1].toordinal() + 1).day == 1
    order = sorted(day for _, day in days)
    layout(
        "parcel-dates-sorted", "date-format", 2,
        f"""
Five parcels were sent on these days:

{bullets(text for text, _ in days)}

Write the five dates from the earliest to the latest, one per line, each in the form YYYY-MM-DD.
""",
        [day.isoformat() for day in order],
        "The two dates in 2026 come first, then January and February 2027. "
        "2027 is not a leap year, so February ends on the 28th.",
    )


def login_names():
    people = ["Marta Linden", "Kwame Boatema", "Miro Lindeberg", "Sanna Ito", "Karim Boatwright", "Milena Lindell"]
    seen, logins = {}, []
    for person in people:
        first, last = person.split()
        base = (first[0] + last[:5]).lower()
        seen[base] = seen.get(base, 0) + 1
        logins.append(base + (str(seen[base]) if seen[base] > 1 else ""))
    assert len(set(logins)) == len(logins) and max(seen.values()) == 3
    layout(
        "login-names", "naming-rule", 2,
        f"""
A club creates login names for its new members, in this order:

{bullets(people)}

A login name is the first letter of the first name followed by the first five letters of the surname (or the whole \
surname if it is shorter), all in lowercase. If the same login name was already given to somebody earlier in the list, \
add a number directly after it: 2 for the second person with that name, 3 for the third, and so on. The first \
person gets no number.

Write the login names one per line, in the order of the list, without the full names.
""",
        logins,
        "Cutting the surnames after five letters makes several names equal, so numbers are needed: "
        + ", ".join(logins) + ".",
    )


# ---------------------------------------------------------------- level 3

def locker_tags():
    codes = ["58204", "31967", "70418", "26380"]
    weights = [6, 5, 4, 3, 2]

    def total(code):
        return sum(int(d) * w for d, w in zip(code, weights))

    def check(code):
        value = 11 - total(code) % 11
        return {11: "0", 10: "X"}.get(value, str(value))

    marks = [check(code) for code in codes]
    assert {"0", "X"} <= set(marks)
    for code, mark in zip(codes, marks):
        assert (total(code) + (10 if mark == "X" else int(mark))) % 11 == 0
    layout(
        "locker-tags-mod-11", "checksum", 3,
        f"""
Lockers have a five-digit number and one check character. The check character is found as follows:

- Multiply the five digits from left to right by {', '.join(map(str, weights[:-1]))} and {weights[-1]}, and add up the results.
- Divide the sum by 11 and take the remainder.
- Subtract the remainder from 11.
- If the result is 11, the check character is 0. If it is 10, the check character is the capital letter X. Otherwise it \
is the result itself.

The lockers are {', '.join(codes[:-1])} and {codes[-1]}. For each one write a line with the check character first, then a \
slash, then the five digits in reverse order, without spaces. Keep the order of the lockers.
""",
        [f"{mark}/{code[::-1]}" for code, mark in zip(codes, marks)],
        "The sums are " + ", ".join(str(total(c)) for c in codes) + " and the remainders after dividing by 11 are "
        + ", ".join(str(total(c) % 11) for c in codes) + f", which gives the check characters {', '.join(marks)}.",
    )


def word_pipeline():
    words = ["Lantern", "cup", "Basket", "rope", "CUP", "ladder", "Kettle", "Rope", "saw", "button", "lamp", "basket"]
    unique = list(dict.fromkeys(word.lower() for word in words))
    order = sorted(unique, key=lambda word: (len(word), word))
    kept = [word for word in order if not word.endswith("n")]
    final = [word.upper() if i % 3 == 0 else word for i, word in enumerate(kept, 1)]
    assert len(unique) < len(words) and len(kept) < len(unique)
    layout(
        "word-list-pipeline", "multi-step", 3,
        f"""
Start with this list of words:

{', '.join(words)}

Carry out these steps in this order:

1. Change all words to lowercase.
2. If a word now occurs more than once, keep it only once.
3. Sort the words by length, the shortest first. Sort words of the same length alphabetically.
4. Remove every word that ends with the letter n.
5. Write every third word of the remaining list (the third, the sixth, the ninth and so on) in capital letters.
6. Join the words with a slash (/) without spaces.

Give only the line from step 6, not the results of the other steps.
""",
        "/".join(final),
        f"Without repeats there are {len(unique)} words, and step 4 leaves {len(kept)}: {', '.join(kept)}. "
        "Then every third one is put in capitals.",
    )


def vowel_groups():
    words = ["parsley", "bread", "potato", "apple", "salt", "banana", "avocado", "lemon", "rice", "tomato", "milk", "oregano"]

    def vowels(word):
        return sum(c in "aeiou" for c in word)

    groups = [(n, sorted(g)) for n, g in groupby(sorted(words, key=vowels), key=vowels)]
    assert sum(len(g) for _, g in groups) == len(words)
    biggest = max(len(g) for _, g in groups)
    assert sum(len(g) == biggest for _, g in groups) == 1
    top = next(n for n, g in groups if len(g) == biggest)
    layout(
        "words-by-vowel-count", "grouping", 3,
        f"""
Group these words by the number of vowels they contain:

{', '.join(words)}

The vowels are a, e, i, o and u; the letter y does not count. Count every occurrence, so "papaya" has three \
vowels. Write one line per group, starting with the smallest number of vowels, in the form

NUMBER: WORD, WORD, WORD

with the words of a group sorted alphabetically and separated by a comma and one space. Leave out numbers for which \
there is no word. After the groups add one last line of the form

largest: NUMBER

with the number of vowels of the group that has the most words.
""",
        [f"{n}: {', '.join(g)}" for n, g in groups] + [f"largest: {top}"],
        "The groups have " + ", ".join(f"{len(g)} words with {n}" for n, g in groups)
        + f" vowels. The largest group is the one with {top}.",
    )


def notice_wrap():
    text = ("The reading room will be closed on Monday while we repair the lights. "
            "Please return your books at the front desk instead. Thank you.")
    width = 30
    lines, current = [], ""
    for word in text.split():
        longer = f"{current} {word}".strip()
        if len(longer) <= width:
            current = longer
        else:
            lines.append(current)
            current = word
    lines.append(current)
    assert lines == textwrap.wrap(text, width) and max(map(len, lines)) == width
    layout(
        "notice-line-wrap", "line-wrapping", 3,
        f"""
Break this notice into lines for a small display:

{text}

A line may have at most {width} characters. Letters, punctuation marks and the spaces between words all count. Fill the \
lines from the beginning: put each word on the current line if it still fits, together with the space before it, and \
otherwise start a new line with it. Never split a word, do not change any words or punctuation, and leave no space \
at the end of a line.
""",
        lines,
        "Counting characters, the lines are " + ", ".join(str(len(line)) for line in lines)
        + f" long. At every break the next word would no longer fit into {width}.",
    )


def stock_merge():
    names = {"B12": "Hinge", "A07": "Bolt", "C31": "Latch", "A15": "Bracket", "D02": "Spring"}
    counted = [("A07", 140), ("C31", 25), ("B12", 60), ("A07", 35), ("D02", 60), ("C31", 40)]
    low = 100
    stock = {code: [n for c, n in counted if c == code] for code in names}
    order = sorted(names, key=lambda code: (-sum(stock[code]), code))
    totals = [sum(stock[code]) for code in names]
    assert len(set(totals)) < len(totals) and not all(stock.values())
    layout(
        "stock-list-merge", "merging-tables", 3,
        f"""
Combine two lists from a hardware store.

Products (code, name):
{bullets(f'{code}, {name}' for code, name in names.items())}

Counted pieces (code, number). If a product was counted in two places, add the two numbers:
{bullets(f'{code}, {n}' for code, n in counted)}

Write one line per product with four parts, separated by semicolons without spaces:

CODE;NAME;PIECES;MARK

NAME is in capital letters. PIECES is the total number of pieces, or a single hyphen (-) if the product was not \
counted at all. MARK is "ok" for {low} pieces or more, "low" for fewer than {low}, and "check" if the product was not \
counted. Write MARK without quotes.

Sort the lines by the number of pieces, the largest number first. If two products have the same number, the code that \
comes first alphabetically goes first. A product that was not counted goes last.
""",
        [f"{code};{names[code].upper()};{sum(stock[code]) or '-'};"
         + ("check" if not stock[code] else "ok" if sum(stock[code]) >= low else "low") for code in order],
        "The totals are " + ", ".join(f"{sum(stock[code])} for {code}" for code in order if stock[code])
        + ". Equal totals are ordered by code, and "
        + ", ".join(code for code in names if not stock[code]) + " was never counted.",
    )


for build in (fruit_bar_list, backwards_sentence, recipe_steps, club_acronyms, bus_times,
              quiz_ranking, shelf_labels, dotted_menu, vowel_swap, room_filter, ticket_digits, parcel_dates, login_names,
              locker_tags, word_pipeline, vowel_groups, notice_wrap, stock_merge):
    build()

write(
    name="follow-the-format",
    version="1",
    title="Follow the format exactly",
    summary="Asks for lists, codes and small tables in a precisely described layout. Shows whether a model's "
            "output can be pasted into another program without fixing it by hand.",
    language="en",
    tags=["formatting", "instructions", "precision"],
    problems=PROBLEMS,
    source="Original questions, generated by catalog/authoring/follow_the_format.py",
    selection="18 different layout tasks written for this set; every reference is computed from the data in the "
              "prompt and checked for plain characters without stray spaces.",
)
