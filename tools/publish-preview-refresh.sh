#!/usr/bin/env bash
set -euo pipefail
# Publication is guarded by the protected GitHub Actions environment.
exec python3 "$(dirname "$0")/preview-publication.py" publish "${1:?Candidate required}" "${2:?Rollback required}"
