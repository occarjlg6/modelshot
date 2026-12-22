"""Builds the "read-sql" listing: read a small table and a query, say what comes back.

The reference of every question is what SQLite returns. Each one is also
 - worked out a second time in plain Python (`check`),
 - run again with the rows stored in other orders, so the order asked for is fully fixed,
 - compared with queries that hold a common misreading (`mistakes`), which must give
   something else, so that a wrong reading cannot pass by luck.
"""
import random
import sqlite3
from collections import Counter, defaultdict
from fractions import Fraction

from listing import PLAIN, problem, write

problems = []


class Table:
    def __init__(self, name, columns, rows):
        self.name, self.columns, self.rows = name, columns.split(), rows
        assert all(len(row) == len(self.columns) for row in rows)

    def text(self):
        cells = [self.columns] + [["NULL" if v is None else str(v) for v in row] for row in self.rows]
        widths = [max(len(row[i]) for row in cells) for i in range(len(self.columns))]
        lines = [" | ".join(v.ljust(w) for v, w in zip(row, widths)).rstrip() for row in cells]
        lines.insert(1, "-+-".join("-" * w for w in widths))
        return f"Table {self.name}\n" + "\n".join(lines)

    def dicts(self):
        return [dict(zip(self.columns, row)) for row in self.rows]


def run(tables, sql, shuffle=None):
    db = sqlite3.connect(":memory:")
    for table in tables:
        kinds = []
        for i in range(len(table.columns)):
            values = [row[i] for row in table.rows if row[i] is not None]
            kinds.append("INTEGER" if all(isinstance(v, int) for v in values) else "TEXT")
        db.execute(f"CREATE TABLE {table.name} ({', '.join(map(' '.join, zip(table.columns, kinds)))})")
        rows = list(table.rows)
        if shuffle:
            shuffle.shuffle(rows)
        db.executemany(f"INSERT INTO {table.name} VALUES ({', '.join('?' * len(kinds))})", rows)
    if shuffle and shuffle.random() < 0.5:
        db.execute("PRAGMA reverse_unordered_selects = ON")
    rows = db.execute(sql).fetchall()
    db.close()
    assert all(len(row) == 1 for row in rows), "Queries return one column"
    return [row[0] for row in rows]


def show(values):
    """The way an answer is written: whole numbers without a decimal point, ', ' between values."""
    out = []
    for v in values:
        assert v is not None
        if isinstance(v, float) and v.is_integer():
            v = int(v)
        out.append(str(v))
    return ", ".join(out)


def add(id, skill, difficulty, intro, tables, sql, ask, form, check, rationale, mistakes):
    result = run(tables, sql)
    assert result, id
    assert show(result) == show(check), (id, result, check)
    rng = random.Random(id)
    for _ in range(40):
        assert run(tables, sql, rng) == result, f"{id}: the order is not fully fixed"
    for other in mistakes:
        assert other != sql and show(run(tables, other)) != show(result), (id, other)
    many = len(result) > 1
    assert many == (form in ("names", "numbers")), id
    looks = {
        "whole": "X is a whole number written in digits.",
        "names": "X is the returned values in the order returned, all on one line, with a comma and one space between them.",
        "numbers": "X is the returned numbers in the order returned, in digits, all on one line, with a comma and one space between them.",
    }[form]
    if form in ("whole", "numbers"):
        assert all(float(v).is_integer() for v in result), id
    nulls = any(v is None for t in tables for row in t.rows for v in row)
    prompt = "\n\n".join([
        intro,
        *[t.text() for t in tables],
        "Query\n" + sql,
        ask + (" NULL marks a missing value." if nulls else ""),
        "You can reason first. Finish with one line of the form: The answer is: X\n" + looks + PLAIN,
    ])
    problems.append(problem(id, "code", skill, difficulty, "bbeh_v1", prompt, show(result), rationale(show(result))))


# ---------------------------------------------------------------- level 1

loans = Table("loans", "id book branch days_late", [
    (1, "Tide Tables", "North", 5),
    (2, "Clay and Glaze", "South", 9),
    (3, "The Paper Kite", "North", 3),
    (4, "Bread at Home", "North", 0),
    (5, "Maps of Rivers", "East", 4),
    (6, "Knots", "North", 2),
    (7, "Winter Gardens", "South", 3),
    (8, "Small Engines", "North", 11),
])
late = [r["id"] for r in loans.dicts() if r["branch"] == "North" and r["days_late"] >= 3]
add("late-loans-count", "sql-filter", 1,
    "A library keeps its open loans in this table.",
    [loans],
    "SELECT COUNT(*)\nFROM loans\nWHERE branch = 'North'\n  AND days_late >= 3;",
    "The query is standard SQL as run by SQLite. Which single value does it return?",
    "whole", [len(late)],
    lambda a: f"The rows that meet both conditions are those with id {', '.join(map(str, late))}, "
              f"so the count is {a}. A loan that is exactly 3 days late counts because of >=.",
    ["SELECT COUNT(*) FROM loans WHERE branch = 'North' AND days_late > 3",
     "SELECT COUNT(*) FROM loans WHERE days_late >= 3"])

