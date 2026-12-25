"""Recalculate a simple Modelshot mock pair with Python 3.11+ and no dependencies.

Use original schema 2 writer output and the built-in exact and JSON field
rubrics, with one complete, unreviewed attempt per task. The recorded
references are inputs to this check. It cannot authenticate the responses,
regenerate the questions or verify the general snapshot schema.
"""

import argparse
from fractions import Fraction
import hashlib
import json
from math import comb
from pathlib import Path


def require(condition):
    if not condition:
        raise ValueError("inconsistent evidence or unsupported example")


def unique_object(pairs):
    result = dict(pairs)
    require(len(pairs) == len(result))
    return result


def compact(data, *, sort_keys=False):
    return json.dumps(data, ensure_ascii=False, allow_nan=False,
                      sort_keys=sort_keys, separators=(",", ":"))


def marks(task, answer):
    require(isinstance(answer, str) and isinstance(task["reference"], str))
    rubric = task["rubric"]["type"]
    if rubric == "exact":
        return [("Exact answer", int(answer == task["reference"]))]

    require(rubric == "json_fields")
    expected = json.loads(task["reference"], object_pairs_hook=unique_object)
    require(isinstance(expected, dict) and expected)
    try:
        actual = json.loads(answer, object_pairs_hook=unique_object)
    except ValueError:
        actual = None
    if not isinstance(actual, dict):
        actual = {}
    points = [("JSON shape", int(actual.keys() == expected.keys()))]
    for key in sorted(expected):
        # Python considers True == 1. Comparing JSON preserves the type.
        matches = key in actual and compact(actual[key], sort_keys=True) == compact(
            expected[key], sort_keys=True
        )
        points.append((key, int(matches)))
    return points


def read(path):
    require(path.is_file())
    with path.open("rb") as file:
        data = file.read(64 * 1024 * 1024 + 1)
    require(len(data) <= 64 * 1024 * 1024)
    doc = json.loads(data.decode("utf-8"), object_pairs_hook=unique_object)
    run = doc["run"]
    # Preserve the field order of the original Rust writer. Reordered input
    # requires the typed Rust decoder to restore the canonical order.
    require(hashlib.sha256(compact(run).encode()).hexdigest() == doc["sha256"])
    require(run["schema_version"] == 2 and run["grader"] == "criteria/1")
    require(run["simulated"] is True and run["model"]["provider"] == "mock")
    plan = run["plan"]
    require(plan["generator"] in ("modelshot/1", "modelshot/2", "modelshot/3") and plan["repeats"] == 1)
    require(plan["settings"]["pack"] is None and 0 < len(plan["tasks"]) <= 100)

    scores = {"replay": {}, "fresh": {}}
    criteria = 0
    for task, row in zip(plan["tasks"], run["observations"], strict=True):
        track = scores[task["track"]]
        slot = task["id"]
        require(slot == row["id"] and slot not in track and row["attempt"] == 1)
        require(not row["reviews"] and not row.get("failed_judgments"))
        require(row["response"]["status"] == "complete")
        calculated = marks(task, row["response"]["raw"])
        grade = row["original"]
        require(grade["method"] == "deterministic" and grade["unscored"] is None)
        for (name, points), stored in zip(calculated, grade["criteria"], strict=True):
            require(stored["name"] == name)
            require(type(stored["maximum"]) is int and stored["maximum"] == 1)
            require(type(stored["awarded"]) is int and stored["awarded"] == points)
            criteria += 1
        track[slot] = Fraction(sum(points for _, points in calculated), len(calculated))
    require(len(scores["replay"]) == len(scores["fresh"]) > 0)
    return doc, scores, criteria


def check(first, second):
    old, before, n = read(first)
    new, after, m = read(second)
    require(new["run"]["kind"] == "recheck" and new["run"]["parent_id"] == old["sha256"])
    previous = old["run"]["plan"]["tasks"]
    current = new["run"]["plan"]["tasks"]
    used = {task["prompt"] for task in previous}
    for a, b in zip(previous, current, strict=True):
        for key in ("track", "id", "category", "skill", "difficulty"):
            require(a[key] == b[key])
        if a["track"] == "replay":
            require(compact(a) == compact(b))
        else:
            require(b["prompt"] not in used)
            used.add(b["prompt"])

    print(f"SIMULATED. Verified both content IDs and {n + m} original scoring criteria.")
    for track in ("replay", "fresh"):
        left = before[track]
        right = after[track]
        print(f"{track} ({len(left)} tasks per snapshot)  "
              f"{float(sum(left.values()) / len(left)):.1%} -> "
              f"{float(sum(right.values()) / len(right)):.1%}")
    # Exact two-sided McNemar test, one full-credit indicator per replay prompt.
    # No test case or fresh prompt enters the discordant pair count.
    pairs = [(score == 1, after["replay"][key] == 1) for key, score in before["replay"].items()]
    losses = pairs.count((True, False))
    gains = pairs.count((False, True))
    total = losses + gains
    tail = sum(comb(total, k) for k in range(min(losses, gains) + 1))
    p = min(Fraction(1), Fraction(2 * tail, 2 ** total))
    print(f"Replay full credit  {losses} losses, {gains} gains. Exact p = {float(p):.10g}")
    print("Scripted examples only. This check uses the stored references.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("latest", type=Path)
    args = parser.parse_args()
    try:
        check(args.baseline, args.latest)
    except (OSError, KeyError, ValueError, TypeError, RecursionError):
        parser.exit(1, "Cannot verify this pair. Check the files and example requirements.\n")
