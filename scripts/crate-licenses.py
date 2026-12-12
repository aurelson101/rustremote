#!/usr/bin/env python3
"""Copy the licence texts of every third-party Rust crate resolved for one target.

Shared by the AppImage, macOS and Windows MSI packagers. Workspace crates (no
registry source) are RustRemote's own GPL-3.0-only code: their LICENSE/NOTICE
are copied by each packager. Crates published without a licence file use a
reviewed copy from packaging/third-party/<name>-<version>-LICENSE* (with a
.source file recording its upstream URL); anything else fails the build.
"""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
MARKERS = ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT")


def host_triple():
    for line in subprocess.check_output(["rustc", "-vV"], text=True).splitlines():
        if line.startswith("host: "):
            return line.removeprefix("host: ")
    raise SystemExit("Cannot determine the rustc host triple")


def licence_files(package):
    folder = Path(package["manifest_path"]).parent
    found = sorted(p for p in folder.iterdir()
                   if p.is_file() and p.name.upper().startswith(MARKERS))
    if not found:
        pattern = f"{package['name']}-{package['version']}-LICENSE*"
        found = sorted(p for p in (ROOT / "packaging/third-party").glob(pattern)
                       if not p.name.endswith(".source"))
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="directory receiving the licence texts")
    parser.add_argument("--manifest-path", type=Path, default=ROOT / "Cargo.toml")
    parser.add_argument("--target", help="target triple (default: rustc host)")
    args = parser.parse_args()
    target = args.target or host_triple()
    metadata = json.loads(subprocess.check_output([
        "cargo", "metadata", "--locked", "--format-version=1",
        f"--filter-platform={target}", "--manifest-path", str(args.manifest_path)]))
    args.output.mkdir(parents=True, exist_ok=True)
    inventory, missing = [], []
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if package["source"] is None:
            continue
        files = licence_files(package)
        if not files:
            missing.append(f"{package['name']} {package['version']}")
            continue
        prefix = f"{package['name']}-{package['version']}"
        for source in files:
            name = source.name if source.name.startswith(prefix) else f"{prefix}-{source.name}"
            shutil.copy2(source, args.output / name)
        inventory.append(f"{prefix}: {package.get('license') or 'see licence files'}")
    if missing:
        raise SystemExit("Crate licence not found (add packaging/third-party): " + ", ".join(missing))
    header = f"Rust crates resolved for {target}, with their SPDX licence expressions."
    (args.output / "RUST-CRATES.txt").write_text("\n".join([header, "", *inventory]) + "\n")
    print(f"{len(inventory)} crate licences for {target} in {args.output}", file=sys.stderr)


if __name__ == "__main__":
    main()
