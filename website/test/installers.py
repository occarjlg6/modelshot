"""Runs the installers against a stand-in for GitHub on this computer.

    python3 test/installers.py            a stand-in program, without network
    python3 test/installers.py FOLDER     packages made by scripts/package.py

On Linux it uses a home folder of its own. On macOS and Windows it changes the
applications and settings of the user, so there it runs only on GitHub.
"""
import hashlib
import http.server
import io
import os
from pathlib import Path
import platform
import plistlib
import shutil
import subprocess
import sys
import tempfile
import threading
import zipfile

ROOT = Path(__file__).resolve().parents[1]
WINDOWS, MAC = os.name == "nt", sys.platform == "darwin"
TARGET = ("x86_64-pc-windows-msvc" if WINDOWS else
          f"{'aarch64' if platform.machine() == 'arm64' else 'x86_64'}-apple-darwin" if MAC else
          "x86_64-unknown-linux-gnu")
APP_ID = "io.github.occarjlg6.Modelshot"
files = {}          # path on the stand-in server -> bytes
newest = [None]     # tag of its latest release
preview = [None]    # tag of a preview, which only its feed names


class Releases(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path, status, body, place = self.path, 200, b"", None
        if path == "/releases/latest":
            status, place = 302, f"/releases/tag/{newest[0]}" if newest[0] else "/releases"
        elif path == "/releases.atom":
            entry = f'<entry><link rel="alternate" href="http://127.0.0.1/releases/tag/{preview[0]}"/></entry>'
            body = f"<feed>\n{entry if preview[0] else ''}\n</feed>".encode()
        elif path in files:
            body = files[path]
        elif not path.startswith("/releases/tag/") and path != "/releases":
            status = 404
        self.send_response(status)
        if place:
            self.send_header("Location", place)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        if self.command == "GET":
            self.wfile.write(body)

    do_HEAD = do_GET

    def log_message(self, *_):
        pass


def program(folder, version):
    """A program that answers --version, because Windows needs a real one."""
    source = folder / "stand_in.rs"
    source.write_text(f'fn main() {{ println!("modelshot {version}") }}\n')
    out = folder / ("stand_in.exe" if WINDOWS else "stand_in")
    subprocess.run(["rustc", "-o", out, source], check=True)
    return out.read_bytes()


def publish(folder, version, data=None, suffix=""):
    stem = f"modelshot-{version}-{TARGET}"
    if data is None:
        binary, buffer = program(folder, version), io.BytesIO()
        names = ["modelshot.exe", "modelshot-desktop.exe"] if WINDOWS else ["modelshot"]
        if MAC:
            names.append("Modelshot.app/Contents/MacOS/modelshot-desktop")
        elif not WINDOWS:
            names.append("modelshot-desktop")
        with zipfile.ZipFile(buffer, "w") as bundle:
            for name in names:
                entry = zipfile.ZipInfo(f"{stem}/{name}")
                entry.create_system, entry.external_attr = 3, 0o100755 << 16
                bundle.writestr(entry, binary)
            bundle.writestr(f"{stem}/README.md", "A stand-in\n")
            if MAC:
                bundle.writestr(f"{stem}/Modelshot.app/Contents/Info.plist",
                                plistlib.dumps({"CFBundleIdentifier": APP_ID, "CFBundleExecutable": "modelshot-desktop"}))
        data = buffer.getvalue()
    tag = f"v{version}{suffix}"
    base = f"/releases/download/{tag}/{stem}.zip"
    files[base] = data
    files[base + ".sha256"] = f"{hashlib.sha256(data).hexdigest()}  {stem}.zip\n".encode()
    newest[0], preview[0] = (None, tag) if suffix else (tag, None)
    return base


def main():
    if (WINDOWS or MAC) and not os.environ.get("GITHUB_ACTIONS"):
        raise SystemExit("This changes the applications of the user. It runs on GitHub only.")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Releases)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(prefix="modelshot installer ") as tmp:
        tmp = Path(tmp)
        env = {**os.environ, "MODELSHOT_REPO": f"http://127.0.0.1:{server.server_port}"}
        for name in ("MODELSHOT_VERSION", "XDG_DATA_HOME", "XDG_CONFIG_HOME", "ZDOTDIR"):
            env.pop(name, None)
        script = "install.ps1" if WINDOWS else "install.sh"
        text = subprocess.check_output(["node", ROOT / "installers/render.mjs", script])
        if WINDOWS:
            for shell in ("powershell", "pwsh"):
                print(f"== {shell}")
                check_windows(tmp, env, text.decode("utf-8"), shell)
        else:
            for shell in ("/bin/zsh", "/bin/bash") if MAC else ("/bin/bash", "/usr/bin/fish", "/bin/sh"):
                print(f"== {shell}")
                home = tmp / f"home of {Path(shell).name}"
                home.mkdir()
                check_unix(tmp, {**env, "HOME": str(home), "SHELL": shell}, text, home)
    print("The installer passed.")


