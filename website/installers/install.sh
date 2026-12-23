#!/bin/sh
# Installs or updates Modelshot for the current user on Linux and macOS.
#
#   curl -fsSL {site}/install.sh | sh
#
# It downloads the package of the latest release from GitHub, compares it with
# its SHA-256 and puts the application and the `modelshot` command in your home
# folder. It never asks for administrator rights and never touches your
# snapshots. Run it again to update.
#
#   … | sh -s -- --version 1.2.3    install one version
#   … | sh -s -- --no-path          do not change the profile of your shell
#   … | sh -s -- --uninstall        remove the program and keep your data
#
# Read more at {site}/docs/setup/overview/

set -eu

# Everything is inside functions and the last line starts it, so a download
# that breaks off in the middle does nothing.

REPO="${MODELSHOT_REPO:-{repo}}"
SITE="{site}"
BIN="$HOME/.local/bin"
PROGRAM="$HOME/.local/lib/modelshot"
APP_ID="io.github.occarjlg6.Modelshot"
MARK="# Added by the Modelshot installer"

say() { printf '%s\n' "$*"; }
bold() { if [ -t 1 ]; then printf '\033[1m%s\033[0m\n' "$*"; else say "$*"; fi; }
fail() {
    printf 'Modelshot was not installed. %s\n' "$1" >&2
    shift
    for line in "$@"; do printf '%s\n' "$line" >&2; done
    exit 1
}
has() { command -v "$1" >/dev/null 2>&1; }

usage() {
    say "Installs or updates Modelshot for the current user."
    say ""
    say "  --version VERSION  install this version instead of the latest"
    say "  --no-path          do not add ~/.local/bin to the PATH"
    say "  --uninstall        remove the program and keep your data"
    say "  --help             show this text"
}

# The names of the packages follow the targets of Rust.
detect() {
    system=$(uname -s)
    machine=$(uname -m)
    case "$system" in
    Darwin)
        # A terminal under Rosetta reports an Intel processor on Apple silicon.
        if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then machine=arm64; fi
        case "$machine" in
        arm64) TARGET=aarch64-apple-darwin ;;
        x86_64) TARGET=x86_64-apple-darwin ;;
        *) fail "There is no package for a Mac with the processor $machine." ;;
        esac
        ;;
    Linux)
        case "$machine" in
        x86_64 | amd64) TARGET=x86_64-unknown-linux-gnu ;;
        *) fail "There is no Linux package for the processor $machine yet." \
            "You can build it from the source code: $SITE/docs/setup/from-source/" ;;
        esac
        glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{print $2}' || true)
        [ -n "$glibc" ] || fail "The package needs glibc, which this system does not use." \
            "You can build it from the source code: $SITE/docs/setup/from-source/"
        # The desktop application is built on Ubuntu 22.04.
        if ! older 2.34 "$glibc"; then
            fail "The package needs glibc 2.35 or newer and this system has $glibc." \
                "You can build it from the source code: $SITE/docs/setup/from-source/"
        fi
        ;;
    *) fail "This installer is for Linux and macOS." "For Windows, see $SITE/download/" ;;
    esac
}

# Whether version $1 comes before version $2.
older() {
    [ "$1" != "$2" ] && [ "$(printf '%s\n%s\n' "$1" "$2" | sort -t. -k1,1n -k2,2n -k3,3n | head -n 1)" = "$1" ]
}

fetch() {
    if has curl; then
        curl -fsSL --proto '=https,http' --retry 2 -o "$2" "$1"
    else
        wget -q -O "$2" "$1"
    fi
}

# GitHub forwards releases/latest to the page of the newest release. Without a
# final release it forwards to the list, and the feed names the newest preview.
latest() {
    if has curl; then
        page=$(curl -fsSLI -o /dev/null -w '%{url_effective}' "$REPO/releases/latest" 2>/dev/null || true)
    else
        page=$(wget -S --spider "$REPO/releases/latest" 2>&1 | awk '/^ *[Ll]ocation: /{url=$2} END{print url}' || true)
    fi
    case "$page" in
    */releases)
        work=$(mktemp)
        fetch "$REPO/releases.atom" "$work" 2>/dev/null || true
        preview=$(sed -n 's|.*href="[^"]*/releases/tag/\(v[0-9][A-Za-z0-9.-]*\)".*|\1|p' "$work" | head -n 1)
        rm -f "$work"
        if [ -n "$preview" ]; then page="$REPO/releases/tag/$preview"; fi
        ;;
    esac
    say "$page"
}