runners = Table("runners", "name club minutes", [
    ("Ngozi", "Harbour", 52),
    ("Emil", "Hilltop", 47),
    ("Sakura", "Harbour", 49),
    ("Tariq", "Lakeside", 47),
    ("Ines", "Hilltop", 55),
    ("Bogdan", "Lakeside", 49),
    ("Leilani", "Harbour", 51),
])
by_name_desc = sorted(runners.dicts(), key=lambda r: r["name"], reverse=True)
add("fastest-runners-order", "sql-order-limit", 1,
    "The results of a fun run, one row for each runner.",
    [runners],
    "SELECT name\nFROM runners\nORDER BY minutes ASC, name DESC\nLIMIT 4;",
    "SQLite runs this query. Which names come back, and in which order?",
    "names", [r["name"] for r in sorted(by_name_desc, key=lambda r: r["minutes"])][:4],
    lambda a: "The shortest times come first, and runners with the same time are put in reverse "
              f"alphabetical order. The first four rows are {a}.",
    ["SELECT name FROM runners ORDER BY minutes ASC, name ASC LIMIT 4",
     "SELECT name FROM runners ORDER BY minutes DESC, name DESC LIMIT 4"])

parcels = Table("parcels", "id origin weight_kg", [
    (101, "Porto", 4),
    (102, "Lagos", 1),
    (103, "Osaka", 6),
    (104, "Porto", 3),
    (105, "Quito", 2),
    (106, "Osaka", 1),
    (107, "Tartu", 8),
    (108, "Porto", 5),
])
heavy = sorted({r["origin"] for r in parcels.dicts() if r["weight_kg"] > 2})
add("distinct-parcel-origins", "sql-distinct", 1,
    "A depot writes down where each parcel was sent from.",
    [parcels],
    "SELECT COUNT(DISTINCT origin)\nFROM parcels\nWHERE weight_kg > 2;",
    "What number does this query return? It is standard SQL as run by SQLite.",
    "whole", [len(heavy)],
    lambda a: f"Among the parcels heavier than 2 kg the different origins are {', '.join(heavy)}, "
              f"which makes {a}. Origins that repeat are counted once.",
    ["SELECT COUNT(origin) FROM parcels WHERE weight_kg > 2",
     "SELECT COUNT(DISTINCT origin) FROM parcels",
     "SELECT COUNT(DISTINCT origin) FROM parcels WHERE weight_kg >= 2"])

goods = Table("products", "id name price", [
    (1, "rye loaf", 4),
    (2, "plum cake", 9),
    (3, "sesame roll", 2),
])
sales = Table("orders", "id customer product_id qty", [
    (1, "Ilse", 3, 6),
    (2, "Rohan", 2, 1),
    (3, "Ilse", 1, 2),
    (4, "Mirembe", 1, 3),
    (5, "Ilse", 2, 1),
    (6, "Rohan", 3, 4),
])
price = {r["id"]: r["price"] for r in goods.dicts()}
lines = [(r["qty"], price[r["product_id"]]) for r in sales.dicts() if r["customer"] == "Ilse"]
add("bakery-order-total", "sql-join", 1,
    "A bakery has a table of products and a table of orders. Prices are whole numbers.",
    [goods, sales],
    "SELECT SUM(o.qty * p.price)\nFROM orders AS o\nJOIN products AS p ON p.id = o.product_id\nWHERE o.customer = 'Ilse';",
    "Give the value that the query returns. It is standard SQL as run by SQLite.",
    "whole", [sum(q * p for q, p in lines)],
    lambda a: "Match each order from Ilse with the price of its product: "
              + " + ".join(f"{q} x {p}" for q, p in lines) + f" = {a}.",
    ["SELECT SUM(o.qty * p.price) FROM orders AS o JOIN products AS p ON p.id = o.id WHERE o.customer = 'Ilse'",
     "SELECT SUM(o.qty * p.price) FROM orders AS o JOIN products AS p ON p.id = o.product_id"])

# ---------------------------------------------------------------- level 2

