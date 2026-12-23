"""Write the "dates-and-calendars" listing. Every answer is computed, most of them with datetime."""
from calendar import isleap, monthrange
from datetime import date, datetime, timedelta, timezone
from itertools import product

from listing import PLAIN, problem, write

DAY = timedelta(days=1)
MINUTE = timedelta(minutes=1)
PROBLEMS = []


def say(d):
    return f"{d.day} {d:%B} {d.year}"


def clock(minutes):
    return f"{minutes // 60:02d}:{minutes % 60:02d}"


def offset(minutes):
    """A fixed offset such as UTC+5:45 or UTC-2:30 (the prompt writes a plain hyphen)."""
    hours, rest = divmod(abs(minutes), 60)
    return f"UTC{'-' if minutes < 0 else '+'}{hours}" + (f":{rest:02d}" if rest else "")


def zone(minutes):
    return timezone(timedelta(minutes=minutes))


def days(first, last):
    """Every date from first to last, both included."""
    return [first + DAY * n for n in range((last - first).days + 1)]


def add_months(d, months):
    """Same day number `months` later, or the last day of a shorter month."""
    year, month = divmod(d.year * 12 + d.month - 1 + months, 12)
    return date(year, month + 1, min(d.day, monthrange(year, month + 1)[1]))


def ask(id, skill, level, text, form, answer, rationale):
    prompt = (f"{text}\n\nYou can reason first. Finish with one line of the form: "
              f"The answer is: X\nHere X is {form}.{PLAIN}")
    PROBLEMS.append(problem(id, "reasoning", skill, level, "short_v1", prompt, str(answer), rationale))


# `bbeh_v1`, the rule of version 1, reads neither "1,955" nor "four" as a number.
NUMBER = "a whole number written with digits only, without units"
WEEKDAY = "the full English name of the weekday"
DATE = "the date written as YYYY-MM-DD"
TIME = "the time on the 24-hour clock, written as HH:MM"


# --- Level 1 ---------------------------------------------------------------

def library_loan():
    out, back = date(2028, 1, 18), date(2028, 3, 5)
    answer = (back - out).days
    assert answer == len(days(out + DAY, back))
    ask("library-loan", "days-between", 1,
        f"Ngozi borrowed a library book on {say(out)} and returned it on {say(back)}. How many days did "
        "she keep it? Do not count the day she borrowed it, but do count the day she returned it.",
        NUMBER, answer,
        f"{31 - out.day} days remain in January, February 2028 has {monthrange(2028, 2)[1]} days because "
        f"2028 is a leap year, and March adds {back.day}: {answer} in total.")


def seedlings_weekday():
    start, wait = date(2026, 6, 9), 150
    end = start + DAY * wait
    ask("seedlings-weekday", "weekday-arithmetic", 1,
        f"{say(start)} is a {start:%A}. On that day Ilse plants a tray of seedlings, and she will move them "
        f"outdoors exactly {wait} days later. On which day of the week will she move them?",
        WEEKDAY, f"{end:%A}",
        f"{wait} days are {wait // 7} full weeks and {wait % 7} days, and {wait % 7} days after a "
        f"{start:%A} is a {end:%A}.")


def single_leap_year():
    years = [2100, 2250, 2400, 2500]
    leap = [y for y in years if (date(y, 3, 1) - date(y, 2, 1)).days == 29]
    assert len(leap) == 1 and isleap(leap[0])
    ask("single-leap-year", "leap-years", 1,
        "Exactly one of these years is a leap year in the Gregorian calendar: "
        + ", ".join(map(str, years)) + ". Which one?",
        "the year as four digits", leap[0],
        "A year divisible by 100 is a leap year only if it is also divisible by 400, which leaves only "
        f"{leap[0]}. The year 2250 is not divisible by 4 at all.")


