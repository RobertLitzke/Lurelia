"""Giraffe (bull), traced from refs/giraffe_sheet.jpeg (the user's four-view sheet).

Started from the vicuna (vicuna.py), the steep-necked grazer: the neck's
slices are cut square to its slope, each from a throat point to a crest
point, and the neck skin is tagged neck+head. The side panel was traced at
4.6 m nose to rump (5.26 m to the ossicone tips, a real bull); half-widths
from the top panel, checked on the front one (both make the body broad).

The reticulated coat is the body and neck skins themselves (`reticulate`):
each is laid out as a coarse ring grid and turned into its dual, so every
grid point is a patch, a polygon of dark brown, and a thin buff net runs
between neighbouring patches, about 5 cm wide. It costs about twelve
triangles a patch, which is where most of the ~1,500 near triangles go; at
~1,200 the patches had to be half a metre across and the body lost its
shape. The cow (giraffe_female.py) builds through the same code. The far
level has a plain coat.

The head is cut in vertical slices traced on the side panel, widths from the
front one: a long tapering head, eyes high and well back, a pale cheek and a
tan blaze and muzzle; leaf-shaped ears held out from behind the ossicones,
pale inside with dark hair across the middle; ossicones with dark tufts.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "giraffe"
TITLE = "Giraffe"
GAME_CREATURE = "giraffe"  # the library creature compare.py sets it against
# The voxel giraffe stands 4.96 m to its ossicone tips; the trace is 5.26 m
SCALE = 0.94
HEAD_FOCUS = tuple(np.array([0.0, 4.55, -2.55]) * SCALE)
# Pixel landmarks of each reference: the nose tip and the back of the rump,
# the ground line under the hooves. The sheet is 2576x1449. The side mask is
# the saturation cut with the head from the corner cut (the pale face and
# the ear fell out of the first); the top mask is the panel's clean upper
# half mirrored (the lower half takes the hooves and the shadow in).
REFS = {
    "side": dict(image="refs/giraffe_sheet.jpeg", crop=(1490, 40, 2190, 742), mask="refs/giraffe_side_mask.png",
                 nose_px=28, rump_px=616, ground_px=693, nose_z=-3.2, length=4.6),
    "top": dict(image="refs/giraffe_sheet.jpeg", crop=(190, 960, 1110, 1215), mask="refs/giraffe_top_mask.png",
                nose_px=15, rump_px=810, mid_px=135, nose_z=-3.2, length=4.6),
}

# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0

PATCH = rgb(162, 100, 56)       # the rich brown-orange patches (sampled from the flank)
PATCH_DARK = rgb(142, 84, 46)
LINE = rgb(212, 174, 124)       # the buff net between them, duller than the belly
COAT = rgb(196, 146, 94)        # the upper legs and the far level: patches and net seen together
BELLY = rgb(226, 206, 170)
LEG = rgb(218, 194, 152)        # the pale lower legs
FACE = rgb(200, 150, 96)
FACE_TOP = rgb(172, 114, 64)    # the forehead and the bridge
FACE_PALE = rgb(230, 206, 168)  # the cheeks and the lower jaw
MUZZLE = rgb(200, 146, 92)    # the tan nose and bridge
NOSE = rgb(112, 86, 68)
MANE = rgb(146, 88, 50)
EAR_IN = rgb(236, 224, 204)
TUFT = rgb(50, 38, 30)          # the tail's switch
HOOF = rgb(70, 56, 44)
OSSI = rgb(62, 46, 36)          # the dark tufts on the ossicones
EYE = rgb(14, 10, 10)
ACCENTS = [NOSE, TUFT, HOOF, OSSI, EYE]


# ------------------------------------------------------------------ body

BODY = [  # z, back, belly, half-width: side columns between the legs, widths from the top panel
    (-1.30, 3.05, 2.30, 0.36),  # the chest front, low: the neck carries the withers' height
    (-1.05, 3.55, 2.05, 0.52),
    (-0.70, 3.68, 1.90, 0.60),  # the shoulders
    (-0.30, 3.48, 1.78, 0.58),
    (0.15, 3.18, 1.74, 0.63),   # the barrel
    (0.60, 3.06, 1.74, 0.60),
    (1.05, 2.97, 1.98, 0.57),   # the haunch
    (1.38, 2.64, 2.12, 0.32),   # the back of the rump
]
BODY_FAR = (0, 2, 4, 6, 7)
BODY_NEAR = (0, 1, 2, 3, 4, 5, 6, 7)  # the coat's grid: a patch at every point


def section(top, bot, w, level=0):
    """Half-profile, spine to belly: a flat back, full upper ribs, the side,
    the belly falling in to the midline."""
    d = top - bot
    if level:
        return [(0, top), (0.86 * w, top - 0.14 * d), (w, top - 0.60 * d), (0, bot)]
    return [(0, top), (0.78 * w, top - 0.07 * d), (w, top - 0.42 * d), (0.74 * w, top - 0.84 * d), (0, bot)]


def belly_line(z):
    """Top of the pale underside along the body."""
    return float(np.interp(z, [-1.3, -0.9, 0.0, 0.9, 1.3], [2.40, 2.15, 1.95, 2.05, 2.25]))


NET_WIDTH = 0.035   # how far a patch's corner stands from the net's junction: the net is about 5 cm
NET_LIFT = 1.0  # times the bulge reticulate() reckons over each triangle


def body_colour(c, *_):
    x, y, z = c
    return mix(LINE, BELLY, smooth(belly_line(z) + 0.05, belly_line(z) - 0.10, y))


def body(m, level, shell=False):
    rows = [BODY[i] for i in (BODY_FAR if level else BODY_NEAR)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, level))]) for z, top, bot, w in rows]
    kw = dict(start=(0, 2.70, -1.40), end=(0, 2.40, 1.45), jitter=0.007, organic=ORGANIC)
    if level:
        skin(m, rings, lambda c, *_: mix(COAT, BELLY, smooth(belly_line(c[2]) + 0.05, belly_line(c[2]) - 0.10, c[1])),
             **kw)
        return
    if shell:  # the plain surface, for what lies inside it
        skin(m, rings, lambda *_: COAT, **kw)
        return
    under = [mesh_of(neck, 0, True)]
    coated(m, rings, lambda p: p[1] > belly_line(p[2]) and not inside(p, under), body_colour, **kw)


# ------------------------------------------------------------------ coat

def reticulate(V, T, dark, colour, line, width, lift=0.0):
    """The reticulated coat, as a skin of its own: the dual of the closed
    triangle mesh (V, T). Each vertex becomes a patch, a polygon with a
    corner near the centre of each triangle round it; each edge becomes a thin
    strip of the net between the two patches either side, and each triangle a
    little three-way junction of the net. So the net is a face or two wide and
    as thin as `width`, at about twelve triangles a patch. colour(v) is a
    patch's colour, line(a, b) the net's between patches a and b.
    Junctions sit `lift` out from the triangle's plane, which keeps the coat
    from shrinking inside the traced outline. A patch that is not dark[v]
    (the pale belly, or hidden) is plain: it has no net round it, its
    corners shared with its plain neighbours'."""
    V = np.asarray(V, float)
    T = [tuple(int(i) for i in t) for t in T]
    N = [unit(np.cross(V[b] - V[a], V[c] - V[a])) for a, b, c in T]
    VN = np.zeros_like(V)
    for (a, b, c), n in zip(T, N):
        VN[[a, b, c]] += n
    VN = VN / np.maximum(np.linalg.norm(VN, axis=1, keepdims=True), 1e-9)
    # each junction raised to where the surface the grid stands for would be:
    # the triangle's centre lies under it by about how far its corners'
    # tangent planes stand over that centre
    Q = []
    for t, n in zip(T, N):
        c = V[list(t)].mean(0)
        h = np.mean([(V[v] - c) @ VN[v] for v in t])
        Q.append(c + n * (lift * h + 0.0))
    out_v, out_t, out_c, ref = [], [], [], []
    corner = {}

    def at(f, a):  # the corner of patch a at triangle f; plain patches share one there
        k = (f, a if dark[a] else -1)
        if k not in corner:
            if dark[a]:
                d = V[a] - Q[f]
                p = Q[f] + d * min(0.45, width / max(np.linalg.norm(d), 1e-9))
            else:
                p = Q[f]
            corner[k] = len(out_v)
            out_v.append(p)
        return corner[k]

    def tri(a, b, c, col, n):  # drops the ones two plain patches closed up
        if len({a, b, c}) == 3:
            out_t.append((a, b, c))
            out_c.append(col)
            ref.append(n)

    nxt = {}  # (vertex, its next neighbour round it) -> triangle, in winding order
    edge = {}
    for f, (a, b, c) in enumerate(T):
        for x, y, z in ((a, b, c), (b, c, a), (c, a, b)):
            nxt[(x, y)] = (f, z)
            edge[(x, y)] = f
    # junctions
    for f, (a, b, c) in enumerate(T):
        tri(at(f, a), at(f, b), at(f, c), line(a, b, c), N[f])
    # strips, once per edge
    for (x, y), f in edge.items():
        if x > y or (y, x) not in edge:
            continue
        g = edge[(y, x)]
        n = unit(N[f] + N[g])
        tri(at(f, x), at(g, x), at(g, y), line(x, y), n)
        tri(at(f, x), at(g, y), at(f, y), line(x, y), n)
    # patches
    seen = set()
    for (x, y) in list(nxt):
        if x in seen:
            continue
        seen.add(x)
        ring, cur = [], y
        while True:
            f, z = nxt[(x, cur)]
            ring.append(f)
            cur = z
            if cur == y or len(ring) > 40:
                break
        cs = [at(f, x) for f in ring]
        n = unit(sum(N[f] for f in ring))
        for k in range(1, len(cs) - 1):
            tri(cs[0], cs[k], cs[k + 1], colour(x), n)
    P = np.array(out_v)
    for k, (a, b, c) in enumerate(out_t):
        if np.cross(P[b] - P[a], P[c] - P[a]) @ ref[k] < 0:
            out_t[k] = (a, c, b)
    return P, np.array(out_t, int), out_c