classes = Table("classes", "id title", [
    (1, "Weaving"), (2, "Pottery"), (3, "Bookbinding"), (4, "Drawing"), (5, "Origami"),
])
signups = Table("signups", "id class_id student", [
    (1, 2, "Anselm"), (2, 4, "Bao"), (3, 2, "Chidi"), (4, 1, "Delphine"),
    (5, 4, "Eun-ji"), (6, 2, "Farid"), (7, None, "Greta"), (8, 1, "Hemi"), (9, 2, "Ishaan"),
])
taken = {c["title"]: sum(s["class_id"] == c["id"] for s in signups.dicts()) for c in classes.dicts()}
add("class-signup-counts", "sql-left-join", 2,
    "An evening school lists its classes in one table and the sign-ups in another. A sign-up without a class_id is still waiting for a place.",
    [classes, signups],
    "SELECT COUNT(s.id)\nFROM classes AS c\nLEFT JOIN signups AS s ON s.class_id = c.id\nGROUP BY c.id, c.title\nORDER BY c.title;",
    "The query, standard SQL as run by SQLite, returns a single column of numbers. Which numbers, from the first row to the last?",
    "numbers", [taken[t] for t in sorted(taken)],
    lambda a: "In title order the classes have " + ", ".join(f"{t} {taken[t]}" for t in sorted(taken))
              + ". The LEFT JOIN keeps classes without sign-ups, and COUNT(s.id) gives 0 for them because their s.id is NULL.",
    ["SELECT COUNT(*) FROM classes AS c LEFT JOIN signups AS s ON s.class_id = c.id GROUP BY c.id, c.title ORDER BY c.title",
     "SELECT COUNT(s.id) FROM classes AS c JOIN signups AS s ON s.class_id = c.id GROUP BY c.id, c.title ORDER BY c.title",
     "SELECT COUNT(s.id) FROM classes AS c LEFT JOIN signups AS s ON s.class_id = c.id GROUP BY c.id, c.title ORDER BY c.id"])

stalls = Table("takings", "id market amount status", [
    (1, "Riverside", 60, "paid"),
    (2, "Old Mill", 120, "paid"),
    (3, "Station", 45, "paid"),
    (4, "Riverside", 70, "void"),
    (5, "Harbour", 55, "paid"),
    (6, "Station", 40, "paid"),
    (7, "Riverside", 35, "paid"),
    (8, "Harbour", 65, "paid"),
    (9, "Station", 30, "paid"),
    (10, "Old Mill", 50, "void"),
    (11, "Castle", 50, "paid"),
    (12, "Castle", 50, "paid"),
])
paid = defaultdict(list)
for r in stalls.dicts():
    if r["status"] == "paid":
        paid[r["market"]].append(r["amount"])
kept = {m: sum(v) for m, v in paid.items() if len(v) >= 2 and sum(v) > 95}
add("market-takings-having", "sql-group-having", 2,
    "A craft seller notes the takings of each market day. Days marked void were cancelled.",
    [stalls],
    "SELECT market\nFROM takings\nWHERE status = 'paid'\nGROUP BY market\nHAVING COUNT(*) >= 2\n   AND SUM(amount) > 95\nORDER BY SUM(amount) DESC, market;",
    "Which markets does the query list, in order? It is standard SQL as run by SQLite.",
    "names", sorted(kept, key=lambda m: (-kept[m], m)),
    lambda a: "Only paid rows are grouped. The groups with at least two rows and a sum above 95 are "
              + ", ".join(f"{m} ({kept[m]})" for m in sorted(kept, key=lambda m: (-kept[m], m)))
              + "; " + ", ".join(f"{m} has {len(v)} paid row{'s' * (len(v) > 1)} and a sum of {sum(v)}"
                                 for m, v in sorted(paid.items()) if m not in kept) + ".",
    ["SELECT market FROM takings GROUP BY market HAVING COUNT(*) >= 2 AND SUM(amount) > 95 ORDER BY SUM(amount) DESC, market",
     "SELECT market FROM takings WHERE status = 'paid' GROUP BY market HAVING SUM(amount) > 95 ORDER BY SUM(amount) DESC, market",
     "SELECT market FROM takings WHERE status = 'paid' GROUP BY market HAVING COUNT(*) >= 2 AND SUM(amount) > 95 ORDER BY market"])

ratings = Table("ratings", "id item stars", [
    (1, "kettle", 3), (2, "toaster", 5), (3, "kettle", None), (4, "kettle", 5),
    (5, "toaster", None), (6, "kettle", 4), (7, "kettle", None), (8, "kettle", 2), (9, "toaster", 1),
])
stars = [r["stars"] for r in ratings.dicts() if r["item"] == "kettle"]
given = [s for s in stars if s is not None]
mean = Fraction(sum(given), len(given))
add("average-times-rows", "sql-null-aggregates", 2,
    "Shoppers can leave a rating with or without stars.",
    [ratings],
    "SELECT AVG(stars) * COUNT(*)\nFROM ratings\nWHERE item = 'kettle';",
    "Work out the value this query returns. It is standard SQL as run by SQLite.",
    "whole", [float(mean * len(stars))],
    lambda a: f"AVG skips the NULL stars, so it is {sum(given)} / {len(given)} = {float(mean)}, "
              f"while COUNT(*) counts all {len(stars)} kettle rows. {float(mean)} x {len(stars)} = {a}.",
    ["SELECT AVG(stars) * COUNT(stars) FROM ratings WHERE item = 'kettle'",
     "SELECT AVG(COALESCE(stars, 0)) * COUNT(*) FROM ratings WHERE item = 'kettle'",
     "SELECT AVG(stars) * COUNT(*) FROM ratings"])