sha256() {
    if has sha256sum; then sha256sum "$1"
    elif has shasum; then shasum -a 256 "$1"
    else openssl dgst -sha256 -r "$1"; fi | awk '{print $1}'
}

unpack() {
    if has unzip; then unzip -q "$1" -d "$2"
    elif has ditto; then ditto -x -k "$1" "$2"
    elif has bsdtar; then bsdtar -xf "$1" -C "$2"
    elif has python3; then python3 -I -m zipfile -e "$1" "$2"
    else fail "Install the program unzip first, then run this again."; fi
}

# Moves a folder into place and brings the old one back if that fails.
replace() {
    # Names of their own, because the variables of a script are shared.
    from=$1 to=$2 aside="$2.old"
    rm -rf "$aside"
    mkdir -p "$(dirname "$to")"
    if [ -e "$to" ]; then mv "$to" "$aside"; fi
    if ! mv "$from" "$to" 2>/dev/null && ! cp -R "$from" "$to"; then
        rm -rf "$to"
        if [ -e "$aside" ]; then mv "$aside" "$to"; fi
        fail "The folder $to could not be written."
    fi
    rm -rf "$aside"
}

# Puts a command in ~/.local/bin, unless something else has that name there.
link() {
    if [ -e "$BIN/$1" ] || [ -L "$BIN/$1" ]; then
        case "$(readlink "$BIN/$1" 2>/dev/null || true)" in
        "$PROGRAM"/*) ;;
        *) fail "$BIN/$1 exists and does not belong to this installer." "Move it away and run this again." ;;
        esac
    fi
}

# A login shell of bash reads the first of these that exists and nothing else.
bash_login_file() {
    for file in "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile"; do
        if [ -f "$file" ]; then
            say "$file"
            return
        fi
    done
}

# The file that a new terminal reads. On macOS each one is a login shell. On
# Linux it is not, and the profile only counts after the next login.
profile() {
    system=$(uname -s)
    case "$(basename "${SHELL:-sh}")" in
    zsh) if [ "$system" = Darwin ]; then say "${ZDOTDIR:-$HOME}/.zprofile"; else say "${ZDOTDIR:-$HOME}/.zshrc"; fi ;;
    bash)
        if [ "$system" = Darwin ]; then
            login=$(bash_login_file)
            # A new file here would hide one of the others from bash.
            say "${login:-$HOME/.bash_profile}"
        else
            say "$HOME/.bashrc"
        fi
        ;;
    fish) say "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/modelshot.fish" ;;
    sh | dash) say "$HOME/.profile" ;;
    esac
}

# Some systems have a login profile that leaves .bashrc out.
login_profile() {
    [ "$(profile)" = "$HOME/.bashrc" ] || return 0
    login=$(bash_login_file)
    [ -z "$login" ] || grep -qF bashrc "$login" || say "$login"
}

# Adds the line to a profile once. One that cannot be written does not end the
# installation.
add_line() {
    if grep -qF "$MARK" "$1" 2>/dev/null; then return 0; fi
    case "$1" in
    *.fish) line='fish_add_path "$HOME/.local/bin"' ;;
    *) line='export PATH="$HOME/.local/bin:$PATH"' ;;
    esac
    mkdir -p "$(dirname "$1")" 2>/dev/null || true
    if (printf '\n%s %s\n' "$line" "$MARK" >>"$1") 2>/dev/null; then
        say "Added ~/.local/bin to the PATH in $1."
    else
        say "The file $1 could not be changed. Add ~/.local/bin to the PATH yourself."
    fi
}

add_to_path() {
    case ":$PATH:" in *":$BIN:"*) return ;; esac
    file=$(profile)
    say ""
    if [ -z "$file" ] || [ "$CHANGE_PATH" = no ]; then
        say "Add $BIN to your PATH to use the command \`modelshot\`."
        return
    fi
    add_line "$file"
    login=$(login_profile)
    [ -z "$login" ] || add_line "$login"
    say "Open a new terminal to use the command \`modelshot\`."
}

menu_entry() {
    share="${XDG_DATA_HOME:-$HOME/.local/share}"
    mkdir -p "$share/applications" "$share/icons/hicolor/scalable/apps"
    cat >"$share/icons/hicolor/scalable/apps/$APP_ID.svg" <<'SVG'
{icon}
SVG
    # The specification wants quotes and backslashes in Exec escaped.
    program=$(printf '%s' "$PROGRAM/modelshot-desktop" | sed 's/[\\"`$]/\\\\&/g; s/%/%%/g')
    cat >"$share/applications/$APP_ID.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=Modelshot
Comment=Check whether an AI model still answers as well as before
Exec="$program" %f
Icon=$APP_ID
Categories=Development;
Terminal=false
StartupWMClass=Modelshot
ENTRY
    if has update-desktop-database; then update-desktop-database -q "$share/applications" 2>/dev/null || true; fi
    if has gtk-update-icon-cache; then gtk-update-icon-cache -q -t "$share/icons/hicolor" 2>/dev/null || true; fi
}

# The window opens these libraries while it starts, so ldd does not list them.
missing_libraries() {
    has ldconfig || [ -x /sbin/ldconfig ] || return 0
    cache=$(PATH="$PATH:/sbin:/usr/sbin" ldconfig -p 2>/dev/null || true)
    [ -n "$cache" ] || return 0
    for library in libxkbcommon.so.0 libxkbcommon-x11.so.0 libEGL.so.1 libGL.so.1 libX11.so.6 libXcursor.so.1 libXi.so.6 libwayland-client.so.0; do
        case "$cache" in *"$library"*) ;; *) say "$library" ;; esac
    done
}

remove_line() {
    [ -n "$1" ] && [ -f "$1" ] && grep -qF "$MARK" "$1" || return 0
    # Read as bytes, because grep leaves out what is no text in this language.
    case "$1" in
    */modelshot.fish) kept="" ;;
    *) kept=$(LC_ALL=C grep -avF "$MARK" "$1" || true) ;;
    esac
    # An empty profile is one that the installation made. A profile that is a
    # link stays one.
    if [ -z "$kept" ] && [ ! -L "$1" ] && rm -f "$1" 2>/dev/null; then return 0; fi
    (printf '%s\n' "$kept" >"$1") 2>/dev/null ||
        say "The file $1 could not be changed. Take out the line with \"$MARK\" yourself."
}

