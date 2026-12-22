"""Package an already-built release offline. macOS bundles receive a local ad hoc signature.

Requires Python 3.11+ and a Rust toolchain. The explicit document list keeps
personal data, generated reports and local user packs out of the archive.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parents[1]
GUIDES = (
    "START_HERE.txt", "README.md", "SECURITY.md", "CONTRIBUTING.md", "ROADMAP.md",
    "docs/PRODUCT.md", "docs/ARCHITECTURE.md", "docs/METHODOLOGY.md",
    "docs/PROVIDERS.md", "docs/SNAPSHOT_FORMAT.md", "docs/THREAT_MODEL.md",
    "docs/DECISIONS.md", "docs/MANUAL.md", "docs/TRANSLATION.md", "docs/glossary/README.md",
    "docs/glossary/de.md", "docs/glossary/es.md", "docs/glossary/fr.md",
    "docs/glossary/it.md", "docs/glossary/pt.md",
    "docs/PROJECT_STATUS.md", "docs/BENCHMARK_PACKS.md", "docs/MARKETPLACE.md",
    "docs/INSTALL.md", "docs/USAGE.md", "docs/RELEASE.md", "docs/QA_REVIEW.md",
    "examples/bbeh-30.modelshot-pack", "examples/build_bbeh.py", "examples/BBEH.md",
    "examples/BBEH-APACHE-2.0.txt", "scripts/verify_download.py", "docs/PREVIEW_BACKLOG.md",
    "docs/WRITING.md",
    "examples/dispatch.json", "examples/human-review.json", "examples/check_pair.py",
    "crates/modelshot-bench/examples/dispatch.rs",
    "crates/modelshot-engine/examples/check_sandbox.rs",
    ".github/workflows/check.yml", ".github/workflows/package.yml", "scripts/package.py", "scripts/ci.py",
    "scripts/notices/README.md", "scripts/notices/sources.json",
    "docs/images/comparison.png", "docs/images/desktop.png", "docs/images/editor.png",
    "docs/images/manual.png", "docs/images/new-benchmark.png", "docs/images/settings.png",
    "docs/images/tour.png", "docs/images/share.png", "docs/images/languages.png",
)


def host_target():
    info = subprocess.check_output(["rustc", "-vV"], text=True)
    return next(s.removeprefix("host: ") for s in info.splitlines() if s.startswith("host: "))


def dependency_notices(target):
    """Inventory the locked target graph, including build tools and transitive crates."""
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--frozen", "--format-version", "1", "--filter-platform", target],
        cwd=ROOT, timeout=120
    ))
    lines = [
        f"Third-party dependency inventory for {target}",
        "License terms below apply to the listed dependencies only.",
        "The target graph can include optional crates and build tools.",
        "Review transitive notices and native components before distribution.", "",
    ]
    notices = {}
    saved = ROOT / "scripts/notices"
    catalog = json.loads((saved / "sources.json").read_bytes())
    upstream = {rev: group for group in catalog for rev in group["revisions"]}
    pattern = re.compile(r"^(copying|licen[cs]e|notice|copyright|unlicense|ofl|ufl)($|[.-])", re.I)
    for p in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if p["id"] in metadata["workspace_members"]:
            continue
        if not (p["source"] or "").startswith("registry+"):
            raise SystemExit(f"Review the source of dependency {p['name']} before packaging")
        name, version = p["name"], p["version"]
        lines.append(f"{name} {version}   {p['license'] or 'See accompanying terms'}")
        lines.append(f"  Unmodified crate source https://crates.io/api/v1/crates/{name}/{version}/download")
        root = Path(p["manifest_path"]).parent
        found = False
        for path in sorted(root.rglob("*")):
            font = name == "epaint_default_fonts" and path.suffix == ".txt"
            if not (font or pattern.match(path.name)) or not path.is_file():
                continue
            if (path.is_symlink() or not path.resolve().is_relative_to(root.resolve())
                    or path.stat().st_size > 1024 * 1024):
                raise SystemExit(f"Review unusual notice file for {name} {version}")
            text = path.read_text("utf-8").strip()
            if text:
                found = True
                label = f"{name} {version} / {path.relative_to(root).as_posix()}"
                notices.setdefault(text, []).append(label)
        # A workspace release may omit its root license from each individual crate.
        # Match the exact source revision recorded by Cargo, never the latest branch.
        info = root / ".cargo_vcs_info.json"
        if info.is_file():
            rev = json.loads(info.read_bytes()).get("git", {}).get("sha1")
            if group := upstream.get(rev):
                repo = group["repository"]
                for filename in group["files"]:
                    text = (saved / repo / filename).read_text("utf-8").strip()
                    source = f"https://github.com/{repo}/blob/{rev}/{filename}"
                    notices.setdefault(text, []).append(f"{name} {version} / {source}")
                    found = True
                if group.get("mit_grant"):
                    text = (saved / "MIT-grant.txt").read_text("utf-8").strip()
                    authors = ", ".join(p["authors"]) or "unlisted"
                    label = f"{name} {version} / MIT terms per manifest. Listed authors: {authors}"
                    notices.setdefault(text, []).append(label)
                    found = True
        if not found:
            lines.append("  No separate notice found in the crate. Review upstream terms.")
    for body, labels in notices.items():
        lines.extend(["", "=" * 72, *labels, "", body])
    return ("\n".join(lines) + "\n").encode("utf-8")


def add_mac_app(add, source, version):
    """Seal the final bundle locally. Ad hoc signatures carry no publisher identity."""
    with tempfile.TemporaryDirectory(prefix="modelshot-mac-") as tmp:
        root = Path(tmp)
        app = root / "Modelshot.app"
        contents = app / "Contents"
        resources = contents / "Resources"
        executable = contents / "MacOS" / "modelshot-desktop"
        resources.mkdir(parents=True)
        executable.parent.mkdir()
        shutil.copyfile(source, executable)
        executable.chmod(0o755)
        info = {
            "CFBundleIdentifier": "io.github.occarjlg6.Modelshot",
            "CFBundleName": "Modelshot",
            "CFBundleDisplayName": "Modelshot",
            "CFBundleInfoDictionaryVersion": "6.0",
            "CFBundleExecutable": executable.name,
            "CFBundleIconFile": "Modelshot.icns",
            "CFBundlePackageType": "APPL",
            "CFBundleVersion": version,
            "CFBundleShortVersionString": version,
            "NSHighResolutionCapable": True,
        }
        (contents / "Info.plist").write_bytes(plistlib.dumps(info))
        icon = ROOT / "crates/modelshot-desktop/assets/modelshot-1024.png"
        iconset = root / "Modelshot.iconset"
        iconset.mkdir()
        for size in (16, 32, 128, 256, 512):
            for scale, suffix in ((1, ""), (2, "@2x")):
                dest = iconset / f"icon_{size}x{size}{suffix}.png"
                subprocess.run(["/usr/bin/sips", "-Z", str(size * scale), icon, "--out", dest],
                               check=True, stdout=subprocess.DEVNULL, timeout=30)
        subprocess.run(["/usr/bin/iconutil", "-c", "icns", iconset,
                        "-o", resources / "Modelshot.icns"], check=True, timeout=30)
        subprocess.run(["/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none", app],
                       check=True, timeout=60)
        for path in sorted(contents.rglob("*")):
            if path.is_file() and not path.is_symlink():
                add(path.relative_to(root).as_posix(), path.read_bytes(), path == executable)


def smoke_test(bundle, stem, cli, desktop, check_window):
    """Run only artifacts just built locally, in fresh disposable storage."""
    with tempfile.TemporaryDirectory(prefix="modelshot-review-") as tmp:
        folder = Path(tmp)
        # Extract the packager's own archive of whitelisted repository paths.
        bundle.extractall(folder)
        app = folder / stem
        binary = app / cli
        binary.chmod(0o755)
        window = app / desktop
        window.chmod(0o755)
        if sys.platform == "darwin":
            subprocess.run(["/usr/bin/codesign", "--verify", "--strict", "--verbose=2",
                            app / "Modelshot.app"], check=True, timeout=30)
        if sys.platform == "win32" and stem.endswith("-windows-msvc"):
            # Check Explorer metadata on the actual extracted executable.
            env_path = {**os.environ, "MODELSHOT_TEST_BINARY": str(window)}
            version = subprocess.check_output(
                ["powershell.exe", "-NoProfile", "-NonInteractive", "-Command",
                 "(Get-Item -LiteralPath $env:MODELSHOT_TEST_BINARY).VersionInfo.ProductVersion"],
                env=env_path, timeout=30, text=True
            )
            if version.strip() != stem.split("-")[1]:
                raise SystemExit("Missing or incorrect Windows desktop version information")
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
        run("manual", "seed", expected="Seed")
        run("manual", "--out", "printed.pdf")
        if (folder / "printed.pdf").read_bytes() != (app / "MANUAL.pdf").read_bytes():
            raise SystemExit("The packaged manual is not the one in the program")
        for guide in app.rglob("*.md"):
            for picture in re.findall(r"!\[[^\]]*\]\(([^)]+)\)", guide.read_text("utf-8")):
                if not (guide.parent / picture).is_file():
                    raise SystemExit(f"{guide.name} shows {picture}, which is not in the package")
        run("init")
        run("demo", "--out", "demo", expected="2 regressed")
        run("verify", "demo/latest.modelshot")
        run("recheck", "demo/baseline.modelshot", "--model", "mock:flaky",
            "--fresh-seed", "43", "--out", "partial.modelshot", expected="PARTIAL")
        run("compare", "demo/baseline.modelshot", "partial.modelshot", "--failures",
            expected="Newly ungraded")
        run("demo", "--legacy", "--out", "legacy")
        run("verify", "legacy/latest.modelshot")
        if "epaint_default_fonts" not in (app / "THIRD_PARTY_NOTICES.txt").read_text("utf-8"):
            raise SystemExit("Missing desktop dependency notices")
        if "Rust Standard Library" not in (app / "RUST_STDLIB_NOTICES.html").read_text("utf-8"):
            raise SystemExit("Missing Rust standard library notices")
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
        run("export", latest, "--baseline", baseline, "--redact", "--format", "json",
            "--out", "summary.json")
        summary = json.loads((folder / "summary.json").read_bytes())
        if (not summary["redacted"] or not summary["comparison"]["groups"]
                or any(field in summary["latest"] for field in
                       ("provider", "name", "billing", "meta", "answers", "tasks"))):
            raise SystemExit("Redaction boundary failed")
        run("snapshot", "--model", "mock:perfect", "--seed", "42", "--pack",
            app / "examples/dispatch.json", "--out", "routes.modelshot")
        run("verify", "routes.modelshot")
        run("snapshot", "--model", "mock:perfect", "--pack",
            app / "examples/bbeh-30.modelshot-pack", "--out", "fixed.modelshot", expected="30/30 graded")
        run("recheck", "fixed.modelshot", "--model", "mock:regressed", "--out", "repeat.modelshot")
        run("compare", "fixed.modelshot", "repeat.modelshot", "--failures", expected="Regressed")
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
        if check_window:
            result = subprocess.run([window, "--check-window"], cwd=folder, env=env,
                                    stdout=subprocess.PIPE, text=True, check=True, timeout=60)
            if result.stdout:
                print(result.stdout.strip())
            print("Extracted desktop opened, rendered both panels and closed")


def printed_manual(cli):
    """The packaged CLI prints its own manual, so the PDF fits the binaries beside it."""
    with tempfile.TemporaryDirectory() as folder:
        file = Path(folder) / "manual.pdf"
        subprocess.run([cli, "manual", "--out", file], check=True, timeout=60,
                       stdout=subprocess.DEVNULL)
        return file.read_bytes()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", help="Target used with cargo build --target")
    parser.add_argument("--dest", type=Path, default=ROOT / "dist")
    parser.add_argument("--smoke-test", action="store_true", help="Exercise the extracted native CLI offline")
    parser.add_argument("--check-window", action="store_true",
                        help="Also open and verify the extracted desktop window on a graphical host")
    args = parser.parse_args()
    if args.check_window and not args.smoke_test:
        parser.error("--check-window requires --smoke-test")
    target = args.target or host_target()
    if args.smoke_test and target != host_target():
        parser.error("--smoke-test requires binaries built for this host")
    if not re.fullmatch(r"[a-z0-9_]+(-[a-z0-9_]+)+", target):
        parser.error("invalid Rust target triple")
    if target.endswith("-apple-darwin") and sys.platform != "darwin":
        parser.error("build the Mac app bundle on macOS with iconutil and codesign")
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
    toolchain = Path(subprocess.check_output(["rustc", "--print", "sysroot"], text=True).strip())
    entries["RUST_STDLIB_NOTICES.html"] = toolchain / "share/doc/rust/COPYRIGHT-library.html", False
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
    notices = dependency_notices(target)
    manual = printed_manual(folder / cli) if target == host_target() else None
    with zipfile.ZipFile(path, "x", compression=zipfile.ZIP_DEFLATED) as bundle:
        def add(name, data, executable=False):
            entry = zipfile.ZipInfo(f"{stem}/{name}", date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100755 if executable else 0o100644) << 16
            bundle.writestr(entry, data, compress_type=zipfile.ZIP_DEFLATED)

        for name, (source, executable) in sorted(entries.items()):
            if name == desktop and target.endswith("-apple-darwin"):
                add_mac_app(add, source, version)
            else:
                add(name, source.read_bytes(), executable)
        add("THIRD_PARTY_NOTICES.txt", notices)
        if manual:
            add("MANUAL.pdf", manual)
        else:
            print("MANUAL.pdf is left out, because this host cannot run the packaged CLI")
        revision = os.environ.get("GITHUB_SHA", "") if os.environ.get("GITHUB_ACTIONS") == "true" else ""
        metadata = {
            "version": version,
            "target": target,
            "workflow_commit": revision if re.fullmatch(r"[a-f0-9]{40}", revision) else None,
            "rustc": subprocess.check_output(["rustc", "--version"], text=True).strip(),
            "cargo_lock_sha256": hashlib.sha256((ROOT / "Cargo.lock").read_bytes()).hexdigest(),
        }
        add("BUILD_INFO.json", (json.dumps(metadata, indent=2) + "\n").encode("utf-8"))
    with zipfile.ZipFile(path) as check:
        if bad := check.testzip():
            raise SystemExit(f"Archive verification failed at {bad}")
        if args.smoke_test:
            smoke_test(check, stem, cli, desktop, args.check_window)
    with path.open("rb") as file:
        sha = hashlib.file_digest(file, "sha256").hexdigest()
    with checksum.open("x", encoding="ascii", newline="\n") as file:
        file.write(f"{sha}  {path.name}\n")
    subprocess.run([sys.executable, "-I", ROOT / "scripts/verify_download.py", path], check=True)
    print(f"Verified {path}  {sha}")


if __name__ == "__main__":
    main()