plants = Table("plants", "id name light water_days", [
    (1, "fern", "shade", 3),
    (2, "aloe", "sun", 14),
    (3, "ivy", None, 5),
    (4, "cactus", None, 21),
    (5, "basil", "sun", 2),
    (6, "orchid", "shade", 10),
    (7, "mint", "half", None),
    (8, "palm", "shade", None),
    (9, "jade", None, None),
])
picked = [r["name"] for r in plants.dicts()
          if (r["light"] is not None and r["light"] != "shade")
          or (r["water_days"] is not None and r["water_days"] > 7)]
unknown = [r["name"] for r in plants.dicts() if r["name"] not in picked and None in r.values()]
add("plants-unknown-light", "sql-null-comparison", 2,
    "Someone keeps notes on house plants, and some of the notes are incomplete.",
    [plants],
    "SELECT COUNT(*)\nFROM plants\nWHERE light <> 'shade'\n   OR water_days > 7;",
    "How many rows does the query count? It is standard SQL as run by SQLite.",
    "whole", [len(picked)],
    lambda a: f"A comparison with NULL is not true, so a row needs at least one side that is really true: {', '.join(picked)}, "
              f"which is {a} rows. {', '.join(unknown).capitalize()} have a missing value and no true side, so they are left out.",
    ["SELECT COUNT(*) FROM plants WHERE COALESCE(light, '') <> 'shade' OR water_days > 7",
     "SELECT COUNT(*) FROM plants WHERE light <> 'shade'",
     "SELECT COUNT(*) FROM plants WHERE light <> 'shade' AND water_days > 7",
     "SELECT COUNT(*) FROM plants WHERE light IS NOT NULL AND water_days IS NOT NULL AND (light <> 'shade' OR water_days > 7)"])

crates = Table("crates", "id weight_kg express", [
    (1, 25, 1), (2, 4, 1), (3, 12, 0), (4, 20, 0), (5, 5, 0), (6, 31, 0), (7, 8, 1), (8, 2, 0),
])


def fee(row):
    if row["weight_kg"] > 20:
        return 15
    if row["express"] == 1:
        return 10
    return 6 if row["weight_kg"] > 5 else 3


fees = [fee(r) for r in crates.dicts()]
add("crate-fee-case", "sql-case", 2,
    "A courier works out a fee for each crate. In the column express, 1 means yes and 0 means no.",
    [crates],
    "SELECT SUM(\n  CASE\n    WHEN weight_kg > 20 THEN 15\n    WHEN express = 1 THEN 10\n    WHEN weight_kg > 5 THEN 6\n    ELSE 3\n  END)\nFROM crates;",
    "What total does this query return? It is standard SQL as run by SQLite.",
    "whole", [sum(fees)],
    lambda a: f"CASE stops at the first condition that is true, so the fees for ids 1 to {len(fees)} are "
              f"{', '.join(map(str, fees))}. They add up to {a}.",
    ["SELECT SUM(CASE WHEN express = 1 THEN 10 WHEN weight_kg > 20 THEN 15 WHEN weight_kg > 5 THEN 6 ELSE 3 END) FROM crates",
     "SELECT SUM(CASE WHEN weight_kg >= 20 THEN 15 WHEN express = 1 THEN 10 WHEN weight_kg > 5 THEN 6 ELSE 3 END) FROM crates",
     "SELECT SUM(CASE WHEN weight_kg > 20 THEN 15 WHEN express = 1 THEN 10 WHEN weight_kg >= 5 THEN 6 ELSE 3 END) FROM crates",
     "SELECT SUM((weight_kg > 20) * 15 + (express = 1) * 10 + (weight_kg > 5) * 6) FROM crates"])

tools = Table("tools", "name kind price", [
    ("trowel", "garden", 12),
    ("chisel", "wood", 18),
    ("rake", "garden", 24),
    ("mallet", "wood", 22),
    ("shears", "garden", 30),
    ("ruler", "paper", 7),
    ("hand plane", "wood", 41),
    ("spade", "garden", 26),
    ("bone folder", "paper", 7),
    ("rasp", "wood", 15),
])
kinds = defaultdict(list)
for r in tools.dicts():
    kinds[r["kind"]].append(r["price"])
