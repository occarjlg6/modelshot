"""Builds the "seating-and-schedules" listing: small logic puzzles with one certain answer.

A clue is a sentence and a test made from the same names and numbers. For every puzzle the
script goes through all arrangements and asserts that
 - at least one arrangement satisfies every clue, and all that do give the same answer,
 - no clue is spare: without any one of them the answer is no longer certain,
 - what the explanation claims along the way really follows from the clues it leans on.
"""
from itertools import permutations, product

from listing import PLAIN, problem, write

WEEK = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]
WORDS = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight"]
ORDINALS = ["", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"]

# ---------------------------------------------------------------- clues
# An arrangement `s` maps a name to its slot. Each function returns (sentence, test); `say` is
# the sentence in the words of the puzzle, filled in with the same values that the test uses.


def is_at(a, n, say, label=str):
    return say.format(a=a, n=label(n)), lambda s: s[a] == n


def is_not_at(a, n, say, label=str):
    return say.format(a=a, n=label(n)), lambda s: s[a] != n


def before(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] < s[b]


def just_after(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] == s[b] + 1


def later_by(a, b, k, say):
    return say.format(a=a, b=b, k=k, w=WORDS[k] if k < len(WORDS) else k), lambda s: s[a] == s[b] + k


def apart(a, b, k, say):
    return say.format(a=a, b=b, k=k), lambda s: abs(s[a] - s[b]) == k


def between(a, b, k, say):
    return say.format(a=a, b=b, w=WORDS[k]), lambda s: abs(s[a] - s[b]) == k + 1


def not_neighbours(a, b, say):
    return say.format(a=a, b=b), lambda s: abs(s[a] - s[b]) != 1


def not_at_end(a, last, say):
    return say.format(a=a), lambda s: s[a] not in (1, last)


def different(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] != s[b]


def clockwise(a, b, k, size, say):
    return say.format(a=a, b=b, k=ORDINALS[k]), lambda s: (s[b] - s[a]) % size == k


def not_side_by_side(a, b, size, say):
    return say.format(a=a, b=b), lambda s: (s[a] - s[b]) % size not in (1, size - 1)


def orders(names, slots=None):
    """Every way to give each name its own slot; slots are 1, 2, 3... unless given."""
    slots = slots or range(1, len(names) + 1)
    return [dict(zip(names, p)) for p in permutations(slots, len(names))]


def rounds(names):
    """Every way to sit around a table. Turning the table changes nothing, so the first name stays put."""
    return [s for s in orders(names) if s[names[0]] == 1]


# ---------------------------------------------------------------- puzzles

problems = []


def listed(items):
    items = [str(i) for i in items]
    return ", ".join(items[:-1]) + " and " + items[-1]


def by_slot(s, label=str):
    """An arrangement in words, in the order of its slots."""
    return ", ".join(f"{label(slot)} {name}" for name, slot in sorted(s.items(), key=lambda kv: kv[1]))


def around(s):
    return "clockwise " + ", ".join(sorted(s, key=s.get))


def day(n):
    return WEEK[n - 1]


def puzzle(id, skill, difficulty, setup, states, clues, question, answer, form, because, steps, show, numbered=True):
    """`because` explains the answer. `steps` are what it claims, as (clue numbers, test):
    the test must hold in every arrangement that satisfies those clues."""
    fits = [s for s in states if all(test(s) for _, test in clues)]
    answers = {answer(s) for s in fits}
    assert len(answers) == 1, (id, len(fits), answers)
    for spare in range(len(clues)):
        rest = [test for i, (_, test) in enumerate(clues) if i != spare]
        assert len({answer(s) for s in states if all(test(s) for test in rest)}) > 1, (id, "spare clue", spare + 1)
    for used, test in steps:
        chosen = [clues[i - 1][1] for i in used]
        assert all(test(s) for s in states if all(t(s) for t in chosen)), (id, used)
    value = answers.pop()
    looks = {
        "name": "X is one name from the puzzle.",
        "number": "X is a whole number written in digits.",
        "weekday": "X is one weekday, written in full in English.",
    }[form]
    assert {"name": lambda: value in setup, "number": lambda: isinstance(value, int), "weekday": lambda: value in WEEK}[form](), id
    sentences = [text for text, _ in clues]
    told = "\n".join(f"{i}. {t}" for i, t in enumerate(sentences, 1)) if numbered else " ".join(sentences)
    if len(fits) > 1:
        question += " The clues do not settle everything, but they do settle this."
    prompt = "\n\n".join([setup, told, question, "You can reason first. Finish with one line of the form: The answer is: X\n" + looks + PLAIN])
    if len(fits) == 1:
        end = f"The only arrangement that fits is {show(fits[0])}, so the answer is {value}."
    elif len(fits) == 2:
        end = f"Two arrangements fit ({show(fits[0])}; or {show(fits[1])}), and the answer is {value} in both."
    else:
        end = f"In all {len(fits)} arrangements that fit, the answer is {value}."
    problems.append(problem(id, "reasoning", skill, difficulty, "bbeh_v1", prompt, str(value),
                            because + " " + end))


def who(names, slot):
    return lambda s: next(n for n in names if s[n] == slot)


# ---------------------------------------------------------------- level 1

people = ["Amara", "Bilal", "Chiyo", "Dario", "Edda"]
puzzle("cinema-row-of-five", "seating-row", 1,
       f"{listed(people)} fill a row of five cinema seats. The seats are numbered 1 to 5 from left to right.",
       orders(people),
       [is_at("Dario", 2, "{a} sits in seat {n}."),
        just_after("Amara", "Chiyo", "{a} sits immediately to the right of {b}."),
        before("Chiyo", "Edda", "{b} sits somewhere to the right of {a}.")],
       "Who sits in seat 4?", who(people, 4), "name",
       "Chiyo has both Amara and Edda to the right, and seat 2 is taken, so Chiyo is in seat 3 with Amara next.",
       [((1, 2, 3), lambda s: s["Chiyo"] == 3 and s["Amara"] == 4)],
       by_slot, numbered=False)

people = ["Farah", "Goran", "Hina", "Ivo"]
puzzle("last-at-the-picnic", "arrival-order", 1,
       f"{listed(people)} came to a picnic one at a time.",
       orders(people),
       [before("Farah", "Goran", "{b} arrived after {a}."),
        before("Hina", "Farah", "{a} was there before {b}."),
        is_not_at("Ivo", 4, "{a} was not the last to arrive.")],
       "Who arrived last?", who(people, 4), "name",
       "Hina came before Farah and Farah before Goran, so neither Hina nor Farah was last, and Ivo was not last either.",
       [((1, 2), lambda s: s["Hina"] < s["Farah"] < s["Goran"])],
       by_slot, numbered=False)

people = ["Jun", "Katya", "Lindiwe", "Mateo", "Noor"]
puzzle("office-plant-days", "weekday-schedule", 1,
       f"From Monday to Friday a different person waters the office plants each day: {listed(people)}, not necessarily in that order.",
       orders(people),
       [is_at("Lindiwe", 3, "{a} does it on {n}.", day),
        just_after("Katya", "Jun", "{a} does it on the day right after {b}."),
        before("Noor", "Jun", "{a} has an earlier day in the week than {b}.")],
       "On which weekday does Jun water the plants?", lambda s: day(s["Jun"]), "weekday",
       "With Wednesday taken, Jun and Katya have Monday and Tuesday or Thursday and Friday, and only the later pair leaves an earlier day for Noor.",
       [((1, 2), lambda s: (s["Jun"], s["Katya"]) in ((1, 2), (4, 5))),
        ((1, 2, 3), lambda s: s["Jun"] == 4)],
       lambda s: by_slot(s, day), numbered=False)

people = ["Omar", "Petra", "Quynh", "Rafael"]
puzzle("four-floor-house", "floors", 1,
       f"A house has four floors, and floor 1 is the lowest. {listed(people)} each live on a floor of their own.",
       orders(people),
       [later_by("Petra", "Omar", 2, "{a} lives exactly {w} floors above {b}."),
        before("Petra", "Quynh", "{b} lives on a higher floor than {a}.")],
       "On which floor does Rafael live?", lambda s: s["Rafael"], "number",
       "Petra is two floors above Omar and still has Quynh above, so Omar is on 1, Petra on 3 and Quynh on 4.",
       [((1, 2), lambda s: (s["Omar"], s["Petra"], s["Quynh"]) == (1, 3, 4))],
       lambda s: by_slot(s, "floor {}".format), numbered=False)

# ---------------------------------------------------------------- level 2

people = ["Sana", "Tomas", "Uma", "Viktor", "Wen", "Yusuf"]
puzzle("theatre-row-of-six", "seating-row", 2,
       f"Six friends have seats 1 to 6 in one row of a theatre, counted from left to right: {listed(people)}.",
       orders(people),
       [before("Sana", "Viktor", "{a} sits somewhere to the left of {b}."),
        not_neighbours("Tomas", "Uma", "{a} and {b} do not sit next to each other."),
        between("Sana", "Uma", 3, "Exactly {w} people sit between {a} and {b}."),
        before("Wen", "Uma", "{a} sits somewhere to the left of {b}."),
        between("Tomas", "Wen", 2, "Exactly {w} people sit between {a} and {b}.")],
       "Who sits in seat 2?", who(people, 2), "name",
       "Clues 1, 3 and 4 put Sana and Uma in seats 1 and 5 or in 2 and 6, and the first option would put Wen in 3 and Tomas in 6, next to Uma, against clue 2.",
       [((1, 3, 4), lambda s: (s["Sana"], s["Uma"]) in ((1, 5), (2, 6))),
        ((1, 3, 4, 5), lambda s: s["Uma"] != 5 or (s["Wen"], s["Tomas"]) == (3, 6))],
       by_slot)

people = ["Anneke", "Baraka", "Cosima", "Dhruv", "Elif", "Fintan"]
puzzle("round-table-of-six", "seating-round-table", 2,
       f"{listed(people)} sit evenly spaced around a round table, so everyone has one person directly opposite. "
       "Clockwise is meant as seen from above, and the person directly next to you in that direction counts as the first person clockwise from you.",
       rounds(people),
       [clockwise("Elif", "Cosima", 2, 6, "Going clockwise from {a}, {b} is the {k} person."),
        clockwise("Fintan", "Baraka", 2, 6, "Going clockwise from {a}, {b} is the {k} person."),
        clockwise("Fintan", "Elif", 1, 6, "{b} is the next person clockwise from {a}."),
        not_side_by_side("Cosima", "Dhruv", 6, "{a} and {b} do not sit side by side.")],
       "Who sits directly opposite Baraka?", lambda s: next(n for n in people if (s[n] - s["Baraka"]) % 6 == 3), "name",
       "Clues 1 to 3 give the clockwise run Fintan, Elif, Baraka, Cosima, and since Dhruv may not be next to Cosima, Anneke follows and then Dhruv, three places from Baraka.",
       [((1, 2, 3), lambda s: [(s[n] - s["Fintan"]) % 6 for n in ("Elif", "Baraka", "Cosima")] == [1, 2, 3]),
        ((1, 2, 3, 4), lambda s: [(s[n] - s["Fintan"]) % 6 for n in ("Anneke", "Dhruv")] == [4, 5])],
       around)

people = ["Paavo", "Rosalind", "Seung", "Thandi", "Umberto"]
times = [0, 10, 25, 45, 70]


def clock(minutes):
    return f"{9 + minutes // 60}:{minutes % 60:02d}"


puzzle("workshop-arrival-times", "arrival-times", 2,
       f"Five people reached a workshop at five different times: {listed(map(clock, times))}. They were {listed(people)}, in some order.",
       orders(people, times),
       [apart("Paavo", "Seung", 25, "{a} and {b} arrived {k} minutes apart."),
        later_by("Rosalind", "Seung", 45, "{a} arrived {k} minutes after {b}."),
        before("Seung", "Thandi", "{a} arrived before {b}."),
        is_not_at("Seung", 0, "{a} was not the first to arrive.")],
       "How many minutes after Umberto did Thandi arrive?", lambda s: s["Thandi"] - s["Umberto"], "number",
       "Only 9:00 and 9:45 or 9:25 and 10:10 are 45 minutes apart, so by clue 4 Seung came at 9:25 and Rosalind at 10:10, which leaves 9:00 for Paavo.",
       [((2, 4), lambda s: (s["Seung"], s["Rosalind"]) == (25, 70)),
        ((1, 2, 4), lambda s: s["Paavo"] == 0)],
       lambda s: by_slot(s, clock))

people = ["Abena", "Casimir", "Hoshi", "Lorena", "Zubair"]
puzzle("front-desk-week", "weekday-schedule", 2,
       f"The front desk of a museum is staffed from Monday to Friday by {listed(people)}. Each of them works on exactly one day, and nobody shares a day.",
       orders(people),
       [is_not_at("Casimir", 5, "{a} does not work on {n}.", day),
        is_not_at("Casimir", 2, "{a} does not work on {n}.", day),
        between("Casimir", "Zubair", 2, "Exactly {w} working days lie between {a}'s day and {b}'s day."),
        between("Hoshi", "Lorena", 2, "Exactly {w} working days lie between {a}'s day and {b}'s day."),
        before("Hoshi", "Casimir", "{a} works on an earlier day than {b}.")],
       "On which weekday does Hoshi work?", lambda s: day(s["Hoshi"]), "weekday",
       "Clues 1, 2, 3 and 5 leave only Thursday for Casimir and so Monday for Zubair; clue 4 then gives Hoshi and Lorena Tuesday and Friday, and clue 5 makes Hoshi the earlier one.",
       [((1, 2, 3, 5), lambda s: (s["Casimir"], s["Zubair"]) == (4, 1)),
        ((1, 2, 3, 4, 5), lambda s: (s["Hoshi"], s["Lorena"]) == (2, 5))],
       lambda s: by_slot(s, day))

people = ["Ifeoma", "Joren", "Malika", "Sergio"]
things = ["cello", "drum", "flute", "harp"]


def concerts(s):
    return ", ".join(f"{day(d)} {who(people, d)(s)} with the {who(things, d)(s)}" for d in range(1, 5))


puzzle("lunch-concert-instruments", "matching", 2,
       f"There is a short lunch concert each day from Monday to Thursday. {listed(people)} play on one day each, all on different days, "
       f"and each of them plays a different instrument: {listed(things)}, in some order.",
       [{**a, **b} for a in orders(people) for b in orders(things)],
       [just_after("flute", "Joren", "The {a} is heard on the day right after {b} plays."),
        just_after("cello", "Malika", "The {a} is heard on the day right after {b} plays."),
        before("Joren", "Malika", "{a} plays on an earlier day than {b}."),
        just_after("Malika", "harp", "{a} plays on the day right after the {b} is heard."),
        before("Ifeoma", "Malika", "{a} plays on an earlier day than {b}.")],
       "Who plays the drum?", lambda s: next(p for p in people if s[p] == s["drum"]), "name",
       "Joren and Ifeoma play before Malika and the cello comes after, so Malika has Wednesday and the harp Tuesday; the flute then fits only on Wednesday, right after Joren on Tuesday.",
       [((2, 3, 5), lambda s: s["Malika"] == 3),
        ((1, 2, 3, 4, 5), lambda s: (s["harp"], s["Joren"], s["flute"]) == (2, 2, 3))],
       concerts)

people = ["Aylin", "Bruno", "Citlali", "Desta", "Einar", "Fumiko"]
FRONT, BACK = 1, 2


def directly_behind(a, b, say):
    return say.format(a=a, b=b), lambda s: (s[b][0], s[a][0]) == (FRONT, BACK) and s[a][1] == s[b][1]


def left_neighbour(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a][0] == s[b][0] and s[a][1] + 1 == s[b][1]


def same_row(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a][0] == s[b][0]


def in_column(a, n, yes, say):
    return say.format(a=a, n=["", "left", "middle", "right"][n]), lambda s: (s[a][1] == n) is yes


puzzle("classroom-desks", "seating-grid", 2,
       f"{listed(people)} sit at six desks in two rows of three. Everyone faces the board, the front row is nearer to it, and each desk "
       "in the back row is directly behind one in the front row. Left and right are as the pupils see them.",
       orders(people, list(product((FRONT, BACK), (1, 2, 3)))),
       [left_neighbour("Desta", "Einar", "{a} sits immediately to the left of {b} in the same row."),
        directly_behind("Einar", "Aylin", "{a} sits directly behind {b}."),
        same_row("Bruno", "Citlali", "{a} and {b} sit in the same row."),
        in_column("Citlali", 1, True, "{a} has a desk in the {n} column."),
        in_column("Aylin", 2, False, "{a} does not have a desk in the {n} column.")],
       "Who sits directly in front of Desta?",
       lambda s: next((n for n in people if s[n] == (FRONT, s["Desta"][1]) and s["Desta"][0] == BACK), None), "name",
       "Desta is to the left of Einar, so Einar and Aylin are not in the left column and by clue 5 not in the middle either, which puts Desta in the middle of the back row; Bruno and Citlali then only fit together in the front row.",
       [((1, 2, 5), lambda s: (s["Aylin"], s["Einar"], s["Desta"]) == ((FRONT, 3), (BACK, 3), (BACK, 2))),
        ((1, 2, 3, 4, 5), lambda s: (s["Citlali"], s["Bruno"]) == ((FRONT, 1), (FRONT, 2)))],
       lambda s: "; ".join(f"{word} row " + ", ".join(who(people, (r, c))(s) for c in (1, 2, 3))
                           for r, word in ((FRONT, "front"), (BACK, "back"))))

people = ["Akua", "Bertil", "Candela", "Dinesh", "Eszter", "Faisal", "Gwen"]
puzzle("bakery-queue", "queue-position", 2,
       f"Seven people wait in one line at a bakery: {listed(people)}. The first in line is at the front.",
       orders(people),
       [later_by("Bertil", "Candela", 2, "{a} is exactly {w} places behind {b}."),
        between("Dinesh", "Faisal", 2, "Exactly {w} people stand between {a} and {b}."),
        before("Dinesh", "Gwen", "{a} is closer to the front than {b}."),
        just_after("Akua", "Gwen", "{a} stands directly behind {b}."),
        between("Bertil", "Faisal", 3, "Exactly {w} people stand between {a} and {b}.")],
       "How many people stand in front of Dinesh?", lambda s: s["Dinesh"] - 1, "number",
       "Clues 1 and 5 put Faisal in place 1, 2, 3 or 7, clue 2 then puts Dinesh in 4, 5 or 6, and only place 4 leaves two free places together behind Dinesh for Gwen and Akua.",
       [((1, 5), lambda s: (s["Faisal"], s["Bertil"]) in ((1, 5), (2, 6), (3, 7), (7, 3))),
        ((1, 2, 5), lambda s: s["Dinesh"] in (4, 5, 6)),
        ((1, 2, 3, 4, 5), lambda s: s["Dinesh"] == 4)],
       by_slot)

people = ["Gulnara", "Hector", "Imani", "Jakub", "Keiko", "Lior"]


def opposite_rooms(a, b, say):
    return say.format(a=a, b=b), lambda s: (s[a] + 1) // 2 == (s[b] + 1) // 2


def same_side(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] % 2 == s[b] % 2


def odd_room(a, say):
    return say.format(a=a), lambda s: s[a] % 2 == 1


puzzle("guest-house-corridor", "room-numbers", 2,
       "A guest house has six rooms along a corridor. Rooms 1, 3 and 5 are on one side and rooms 2, 4 and 6 on the other. "
       f"Room 1 is opposite 2, room 3 is opposite 4 and room 5 is opposite 6. {listed(people)} have one room each.",
       orders(people),
       [before("Gulnara", "Imani", "{a} has a lower room number than {b}."),
        same_side("Imani", "Lior", "{a} and {b} have rooms on the same side."),
        odd_room("Hector", "{a} has an odd room number."),
        later_by("Hector", "Imani", 3, "{a}'s room number is exactly {w} higher than {b}'s."),
        opposite_rooms("Hector", "Jakub", "{a} and {b} have rooms opposite each other.")],
       "What is the number of Keiko's room?", lambda s: s["Keiko"], "number",
       "An odd number three higher than another room number can only be 5, so Hector is in 5, Imani in 2 and Jakub in 6, which leaves 4 for Lior and 1 for Gulnara.",
       [((3, 4), lambda s: (s["Hector"], s["Imani"]) == (5, 2)),
        ((1, 2, 3, 4, 5), lambda s: (s["Jakub"], s["Lior"], s["Gulnara"]) == (6, 4, 1))],
       by_slot)

people = ["Ama", "Boris", "Chiara", "Daichi", "Esra", "Florin"]
EARLY, LATE = 0, 1


def day_before(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a][0] + 1 == s[b][0]


def next_shift(a, b, say):
    return say.format(a=a, b=b), lambda s: 2 * s[b][0] + s[b][1] == 2 * s[a][0] + s[a][1] + 1


def has_late(a, say):
    return say.format(a=a), lambda s: s[a][1] == LATE


def same_day(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a][0] == s[b][0]


def off_on(a, n, say):
    return say.format(a=a, n=day(n)), lambda s: s[a][0] != n


puzzle("early-and-late-shifts", "shift-plan", 2,
       f"A repair desk is open on Tuesday, Wednesday and Thursday. Each day has an early shift and then a late shift. {listed(people)} "
       "take one shift each.",
       orders(people, list(product((2, 3, 4), (EARLY, LATE)))),
       [day_before("Daichi", "Ama", "{a} works on the day right before {b}."),
        next_shift("Chiara", "Daichi", "{b}'s shift is the very next one after {a}'s, either later on the same day or early on the following day."),
        has_late("Boris", "{a} has a late shift."),
        same_day("Ama", "Florin", "{a} and {b} work on the same day."),
        off_on("Florin", 3, "{a} does not work on {n}.")],
       "On which weekday does Esra work?", lambda s: day(s["Esra"][0]), "weekday",
       "Ama and Florin share the day after Daichi's, which is not Wednesday, so they fill Thursday and Daichi has Wednesday; Chiara and Boris then take the other Wednesday shift and the late shift on Tuesday between them, which leaves the early shift on Tuesday for Esra.",
       [((1, 4, 5), lambda s: (s["Ama"][0], s["Florin"][0], s["Daichi"][0]) == (4, 4, 3)),
        ((1, 2, 3, 4, 5), lambda s: {s["Chiara"], s["Boris"], s["Daichi"]} == {(3, EARLY), (3, LATE), (2, LATE)} and s["Esra"] == (2, EARLY))],
       None)

# ---------------------------------------------------------------- level 3

people = ["Aroha", "Benedikt", "Chandra", "Dilnoza", "Emeka", "Fleur", "Gael", "Haruka"]
puzzle("round-table-of-eight", "seating-round-table", 3,
       f"Eight people sit evenly spaced around a round table: {listed(people)}. Everyone has one person directly opposite. "
       "Clockwise is meant as seen from above, and the person directly next to you in that direction counts as the first person clockwise from you.",
       rounds(people),
       [clockwise("Gael", "Chandra", 2, 8, "Counting clockwise from {a}, {b} is the {k} person."),
        not_side_by_side("Fleur", "Haruka", 8, "{a} and {b} are not side by side."),
        not_side_by_side("Chandra", "Emeka", 8, "{a} and {b} are not side by side."),
        clockwise("Chandra", "Dilnoza", 4, 8, "{a} sits directly opposite {b}."),
        clockwise("Haruka", "Emeka", 2, 8, "Counting clockwise from {a}, {b} is the {k} person."),
        clockwise("Dilnoza", "Benedikt", 1, 8, "{b} is the next person clockwise from {a}.")],
       "Counting clockwise from Aroha, who is the second person?",
       lambda s: next(n for n in people if (s[n] - s["Aroha"]) % 8 == 2), "name",
       "Number the places clockwise with Dilnoza at 1: Benedikt is at 2, Gael at 3 and Chandra at 5, Haruka and Emeka fit only at 6 and 8 because of clue 3, and clue 2 then puts Fleur at 4 and Aroha at 7.",
       [((1, 4, 6), lambda s: [(s[n] - s["Dilnoza"]) % 8 + 1 for n in ("Benedikt", "Gael", "Chandra")] == [2, 3, 5]),
        ((1, 3, 4, 5, 6), lambda s: [(s[n] - s["Dilnoza"]) % 8 + 1 for n in ("Haruka", "Emeka")] == [6, 8]),
        ((1, 2, 3, 4, 5, 6), lambda s: [(s[n] - s["Dilnoza"]) % 8 + 1 for n in ("Fleur", "Aroha")] == [4, 7])],
       around)

people = ["Nilufar", "Oskar", "Paloma", "Quang"]


def works_times(a, k, say):
    return say.format(a=a, w=WORDS[k]), lambda s: s.count(a) == k


def works_on(a, n, yes, say):
    return say.format(a=a, n=day(n)), lambda s: (s[n - 1] == a) is yes


def never_right_after(a, b, say):
    return say.format(a=a, b=b), lambda s: (b, a) not in zip(s, s[1:])


puzzle("seven-day-rota", "shift-plan", 3,
       f"{listed(people)} look after an animal shelter for one week, from Monday to Sunday. One person works each day, everyone works "
       "at least once, and nobody works two days in a row.",
       [s for s in product(people, repeat=7) if set(s) == set(people) and all(a != b for a, b in zip(s, s[1:]))],
       [works_on("Nilufar", 7, True, "{a} works on {n}."),
        works_times("Paloma", 1, "{a} works on exactly {w} day."),
        works_on("Oskar", 4, True, "{a} works on {n}."),
        never_right_after("Oskar", "Nilufar", "{a} never works on the day right after {b}."),
        works_on("Quang", 1, False, "{a} does not work on {n}."),
        works_times("Oskar", 1, "{a} works on exactly {w} day.")],
       "Who works on Friday?", lambda s: s[4], "name",
       "If Friday were not Nilufar's, Friday and Saturday would go to Paloma and Quang, Wednesday to Quang by clue 4 and Tuesday to Nilufar, and nobody would be left for Monday.",
       [((1, 2, 3, 6), lambda s: s[4] == "Nilufar" or {s[4], s[5]} == {"Paloma", "Quang"}),
        ((1, 2, 3, 4, 6), lambda s: s[4] == "Nilufar" or (s[2], s[1]) == ("Quang", "Nilufar"))],
       None)

people = ["Andile", "Beatriz", "Cheng", "Dagny", "Eitan"]
things = ["cocoa", "coffee", "juice", "mint tea", "water"]


def counter(s):
    return ", ".join(f"{n} {who(people, n)(s)} ({who(things, n)(s)})" for n in range(1, 6))


puzzle("cafe-counter-drinks", "seating-and-matching", 3,
       f"{listed(people)} sit in a row at a cafe counter, in seats 1 to 5 from left to right. Each of them ordered a different drink: {listed(things)}, in some order.",
       [{**a, **b} for a in orders(people) for b in orders(things)],
       [just_after("Cheng", "mint tea", "{a} sits immediately to the right of the person with the {b}."),
        before("coffee", "mint tea", "The {a} is somewhere to the left of the {b}."),
        not_at_end("Eitan", 5, "{a} does not sit at either end."),
        just_after("juice", "Eitan", "The person with the {a} sits immediately to the right of {b}."),
        just_after("Andile", "cocoa", "{a} sits immediately to the right of the person with the {b}."),
        between("Beatriz", "juice", 1, "Exactly {w} person sits between {a} and the person with the {b}."),
        different("Beatriz", "coffee", "{a} did not order the {b}.")],
       "Who ordered the cocoa?", lambda s: next(p for p in people if s[p] == s["cocoa"]), "name",
       "Eitan is in seat 2, 3 or 4, but seat 3 would put the juice in seat 4, where the cocoa or the mint tea has to be, and seat 2 would leave the coffee for Beatriz.",
       [((3, 4), lambda s: s["Eitan"] in (2, 3, 4) and s["juice"] == s["Eitan"] + 1),
        ((1, 3, 4, 5, 6), lambda s: s["Eitan"] != 3),
        ((1, 2, 3, 4, 5, 6), lambda s: s["Eitan"] != 2 or s["Beatriz"] == s["coffee"])],
       counter)

minutes = {"Mbali": 5, "Nikolai": 10, "Oriol": 15, "Parisa": 20, "Quirin": 25, "Rangi": 40}


def starts():
    """Start of each booking in minutes after 9:00, for every order of the bookings."""
    for order in permutations(minutes):
        yield {name: sum(minutes[n] for n in order[:i]) for i, name in enumerate(order)}


def pause(a, b, k, say):
    return say.format(a=a, b=b, k=k), lambda s: s[b] - (s[a] + minutes[a]) == k


def not_back_to_back(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] + minutes[a] != s[b] and s[b] + minutes[b] != s[a]


puzzle("laser-cutter-bookings", "booking-times", 3,
       "Six people use a laser cutter one after another, starting at 9:00 and without any breaks. The length of each booking is known, but not the order: "
       + listed(f"{n} {m} minutes" for n, m in minutes.items()) + ".",
       list(starts()),
       [pause("Quirin", "Rangi", 20, "Exactly {k} minutes pass between the end of {a}'s booking and the start of {b}'s."),
        before("Parisa", "Nikolai", "{a} starts earlier than {b}."),
        before("Mbali", "Oriol", "{a} starts earlier than {b}."),
        not_back_to_back("Mbali", "Quirin", "{a} is neither directly before nor directly after {b}."),
        not_back_to_back("Nikolai", "Rangi", "{a} is neither directly before nor directly after {b}.")],
       "How many minutes after 9:00 does Mbali's booking start?", lambda s: s["Mbali"], "number",
       "The 20 minutes after Quirin are Parisa's, since Mbali and Oriol together would break clue 3 or clue 4, and Rangi and Nikolai need a booking between them, which by clues 3 and 4 starts with Mbali, after 25 + 20 + 40 = 85 minutes.",
       [((1, 3, 4), lambda s: s["Parisa"] == s["Quirin"] + 25 and s["Rangi"] == s["Parisa"] + 20),
        ((1, 2, 3, 4, 5), lambda s: (s["Quirin"], s["Rangi"], s["Mbali"]) == (0, 45, 85) and s["Nikolai"] > 85)],
       lambda s: ", ".join(n for n, _ in sorted(s.items(), key=lambda kv: kv[1])))

people = ["Sadia", "Tuomas", "Ulises", "Vesna", "Wanjiru"]


def twice(a, b, say):
    return say.format(a=a, b=b), lambda s: s[a] == 2 * s[b]


def total(t, say):
    return say.format(t=t), lambda s: sum(s.values()) == t


puzzle("trees-planted", "number-clues", 3,
       f"{listed(people)} each planted some trees. No two of them planted the same number, and every number is from 2 to 9, both included.",
       orders(people, range(2, 10)),
       [before("Wanjiru", "Sadia", "{a} planted fewer trees than {b}."),
        twice("Vesna", "Wanjiru", "{a} planted exactly twice as many as {b}."),
        later_by("Ulises", "Sadia", 2, "{a} planted exactly {w} more than {b}."),
        total(26, "Together the five of them planted {t} trees.")],
       "How many trees did Sadia plant?", lambda s: s["Sadia"], "number",
       "Wanjiru planted 2, 3 or 4 and Vesna twice as many; filling in Sadia, Ulises and what is missing to 26 for Tuomas gives five different numbers from 2 to 9 only with 2 or 4 for Wanjiru.",
       [((2,), lambda s: (s["Wanjiru"], s["Vesna"]) in ((2, 4), (3, 6), (4, 8))),
        ((1, 2, 3, 4), lambda s: s["Wanjiru"] != 3)],
       lambda s: ", ".join(f"{n} {k}" for n, k in s.items()))

write(
    name="seating-and-schedules",
    version=1,
    title="Seating and schedule puzzles",
    summary="Short logic puzzles, mostly about who sits where, who comes when and who works which day. They test whether a model can keep several conditions in mind.",
    language="en",
    tags=["logic", "puzzles", "planning"],
    problems=problems,
    source="Original questions, generated by catalog/authoring/seating_and_schedules.py",
    selection="Hand-picked clue sets; a search over all arrangements confirms one certain answer and that no clue is spare.",
)
