#!/bin/sh
# The town measures for the worlds the towns plan is judged on: each town
# event's --gazetteer line (which ends with its metrics), and a sketch and
# metrics file per town in target/towns2/sketch/.
#
# Runs the exe from a scratch copy of the data in target/towns2/root/,
# because loading a world rewrites its survey.bin and cache/. The copy is
# brought up to date first (only newer files are copied).
#
# Usage: tools/towns/bench.sh [PLAN]   (PLAN is exported as VG_TOWN_PLAN)
# WORLDS="gannet townlab" runs those worlds instead of the four below.
# Plan 2 towns also print their `exits` lines (town/exits.rs): what each
# road out leads to, and a line for each fault.
# Run from the repository root, after
#   cargo build --release --target-dir target/towns2   (from PowerShell)
set -e
repo=$(pwd)
root=$repo/target/towns2/root
# EXE=path runs another build (a reference exe) instead.
exe=${EXE:-$repo/target/towns2/release/lurelia.exe}
sketch=$repo/target/towns2/sketch
[ -x "$exe" ] || { echo "no $exe: build it first" >&2; exit 1; }
[ -n "$1" ] && export VG_TOWN_PLAN="$1"

mkdir -p "$root/local/worlds" "$sketch"
cp -ru worlds library "$root/"
cp -ru local/worlds/townlab "$root/local/worlds/"

# The exe is a Windows program: give it a Windows path.
VG_TOWN_SKETCH=$(cygpath -w "$sketch")
export VG_TOWN_SKETCH

cd "$root"
for w in ${WORLDS:-bonebight gannet saurischia townlab}; do
  echo "== $w"
  out=$("$exe" --world "$w" --gazetteer 2>&1) || true
  printf '%s\n' "$out" | grep -E '^ +-?[0-9]+ +town +[0-9]+ ms' || echo "(no town lines)"
  printf '%s\n' "$out" | grep -E '^ +exits? ' | sed 's/^ *//' || true
done