means = {k: Fraction(sum(v), len(v)) for k, v in kinds.items()}
above = sorted((r for r in tools.dicts() if r["price"] > means[r["kind"]]), key=lambda r: (r["price"], r["name"]))
add("above-own-kind-average", "sql-correlated-subquery", 2,
    "A tool library records what each tool cost.",
    [tools],
    "SELECT t.name\nFROM tools AS t\nWHERE t.price > (\n  SELECT AVG(x.price)\n  FROM tools AS x\n  WHERE x.kind = t.kind\n)\nORDER BY t.price, t.name;",
    "List the names that this query returns. It is standard SQL as run by SQLite.",
    "names", [r["name"] for r in above],
    lambda a: "Each tool is compared with the average price of its own kind: "
              + ", ".join(f"{k} {float(m):g}" for k, m in sorted(means.items()))
              + f". The tools strictly above it, from the cheapest up, are {a}.",
    ["SELECT name FROM tools WHERE price > (SELECT AVG(price) FROM tools) ORDER BY price, name",
     "SELECT t.name FROM tools AS t WHERE t.price >= (SELECT AVG(x.price) FROM tools AS x WHERE x.kind = t.kind) ORDER BY t.price, t.name",
     "SELECT t.name FROM tools AS t WHERE t.price > (SELECT AVG(x.price) FROM tools AS x WHERE x.kind = t.kind) ORDER BY t.name"])

rooms = Table("rooms", "id name", [(1, "Cedar"), (2, "Birch"), (3, "Maple"), (4, "Willow"), (5, "Aspen")])
bookings = Table("bookings", "id room_id guest", [
    (1, 3, "Oyelaran"), (2, 1, "Lindqvist"), (3, None, "Takeda"), (4, 3, "Marchetti"),
])
booked = [b["room_id"] for b in bookings.dicts()]
missing = [r["name"] for r in rooms.dicts() if r["id"] not in booked]


def sql_not_in(value, values):
    """NOT IN as SQL defines it: true, false or None (unknown)."""
    if value in [v for v in values if v is not None]:
        return False
    return None if None in values else True


add("free-rooms-not-in", "sql-not-in-null", 2,
    "A guest house keeps rooms and bookings. A booking that has no room yet has an empty room_id.",
    [rooms, bookings],
    "SELECT COUNT(*)\nFROM rooms\nWHERE id NOT IN (SELECT room_id FROM bookings);",
    "Which value does SQLite return for this query?",
    "whole", [sum(sql_not_in(r["id"], booked) is True for r in rooms.dicts())],
    lambda a: f"The list inside NOT IN holds a NULL, so for {', '.join(missing)} the test is unknown and not true, and for the "
              f"other rooms it is false. No row passes and the count is {a}, not {len(missing)}.",
    ["SELECT COUNT(*) FROM rooms WHERE id NOT IN (SELECT room_id FROM bookings WHERE room_id IS NOT NULL)"])

week_a = Table("week_a", "person hours", [
    ("Ayumi", 6), ("Kwame", 4), ("Ayumi", 6), ("Solveig", 8), ("Kwame", 7),
])
week_b = Table("week_b", "person hours", [
    ("Solveig", 8), ("Kwame", 5), ("Ayumi", 4), ("Kwame", 4), ("Solveig", 3), ("Dimitri", 8),
])
both = week_a.rows + week_b.rows
add("union-lost-hours", "sql-union", 2,
    "Volunteers write their hours in one table per week, one row for each visit.",
    [week_a, week_b],
    "SELECT\n  (SELECT SUM(hours) FROM (\n     SELECT person, hours FROM week_a\n     UNION ALL\n     SELECT person, hours FROM week_b) AS x)\n  -\n"
    "  (SELECT SUM(hours) FROM (\n     SELECT person, hours FROM week_a\n     UNION\n     SELECT person, hours FROM week_b) AS y);",
    "SQLite runs this query. What number comes back?",
    "whole", [sum(h for _, h in both) - sum(h for _, h in set(both))],
    lambda a: f"UNION ALL keeps every row and gives {sum(h for _, h in both)}. UNION keeps each pair of person and hours once, also inside one table, so it loses a second "
              + ", ".join(f"{p} {h}" for (p, h), n in sorted(Counter(both).items()) for _ in range(n - 1))
              + f" and gives {sum(h for _, h in set(both))}, which is {a} less.",
    # Only repeats across the two tables, or only repeats of the number of hours.
    ["SELECT SUM(hours) FROM (SELECT DISTINCT person, hours FROM week_a INTERSECT SELECT person, hours FROM week_b)",
     "SELECT (SELECT SUM(hours) FROM (SELECT hours FROM week_a UNION ALL SELECT hours FROM week_b))"
     " - (SELECT SUM(hours) FROM (SELECT hours FROM week_a UNION SELECT hours FROM week_b))"])

harvest = Table("harvest", "farm crop kilos", [
    ("Oakfield", "leeks", 80),
    ("Brook End", "beans", 45),
    ("Oakfield", "carrots", 120),
    ("Sunny Bank", "pears", 200),
    ("Brook End", "squash", 90),
    ("Oakfield", "beetroot", 80),
    ("High Moor", "potatoes", 310),
    ("Brook End", "onions", 70),
    ("High Moor", "kale", 60),
    ("High Moor", "turnips", 150),
])
farms = defaultdict(list)
for r in harvest.dicts():
    farms[r["farm"]].append((-r["kilos"], r["crop"]))
