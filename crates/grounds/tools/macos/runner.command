#!/bin/bash
# Runs queued grounds and click requests from Terminal, with Terminal's Accessibility and
# Screen Recording permissions, for a program that lacks them (see README.md). Only those two
# programs; nothing else is run. Start it with `open -a Terminal runner.command`; stop it with
# `touch "$GROUNDS_QUEUE/stop"`. It also stops after 30 idle minutes.
HERE="$(cd "$(dirname "$0")" && pwd)"
ROOT="$(cd "$HERE/../../../.." && pwd)"
Q="${GROUNDS_QUEUE:-$HOME/.cache/grounds-queue}"
mkdir -p "$Q" || exit 1
rm -f "$Q/stop"
cd "$ROOT" || exit 1
echo "grounds runner, pid $$, queue $Q; stop: touch \"$Q/stop\""
idle=0
while [ ! -e "$Q/stop" ] && [ $idle -lt 6000 ]; do
  found=0
  for req in "$Q"/*.req; do
    [ -e "$req" ] || continue
    found=1
    id=$(basename "$req" .req)
    args=()
    while IFS= read -r line; do args+=("$line"); done < "$req"
    rm -f "$req"
    tool="${args[0]}"
    rest=("${args[@]:1}")
    case "$tool" in
      grounds) prog="$ROOT/target/release/grounds" ;;
      click) prog="$HERE/click" ;;
      *)
        echo "refused: $tool" > "$Q/$id.out"
        echo 126 > "$Q/$id.rc.tmp" && mv "$Q/$id.rc.tmp" "$Q/$id.rc"
        continue
        ;;
    esac
    echo "$(date +%H:%M:%S) $id: $tool ${rest[*]}"
    "$prog" "${rest[@]}" > "$Q/$id.out" 2>&1
    echo $? > "$Q/$id.rc.tmp" && mv "$Q/$id.rc.tmp" "$Q/$id.rc"
  done
  if [ $found = 0 ]; then sleep 0.3; idle=$((idle + 1)); else idle=0; fi
done
echo "runner stopped"
