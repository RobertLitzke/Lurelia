"""Sculpt the natural rock arches that stand over a kart road.

    python -I tools/course/natural_arches.py          # write library/structures/road_arch_*.json
    python -I tools/course/natural_arches.py --check  # only print how much room each leaves

The `arch` line of a .track file makes a plain built arch. These are worn
sandstone instead: a fin of rock with a hole through it, its edges rounded,
its beds standing proud or cut back, its legs unequal, no two parts alike.
Each is a solid worked out voxel by voxel and written as boxes. The road runs
along local Z, so a track places one over its centreline turned across it:

    structure road_arch_broad along 150 right 0 90
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parent.parent.parent
VOX = 4  # voxels a metre


def noise(shape, scale, seed):
    """Smooth noise over a grid, -1 to 1, its features `scale` voxels (x, y, z) across."""
    rng = np.random.default_rng(seed)
    n = [int(np.ceil(s / k)) + 2 for s, k in zip(shape, scale)]
    g = rng.uniform(-1.0, 1.0, n)
    for axis, (s, k) in enumerate(zip(shape, scale)):
        p = np.arange(s) / k
        i = p.astype(int)
        t = p - i
        t = t * t * (3 - 2 * t)
        t = t.reshape([-1 if a == axis else 1 for a in range(3)])
        g = np.take(g, i, axis) * (1 - t) + np.take(g, i + 1, axis) * t
    return g


def smin(a, b, k):
    """The lesser of two distances, the edge between them rounded over k."""
    h = np.clip(0.5 + 0.5 * (b - a) / k, 0.0, 1.0)
    return b * (1 - h) + a * h - k * h * (1 - h)


def sculpt(d):
    """(solid, material index) for an arch: 0 rock, 1 varnish, 2 pale."""
    W, H, D = (int(v * VOX) for v in d["size"])
    X, Y, Z = np.meshgrid(*((np.arange(n) + 0.5) / VOX for n in (W, H, D)), indexing="ij")
    X = X - W / VOX / 2
    Z = Z - D / VOX / 2
    n1 = noise((W, H, D), (22, 16, 20), d["seed"])
    n2 = noise((W, H, D), (8, 6, 8), d["seed"] + 1)
    # The outline: the skyline over the arch and the worn opening under it.
    sky = np.interp(X, *zip(*d["skyline"]))
    line = sky[:, 0, 0]
    line = np.convolve(np.pad(line, 12, mode="edge"), np.ones(25) / 25.0, mode="same")[12:-12]
    sky = line.reshape(-1, 1, 1)
    cx, half, high, lean = d["opening"]
    u = (X - cx - lean * (Y / high)) / half
    hole = (np.abs(u) ** 2.3 + (np.maximum(Y, 0.0) / high) ** 2.1) ** (1 / 2.2)
    out_of_hole = (hole - 1.0) * min(half, high)
    # How thick it is: thinner toward the top, the spine wandering along it,
    # hard beds standing out and soft ones worn back.
    beds = Y + 0.5 * n1 + 0.05 * X
    ledge = np.interp(beds % 5.2, [0, 0.5, 1.6, 2.0, 3.9, 4.3, 5.2], [-0.5, -0.5, 0.25, 0.25, -0.05, 0.3, -0.5])
    spine = 0.7 * np.sin(X / 9.0 + d["seed"]) + 0.12 * X * d["skew"]
    foot = 1.3 * np.exp(-Y / 1.8)
    thick = d["depth"] / 2 * (1.0 - 0.32 * Y / d["size"][1]) + ledge + foot
    f = smin(sky - Y, thick - np.abs(Z - spine), 3.2)
    f = smin(f, out_of_hole, 1.8)
    ends = d["size"][0] / 2 - 1.2 - np.abs(X) + 0.5 * foot
    f = smin(f, ends, 3.0)
    f = f + 0.75 * n1 + 0.22 * n2
    # Nothing over the road, whatever the noise says.
    solid = (f > 0) & ~((np.abs(X) < d["clear"]) & (Y < 6.5))
    # Loose crumbs the noise leaves hanging: keep what stands on the ground.
    grown = np.zeros_like(solid)
    grown[:, 0] = solid[:, 0]
    while True:
        g = grown.copy()
        for a in range(3):
            s = [slice(None)] * 3
            t = [slice(None)] * 3
            s[a], t[a] = slice(1, None), slice(None, -1)
            g[tuple(s)] |= grown[tuple(t)]
            g[tuple(t)] |= grown[tuple(s)]
        g &= solid
        if (g == grown).all():
            break
        grown = g
    solid = grown
    # Bands of the beds, and dark varnish run down the faces from the top.
    mat = np.zeros(solid.shape, np.int8)
    band = (beds + 1.1 * n1) % 10.4
    mat[(band > 7.2) & (band < 8.1)] = 2
    mat[(band > 2.1) & (band < 2.6)] = 1
    streak = noise((W, H, D), (5, 60, 9), d["seed"] + 2) + 0.35 * (Y / d["size"][1])
    mat[(streak > d["streaks"]) & (mat == 0)] = 1
    # Out of sight, it is all one rock, which makes for fewer boxes.
    deep = solid.copy()
    for _ in range(2):
        e = deep.copy()
        for a in range(3):
            e &= np.roll(deep, 1, a) & np.roll(deep, -1, a)
        e[:, 0] = deep[:, 0] & e[:, 1]
        deep = e
    mat[deep] = 0
    return solid, mat


def boxes(solid, mat):
    """The solid as boxes, each grown along x, then y, then z."""
    left = np.where(solid, mat, -1).astype(np.int8)
    out = []
    W, H, D = left.shape
    for y in range(H):
        for z in range(D):
            x = 0
            while x < W:
                m = left[x, y, z]
                if m < 0:
                    x += 1
                    continue
                x1 = x
                while x1 < W and left[x1, y, z] == m:
                    x1 += 1
                y1 = y + 1
                while y1 < H and (left[x:x1, y1, z] == m).all():
                    y1 += 1
                z1 = z + 1
                while z1 < D and (left[x:x1, y:y1, z1] == m).all():
                    z1 += 1
                left[x:x1, y:y1, z:z1] = -1
                out.append(((x, y, z), (x1, y1, z1), m))
                x = x1
    return out


# Metres throughout. skyline: (x across, height) points; opening: its middle,
# half its width at the ground, its height, and how far its top leans; clear:
# what must stay open either side of the middle of the road; streaks: how
# little varnish it has (dark patches on pale rock look like a cow's).
ARCHES = {
    "road_arch_broad": {
        "size": (50, 25, 15), "depth": 9.0, "streaks": 0.62, "seed": 11, "skew": 0.35, "clear": 10.75,
        "skyline": [(-25, 9), (-21, 14), (-17, 19.5), (-10, 22.5), (-3, 21.5), (4, 19.0), (11, 18.5), (16, 15.5), (20, 13), (25, 6)],
        "opening": (0.3, 12.6, 13.2, 1.2),
        "slots": {"rock": "wingate_sandstone", "varnish": "kayenta_ledges", "pale": "navajo_sandstone"},
        "notes": "A broad natural arch of red sandstone to stand over a kart road: a fin 50 m long and 22 m high at its heavier shoulder, worn through by an opening about 24 m wide and 13 m high, its beds standing proud or cut back and its faces streaked with desert varnish.",
    },
    "road_arch_slender": {
        "size": (54, 24, 14), "depth": 6.6, "streaks": 1.1, "seed": 29, "skew": -0.4, "clear": 10.5,
        "skyline": [(-27, 5), (-22, 8.5), (-17, 12), (-11, 14.8), (-4, 16.6), (3, 17.4), (9, 18.0), (14, 20.0), (19, 21.5), (23, 18), (27, 9)],
        "opening": (-1.2, 13.4, 13.6, 1.8),
        "slots": {"rock": "navajo_sandstone", "varnish": "kayenta_ledges", "pale": "navajo_white"},
        "notes": "A slender natural arch of pale sandstone to stand over a kart road: a lean span 3 to 4 m thick springs from a low foot, over an opening about 26 m wide and 13 m high, into the butte at its other end, 21 m high.",
    },
}
MATS = ("rock", "varnish", "pale")


def main():
    check = "--check" in sys.argv
    for name, d in ARCHES.items():
        solid, mat = sculpt(d)
        W, H, D = solid.shape
        side = solid.any(2)
        mid = W // 2
        for y in (0, 1, 2, 4, 6, 8, 10, 12):
            row = side[:, y * VOX]
            left = mid - max(np.where(row[:mid])[0], default=0) - 1
            right = min(np.where(row[mid:])[0], default=W - mid)
            print(f"{name} {y:>2} m up: open {left / VOX:.1f} left, {right / VOX:.1f} right" + (" (rock over the middle)" if row[mid] else ""))
        col = np.where(side[mid])[0]
        print(f"{name}: the span over the middle runs from {col.min() / VOX:.1f} to {(col.max() + 1) / VOX:.1f} m up")
        made = boxes(solid, mat)
        print(f"{name}: {len(made)} boxes")
        if check:
            continue
        entry = {
            "name": name,
            "version": 1,
            "introduced_by": "vermilion",
            "notes": d["notes"] + " The road runs along local Z.",
            "_generated_by": "tools/course/natural_arches.py",
            "size": [W, H, D],
            "anchor": [W // 2, 0, D // 2],
            "foundation": 8,
            "level": False,
            "decays": False,
            "tags": ["natural", "arch", "landmark"],
            "slots": d["slots"],
            "ops": [{"op": "box", "from": [int(v) for v in a], "to": [int(v) for v in b], "mat": MATS[m], "part": "stone"} for a, b, m in made],
        }
        (ROOT / "library" / "structures" / f"{name}.json").write_text(json.dumps(entry), encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
