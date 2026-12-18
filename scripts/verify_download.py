"""Check downloaded ZIPs against adjacent checksums and optional build identity. Never extract."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import zipfile

TARGETS = {"x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc",
           "aarch64-apple-darwin", "x86_64-apple-darwin"}


def verify(path, commit=None):
    checksum = path.with_suffix(".zip.sha256")
    if path.suffix != ".zip" or path.is_symlink() or checksum.is_symlink():
        raise ValueError("Choose a regular ZIP and its matching checksum")
    with path.open("rb") as file:
        sha = hashlib.file_digest(file, "sha256").hexdigest()
    if checksum.read_text("ascii") != f"{sha}  {path.name}\n":
        raise ValueError(f"{path.name} checksum mismatch")
    with zipfile.ZipFile(path) as archive:
        info = archive.getinfo(path.stem + "/BUILD_INFO.json")
        if info.file_size > 16384:
            raise ValueError("Oversized build metadata")
        metadata = json.loads(archive.read(info))
        version, target = metadata["version"], metadata["target"]
        if not re.fullmatch(r"\d+\.\d+\.\d+", version) or target not in TARGETS:
            raise ValueError("Unknown version or target")
        if path.stem != f"modelshot-{version}-{target}":
            raise ValueError("Incorrect archive name or platform")
        if commit is not None and metadata["workflow_commit"] != commit:
            raise ValueError("Build commit differs from the requested revision")
    print(f"{path.name}  SHA-256 {sha}")
    return version, target


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archives", type=Path, nargs="+")
    parser.add_argument("--commit")
    parser.add_argument("--all-platforms", action="store_true")
    args = parser.parse_args()
    try:
        results = [verify(path, args.commit) for path in args.archives]
        if args.all_platforms and (len(results) != 4 or {t for _, t in results} != TARGETS
                                   or len({v for v, _ in results}) != 1):
            parser.error("Expected one native ZIP per target from the same version")
    except (OSError, KeyError, TypeError, ValueError, zipfile.BadZipFile) as error:
        parser.error(str(error))