def video_call():
    here, there = 120, -300
    call = datetime(2027, 5, 11, 15, 30, tzinfo=zone(here))
    local = call.astimezone(zone(there))
    assert local.date() == call.date()
    ask("video-call-offset", "time-zones", 1,
        f"A video call starts at {call:%H:%M} for Tomasz, whose clock is set to {offset(here)}. Marisol joins "
        f"the same call from a place whose clock is set to {offset(there)}. What time does her clock show when "
        "the call starts?",
        TIME, f"{local:%H:%M}",
        f"The two clocks are {(here - there) // 60} hours apart and Marisol is behind, so {call:%H:%M} becomes "
        f"{local:%H:%M}.")


def night_train():
    leave, arrive = datetime(2027, 3, 2, 21, 40), datetime(2027, 3, 4, 6, 15)
    assert (f"{leave:%A}", f"{arrive:%A}") == ("Tuesday", "Thursday")
    answer = (arrive - leave) // MINUTE
    ask("night-train", "elapsed-time", 1,
        f"A long-distance train leaves on a {leave:%A} at {leave:%H:%M} and reaches its last stop on the "
        f"{arrive:%A} of the same week at {arrive:%H:%M}. Both times are on the same clock and the clocks do "
        "not change during the trip. How many minutes does the journey take?",
        NUMBER, answer,
        f"From {leave:%A} {leave:%H:%M} to {arrive:%A} {arrive:%H:%M} there are {answer // 60} hours and "
        f"{answer % 60} minutes, which is {answer} minutes.")


# --- Level 2 ---------------------------------------------------------------

def old_photograph():
    taken, anchor = date(1987, 10, 14), date(2001, 1, 1)
    gap = (anchor - taken).days
    assert f"{anchor:%A}" == "Monday"
    assert (0 - gap) % 7 == taken.weekday()
    ask("old-photograph", "weekday-of-date", 2,
        f"The back of an old photograph says that it was taken on {say(taken)}. Which day of the week was that "
        "in the Gregorian calendar?",
        WEEKDAY, f"{taken:%A}",
        f"{say(anchor)} was a Monday and lies {gap} days later. {gap} leaves a remainder of {gap % 7} when "
        f"divided by 7, and {gap % 7} days before a Monday is a {taken:%A}.")


def leap_year_count():
    first, last = 1890, 2110
    fours = [y for y in range(first, last + 1) if y % 4 == 0]
    leap = [y for y in fours if isleap(y)]
    dropped = [y for y in fours if y not in leap]
    assert len(leap) == sum(d.month == 2 and d.day == 29 for d in days(date(first, 1, 1), date(last, 12, 31)))
    ask("leap-year-count", "leap-years", 2,
        f"How many leap years are there from {first} to {last}, counting both {first} and {last} if they "
        "qualify? Use the Gregorian rules for every year.",
        NUMBER, len(leap),
        f"There are {len(fours)} multiples of 4 in the range. {' and '.join(map(str, dropped))} are not leap "
        f"years because they are divisible by 100 but not by 400, while 2000 is one, so {len(leap)} remain.")


def subscription_renewal():
    start, count = date(2026, 8, 31), 18
    renewals = [add_months(start, n) for n in range(1, count + 1)]
    assert all((d + DAY).day == 1 for d in renewals), "The 31st always maps to a month end"
    answer = renewals[-1]
    ask("subscription-renewal", "adding-months", 2,
        f"A magazine subscription starts on {say(start)} and renews once every month. Each renewal falls on the "
        "same day number as the start date, or on the last day of the month when that month is too short. The "
        "day number is always taken from the original start date, so a short month does not change later "
        f"renewals. The first renewal is on {say(renewals[0])}. On which date is renewal number {count}?",
        DATE, answer,
        f"Renewal {count} falls {count} months after August 2026, in {answer:%B %Y}. That month has "
        f"{answer.day} days, so the 31st becomes {answer}.")