def inside(p, meshes):
    """Whether p is inside any of the closed meshes (V, T): an odd count of
    crossings along a ray."""
    d = unit(np.array([0.31, 0.83, 0.47]))
    for V, T in meshes:
        P = V[T]
        e1, e2 = P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]
        h = np.cross(d, e2)
        det = np.einsum("ij,ij->i", e1, h)
        ok = np.abs(det) > 1e-12
        inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
        s = p - P[:, 0]
        bu = np.einsum("ij,ij->i", s, h) * inv
        q = np.cross(s, e1)
        bv = (q @ d) * inv
        dist = np.einsum("ij,ij->i", e2, q) * inv
        if (ok & (bu >= 0) & (bv >= 0) & (bu + bv <= 1) & (dist > 0)).sum() % 2:
            return True
    return False


def mesh_of(fn, level, *args):
    """What fn(m, level, *args) adds, as one closed (V, T), on a scratch model."""
    t = Model()
    fn(t, level, *args)
    V, T, _ = t.arrays()
    return V, T


def coated(m, rings, patch, under, **kw):
    """skin() laid out as a coarse grid, then turned into its reticulated
    coat (reticulate): every grid point a patch. patch(p) says whether the
    point at p carries a patch; one that does not (the pale belly) takes
    under(p), and the net between two such is the same."""
    tmp = Model()
    skin(tmp, rings, lambda *_: np.zeros(3), **kw)
    V, T = tmp.V[0], tmp.T[0]
    dark = [bool(patch(p)) for p in V]
    tones = [np.clip(mix(PATCH, PATCH_DARK, 0.5 + 0.5 * hash3(np.array([abs(p[0]), p[1], p[2]]) * 5.7)) *
                     (1 + 0.07 * hash3(np.array([abs(p[0]), p[1], p[2]]) * 2.9 + 4.0)), 0, 1) for p in V]

    def colour(a):
        return tones[a] if dark[a] else under(V[a])

    def line(*ab):
        if any(dark[a] for a in ab):
            return LINE * (1 + 0.03 * hash3(np.abs(V[list(ab)].mean(0)) * 4.3))
        return under(V[list(ab)].mean(0))

    P, T2, C = reticulate(V, T, dark, colour, line, NET_WIDTH, lift=NET_LIFT)
    m.add(P, T2, C)


