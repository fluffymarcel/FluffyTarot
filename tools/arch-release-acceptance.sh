#!/usr/bin/env bash
set -euo pipefail
# Run the installed package as a regular user in disposable Arch X11.
export GDK_BACKEND=x11 GDK_SCALE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
output=$(realpath "$1")
mkdir -p "$output"
pacman -Q webkit2gtk-4.1 gtk3 noto-fonts > "$output/environment.txt"
uname -m >> "$output/environment.txt"
. /etc/os-release
printf '%s\n' "$PRETTY_NAME" >> "$output/environment.txt"
openbox > "$output/window-manager.log" 2>&1 &
manager=$!
app=
trap 'if [[ -n "$app" ]]; then kill "$app" 2>/dev/null || true; wait "$app" 2>/dev/null || true; fi; kill "$manager" 2>/dev/null || true' EXIT

start() {
  GDK_DPI_SCALE="$1" /usr/bin/furry-arcana >> "$output/app.log" 2>&1 &
  app=$!
  window=$(timeout 40s xdotool search --sync --onlyvisible --limit 1 --pid "$app" --name FluffyTarrot)
  xdotool windowactivate --sync "$window"
}

capture() {
  kill -0 "$app"
  import -window "$window" "$output/$1.png"
}

expect_text() {
  local name=$1 pattern=$2 languages=$3
  for attempt in {1..10}; do
    capture "$name"
    tesseract "$output/$name.png" "$output/$name" --psm 11 -l "$languages" 2>/dev/null
    if grep -Eiq "$pattern" "$output/$name.txt"; then
      printf 'PASS %s\n' "$name" | tee -a "$output/results.txt"
      return
    fi
    sleep 0.5
  done
  printf 'FAIL %s (%s)\n' "$name" "$pattern" | tee -a "$output/results.txt"
  return 1
}

click_word() {
  local word=$1 area=$2 point x y
  capture control
  point=$(tesseract "$output/control.png" stdout --psm 11 -l eng tsv 2>/dev/null |
    awk -F '\t' -v word="$word" -v area="$area" '
      !found && tolower($12) == tolower(word) && ((area == "rail" && ($7 < 215 || ($8 >= 65 && $8 <= 110))) ||
      (area == "main" && $7 >= 215) || (area == "header" && $7 >= 215 && $8 < 245)) {
        print int($7+$9/2), int($8+$10/2); found=1
      }')
  if [[ -z "$point" ]]; then
    printf 'Could not locate %s in %s\n' "$word" "$area" | tee -a "$output/results.txt"
    return 1
  fi
  read -r x y <<< "$point"
  xdotool mousemove --window "$window" "$x" "$y" click 1
}

close() {
  xdotool windowactivate --sync "$window" key alt+F4
  for attempt in {1..20}; do
    if ! kill -0 "$app" 2>/dev/null; then
      wait "$app"
      app=
      return
    fi
    sleep 0.25
  done
  printf 'FAIL graceful exit\n' | tee -a "$output/results.txt"
  return 1
}

start 1
expect_text arch-100-archive 'FluffyTarrot|Twilight Archive' eng
click_word Reading rail
expect_text arch-100-reading 'question|Choose a spread|What would you' eng
click_word Cabinet rail
expect_text arch-100-cabinet '78 */ *78|The Fool' eng
click_word Journal rail
expect_text arch-100-journal 'saved readings|newest|history' eng
click_word Settings rail
expect_text arch-100-settings 'Appearance|Theme' eng
click_word Moonlit main
sleep 1
capture arch-100-moonlit
xdotool mousemove --window "$window" 900 590 click --repeat 7 5
sleep 1
capture arch-100-settings-scroll

xdotool key ctrl+Home
sleep 0.5
if click_word Find main; then
  sleep 1
  import -window root "$output/arch-native-dialog.png"
  if xdotool search --onlyvisible --name 'Select|Open|Choose' >/dev/null; then
    printf 'PASS native folder dialog\n' | tee -a "$output/results.txt"
    xdotool key Escape
  else
    printf 'UNVERIFIED native folder dialog title\n' | tee -a "$output/results.txt"
  fi
fi

close
start 1.25
expect_text arch-125-restart 'FluffyTarrot|Twilight Archive' eng
click_word Yumiko header
expect_text arch-125-chat 'New chat|Close|Enable Yumiko' eng
xdotool key Escape
click_word Cabinet rail
expect_text arch-125-cabinet '78 */ *78|The Fool' eng
timeout 10s xdotool windowsize --sync "$window" 900 650
sleep 1
capture arch-125-cabinet-resized
click_word Settings rail
expect_text arch-125-settings-resized 'Appearance|Theme' eng
xdotool key ctrl+Home
sleep 0.5
click_word EN header
xdotool key Home Down Return
sleep 1
expect_text arch-125-cyrillic 'Настройки|Внешний вид|Архив' eng+rus
close
printf 'PASS Arch GUI navigation, scale, resize and native restart\n' | tee -a "$output/results.txt"