def lighting_rig():
    opening, lead = date(2028, 4, 15), 120
    answer = opening - DAY * lead
    assert len(days(answer, opening)) == lead + 1
    ask("lighting-rig", "counting-back", 2,
        f"A theatre opens its new show on {say(opening)}. The lighting rig has to be reserved exactly {lead} "
        "days before opening night, where the day just before opening night is 1 day before. On which date must "
        "the rig be reserved?",
        DATE, answer,
        f"Going back {opening.day} days from {say(opening)} reaches 31 March. March (31), February 2028 (29, a "
        f"leap year) and January (31) take it to 31 December 2027, which is "
        f"{(opening - date(2027, 12, 31)).days} days back. The remaining "
        f"{lead - (opening - date(2027, 12, 31)).days} days lead to {answer}.")


def flight_arrival():
    there, here, length = 540, -480, timedelta(hours=11, minutes=50)
    leave = datetime(2026, 12, 30, 22, 45, tzinfo=zone(there))
    land = (leave + length).astimezone(zone(here))
    utc = (leave + length).astimezone(timezone.utc)
    ask("flight-arrival", "time-zones", 2,
        f"A flight takes off at {leave:%H:%M} local time on {say(leave)} from an airport that uses "
        f"{offset(there)}. It lands 11 hours and 50 minutes later at an airport that uses {offset(here)}. What "
        "are the local date and time at the destination when it lands?",
        "the local date and time written as YYYY-MM-DD HH:MM, on the 24-hour clock", f"{land:%Y-%m-%d %H:%M}",
        f"Take-off is {leave.astimezone(timezone.utc):%H:%M} UTC on {say(leave.astimezone(timezone.utc))}, so "
        f"landing is {utc:%H:%M} UTC on {say(utc)}. Moving to {offset(here)} gives {land:%Y-%m-%d %H:%M}.")


ISO_RULE = ("In ISO 8601, weeks run from Monday to Sunday, and week 1 of a year is the week that contains that "
            "year's first Thursday.")


def iso_week_label():
    day = date(2027, 1, 1)
    year, week, _ = day.isocalendar()
    thursday = day + DAY * (3 - day.weekday())
    assert year == thursday.year and week == (thursday.timetuple().tm_yday - 1) // 7 + 1
    ask("iso-week-label", "iso-weeks", 2,
        f"{ISO_RULE} Days before week 1 belong to the last week of the previous year. An archive files every "
        f"document under its ISO year and week. Under which label does it file a document dated {say(day)}?",
        "the ISO year and the two-digit week number written like 2031-W07", f"{year}-W{week:02d}",
        f"{say(day)} is a {day:%A}, so the Thursday of its week is {say(thursday)}. The week therefore belongs "
        f"to {year}, and that Thursday is number {week} of the year.")


def iso_week_monday():
    year, week = 2028, 23
    answer = date.fromisocalendar(year, week, 1)
    first = date.fromisocalendar(year, 1, 1)
    thursday = next(d for d in days(date(year, 1, 1), date(year, 1, 7)) if d.weekday() == 3)
    assert first == thursday - 3 * DAY and answer == first + 7 * (week - 1) * DAY
    ask("iso-week-monday", "iso-weeks", 2,
        f"{ISO_RULE} A factory plans its production by these week numbers. On which date does week {week} of "
        f"{year} begin?",
        DATE, answer,
        f"The first Thursday of {year} is {say(thursday)}, so week 1 begins on Monday {say(first)}. Adding "
        f"{week - 1} weeks gives {answer}.")


def workshop_days():
    first, last = date(2027, 4, 21), date(2027, 5, 18)
    closed = [date(2027, 4, 23), date(2027, 5, 1), date(2027, 5, 3)]
    weekdays = [d for d in days(first, last) if d.weekday() < 5]
    lost = [d for d in closed if d in weekdays]
    answer = len(weekdays) - len(lost)
    assert answer == len(set(weekdays) - set(closed)) and len(lost) == 2
    ask("workshop-days", "working-days", 2,
        f"A repair workshop opens from Monday to Friday and is closed at weekends. It will also be closed on "
        f"{say(closed[0])}, {say(closed[1])} and {say(closed[2])}. {say(first)} is a {first:%A}. On how many "
        f"days will the workshop be open from {say(first)} to {say(last)}, counting both of those dates?",
        NUMBER, answer,
        f"The period has {len(weekdays)} days from Monday to Friday. {say(closed[1])} is a {closed[1]:%A} and "
        f"changes nothing, so the extra closures remove {len(lost)} days and {answer} remain.")


