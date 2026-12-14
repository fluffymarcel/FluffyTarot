#!/usr/bin/env bash
set -euo pipefail

candidate=$(realpath "${1:?Candidate directory required}")
previous=$(realpath "${2:?Previous assets and metadata required}")
tag=v0.1.1
original_tag=fd2ab42f71f31ecacc57bc5d428d4e25ca25bd5d
release_id=477117859
repo="${GITHUB_REPOSITORY:?}"
commit="${GITHUB_SHA:?}"
[[ "$repo" == fluffymarcel/FluffyTarot ]]
[[ "${GITHUB_REF:?}" == refs/heads/main ]]
[[ "$(git rev-parse HEAD)" == "$commit" ]]
[[ "$(git ls-remote origin refs/heads/main | cut -f1)" == "$commit" ]]
[[ "$(git ls-remote origin "refs/tags/$tag" | cut -f1)" == "$original_tag" ]]

file=FluffyTarrot-Windows-x64.zip
manifest=FluffyTarrot-release-manifest.json
[[ "$(jq -er '.sourceCommit' "$candidate/$manifest")" == "$commit" ]]
[[ "$(jq -er '.version' "$candidate/$manifest")" == 0.1.1 ]]
[[ "$(jq -er '.packages[0].file' "$candidate/$manifest")" == "$file" ]]
[[ "$(jq -er '.packages[0].bytes' "$candidate/$manifest")" == "$(stat -c%s "$candidate/$file")" ]]
(cd "$candidate"; printf '%s  %s\n' "$(jq -er '.packages[0].sha256' "$manifest")" "$file" | sha256sum --check)

assets="repos/$repo/releases/$release_id/assets"
gh api "repos/$repo/releases/tags/$tag" | jq -e \
  --argjson id "$release_id" '.id == $id and .draft == false and .prerelease == false and .immutable != true'
current=$(gh api "$assets")
stage=$(mktemp -d)
stage_started=false
notes_started=false
tag_started=false
declare -A old_ids new_ids expected_digests

cleanup() {
  local result=$? asset id original live
  trap - EXIT
  set +e
  if ((result != 0)) && "$stage_started"; then
    if ! "$tag_started" || [[ "$(git ls-remote origin "refs/tags/$tag" | cut -f1)" == "$original_tag" ]]; then
      for asset in "$file" "$manifest"; do
        live=$(gh api "$assets")
        id=$(jq -r --arg name "$asset.refresh" --arg digest "${expected_digests[$asset]}"           --arg id "${new_ids[$asset]:-}" '.[] | select((.name == $name and .digest == $digest) or (.id | tostring) == $id) | .id' <<< "$live")
        original=$(jq -r --argjson id "${old_ids[$asset]}" '.[] | select(.id == $id) | .name' <<< "$live")
        if [[ -n "$id" ]]; then gh api --method DELETE "repos/$repo/releases/assets/$id" --silent; fi
        if [[ "$original" == "$asset.rollback" ]]; then
          gh api --method PATCH "repos/$repo/releases/assets/${old_ids[$asset]}" -f name="$asset" --silent
        fi
      done
      if "$notes_started"; then gh release edit "$tag" --notes-file "$stage/original-notes.md" --repo "$repo"; fi
    else
      echo "::error::Tag update may have succeeded. The original assets are retained in this run's backup."
    fi
  fi
  rm -f -- "$stage/$file.refresh" "$stage/$manifest.refresh" "$stage/notes.md" "$stage/original-notes.md"
  rmdir -- "$stage"
  exit "$result"
}
trap cleanup EXIT
jq -er '.notes' "$candidate/$manifest" > "$stage/notes.md"
jq -jr '.body // ""' "$previous/release-before.json" > "$stage/original-notes.md"

# Verify the approved backups against the current assets before staging any upload.
for asset in "$file" "$manifest"; do
  old_ids[$asset]=$(jq -er --arg name "$asset" '.assets[] | select(.name == $name) | .id' "$previous/release-before.json")
  old_digest="sha256:$(sha256sum "$previous/$asset" | cut -d' ' -f1)"
  jq -e --argjson id "${old_ids[$asset]}" --arg name "$asset" --arg digest "$old_digest" \
    'any(.[]; .id == $id and .name == $name and .digest == $digest)' <<< "$current"
  jq -e --arg name "$asset" 'all(.[]; .name != ($name + ".refresh") and .name != ($name + ".rollback"))' <<< "$current"
  cp "$candidate/$asset" "$stage/$asset.refresh"
  expected_digests[$asset]="sha256:$(sha256sum "$candidate/$asset" | cut -d' ' -f1)"
done

# Stage and hash-check both objects before changing the tag or either public filename.
stage_started=true
gh release upload "$tag" "$stage/$file.refresh" "$stage/$manifest.refresh" --repo "$repo"
staged=$(gh api "$assets")
for asset in "$file" "$manifest"; do
  new_ids[$asset]=$(jq -er --arg name "$asset.refresh" --arg digest "${expected_digests[$asset]}" \
    '.[] | select(.name == $name and .digest == $digest) | .id' <<< "$staged")
done

for asset in "$file" "$manifest"; do
  gh api --method PATCH "repos/$repo/releases/assets/${old_ids[$asset]}" -f name="$asset.rollback" --silent
  gh api --method PATCH "repos/$repo/releases/assets/${new_ids[$asset]}" -f name="$asset" --silent
done
published=$(gh api "$assets")
for asset in "$file" "$manifest"; do
  jq -e --arg name "$asset" --arg digest "${expected_digests[$asset]}" \
    'any(.[]; .name == $name and .digest == $digest)' <<< "$published"
done
notes_started=true
gh release edit "$tag" --notes-file "$stage/notes.md" --repo "$repo"

[[ "$(git ls-remote origin refs/heads/main | cut -f1)" == "$commit" ]]
git -c user.name='FluffyTarrot release automation' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
  tag -a -f "$tag" "$commit" -m 'FluffyTarrot 0.1.1 Preview Windows refresh'
# The lease makes this a one-time update of the single approved tag. No branch ref is pushed.
tag_started=true
git push --force-with-lease="refs/tags/$tag:$original_tag" origin "refs/tags/$tag:refs/tags/$tag"
[[ "$(git ls-remote origin "refs/tags/$tag^{}" | cut -f1)" == "$commit" ]]
for asset in "$file" "$manifest"; do
  gh api --method DELETE "repos/$repo/releases/assets/${old_ids[$asset]}" --silent
done
