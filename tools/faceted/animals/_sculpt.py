"""Hand-placed heads: named points and the faces between them, one half mirrored.

A skin of rings (kit.skin) can't hold a brow ledge, a sunk eye, a muzzle block or
a row of teeth, so the big cats' and raptors' heads (_cat.py, _raptor.py) are
written out point by point from the sheets' front and side panels. `points` maps
a name to (x, y, z) in the sheet's pixels (x out from the midline, y up, z back
from the nose); `faces` is a list of (colour, name, name, name, ...), each a
polygon fanned from its first point. Points at x = 0 are shared by the halves.

`mesh` winds every face alike, whatever order its points are in, closes any open
rim (the back of the head, inside the neck) and stops with the faces' names if an
edge has more than two of them, or the rim isn't one loop.
"""
import numpy as np

from kit import hash3


def eye(points, faces, rim, colours, at=(0.0, 0.0), iris=0.72, pupil=0.36, level=0, bulge=0.0, prefix="i"):
    """Fill the eye's opening (`rim`, names in order) with a dark lid line, an iris and a pupil that share
    points, so nothing lies on top of anything. `at` moves the iris in the opening (shares of its size,
    toward rim[0] and up); colours: (lid, iris, pupil). Far away it is one dark face."""
    if level:
        faces.append((colours[0], *rim))
        return
    P = np.array([points[n] for n in rim], float)
    c = P.mean(0)
    toward, up = P[0] - c, np.array([0.0, 1.0, 0.0]) * (P[:, 1].max() - P[:, 1].min()) / 2
    c = c + toward * at[0] + up * at[1]
    nrm = np.linalg.svd(P - P.mean(0))[2][2]
    nrm = nrm * (1 if nrm[0] > 0 else -1) * bulge
    k = len(rim)
    for r, f in (("a", iris), ("b", pupil)):
        for q in range(k):
            points[f"{prefix}{r}{q}"] = tuple(c + (P[q] - P.mean(0)) * f + nrm)
    for q in range(k):
        n = (q + 1) % k
        faces.append((colours[0], rim[q], rim[n], f"{prefix}a{n}", f"{prefix}a{q}"))
        faces.append((colours[1], f"{prefix}a{q}", f"{prefix}a{n}", f"{prefix}b{n}", f"{prefix}b{q}"))
    faces.append((colours[2], *[f"{prefix}b{q}" for q in range(k)]))


def mesh(points, faces, place, tone=0.035, close=True):
    """V, T, C of the whole head. place((n,3) px) -> metres."""
    names, V = {}, []

    def vert(n, side):
        x, y, z = points[n]
        key = (n, side if abs(x) > 1e-9 else 0)
        if key not in names:
            names[key] = len(V)
            V.append((x * side, y, z))
        return names[key]

    T, C, who = [], [], []
    for side in (1, -1):
        for f in faces:
            idx = [vert(n, side) for n in f[1:]]
            for q in range(1, len(idx) - 1):
                t = (idx[0], idx[q], idx[q + 1])
                if len(set(t)) == 3:
                    T.append(t if side > 0 else t[::-1])
                    C.append(f[0])
                    who.append(f[1:])
    # wind them all alike, out from the first face over shared edges
    by = {}
    for i, t in enumerate(T):
        for a, b in ((0, 1), (1, 2), (2, 0)):
            by.setdefault(frozenset((t[a], t[b])), []).append(i)
    bad = [sorted(set(who[i] for i in ts)) for ts in by.values() if len(ts) > 2]
    if bad:
        raise SystemExit(f"sculpt: an edge with more than two faces: {bad[0]}")
    seen, stack = {0}, [0]
    while stack:
        i = stack.pop()
        t = T[i]
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            for j in by[frozenset((a, b))]:
                if j in seen:
                    continue
                u = T[j]
                if (a, b) in ((u[0], u[1]), (u[1], u[2]), (u[2], u[0])):
                    T[j] = u[::-1]
                seen.add(j)
                stack.append(j)
    if len(seen) != len(T):
        raise SystemExit(f"sculpt: faces joined to nothing: {sorted(set(who[i] for i in range(len(T)) if i not in seen))}")
    # the open rim: one loop, closed with a fan to its middle
    nxt = {}
    for t in T:
        for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
            if len(by[frozenset((a, b))]) == 1:
                nxt[b] = a
    if nxt and close:
        inv = {v: k[0] for k, v in names.items()}
        loop, at = [], next(iter(nxt))
        while at not in loop:
            loop.append(at)
            at = nxt.get(at)
        if len(loop) != len(nxt):
            raise SystemExit(f"sculpt: holes besides the back: {sorted({inv[a] for a in nxt} - {inv[a] for a in loop})} / {[inv[a] for a in loop]}")
        V.append(tuple(np.mean([V[i] for i in loop], axis=0)))
        for q in range(len(loop)):
            T.append((loop[q], loop[(q + 1) % len(loop)], len(V) - 1))
            C.append(faces[-1][0])
    V = np.asarray(place(np.array(V, float)), float)
    C = [np.clip(np.asarray(c) * (1 + tone * hash3(np.abs(V[list(t)].mean(0)) * 5.3)), 0, 1) for t, c in zip(T, C)]
    return V, T, C