# ------------------------------------------------------------------ neck, mane

NECK = [  # throat (z, y), crest (z, y), half-width: slices square to the neck's 52-degree slope
    ((-1.33, 2.85), (-0.50, 3.50), 0.44),   # inside the chest and withers
    ((-1.56, 3.15), (-0.84, 3.70), 0.33),
    ((-1.70, 3.38), (-1.08, 3.86), 0.28),
    ((-1.86, 3.66), (-1.31, 4.09), 0.25),
    ((-2.07, 4.02), (-1.58, 4.40), 0.23),
    ((-2.20, 4.33), (-1.86, 4.70), 0.17),   # on into the back of the head
]
NECK_FAR = (0, 1, 3, 4, 5)
NECK_NEAR = (0, 1, 3, 4, 5)  # the coat's grid
NECK_END = (0.0, 4.58, -2.22)


def neck_half(h, w, level=0):
    return [(0.0, h), (0.86 * w, 0.30 * h), (0.92 * w, -0.40 * h), (0.0, -h)]


def neck_slice(row, level=0):
    (zt, yt), (zc, yc), w = row
    t, c = np.array([0.0, yt, zt]), np.array([0.0, yc, zc])
    a = unit(c - t)
    o = (t + c) / 2
    h = np.linalg.norm(c - t) / 2
    return np.array([o + np.array([x, 0.0, 0.0]) + a * s for x, s in full_ring(neck_half(h, w, level))])