def guesthouse_rooms():
    stays = [("Adaeze", 2, 6), ("Bram", 4, 9), ("Chiyo", 6, 8), ("Dalia", 5, 8), ("Emeka", 8, 12),
             ("Farid", 7, 10), ("Greta", 9, 11)]
    nights = {n: [who for who, a, b in stays if a <= n < b] for n in range(1, 13)}
    answer = max(map(len, nights.values()))

    def fits(rooms):
        return any(all(plan[i] != plan[j] or stays[i][2] <= stays[j][1] or stays[j][2] <= stays[i][1]
                       for i in range(len(stays)) for j in range(i))
                   for plan in product(range(rooms), repeat=len(stays)))
    assert fits(answer) and not fits(answer - 1)
    busiest = [n for n, who in nights.items() if len(who) == answer]
    assert len(busiest) == 1
    ask("guesthouse-rooms", "overlapping-bookings", 2,
        "A guesthouse has these reservations for July. Each guest needs a room of their own and keeps the same "
        "room for the whole stay.\n\n"
        + "\n".join(f"- {who}: arrives {a} July, leaves {b} July" for who, a, b in stays)
        + "\n\nGuests leave in the morning and arrive in the afternoon, so a room can be used by a new guest on "
        "the day the previous one leaves. What is the smallest number of rooms that is enough for all of them?",
        NUMBER, answer,
        f"The busiest night is the one that starts on {busiest[0]} July, with {', '.join(nights[busiest[0]])}, "
        f"so {answer} rooms are needed. Trying every way to assign rooms confirms that {answer} are enough.")


def early_paydays():
    year = 2027
    ends = [date(year, m, monthrange(year, m)[1]) for m in range(1, 13)]
    paydays = [max(d for d in days(e.replace(day=1), e) if d.weekday() < 5) for e in ends]
    early = [e for e, p in zip(ends, paydays) if p != e]
    assert early == [e for e in ends if e.isoweekday() >= 6]
    ask("early-paydays", "recurring-events", 2,
        "A bakery pays its staff once a month, on the last working day of that month. Working days are Monday to "
        f"Friday; ignore public holidays. In how many months of {year} does payday come before the last calendar "
        "day of the month?",
        NUMBER, len(early),
        "Payday comes early when a month ends on a Saturday or Sunday. In "
        f"{year} that happens in {', '.join(f'{e:%B}' for e in early)}: {len(early)} months.")


# --- Level 3 ---------------------------------------------------------------

def contract_chain():
    start, wait = date(2027, 10, 31), 41

    def settle(d):
        """Saturday goes back to Friday, Sunday goes forward to Monday."""
        return d + DAY * {5: -1, 6: 1}.get(d.weekday(), 0)
    one = add_months(start, 4)
    two = add_months(one, 3)
    three = two + wait * DAY
    end = settle(three)
    assert end != three, "The weekend rule must matter"
    slips = [settle(add_months(start, 7) + wait * DAY),  # returning to day 31 after February
             settle(date(2028, 5, 28) + wait * DAY),  # forgetting the leap day
             settle(start + (7 * 30 + wait) * DAY)]  # months of 30 days
    assert end not in slips
    ask("contract-chain", "adding-months", 3,
        f"A rental agreement begins on {say(start)}. Its end date is found with these steps, each one applied to "
        f"the result of the step before:\n\n1. Add 4 months.\n2. Add 3 months.\n3. Add {wait} days.\n4. If the "
        "result is a Saturday, move it back to the Friday before. If it is a Sunday, move it forward to the "
        "Monday after. Otherwise leave it as it is.\n\nAdding months keeps the day number of the date it is "
        "applied to. If the target month does not have that day, use the last day of the target month. What is "
        "the end date?",
        DATE, end,
        f"Step 1 gives {one} because February 2028 has 29 days, step 2 gives {two}, and step 3 gives {three}, a "
        f"{three:%A}. Step 4 moves it to {end}, a {end:%A}.")


