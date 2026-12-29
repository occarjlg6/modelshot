# Installation

The [download page](https://modelshot.dev/download/) offers the current version and an install script for Linux, macOS and Windows. This guide covers the source code and the packages in detail.

Modelshot runs locally. No account, telemetry service, cloud database or API subscription is needed for the offline examples. Docker is optional and used only for submitted Rust programs.

## From the repository

Install current stable Rust with [rustup](https://rustup.rs/). Use a native C compiler and linker. The bundled SQLite build compiles a C library. On Windows use the MSVC toolchain, the default of rustup. It needs Visual Studio Build Tools with the **Desktop development with C++** workload. If `rustc -vV` shows a `host` that ends in `windows-gnu`, run `rustup default stable-msvc`. On macOS use the Xcode command line tools. On Debian or Ubuntu use `build-essential` and `pkg-config`. The desktop requires a graphical session. Windows uses Direct3D 12, including the Microsoft software adapter where available. Linux and macOS use OpenGL. Linux supports X11 and Wayland.

```sh
git clone https://github.com/occarjlg6/modelshot.git
cd modelshot
cargo fetch --locked
cargo install --path crates/modelshot-cli --frozen
modelshot --version
modelshot demo
```

Cargo installs the command in `$HOME/.cargo/bin` or `%USERPROFILE%\.cargo\bin` unless configured otherwise. Ensure that folder is on PATH. An existing checkout can be used directly. `cargo run --frozen -- demo` skips installation. Pre-fetching the lockfile is the only dependency download needed for subsequent frozen builds.

For a Linux desktop, install the runtime libraries for your session and a working graphics driver. On Debian or Ubuntu a typical X11 or Wayland installation needs the following packages.

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 libegl1 libgl1 libgl1-mesa-dri
```

Run the desktop from a graphical session. A missing `libxkbcommon-x11.so.0` on X11 usually means `libxkbcommon-x11-0` is missing. For an OpenGL startup error check the EGL libraries and your display driver. On a headless server use the CLI.

The optional desktop application can be installed from the same directory.

```sh
cargo install --path crates/modelshot-desktop --frozen
modelshot-desktop
```

To use a hosted provider on desktop, choose it in the first step of a new check and paste your key into **API key**. It is forgotten when you close the application, unless you [ask to keep it](PROVIDERS.md#remember-a-key-on-this-computer). On Linux that needs GNOME Keyring in your desktop session. For the GUI to see provider environment variables, launch it from a process that already has those variables. Keys never go in the model ID field. To avoid a paid call, choose the mock provider or use the CLI's `--dry-run`.

## From a package

Use the repository's [Releases page](https://github.com/occarjlg6/modelshot/releases). Choose the version, expand **Assets** and download the ZIP and its matching checksum to a new folder. Drafts are visible only to the owner. A source archive does not contain ready-to-run binaries.

| Computer | Filename ending |
| --- | --- |
| Linux or WSL x64 | `x86_64-unknown-linux-gnu.zip` |
| Windows x64 | `x86_64-pc-windows-msvc.zip` |
| Mac with Apple silicon | `aarch64-apple-darwin.zip` |
| Intel Mac | `x86_64-apple-darwin.zip` |

Each ZIP has a matching `.zip.sha256` file. No build carries a verified publisher identity. Mac bundles use a local ad hoc signature and have no Developer ID or notarization. Both executables are included. A separate Rust toolchain is unnecessary for the default benchmarks. Verify the archive using a checksum from a trusted source. On Linux use `sha256sum -c FILE.zip.sha256`. On macOS use `shasum -a 256 -c FILE.zip.sha256`. In PowerShell compare `Get-FileHash FILE.zip -Algorithm SHA256` with `Get-Content FILE.zip.sha256`. The checksum detects changes to the archive. It cannot authenticate whoever supplied it.

On a Mac, open **Apple menu → About This Mac**. An M-series chip takes the `aarch64-apple-darwin` archive. An Intel processor takes `x86_64-apple-darwin`. On Windows, **Settings → System → About → System type** should list an x64 processor for the native `x86_64-pc-windows-msvc` archive. The Linux archive targets x86-64 systems with glibc. The tested Ubuntu 22.04 build references glibc up to 2.34 in the CLI and 2.35 in the desktop. Other distributions need compatible system libraries.

Extract the archive into a new directory. On Windows open `modelshot-desktop.exe` or run `.\modelshot.exe demo` from PowerShell. On Linux use `./modelshot-desktop` or `./modelshot demo`. If your extractor drops executable permissions, run `chmod u+x modelshot modelshot-desktop` inside the verified folder. In Finder, open `Modelshot.app` with the green M icon. A separate `modelshot` file is the CLI. Keep OS protections enabled. If launch is blocked, record the exact message. On a Mac, `Apple could not verify “Modelshot” is free of malware` appears because the app is not notarized. It does not mean that malware was found. If the checksum matches a trusted copy, choose **Done**, then **System Settings → Privacy & Security → Open Anyway**, or build from reviewed source. See the [Mac security guide](https://support.apple.com/en-us/102445). On Windows, **Windows protected your PC** appears because the publisher is not known. After comparing the checksum, choose **More info**, then **Run anyway**. [Smart App Control](https://support.microsoft.com/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions) in Windows 11 blocks every app without a verified signature and allows no exception for a single one. Never open an app that the system calls damaged or says will damage your computer. The Linux binaries depend on the target system's C runtime and graphics libraries. Check [project status](PROJECT_STATUS.md) for what has actually been exercised.

Follow the [first-run guide](../START_HERE.txt) for the offline acceptance check. An executable built for a different CPU or OS will not work. The native Windows package targets modern x64 Windows and does not require WSL, Wine or Visual Studio. The packages include the Visual C++ runtime. A normal local Cargo build may still need the [official Microsoft redistributable](https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist). Never download a loose DLL from an unofficial site.

## Removing or moving an installation

Cargo users can run `cargo uninstall modelshot` and `cargo uninstall modelshot-desktop`. On Windows, close Modelshot before you update or uninstall it, because a running program cannot be replaced or deleted. For extracted packages, remove only the extracted application files. The [data folder](USAGE.md#local-storage) and manually chosen files are independent. If you asked Modelshot to remember a key, untick that box first, because the password store of your system keeps the key when the application is gone. Back up sensitive snapshots before changing machines. Rebuild the index at the destination with `modelshot history --rebuild`.
