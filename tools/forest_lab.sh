#!/usr/bin/env bash
# Forest Lab: the fixed shot set and bench runs for comparing forest changes.
#   tools/forest_lab.sh EXE OUTDIR [shots|bench|all]
# Shots are repeatable headless frames (compare builds pixel for pixel); bench
# runs fly or walk a route per strip with GPU timing and generation stats.
# Strips: hollins x 0-240, kh_maple x 272-496, jungle x 528-768; meadow gaps
# at x 240-272 and 496-528. Each strip has a hill (z 170), a steep knoll
# (z 430) and a pond (z 620).
set -u
EXE=$1; OUT=$2; WHAT=${3:-all}
mkdir -p "$OUT"
cd "$(dirname "$0")/.."
COMMON=(--world forest_lab --headless --no-hud --size 1600x900 --wait 120 --frames 40 --view 256)

shot() { # name hour args...
    local name=$1 hour=$2; shift 2
    "$EXE" "${COMMON[@]}" --hour "$hour" "$@" --screenshot "$OUT/$name.png" --stats "$OUT/$name.json" >"$OUT/$name.log" 2>&1 \
        || echo "FAILED $name (see $OUT/$name.log)"
}

if [ "$WHAT" = shots ] || [ "$WHAT" = all ]; then
    for s in hollins:120 maple:384 jungle:648; do
        n=${s%%:*}; cx=${s##*:}
        shot "${n}_eye"     11   --ground $((cx - 40)),300 --look 0,2
        shot "${n}_eye2"    11   --ground $((cx + 30)),520 --look 180,2
        shot "${n}_up"      11   --ground "$cx",320 --look 30,55
        shot "${n}_dusk"    18.6 --ground $((cx - 40)),300 --look 0,2
        shot "${n}_glide"   11   --pos "$cx",100,560 --look 0,-25
        shot "${n}_far"     11   --pos "$cx",110,768 --look 0,-8
    done
    shot hollins_edge 11 --ground 256,300 --look 90,4
    shot maple_edge   11 --ground 256,300 --look 270,4
    shot jungle_edge  11 --ground 512,300 --look 270,4
    shot autumn_maple_eye 11 --season autumn --ground 344,300 --look 0,2
fi

if [ "$WHAT" = bench ] || [ "$WHAT" = all ]; then
    for s in hollins:120 maple:384 jungle:648; do
        n=${s%%:*}; cx=${s##*:}
        for r in walk glide; do
            VOXEL_GPU_PROFILE=1 VOXEL_DRAW_KINDS=1 "$EXE" "${COMMON[@]}" --hour 12 --size 2560x1440 --msaa 1 \
                --ground "$cx",320 --look 0,-15 --bench --bench-route "$r" --wait 150 \
                --stats "$OUT/bench_${n}_${r}.json" >"$OUT/bench_${n}_${r}.log" 2>&1 \
                || echo "FAILED bench $n $r"
        done
    done
fi
