#!/bin/sh
# The bridge audit (crates/lur_world/src/world/crossing.rs) over every world:
# each world's crossing lines that have a FAULT, its town lines and its
# totals line, from --gazetteer, then a grand total. Each world's full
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
exe=$repo/target/towns2/release/lurelia.exe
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
for d in "$repo"/worlds/*/ townlab; do
  w=$(basename "$d")
  [ "$w" = townlab ] || [ -f "$repo/worlds/$w/chronicle.json" ] || continue
  if [ -n "$WORLDS" ]; then
    case " $WORLDS " in *" $w "*) ;; *) continue ;; esac
  fi
  out=$(timeout 120 ../release/lurelia.exe --world "$w" --gazetteer 2>&1)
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
  printf '%s\n' "$out" | grep -E '^ +crossing .*: FAULT|^ +town .*: street under water' | sed 's/^ *//'
  echo "$total" | sed 's/^ *//'
  n=$(echo "$total" | sed -E 's/^ *crossings: ([0-9]+).*/\1/')
  m=$(echo "$total" | sed -E 's/.*with faults: ([0-9]+).*/\1/')
  all=$((all + n))
  bad=$((bad + m))
  worlds=$((worlds + 1))
done
echo "== all"
echo "$worlds worlds audited: $all crossings, $bad with faults${skipped:+; skipped:$skipped}"