def ferry_cycles():
    engine, drill = (date(2027, 1, 5), 12), (date(2027, 1, 11), 18)
    span = days(date(2027, 1, 1), date(2029, 12, 31))
    due = [{first + every * n * DAY for n in range(200)} for first, every in (engine, drill)]
    both = [d for d in span if d in due[0] and d in due[1]]
    answer = next(d for d in both if d.weekday() == 6)
    assert {(b - a).days for a, b in zip(both, both[1:])} == {36} and both.index(answer) > 1
    ask("ferry-cycles", "recurring-events", 3,
        f"The engine of a ferry is serviced every {engine[1]} days, and the first service is on "
        f"{say(engine[0])}. The crew holds a rescue drill every {drill[1]} days, and the first drill is on "
        f"{say(drill[0])}. Both schedules continue through weekends and holidays without changes. What is the "
        "first date that has both a service and a drill and is also a Sunday?",
        DATE, answer,
        f"The two schedules first meet on {both[0]}, a {both[0]:%A}, and then every 36 days, which moves the "
        f"weekday forward by one each time. The first of those dates on a Sunday is {answer}.")


def reading_group():
    months = [(2027, m) for m in range(1, 13)] + [(2028, 1)]
    meetings = [[d for d in days(date(y, m, 1), date(y, m, monthrange(y, m)[1])) if d.weekday() == 3][2]
                for y, m in months]
    assert all(15 <= d.day <= 21 for d in meetings)
    gaps = [(b - a).days for a, b in zip(meetings, meetings[1:])]
    assert set(gaps) == {28, 35} and sum(gaps) == (meetings[-1] - meetings[0]).days
    answer = gaps.count(35)
    ask("reading-group", "recurring-events", 3,
        "A reading group meets on the third Thursday of every month. Look at its meetings from January 2027 to "
        f"January 2028, both included: {len(meetings)} meetings with {len(gaps)} gaps between one meeting and the "
        "next. How many of those gaps are exactly 35 days long?",
        NUMBER, answer,
        f"The first meeting is on {meetings[0]} and the last on {meetings[-1]}, {sum(gaps)} days apart. Every gap "
        f"is 28 or 35 days, and twelve gaps of 28 days cover {12 * 28}. The other {sum(gaps) - 12 * 28} days are "
        f"{answer} extra weeks, so {answer} gaps have 35 days.")


def studio_free_time():
    opens, closes, tidy = 8 * 60, 20 * 60, 15
    bookings = [(15 * 60, 17 * 60 + 30), (8 * 60 + 30, 10 * 60), (12 * 60 + 20, 13 * 60),
                (9 * 60 + 15, 10 * 60 + 45), (16 * 60, 16 * 60 + 45), (18 * 60 + 50, 19 * 60 + 50),
                (11 * 60 + 30, 12 * 60 + 15)]
    answer = sum(not any(a <= m < b + tidy for a, b in bookings) for m in range(opens, closes))
    merged = []
    for a, b in sorted((a, min(b + tidy, closes)) for a, b in bookings):
        if merged and a <= merged[-1][1]:
            merged[-1][1] = max(merged[-1][1], b)
        else:
            merged.append([a, b])
    used = sum(b - a for a, b in merged)
    assert answer == closes - opens - used
    ask("studio-free-time", "overlapping-bookings", 3,
        f"A music studio with several rooms is open from {clock(opens)} to {clock(closes)}. Today it has these "
        "bookings, and some of them overlap:\n\n"
        + "\n".join(f"- {clock(a)} to {clock(b)}" for a, b in bookings)
        + f"\n\nThe {tidy} minutes right after the end of each booking are reserved for tidying up, even when "
        "another booking is running at that moment. Time after closing does not count. For how many minutes "
        "between opening and closing is there neither a booking nor any tidying up?",
        NUMBER, answer,
        "With the tidying time added and overlaps joined, the busy periods are "
        + ", ".join(f"{clock(a)}-{clock(b)}" for a, b in merged)
        + f". They cover {used} of the {closes - opens} opening minutes, which leaves {answer}.")


