"""Retouch a finished mesh file that has no animal module behind it.

    python -I tools/faceted/retouch.py SRC.json OUT.json [--eye 1.35] [--smooth 0.3] [--colours 128]
        [--legs 1.6] [--ears-to-head] [--feed=-0.6,0.05] [--name ENTRY]

The cow (2026-12-13), another model's Holstein (refs/cow-import.json) for
cow_female: --legs 1.6 --ears-to-head --feed=-0.6,0.05 --name cow_female, then
project.py refs/cow_sheet.json --add 0.2 recolours it from the user's sheet.

Made for the coyote (2026-12-13): The user took coyote-v3, built by another model
(874 triangles near against our module's 1,596), and asked for larger eyes and
a slightly smoother coat. The source is tools/faceted/refs/coyote-v3.json and
the output library/meshes/coyote.json, made with --eye 1.5 --smooth 0.4 --carry; animals/coyote.py no longer makes the
library file (export.py refuses to overwrite a file it didn't write).

--eye     scales each eye (a small separate piece on the head near EYES) about
          its centre in its own plane, then lays every vertex back on the skull
          at the lift it had, so the larger eye doesn't float or sink.
--smooth  blends each coat face toward the mean of the faces that share an
          edge with it. Dark faces (eyes, nose, tail tip, sum of rgb under
          ACCENT_SUM) neither change nor count as neighbours, so their edges
          stay crisp, and they keep their exact colours.
--colours the palette after smoothing: dark accents exact, k-means on the coat,
          entries that round to the same rgb merged.
--carry   hands the skin round the neck to the neck bone by place, as export.py
          does for a module (export.py `carry`), so a grazing neck opens no gap
          behind it. Runs last. The bones' parents come from the library rig of
          the file's entry. The coyote: --eye 1.5 --smooth 0.4 --carry.
"""
import argparse
import json
import os
import sys

import numpy as np
from scipy.cluster.vq import kmeans2

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))

EYES = [(0.084, 0.825, -0.637), (-0.084, 0.825, -0.637)]  # coyote-v3, metres
ACCENT_SUM = 200  # rgb sum under this is an accent (0-765)


def unit(v):
    return v / max(np.linalg.norm(v), 1e-12)


def components(T):
    """Groups of triangles joined by shared vertices."""
    parent = list(range(T.max() + 1))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a

    for t in T:
        for b in t[1:]:
            parent[find(b)] = find(t[0])
    roots = np.array([find(t[0]) for t in T])
    return [np.where(roots == r)[0] for r in np.unique(roots)]


def ray_tri(o, d, A, B, C):
    """Distances along o + s d to triangles A, B, C (inf where missed)."""
    e1, e2 = B - A, C - A
    p = np.cross(d, e2)
    det = (e1 * p).sum(1)
    ok = np.abs(det) > 1e-12
    inv = np.where(ok, 1 / np.where(ok, det, 1), 0)
    s = o - A
    u = (s * p).sum(1) * inv
    q = np.cross(s, e1)
    v = (q @ d) * inv
    t = (e2 * q).sum(1) * inv
    hit = ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 0)
    return np.where(hit, t, np.inf)


def grow_eyes(head, scale):
    V = np.array(head["v"], float).reshape(-1, 3)
    T = np.array(head["t"]).reshape(-1, 3)
    for comp in components(T):
        c = V[np.unique(T[comp])].mean(0)
        if len(comp) > 16 or min(np.linalg.norm(c - np.array(e)) for e in EYES) > 0.02:
            continue
        idx = np.unique(T[comp])
        rest = np.setdiff1d(np.arange(len(T)), comp)
        A, B, C = V[T[rest, 0]], V[T[rest, 1]], V[T[rest, 2]]
        nrm = unit(sum(np.cross(V[T[k, 1]] - V[T[k, 0]], V[T[k, 2]] - V[T[k, 0]]) for k in comp))
        down = -nrm

        def lift(p):
            return ray_tri(p - down * 0.05, down, A, B, C).min() - 0.05  # height above the skull

        off = {i: lift(V[i]) for i in idx}
        for i in idx:
            r = V[i] - c
            r_in = r - (r @ nrm) * nrm
            p = c + r_in * scale + (r @ nrm) * nrm
            gap = lift(p)
            # back on the skull at the lift the vertex had (a few mm proud)
            V[i] = p + nrm * (max(off[i], 0.002) - gap) if np.isfinite(gap) else p
        print(f"  eye at {np.round(c, 3)}: {len(comp)} tris, x{scale}, lift {min(off.values()) * 1000:.1f}-{max(off.values()) * 1000:.1f} mm")
    head["v"] = [round(float(x), 4) for x in V.ravel()]