def neck(m, level, shell=False):
    rows = [NECK[i] for i in (NECK_FAR if level else NECK_NEAR)]
    rings = [neck_slice(r, level) for r in rows]
    kw = dict(end=NECK_END, jitter=0.006, seed=1, organic=ORGANIC)
    if level:
        skin(m, rings, lambda *_: COAT, **kw)
        return
    kw["start"] = (0.0, 3.05, -0.95)  # closed inside the chest
    if shell:
        skin(m, rings, lambda *_: COAT, **kw)
        return
    under = [mesh_of(body, 0, True), mesh_of(head, 0, True)]
    coated(m, rings, lambda p: not inside(p, under), lambda p: LINE, **kw)


MANE_ROWS = [  # along the crest from the withers to the poll: share of the way, height of the brush
    (0.03, 0.04), (0.30, 0.11), (0.65, 0.12), (1.0, 0.05),
]


def crest_at(f):
    """The crest line from slice 1 to slice 4, with the across direction there."""
    pts = [np.array([0.0, yc, zc]) for (_, _), (zc, yc), _ in NECK[1:6]]
    s = f * (len(pts) - 1)
    i = min(int(s), len(pts) - 2)
    p = pts[i] + (pts[i + 1] - pts[i]) * (s - i)
    (zt, yt), (zc, yc), _ = NECK[1 + i]
    return p, unit(np.array([0.0, yc - yt, zc - zt]))


def mane(m, level):
    """A short upright brush along the crest: a thin three-point fin, its
    root sunk into the crest."""
    if level:
        return  # the far level paints no mane
    rows = MANE_ROWS
    rings = []
    for f, hgt in rows:
        p, a = crest_at(f)
        rings.append(np.array([p - a * 0.05 + np.array([0.028, 0.0, 0.0]), p + a * hgt, p - a * 0.05 - np.array([0.028, 0.0, 0.0])]))
    skin(m, rings, lambda c, i, j: MANE * (0.92 if j == 1 else 1.0))  # open ends: sunk in the withers, behind the head


# ------------------------------------------------------------------ head

HEAD_BACK = np.array([0.0, 4.62, -2.15])
HEAD_NOSE = np.array([0.0, 4.18, -3.20])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


HEAD = [  # z, top, bottom, half-width: vertical slices, traced on the side and front panels
    (-2.20, 4.94, 4.46, 0.17),   # the poll and the jaw's angle, the throat running on below
    (-2.38, 4.99, 4.37, 0.23),   # under the ossicones
    (-2.56, 4.97, 4.30, 0.27),   # through the eyes, set high and well back
    (-2.70, 4.90, 4.26, 0.22),   # the forehead falling to the bridge
    (-2.84, 4.74, 4.23, 0.16),
    (-2.98, 4.58, 4.20, 0.125),  # the long narrow muzzle
    (-3.10, 4.47, 4.20, 0.110),  # the nostrils
    (-3.19, 4.42, 4.24, 0.085),  # the blunt end of the nose
]
HEAD_FAR = (0, 2, 4, 7)
HEAD_TIP = "flat"


