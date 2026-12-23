"""Tests of ci_plan.py. Run them with `python3 scripts/test_ci_plan.py`."""
from pathlib import Path
import re
import unittest

from ci_plan import READ_BY_TESTS, SYSTEMS, matches, plan

ROOT = Path(__file__).resolve().parents[1]
LINUX = SYSTEMS[:1]


class Plan(unittest.TestCase):
    def check(self, paths, systems, complete, website, draft=False):
        self.assertEqual(plan(paths, draft), {"systems": systems, "complete": complete, "website": website})

    def test_code_runs_on_every_system_once_it_is_ready(self):
        for path in ("crates/modelshot-core/src/lib.rs", "Cargo.lock", "scripts/package.py", "NOTICE",
                     "crates/modelshot-bench/README.md", "examples/BBEH.md", "a new file"):
            with self.subTest(path):
                self.check([path], SYSTEMS, True, False)
                self.check([path], LINUX, False, False, draft=True)

    def test_the_manual_runs_on_linux_and_on_the_website(self):
        for path in ("docs/MANUAL.md", "docs/manual/es.md", "docs/PARITY.md", "docs/COMMANDS.md"):
            with self.subTest(path):
                self.check([path], LINUX, False, True)
                self.check([path], LINUX, False, True, draft=True)

    def test_the_website_needs_no_rust(self):
        self.check(["website/src/pages/index.astro", "website/README.md"], [], False, True)

    def test_other_texts_need_neither(self):
        self.check(["README.md", "docs/DECISIONS.md", "docs/images/desktop.png",
                    ".github/pull_request_template.md"], [], False, False)

    def test_code_among_texts_is_still_code(self):
        self.check(["README.md", "docs/MANUAL.md", "Cargo.toml"], SYSTEMS, True, True)

    def test_a_change_of_the_checks_runs_all_of_them(self):
        self.check([".github/workflows/check.yml"], SYSTEMS, True, True)

    def test_every_document_that_the_code_reads_is_named(self):
        for file in (ROOT / "crates").rglob("*.rs"):
            code = "\n".join(line for line in file.read_text(encoding="utf-8").splitlines()
                             if not line.lstrip().startswith("//"))
            for path in re.findall(r'"/?(?:\.\./)+(docs/[^"]+|website/[^"]+|[^"/]+\.md)"', code):
                with self.subTest(file=file.name, path=path):
                    self.assertTrue(matches(path, READ_BY_TESTS), "add it to READ_BY_TESTS in ci_plan.py")


if __name__ == "__main__":
    unittest.main()