def expect(condition, message, output=""):
    if not condition:
        raise SystemExit(f"FAILED: {message}\n{output}")
    print("ok ", message)


def refuses(run, publish_again, base):
    newest[0] = preview[0] = None
    code, out = run()
    expect(code != 0 and "no public release" in out, "says that there is no release yet", out)
    good = files[base + ".sha256"]
    newest[0] = base.split("/")[3]
    files[base + ".sha256"] = b"0" * 64 + b"  x.zip\n"
    code, out = run()
    expect(code != 0 and "differs from its SHA-256" in out, "refuses a package with another SHA-256", out)
    files[base + ".sha256"] = good


def check_unix(tmp, env, text, home):
    def run(*args):
        done = subprocess.run(["sh", "-s", "--", *args], input=text, env=env, cwd=tmp,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout.decode()

    real = Path(sys.argv[1]) if len(sys.argv) > 1 else None
    command = home / ".local/bin/modelshot"
    folder = home / ".local/lib/modelshot"
    version = lambda: subprocess.check_output([command, "--version"], text=True).split()[-1]  # noqa: E731
    base = publish(tmp, "1.2.3")
    refuses(run, publish, base)
    expect(not command.exists() and not folder.exists(), "leaves nothing behind after a refusal")

    code, out = run()
    expect(code == 0 and version() == "1.2.3", "installs the latest release", out)
    expect("Open a new terminal" in out, "says when the PATH takes effect", out)
    profiles = [p for p in home.rglob("*") if p.is_file() and not p.is_symlink()
                and folder not in p.parents and b"Added by the Modelshot installer" in p.read_bytes()]
    expect(len(profiles) == 1, f"adds one line to one profile ({profiles[0].relative_to(home)})")
    if MAC:
        app = next(p for p in (Path("/Applications/Modelshot.app"), home / "Applications/Modelshot.app") if p.exists())
        expect((app / "Contents/Info.plist").is_file(), f"puts the application in {app.parent}")
    else:
        entry = home / f".local/share/applications/{APP_ID}.desktop"
        expect(f'Exec="{folder}/modelshot-desktop" %f' in entry.read_text(), "adds the menu entry")
        if shutil.which("desktop-file-validate"):
            subprocess.run(["desktop-file-validate", entry], check=True)
            print("ok  the menu entry follows the specification")

    data = home / ("Library/Application Support/" + APP_ID if MAC else ".local/share/modelshot")
    data.mkdir(parents=True)
    (data / "mine.modelshot").write_text("keep")
    publish(tmp, "1.10.0")
    code, out = run()
    expect(code == 0 and version() == "1.10.0", "updates in place", out)
    expect(profiles[0].read_bytes().count(b"Added by the Modelshot installer") == 1, "keeps the profile as it is")
    publish(tmp, "1.11.0", suffix="-preview.2")
    code, out = run()
    expect(code == 0 and version() == "1.11.0", "installs a preview when there is no final release", out)
    code, out = run("--version", "1.2.3")
    expect(code == 0 and version() == "1.2.3", "installs the version that was asked for", out)
    code, out = run("--version", "9.9.9")
    expect(code != 0 and version() == "1.2.3", "keeps the installed copy when a download fails", out)
    if real:
        package = next(real.glob(f"modelshot-*-{TARGET}.zip"))
        publish(tmp, package.name.split("-")[1], package.read_bytes())
        code, out = run()
        expect(code == 0, "installs the real package", out)
        print(out)
        demo = subprocess.run([command, "demo"], env={**env, "MODELSHOT_HOME": str(home / "demo data")}, cwd=home,
                              capture_output=True, text=True)
        expect(demo.returncode == 0, "runs the example of the real program", demo.stdout + demo.stderr)
    code, out = run("--uninstall")
    expect(code == 0 and not command.is_symlink() and not folder.exists(), "removes the program", out)
    expect((data / "mine.modelshot").read_text() == "keep" and str(data) in out, "keeps the data and says where it is", out)
    expect(not profiles[0].exists(), "takes its line out, and the profile that it had made")
    if MAC:
        expect(not app.exists(), "removes the application")
    command.write_text("someone else's")
    code, out = run()
    expect(code != 0 and command.read_text() == "someone else's", "does not replace a command it does not own", out)
    command.unlink()
    if MAC and env["SHELL"].endswith("bash"):
        # A new .bash_profile would hide this one from every terminal.
        own = home / ".profile"
        own.write_text("export MINE=kept\n")
        code, out = run()
        done = subprocess.run(["/bin/bash", "-lc", "modelshot --version && echo $MINE"], env={**env, "PATH": "/usr/bin:/bin"},
                              cwd=tmp, capture_output=True, text=True)
        expect(code == 0 and done.stdout.endswith("kept\n") and not (home / ".bash_profile").exists(),
               "uses the login profile that is there", out + done.stdout + done.stderr)
        run("--uninstall")
        expect(own.read_text().strip() == "export MINE=kept", "leaves that profile as it was")
    if env["SHELL"].endswith("fish"):
        run()
        env["SHELL"] = "/bin/sh"
        run("--uninstall")
        expect(not profiles[0].exists(), "takes the line of fish out from another shell too")
    if not MAC and env["SHELL"].endswith("bash"):
        # Read by a login shell instead of .bashrc. One name is not in UTF-8.
        own = b"export NAME='A\xf1o'\nalias ll='ls -l'\n"
        both = [home / ".bashrc", home / ".bash_profile"]
        for file in both:
            file.write_bytes(own)
        run()
        login = {**env, "PATH": "/usr/bin:/bin"}
        done = subprocess.run(["bash", "-lc", "modelshot --version"], env=login, cwd=tmp, capture_output=True, text=True)
        expect(done.returncode == 0, "is found in a login shell with a profile of its own", done.stdout + done.stderr)
        run("--uninstall")
        kept = [file.read_bytes().strip() for file in both]
        expect(kept == [own.strip()] * 2, "leaves the other lines of the profiles as they were", str(kept))

        found = lambda: subprocess.run(["bash", "-lc", "modelshot --version"], env=login, cwd=tmp,  # noqa: E731
                                       capture_output=True).returncode == 0
        both[1].unlink()
        run()
        both[1].write_bytes(own)
        code, out = run()
        expect(code == 0 and found() and str(both[1]) in out, "adds its line to a login profile that came later", out)
        run("--uninstall")
        both[1].rename(home / ".profile")
        code, out = run()
        expect(code == 0 and found(), "knows the third file of a login shell", out)
        run("--uninstall")
        expect((home / ".profile").read_bytes().strip() == own.strip(), "leaves that file as it was too")
        (home / ".profile").chmod(0o444)
        # The administrator can write it all the same.
        if not os.access(home / ".profile", os.W_OK):
            code, out = run()
            expect(code == 0 and ".profile could not be changed" in out and "Open a new terminal" in out,
                   "goes on when a profile cannot be written", out)
            run("--uninstall")
            (home / ".profile").chmod(0o644)
            run()
            (home / ".profile").chmod(0o444)
            code, out = run("--uninstall")
            # Its folder can be written, but a profile with other lines stays.
            expect(code == 0 and ".profile could not be changed" in out and "Modelshot was removed" in out
                   and b"Modelshot" not in both[0].read_bytes(), "removes the program when a profile cannot be written", out)


def check_windows(tmp, env, text, shell):
    import winreg
    local = Path(os.environ["LOCALAPPDATA"])
    folder = local / "Programs/Modelshot"
    file = tmp / "install.ps1"
    file.write_text(text, "utf-8")

    def run(version=None):
        # As `irm … | iex` does it: the text is evaluated, not started as a file.
        extra = {**env, **({"MODELSHOT_VERSION": version} if version else {})}
        done = subprocess.run([shell, "-NoProfile", "-NonInteractive", "-Command",
                               f"$ErrorActionPreference='Stop'; Get-Content -Raw -Encoding UTF8 '{file}' | Invoke-Expression; modelshot --version"],
                              env=extra, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout.decode("utf-8", "replace")

    def user(key, name):
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, key) as opened:
                return winreg.QueryValueEx(opened, name)
        except FileNotFoundError:
            return None, None

    uninstall = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Modelshot"
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER, "Environment", 0, winreg.KEY_SET_VALUE) as opened:
        winreg.SetValueEx(opened, "Path", 0, winreg.REG_EXPAND_SZ, r"%USERPROFILE%\my tools")
    version = lambda: subprocess.check_output([folder / "modelshot.exe"], text=True).split()[-1]  # noqa: E731
    base = publish(tmp, "1.2.3")
    refuses(run, publish, base)
    expect(not folder.exists(), "leaves nothing behind after a refusal")
    code, out = run()
    expect(code == 0 and version() == "1.2.3" and "modelshot 1.2.3" in out, "installs, and the command works at once", out)
    expect(user("Environment", "Path") == (rf"%USERPROFILE%\my tools;{folder}", winreg.REG_EXPAND_SZ),
           "adds its folder to the PATH and keeps the rest", str(user("Environment", "Path")))
    menu = Path(os.environ["APPDATA"]) / "Microsoft/Windows/Start Menu/Programs/Modelshot.lnk"
    expect(menu.is_file(), "adds the entry in the Start menu")
    data = local / "Modelshot/data"
    data.mkdir(parents=True, exist_ok=True)
    (data / "mine.modelshot").write_text("keep")
    publish(tmp, "1.10.0")
    code, out = run()
    expect(code == 0 and version() == "1.10.0", "updates in place", out)
    expect(user("Environment", "Path")[0].count("Modelshot") == 1, "keeps the PATH as it is")
    expect(user(uninstall, "DisplayVersion")[0] == "1.10.0", "shows the version under Settings > Apps")
    publish(tmp, "1.11.0", suffix="-preview.2")
    code, out = run()
    expect(code == 0 and version() == "1.11.0", "installs a preview when there is no final release", out)
    code, out = run("9.9.9")
    expect(code != 0 and version() == "1.11.0", "keeps the installed copy when a download fails", out)
    command = os.path.expandvars(user(uninstall, "UninstallString")[0])
    # The window that Settings opens waits for Enter, so that it can be read.
    done = subprocess.run(command, env=env, input=b"\r\n", stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    out = done.stdout.decode("utf-8", "replace")
    expect(done.returncode == 0 and not folder.exists() and not menu.exists(), "removes itself as Settings does it", out)
    expect("Press Enter" in out and str(data) in out, "says where the data is before its window closes", out)
    expect(user("Environment", "Path")[0] == r"%USERPROFILE%\my tools", "takes its folder out of the PATH")
    expect(user(uninstall, "DisplayName")[0] is None, "disappears from Settings > Apps")
    expect((data / "mine.modelshot").read_text() == "keep", "keeps the data")
    run()
    done = subprocess.run(os.path.expandvars(user(uninstall, "QuietUninstallString")[0]), env=env, stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    expect(done.returncode == 0 and not folder.exists(), "removes itself without a question for other programs",
           done.stdout.decode("utf-8", "replace"))


if __name__ == "__main__":
    main()
