#!/usr/bin/env bash
set -euo pipefail

# Run in a disposable Arch guest or the acceptance container as an unprivileged user.
export GDK_BACKEND=x11 GDK_SCALE=1 GDK_DPI_SCALE=1.25
export WEBKIT_DISABLE_DMABUF_RENDERER=1
output=${1:?Supply a writable screenshot directory}
mkdir -p "$output"
pacman -Q webkit2gtk-4.1 gtk3
/usr/bin/furry-arcana >"$output/app.log" 2>&1 &
app=$!
trap 'kill "$app" 2>/dev/null || true; wait "$app" 2>/dev/null || true' EXIT
window=$(timeout 35s xdotool search --sync --onlyvisible --limit 1 --pid "$app" --name FluffyTarrot)
sleep 4
kill -0 "$app"
import -window "$window" "$output/archive.png"
xdotool windowfocus "$window" mousemove --window "$window" 80 220 click 1
sleep 2
kill -0 "$app"
import -window "$window" "$output/reading.png"
timeout 8s xdotool windowsize --sync "$window" 900 650
sleep 1
kill -0 "$app"
import -window "$window" "$output/reading-900x650.png"
xdotool mousemove --window "$window" 359 93 click 1
sleep 2
kill -0 "$app"
import -window "$window" "$output/cabinet-900x650.png"
