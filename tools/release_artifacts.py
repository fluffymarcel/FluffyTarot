"""Verify matrix packages, assemble release assets, and check uploaded metadata."""
import argparse
import hashlib
import json
import re
from datetime import datetime
from pathlib import Path
from shutil import copy2

FORMATS = {"windows-zip": ".zip", "appimage": ".AppImage", "deb": ".deb", "rpm": ".rpm", "pacman": ".pkg.tar.zst"}
RELEASE_MANIFEST = "FluffyTarrot-release-manifest.json"
SIZE_LIMIT = 200_000_000
REPOSITORY = "https://github.com/fluffymarcel/FluffyTarot"
RELEASE_TAG_URL = f"{REPOSITORY}/releases/tag/"
BUILD_MARKER = re.compile(rb"FluffyTarrotBuildV1\|([0-9a-f]{40})\|([A-Za-z0-9][A-Za-z0-9._-]{0,79})\|([0-9T:+.Z-]{20,35})\|")
BUILD_FIELDS = ("sourceCommit", "buildId", "builtAt")
PROJECT_ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def paths(package):
    return package.with_name(package.name + ".sha256"), package.with_name(package.name + ".manifest.json")


def validate_build(build):
    commit, build_id, built_at = (build[key] for key in BUILD_FIELDS)
    if not re.fullmatch(r"[0-9a-f]{40}", commit) or not re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]{0,79}", build_id):
        raise ValueError("Invalid release build identity")
    stamp = datetime.fromisoformat(built_at)
    if stamp.tzinfo is None or stamp.timestamp() <= 0:
        raise ValueError("Invalid release build timestamp")
    return build


def embedded_build(executable):
    matches = set(BUILD_MARKER.findall(executable.read_bytes()))
    if len(matches) != 1:
        raise ValueError("Expected one release build identity embedded in the executable")
    return validate_build(dict(zip(BUILD_FIELDS, (part.decode("ascii") for part in matches.pop()), strict=True)))


def record(package, kind, version, build):
    if not package.name.endswith(FORMATS[kind]):
        raise ValueError(f"Unexpected {kind} package name: {package.name}")
    size = package.stat().st_size
    if size <= 0 or (kind in ("windows-zip", "appimage") and size >= SIZE_LIMIT):
        raise ValueError(f"Invalid package size: {package.name} ({size} bytes)")
    return {"file": package.name, "format": kind, "version": version, "bytes": size,
            "platform": "windows-x64" if kind == "windows-zip" else "linux-x86_64", "sha256": digest(package),
            "build": validate_build(build)}


def verify(directory, expected, version):
    records, files = {}, set()
    for manifest in directory.glob("*.manifest.json"):
        data = json.loads(manifest.read_text(encoding="utf-8"))
        name, kind = data["file"], data["format"]
        if Path(name).name != name or kind not in expected or kind in records:
            raise ValueError(f"Unexpected or duplicate artifact: {manifest.name}")
        package = directory / name
        checksum, canonical = paths(package)
        if manifest != canonical or data != record(package, kind, version, data['build']):
            raise ValueError(f"Manifest mismatch: {manifest.name}")
        if checksum.read_text(encoding="utf-8").splitlines() != [f"{data['sha256']}  {name}"]:
            raise ValueError(f"Checksum mismatch: {name}")
        records[kind] = data
        files.update((package, checksum, manifest))
    if records.keys() != expected or files != set(directory.iterdir()):
        raise ValueError("Missing or unexpected release artifacts")
    return [records[kind] for kind in FORMATS if kind in records]


def release_notes(version):
    changelog = (PROJECT_ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    entry = re.escape(version)
    sections = re.split(r"(?m)^## ", changelog)[1:]
    matches = [section.partition("\n")[2].strip() for section in sections
               if re.match(rf"(?:\[{entry}\]|{entry})(?:\s|$)", section.partition("\n")[0])]
    if len(matches) != 1 or not 0 < len(matches[0]) <= 32_000:
        raise ValueError(f"Expected one nonempty CHANGELOG entry for {version}")
    return matches[0]


def collect(directory, output, records, version):
    build = records[0]["build"]
    if any(package["build"] != build for package in records):
        raise ValueError("Release packages carry different embedded build identities")
    packages = []
    for data in records:
        package = {key: value for key, value in data.items() if key != "build"}
        package["downloadUrl"] = f"{REPOSITORY}/releases/download/v{version}/{package['file']}"
        packages.append(package)
    manifest = json.dumps({
        "schemaVersion": 1,
        "version": version,
        **build,
        "notes": release_notes(version),
        "releaseUrl": f"{RELEASE_TAG_URL}v{version}",
        "packages": packages,
    }, ensure_ascii=False, indent=2) + "\n"
    if len(manifest.encode("utf-8")) > 256 * 1024:
        raise ValueError("Release manifest exceeds the desktop download limit")
    output.mkdir()
    for data in records:
        name = data["file"]
        copy2(directory / name, output / name)
    (output / RELEASE_MANIFEST).write_text(manifest, encoding="utf-8")


def verify_upload(directory, assets_path, version):
    manifest = directory / RELEASE_MANIFEST
    data = json.loads(manifest.read_text(encoding="utf-8"))
    validate_build({key: data[key] for key in BUILD_FIELDS})
    packages = data["packages"]
    if data["schemaVersion"] != 1 or data["releaseUrl"] != f"{RELEASE_TAG_URL}v{version}" or data["version"] != version or len(packages) != len(FORMATS) or {p["format"] for p in packages} != set(FORMATS):
        raise ValueError("Invalid published release manifest")
    if any(p["downloadUrl"] != f"{REPOSITORY}/releases/download/v{version}/{p['file']}" for p in packages):
        raise ValueError("Invalid published download URL")
    expected = {p["file"]: (p["bytes"], f"sha256:{p['sha256']}") for p in packages}
    if len(expected) != len(FORMATS):
        raise ValueError("Duplicate package filename in the release manifest")
    expected[manifest.name] = (manifest.stat().st_size, f"sha256:{digest(manifest)}")
    assets = json.loads(assets_path.read_text(encoding="utf-8"))
    uploaded = {a["name"]: (a["size"], a["digest"]) for a in assets if a["state"] == "uploaded"}
    if len(assets) != len(expected) or uploaded != expected:
        raise ValueError("Uploaded asset set, sizes or SHA-256 digests do not match the verified release")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--write", choices=FORMATS)
    mode.add_argument("--collect", type=Path)
    mode.add_argument("--check-upload", type=Path)
    parser.add_argument("--build-binary", type=Path, help="Executable from the verified package payload")
    args = parser.parse_args()
    version = json.loads((PROJECT_ROOT / "package.json").read_text(encoding="utf-8"))["version"]
    if args.check_upload:
        verify_upload(args.directory, args.check_upload, version)
    elif args.write:
        packages = list(args.directory.iterdir())
        if len(packages) != 1 or not packages[0].is_file():
            parser.error("expected exactly one package before creating metadata")
        package = packages[0]
        if not args.build_binary:
            parser.error("--write requires --build-binary")
        data = record(package, args.write, version, embedded_build(args.build_binary))
        checksum, manifest = paths(package)
        checksum.write_text(f"{data['sha256']}  {package.name}\n", encoding="utf-8")
        manifest.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
        verify(args.directory, {args.write}, version)
    else:
        records = verify(args.directory, set(FORMATS), version)
        if args.collect:
            collect(args.directory, args.collect, records, version)
