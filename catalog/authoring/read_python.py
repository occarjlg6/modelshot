"""Write the "read-python" listing. Every answer is the output of running the program."""
import os
import subprocess
import sys

from listing import PLAIN, problem, write

PROBLEMS = []


def run(code):
    """Run a program with different hash seeds and return its single printed line."""
    outputs = set()
    for seed in ("0", "1", "2", "3", "4"):
        done = subprocess.run([sys.executable, "-W", "error", "-c", code], capture_output=True, text=True,
                              env={**os.environ, "PYTHONHASHSEED": seed}, timeout=20)
        assert done.returncode == 0 and not done.stderr, done.stderr
        outputs.add(done.stdout)
    assert len(outputs) == 1, "The output depends on hash order"
    text = outputs.pop()
    assert text.endswith("\n") and text.count("\n") == 1, "Exactly one printed line"
    return text[:-1]


def ask(id, skill, level, lead, code, rationale, facts=()):
    """`facts` are expressions that must hold after the program, to back up the rationale."""
    code = code.strip("\n")
    assert 4 <= len(code.splitlines()) <= 18, id
    out = run(code)
    # `bbeh_v1`, the rule of version 1, ignores case, quotes and a final period, so none of them may carry information.
    assert out == out.strip() == out.lower() and "  " not in out and out[-1] not in ".?}", id
    if facts:
        run(code + "\n" + "\n".join(f"assert {fact}, {fact!r}" for fact in facts))
    prompt = (f"{lead}\n\n```python\n{code}\n```\n\nYou can reason first. Finish with one line of the form: "
              "The answer is: X\nHere X is exactly the line that the program prints when it is run with Python 3, with "
              "no quotes, backticks or comments added around it." + PLAIN)
    PROBLEMS.append(problem(id, "code", skill, level, "short_v1", prompt, out, rationale.format(out=out)))


# --- Level 1 ---------------------------------------------------------------

ask("slice-steps", "slicing", 1,
    "What does this program print?",
    '''
word = "lighthouse"
middle = word[2:7]
jumps = word[::-3]
print(middle + "-" + jumps)
''',
    "word[2:7] takes positions 2 to 6, and word[::-3] starts at the last letter and steps back three positions at "
    "a time (positions 9, 6, 3, 0). The program prints {out}.",
    ['middle == "".join(word[i] for i in (2, 3, 4, 5, 6))', 'jumps == "".join(word[i] for i in (9, 6, 3, 0))'])

ask("stock-defaults", "dictionaries", 1,
    "A small shop keeps its stock in a dictionary. Read the program and write down the line it prints.",
    '''
stock = {"pears": 4, "plums": 0}
for item in ["plums", "figs", "pears", "figs"]:
    stock[item] = stock.get(item, 10) - 1
print(stock["pears"], stock["plums"], stock["figs"])
''',
    "get returns 10 only when the key is missing. Plums exist with 0 and drop to -1, pears drop from 4 to 3, and "
    "figs start at 10 and drop twice to 8. The program prints {out}.",
    ['stock == {"pears": 3, "plums": -1, "figs": 8}'])

ask("double-or-keep", "comprehensions", 1,
    "This program builds one list from another. What is its output?",
    '''
nums = [3, 8, 5, 12, 7, 10]
picked = [n * 2 if n > 6 else n for n in nums if n % 4 != 0]
picked.append(len(nums))
print(picked)
''',
    "The condition at the end removes 8 and 12, the multiples of 4. Of the rest, 7 and 10 are above 6 and are "
    "doubled, and then the length of the original list, 6, is added. The program prints {out}.",
    ["picked == [3, 5, 14, 20, 6]"])

ask("split-and-strip", "string-methods", 1,
    "The text below contains stray spaces and an empty entry. What does the program print?",
    '''
line = "  red;green ;; blue  "
parts = [piece.strip() for piece in line.split(";")]
filled = [piece for piece in parts if piece]
print(len(parts), len(filled), "|".join(filled))
''',
    "Splitting on every semicolon gives four pieces, one of them empty. Strip removes the outer spaces and the "
    "empty piece is left out of the second list. The program prints {out}.",
    ['parts == ["red", "green", "", "blue"]'])


# --- Level 2 ---------------------------------------------------------------

ask("negative-division", "integer-division", 2,
    "Work out the result of this program, which divides negative whole numbers.",
    '''
total = 0
for a, b in [(-17, 5), (17, -5), (-17, -5)]:
    quotient = a // b
    rest = a % b
    total += quotient * 10 + rest
print(total)
''',
    "Python rounds // down and gives % the sign of the divisor. The pairs give -4 and 3, -4 and -3, then 3 and -2, "
    "so the sum is -37 - 43 + 28. The program prints {out}.",
    ["[divmod(-17, 5), divmod(17, -5), divmod(-17, -5)] == [(-4, 3), (-4, -3), (3, -2)]",
     "total == -37 - 43 + 28"])

