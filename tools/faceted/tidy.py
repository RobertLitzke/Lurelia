"""Faceting v2's steps on an exported mesh file (2026-12-17, chosen from the
variant sheets in shots/faceted/variants; export.py runs them unless --legacy):

  mirror_limbs  each left part (leg_l, leg_fl, ear_l, wing_l...) is the right one mirrored,
                so the two sides match vertex for vertex
  drop_hidden   faces never seen in the poses posed.py draws (rest, stride, grazing, alert;
                a bird's rest, glide and strokes) are removed: buried caps and the ends of
                overlapping shells. A pose not tried (lying down) could show a hole.
  far_budget    a far part over 0.75 of its near part is cut down by edge collapse (QEM),
                its open edges and the points it shares with other parts kept
  close_skips   where a triangle reaches over a whole bone, the skin behind it stretches
                instead of tearing
  fit_budget    a module with MAX_TRIS = (near, far) is cut to those counts the same way
"""
import math

import numpy as np

import posed
import raster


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


def seen_from(V, T, d, n=560):
    """Which faces show at least one pixel, drawn from direction d (n pixels across)."""
    r = np.cross(-d, [0.0, 1.0, 0.0])
    r = r / np.linalg.norm(r) if np.linalg.norm(r) > 1e-6 else np.array([1.0, 0.0, 0.0])
    x, y, z = V @ r, V @ np.cross(r, -d), -(V @ d)
    k = n / max(np.ptp(x), np.ptp(y))
    _, tri, _ = raster._raster(((x - x.min()) * k)[T], ((y - y.min()) * k)[T], (z - z.min() + 100.0)[T], n, n, False)
    return np.unique(tri[tri >= 0]), k


def visible(V, T, dirs, seen=None):
    """Faces seen from the front from any of dirs. Drawn, not sampled: a big face with only a
    corner out of the shell over it was missed by rays from its middle, dropped, and left a
    hole you could see through (the moose's flank, 2026-12-21). Faces too small for the
    drawing's pixels are tried with rays."""
    P = V[T]
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    ln = np.linalg.norm(n, axis=1, keepdims=True)
    n = n / np.maximum(ln, 1e-12)
    seen = np.zeros(len(T), bool) if seen is None else seen
    k = 1.0
    for d in dirs:
        ids, k = seen_from(V, T, d)
        seen[ids[(n[ids] @ d) > 0.02]] = True
    small = ln[:, 0] / 2 * k * k < 12.0
    for bw in (np.array([1, 1, 1]) / 3, np.array([0.6, 0.2, 0.2]), np.array([0.2, 0.6, 0.2]), np.array([0.2, 0.2, 0.6])):
        pts = (P * bw[None, :, None]).sum(1) + n * 1e-3
        for d in dirs:
            todo = np.where(~seen & small & ((n @ d) > 0.02))[0]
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
    if posed.spreads(rig):  # a pterosaur: standing (its wings folded into their twins) and in flight
        flying = [(lb, posed.spread_pose(rig, *a)) for lb, *a in posed.SPREAD_POSES if a[0] in (0.0, 1.0)]
        return flying + [(lb, dict(pose, _fold=1.0)) for lb, pose in posed.POSES]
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
    # afloat on its back (swim.rs `back_pose`), and half way over to it
    for k in (0.5, 1.0) if data.get("back_pose") else ():
        back = {b: tuple(k * x for x in v) for b, v in data["back_pose"].items()}
        out.append(("on its back", dict(back, body=(0.0, 0.0, k * np.pi))))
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
            visible(V[:], T[:len(seen)], dirs, seen)  # folded twins (after the parts) left out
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


def locked_points(data, lv):
    """Per part, the points a collapse must leave: on an open edge, or shared with another part."""
    allpts = {}
    for b, p in data[lv].items():
        for v in part_arrays(p)[0]:
            allpts.setdefault(tuple(np.round(v, 3)), set()).add(b)
    out = {}
    for b, p in data[lv].items():
        V, T = part_arrays(p)
        edges = {}
        for t in T:
            for x, y in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
                e = (min(x, y), max(x, y))
                edges[e] = edges.get(e, 0) + 1
        out[b] = {v for e, c in edges.items() if c != 2 for v in e}
        out[b] |= {i for i, v in enumerate(V) if len(allpts.get(tuple(np.round(v, 3)), ())) > 1}
    return out


