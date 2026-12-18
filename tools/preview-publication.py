"""Guard and publish the approved, already verified Preview assets without changing Git refs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import re
import zipfile

REPO = "fluffymarcel/FluffyTarot"
TAG = "v0.1.1"
RELEASE = 477117859
MANIFEST = "FluffyTarrot-release-manifest.json"
SOURCE = BUILD = RUN = ARTIFACT = ARTIFACT_DIGEST = None
OLD = {}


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
    return {"releaseMetadata": {k: release.get(k) for k in ("id", "tag_name", "name", "body", "draft", "prerelease", "target_commitish", "published_at")}, "tagObject": ref["sha"], "tagTarget": tag["object"]["sha"],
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
    env = api("environments/public-release")
    require(any(r["type"] == "required_reviewers" and r.get("reviewers") for r in env["protection_rules"])
            and any(r["type"] == "branch_policy" for r in env["protection_rules"]),
            "Protected owner approval or branch restriction missing")
    return head


def check_provenance():
    global SOURCE, BUILD, RUN, ARTIFACT, ARTIFACT_DIGEST
    value = os.environ.get("CANDIDATE_RUN", "")
    require(re.fullmatch(r"[1-9][0-9]*", value), "An explicit candidate run ID is required")
    RUN = int(value)
    run = api(f"actions/runs/{RUN}")
    SOURCE = api("git/ref/heads/main")["object"]["sha"]
    require(run["head_sha"] == SOURCE and run["head_branch"] == "main" and
            run["path"] == ".github/workflows/build.yml" and run["event"] == "workflow_dispatch" and
            run["status"] == "completed" and run["conclusion"] == "success" and
            run["repository"]["full_name"] == REPO, "Candidate is not a successful current-main build")
    attempt = run["run_attempt"]
    require(isinstance(attempt, int) and attempt > 0, "Invalid run attempt")
    BUILD = f"github-{RUN}-{attempt}"
    jobs = api(f"actions/runs/{RUN}/attempts/{attempt}/jobs?per_page=100")["jobs"]
    require(len(jobs) < 100, "Unexpected job pagination")
    for name in ("verify", "verify-release-set", "artwork-reproducibility"):
        matches = [j for j in jobs if j["name"] == name]
        require(len(matches) == 1 and matches[0]["conclusion"] == "success", f"Missing successful {name}")
    packages = [j for j in jobs if j["name"].startswith("package (")]
    require(len(packages) == 5 and all(j["conclusion"] == "success" for j in packages),
            "Expected five successful package jobs")
    require(any("arch-desktop-acceptance" in j["name"] and j["conclusion"] == "success" for j in jobs),
            "Missing candidate Arch acceptance")
    artifacts = api(f"actions/runs/{RUN}/artifacts?per_page=100")["artifacts"]
    require(len(artifacts) < 100, "Unexpected artifact pagination")
    matches = [a for a in artifacts if a["name"] == "verified-release-set"]
    require(len(matches) == 1, "Expected one verified release set")
    artifact = matches[0]
    require(not artifact["expired"] and artifact["workflow_run"]["id"] == RUN and
            artifact["workflow_run"]["head_sha"] == SOURCE and
            re.fullmatch(r"sha256:[0-9a-f]{64}", artifact.get("digest") or ""), "Invalid artifact provenance")
    ARTIFACT = artifact["id"]
    ARTIFACT_DIGEST = artifact["digest"]


def download_candidate(directory):
    check_source()
    check_provenance()
    require(not directory.exists(), "Candidate directory already exists")
    archive = subprocess.check_output(["gh", "api", f"repos/{REPO}/actions/artifacts/{ARTIFACT}/zip"])
    require("sha256:" + hashlib.sha256(archive).hexdigest() == ARTIFACT_DIGEST, "Artifact archive digest mismatch")
    import io
    with zipfile.ZipFile(io.BytesIO(archive)) as bundle:
        names = bundle.namelist()
        require(len(names) == 6 and len(set(names)) == 6 and
                all(Path(n).name == n and not n.startswith(".") for n in names),
                "Unexpected artifact archive layout")
        require(bundle.testzip() is None, "Artifact archive CRC failure")
        directory.mkdir()
        bundle.extractall(directory)
    candidate_files(directory)


def candidate_files(directory):
    manifest = directory / MANIFEST
    data = json.loads(manifest.read_text(encoding="utf-8"))
    require(data["schemaVersion"] == 1 and data["version"] == "0.1.1" and
            data["sourceCommit"] == SOURCE and data["buildId"] == BUILD and
            isinstance(data["builtAt"], str) and data["builtAt"].endswith("Z"), "Manifest identity mismatch")
    from release_artifacts import validate_build
    validate_build(data)
    packages = data["packages"]
    require(len(packages) == 5 and {p["format"] for p in packages} ==
            {"windows-zip", "appimage", "deb", "rpm", "pacman"}, "Invalid package set")
    filenames = {
        "windows-zip": "FluffyTarrot-Windows-x64.zip",
        "appimage": "FluffyTarrot_0.1.1_amd64.AppImage",
        "deb": "FluffyTarrot_0.1.1_amd64.deb",
        "rpm": "FluffyTarrot-0.1.1-1.x86_64.rpm",
        "pacman": "fluffy-tarrot-bin-0.1.1-1-x86_64.pkg.tar.zst",
    }
    expected = {MANIFEST: file_identity(manifest)}
    for p in packages:
        name = p["file"]
        require(name == filenames[p["format"]] and isinstance(p["bytes"], int) and p["bytes"] > 0
                and re.fullmatch(r"[0-9a-f]{64}", p["sha256"]), "Invalid package metadata")
        require(Path(name).name == name and name != MANIFEST and name not in expected,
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
    global OLD
    head = check_source()
    check_provenance()
    expected = candidate_files(candidate)
    no_other_publication()
    before = snapshot()
    require({a["name"] for a in before["assets"]} == set(expected), "Existing release asset set differs")
    OLD = {a["name"]: (a["size"], (a["digest"] or "").removeprefix("sha256:")) for a in before["assets"]}
    require(all(size > 0 and re.fullmatch(r"[0-9a-f]{64}", digest) for size, digest in OLD.values()), "Invalid current asset digests")
    check_assets(before["assets"], OLD)
    backup.mkdir()
    gh("release", "download", TAG, "--repo", REPO, "--dir", backup)
    require({p.name for p in backup.iterdir()} == set(OLD), "Rollback download set mismatch")
    for name, identity in OLD.items():
        require(file_identity(backup / name) == identity, f"Rollback digest mismatch {name}")
    require(snapshot() == before, "Release changed during backup")
    receipt = {"main": head, "source": SOURCE, "build": BUILD, "before": before,
               "candidate": expected, "artifact": ARTIFACT, "artifactDigest": ARTIFACT_DIGEST, "old": OLD}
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
    global OLD
    head = check_source()
    check_provenance()
    no_other_publication()
    receipt = json.loads((backup / "publication-receipt.json").read_text(encoding="utf-8"))
    OLD = {k: tuple(v) for k, v in receipt["old"].items()}
    expected = candidate_files(candidate)
    require(receipt["main"] == head and receipt["source"] == SOURCE and receipt["build"] == BUILD
            and receipt["artifact"] == ARTIFACT and receipt["artifactDigest"] == ARTIFACT_DIGEST and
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
        current_release = api(f"releases/{RELEASE}")
        require({k: current_release.get(k) for k in before["releaseMetadata"]} == before["releaseMetadata"],
                "Release metadata changed")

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
    parser.add_argument("mode", choices=("download", "preflight", "publish"))
    parser.add_argument("candidate", type=Path)
    parser.add_argument("backup", type=Path, nargs="?")
    args = parser.parse_args()
    if args.mode == "download":
        download_candidate(args.candidate)
    else:
        require(args.backup is not None, "Backup directory required")
        (preflight if args.mode == "preflight" else publish)(args.candidate, args.backup)
