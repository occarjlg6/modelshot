"""Package an already-built release. No network, signing or publication.

Requires Python 3.11+ and a Rust toolchain. The explicit document list keeps
personal data, generated reports and local user packs out of the archive.
"""
import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parents[1]
GUIDES = (
    "README.md", "SECURITY.md", "CONTRIBUTING.md", "ROADMAP.md",
    "docs/PRODUCT.md", "docs/ARCHITECTURE.md", "docs/METHODOLOGY.md",
    "docs/PROVIDERS.md", "docs/SNAPSHOT_FORMAT.md", "docs/THREAT_MODEL.md",
    "docs/DECISIONS.md", "docs/PROJECT_STATUS.md", "docs/BENCHMARK_PACKS.md",
    "docs/INSTALL.md", "docs/USAGE.md", "docs/RELEASE.md",
    "examples/dispatch.json", "examples/human-review.json", "examples/check_pair.py",
    "crates/modelshot-bench/examples/dispatch.rs",
    "crates/modelshot-engine/examples/check_sandbox.rs",
    ".github/workflows/check.yml", ".github/workflows/package.yml", "scripts/package.py",
    "docs/images/comparison.png", "docs/images/desktop.png",
)


def host_target():
    info = subprocess.check_output(["rustc", "-vV"], text=True)
    return next(s.removeprefix("host: ") for s in info.splitlines() if s.startswith("host: "))


def smoke_test(bundle, stem, cli):
    """Run only artifacts just built locally, in fresh disposable storage."""
    with tempfile.TemporaryDirectory(prefix="modelshot-review-") as tmp:
        folder = Path(tmp)
        # Extract the packager's own archive of whitelisted repository paths.
        bundle.extractall(folder)
        app = folder / stem
        binary = app / cli
        binary.chmod(0o700)
        home = folder / "test data"
        env = os.environ.copy()
        for key in ("OPENAI_API_KEY", "ANTHROPIC_API_KEY", "GEMINI_API_KEY", "OPENROUTER_API_KEY"):
            env.pop(key, None)
        env["MODELSHOT_HOME"] = str(home)

        def run(*args, expected=None):
            result = subprocess.run(
                [binary, *args], cwd=folder, env=env, check=True, timeout=60,
                stdout=subprocess.PIPE, text=True, encoding="utf-8"
            )
            if expected and expected not in result.stdout:
                raise SystemExit(f"Unexpected result from {args[0]}")

        run("--version", expected="modelshot " + stem.split("-")[1])
        run("init")
        run("demo", "--out", "demo", expected="2 regressed")
        run("verify", "demo/latest.modelshot")
        run("snapshot", "--model", "mock:perfect", "--seed", "42", "--preset", "standard")
        snapshots = home / "snapshots"
        baseline, = snapshots.glob("*.modelshot")
        original = baseline.read_bytes()
        latest = folder / "second run.modelshot"
        run("recheck", baseline, "--model", "mock:regressed", "--fresh-seed", "43", "--out", latest)
        run("compare", baseline, latest, "--failures", expected="Regressed")
        # Recompute the seeded results without calling the Rust grader.
        independent = subprocess.check_output(
            [sys.executable, "-I", app / "examples/check_pair.py", baseline, latest],
            cwd=folder, env=env, timeout=30, text=True, encoding="utf-8"
        )
        if "9 losses, 0 gains. Exact p = 0.00390625" not in independent:
            raise SystemExit("Independent mock score check failed")
        print(independent.strip())
        run("export", latest, "--baseline", baseline, "--out", "comparison.html")
        if "replay-001" not in (folder / "comparison.html").read_text("utf-8"):
            raise SystemExit("Full comparison is missing evidence")
        run("snapshot", "--model", "mock:perfect", "--seed", "42", "--pack",
            app / "examples/dispatch.json", "--out", "routes.modelshot")
        run("verify", "routes.modelshot")
        (home / "history.sqlite3").unlink()
        run("history", "--rebuild", expected="SIMULATED")
        if not (home / "history.sqlite3").is_file():
            raise SystemExit("History did not rebuild")
        prefs = home / "preferences.json"
        prefs.write_bytes(b"{broken")
        run("verify", baseline)
        run("config", "--reset", expected="Kept previous preferences")
        backup, = home.glob("preferences-before-reset-*/preferences.json")
        if backup.read_bytes() != b"{broken" or baseline.read_bytes() != original:
            raise SystemExit("Recovery did not preserve the original files")
        print("Extracted CLI, offline comparison, bundled pack, history and preferences passed")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Target used with cargo build --target")
    parser.add_argument("--dest", type=Path, default=ROOT / "dist")
    parser.add_argument("--smoke-test", action="store_true", help="Exercise the extracted native CLI offline")
    args = parser.parse_args()
    target = args.target or host_target()
    if args.smoke_test and target != host_target():
        parser.error("--smoke-test requires binaries built for this host")
    if not re.fullmatch(r"[a-z0-9_]+(-[a-z0-9_]+)+", target):
        parser.error("invalid Rust target triple")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        parser.error("expected a numeric release version")
    root = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    folder = (root / target if args.target else root) / "release"
    suffix = ".exe" if "-windows-" in target else ""
    cli = "modelshot" + suffix
    gui = "modelshot-desktop" + suffix
    desktop = "Modelshot.app/Contents/MacOS/modelshot-desktop" if target.endswith("-apple-darwin") else gui
    entries = {name: (ROOT / name, False) for name in GUIDES}
    for license_name in ("LICENSE", "LICENSE-APACHE", "LICENSE-MIT", "NOTICE"):
        if (ROOT / license_name).is_file():
            entries[license_name] = (ROOT / license_name, False)
    entries[cli] = folder / cli, True
    entries[desktop] = folder / gui, True
    for path, _ in entries.values():
        if not path.is_file() or path.is_symlink() or path.stat().st_size == 0:
            parser.error(f"missing, empty or linked input {path}")

    stem = f"modelshot-{version}-{target}"
    args.dest.mkdir(exist_ok=True, parents=True)
    path = args.dest / (stem + ".zip")
    checksum = args.dest / (stem + ".zip.sha256")
    if checksum.exists():
        parser.error(f"refusing to overwrite {checksum}")
    with zipfile.ZipFile(path, "x", compression=zipfile.ZIP_DEFLATED) as bundle:
        def add(name, data, executable=False):
            entry = zipfile.ZipInfo(f"{stem}/{name}", date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100755 if executable else 0o100644) << 16
            bundle.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)

        for name, (source, executable) in sorted(entries.items()):
            add(name, source.read_bytes(), executable)
        if target.endswith("-apple-darwin"):
            add("Modelshot.app/Contents/Info.plist", plistlib.dumps({
                "CFBundleIdentifier": "io.github.occarjlg6.Modelshot",
                "CFBundleName": "Modelshot",
                "CFBundleExecutable": "modelshot-desktop",
                "CFBundlePackageType": "APPL",
                "CFBundleVersion": version,
                "CFBundleShortVersionString": version,
                "NSHighResolutionCapable": True,
            }))
    with zipfile.ZipFile(path) as check:
        if bad := check.testzip():
            raise SystemExit(f"Archive verification failed at {bad}")
        if args.smoke_test:
            smoke_test(check, stem, cli)
    with path.open("rb") as file:
        sha = hashlib.file_digest(file, "sha256").hexdigest()
    with checksum.open("x", encoding="ascii", newline="\n") as file:
        file.write(f"{sha}  {path.name}\n")
    print(f"Verified {path}  {sha}")


if __name__ == "__main__":
    main()
