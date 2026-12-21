#!/bin/sh
# The bridge audit (crates/lur_world/src/world/crossing.rs) over every world:
# each world's crossing lines that have a FAULT, its town lines (water,
# bank ends, streets facing across water, pits at the bank), the audit's
# --validate warnings and its totals line, from --gazetteer, then a grand
# total: crossings, faulty crossings by kind, the town measures summed and
# the warnings. Each world's full
# audit, ok crossings and each fault's numbers included, is written to
# target/towns2/sketch/<world>_crossings.txt.
#
# Runs the exe from a scratch copy of the data in target/towns2/root/,
# because loading a world rewrites its survey.bin and cache/. The copy is
# brought up to date first (only newer files are copied).
#
# Usage: tools/towns/bridges.sh [PLAN]   (PLAN is exported as VG_TOWN_PLAN)
# WORLDS="gannet townlab" limits it to those worlds (all of them takes a
# while: run it in parts where a command may only run for ten minutes).
# Run from the repository root, after
#   cargo build --release --target-dir target/towns2   (from PowerShell)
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

VG_TOWN_SKETCH=$(cygpath -w "$sketch")
export VG_TOWN_SKETCH

cd "$root" || exit 1
all=0
bad=0
worlds=0
skipped=""
ends=0
facing=0
pits=0
warns=0
kinds=""
for d in "$repo"/worlds/*/ townlab; do
  w=$(basename "$d")
  [ "$w" = townlab ] || [ -f "$repo/worlds/$w/chronicle.json" ] || continue
  if [ -n "$WORLDS" ]; then
    case " $WORLDS " in *" $w "*) ;; *) continue ;; esac
  fi
  out=$(timeout 120 "$exe" --world "$w" --gazetteer 2>&1)
  code=$?
  echo "== $w"
  if [ $code -eq 124 ]; then
    echo "(took over two minutes: skipped)"
    skipped="$skipped $w(slow)"
    continue
  fi
  total=$(printf '%s\n' "$out" | grep -E '^ +crossings: [0-9]+' | tail -1)
  if [ -z "$total" ]; then
    echo "(did not load: exit $code)"
    printf '%s\n' "$out" | grep -iE 'error|panic' | head -3
    skipped="$skipped $w(failed)"
    continue
  fi
  printf '%s\n' "$out" | grep -E '^ +crossing .*: FAULT|^ +town .*: street under water|^ +structures? .*under water|^problem: .*bridge audit:' | sed 's/^ *//'
  echo "$total" | sed 's/^ *//'
  # The town measures and warnings, summed over the worlds.
  t=$(printf '%s\n' "$out" | grep -E '^ +town .*: street under water')
  for n in $(printf '%s\n' "$t" | sed -nE 's/.*bank ends ([0-9]+).*/\1/p'); do ends=$((ends + n)); done
  for n in $(printf '%s\n' "$t" | sed -nE 's/.*facing across water ([0-9]+).*/\1/p'); do facing=$((facing + n)); done
  for n in $(printf '%s\n' "$t" | sed -nE 's/.*pits at the bank ([0-9]+).*/\1/p'); do pits=$((pits + n)); done
  warns=$((warns + $(printf '%s\n' "$out" | grep -cE '^problem: .*bridge audit:')))
  # Faulty crossings of each kind, as "kind:n" words to add up at the end.
  kinds="$kinds $(echo "$total" | grep -oE '(town deck|culvert|placed|route span) [0-9]+ \([0-9]+ with faults\)' | sed -E 's/^(town deck|culvert|placed|route span) ([0-9]+) \(([0-9]+).*/\1:\2:\3/; s/ /_/')"
  n=$(echo "$total" | sed -E 's/^ *crossings: ([0-9]+).*/\1/')
  m=$(echo "$total" | sed -E 's/.*with faults: ([0-9]+).*/\1/')
  all=$((all + n))
  bad=$((bad + m))
  worlds=$((worlds + 1))
done
echo "== all"
echo "$worlds worlds audited: $all crossings, $bad with faults${skipped:+; skipped:$skipped}"
for k in town_deck culvert placed route_span; do
  n=0; m=0
  for w in $kinds; do
    case "$w" in "$k":*) n=$((n + $(echo "$w" | cut -d: -f2))); m=$((m + $(echo "$w" | cut -d: -f3))) ;; esac
  done
  [ $n -gt 0 ] && echo "  $(echo $k | tr _ ' '): $n, $m with faults"
done
echo "town measures: $ends street ends at the bank, $facing facing across water, $pits pits at the bank; $warns bridge audit warnings"
