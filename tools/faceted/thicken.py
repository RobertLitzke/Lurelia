"""Give a bird's spread wings some depth: `thicken` on a mesh file as it is written.

The traced wings are a few millimetres deep and vanished edge-on. Each wing vertex is moved
away from the wing's own middle (halfway to the skin straight across from it), so the outline
from above, the joints, the weights and the triangle count stay as they were, and the edges,
which have no depth, stay sharp. The depth aimed for is a share of the chord: INNER half way
along the arm, TIP half way along the hand, running from one to the other.

export.py calls it before `resize`. The file records that it has been done (`wing_depth`), so
a file read back in is not thickened twice; the game ignores the key. On the library:

    python -I tools/faceted/thicken.py NAME [NAME ...]   (or --all)
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
MESHES = os.path.join(HERE, "..", "..", "library", "meshes")
INNER, TIP = 0.17, 0.11  # depth over chord
MOST = 4.5  # no wing is made more than this many times as deep


def is_bird(d):
    """Feathered wings with an arm and a hand: no bats, rays, insects or pterosaurs."""
    return "wing_l_tip" in d["joints"] and bool(d.get("folded")) and "bat" not in d["name"].split("_")


def _arr(p):
    return np.array(p["v"], float).reshape(-1, 3), np.array(p["t"], int).reshape(-1, 3)


def _across(P, tris, up):
    """For each point, how far along +-up the wing's skin lies from it: (lowest, highest)."""
    a, e1, e2 = tris[:, 0], tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0]
    h = np.cross(up, e2)
    det = (e1 * h).sum(1)
    ok = np.abs(det) > 1e-14
    a, e1, e2, h, inv = a[ok], e1[ok], e2[ok], h[ok], 1.0 / det[ok]
    out = np.zeros((len(P), 2))
    for i, p in enumerate(P):
        s = p - a
        u = (s * h).sum(1) * inv
        q = np.cross(s, e1)
        v = (q @ up) * inv
        t = (e2 * q).sum(1) * inv
        hit = t[(u > -1e-6) & (v > -1e-6) & (u + v < 1 + 1e-6)]
        if len(hit):
            out[i] = min(hit.min(), 0.0), max(hit.max(), 0.0)
    return out


def _depth(tris, up, chord, x0):
    """Depth and chord of the wing's section at span x0."""
    pts = []
    for tr in tris:
        for i in range(3):
            p, r = tr[i], tr[(i + 1) % 3]
            if (p[0] - x0) * (r[0] - x0) < 0:
                pts.append(p + (r - p) * (x0 - p[0]) / (r[0] - p[0]))
    if len(pts) < 3:
        return None
    pts = np.array(pts)
    lo_hi = _across(pts, tris, up)
    return float(np.ptp(lo_hi, axis=1).max()), float(np.ptp(pts @ chord))


def thicken(d):
    """Deepen the spread wings of mesh file `d` in place; anything but a bird is left alone."""
    if d.get("wing_depth") or not is_bird(d):
        return d
    for level in ("near", "far"):
        parts = d[level]
        for side in ("l", "r"):
            names = [b for b in (f"wing_{side}", f"wing_{side}_tip") if b in parts]
            if len(names) < 2:
                continue
            arm, hand = (_arr(parts[b]) for b in names)
            tris = np.vstack([arm[0][arm[1]], hand[0][hand[1]]])
            # the wing's plane, from its faces' normals
            n = np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0])
            n[n[:, 1] < 0] *= -1
            up = n.sum(0) / np.linalg.norm(n.sum(0))
            chord = np.cross([1.0, 0.0, 0.0], up)
            chord /= np.linalg.norm(chord)
            shoulder, wrist = (abs(d["joints"][b][0]) for b in names)
            end = np.abs(hand[0][:, 0]).max()
            sgn = -1.0 if side == "l" else 1.0
            at, k = [], []
            for x, want in (((shoulder + wrist) / 2, INNER), ((wrist + end) / 2, TIP)):
                s = _depth(tris, up, chord, sgn * x)
                if s and s[0] > 1e-6:
                    at.append(x)
                    k.append(float(np.clip(want * s[1] / s[0], 1.0, MOST)))
            if not k:
                continue
            for b, (V, _) in zip(names, (arm, hand)):
                span = _across(V, tris, up)
                f = np.interp(np.abs(V[:, 0]), at, k)
                # from the middle of the wing there: up by as much more as it stands off it
                off = -(span[:, 0] + span[:, 1]) / 2
                V = V + (off * (f - 1.0))[:, None] * up
                parts[b]["v"] = [round(float(x), 4) for x in V.ravel()]
    d["wing_depth"] = [INNER, TIP]
    return d


def main(names):
    if names == ["--all"]:
        names = sorted(f[:-5] for f in os.listdir(MESHES) if f.endswith(".json"))
    for n in names:
        path = os.path.join(MESHES, f"{n}.json")
        d = json.load(open(path, encoding="utf-8"))
        if d.get("wing_depth") or not is_bird(d):
            continue
        thicken(d)
        with open(path, "w", encoding="utf-8", newline="\n") as f:
            json.dump(d, f, separators=(",", ":"))
            f.write("\n")
        print("wings deepened:", n)


if __name__ == "__main__":
    main(sys.argv[1:])
