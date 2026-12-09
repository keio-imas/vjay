#!/usr/bin/env python3
"""Validate version tags and package native release builds (Python 3.11+)."""

import argparse
import hashlib
import json
from pathlib import Path
import platform
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGETS = {
    "aarch64-apple-darwin": ("darwin", "arm64", "macos-aarch64"),
    "x86_64-pc-windows-msvc": ("win32", "amd64", "windows-x86_64"),
}


def check_version(root, tag=None):
    manifest = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    version = manifest["workspace"]["package"]["version"]
    if not re.fullmatch(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)", version):
        raise ValueError(f"Expected a stable x.y.z version, found {version!r}")
    if tag is not None and tag != f"v{version}":
        raise ValueError(f"Tag {tag!r} must match workspace version v{version}")
    packages = {manifest["package"]["name"]}
    for member in manifest["workspace"]["members"]:
        member_manifest = tomllib.loads(
            (root / member / "Cargo.toml").read_text(encoding="utf-8")
        )
        if member_manifest["package"]["version"] != {"workspace": True}:
            raise ValueError(f"{member} must inherit the workspace version")
        packages.add(member_manifest["package"]["name"])
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    locked = {p["name"]: p["version"] for p in lock["package"] if "source" not in p}
    for name in packages:
        if locked.get(name) != version:
            raise ValueError(f"Cargo.lock version mismatch for {name}")
    with (root / "native/macos/Info.plist").open("rb") as file:
        bundle = plistlib.load(file)
    for key in ("CFBundleShortVersionString", "CFBundleVersion"):
        if bundle[key] != version:
            raise ValueError(f"Info.plist {key} must equal {version}")
    return version


def asset_name(tag, target):
    return f"vjay-{tag}-{TARGETS[target][2]}"


def sha256(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def copy_documents(root, destination):
    for name in ("LICENSE", "README.md", "Cargo.lock", "requirements-web.txt"):
        shutil.copy2(root / name, destination / name)
    for name in ("docs", "sample"):
        shutil.copytree(root / name, destination / name)


def copy_dependency_licenses(metadata, destination):
    active = {node["id"] for node in metadata["resolve"]["nodes"]}
    catalog = []
    for package in metadata["packages"]:
        if package["id"] not in active or package["source"] is None:
            continue
        source = Path(package["manifest_path"]).parent
        directory = destination / f"{package['name']}-{package['version']}"
        for path in source.rglob("*"):
            if path.is_file() and re.match(
                r"^(licen[cs]e|copying|copyright|notice)([._-]|$)", path.name, re.I
            ):
                target = directory / path.relative_to(source)
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(path, target)
        catalog.append({key: package.get(key) for key in ("name", "version", "license", "source")})
    destination.mkdir(parents=True, exist_ok=True)
    (destination / "dependencies.json").write_text(
        json.dumps(catalog, indent=2) + "\n", encoding="utf-8"
    )


def write_zip(source, archive):
    # Cargo packages can retain 1970 timestamps. Clamp only ZIP metadata to
    # its supported date range, preserving the staged files and their contents.
    with zipfile.ZipFile(
        archive, "w", compression=zipfile.ZIP_DEFLATED, strict_timestamps=False
    ) as output:
        for path in [source, *sorted(source.rglob("*"))]:
            output.write(path, path.relative_to(source.parent).as_posix())


def package(root, tag, target):
    version = check_version(root, tag)
    host_os, host_arch, _ = TARGETS[target]
    if (sys.platform, platform.machine().lower()) != (host_os, host_arch):
        raise ValueError(f"{target} must be built and packaged on its native host")
    executable = "vjay.exe" if host_os == "win32" else "vjay"
    binary = root / "target/release" / executable
    reported = subprocess.check_output([str(binary), "--version"], encoding="utf-8").strip()
    if reported != f"VJAY v{version}":
        raise ValueError(f"Stale release binary: {reported!r}")
    output = root / "target/release-artifacts"
    output.mkdir(parents=True, exist_ok=True)
    name = asset_name(tag, target)
    archive = output / f"{name}.zip"
    with tempfile.TemporaryDirectory(prefix="package-", dir=output) as temporary:
        staging = Path(temporary) / name
        staging.mkdir()
        copy_documents(root, staging)
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--format-version=1", "--filter-platform", target],
            cwd=root, encoding="utf-8",
        ))
        copy_dependency_licenses(metadata, staging / "licenses")
        if host_os == "darwin":
            subprocess.run([sys.executable, str(root / "scripts/bundle_macos.py")], check=True)
            app = staging / "VJAY.app"
            shutil.copytree(root / "target/release/VJAY.app", app, symlinks=True)
            subprocess.run(["codesign", "--verify", "--deep", "--strict", str(app)], check=True)
            subprocess.run(
                ["ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", str(staging), str(archive)],
                check=True,
            )
        else:
            shutil.copy2(binary, staging / executable)
            write_zip(staging, archive)
    archive.with_suffix(".zip.sha256").write_text(
        f"{sha256(archive)}  {archive.name}\n", encoding="utf-8"
    )
    return archive


def checksums(root, tag, directory):
    check_version(root, tag)
    expected = {f"{asset_name(tag, target)}.zip" for target in TARGETS}
    actual = {p.name for p in directory.glob("*.zip")}
    if actual != expected:
        raise ValueError(f"Release assets differ: expected {sorted(expected)}, found {sorted(actual)}")
    lines = []
    for name in sorted(expected):
        archive = directory / name
        line = f"{sha256(archive)}  {name}\n"
        if archive.with_suffix(".zip.sha256").read_text(encoding="utf-8") != line:
            raise ValueError(f"Checksum mismatch: {name}")
        lines.append(line)
    (directory / "SHA256SUMS").write_text("".join(lines), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=ROOT, help="Source checkout to package")
    commands = parser.add_subparsers(dest="command", required=True)
    check = commands.add_parser("check")
    check.add_argument("--tag")
    build = commands.add_parser("package")
    build.add_argument("--tag", required=True)
    build.add_argument("--target", choices=TARGETS, required=True)
    sums = commands.add_parser("checksums")
    sums.add_argument("--tag", required=True)
    sums.add_argument("--directory", type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve()
    try:
        if args.command == "check":
            print(check_version(root, args.tag))
        elif args.command == "package":
            print(package(root, args.tag, args.target))
        else:
            checksums(root, args.tag, args.directory)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Release validation failed: {error}\n")


if __name__ == "__main__":
    main()
