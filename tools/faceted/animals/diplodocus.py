"""Diplodocus, traced from refs/diplodocus_sheet.jpeg (the user's four-view sheet, 2720x1530).

Rebuilt 2026-12-21: the first version was separate coarse shells (692
triangles) with a notch where the neck met the chest and straight posts for
legs. The sheet paints a deep-bodied sauropod with the neck raised about 45
degrees and curving level into the head, the back falling from the shoulders
to the hips, and a long tapering tail. Traced at 17.0 m from the nose to the
tail tip (horizontally), then `SCALE` 0.91 so the back over the hips is the
voxel diplodocus's 4.5 m (15.5 m long in game, the head's crown at 7.5 m).

The neck, barrel and tail are one closed surface. `SPINE` gives slices of it
(crest point, throat or belly point, half-width) from the side and top
outlines; they are splined, and `trunk` lays rings of points along them with
every other ring shifted half a cell, which gives near-equilateral facets
instead of split quads. Point counts and ring spacing follow the girth. The
surface is cut in two only by tag, at a ring in the middle of the barrel where
both halves move with the body: `body+neck_1+neck_2+neck_3+head` ahead of it,
`body+tail_1+..+tail_4` behind.

The legs are welded to the barrel, not overlapping shells: the faces under a
shoulder or haunch are taken out (`sockets`) and the leg starts from the points
round that hole, swells into a mass a few cm proud of the barrel and gathers
into the column below. Nothing is buried, so export's hidden-face test can't
open a hole beside a leg, and export pins the shared points to the body, so
the join stays shut in any pose. The head is a table of
half-profiles (`HEAD`) with a point for each feature: crown, brow, socket,
cheek, both lips, jaw and chin.

kit.skin is not used for these, so kit's ring refit doesn't touch the tables.

Every panel is cut with `--bg sat`. The front panel is at the side panel's
scale (1.22 cm a pixel).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "diplodocus"
TITLE = "Diplodocus"
GAME_CREATURE = "diplodocus"
REFS = {
    "side": dict(image="refs/diplodocus_sheet.jpeg", crop=(1200, 60, 2680, 790), nose_px=40, rump_px=1432,
                 ground_px=712, nose_z=-7.45, length=17.0, bg="sat"),
    "top": dict(image="refs/diplodocus_sheet.jpeg", crop=(80, 1010, 1490, 1300), nose_px=26, rump_px=1385,
                mid_px=142, nose_z=-7.45, length=17.0, bg="sat", build=dict(rest=True)),
}
SCALE = 0.91
HEAD_FOCUS = (0.0, 7.45 * SCALE, -6.4 * SCALE)

# From the sheet: warm ochre with sage, olive and rust facets, greyer olive
# bands down the tail, a buff throat and belly.
OCHRE = rgb(168, 145, 97)
SAND = rgb(184, 163, 117)
SAGE = rgb(138, 145, 110)
OLIVE = rgb(124, 121, 80)
RUST = rgb(168, 124, 82)
BAND = rgb(122, 124, 98)
BELLY = rgb(196, 176, 134)
FACE = rgb(184, 160, 112)
JAW = rgb(198, 178, 132)
SOCKET = rgb(128, 106, 74)
MOUTH = rgb(74, 56, 40)
NAIL = rgb(214, 200, 166)
SPINE_COL = rgb(200, 176, 132)
LID = rgb(98, 80, 56)
IRIS = rgb(176, 134, 74)
EYE = rgb(18, 16, 14)
ACCENTS = [EYE, IRIS, MOUTH, NAIL, LID]


# (share of the patches, colour)
PATCHES = [(0.37, OCHRE), (0.13, SAND), (0.22, SAGE), (0.14, OLIVE), (0.14, RUST)]


def _h(*q):
    s = math.sin(q[0] * 127.1 + q[1] * 311.7 + q[2] * 74.7 + 9.1) * 43758.5453
    return s - math.floor(s)


def patch(c, size):
    """The hide's colour at c: patches of `size` metres, each one tone, from the
    nearest of a jittered grid of seeds; mirrored about x = 0."""
    q = np.array([abs(c[0]), c[1], c[2]]) / size
    base = np.floor(q)
    best, key = 9e9, None
    for i in (-1, 0, 1):
        for j in (-1, 0, 1):
            for k in (-1, 0, 1):
                g = base + (i, j, k)
                s = g + [_h(*g), _h(*(g + 31.0)), _h(*(g + 57.0))]
                d = ((s - q) ** 2).sum()
                if d < best:
                    best, key = d, g
    r = _h(*(key + 83.0))
    for share, col in PATCHES:
        if r < share:
            return col
        r -= share
    return OCHRE


def mottled(c):
    """A patch of the hide, with each facet leaning a little to its own colour."""
    size = float(np.interp(abs(c[2] + 0.3), [0.0, 2.0, 5.0], [0.60, 0.52, 0.40]))
    col = patch(c, size)
    r = _h(abs(c[0]) * 2.3, c[1] * 1.7, c[2] * 1.9)
    for share, own in PATCHES:
        if r < share:
            return mix(col, own, 0.35)
        r -= share
    return col


def toned(col, c, k=0.035):
    return np.clip(col * (1 + k * hash3(np.asarray(c) * 3.3)), 0, 1)


def put(m, V, T, C):
    """Model.add without its winding test, which only holds for closed shells."""
    m.V.append(np.asarray(V, float))
    m.T.append(np.asarray(T, int) + m.nv)
    m.C.extend(C)
    m.tags.extend([m.tag] * len(V))
    m.nv += len(V)


# ------------------------------------------------------------------ neck, barrel, tail

SPINE = [  # crest z, y; throat or belly z, y; half-width; where the widest point sits (0 crest, 1 belly)
    (-6.45, 7.90, -6.30, 7.40, 0.22, 0.50),   # inside the head
    (-5.98, 8.14, -6.05, 7.17, 0.330, 0.50),
    (-5.35, 7.92, -5.72, 7.02, 0.355, 0.48),
    (-4.70, 7.37, -5.22, 6.58, 0.375, 0.48),
    (-4.05, 6.75, -4.72, 5.95, 0.420, 0.48),
    (-3.40, 6.10, -4.18, 5.18, 0.480, 0.50),
    (-2.78, 5.67, -3.62, 4.56, 0.560, 0.52),
    (-2.25, 5.42, -3.02, 4.07, 0.690, 0.54),
    (-1.82, 5.31, -2.52, 3.72, 0.930, 0.56),
    (-1.45, 5.29, -2.18, 3.10, 1.150, 0.57),
    (-1.02, 5.31, -1.74, 2.48, 1.290, 0.56),
    (-0.52, 5.34, -0.95, 2.06, 1.330, 0.56),
    (0.00, 5.33, -0.12, 1.95, 1.390, 0.56),
    (0.55, 5.25, 0.55, 1.92, 1.390, 0.55),
    (1.15, 5.10, 1.15, 1.96, 1.320, 0.53),
    (1.75, 4.94, 1.75, 2.06, 1.300, 0.50),
    (2.25, 4.72, 2.30, 2.20, 1.140, 0.48),
    (2.75, 4.44, 2.82, 2.36, 0.880, 0.48),
    (3.30, 4.19, 3.36, 2.53, 0.700, 0.48),
    (4.05, 3.89, 4.10, 2.57, 0.580, 0.48),
    (4.95, 3.58, 4.98, 2.56, 0.450, 0.48),
    (5.90, 3.39, 5.90, 2.67, 0.340, 0.50),
    (6.90, 3.37, 6.88, 2.87, 0.245, 0.50),
    (7.90, 3.34, 7.85, 2.98, 0.175, 0.50),
    (8.70, 3.12, 8.60, 2.89, 0.115, 0.50),
    (9.30, 2.77, 9.22, 2.65, 0.055, 0.50),
]
TAIL_TIP = np.array([0.0, 2.50, 9.60])
_P = np.array(SPINE, float)


def slices(s):
    """The spine table at row s (a fraction), splined."""
    i = int(min(max(math.floor(s), 0), len(_P) - 2))
    u = s - i
    p1, p2 = _P[i], _P[i + 1]
    p0 = _P[i - 1] if i else 2 * p1 - p2
    p3 = _P[i + 2] if i + 2 < len(_P) else 2 * p2 - p1
    return 0.5 * (2 * p1 + (p2 - p0) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u + (3 * p1 - p0 - 3 * p2 + p3) * u ** 3)


def hull(s, u, grow=1.0):
    """The surface at row s and u round the half-section, 0 the crest to 1 the belly."""
    tz, ty, bz, by, w, h = slices(s)
    a = math.pi * u
    v = 0.5 - 0.5 * math.cos(a)  # 0 at the crest, 1 at the belly
    v += (h - 0.5) * math.sin(a) ** 2
    x = w * grow * math.sin(a) ** 0.92
    return np.array([x, ty + (by - ty) * v, tz + (bz - tz) * v])


def ring_rows(level):
    """Rows s for the rings: spaced by a share of the local girth, with one
    ring exactly on the split between the two tags."""
    k = 1.0 if level == 0 else 1.42
    fine = np.linspace(0, len(_P) - 1, 1200)
    S = [slices(s) for s in fine]
    mid = np.array([[(q[0] + q[2]) / 2, (q[1] + q[3]) / 2] for q in S])
    step = np.r_[0, np.linalg.norm(np.diff(mid, axis=0), axis=1)]
    size = np.array([0.20 + 0.142 * (math.hypot(q[0] - q[2], q[1] - q[3]) + 2 * q[4]) / 2 for q in S]) * k
    run = np.cumsum(step / size)
    cut = np.interp(SPLIT, fine, run)
    a = np.linspace(0, cut, max(int(round(cut)), 2) + 1)
    b = np.linspace(cut, run[-1], max(int(round(run[-1] - cut)), 2) + 1)[1:]
    return np.interp(np.r_[a, b], run, fine), len(a) - 1


SPLIT = 12.0  # the row where the front half's tag ends


def around(s, level):
    """Cells round the half-section at row s."""
    q = slices(s)
    girth = math.hypot(q[0] - q[2], q[1] - q[3]) + 2 * q[4]
    n = 2.9 + 1.20 * girth
    return max(int(round(n * (1.0 if level == 0 else 0.72))), 3)


def zipper(ua, ub, ia, ib, key):
    """Triangles between two half-rings of points at params ua and ub."""
    T, i, j = [], 0, 0
    while i < len(ua) - 1 or j < len(ub) - 1:
        if i == len(ua) - 1:
            go = False
        elif j == len(ub) - 1:
            go = True
        elif abs(ua[i + 1] - ub[j + 1]) < 1e-6:
            go = (key + i) % 2 == 0
        else:
            go = ua[i + 1] < ub[j + 1]
        if go:
            T.append((ia[i], ib[j], ia[i + 1]))
            i += 1
        else:
            T.append((ia[i], ib[j], ib[j + 1]))
            j += 1
    return T


def hide(c, u, s):
    z = c[2]
    col = mottled(c)
    if z > 3.2:  # broad greyer bands across the tail
        band = math.sin((z - 3.35) * 2 * math.pi / 1.25)
        col = mix(col, BAND, 0.85 * smooth(3.2, 4.4, z)) if band > 0.15 else mix(col, OCHRE, 0.45)
    pale = smooth(0.70, 0.86, u) if s < 9 else smooth(0.80, 0.92, u)
    return toned(mix(col, BELLY, 0.85 * pale), c, 0.05)


def trunk(m, level):
    rows, cut = ring_rows(level)
    V, half, left, us = [], [], [], []
    for i, s in enumerate(rows):
        n = around(s, level)
        end = i in (0, len(rows) - 1)
        if i % 2:
            u = [0.0] + [(k + 0.5) / n for k in range(n)] + [1.0]
        else:
            u = [k / n for k in range(n + 1)]
        grow = 1.0 / math.cos(math.pi / (2.6 * n))  # chords cut inside the curve
        ir, il = [], []
        for k, uu in enumerate(u):
            inner = 0 < k < len(u) - 1
            q = np.array([uu * 9.1, i * 1.7, 3.3])
            du = 0.13 / n * hash3(q) if inner and not end else 0.0
            ds = 0.0 if (end or i == cut) else 0.17 * hash3(q + 7.7) * (rows[i + 1] - rows[i - 1]) / 2
            p = hull(s + ds, uu + du, grow)
            ir.append(len(V))
            if inner:
                V.append(p)
                V.append(p * np.array([-1, 1, 1]))
                il.append(len(V) - 1)
            else:
                p[0] = 0.0
                V.append(p)
                il.append(len(V) - 1)
        half.append(ir)
        left.append(il)
        us.append(u)
    tip = len(V)
    V.append(TAIL_TIP)
    nose = len(V)
    V.append((hull(rows[0], 0) + hull(rows[0], 1)) / 2 + np.array([0, 0, -0.1]))
    V = np.array(V)
    pieces = {0: ([], []), 1: ([], [])}

    def out(q, tris, s):
        for t in tris:
            c = V[list(t)].mean(0)
            pieces[q][0].append(t)
            pieces[q][1].append(hide(c, ucoord(c, s), s))

    def ucoord(c, s):
        tz, ty, bz, by, *_ = slices(s)
        d = np.array([by - ty, bz - tz])
        v = float(np.clip((np.array([c[1] - ty, c[2] - tz]) @ d) / (d @ d), 0, 1))
        return math.acos(1 - 2 * v) / math.pi

    for i in range(len(rows) - 1):
        q = 0 if i < cut else 1
        s = (rows[i] + rows[i + 1]) / 2
        R = zipper(us[i], us[i + 1], half[i], half[i + 1], i)
        swap = dict(zip(half[i] + half[i + 1], left[i] + left[i + 1]))
        out(q, R, s)
        out(q, [(swap[a], swap[c], swap[b]) for a, b, c in R], s)
    for ring, c, q, flip in ((0, nose, 0, True), (len(rows) - 1, tip, 1, False)):
        tris = []
        for idx, mirror in ((half[ring], False), (left[ring], True)):
            for a, b in zip(idx, idx[1:]):
                tris.append((a, b, c) if flip != mirror else (a, c, b))
        out(q, tris, rows[ring])
    # wind the whole closed surface outward, then hand each half its own tag
    allT = np.array(pieces[0][0] + pieces[1][0])
    P = V[allT]
    if np.einsum("ij,ij->i", P[:, 0], np.cross(P[:, 1], P[:, 2])).sum() < 0:
        allT = allT[:, ::-1]
    n0 = len(pieces[0][0])
    gone, loops = sockets(V, allT, level)
    place_of = -np.ones(len(V), int)
    for tag, lo, hi in ((FRONT, 0, n0), (REAR, n0, len(allT))):
        keep = [t for t in range(lo, hi) if t not in gone]
        cols = pieces[0][1] + pieces[1][1]
        used, inv = np.unique(allT[keep], return_inverse=True)
        m.tag = tag
        place_of[used] = m.nv + np.arange(len(used))
        put(m, V[used], inv.reshape(-1, 3), [cols[t] for t in keep])
    return V, allT, {k: (V[loop], place_of[loop]) for k, loop in loops.items()}


# Where each leg leaves the barrel, seen from the side: the middle and reach
# (z, y) of an oval, on the right flank from the shoulder down to the belly
SOCKET_AT = {"fore": (-1.32, 3.08, 0.74, 1.02), "hind": (1.66, 3.20, 0.78, 1.05)}
SOCKET_IN = (0.50, 0.75)  # and no nearer the midline than this, near and far mesh: the two sides must not meet


def sockets(V, T, level):
    """Faces to take out under each leg, and the ring of points round each
    hole in order. A hole is every face touching a point inside the oval."""
    gone, loops = set(), {}
    for name, (zc, yc, zr, yr) in SOCKET_AT.items():
        inside = ((V[:, 2] - zc) / zr) ** 2 + ((V[:, 1] - yc) / yr) ** 2 < 1
        for side in (-1, 1):
            core = inside & (V[:, 0] * side > SOCKET_IN[level])
            hole = np.flatnonzero(core[T].any(1))
            edge = {}
            for t in T[hole]:
                for a, b in ((t[0], t[1]), (t[1], t[2]), (t[2], t[0])):
                    if (b, a) in edge:
                        del edge[(b, a)]
                    else:
                        edge[(a, b)] = True
            after = {a: b for a, b in edge}
            start = next(iter(after))
            loop = [start]
            while after[loop[-1]] != start:
                loop.append(after[loop[-1]])
            assert len(loop) == len(edge), "a leg's hole has more than one edge"
            gone |= set(int(h) for h in hole)
            loops[(name, side)] = np.array(loop)
    return gone, loops


FRONT = "body+neck_1+neck_2+neck_3+head"
REAR = "body+tail_1+tail_2+tail_3+tail_4"


# ------------------------------------------------------------------ head

# Vertical half-profiles from the back of the skull to the snout: z, then
# (x, y) of the crown's midline, the crown's edge, the brow, the socket, the
# cheek, the upper lip, the lower lip, the jaw's edge and the chin's midline.
HEAD = [
    (-5.98, 8.02, (0.13, 8.00), (0.22, 7.91), (0.27, 7.78), (0.28, 7.66), (0.28, 7.56), (0.27, 7.53), (0.20, 7.40), 7.32),
    (-6.28, 8.17, (0.18, 8.14), (0.33, 7.99), (0.40, 7.80), (0.43, 7.68), (0.43, 7.57), (0.42, 7.53), (0.31, 7.35), 7.24),
    (-6.52, 8.16, (0.20, 8.15), (0.40, 8.06), (0.35, 7.86), (0.43, 7.70), (0.42, 7.57), (0.41, 7.54), (0.32, 7.33), 7.24),
    (-6.74, 8.17, (0.18, 8.16), (0.385, 8.06), (0.33, 7.86), (0.39, 7.70), (0.385, 7.54), (0.375, 7.505), (0.30, 7.30), 7.235),
    (-6.92, 8.05, (0.15, 8.04), (0.30, 7.93), (0.30, 7.79), (0.35, 7.66), (0.355, 7.47), (0.345, 7.43), (0.28, 7.26), 7.21),
    (-7.11, 7.83, (0.13, 7.82), (0.23, 7.74), (0.27, 7.66), (0.31, 7.56), (0.325, 7.41), (0.315, 7.37), (0.26, 7.21), 7.16),
    (-7.28, 7.70, (0.12, 7.69), (0.20, 7.64), (0.24, 7.57), (0.27, 7.48), (0.275, 7.36), (0.265, 7.325), (0.21, 7.20), 7.17),
    (-7.40, 7.58, (0.08, 7.57), (0.13, 7.54), (0.16, 7.49), (0.17, 7.43), (0.17, 7.34), (0.16, 7.305), (0.12, 7.23), 7.21),
]
HEAD_BACK = np.array([0.0, 7.72, -6.12])
HEAD_NOSE = np.array([0.0, 7.44, -7.45])
SNOUT = (7.37, 7.32)  # the front's midline points: the lip above the mouth and below it
FAR_HEAD = (0, 2, 3, 5, 7)
FAR_PTS = (0, 2, 3, 4, 5, 7, 8)
EYE_POS = np.array([7.90, -6.64])  # y, z
EYE_S = float((HEAD_BACK[2] - EYE_POS[1]) / (HEAD_BACK[2] - HEAD_NOSE[2]))


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


EYE_UP = float(EYE_POS[0] - head_at(EYE_S)[1])


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    pick = tuple(range(9)) if level == 0 else FAR_PTS
    V, idx = [], []
    for z, crown, *pts, chin in rows:
        full = [(0.0, crown)] + list(pts) + [(0.0, chin)]
        ring = []
        for k in pick:
            x, y = full[k]
            # the front bows: points nearer the midline lead
            lead = 0.05 * (1 - (x / 0.18) ** 2) if z < -7.35 and x < 0.18 else 0.0
            lead += 0.10 * (k in (6, 7, 8)) * smooth(-6.95, -7.4, z)  # the lower jaw is set back
            V.append(np.array([x, y, z - lead * (1 if k < 6 else -1)]))
            ring.append(len(V) - 1)
        idx.append(ring)
    n = len(pick)
    T, info = [], []
    for i in range(len(rows) - 1):
        for j in range(n - 1):
            a, b, c, d = idx[i][j], idx[i][j + 1], idx[i + 1][j], idx[i + 1][j + 1]
            T += [(a, b, c), (b, d, c)] if (i + j) % 2 else [(a, b, d), (a, d, c)]
            info += [(i, pick[j], pick[j + 1])] * 2
    # the front of the snout and the back of the skull, closed on the midline
    r = idx[0]
    c = len(V)
    V += [np.array([0.0, 7.7, -5.9]), np.array([0.0, SNOUT[0], -7.47]), np.array([0.0, SNOUT[1], -7.40])]
    for j in range(n - 1):
        T.append((r[j + 1], r[j], c))
        info.append((-1, pick[j], pick[j + 1]))
    r, lips = idx[-1], pick.index(5)
    for j in range(n - 1):
        T.append((r[j], r[j + 1], c + 1 if j < lips else c + 2))
        info.append((len(rows) - 1, pick[j], pick[j + 1]))
    T.append((r[lips], c + 2, c + 1))  # the mouth across the front, on the midline
    info.append((len(rows) - 1, 5, 6))
    V = np.array(V)
    # mirror, sharing the midline
    mp, W = {}, list(V)
    for i, p in enumerate(V):
        if abs(p[0]) < 1e-9:
            mp[i] = i
        else:
            mp[i] = len(W)
            W.append(p * np.array([-1, 1, 1]))
    T = T + [(mp[a], mp[c], mp[b]) for a, b, c in T]
    info = info + info
    V, C = np.array(W), []
    for t, (i, j0, j1) in zip(T, info):
        c = V[list(t)].mean(0)
        if j0 == 5 and j1 == 6 and i >= 2:
            C.append(MOUTH)
            continue
        if j0 >= 5:
            col = mix(JAW, OCHRE, 0.7 * smooth(-6.45, -6.1, c[2]))
        else:
            col = mix(FACE, patch(c, 0.30), 0.25 + 0.5 * smooth(-6.5, -6.1, c[2]))
            if j0 <= 1:
                col = mix(col, SAND, 0.5)
            r = math.hypot(c[1] - EYE_POS[0], (c[2] - EYE_POS[1]) * 0.9)
            if j0 in (2, 3) and r < 0.20:
                col = mix(SOCKET, col, 0.35)
        C.append(toned(col, c, 0.03))
    T = np.array(T)
    P = V[T]
    if np.einsum("ij,ij->i", P[:, 0], np.cross(P[:, 1], P[:, 2])).sum() < 0:
        T = T[:, ::-1]
    put(m, V, T, C)
    for side in (-1, 1):
        eye(m, V, T, side, level)
        if level == 0:
            nostril(m, V, T, side)


def fan(m, rings, centre, cols, want):
    """Rings of equal size joined and closed on a point, wound to face `want`."""
    k = len(rings[0])
    V = [p for r in rings for p in r] + [centre]
    T, C = [], []
    for i in range(len(rings) - 1):
        for j in range(k):
            a, b, c, d = i * k + j, i * k + (j + 1) % k, (i + 1) * k + j, (i + 1) * k + (j + 1) % k
            T += [(a, b, d), (a, d, c)]
            C += [cols[i](j)] * 2
    o = (len(rings) - 1) * k
    for j in range(k):
        T.append((o + j, o + (j + 1) % k, len(V) - 1))
        C.append(cols[-1](j))
    V, T = np.array(V), np.array(T)
    P = V[T]
    if np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]).sum(0) @ want < 0:
        T = T[:, ::-1]
    put(m, V, T, C)


def eye(m, HV, HT, side, level):
    """A lidded eye: a heavy upper lid, a light iris and a dark pupil on a low dome."""
    out = X * side
    c, nn = surface_hit(HV, HT, np.array([0.0, EYE_POS[0], EYE_POS[1]]) + out * 2.0, -out)
    o = unit(nn * 0.35 + unit(out * 0.90 + np.array([0, 0.02, -0.38])) * 0.65)
    tt = unit(np.array([0, 0, -1.0]) - o * (-o[2]))
    vv = unit(UP - o * o[1] - tt * (UP @ tt))
    k = 8 if level == 0 else 5
    almond = [(math.cos(2 * math.pi * q / k), math.sin(2 * math.pi * q / k)) for q in range(k)]
    skirt, lid, ball = seat_eye(HV, HT, c, o, tt, vv, [(x * 0.135, y * 0.105) for x, y in almond],
                                lift=0.014, sink=0.02, depth=0.022)
    dark = lambda j: EYE  # noqa: E731
    if level:
        fan(m, [skirt, lid], ball + o * 0.02, [lambda j: LID, dark], o)
        return
    c1 = ball + o * 0.006
    iris = np.array([c1 + tt * x * 0.080 + vv * min(y * 0.066, 0.030) for x, y in almond])
    pupil = np.array([c1 + o * 0.012 + tt * x * 0.048 + vv * min(y * 0.050 - 0.004, 0.028) for x, y in almond])
    fan(m, [skirt, lid, iris, pupil], c1 + o * 0.018,
        [lambda j: LID if vv @ UP > 0 and 0 <= j < k // 2 else SOCKET, lambda j: LID, lambda j: IRIS, dark], o)


def nostril(m, HV, HT, side):
    out = unit(np.array([0.55 * side, 0.45, -0.45]))
    p = np.array([0.105 * side, 7.61, -7.31])
    c, nn = surface_hit(HV, HT, p + out * 0.6, -out)
    if c is None:
        return
    tt = unit(np.array([0, 0.55, 0.8]) - nn * (nn @ np.array([0, 0.55, 0.8])))
    vv = np.cross(nn, tt)
    ring = np.array([c + nn * 0.006 + tt * a * 0.052 + vv * b * 0.026 for a, b in ((1, 0), (0, 1), (-1, 0), (0, -1))])
    fan(m, [ring], c + nn * 0.007, [lambda j: MOUTH], nn)


# ------------------------------------------------------------------ spines

SPINES = [-5.72, -5.42, -5.14, -4.86, -4.58, -1.22, -0.92, -0.60, -0.28, 0.04, 2.90, 3.22, 3.54, 3.84, 4.12]


def crest(z):
    lo, hi = 0.0, len(_P) - 1.0
    for _ in range(40):
        mid = (lo + hi) / 2
        lo, hi = (mid, hi) if slices(mid)[0] < z else (lo, mid)
    return lo


def spines(m, level, V, T):
    for q, z in enumerate(SPINES if level == 0 else SPINES[::2]):
        s = crest(z)
        c, _ = surface_hit(V, T, np.array([1e-4, 12.0, z]), -UP)
        a, b = slices(s - 0.1), slices(s + 0.1)
        t = unit(np.array([0.0, b[1] - a[1], b[0] - a[0]]))
        n = unit(np.cross(t, X))
        n = n if n[1] > 0 else -n
        size = 1.0 if abs(z + 0.6) < 0.4 else 0.86
        base = c - n * 0.05
        ring = np.array([base - t * 0.13 * size, base + X * 0.062 * size + t * 0.03, base + t * 0.11 * size,
                         base - X * 0.062 * size + t * 0.03])
        m.tag = FRONT if z < slices(SPLIT)[0] else REAR
        fan(m, [ring], c + (n * 0.19 + t * 0.10) * size, [lambda j: toned(SPINE_COL, ring[j])], n)


# ------------------------------------------------------------------ legs

# Rings of the column below the barrel: y, z of the front and back, x of the
# outside and inside. The rest pose; `STRIDE` steps the legs apart as the side
# panel stands them.
FORE = [
    (2.28, -1.74, -0.62, 1.38, 0.50),   # the upper arm
    (1.90, -1.57, -0.66, 1.33, 0.54),   # the elbow
    (1.55, -1.56, -0.82, 1.28, 0.59),   # the knee, forward
    (1.14, -1.45, -0.89, 1.22, 0.64),
    (0.74, -1.38, -0.92, 1.17, 0.68),   # the ankle
    (0.44, -1.48, -0.87, 1.23, 0.61),
    (0.17, -1.62, -0.79, 1.32, 0.52),   # the foot's flare
    (0.00, -1.62, -0.79, 1.32, 0.52),
]
HIND = [
    (2.34, 0.88, 2.26, 1.42, 0.48),     # the thigh
    (1.92, 0.94, 2.06, 1.38, 0.54),     # the knee, forward
    (1.55, 1.15, 1.98, 1.31, 0.60),
    (1.16, 1.35, 1.99, 1.26, 0.65),     # the shin, leaning back
    (0.76, 1.46, 2.02, 1.21, 0.69),     # the ankle
    (0.46, 1.36, 2.05, 1.27, 0.62),
    (0.17, 1.08, 2.08, 1.36, 0.53),
    (0.00, 1.08, 2.08, 1.36, 0.53),
]
FAR_LEG = (0, 1, 2, 4, 6, 7)
MASS = ((0.30, 0.10), (0.64, 0.12))  # rings of the shoulder mass: the way down to the column, metres proud
FAR_MASS = ((0.45, 0.11),)
STRIDE = {"fore": (-0.44, 0.48), "hind": (0.62, -0.50)}  # near, far


def column(row, a, k, stride):
    """A point of a column ring at angle a: 0 the outside, a quarter turn the back."""
    y, zf, zb, xo, xi = row
    g = 1.0 / math.cos(math.pi / k) ** 0.5
    ca, sa = math.cos(a), math.sin(a)
    x = (xo + xi) / 2 + (xo - xi) / 2 * g * math.copysign(abs(ca) ** 0.85, ca)
    z = (zf + zb) / 2 + (zb - zf) / 2 * g * math.copysign(abs(sa) ** 0.85, sa)
    return np.array([x, y, z + stride * (1 - y / 3.6)])


def leg(m, level, side, fore, rest, BV, BT, loop):
    """Built on the right side and mirrored: the hole's edge, the shoulder or
    haunch mass, the column and the sole."""
    name = "fore" if fore else "hind"
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in FAR_LEG]
    near, far = STRIDE[name]
    stride = 0.0 if rest else (near if side < 0 else far)
    k = 8 if level == 0 else 6
    flip = np.array([side, 1.0, 1.0])
    LP, LI = loop[0] * flip, loop[1]
    # the hole's edge by angle: its top meets the column's outside, its bottom the inside
    zc, yc, zr, yr = SOCKET_AT[name]
    ang = np.arctan2((LP[:, 2] - zc) / zr, (LP[:, 1] - yc) / yr) % (2 * math.pi)
    # in the edge's own order, turned to run with the angle; where it doubles back
    # a little the angles are held, since sorting them would cross two points
    if (np.sin(np.diff(np.r_[ang, ang[:1]]))).sum() < 0:
        LP, LI, ang = LP[::-1], LI[::-1], ang[::-1]
    at = int(np.argmin(ang))
    LP, LI, ang = np.roll(LP, -at, 0), np.roll(LI, -at), np.roll(ang, -at)
    ang = np.maximum.accumulate(ang) + 1e-4 * np.arange(len(ang))

    def edge(a):
        a = a % (2 * math.pi)
        A = np.r_[ang[-1] - 2 * math.pi, ang, ang[0] + 2 * math.pi]
        P = np.vstack([LP[-1:], LP, LP[:1]])
        return np.array([np.interp(a, A, P[:, q]) for q in range(3)])

    rings, turns = [], []
    masses = MASS if level == 0 else FAR_MASS
    nm = len(masses)
    for i, (t, proud) in enumerate(masses):
        kk = k + 2 if level == 0 and i == 0 else k
        turn = 0.5 * ((nm - i) % 2)
        turns.append([2 * math.pi * (q + turn) / kk for q in range(kk)])
        ring = []
        for a in turns[-1]:
            p = edge(a) * (1 - t) + column(rows[0], a, k, stride) * t
            hit, _ = surface_hit(BV, BT, np.array([4.0, p[1], p[2]]), -X)
            if hit is not None and math.cos(a) > 0.0:
                p[0] = max(p[0], hit[0] + proud * (1.25 * max(math.cos(a), 0.0) - 0.25))
            ring.append(p)
        rings.append(np.array(ring))
    for i, row in enumerate(rows):
        # every other ring turned half a cell; the foot's last two alike
        turn = 0.5 * (min(i, len(rows) - 2) % 2)
        turns.append([2 * math.pi * (q + turn) / k for q in range(k)])
        rings.append(np.array([column(row, a, k, stride) for a in turns[-1]]))
    V = np.vstack(rings + [rings[-1].mean(0)[None]]) * flip
    at0 = np.r_[0, np.cumsum([len(q) for q in rings])]
    base = m.nv
    ids = [LI] + [base + np.arange(a, b) for a, b in zip(at0, at0[1:])]
    T = []
    for i in range(len(ids) - 1):
        T += loop_zip(ang if i == 0 else np.array(turns[i - 1]), np.array(turns[i]), ids[i], ids[i + 1], i)
    for q in range(k):
        T.append((ids[-1][q], ids[-1][(q + 1) % k], base + len(V) - 1))
    if side < 0:
        T = [(a, c, b) for a, b, c in T]
    # export reads a face's tag off its first corner: never a point of the hole's edge
    T = [t if t[0] >= base else (t[1], t[2], t[0]) if t[1] >= base else (t[2], t[0], t[1]) for t in T]
    where = {int(i): p for i, p in zip(LI, LP * flip)}
    where.update({base + i: p for i, p in enumerate(V)})
    C = []
    for t in T:
        c = np.mean([where[int(i)] for i in t], 0)
        at = c - np.array([0, 0, stride * max(0.0, 1 - c[1] / 3.6)])  # the same patches in every pose
        col = mix(mottled(at), SAND, 0.40 * smooth(0.9, 0.3, c[1]))
        inside = smooth(1.0, 0.6, abs(c[0])) * smooth(2.6, 2.0, c[1])
        C.append(toned(col * (1 - 0.10 * inside), at, 0.05))
    m.V.append(V)
    m.T.append(np.array(T, int))
    m.C.extend(C)
    m.tags.extend([m.tag] * len(V))
    m.nv += len(V)
    toes(m, level, side, rows[-2], stride)


def loop_zip(aa, ab, ia, ib, key):
    """Triangles between two closed rings of points at angles aa and ab, wound
    outward on the right side."""
    full = 2 * math.pi
    j0 = int(np.argmin(np.abs((ab - aa[0] + math.pi) % full - math.pi)))
    ab = np.roll(ab, -j0)
    ib = np.roll(ib, -j0)
    ua = np.r_[aa - aa[0], full]
    first = (ab[0] - aa[0] + math.pi) % full - math.pi
    ub = np.r_[first + (ab - ab[0]) % full, first + full]
    ia, ib = np.r_[ia, ia[0]], np.r_[ib, ib[0]]
    T, i, j = [], 0, 0
    while i < len(ia) - 1 or j < len(ib) - 1:
        if j == len(ib) - 1:
            go = True
        elif i == len(ia) - 1:
            go = False
        elif abs(ua[i + 1] - ub[j + 1]) < 1e-6:
            go = (key + i) % 2 == 0
        else:
            go = ua[i + 1] < ub[j + 1]
        if go:
            T.append((ia[i], ia[i + 1], ib[j]))
            i += 1
        else:
            T.append((ia[i], ib[j + 1], ib[j]))
            j += 1
    return T


def toes(m, level, side, row, stride):
    """Three pale nails round the front of the foot."""
    _, zf, zb, xo, xi = row
    zc, zr, xc, xr = (zf + zb) / 2, (zb - zf) / 2, (xo + xi) / 2, (xo - xi) / 2
    base = m.tag
    m.tag = base.split("+")[1] + ":rigid"
    for a in (-0.80, 0.0, 0.80):
        d = np.array([math.sin(a) * side, 0.0, -math.cos(a)])
        c = np.array([(xc + xr * 1.00 * math.sin(a)) * side, 0.0, zc - zr * 1.03 * math.cos(a) ** 0.8 + stride * 0.97])
        s = np.cross(UP, d)
        w = 0.145 if level == 0 else 0.15
        back = c - d * 0.10
        if level == 0:
            ring = np.array([back - s * w, back - s * w * 0.75 + UP * 0.19, back + UP * 0.29 - d * 0.03,
                             back + s * w * 0.75 + UP * 0.19, back + s * w])
        else:
            ring = np.array([back - s * w, back + UP * 0.27, back + s * w])
        fan(m, [ring], c + d * 0.12 + UP * 0.05, [lambda j: NAIL], d)
    m.tag = base


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 4.4, -2.0])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-2.0, -5.8, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) turns each of the three neck bones feed_neck / 3
# down and the head feed_head more (negative: lifted back on the neck).
FEED = {"feed_neck": 2.22, "feed_head": -0.65, "feed_crouch": 0.0}
# carry() works on bones named `neck`; this rig's neck root is neck_1
CARRY = ["neck_1", "head"]

BONES = [
    ("body", None, (0.0, 3.60, 0.20), 0.0),
    ("neck_1", "body", (0.0, 4.50, -2.25), 1.20),
    ("neck_2", "neck_1", (0.0, 5.45, -3.65), 1.10),
    ("neck_3", "neck_2", (0.0, 6.80, -4.75), 0.90),
    ("head", "neck_3", (0.0, 7.66, -5.98), 0.30),
    ("tail_1", "body", (0.0, 3.30, 3.35), 0.80),
    ("tail_2", "tail_1", (0.0, 3.10, 4.90), 0.80),
    ("tail_3", "tail_2", (0.0, 3.05, 6.20), 0.70),
    ("tail_4", "tail_3", (0.0, 3.16, 7.80), 0.50),
    ("leg_fl", "body", (-0.92, 3.40, -1.28), 0.90),
    ("leg_fl_low", "leg_fl", (-0.92, 1.70, -1.12), 0.45),
    ("leg_fr", "body", (0.92, 3.40, -1.28), 0.90),
    ("leg_fr_low", "leg_fr", (0.92, 1.70, -1.12), 0.45),
    ("leg_hl", "body", (-0.95, 3.50, 1.60), 0.90),
    ("leg_hl_low", "leg_hl", (-0.95, 1.72, 1.55), 0.45),
    ("leg_hr", "body", (0.95, 3.50, 1.60), 0.90),
    ("leg_hr_low", "leg_hr", (0.95, 1.72, 1.55), 0.45),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    BV, BT, loops = trunk(m, level)
    RANGES["neck"] = (0, m.nv)
    a = m.nv
    m.tag = "head"
    head(m, level)
    RANGES["head"] = (a, m.nv)
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        for fore, f in ((True, "f"), (False, "h")):
            a = m.nv
            m.tag = f"leg_{f}{s}+leg_{f}{s}_low"
            leg(m, level, side, fore, rest, BV, BT, loops[("fore" if fore else "hind", side)])
            RANGES[("fore_" if fore else "hind_") + s] = (a, m.nv)
    a = m.nv
    spines(m, level, BV, BT)
    RANGES["spines"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