def smooth_level(level, pal, amount):
    """Per-face colours after one blend toward edge neighbours."""
    faces, keys = [], []
    for b, p in level.items():
        V = np.array(p["v"]).reshape(-1, 3)
        T = np.array(p["t"]).reshape(-1, 3)
        for k, t in enumerate(T):
            faces.append((b, k, pal[p["c"][k]]))
            keys.append([tuple(np.round(V[i], 4)) for i in t])
    cols = np.array([f[2] for f in faces], float)
    acc = cols.sum(1) < ACCENT_SUM
    edges = {}
    for f, ks in enumerate(keys):
        for a in range(3):
            e = tuple(sorted((ks[a], ks[(a + 1) % 3])))
            edges.setdefault(e, []).append(f)
    nb = [[] for _ in faces]
    for fs in edges.values():
        for f in fs:
            nb[f].extend(g for g in fs if g != f and not acc[g])
    out = cols.copy()
    for f in range(len(faces)):
        if not acc[f] and nb[f]:
            out[f] = (1 - amount) * cols[f] + amount * cols[nb[f]].mean(0)
    return faces, out, acc


def thicken_legs(level, k):
    """Widen each leg about its own centre line: at every vertex the centre is
    the mean of that leg's vertices (both bones) within 3 cm of its height.
    The hoof (the bottom 8 cm) widens half as much, and the top 15 cm, inside
    the body, not at all."""
    for side in ("fl", "fr", "hl", "hr"):
        names = [n for n in (f"leg_{side}", f"leg_{side}_low") if n in level]
        Vs = {n: np.array(level[n]["v"], float).reshape(-1, 3) for n in names}
        allv = np.vstack(list(Vs.values()))
        upper = allv[:, 1].max() - 0.15
        for n, V in Vs.items():
            out = V.copy()
            for i, p in enumerate(V):
                near = allv[np.abs(allv[:, 1] - p[1]) < 0.03]
                c = near.mean(0)
                # full below the belly, fading out where the leg enters the body
                top = float(np.clip((upper - p[1]) / 0.2, 0, 1))
                f = 1 + (k - 1) * (0.5 if p[1] < 0.08 else 1.0) * top
                out[i, 0] = c[0] + (p[0] - c[0]) * f
                out[i, 2] = c[2] + (p[2] - c[2]) * f
            level[n]["v"] = [round(float(x), 4) for x in out.ravel()]