def cut(p, target, locked):
    V, T = part_arrays(p)
    V2, T2, W2, C2 = qem(V, T, p["w"], p["c"], target, locked)
    set_part(p, V2, T2, W2, C2)


def far_budget(data):
    report = []
    locks = locked_points(data, "far")
    for b, p in data["far"].items():
        nn = len(data["near"].get(b, {"c": []})["c"])
        nf = len(p["c"])
        cap = int(0.75 * nn)
        if nn == 0 or nf <= cap:
            continue
        cut(p, cap, locks[b])
        report.append(f"{b} {nf}->{len(p['c'])}")
    return report


# 6. a triangle that reaches over a whole bone (the lion's mane, from the shoulders to the head)
# tears from the skin behind it when the middle bone turns, since no weight in it can hold still
# with the shoulders. The point they share goes with the middle bone, and the skin behind
# stretches to it instead.
def close_skips(data, parents):
    report = []
    for lv in ("near", "far"):
        for b in list(data[lv]):
            mid = parents.get(b)
            root = parents.get(mid) if mid else None
            if root is None or mid not in data[lv] or root not in data[lv]:
                continue
            spots = lambda n: [tuple(np.round(v, 3)) for v in part_arrays(data[lv][n])[0]]
            keys = {n: spots(n) for n in (b, mid, root)}
            behind = {k for k, w in zip(keys[mid], data[lv][mid]["w"]) if w > 0.01} | set(keys[root])
            over = {k for k in keys[b] if k in behind and k in set(keys[root]) | set(keys[mid])}
            # a head point the neck's own skin already meets at the neck's turn is no skip
            over = {k for k in over if k in set(keys[root]) or any(q == k and w > 0.01 for q, w in zip(keys[mid], data[lv][mid]["w"]))}
            if not over:
                continue
            data[lv][b]["w"] = [1.0 if k in over else w for k, w in zip(keys[b], data[lv][b]["w"])]
            data[lv][mid]["w"] = [0.0 if k in over else w for k, w in zip(keys[mid], data[lv][mid]["w"])]
            V, T = part_arrays(data[lv][root])
            W, C = np.array(data[lv][root]["w"]), np.array(data[lv][root]["c"])
            move = np.array([any(keys[root][i] in over for i in t) for t in T], bool)
            if move.any() and not move.all():
                MV, MT = part_arrays(data[lv][mid])
                mv, mt, mw, mc = list(MV), list(MT), list(data[lv][mid]["w"]), list(data[lv][mid]["c"])
                for t, c in zip(T[move], C[move]):
                    n = len(mv)
                    mv += [V[i] for i in t]
                    mw += [0.0 if keys[root][i] in over else 1.0 for i in t]
                    mt.append(np.array([n, n + 1, n + 2]))
                    mc.append(int(c))
                set_part(data[lv][mid], np.array(mv), np.array(mt), mw, mc)
                set_part(data[lv][root], V, T[~move], W, C[~move])
            report.append(f"{lv} {len(over)} of {b}'s points held to {mid}")
    return report


# 5. a module's MAX_TRIS = (near, far): what is over comes off every part by its size, the head
# giving half as much as the rest. Run mirror_limbs after it: a left limb is not cut itself.
def fit_budget(data, most):
    report = []
    for lv, cap in zip(("near", "far"), most):
        total = lambda: sum(len(p["c"]) for p in data[lv].values())
        was = total()
        for _ in range(12):
            over = total() - cap
            if over <= 0:
                break
            locks = locked_points(data, lv)
            share = {b: len(p["c"]) * (0.5 if b == "head" else 1.0) for b, p in data[lv].items()}
            whole = sum(share.values())
            big = max((b for b in share if not mirror_name(b)), key=share.get)  # the last few come off it
            for b, p in data[lv].items():
                off = int(over * share[b] / whole) or (b == big)
                if off:
                    cut(p, len(p["c"]) - off, locks[b])
            mirror_limbs({"near": {}, "far": {}, "joints": data["joints"], lv: data[lv]})
        if total() < was:
            report.append(f"{lv} {was}->{total()}")
        if total() > cap:
            report.append(f"{lv} STILL OVER {cap}")
    return report