ask("shared-default-list", "mutable-defaults", 2,
    "The function below has a list as the default value of a parameter. What does the program print?",
    '''
def add(item, bag=[]):
    bag.append(item)
    return len(bag)

first = add("rope")
second = add("lamp", [])
third = add("tent")
fourth = add("map", ["cup", "pan"])
print(first, second, third, fourth, add("salt"))
''',
    "The default list is created once and shared by every call that does not pass a list, so those calls return 1, "
    "2 and 3. The other two calls use their own lists. The program prints {out}.",
    ["(first, second, third, fourth) == (1, 1, 2, 3)", 'add.__defaults__[0] == ["rope", "tent", "salt"]'])

ask("late-binding", "closures", 2,
    "Two lists of small functions are created in different ways and then called. What is printed?",
    '''
late = []
for k in range(1, 4):
    late.append(lambda x: x * k)

early = [lambda x, k=k: x * k for k in range(1, 4)]

print(sum(f(10) for f in late), sum(f(10) for f in early))
''',
    "The functions in the first list look up k when they are called, and by then it is 3, so each returns 30. "
    "Those in the second list stored their own k and return 10, 20 and 30. The program prints {out}.",
    ["[f(10) for f in late] == [30, 30, 30]", "[f(10) for f in early] == [10, 20, 30]"])

ask("letter-sets", "sets", 2,
    "This program compares the letters of three words with set operations. Give the line it prints.",
    '''
a = set("planet")
b = set("plate")
c = set("talent")
either = (a ^ b) | (b - c)
print(len(a | c), len(b & c), "".join(sorted(either)))
''',
    "a | c has the six letters of planet, and b & c is a, e, l, t. Only n is in exactly one of a and b, and only p "
    "is in b but not in c. The program prints {out}.",
    ['a | c == set("planet")', 'b & c == set("aelt")', 'a ^ b == {"n"}', 'b - c == {"p"}'])

ask("sort-by-two-keys", "sorting", 2,
    "In what order do the words come out? Give the full line that this program prints.",
    '''
words = ["kiwi", "fig", "apple", "date", "plum", "lime", "pear"]
words.sort(key=lambda w: (-len(w), w[-1]))
middle = words.pop(3)
words.append(middle)
print(" ".join(words))
''',
    "Longer words come first, and equal lengths are ordered by last letter. Date and lime tie on e and keep their "
    "original order. The fourth word, kiwi, is then moved to the end. The program prints {out}.",
    ['middle == "kiwi"', 'words[:3] == ["apple", "date", "lime"]'])

ask("class-counter", "class-attributes", 2,
    "Pay attention to which names belong to the class and which belong to each object. What does this print?",
    '''
class Crate:
    count = 0
    labels = []

    def __init__(self, label):
        self.count += 1
        self.labels.append(label)

a = Crate("oak")
b = Crate("fir")
Crate.count = 5
c = Crate("ash")
print(a.count, b.count, c.count, len(a.labels))
''',
    "self.count += 1 reads the class value and stores the result on the object, so a and b keep 1 while c gets "
    "5 + 1. The labels list is never reassigned, so all three objects share it. The program prints {out}.",
    ["Crate.count == 5", 'Crate.labels == ["oak", "fir", "ash"]', '"labels" not in vars(a)'])

ask("halving-recursion", "recursion", 2,
    "The function f calls itself with smaller numbers. Follow the calls and give the printed line.",
    '''
def f(n):
    if n < 2:
        return n
    if n % 2 == 0:
        return f(n // 2) + 1
    return f(n - 1) * 2

print(f(23), f(40))
''',
    "Building up from the small cases: f(2)=2, f(4)=3, f(5)=6, f(10)=7, f(11)=14, f(22)=15 and f(23)=30. Also "
    "f(20)=8 and f(40)=9. The program prints {out}.",
    ["[f(n) for n in (2, 4, 5, 10, 11, 22, 23, 20, 40)] == [2, 3, 6, 7, 14, 15, 30, 8, 9]"])

ask("repeated-rows", "aliasing", 2,
    "A grid is made by repeating a row, and then some cells change. What does the program print at the end?",
    '''
grid = [[0] * 3] * 2
grid[0][1] = 5
grid[1] = grid[1][:]
grid[1][2] = 7
grid[0][0] = 1
print(grid)
''',
    "Both rows start as the same list, so the 5 appears in both. The slice then makes the second row a separate "
    "copy, and the 7 and the 1 each change one row only. The program prints {out}.",
    ["grid[0] is not grid[1]"])

