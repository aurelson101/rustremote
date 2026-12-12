#!/usr/bin/env python3
"""Single source of truth for the package version on Linux, macOS and Windows.

The root Cargo.toml [package] version names the Linux AppImage, the macOS bundle
(CFBundleShortVersionString) and the Windows MSI (ProductVersion). The shared
core crate and the Windows executable must carry the same version; `--check`
enforces this in CI. Python 3.9 compatible (no tomllib on stock macOS).
"""
import argparse
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent.parent
MANIFESTS = ("Cargo.toml", "crates/core/Cargo.toml", "experiments/windows-probe/Cargo.toml")


def package_version(manifest):
    """Version declared in the [package] table of one Cargo manifest."""
    section = None
    for line in manifest.read_text().splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            section = stripped
        elif section == "[package]":
            match = re.fullmatch(r'version\s*=\s*"([^"]+)"', stripped)
            if match:
                return match.group(1)
    raise SystemExit(f"No [package] version in {manifest}")


def msi_product_version(version):
    """Windows Installer ProductVersion ("major.minor.build") for a Cargo version.

    Raise SystemExit with a clear message when the version cannot be represented.
    """
    # Pre-release/build suffixes are refused: truncating them would give an rc and
    # its final release the same ProductVersion, and MajorUpgrade would not upgrade.
    match = re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", version)
    if not match:
        raise SystemExit(f"MSI needs a plain major.minor.patch version, not {version!r}")
    major, minor, build = map(int, match.groups())
    if major > 255 or minor > 255 or build > 65535:
        raise SystemExit(f"{version} exceeds the MSI limits 255.255.65535")
    return f"{major}.{minor}.{build}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true",
                      help="fail unless every manifest agrees and the MSI mapping is valid")
    mode.add_argument("--msi", action="store_true", help="print the MSI ProductVersion")
    args = parser.parse_args()
    versions = {name: package_version(ROOT / name) for name in MANIFESTS}
    version = versions["Cargo.toml"]
    if args.check:
        mismatched = {name: value for name, value in versions.items() if value != version}
        if mismatched:
            raise SystemExit(f"Versions differ from Cargo.toml ({version}): {mismatched}")
        print(f"All package manifests at {version}; MSI {msi_product_version(version)}")
    elif args.msi:
        print(msi_product_version(version))
    else:
        print(version)


if __name__ == "__main__":
    main()
