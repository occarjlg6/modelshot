"""Optional end-to-end report test with Playwright, Chromium and offline mock captures."""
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
    open_report("aggregate.html")
    assert not page.locator("#evidence").is_visible()
    print(f"Passed report controls and evidence at {width}px")


def main():
    cli = Path(sys.argv[1]).resolve()
    public = Path(__file__).resolve().parents[1] / "examples/bbeh-30.modelshot-pack"
    with tempfile.TemporaryDirectory() as work, sync_playwright() as pw:
        env = dict(os.environ, MODELSHOT_HOME=work)
        for key in ("OPENAI_API_KEY", "GEMINI_API_KEY", "OPENROUTER_API_KEY", "ANTHROPIC_API_KEY"):
            env.pop(key, None)

        def run(*args):
            subprocess.run([cli, *args], cwd=work, env=env, stdout=subprocess.DEVNULL, check=True)

        run("demo", "--out", "demo")
        run("export", "demo/latest.modelshot", "--out", "one.html")
        run("export", "demo/latest.modelshot", "--baseline", "demo/baseline.modelshot", "--out", "pair.html")
        run("export", "demo/latest.modelshot", "--redact", "--out", "aggregate.html")
        run("snapshot", "--model", "mock:perfect", "--pack", public, "--out", "fixed.modelshot")
        run("export", "fixed.modelshot", "--out", "fixed.html")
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
