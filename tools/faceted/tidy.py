"""Faceting v2's steps on an exported mesh file (2026-12-17, chosen from the
variant sheets in shots/faceted/variants; export.py runs them unless --legacy):

  mirror_limbs  each left part (leg_l, leg_fl, ear_l, wing_l...) is the right one mirrored,
                so the two sides match vertex for vertex
  drop_hidden   faces never seen in the poses posed.py draws (rest, stride, grazing, alert;
                a bird's rest, glide and strokes) are removed: buried caps and the ends of
                overlapping shells. A pose not tried (lying down) could show a hole.
  far_budget    a far part over 0.75 of its near part is cut down by edge collapse (QEM),
                its open edges and the points it shares with other parts kept
"""
import math

import numpy as np

import posed


def part_arrays(p):
    return np.array(p["v"], float).reshape(-1, 3), np.array(p["t"], int).reshape(-1, 3)


def set_part(p, V, T, W, C):
    used = np.unique(T)
    remap = -np.ones(len(V), int)
    remap[used] = np.arange(len(used))
    p["v"] = [round(float(x), 4) for x in V[used].ravel()]
    p["w"] = [round(float(x), 3) for x in np.asarray(W)[used]]
    p["t"] = [int(x) for x in remap[T].ravel()]
    p["c"] = [int(x) for x in C]


def mirror_name(b):
    for a, z in (("_l", "_r"), ("_fl", "_fr"), ("_hl", "_hr")):
        for x, y in ((a, z), (z, a)):
            if b.endswith(x):
                return b[: -len(x)] + y
            if x + "_" in b:
                return b.replace(x + "_", y + "_")
    return None


# 1. symmetry: each left part replaced by its right twin mirrored
def mirror_limbs(data):
    report = []
    for lv in ("near", "far"):
        for b in list(data[lv]):
            m = mirror_name(b)
            if m is None or m not in data[lv]:
                continue
            jx = data["joints"].get(b, [0])[0]
            if jx >= 0:  # keep the +x (right) side, rebuild the left
                continue
            src = data[lv][m]
            V, T = part_arrays(src)
            V = V * np.array([-1.0, 1, 1])
            T = T[:, [0, 2, 1]]
            if lv == "near":
                report.append(f"{b} {len(data[lv][b]['c'])}->{len(src['c'])}")
            set_part(data[lv][b], V, T, src["w"], src["c"])
    return report


# 3. hidden faces
def fib_dirs(n):
    i = np.arange(n) + 0.5
    phi = np.arccos(1 - 2 * i / n)
    th = math.pi * (1 + 5 ** 0.5) * i
    return np.stack([np.cos(th) * np.sin(phi), np.cos(phi), np.sin(th) * np.sin(phi)], 1)


def occluded(O, D, tri):
    """True where the ray O + tD (t > 0) hits any triangle in tri (n,3,3)."""
    hit = np.zeros(len(O), bool)
    A, e1, e2 = tri[:, 0], tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    for s in range(0, len(O), 512):
        o, d = O[s:s + 512, None], D[s:s + 512, None]
        p = np.cross(d, e2[None])
        det = (e1[None] * p).sum(-1)
        ok = np.abs(det) > 1e-12
        inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
        tv = o - A[None]
        u = (tv * p).sum(-1) * inv
        qv = np.cross(tv, e1[None])
        v = (d * qv).sum(-1) * inv
        t = (e2[None] * qv).sum(-1) * inv
        h = ok & (u >= 0) & (v >= 0) & (u + v <= 1) & (t > 1e-5)
        hit[s:s + 512] = h.any(1)
    return hit


def visible(V, T, dirs):
    P = V[T]
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    ln = np.linalg.norm(n, axis=1, keepdims=True)
    n = n / np.maximum(ln, 1e-12)
    seen = np.zeros(len(T), bool)
    samples = [np.array([1, 1, 1]) / 3, np.array([0.6, 0.2, 0.2]), np.array([0.2, 0.6, 0.2]), np.array([0.2, 0.2, 0.6])]
    for bw in samples:
        pts = (P * bw[None, :, None]).sum(1) + n * 1e-3
        for d in dirs:
            todo = np.where(~seen & ((n @ d) > 0.02))[0]
            if not len(todo):
                continue
            O = pts[todo]
            D = np.repeat(d[None], len(todo), 0)
            seen[todo[~occluded(O, D, P)]] = True
    return seen