ask("grouped-scores", "dictionaries", 2,
    "This program reads scores from a string and groups them by name. What does it print?",
    '''
scores = {}
for entry in "ivo:3,lea:5,ivo:4,mai:9,lea:2".split(","):
    name, value = entry.split(":")
    scores.setdefault(name, []).append(int(value))

totals = {name: sum(values) for name, values in scores.items() if len(values) > 1}
best = max(totals, key=lambda name: (totals[name], name))
print(best, totals[best], len(scores))
''',
    "Mai has only one score and is left out of the totals. Ivo and lea both reach 7, and the tie goes to the name "
    "that is later in the alphabet. There are three names in scores. The program prints {out}.",
    ['totals == {"ivo": 7, "lea": 7}'])

ask("strip-characters", "string-methods", 2,
    "Three string methods are applied to the same text. Give the line that this program prints.",
    '''
code = "xx-box-axe-xx"
core = code.strip("x-")
fewer = code.replace("x", "", 3)
where = code.rfind("x-")
print(core, fewer.count("x"), where)
''',
    "strip removes any x or hyphen from both ends until it meets another character. The text has six x and replace "
    "removes the first three. The last x followed by a hyphen is at position 5. The program prints {out}.",
    ['code.count("x") == 6', "where == 5", 'core == "box-axe"'])


# --- Level 3 ---------------------------------------------------------------

ask("shared-generator", "generators", 3,
    "One generator is read in three places. Work out what this program prints.",
    '''
def countdown(n):
    while n > 0:
        yield n
        n -= 2

numbers = countdown(15)
first = next(numbers)
some = [value for value, _ in zip(numbers, range(3))]
print(first, some, sum(numbers))
''',
    "next takes 15 and zip pairs 13, 11 and 9. To look for a fourth pair zip takes 7 before it finds that the range "
    "is finished, so 7 is lost and only 5, 3 and 1 are left for sum. The program prints {out}.",
    ["some == [13, 11, 9]", "list(countdown(15)) == [15, 13, 11, 9, 7, 5, 3, 1]"])

ask("finally-order", "exceptions", 3,
    "The loop below mixes else, continue, break and finally. What does the program print?",
    '''
log = []
for n in [2, 0, 5, -1, 4]:
    try:
        if n < 0:
            break
        log.append(10 // n)
    except ZeroDivisionError:
        log.append("z")
        continue
    else:
        log.append("k")
    finally:
        log.append("f")
print(len(log), "".join(str(x) for x in log))
''',
    "2 adds 5, k, f. 0 adds z, f, because finally runs even with continue. 5 adds 2, k, f. -1 breaks but still adds "
    "f, and 4 is never reached. The program prints {out}.",
    ['log == [5, "k", "f", "z", "f", 2, "k", "f", "f"]'])

ask("slice-surgery", "slicing", 3,
    "A list is changed three times through slices. What is the final list that gets printed?",
    '''
row = list(range(10))
row[2:5] = [20]
del row[-3::2]
row[::3] = [-1, -2]
print(row)
''',
    "The first change leaves 0, 1, 20, 5, 6, 7, 8, 9. The deletion starts at the third item from the end and "
    "removes 7 and 9. The last change replaces positions 0 and 3. The program prints {out}.",
    ["row == [-1, 1, 20, -2, 6, 8]"])

ask("memo-misses", "closures", 3,
    "The decorator stores results and counts how often the real function has to run. What is printed?",
    '''
def memo(fn):
    seen = {}
    def inner(n):
        if n not in seen:
            inner.misses += 1
            seen[n] = fn(n)
        return seen[n]
    inner.misses = 0
    return inner

@memo
def ways(n):
    return 1 if n < 2 else ways(n - 1) + ways(n - 3)

print(ways(7), ways.misses)
''',
    "From n = 2 to 7 the results are 2, 3, 4, 6, 9 and 13. The function runs once for each different argument, and "
    "those are the nine numbers from -1 to 7. The program prints {out}.",
    ["[ways(n) for n in range(2, 8)] == [2, 3, 4, 6, 9, 13]", "ways.misses == len(range(-1, 8)) == 9"])

ask("diamond-super", "inheritance", 3,
    "Four classes call each other through super(). Give the line that this program prints.",
    '''
class A:
    def go(self):
        return "a"

class B(A):
    def go(self):
        return "b" + super().go()

class C(A):
    def go(self):
        return super().go() + "c"

class D(B, C):
    def go(self):
        return "d" + super().go()

print(D().go(), B().go())
''',
    "For a D object the search order is D, B, C, A, so super() inside B leads to C, and C puts its letter after the "
    "a. For a plain B object super() leads straight to A. The program prints {out}.",
    ["[k.__name__ for k in D.__mro__[:4]] == ['D', 'B', 'C', 'A']"])


write(
    name="read-python",
    version="2",
    title="Reading Python code",
    summary="Shows a short Python program and asks what it prints. It tells you how well a model follows code step "
            "by step, which matters when it reviews or fixes yours.",
    language="en",
    tags=["python", "code", "tracing"],
    problems=PROBLEMS,
    source="Original questions, generated by catalog/authoring/read_python.py",
    selection="Short programs; each one is run with five hash seeds and its printed line is the "
              "reference.",
)
