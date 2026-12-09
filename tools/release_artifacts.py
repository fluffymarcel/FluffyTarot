"""Write and verify the package, checksum and manifest triplet from each matrix job."""
import argparse
import hashlib
import json
from pathlib import Path

FORMATS = {"windows-zip": ".zip", "appimage": ".AppImage", "deb": ".deb", "rpm": ".rpm", "pacman": ".pkg.tar"}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def paths(package):
    return package.with_name(package.name + ".sha256"), package.with_name(package.name + ".manifest.json")


def matches(name, kind):
    return name.endswith(FORMATS[kind]) if kind != "pacman" else (".pkg.tar." in name or name.endswith(".pkg.tar"))


def record(package, kind, version):
    if not matches(package.name, kind):
        raise ValueError(f"Unexpected {kind} package name: {package.name}")
    return {"file": package.name, "format": kind, "version": version, "bytes": package.stat().st_size,
            "platform": "windows-x64" if kind == "windows-zip" else "linux-x86_64", "sha256": digest(package)}


def verify(directory, expected, version):
    seen, files = set(), set()
    for manifest in directory.glob("*.manifest.json"):
        data = json.loads(manifest.read_text(encoding="utf-8"))
        name, kind = data["file"], data["format"]
        if Path(name).name != name or kind not in expected or kind in seen:
            raise ValueError(f"Unexpected or duplicate artifact: {manifest.name}")
        package = directory / name
        checksum, canonical = paths(package)
        if manifest != canonical or data != record(package, kind, version):
            raise ValueError(f"Manifest mismatch: {manifest.name}")
        if checksum.read_text(encoding="utf-8").splitlines() != [f"{data['sha256']}  {name}"]:
            raise ValueError(f"Checksum mismatch: {name}")
        seen.add(kind)
        files.update((package, checksum, manifest))
    if seen != expected or files != set(directory.iterdir()):
        raise ValueError("Missing or unexpected release artifacts")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--write", choices=FORMATS)
    args = parser.parse_args()
    version = json.loads((Path(__file__).resolve().parents[1] / "package.json").read_text())["version"]
    if args.write:
        packages = list(args.directory.iterdir())
        if len(packages) != 1 or not packages[0].is_file():
            parser.error("expected exactly one package before creating metadata")
        package = packages[0]
        data = record(package, args.write, version)
        if args.write in ("appimage", "windows-zip") and data["bytes"] >= 200_000_000:
            parser.error("portable package exceeds size budget")
        checksum, manifest = paths(package)
        checksum.write_text(f"{data['sha256']}  {package.name}\n", encoding="utf-8")
        manifest.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    verify(args.directory, {args.write} if args.write else set(FORMATS), version)