def head_half(top, bot, w, level=0):
    """Top, the flat of the forehead, the eye line, the cheek, the jaw, the
    under-jaw: a long head with a flat face and a deep jaw."""
    d = top - bot
    if level:
        return [(0, top), (0.86 * w, top - 0.30 * d), (0.78 * w, top - 0.80 * d), (0, bot)]
    return [(0, top), (0.62 * w, top - 0.05 * d), (w, top - 0.38 * d), (0.92 * w, top - 0.66 * d),
            (0.50 * w, bot + 0.04 * d), (0, bot)]


def head_slice(z):
    """The traced section (top, bottom, half-width) at z."""
    zs = [r[0] for r in HEAD][::-1]
    return [float(np.interp(z, zs, [r[k] for r in HEAD][::-1])) for k in (1, 2, 3)]


EYE_S = 0.39
EYE_UP = 0.0  # views.py: the eye is cast at EYE_LIFT above the axis, below
EYE_LIFT = 0.23
EYE_SIZE = (0.085, 0.048)


def head(m, level, shell=False):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(head_half(top, bot, w, level))]) for z, top, bot, w in rows]

    def col(c, i, j):
        x, y, z = c
        top, bot, w = head_slice(z)
        r = (y - bot) / max(top - bot, 1e-6)
        if i >= len(rows) - 1:  # the end of the nose: tan, two dark nostrils high on its sides
            return NOSE if (r > 0.45 and abs(x) > 0.03) else MUZZLE
        muzzle = smooth(-2.80, -3.00, z)
        if r > 0.82 and abs(x) < 0.62 * w:
            return mix(FACE_TOP, MUZZLE, muzzle)  # the tan blaze down the forehead and bridge
        if muzzle > 0.5 and r > 0.30:
            return MUZZLE
        if r < 0.22 and z < -2.95:
            return MUZZLE * 0.92  # the chin
        if z > -2.50 and 0.20 < r < 0.62 and hash3(np.array([abs(x), y, z]) * 9.1) > 0.15:
            return FACE  # the few tan spots behind the eye
        if r > 0.74:
            return FACE
        return FACE_PALE  # the pale cheek, round the eye and down the jaw

    skin(m, rings, col, start=(0.0, 4.60, -2.05), end=HEAD_TIP, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.5 * ORGANIC)
    if shell:
        return

    # Eyes: dark almonds seated from the side, a quarter forward, the middle raised
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    V, T, C = [], [], []
    for side in (-1, 1):
        q = head_at(EYE_S) + UP * EYE_LIFT
        c, n = surface_hit(HV, HT, q + np.array([0.8 * side, 0.0, 0.0]), np.array([-float(side), 0.0, 0.0]))
        if c is None:
            continue
        o = unit(n * 0.8 + t * 0.2)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        c = c + o * 0.006
        i = len(V)
        L, H = EYE_SIZE
        if level == 0:  # a six-point almond domed in the middle
            ring = [(1.0, -0.1), (0.45, 0.9), (-0.45, 0.85), (-0.85, 0.0), (-0.45, -0.8), (0.45, -0.85)]
            V += [c + tt * L * x + vv * H * y for x, y in ring] + [c + o * 0.010]
            T += [(i + q, i + (q + 1) % 6, i + 6) for q in range(6)]
            C += [EYE] * 6
        else:
            V += [c + tt * L, c + vv * H, c - tt * L * 0.8, c - vv * H]
            T += [(i, i + 1, i + 2), (i, i + 2, i + 3)]
            C += [EYE] * 2
    # each eye wound to face out: Model.add orients a part by its volume about the origin
    for k in range(len(T)):
        a, b, cc = T[k]
        P = [V[a], V[b], V[cc]]
        nn = np.cross(P[1] - P[0], P[2] - P[0])
        if nn[0] * np.sign(sum(p[0] for p in P)) < 0:
            T[k] = (a, cc, b)
    m.add(V, T, C)
    if (m.T[-1][0] - (m.nv - len(V)) != np.array(T[0])).any():
        m.T[-1] = m.T[-1][:, ::-1]  # an open dome's volume says nothing: keep them facing out
    ossicones(m, level)