def three_offices():
    offices = [("Anjali", 345, 8 * 60 + 30, 17 * 60 + 30), ("Matteo", 60, 9 * 60, 17 * 60),
               ("Paola", -150, 8 * 60, 16 * 60)]
    length = 45
    base = datetime(2027, 6, 9, tzinfo=timezone.utc)

    def works(moment):
        for _, off, a, b in offices:
            local = moment.astimezone(zone(off))
            start = local.hour * 60 + local.minute
            if not (a <= start and start + length <= b):
                return False
        return True
    starts = [base + MINUTE * m for m in range(24 * 60) if works(base + MINUTE * m)]
    low = max(a - off for _, off, a, _ in offices)
    high = min(b - off for _, off, _, b in offices)
    last = starts[-1]
    assert last == base + MINUTE * (high - length) and starts[0] == base + MINUTE * low
    local = last.astimezone(zone(offices[2][1]))
    ask("three-offices", "time-zones", 3,
        "Three colleagues work these hours, each on their own local clock:\n\n"
        + "\n".join(f"- {who} ({offset(off)}): {clock(a)} to {clock(b)}" for who, off, a, b in offices)
        + f"\n\nThey want a {length}-minute meeting on a day when all three work. The whole meeting must fit "
        "inside the working hours of every one of them, and it may end exactly when somebody's working day ends. "
        f"What is the latest time at which it can start, on {offices[2][0]}'s local clock?",
        TIME, f"{local:%H:%M}",
        f"In UTC all three are at work from {clock(low)} to {clock(high)}. A {length}-minute meeting must start "
        f"by {last:%H:%M} UTC, which is {local:%H:%M} at {offset(offices[2][1])}.")


def leap_day_birthday():
    born, after, weekday = date(2004, 2, 29), 18, "Friday"

    def birthday(year):
        return date(year, 2, 29) if isleap(year) else date(year, 3, 1)
    later = [(age, birthday(born.year + age)) for age in range(after + 1, 60)]
    age, day = next((a, d) for a, d in later if f"{d:%A}" == weekday)
    assert age > after + 5
    ask("leap-day-birthday", "leap-years", 3,
        f"Leilani was born on {say(born)}. In years without a 29 February she celebrates her birthday on 1 March. "
        f"What age does she reach on the first birthday after her {after}th that falls on a {weekday}?",
        NUMBER, age,
        "The celebration days from age "
        f"{after + 1} on are " + ", ".join(f"{d:%a} {d.year}" for a, d in later if a <= age)
        + f". The first {weekday} is {say(day)}, when she turns {age}.")


for build in (library_loan, seedlings_weekday, single_leap_year, video_call, night_train, old_photograph,
              leap_year_count, subscription_renewal, lighting_rig, flight_arrival, iso_week_label,
              iso_week_monday, workshop_days, guesthouse_rooms, early_paydays, contract_chain, ferry_cycles,
              reading_group, studio_free_time, three_offices, leap_day_birthday):
    build()

write(
    name="dates-and-calendars",
    version="2",
    title="Dates and calendars",
    summary="Tests whether a model can count days, find weekdays, add months, compare time zones and spot booking "
            "clashes, the small sums behind any schedule or deadline.",
    language="en",
    tags=["dates", "calendar", "time-zones", "planning"],
    problems=PROBLEMS,
    source="Original questions, generated by catalog/authoring/dates_and_calendars.py",
    selection="Questions around fixed dates; every answer is computed by the script, and most are checked a "
              "second way, such as stepping through every day or minute.",
)