def ears_to_head(level):
    """Ears as part of the head: the bison rig, which the cow takes, has no
    ear bones, and the game drops a part whose bone its rig lacks."""
    h = level["head"]
    for e in ("ear_l", "ear_r"):
        if e not in level:
            continue
        p = level.pop(e)
        n0 = len(h["w"])
        h["v"] += p["v"]
        h["w"] += [0.0] * len(p["w"])  # turn with the head
        h["t"] += [i + n0 for i in p["t"]]
        h["c"] += p["c"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("out")
    ap.add_argument("--eye", type=float, default=1.0)
    ap.add_argument("--smooth", type=float, default=0.0)
    ap.add_argument("--colours", type=int, default=128)
    ap.add_argument("--legs", type=float, default=1.0)
    ap.add_argument("--ears-to-head", action="store_true")
    ap.add_argument("--feed", help="feed_head,feed_crouch written into the file (docs/CREATURES.md)")
    ap.add_argument("--name", help="the library entry the file is for")
    ap.add_argument("--carry", action="store_true", help="turn the skin round the neck with it (export.py carry)")
    a = ap.parse_args()
    d = json.load(open(a.src, encoding="utf-8"))
    if a.feed:
        d["feed_head"], d["feed_crouch"] = (float(x) for x in a.feed.split(","))
    if a.name:
        d["name"] = a.name
    pal = np.array([c[:3] for c in d["colours"]], float)
    for lv in ("near", "far"):
        print(lv)
        if a.eye != 1.0:
            grow_eyes(d[lv]["head"], a.eye)
        if a.legs != 1.0:
            thicken_legs(d[lv], a.legs)
        if a.ears_to_head:
            ears_to_head(d[lv])
    if a.ears_to_head:
        for e in ("ear_l", "ear_r"):
            d["joints"].pop(e, None)
    args = f"--eye {a.eye} --smooth {a.smooth} --colours {a.colours} --legs {a.legs}" + (" --ears-to-head" if a.ears_to_head else "")
    args += (f" --feed {a.feed}" if a.feed else "") + (f" --name {a.name}" if a.name else "")
    args += " --carry" if a.carry else ""
    if a.smooth == 0:
        finish(d, a)
        write(d, a.out, f"tools/faceted/retouch.py {a.src} {args}")
        return
    per = [smooth_level(d[lv], pal, a.smooth) for lv in ("near", "far")]
    allc = np.vstack([o for _, o, _ in per])
    isacc = np.concatenate([acc for _, _, acc in per])
    accents = np.unique(allc[isacc], axis=0)
    coat = allc[~isacc]
    k = min(a.colours - len(accents), len(np.unique(np.round(coat), axis=0)))
    rng = np.random.default_rng(1)
    cpal, clab = kmeans2(coat, coat[rng.choice(len(coat), k, replace=False)], iter=40, minit="matrix", seed=1)
    newpal = np.vstack([accents, cpal])
    lab = np.zeros(len(allc), int)
    lab[isacc] = [int(np.where((accents == c).all(1))[0][0]) for c in allc[isacc]]
    lab[~isacc] = clab + len(accents)
    used = np.unique(lab)
    keys, first, inv = np.unique(np.round(np.clip(newpal[used], 0, 255)).astype(int), axis=0, return_index=True, return_inverse=True)
    remap = -np.ones(len(newpal), int)
    remap[used] = inv.ravel()
    lab = remap[lab]
    d["colours"] = keys.tolist()
    at = 0
    for lv, (faces, _, _) in zip(("near", "far"), per):
        for (b, k, _), c in zip(faces, lab[at:at + len(faces)]):
            d[lv][b]["c"][k] = int(c)
        at += len(faces)
    err = np.abs(allc - keys[lab]).max(1)
    print(f"{len(keys)} colours ({len(accents)} accents exact); worst face {err.max():.1f}/255 off its smoothed colour, mean {err.mean():.2f}")
    finish(d, a)
    write(d, a.out, f"tools/faceted/retouch.py {a.src} {args}")


def rig_parents(entry):
    """Each bone's parent, from the library rig of `entry` or its `like`."""
    for _ in range(4):
        lib = json.load(open(os.path.join(ROOT, "library", "creatures", f"{entry}.json"), encoding="utf-8"))
        if "rig" in lib:
            return {b["name"]: b.get("parent") for b in lib["rig"]["bones"]}
        entry = lib.get("like")
        if not entry:
            break
    raise SystemExit(f"no rig for {entry}")


def finish(d, a):
    """Steps that move faces between parts, after the colours are set."""
    if a.carry:
        sys.path.insert(0, HERE)
        from export import carry_mesh
        carry_mesh(d, rig_parents(d["name"]))


def write(d, out, made):
    sys.path.insert(0, HERE)
    from size import resize
    resize(d)  # the animal's final size (sizes.json)
    d["_generated_by"] = made
    with open(out, "w", encoding="utf-8", newline="") as f:
        json.dump(d, f, separators=(",", ":"))
        f.write("\n")
    print("wrote", out)


if __name__ == "__main__":
    main()
