"""Decide which checks a change needs. .github/workflows/check.yml runs this.

    python3 scripts/ci_plan.py --all             every check
    python3 scripts/ci_plan.py [--draft] BASE    what changed since the commit BASE

A draft pull request gets the quick checks on Linux. A ready one gets every
system. A path that no rule names counts as code.
"""
import argparse
from fnmatch import fnmatchcase
import json
import os
import subprocess

SYSTEMS = ["ubuntu-latest", "macos-latest", "windows-latest"]

# Texts that the Rust tests read. They are the same on every system.
READ_BY_TESTS = ("docs/MANUAL.md", "docs/manual/*", "docs/COMMANDS.md", "docs/PARITY.md")
# Files that no Rust test reads.
APART = ("*.md", "docs/*", "website/*", ".github/ISSUE_TEMPLATE/*", ".github/*.md",
         ".github/VULNERABILITY_REPORT.yml", ".github/workflows/website*.yml")
# Folders whose Markdown is data of the program or of its tests.
CODE = ("crates/*", "catalog/*", "examples/*", "scripts/*")
# What the website is built from, besides its own folder.
WEBSITE = ("website/*", "catalog/*", "docs/MANUAL.md", "docs/manual/*", "docs/COMMANDS.md", "docs/PARITY.md",
           "examples/BBEH-APACHE-2.0.txt", "crates/modelshot-desktop/assets/modelshot.svg",
           ".github/workflows/website*.yml", ".github/workflows/check.yml")


def matches(path, patterns):
    return any(fnmatchcase(path, pattern) for pattern in patterns)


def plan(paths, draft):
    """The systems for the Rust checks, whether they are complete, and the website."""
    text = [p for p in paths if matches(p, READ_BY_TESTS)]
    code = [p for p in paths if p not in text and (matches(p, CODE) or not matches(p, APART))]
    complete = bool(code) and not draft
    return {
        "systems": SYSTEMS if complete else SYSTEMS[:1] if code or text else [],
        "complete": complete,
        "website": any(matches(p, WEBSITE) for p in paths),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--all", action="store_true")
    parser.add_argument("--draft", action="store_true")
    parser.add_argument("base", nargs="?")
    args = parser.parse_args()
    if args.all:
        chosen = {"systems": SYSTEMS, "complete": True, "website": True}
    elif args.base:
        # A renamed file counts under both names.
        out = subprocess.check_output(["git", "diff", "--name-only", "--no-renames", "-z", args.base, "HEAD"])
        paths = [p for p in out.decode("utf-8", "surrogateescape").split("\0") if p]
        chosen = plan(paths, args.draft)
    else:
        parser.error("name a commit or --all")
    lines = "".join(f"{name}={json.dumps(value)}\n" for name, value in chosen.items())
    print(lines, end="")
    if output := os.environ.get("GITHUB_OUTPUT"):
        with open(output, "a", encoding="utf-8") as file:
            file.write(lines)


if __name__ == "__main__":
    main()