uninstall() {
    share="${XDG_DATA_HOME:-$HOME/.local/share}"
    found=no
    for command in modelshot modelshot-desktop; do
        case "$(readlink "$BIN/$command" 2>/dev/null || true)" in
        "$PROGRAM"/*) rm -f "$BIN/$command" && found=yes ;;
        esac
    done
    if [ -d "$PROGRAM" ]; then rm -rf "$PROGRAM" && found=yes; fi
    if [ "$(uname -s)" = Darwin ]; then
        data="$HOME/Library/Application Support/$APP_ID"
        for app in /Applications/Modelshot.app "$HOME/Applications/Modelshot.app"; do
            if [ -d "$app" ] && [ "$(defaults read "$app/Contents/Info" CFBundleIdentifier 2>/dev/null || true)" = "$APP_ID" ]; then
                rm -rf "$app" && found=yes
            fi
        done
    else
        data="$share/modelshot"
        rm -f "$share/applications/$APP_ID.desktop" "$share/icons/hicolor/scalable/apps/$APP_ID.svg"
    fi
    # The shell can be another one than when Modelshot was installed.
    for file in "$(profile)" "$HOME/.bashrc" "$HOME/.bash_profile" "$HOME/.bash_login" "$HOME/.profile" \
        "${ZDOTDIR:-$HOME}/.zprofile" "${ZDOTDIR:-$HOME}/.zshrc" \
        "${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/modelshot.fish"; do
        remove_line "$file"
    done
    if [ "$found" = no ]; then
        say "This installer had not installed Modelshot here."
        return
    fi
    bold "Modelshot was removed."
    if [ -d "$data" ]; then
        say "Your snapshots and benchmarks are still in $data"
        say "Delete that folder yourself if you no longer want them."
    fi
}

install() {
    has curl || has wget || fail "Install curl or wget first, then run this again."
    has sha256sum || has shasum || has openssl || fail "Install the program sha256sum first, then run this again."
    detect
    if [ -z "$TAG" ]; then
        page=$(latest)
        case "$page" in
        */releases/tag/*) TAG=${page##*/releases/tag/} ;;
        */releases) fail "There is no public release yet." \
            "You can build it from the source code: $SITE/docs/setup/from-source/" ;;
        *) fail "GitHub did not answer. Check your connection and try again." ;;
        esac
    fi
    TAG="v${TAG#v}"
    case "$TAG" in *[!A-Za-z0-9.-]*) fail "$TAG is not a version." ;; esac
    version=${TAG#v}
    name="modelshot-${version%%-*}-$TARGET"

    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' HUP INT TERM
    bold "Downloading Modelshot $version for $TARGET"
    for file in "$name.zip" "$name.zip.sha256"; do
        fetch "$REPO/releases/download/$TAG/$file" "$work/$file" ||
            fail "$file could not be downloaded from the release $TAG." "See $REPO/releases"
    done
    expected=$(awk 'NR==1{print $1}' "$work/$name.zip.sha256")
    actual=$(sha256 "$work/$name.zip")
    if [ "${#actual}" != 64 ] || [ "$expected" != "$actual" ]; then
        fail "The package differs from its SHA-256, so it was not opened." "Expected $expected" "Received $actual"
    fi
    say "The SHA-256 matches."

    mkdir "$work/open"
    unpack "$work/$name.zip" "$work/open"
    new="$work/open/$name"
    [ -f "$new/modelshot" ] || fail "The package does not have the expected files."
    # Some extractors drop the permission to run.
    chmod u+x "$new/modelshot"
    if [ -f "$new/modelshot-desktop" ]; then chmod u+x "$new/modelshot-desktop"; fi
    "$new/modelshot" --version >/dev/null || fail "The program does not start on this system." \
        "See $SITE/docs/setup/problems/"

    link modelshot
    link modelshot-desktop
    if [ -d "$new/Modelshot.app" ]; then
        folder=/Applications
        # An update goes where the application already is.
        if [ -d "$HOME/Applications/Modelshot.app" ] || [ ! -w /Applications ]; then folder="$HOME/Applications"; fi
        replace "$new/Modelshot.app" "$folder/Modelshot.app"
    fi
    replace "$new" "$PROGRAM"
    mkdir -p "$BIN"
    ln -sf "$PROGRAM/modelshot" "$BIN/modelshot"
    if [ -f "$PROGRAM/modelshot-desktop" ]; then ln -sf "$PROGRAM/modelshot-desktop" "$BIN/modelshot-desktop"; fi

    say ""
    bold "Modelshot $version is installed."
    if [ "$(uname -s)" = Darwin ]; then
        say "Open Modelshot from $folder or with Spotlight."
    else
        menu_entry
        say "Open Modelshot from the menu of your desktop, or run modelshot-desktop."
        missing=$(missing_libraries)
        if [ -n "$missing" ]; then
            say ""
            say "The window needs libraries that were not found here:" $missing
            if has apt-get; then
                say "Install them with:"
                say "  sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 libxcb1 libxkbcommon0 \\"
                say "    libxkbcommon-x11-0 libwayland-client0 libegl1 libgl1 libgl1-mesa-dri"
            else
                say "See $SITE/docs/setup/linux/"
            fi
        fi
    fi
    add_to_path
    # After this change of the PATH, another copy could still come first.
    other=$(PATH="$PATH:$BIN" command -v modelshot || true)
    if [ -n "$other" ] && [ "$other" != "$BIN/modelshot" ]; then
        say ""
        say "Another copy at $other comes first in your PATH. Remove it if you no longer need it."
    fi
    say ""
    say "Quickstart: $SITE/docs/start/quickstart/"
}

main() {
    TAG="${MODELSHOT_VERSION:-}"
    CHANGE_PATH=yes
    action=install
    while [ $# -gt 0 ]; do
        case "$1" in
        --version)
            [ $# -ge 2 ] || fail "Write the version after --version."
            TAG=$2
            shift
            ;;
        --no-path) CHANGE_PATH=no ;;
        --uninstall) action=uninstall ;;
        --help | -h) action=usage ;;
        *) fail "$1 is not an option." "Use --help to see the options." ;;
        esac
        shift
    done
    [ -n "${HOME:-}" ] || fail "The variable HOME is not set."
    $action
}

main "$@"
