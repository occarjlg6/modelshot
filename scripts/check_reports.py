"""Optional end-to-end report test with Playwright, Chromium and offline mock captures."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from playwright.sync_api import sync_playwright


def exercise(page, folder, width):
    def open_report(filename):
        page.set_content((folder / filename).read_text(encoding="utf-8"))
        assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth")

    def options():
        return page.locator("#outcome option").all_text_contents()

    page.set_viewport_size({"width": width, "height": 900})
    open_report("one.html")
    assert set(options()) == {"All outcomes", "Failed", "Unscored"}
    page.select_option("#outcome", "Failure")
    assert page.locator(".item").count() == 4
    page.locator("#groups details summary").first.click()
    page.locator("#groups details button").first.click()
    assert page.locator("#skill").input_value() and page.locator(".item").count() == 1
    open_report("pair.html")
    assert {"Regressed", "Improved", "Newly ungraded"} <= set(options())
    times = page.locator("#subtitle").inner_text()
    assert len(re.findall(r"T[0-9:.]+Z", times)) == 2 and "→" in times, times
    page.select_option("#outcome", "Regressed")
    assert page.locator(".item").count() == 2
    page.locator(".item summary").first.click()
    assert "Lost one point" in page.locator(".item .detail").first.inner_text()
    assert "Content" in page.locator(".item .detail").first.inner_text()
    page.select_option("#track", "fresh")
    assert "Regressed" not in options() and "Newly ungraded" not in options()
    assert page.locator(".item").count() == 12
    page.select_option("#track", "replay")
    assert "Improved" in options()
    open_report("fixed.html")
    assert "N/A" in page.locator("#cards").inner_text()
    assert "Fresh" not in page.locator("#track option").all_text_contents()
    assert page.locator(".item").count() == 30
    open_report("written.html")
    # One answer was judged before and waits now, the other one never came.
    states = page.locator(".item summary").all_text_contents()
    assert sum("To judge" in s for s in states) == 1, states
    assert sum("Newly ungraded" in s for s in states) == 1, states
    assert "PARTIAL. 1 replay answer that had a grade waits for a judgment now." in page.content()
    page.select_option("#outcome", "Unscored")
    assert page.locator(".item").count() == 2
    open_report("person.html")
    # A report of one kind of grade shows an answer that lost it, too.
    states = page.locator(".item summary .badge").all_text_contents()
    assert states == ["Regressed", "Newly ungraded"], states
    page.locator(".item summary").last.click()
    lost = page.locator(".item .detail").inner_text()
    assert "Goodbye." in lost and "has no grade by the method “human”" in lost, lost
    open_report("regraded.html")
    states = page.locator(".item summary .badge").all_text_contents()
    assert states == ["Scored lower", "Newly graded"], states
    assert "Both snapshots hold the same answers" in page.locator("#alerts").inner_text()
    open_report("attempts.html")
    cards = page.locator("#cards").inner_text()
    assert "on the 11 attempts graded the same way in both runs" in cards, cards
    assert "Every graded answer: " in cards, cards
    open_report("format.html")
    row = page.locator("#groups tr").nth(1).inner_text()
    assert "15/18 graded\n5 format-only · 5 unclear" in row, row
    # Every column of the table fits in a wide window.
    if width >= 1300:
        assert page.evaluate("document.getElementById('groups').scrollWidth <= document.getElementById('groups').clientWidth")
    open_report("aggregate.html")
    assert not page.locator("#evidence").is_visible()
    open_report("aggregate-pair.html")
    changed = "Changed between the runs: the model, what the server reports about the model."
    assert changed in page.locator("#alerts").inner_text()
    assert "regressed" not in page.content()
    print(f"Passed report controls and evidence at {width}px")


def written(folder, run):
    """Two questions for a person. Both answers are judged first. Later one waits and one is missing."""
    (folder / "rows.csv").write_text("Say hello.,It greets\nSay goodbye.,It takes leave\n", encoding="utf-8")
    run("benchmark", "new", "--from", "rows.csv", "--rule", "written", "--name", "Words")

    def answers(sheet, texts, out, *source):
        run("prepare", *source, "--out", sheet)
        filled = json.loads((folder / sheet).read_text(encoding="utf-8"))
        for slot, text in zip(filled["responses"], texts):
            slot["answer"] = text
        (folder / sheet).write_text(json.dumps(filled), encoding="utf-8")
        run("import", sheet, "--model", "Chat", "--out", out)

    answers("first.json", ("Hello.", "Goodbye."), "read.modelshot", "--pack", "Words")
    judged = "read.modelshot"
    for question in ("1", "2"):
        out = f"judged-{question}.modelshot"
        run("review", judged, "--task", question, "--reviewer", "Tester", "--mark", "pass:it does", "--out", out)
        judged = out
    answers("second.json", ("Hello again.", None), "later.modelshot", "--baseline", judged)
    run("export", "later.modelshot", "--baseline", judged, "--out", "written.html")
    grade = ("--task", "1", "--reviewer", "Tester", "--mark", "fail:it does not", "--out")
    run("review", "later.modelshot", *grade, "later-1.modelshot")
    run("export", "later-1.modelshot", "--baseline", judged, "--method", "human", "--out", "person.html")
    run("review", judged, *grade, "strict.modelshot")
    run("export", "strict.modelshot", "--baseline", "judged-1.modelshot", "--method", "human", "--out", "regraded.html")


def attempts(run):
    """Two attempts for each question. A person grades one of them in the second run alone."""
    run("snapshot", "--model", "mock:regressed", "--repeats", "2", "--out", "twice.modelshot")
    run("recheck", "twice.modelshot", "--out", "again.modelshot")
    run("review", "again.modelshot", "--task", "1", "--reviewer", "Tester", "--mark", "pass:fine", "--out", "part.modelshot")
    run("export", "part.modelshot", "--baseline", "twice.modelshot", "--out", "attempts.html")


def wrong_format(folder, run):
    """Three attempts for each question. The later run gives some answers in another form, some unclear and some never."""
    for name, wraps in (("before", ("{}",)), ("after", ("**Answer:** {}", "It is not {}.", "{}"))):
        source = ("--baseline", "before.modelshot") if name == "after" else ("--preset", "quick", "--repeats", "3")
        run("prepare", *source, "--out", f"{name}.json")
        sheet = json.loads((folder / f"{name}.json").read_text(encoding="utf-8"))
        private = json.loads((folder / f"{name}.json.private.json").read_text(encoding="utf-8"))
        answers = {task["id"]: task["reference"] for task in private["plan"]["tasks"]}
        for i, slot in enumerate(sheet["responses"]):
            missing = name == "after" and i % 5 == 4
            slot["answer"] = None if missing else wraps[i % len(wraps)].format(answers[slot["task"]])
        (folder / f"{name}.json").write_text(json.dumps(sheet), encoding="utf-8")
        run("import", f"{name}.json", "--model", "Chat", "--out", f"{name}.modelshot")
    run("export", "after.modelshot", "--baseline", "before.modelshot", "--out", "format.html")


def main():
    cli = Path(sys.argv[1]).resolve()
    public = Path(__file__).resolve().parents[1] / "examples/bbeh-30.modelshot-pack"
    with tempfile.TemporaryDirectory() as work, sync_playwright() as pw:
        env = dict(os.environ, MODELSHOT_HOME=work)
        for key in ("OPENAI_API_KEY", "GEMINI_API_KEY", "OPENROUTER_API_KEY", "ANTHROPIC_API_KEY"):
            env.pop(key, None)

        def run(*args):
            subprocess.run([cli, *args], cwd=work, env=env, stdout=subprocess.DEVNULL, check=True)

        # The built-in benchmark has Fresh questions, and the offline example has none.
        (Path(work) / "demo").mkdir()
        first, again = "demo/baseline.modelshot", "demo/latest.modelshot"
        run("snapshot", "--model", "mock:perfect", "--seed", "42", "--out", first)
        run("recheck", first, "--model", "mock:regressed", "--fresh-seed", "43", "--out", again)
        run("export", "demo/latest.modelshot", "--out", "one.html")
        run("export", "demo/latest.modelshot", "--baseline", "demo/baseline.modelshot", "--out", "pair.html")
        run("export", "demo/latest.modelshot", "--redact", "--out", "aggregate.html")
        run("export", "demo/latest.modelshot", "--baseline", "demo/baseline.modelshot", "--redact", "--out", "aggregate-pair.html")
        run("snapshot", "--model", "mock:perfect", "--pack", public, "--out", "fixed.modelshot")
        run("export", "fixed.modelshot", "--out", "fixed.html")
        written(Path(work), run)
        attempts(run)
        wrong_format(Path(work), run)
        browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
        page = browser.new_page(offline=True)
        page.set_default_timeout(4000)
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("request", lambda r: None if r.url.startswith("file:") else errors.append(r.url))
        for width in (390, 1300):
            exercise(page, Path(work), width)
        assert not errors, errors
        browser.close()


if __name__ == "__main__":
    main()