OSSI_BASE = np.array([0.11, 4.88, -2.37])
OSSI_TIP = np.array([0.145, 5.24, -2.40])
OSSI_SHAFT, OSSI_KNOB = 0.085, 0.092  # radii; the cow's are a thinner shaft and a broader tuft


def ossicones(m, level):
    """Two horns on the crown, sunk into the skull: a hair-covered shaft,
    narrowing, then a dark tuft wider than it on top."""
    for side in (-1, 1):
        s3 = np.array([side, 1.0, 1.0])
        base, tip = OSSI_BASE * s3, OSSI_TIP * s3
        fr = path_frames([base, tip])[0]
        rows = [(0.0, OSSI_SHAFT), (0.62, OSSI_SHAFT * 0.72), (0.84, OSSI_KNOB)] if level == 0 else \
            [(0.0, OSSI_SHAFT), (0.80, OSSI_KNOB)]
        rings = [place(base + (tip - base) * s, fr[1], fr[2], poly(4, r, r, math.pi / 4)) for s, r in rows]
        m_tag, m.tag = m.tag, "head:rigid"
        skin(m, rings, lambda c, i, j: OSSI if i >= len(rings) - 2 else FACE_TOP, end=tip)
        m.tag = m_tag


EAR_BASE = np.array([0.17, 4.86, -2.24])
EAR_TIP = np.array([0.58, 5.03, -1.99])
EAR_DARK = rgb(122, 104, 90)  # the hair inside the hollow


def ear(m, level, side):
    """A large leaf-shaped ear held out sideways and a little up and back,
    from behind the ossicones: the hollow opens forward and out, pale with a
    dark centre; the back is tan."""
    s3 = np.array([side, 1.0, 1.0])  # side -1 is the left (-x)
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    L = np.linalg.norm(tip - base)
    out = np.array([float(side), 0.0, 0.0])
    want = np.array([0.0, 0.05, -1.0]) + out * 0.55
    face = unit(want - axis * (want @ axis))
    across = unit(np.cross(axis, face))
    base = base - axis * L * 0.15  # sunk into the skull
    L *= 1.15
    rows = [(0.0, 0.045, 0.03), (0.30, 0.120, 0.045), (0.60, 0.115, 0.040), (0.85, 0.060, 0.025)]
    if level:
        rows = [rows[0], rows[2]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w, c - face * th * 0.25, c - across * w, c - face * th]))

    def col(c, i, j):
        if j in (0, 1) and i >= 1:
            return EAR_DARK if (i == 1 and level == 0) else EAR_IN  # the dark hair across the middle
        return FACE

    skin(m, rings, col, start=base - axis * 0.02, end=base + axis * L)  # closed, so Model.add can tell out from in


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs; the far
# fore and far hind step forward together (leg()), as the sheet's pacing bull.

