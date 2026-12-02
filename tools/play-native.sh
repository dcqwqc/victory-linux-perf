#!/usr/bin/env bash
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd)
if [[ $# -gt 0 && ( "$1" == --help || "$1" == -h ) ]]; then
  printf '%s\n' 'Usage: tools/play-native.sh [--rdna2-8gb] [VAR=value ...]' 'Opt-in contextual native keyboard/mouse profile. Existing defaults remain unchanged.'
  exit 0
fi
preset=()
if [[ $# -gt 0 && "$1" == --rdna2-8gb ]]; then
  mapfile -t preset < "$root/config/native-rdna2-8gb.txt"
  shift
fi
keys="$root/config/native-keys.contextual.txt"
win_keys=$(python3 -c 'import sys; print("Z:" + sys.argv[1].replace("/", chr(92)))' "$keys")
exec "$root/play.sh" VICTORY_NATIVE_INPUT=1 VICTORY_KBM_PC=0 VICTORY_EXCLUSIVE_KEYS=1 VICTORY_ONE_PAD=1 VICTORY_PAD_FOCUS=1 VICTORY_KEYBOARD_EVENTS=1 VICTORY_PROMPTS=auto "VICTORY_NATIVE_KEYS=$win_keys" "${preset[@]}" "$@"
