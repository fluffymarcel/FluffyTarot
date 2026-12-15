"""Guard and publish the approved, already verified Preview assets without changing Git refs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

REPO = "fluffymarcel/FluffyTarot"
TAG = "v0.1.1"
RELEASE = 477117859
SOURCE = "18d2d3e9022567f64b215065a19281388dd9575d"
BUILD = "github-49335066378-1"
RUN = 49335066378
ARTIFACT = 16783956255
ARTIFACT_DIGEST = "sha256:397d8cb224e4fa38ca8b12e53900348669b46bfd65d3d1f3d74b2a9c215e529d"
MANIFEST = "FluffyTarrot-release-manifest.json"
MANIFEST_SHA = "e2ace4f4c46bebcf46e7305efd56f3fe1e686f3372cc79c345e008f1a78261ab"
# Public assets verified against the retained rollback copy before this task.
OLD = {
    "FluffyTarrot-Windows-x64.zip": (48711256, "2b809f0fd55ede8b65a51ffbdfccab40fb0043ce3985816313e49acc28d2ddf0"),
    "FluffyTarrot_0.1.1_amd64.AppImage": (125680120, "f2162438437f0ddd0746d06abed15a5b18d09d3640b170b48c36ce6b244e3f6c"),
    "FluffyTarrot_0.1.1_amd64.deb": (48061760, "7f42a1a3979bb95203c5911ecccf4a75b5e7dc318b741329333d48e7be233966"),
    "FluffyTarrot-0.1.1-1.x86_64.rpm": (48066906, "66edf1550c144f4ef3c8b00d4585c8654c1864b891bca0b12d75c38b2c0dfc47"),
    "fluffy-tarrot-bin-0.1.1-1-x86_64.pkg.tar.zst": (47271782, "52c4e241b7200f39bc5fac48062a38a84d2a1ede88a0c0c62e639ab84a4edf07"),
    MANIFEST: (996, "80e993e9a33ef6a01a7b745f26f5730f2f3709a0d32ab5cbbe3faa91188f00ed"),
}
# Only these changes since the package source have been reviewed as non-product inputs.
REVIEWED = {
    ".github/workflows/arch-candidate.yml", ".github/workflows/build.yml",
    ".github/workflows/release-verification.yml", "tools/arch-release-acceptance.sh",
    "tools/publish-preview-refresh.sh", "tools/preview-publication.py",
    "docs/RELEASE_READINESS.md", "docs/ROADMAP.md",
}


def require(ok, message):
    if not ok:
        raise RuntimeError(message)


def gh(*args):
    return subprocess.check_output(["gh", *map(str, args)], text=True)


def api(path, method=None, **fields):
    args = ["api", f"repos/{REPO}/{path}"]
    if method:
        args += ["--method", method]
    for key, value in fields.items():
        args += ["-f", f"{key}={value}"]
    result = gh(*args)
    return json.loads(result) if result.strip() else None


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def file_identity(path):
    with path.open("rb") as stream:
        sha = hashlib.file_digest(stream, "sha256").hexdigest()
    return path.stat().st_size, sha


def snapshot():
    release = api(f"releases/{RELEASE}")
    require(release["tag_name"] == TAG and not release["draft"] and not release["prerelease"]
            and not release.get("immutable", False), "Release identity or mutability changed")
    ref = api(f"git/ref/tags/{TAG}")["object"]
    require(ref["type"] == "tag", "Expected annotated tag")
    tag = api(f"git/tags/{ref['sha']}")
    require(tag["object"]["type"] == "commit" and tag["tag"] == TAG, "Unexpected annotated tag target")
    return {"tagObject": ref["sha"], "tagTarget": tag["object"]["sha"],
            "tagMetadata": {k: tag.get(k) for k in ("tag", "message", "tagger", "verification")},
            "assets": [{k: a.get(k) for k in ("id", "name", "size", "digest", "state")}
                       for a in sorted(release["assets"], key=lambda a: a["name"])]}


def check_assets(assets, expected):
    actual = {}
    for asset in assets:
        require(asset["state"] == "uploaded" and asset["name"] not in actual, "Invalid asset state")
        actual[asset["name"]] = (asset["size"], (asset["digest"] or "").removeprefix("sha256:"))
    require(actual == expected, "Release asset names, sizes or digests changed")


def check_source():
    require(os.environ.get("GITHUB_REPOSITORY") == REPO and
            os.environ.get("GITHUB_REF") == "refs/heads/main", "Only canonical main is permitted")
    head = os.environ["GITHUB_SHA"]
    require(git("rev-parse", "HEAD") == head and api("git/ref/heads/main")["object"]["sha"] == head,
            "Main changed since dispatch")
    git("merge-base", "--is-ancestor", SOURCE, head)
    changed = set(git("diff", "--name-only", SOURCE, head).splitlines())
    require(changed <= REVIEWED, f"Unreviewed package inputs since source: {changed - REVIEWED}")
    env = api("environments/public-release")
    require(any(r["type"] == "required_reviewers" and r.get("reviewers") for r in env["protection_rules"])
            and any(r["type"] == "branch_policy" for r in env["protection_rules"]),
            "Protected owner approval or branch restriction missing")
    return head


def check_provenance():
    run = api(f"actions/runs/{RUN}")
    require(run["head_sha"] == SOURCE and run["run_attempt"] == 1 and
            run["path"] == ".github/workflows/build.yml" and run["event"] == "workflow_dispatch",
            "Unexpected source run")
    jobs = api(f"actions/runs/{RUN}/jobs?per_page=100")["jobs"]
    needed = [j for j in jobs if j["name"] in ("verify", "verify-release-set", "artwork-reproducibility")
              or j["name"].startswith("package (")]
    require(len(needed) == 8 and all(j["conclusion"] == "success" for j in needed),
            "Package matrix did not pass")
    artifact = api(f"actions/artifacts/{ARTIFACT}")
    require(artifact["name"] == "verified-release-set" and not artifact["expired"] and
            artifact["digest"] == ARTIFACT_DIGEST and
            artifact["workflow_run"]["id"] == RUN and artifact["workflow_run"]["head_sha"] == SOURCE,
            "Artifact provenance changed")
    for run_id, name, sha in (
        (49477485862, "arch-desktop-acceptance", None),
        (49335064421, "windows-desktop", None),
    ):
        evidence = api(f"actions/runs/{run_id}/jobs?per_page=100")["jobs"]
        require(any(j["name"] == name and j["conclusion"] == "success" for j in evidence),
                f"Missing successful acceptance: {run_id}")


def candidate_files(directory):
    manifest = directory / MANIFEST
    require(file_identity(manifest)[1] == MANIFEST_SHA, "Manifest digest mismatch")
    data = json.loads(manifest.read_text(encoding="utf-8"))
    require(data["schemaVersion"] == 1 and data["version"] == "0.1.1" and
            data["sourceCommit"] == SOURCE and data["buildId"] == BUILD and
            data["builtAt"] == "2026-12-14T16:37:52Z", "Manifest identity mismatch")
    packages = data["packages"]
    require(len(packages) == 5 and {p["format"] for p in packages} ==
            {"windows-zip", "appimage", "deb", "rpm", "pacman"}, "Invalid package set")
    expected = {MANIFEST: file_identity(manifest)}
    for p in packages:
        name = p["file"]
        require(Path(name).name == name and name in OLD and name != MANIFEST and name not in expected,
                "Unexpected package filename")
        require(p["downloadUrl"] == f"https://github.com/{REPO}/releases/download/{TAG}/{name}"
                and p["version"] == "0.1.1", "Unexpected package URL or version")
        expected[name] = (p["bytes"], p["sha256"])
        require(file_identity(directory / name) == expected[name], f"Package mismatch {name}")
    require({p.name for p in directory.iterdir()} == set(expected), "Unexpected candidate files")
    return expected


def no_other_publication():
    # The publication job also has a shared concurrency group.
    runs = api("actions/workflows/release-verification.yml/runs?event=workflow_dispatch&per_page=100")
    for run in runs["workflow_runs"]:
        if str(run["id"]) == os.environ["GITHUB_RUN_ID"] or run["status"] == "completed":
            continue
        jobs = api(f"actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
        require(not any(j["name"] == "publish-existing-preview" and j["status"] == "in_progress"
                        for j in jobs), "Another Preview publication is active")


def preflight(candidate, backup):
    head = check_source()
    check_provenance()
    expected = candidate_files(candidate)
    no_other_publication()
    before = snapshot()
    check_assets(before["assets"], OLD)
    backup.mkdir()
    gh("release", "download", TAG, "--repo", REPO, "--dir", backup)
    require({p.name for p in backup.iterdir()} == set(OLD), "Rollback download set mismatch")
    for name, identity in OLD.items():
        require(file_identity(backup / name) == identity, f"Rollback digest mismatch {name}")
    require(snapshot() == before, "Release changed during backup")
    receipt = {"main": head, "source": SOURCE, "build": BUILD, "before": before,
               "candidate": expected, "artifact": ARTIFACT}
    (backup / "publication-receipt.json").write_text(json.dumps(receipt, indent=2), encoding="utf-8")
    print(json.dumps(receipt, indent=2))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as out:
            out.write(f"## Preview publication preflight\n\nMain: `{head}`\n\n"
                      f"Package source: `{SOURCE}` · Build: `{BUILD}`\n\n"
                      f"Release: {RELEASE} · Tag: `{TAG}`\n\n"
                      f"Tag object: `{before['tagObject']}` · Target: `{before['tagTarget']}`\n\n"
                      "Publication replaces six assets only. The annotated tag remains unchanged. "
                      "Review the receipt and rollback artifact before approving.\n")


def publish(candidate, backup):
    head = check_source()
    check_provenance()
    no_other_publication()
    receipt = json.loads((backup / "publication-receipt.json").read_text(encoding="utf-8"))
    expected = candidate_files(candidate)
    require(receipt["main"] == head and receipt["source"] == SOURCE and receipt["build"] == BUILD
            and receipt["artifact"] == ARTIFACT and
            receipt["candidate"] == {k: list(v) for k, v in expected.items()}, "Receipt mismatch")
    for name, identity in OLD.items():
        require(file_identity(backup / name) == identity, f"Rollback changed {name}")
    before = receipt["before"]
    require(snapshot() == before, "Release or tag changed after approval")
    check_assets(before["assets"], OLD)
    old_ids = {a["name"]: a["id"] for a in before["assets"]}
    suffix = os.environ["GITHUB_RUN_ID"]
    new_ids = {}
    stage_names = {name: f"{name}.candidate-{suffix}" for name in expected}
    rollback_names = {name: f"{name}.rollback-{suffix}" for name in expected}

    def rename(asset_id, name):
        api(f"releases/assets/{asset_id}", "PATCH", name=name)

    def assets():
        return api(f"releases/{RELEASE}/assets")

    def guard_ref():
        require(api("git/ref/heads/main")["object"]["sha"] == head, "Main changed")
        require(api(f"git/ref/tags/{TAG}")["object"]["sha"] == before["tagObject"], "Tag changed")

    with tempfile.TemporaryDirectory() as temp:
        try:
            for name in expected:
                guard_ref()
                staged = Path(temp) / stage_names[name]
                shutil.copyfile(candidate / name, staged)
                gh("release", "upload", TAG, staged, "--repo", REPO)
                matches = [a for a in assets() if a["name"] == stage_names[name]]
                require(len(matches) == 1 and matches[0]["size"] == expected[name][0]
                        and matches[0]["digest"] == "sha256:" + expected[name][1],
                        f"Staged upload digest mismatch {name}")
                new_ids[name] = matches[0]["id"]
            for name in expected:
                guard_ref()
                rename(old_ids[name], rollback_names[name])
                rename(new_ids[name], name)
            live = assets()
            check_assets([a for a in live if a["name"] in expected], expected)
            guard_ref()
        except Exception:
            # Restore only known original IDs and this run's uniquely named uploads.
            live = assets()
            for name in expected:
                original = next((a for a in live if a["id"] == old_ids[name]), None)
                require(original is not None, f"Original asset missing {name}; use rollback artifact")
                staged = next((a for a in live if a["id"] == new_ids.get(name)
                               or a["name"] == stage_names[name]), None)
                if staged and staged["name"] == name:
                    rename(staged["id"], stage_names[name])
                if original["name"] != name:
                    rename(original["id"], name)
                if staged:
                    api(f"releases/assets/{staged['id']}", "DELETE")
            check_assets(assets(), OLD)
            raise
        # Keep the verified backup artifact available. Remove old server-side copies
        # only after every final name and digest has been verified.
        for name in expected:
            api(f"releases/assets/{old_ids[name]}", "DELETE")
        check_assets(assets(), expected)
        guard_ref()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("preflight", "publish"))
    parser.add_argument("candidate", type=Path)
    parser.add_argument("backup", type=Path)
    args = parser.parse_args()
    (preflight if args.mode == "preflight" else publish)(args.candidate, args.backup)