add("second-crop-per-farm", "sql-row-number", 2,
    "Four farms report what they harvested this month.",
    [harvest],
    "SELECT crop\nFROM (\n  SELECT farm, crop,\n         ROW_NUMBER() OVER (\n           PARTITION BY farm\n           ORDER BY kilos DESC, crop ASC\n         ) AS place\n  FROM harvest\n) AS ranked\n"
    "WHERE place = 2\nORDER BY farm;",
    "Which crops does the query return, from the first row to the last? It is standard SQL as run by SQLite.",
    "names", [sorted(v)[1][1] for _, v in sorted(farms.items()) if len(v) > 1],
    lambda a: "Within each farm the crops are numbered from the largest harvest down, with ties in alphabetical order. The second crops are "
              + ", ".join(f"{sorted(v)[1][1]} ({f})" for f, v in sorted(farms.items()) if len(v) > 1)
              + "; " + " and ".join(f for f, v in sorted(farms.items()) if len(v) == 1) + " has only one crop.",
    ["SELECT crop FROM (SELECT farm, crop, ROW_NUMBER() OVER (PARTITION BY farm ORDER BY kilos ASC, crop ASC) AS place FROM harvest) WHERE place = 2 ORDER BY farm",
     "SELECT crop FROM (SELECT farm, crop, ROW_NUMBER() OVER (PARTITION BY farm ORDER BY kilos DESC, crop DESC) AS place FROM harvest) WHERE place = 2 ORDER BY farm",
     "SELECT crop FROM (SELECT farm, crop, ROW_NUMBER() OVER (PARTITION BY farm ORDER BY kilos DESC, crop ASC) AS place FROM harvest) WHERE place = 2 ORDER BY crop"])

# ---------------------------------------------------------------- level 3

levels = Table("levels", "well day cm", [
    ("B", 3, 140), ("A", 1, 210), ("C", 2, 95), ("A", 4, 225), ("B", 1, 150),
    ("C", 5, 102), ("A", 2, 198), ("B", 6, 163), ("C", 1, 88), ("A", 7, 231),
    ("B", 4, 158), ("C", 3, 90), ("A", 5, 219), ("B", 7, 161),
])
rises = []
for well in "ABC":
    cms = [r["cm"] for r in sorted(levels.dicts(), key=lambda r: r["day"]) if r["well"] == well]
    rises.append([b - a for a, b in zip(cms, cms[1:]) if b > a])
add("well-level-rises", "sql-lag", 3,
    "Three wells are measured on some days of a week. The rows are stored in no special order.",
    [levels],
    "SELECT SUM(cm - previous)\nFROM (\n  SELECT cm,\n         LAG(cm) OVER (PARTITION BY well ORDER BY day) AS previous\n  FROM levels\n) AS steps\nWHERE cm > previous;",
    "What single value does the query return? It is standard SQL as run by SQLite.",
    "whole", [sum(map(sum, rises))],
    lambda a: "Sort each well by day and add only the steps that go up: "
              + "; ".join(f"well {w} gives {' + '.join(map(str, r))}" for w, r in zip("ABC", rises))
              + f". The total is {a}; the first reading of a well has no previous value and is left out.",
    ["SELECT SUM(cm - previous) FROM (SELECT cm, LAG(cm) OVER (PARTITION BY well ORDER BY day) AS previous FROM levels)",
     "SELECT SUM(cm - previous) FROM (SELECT cm, LAG(cm) OVER (ORDER BY day, well) AS previous FROM levels) WHERE cm > previous",
     "SELECT SUM(cm - previous) FROM (SELECT cm, LAG(cm) OVER (PARTITION BY well ORDER BY rowid) AS previous FROM levels) WHERE cm > previous",
     "SELECT SUM(cm - COALESCE(previous, 0)) FROM (SELECT cm, LAG(cm) OVER (PARTITION BY well ORDER BY day) AS previous FROM levels) WHERE cm > COALESCE(previous, 0)"])

tasks = Table("tasks", "id project cost", [
    (1, "bridge", 40), (2, "arbour", 25), (3, "bridge", 15), (4, "deck", 60),
    (5, "arbour", 35), (6, "canopy", 50), (7, "bridge", 30), (8, "canopy", 20),
])
payments = Table("payments", "id project paid", [
    (1, "bridge", 20), (2, "canopy", 30), (3, "arbour", 10), (4, "bridge", 25), (5, "arbour", 5), (6, "arbour", 30),
])
costs, pays = defaultdict(list), defaultdict(list)
for r in tasks.dicts():
    costs[r["project"]].append(r["cost"])
for r in payments.dicts():
    pays[r["project"]].append(r["paid"])