FORE = [
    (0.24, -0.78, 2.55, 0.115, 0.20, 0.20),   # inside the shoulder
    (0.26, -0.70, 1.85, 0.090, 0.15, 0.13),   # the forearm, under the elbow
    (0.27, -0.63, 1.04, 0.072, 0.100, 0.090), # the knee, a knob
    (0.27, -0.62, 0.86, 0.050, 0.065, 0.060), # the slim cannon
    (0.27, -0.61, 0.30, 0.055, 0.072, 0.072), # the fetlock
    (0.27, -0.63, 0.13, 0.055, 0.080, 0.060), # the top of the hoof
    (0.27, -0.68, 0.00, 0.065, 0.120, 0.060), # the sole
]
HIND = [
    (0.32, 1.00, 2.50, 0.145, 0.26, 0.24),    # inside the haunch
    (0.40, 1.20, 1.78, 0.090, 0.15, 0.14),    # the gaskin, the stifle in front
    (0.45, 1.37, 1.30, 0.068, 0.085, 0.120),  # the hock, pointed behind
    (0.45, 1.36, 1.12, 0.050, 0.062, 0.068),
    (0.45, 1.36, 0.30, 0.055, 0.072, 0.072),
    (0.45, 1.34, 0.13, 0.055, 0.080, 0.060),
    (0.45, 1.29, 0.00, 0.065, 0.120, 0.060),
]
LEG_FAR = (0, 2, 4, 6)  # the knee and hock rows at both levels
LEG_SIDES = 5


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in LEG_FAR]
    # side -1 is the near side in the side view: the far legs a step forward
    stride = 0.0 if (side < 0 or rest) else (-0.43 if fore else -0.72)
    top = 2.3
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides + (math.pi / 2 if sides % 2 else 0.0)
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:  # the sole, flat on the ground
            ring = np.array([p + np.array([1.0, 0, 0]) * xx + np.array([0, 0, 1.0]) * zz for xx, zz in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)

    def col(c, i, j):
        if c[1] < 0.15:
            return HOOF
        up = COAT if level else (PATCH if hash3(np.abs(c) * 4.1) > -0.1 else LINE)  # blotched to the knee
        return mix(LEG, up, smooth(0.95, 1.25, c[1]))

    skin(m, rings, col, end="flat", jitter=0.004 if level == 0 else 0.0, seed=3 + side, organic=0.8 * ORGANIC)


TAIL = [((0.0, 2.50, 1.30), 0.050), ((0.0, 1.95, 1.50), 0.038), ((0.0, 1.50, 1.56), 0.040),
        ((0.0, 1.38, 1.58), 0.10)]
TAIL_TIP = (0.0, 0.96, 1.64)


def tail(m, level):
    """A thin tail hanging close to the rump, ending in a dark switch."""
    pts = TAIL
    path = [np.array(p) for p, _ in pts]
    fr = path_frames(path, flip_up=False)
    if level:
        pts = [pts[0], pts[2], pts[3]]
        path = [np.array(p) for p, _ in pts]
        fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w, math.pi / 4)) for p, (t, u, v), (_, w) in zip(path, fr, pts)]
    skin(m, rings, lambda c, i, j: TUFT if i >= len(pts) - 2 else COAT, end=TAIL_TIP, seed=7)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the base of the neck, the neck by a
    share that grows with height."""
    pivot = np.array([0.0, 3.10, -1.00])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(3.2, 4.4, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/giraffe.json): bone, parent, joint in
# metres on the traced rest pose, and the blend past the joint in game metres
# (export.py reads blends on the scaled model).
BONES = [
    ("body", None, (0.0, 2.70, 0.0), 0.0),
    ("neck", "body", (0.0, 3.05, -1.05), 0.40),
    ("head", "neck", (0.0, 4.40, -1.98), 0.18),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.05),
    ("ear_r", "head", tuple(EAR_BASE), 0.05),
    ("leg_fl", "body", (-0.26, 2.30, -0.74), 0.20),
    ("leg_fl_low", "leg_fl", (-0.27, 1.02, -0.63), 0.10),
    ("leg_fr", "body", (0.26, 2.30, -0.74), 0.20),
    ("leg_fr_low", "leg_fr", (0.27, 1.02, -0.63), 0.10),
    ("leg_hl", "body", (-0.36, 2.30, 1.06), 0.20),
    ("leg_hl_low", "leg_hl", (-0.45, 1.28, 1.36), 0.10),
    ("leg_hr", "body", (0.36, 2.30, 1.06), 0.20),
    ("leg_hr_low", "leg_hr", (0.45, 1.28, 1.36), 0.10),
    ("tail", "body", (0.0, 2.45, 1.36), 0.08),
]
# The graze motor's 1.3 rad only swings a neck raised 56 degrees to 18 below
# level, so a giraffe browses: the nose ends about 1.3 m up, 2.2 m ahead of
# the fore hooves, whatever feed_head is (1.2-1.5 m from -0.6 to +0.55, the
# face tucking back past 0). -0.3 holds the face 60 degrees down; no crouch,
# which only bent the long legs.
FEED = {"feed_head": -0.30, "feed_crouch": 0.0}


def build(level=0, head_turn=12.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("mane", "neck+head", mane, ()),
             ("head", "head", head, ()), ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    for s in ("l", "r"):
        side = -1 if s == "l" else 1
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    marks += [("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        if name == "head":
            m.tag = "head"
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        print("  per part:", {k: b - a for k, (a, b) in RANGES.items()})