def poses_for(data, parents, rig=None):
    """The poses posed.py draws, as (label, pose). A bird: rest and the spread-wing
    flight poses (a folding pose swaps parts for their folded twins)."""
    rig = dict(rig or {}, **{k: data[k] for k in ("feed_head", "feed_crouch", "fly_neck", "fly_tip", "fly_head") if k in data})
    if any(b.startswith("wing_") for b in data["joints"]):
        return [(lb, posed.bird_pose(data, rig, *a)) for lb, *a in posed.BIRD_POSES if a[0] in (None, 0.0)]
    out = []
    for label, pose in posed.POSES:
        pose = dict(pose)
        if label.startswith("grazing"):
            if "neck" not in parents:
                pose.pop("neck", None)
                pose["head"] = (-1.1, 0, 0)
            if rig.get("feed_head") is not None:
                pose["head"] = (-rig["feed_head"], 0, 0)
            posed.crouch(data, pose, rig.get("feed_crouch") or 0.0)
        elif "neck" not in parents and "neck" in pose:
            n, h = pose.pop("neck"), pose.get("head", (0, 0, 0))
            pose["head"] = tuple(a + b for a, b in zip(n, h))
        out.append((label, pose))
    return out


def drop_hidden(data, parents, rig=None):
    dirs = fib_dirs(40)
    dirs = np.vstack([dirs, dirs * np.array([-1.0, 1, 1])])  # mirrored, so the two sides are tested alike
    report = []
    for lv in ("near", "far"):
        names = list(data[lv])
        sizes = [len(data[lv][b]["c"]) for b in names]
        seen = np.zeros(sum(sizes), bool)
        for _, pose in poses_for(data, parents, rig):
            V, T, _ = posed.pose_mesh(data, lv, pose, parents)
            seen |= visible(V[:], T[:len(seen)], dirs)  # folded twins (after the parts) left out
        at = 0
        drop = 0
        for b, s in zip(names, sizes):
            keep = seen[at:at + s]
            at += s
            p = data[lv][b]
            V, T = part_arrays(p)
            drop += int((~keep).sum())
            set_part(p, V, T[keep], p["w"], np.array(p["c"])[keep])
        report.append(f"{lv} -{drop}")
    return report


# 4. far budget: QEM edge collapse, open edges and shared seam points locked
def qem(V, T, W, C, target, locked):
    V = V.copy()
    T = [list(t) for t in T]
    C = list(C)
    alive = [True] * len(T)

    def quad(t):
        a, b, c = V[t[0]], V[t[1]], V[t[2]]
        n = np.cross(b - a, c - a)
        ln = np.linalg.norm(n)
        if ln < 1e-12:
            return np.zeros((4, 4))
        n = n / ln
        p = np.append(n, -n @ a)
        return np.outer(p, p) * ln

    while sum(alive) > target:
        Q = [np.zeros((4, 4)) for _ in V]
        edges = {}
        for ti, t in enumerate(T):
            if not alive[ti]:
                continue
            q = quad(t)
            for v in t:
                Q[v] += q
            for x, y in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
                e = (min(x, y), max(x, y))
                edges[e] = edges.get(e, 0) + 1
        best = None
        for (x, y), cnt in edges.items():
            if cnt != 2:
                continue
            for keep, gone in ((x, y), (y, x)):
                if gone in locked:
                    continue
                h = np.append(V[keep], 1.0)
                cost = h @ (Q[x] + Q[y]) @ h
                if best is None or cost < best[0]:
                    # refuse a collapse that flips a face
                    bad = False
                    for ti, t in enumerate(T):
                        if alive[ti] and gone in t and keep not in t:
                            a, b, c = (V[keep] if v == gone else V[v] for v in t)
                            n0 = np.cross(V[t[1]] - V[t[0]], V[t[2]] - V[t[0]])
                            n1 = np.cross(b - a, c - a)
                            if n0 @ n1 <= 0:
                                bad = True
                                break
                    if not bad:
                        best = (cost, keep, gone)
        if best is None:
            break
        _, keep, gone = best
        for ti, t in enumerate(T):
            if not alive[ti]:
                continue
            if gone in t:
                if keep in t:
                    alive[ti] = False
                else:
                    t[t.index(gone)] = keep
    T2 = np.array([t for t, a in zip(T, alive) if a], int).reshape(-1, 3)
    C2 = [c for c, a in zip(C, alive) if a]
    return V, T2, W, C2


def far_budget(data):
    report = []
    allpts = {}
    for b, p in data["far"].items():
        V, _ = part_arrays(p)
        for v in V:
            allpts.setdefault(tuple(np.round(v, 3)), set()).add(b)
    for b, p in data["far"].items():
        nn = len(data["near"].get(b, {"c": []})["c"])
        nf = len(p["c"])
        cap = int(0.75 * nn)
        if nn == 0 or nf <= cap:
            continue
        V, T = part_arrays(p)
        edges = {}
        for t in T:
            for x, y in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
                e = (min(x, y), max(x, y))
                edges[e] = edges.get(e, 0) + 1
        locked = {v for e, c in edges.items() if c != 2 for v in e}
        locked |= {i for i, v in enumerate(V) if len(allpts.get(tuple(np.round(v, 3)), ())) > 1}
        V2, T2, W2, C2 = qem(V, T, p["w"], p["c"], cap, locked)
        set_part(p, V2, T2, W2, C2)
        report.append(f"{b} {nf}->{len(C2)}")
    return report


