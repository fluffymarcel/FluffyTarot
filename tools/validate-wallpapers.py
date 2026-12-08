import hashlib
import json
import re
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "assets/wallpapers/manifest.json"
errors: list[str] = []


def jpeg_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    if not data.startswith(b"\xff\xd8"):
        raise ValueError("not a JPEG stream")
    index = 2
    while index < len(data):
        if data[index] != 0xFF:
            index += 1
            continue
        while index < len(data) and data[index] == 0xFF:
            index += 1
        marker = data[index]
        index += 1
        if marker in (0xD8, 0xD9) or 0xD0 <= marker <= 0xD7:
            continue
        if index + 2 > len(data):
            break
        length = struct.unpack(">H", data[index:index + 2])[0]
        if marker in (0xC0, 0xC1, 0xC2, 0xC3, 0xC5, 0xC6, 0xC7, 0xC9, 0xCA, 0xCB, 0xCD, 0xCE, 0xCF):
            height, width = struct.unpack(">HH", data[index + 3:index + 7])
            return width, height
        index += length
    raise ValueError("JPEG dimensions not found")


def check_file(record: dict, kind: str, path_key: str, meta: dict) -> None:
    relative = record.get(path_key, "")
    path = (ROOT / relative).resolve()
    if not relative or not path.is_relative_to(ROOT.resolve()):
        errors.append(f"{record.get('id')}: invalid {kind} path")
        return
    if not path.is_file():
        errors.append(f"{record.get('id')}: missing {kind} file {relative}")
        return
    raw = path.read_bytes()
    actual_hash = hashlib.sha256(raw).hexdigest().upper()
    if actual_hash != meta.get("sha256"):
        errors.append(f"{record.get('id')}: {kind} SHA-256 mismatch")
    if len(raw) != meta.get("bytes"):
        errors.append(f"{record.get('id')}: {kind} byte-size mismatch")
    if meta.get("format") != "jpeg":
        errors.append(f"{record.get('id')}: unsupported {kind} format")
    try:
        dimensions = jpeg_dimensions(path)
        if dimensions != (meta.get("width"), meta.get("height")):
            errors.append(f"{record.get('id')}: {kind} dimensions mismatch: {dimensions}")
    except ValueError as error:
        errors.append(f"{record.get('id')}: {kind} {error}")


def main() -> int:
    data = json.loads(MANIFEST.read_text(encoding="utf-8"))
    records = data.get("wallpapers")
    if data.get("schemaVersion") != 1 or not isinstance(records, list) or not records:
        errors.append("manifest schema version or wallpapers array is invalid")
        records = records if isinstance(records, list) else []
    ids: set[str] = set()
    paths: set[str] = set()
    for item in records:
        identity = item.get("id")
        if not identity or identity in ids:
            errors.append(f"missing or duplicate wallpaper ID: {identity}")
        ids.add(identity)
        for locale in ("en", "ru", "uk"):
            if not item.get("title", {}).get(locale, "").strip():
                errors.append(f"{identity}: missing {locale} title")
        creator = item.get("creator", {})
        license_info = item.get("license", {})
        for key in ("name", "role"):
            if not creator.get(key):
                errors.append(f"{identity}: missing creator {key}")
        for key in ("sourcePageUrl", "originalFileUrl"):
            if not re.fullmatch(r"https://\S+", item.get(key, "")):
                errors.append(f"{identity}: invalid HTTPS {key}")
        for key in ("name", "shortName", "url", "derivativesAllowed"):
            if not license_info.get(key):
                errors.append(f"{identity}: missing license {key}")
        if not isinstance(license_info.get("attributionRequired"), bool) or not isinstance(license_info.get("shareAlike"), bool):
            errors.append(f"{identity}: attribution and ShareAlike flags must be explicit booleans")
        if item.get("creditType") not in ("required", "courtesy"):
            errors.append(f"{identity}: creditType must distinguish required and courtesy credit")
        if license_info.get("attributionRequired") and (item.get("creditType") != "required" or not license_info.get("requiredCredit")):
            errors.append(f"{identity}: required attribution credit is missing")
        if not license_info.get("attributionRequired") and item.get("creditType") != "courtesy":
            errors.append(f"{identity}: non-mandatory attribution must be identified as courtesy")
        if not re.fullmatch(r"https://\S+", license_info.get("url", "")):
            errors.append(f"{identity}: invalid license URL")
        if not item.get("sfwReviewed") or not item.get("productionApproved"):
            errors.append(f"{identity}: not SFW-reviewed and production-approved")
        for path_key, meta_key in (("originalPath", "original"), ("runtimePath", "runtime")):
            relative = item.get(path_key, "")
            if relative in paths:
                errors.append(f"{identity}: duplicate asset path {relative}")
            paths.add(relative)
            check_file(item, meta_key, path_key, item.get(meta_key, {}))
        if not item.get("runtime", {}).get("modified") or not item.get("runtime", {}).get("modificationNotice"):
            errors.append(f"{identity}: runtime derivative change notice missing")
        if license_info.get("shareAlike") and not item.get("runtimeLicenseUrl"):
            errors.append(f"{identity}: ShareAlike runtime license not recorded")
    contact_sheet = ROOT / "assets/wallpapers/review/contact-sheet.jpg"
    if not contact_sheet.is_file() or contact_sheet.stat().st_size == 0:
        errors.append("review contact sheet is missing or empty")
    if errors:
        print("Wallpaper validation failed:")
        print("\n".join(f"- {error}" for error in errors))
        return 1
    print(f"Validated {len(records)} unique bundled wallpaper assets (source + derivative files), required attribution metadata, SHA-256, byte sizes, JPEG dimensions, and SFW approval.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