# Every task row meets every payment row of its project, or one empty row when there is none.
owed = {p: sum(c) * max(1, len(pays[p])) - sum(pays[p]) * len(c) for p, c in sorted(costs.items())}
add("project-balance-fan-out", "sql-join-fan-out", 3,
    "A garden builder has a table of task costs and a table of payments received. A project can have several rows in both.",
    [tasks, payments],
    "SELECT SUM(t.cost) - COALESCE(SUM(p.paid), 0)\nFROM tasks AS t\nLEFT JOIN payments AS p ON p.project = t.project\nGROUP BY t.project\nORDER BY t.project;",
    "Say exactly what this query returns, which may differ from what its author wanted. It is standard SQL as run by SQLite and returns a single column of numbers.",
    "numbers", list(owed.values()),
    lambda a: "The join pairs every task of a project with every payment of that project, so costs repeat once per payment and payments repeat once per task. This gives "
              + ", ".join(f"{p} {sum(costs[p]) * max(1, len(pays[p]))} - {sum(pays[p]) * len(costs[p])} = {v}" for p, v in owed.items()) + ".",
    ["SELECT SUM(t.cost) - COALESCE((SELECT SUM(paid) FROM payments AS p WHERE p.project = t.project), 0) FROM tasks AS t GROUP BY t.project ORDER BY t.project",
     "SELECT SUM(t.cost) - SUM(p.paid) FROM tasks AS t JOIN payments AS p ON p.project = t.project GROUP BY t.project ORDER BY t.project"])

players = Table("players", "name league points", [
    ("Zanele", "east", 70), ("Marek", "west", 75), ("Priya", "east", 90), ("Otto", "west", 64),
    ("Hana", "east", 90), ("Luca", "west", 88), ("Amina", "east", 80), ("Joon", "west", 75),
    ("Freya", "east", 90), ("Tevita", "east", 70), ("Nadia", "west", 75), ("Rui", "west", 80), ("Selma", "east", 66),
])
gap = []
for league in ("east", "west"):
    group = [r for r in players.dicts() if r["league"] == league]
    for r in sorted(group, key=lambda r: r["name"]):
        better = [o["points"] for o in group if o["points"] > r["points"]]
        rank, dense = len(better) + 1, len(set(better)) + 1
        if rank - dense == 2:
            gap.append((league, r["name"], rank, dense))
add("rank-minus-dense-rank", "sql-rank-ties", 3,
    "A chess club has two leagues, and some players have the same number of points.",
    [players],
    "SELECT name\nFROM (\n  SELECT name, league,\n         RANK() OVER (PARTITION BY league ORDER BY points DESC) AS r,\n         DENSE_RANK() OVER (PARTITION BY league ORDER BY points DESC) AS d\n  FROM players\n) AS ranked\n"
    "WHERE r - d = 2\nORDER BY league, name;",
    "Which names does the query return, in order? It is standard SQL as run by SQLite.",
    "names", [name for _, name, _, _ in gap],
    lambda a: "RANK leaves gaps after a tie and DENSE_RANK does not, and both start again in each league. The rows where they differ by exactly 2 are "
              + ", ".join(f"{n} ({r} and {d})" for _, n, r, d in gap) + ".",
    ["SELECT name FROM (SELECT name, league, ROW_NUMBER() OVER (PARTITION BY league ORDER BY points DESC, name) AS r, DENSE_RANK() OVER (PARTITION BY league ORDER BY points DESC) AS d FROM players) WHERE r - d = 2 ORDER BY league, name",
     "SELECT name FROM (SELECT name, league, RANK() OVER (ORDER BY points DESC) AS r, DENSE_RANK() OVER (ORDER BY points DESC) AS d FROM players) WHERE r - d = 2 ORDER BY league, name",
     "SELECT name FROM (SELECT name, league, RANK() OVER (PARTITION BY league ORDER BY points DESC) AS r, DENSE_RANK() OVER (PARTITION BY league ORDER BY points DESC) AS d FROM players) WHERE r - d >= 1 ORDER BY league, name",
     "SELECT name FROM (SELECT name, league, RANK() OVER (PARTITION BY league ORDER BY points DESC) AS r, DENSE_RANK() OVER (PARTITION BY league ORDER BY points DESC) AS d FROM players) WHERE r - d = 2 ORDER BY name"])

members = Table("members", "id name joined", [
    (1, "Adaeze", 2022), (2, "Birger", 2019), (3, "Catalina", 2021), (4, "Devika", 2023),
    (5, "Eero", 2021), (6, "Fatou", 2020), (7, "Gustavo", 2024), (8, "Hiroshi", 2022),
])
visits = Table("visits", "id member_id status", [
    (1, 3, "kept"), (2, 1, "missed"), (3, 5, "kept"), (4, 2, "kept"), (5, 8, "kept"), (6, 5, "kept"),
    (7, 4, "missed"), (8, 1, "kept"), (9, 8, "missed"), (10, 4, "missed"), (11, 3, "kept"), (12, 3, "missed"), (13, 6, "kept"),
])
keeps = {m["name"]: sum(v["member_id"] == m["id"] and v["status"] == "kept" for v in visits.dicts())
         for m in members.dicts() if m["joined"] >= 2021}
few = sorted((n for n in keeps if keeps[n] < 2), key=lambda n: (-keeps[n], n))
add("members-with-few-visits", "sql-left-join-filter", 3,
    "A climbing gym stores its members and their booked visits. A visit is either kept or missed.",
    [members, visits],
    "SELECT m.name\nFROM members AS m\nLEFT JOIN visits AS v\n  ON v.member_id = m.id\n AND v.status = 'kept'\nWHERE m.joined >= 2021\nGROUP BY m.id, m.name\nHAVING COUNT(v.id) < 2\nORDER BY COUNT(v.id) DESC, m.name;",
    "Give the names in the order in which the query returns them. It is standard SQL as run by SQLite.",
    "names", few,
    lambda a: "The status test is part of the join, so members without a kept visit stay in with a count of 0. Kept visits of members who joined in 2021 or later are "
              + ", ".join(f"{n} {k}" for n, k in keeps.items()) + ", and those below 2 are listed from the highest count down.",
    ["SELECT m.name FROM members AS m LEFT JOIN visits AS v ON v.member_id = m.id WHERE m.joined >= 2021 AND v.status = 'kept' GROUP BY m.id, m.name HAVING COUNT(v.id) < 2 ORDER BY COUNT(v.id) DESC, m.name",
     "SELECT m.name FROM members AS m LEFT JOIN visits AS v ON v.member_id = m.id WHERE m.joined >= 2021 GROUP BY m.id, m.name HAVING COUNT(v.id) < 2 ORDER BY COUNT(v.id) DESC, m.name",
     "SELECT m.name FROM members AS m LEFT JOIN visits AS v ON v.member_id = m.id AND v.status = 'kept' WHERE m.joined > 2021 GROUP BY m.id, m.name HAVING COUNT(v.id) < 2 ORDER BY m.name",
     "SELECT m.name FROM members AS m LEFT JOIN visits AS v ON v.member_id = m.id AND v.status = 'kept' WHERE m.joined >= 2021 GROUP BY m.id, m.name HAVING COUNT(v.id) < 2 ORDER BY m.name"])

required = Table("required", "topic", [("knots",), ("first aid",), ("radio",)])
badges = Table("badges", "person topic", [
    ("Tamsin", "knots"), ("Ravi", "radio"), ("Olena", "first aid"), ("Ravi", "knots"), ("Tamsin", "maps"),
    ("Kofi", "radio"), ("Olena", "knots"), ("Yara", "first aid"), ("Ravi", "first aid"), ("Tamsin", "first aid"),
    ("Kofi", "first aid"), ("Yara", "radio"), ("Olena", "radio"), ("Kofi", "radio"), ("Yara", "maps"), ("Yara", "knots"),
])
held = defaultdict(set)
for person, topic in badges.rows:
    held[person].add(topic)
need = {t for t, in required.rows}
short = [f"{p} lacks {' and '.join(sorted(need - held[p]))}" for p in sorted(held) if need - held[p]]
add("holds-every-required-badge", "sql-not-exists", 3,
    "A sailing group records the badges that people hold and the topics that a trip leader needs.",
    [required, badges],
    "SELECT DISTINCT b.person\nFROM badges AS b\nWHERE NOT EXISTS (\n  SELECT 1\n  FROM required AS r\n  WHERE NOT EXISTS (\n    SELECT 1\n    FROM badges AS x\n    WHERE x.person = b.person\n      AND x.topic = r.topic\n  )\n)\nORDER BY b.person DESC;",
    "Which people does the query return, from the first row to the last? It is standard SQL as run by SQLite.",
    "names", sorted((p for p in held if need <= held[p]), reverse=True),
    lambda a: f"The two NOT EXISTS keep a person when no required topic is missing from their badges. {', '.join(short)}, "
              f"and the others in reverse alphabetical order are {a}.",
    ["SELECT DISTINCT b.person FROM badges AS b JOIN required AS r ON r.topic = b.topic ORDER BY b.person DESC",
     "SELECT person FROM badges GROUP BY person HAVING COUNT(*) = (SELECT COUNT(*) FROM required) ORDER BY person DESC",
     "SELECT person FROM badges GROUP BY person HAVING COUNT(*) >= (SELECT COUNT(*) FROM required) ORDER BY person DESC"])

write(
    name="read-sql",
    version=1,
    title="Reading SQL queries",
    summary="Shows a small table and a database query and asks what comes back. Useful if you rely on a model to explain or check SQL.",
    language="en",
    tags=["sql", "databases", "code"],
    problems=problems,
    source="Original questions, generated by catalog/authoring/read_sql.py",
    selection="Hand-written tables and queries; every answer comes from running the query in SQLite and is worked out again in Python.",
)
