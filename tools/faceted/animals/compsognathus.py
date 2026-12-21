"""Compsognathus, traced from refs/compsognathus_sheet_2.jpg (the user's four-view sheet, 2576x1449).

A copy of the gallimimus (gallimimus.py: the knee row, the far level's
picks, the S neck on a path) with every table retraced. Follows the user's second
sheet, the yellow-orange animal with dark green bands; the older plain tan
sheet (compsognathus_sheet.jpg) is superseded.

Units: the animal is traced at its real size, 1.0 m from the snout to the
tail tip, but the tables are written at U = 5.5 times that, the size the
gallimimus is built at, so the gallimimus's eye, toe, claw and mottle numbers
carry over unchanged. `REAL` = 1/U brings a build back to metres and
`SCALE` = REAL x the size chosen against the voxel animal. The REFS are in
the same units (length 5.5), which overlay.py expects, since it divides SCALE
back out.

Panels (crop on the full sheet) and cuts: side 1340,140,2500,760 and top
180,930,1290,1290, both `--bg sat`.

Markings: the green bands are painted by position (`stripe`), as on the
raccoon and skunk: a dorsal line from the snout over the crown, down the
back of the neck, the back and the tail, with dagger-shaped bars hanging off
it at the sheet's spacing. The bars' edges are cut into the faces with
`kit.split_at` at the near level.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "compsognathus"
TITLE = "Compsognathus"
GAME_CREATURE = "compsognathus"
U = 5.5  # work units per traced metre
REAL = 1.0 / U


def _u(*v):
    return tuple(x * U for x in v)


# The voxel model is centred on its bounding box with its hips 0.115 m ahead
# of the middle; the trace's hips are 0.07 m ahead of the middle, so build()
# moves the model forward by Z0 (work units).
Z0 = 0.045 * U
REFS = {
    "side": dict(image="refs/compsognathus_sheet_2.jpg", crop=(1340, 140, 2500, 760), nose_px=35, rump_px=1133,
                 ground_px=596, nose_z=-0.5 * U - Z0, length=1.0 * U, bg="sat", build=dict(pose="sheet")),
    "top": dict(image="refs/compsognathus_sheet_2.jpg", crop=(180, 930, 1290, 1290), nose_px=28, rump_px=1058,
                mid_px=168, nose_z=-0.5 * U - Z0, length=1.0 * U, bg="sat", build=dict(pose="sheet")),
}
# The sheet's animal at 1.0 m is 0.51 m to the crown and 0.34 m over the
# hips. The voxel one is 1.11 m long and 0.40 m to the crown: longer and
# lower. The two measures pull opposite ways (1.11 in length, 0.78 in
# height), so the real size is kept: SIZE 1.0.
SIZE = 1.0
SCALE = REAL * SIZE
HEAD_FOCUS = (0.0, 0.47 * U, -0.40 * U - Z0)
ORGANIC = 1.0


# From the side panel: a golden-yellow hide in painted facets, lighter and
# more orange ones; dark green bands; a cream throat, jaw and belly; the shins
# browner; the feet dark brown; dark claws.
HIDE = rgb(206, 152, 62)
HIDE_LIGHT = rgb(226, 192, 98)
HIDE_DARK = rgb(178, 112, 46)
GREEN = rgb(88, 104, 64)
GREEN_DARK = rgb(70, 86, 58)
PALE = rgb(214, 196, 146)
FACE = rgb(196, 140, 58)
LEG = rgb(190, 132, 56)
SHIN = rgb(162, 110, 52)
SHIN_FAR = rgb(110, 78, 46)
FOOT = rgb(96, 72, 48)
CLAW = rgb(60, 46, 38)
MOUTH = rgb(92, 58, 36)
LID = rgb(150, 88, 40)
EYE = rgb(22, 16, 12)
ACCENTS = [LID, EYE, MOUTH, CLAW]


def mottle(c, base, k=1.0):
    """The sheet's patchwork: some faces lighter, some more orange."""
    h = hash3(np.asarray(c) * 1.9 + 2.3)
    if h > 0.45:
        return mix(base, HIDE_LIGHT, 0.65 * k)
    if h < -0.50:
        return mix(base, HIDE_DARK, 0.6 * k)
    return base


# ------------------------------------------------------------------ body
# Traced metres, scaled to work units below.

BODY = [_u(z, t, b, w) + (k,) for z, t, b, w, k in [  # z, top, bottom, half-width, keel
    (-0.290, 0.335, 0.282, 0.036, 0.50),  # chest front, inside the neck
    (-0.245, 0.370, 0.257, 0.055, 0.42),  # rings 1-4 stand on the green bars' centres
    (-0.190, 0.386, 0.243, 0.066, 0.42),
    (-0.135, 0.387, 0.242, 0.067, 0.50),
    (-0.060, 0.380, 0.247, 0.075, 0.58),  # the haunch
    (0.020, 0.362, 0.265, 0.063, 0.58),
    (0.070, 0.350, 0.280, 0.046, 0.58),  # into the tail
]]
NEAR_BODY = (0, 1, 2, 3, 4, 5, 6)
FAR_BODY = (0, 2, 4, 6)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.90 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


TAIL = [_u(*r) for r in [  # z, top, bottom, half-width: from inside the rump to the tip
    (0.050, 0.356, 0.275, 0.050),
    (0.110, 0.347, 0.288, 0.035),  # rings 1-5 carry the tail's bars
    (0.180, 0.343, 0.299, 0.025),
    (0.260, 0.339, 0.309, 0.018),
    (0.340, 0.335, 0.315, 0.012),
    (0.420, 0.323, 0.311, 0.008),
]]
TAIL_TIP = _u(0.0, 0.294, 0.500)

# the back's top line and the depth to the belly, for the stripes
_TOP_Z = [r[0] for r in BODY[1:5]] + [r[0] for r in TAIL[1:]] + [TAIL_TIP[2]]
_TOP_Y = [r[1] for r in BODY[1:5]] + [r[1] for r in TAIL[1:]] + [TAIL_TIP[1] + 0.006 * U]
_BOT_Y = [r[2] for r in BODY[1:5]] + [r[2] for r in TAIL[1:]] + [TAIL_TIP[1] - 0.006 * U]
_W = [r[3] for r in BODY[1:5]] + [r[3] for r in TAIL[1:]] + [0.002 * U]

# Bars. A bar narrower than the faces under it falls inside them, and
# split_at never sees it (no vertex lies in it); the cuts that do work cost
# 150 triangles, far over the 614 budget. So the bars stand on the rings:
# each ring's top points carry a bar, and only the triangles with an edge on
# that ring (centroid within a third of the way to the next ring) take the
# green. The organic diagonals make those ragged daggers, as the sheet's
# painted bars are. Each bar is (z, half-width), the half-width 0.42 of the
# gap to the nearer neighbouring ring.
def _bars(zs, ends):
    zs = sorted(zs)
    allz = sorted(zs + list(ends))
    out = []
    for z in zs:
        i = allz.index(z)
        gap = min(allz[i] - allz[i - 1] if i else 9, allz[i + 1] - allz[i] if i + 1 < len(allz) else 9)
        out.append((z / U, 0.42 * gap / U))
    return out


BARS = _bars([BODY[i][0] for i in (1, 2, 3, 4)] + [TAIL[i][0] for i in (1, 2, 3, 4, 5)],
             (BODY[0][0], BODY[5][0], TAIL[0][0], TAIL_TIP[2]))
STRIPE_CUT = False


def stripe(c):
    """+ on the green: a dorsal band about a third of the back's width, and the
    bars hanging off it down the sides."""
    z, y = c[2] / U, c[1] / U
    top = float(np.interp(c[2], _TOP_Z, _TOP_Y)) / U
    bot = float(np.interp(c[2], _TOP_Z, _BOT_Y)) / U
    w = float(np.interp(c[2], _TOP_Z, _W)) / U
    t = (top - y) / max(top - bot, 1e-6)  # 0 at the spine, 1 at the belly
    band = 0.32 * w - abs(c[0] / U) if t < 0.3 else -1.0
    reach = 0.62 if z < 0.0 else 0.80  # bars run further down the slim tail
    bar = max(hw * (1.0 - 0.5 * t / reach) - abs(z - zc) if t < reach else -1.0 for zc, hw in BARS)
    return max(band, bar)


def body_colour(c, *_):
    under = np.interp(c[2], [-0.30 * U, -0.10 * U, 0.05 * U, 0.30 * U], [0.275 * U, 0.268 * U, 0.29 * U, 0.31 * U])
    base = mix(PALE, HIDE, smooth(under - 0.03 * U, under + 0.04 * U, c[1]))
    base = mottle(c, base, smooth(under - 0.03 * U, under + 0.03 * U, c[1]))
    if stripe(c) > 0:
        return mix(GREEN, GREEN_DARK, 0.5 + 0.5 * hash3(np.asarray(c) * 2.7))
    return base


def _cut(m, rings, colour, level, where, **kw):
    """skin() into a scratch model, cut along the bars' edges at the near level, then colour."""
    tmp = Model()
    skin(tmp, rings, colour, **kw)
    V, T, _ = tmp.arrays()
    if level == 0 and STRIPE_CUT:
        V, T = split_at(V, T, stripe, 0.0, where)
    tone = 0.03 + 0.06 * kw.get("organic", 0.0)
    m.add(V, T, [np.clip(colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


def body(m, level):
    rows = [BODY[i] for i in (NEAR_BODY if level == 0 else FAR_BODY)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    _cut(m, rings, body_colour, level, lambda P: P[1] > 0.30 * U and P[2] > -0.28 * U,
         start=_u(0, 0.31, -0.30), end=_u(0, 0.315, 0.085), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


def tail(m, level):
    rows = [TAIL[i] for i in ((0, 1, 2, 3, 4, 5) if level == 0 else (0, 2, 4, 5))]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.72 * w, top - 0.16 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.86 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    _cut(m, rings, body_colour, level, lambda P: P[2] > 0.0, start="flat", end=TAIL_TIP,
         jitter=0.006 if level == 0 else 0.0, seed=5, organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

# The S neck along a path from inside the chest to inside the head: centre
# (z, y), then half-width, the crest side and the throat side, square to the
# path (metres).
NECK = [(_u(*p), w * U, a * U, b * U) for p, w, a, b in [
    ((-0.250, 0.315), 0.034, 0.038, 0.038),  # deep in the chest, inside the body skin
    ((-0.285, 0.347), 0.034, 0.040, 0.040),
    ((-0.310, 0.388), 0.028, 0.032, 0.031),
    ((-0.326, 0.428), 0.027, 0.029, 0.028),
    ((-0.340, 0.470), 0.025, 0.026, 0.024),  # inside the head's back
]]
FAR_NECK = (0, 2, 4)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.70, a * 0.74), (w, a * 0.05), (w * 0.88, -b * 0.52), (w * 0.50, -b * 0.90), (0.0, -b)]


def _neck_s():
    path = [np.array([0.0, y, z]) for (z, y), *_ in NECK]
    L = np.cumsum([0.0] + [float(np.linalg.norm(path[i + 1] - path[i])) for i in range(len(path) - 1)])
    return L / L[-1]


NECK_BARS = tuple(_neck_s()[i] for i in (1, 3))  # the near level's inner rings
NECK_GAP = float(min(np.diff(_neck_s()[[0, 1, 3, 4]])))


def _neck_frame():
    path = [np.array([0.0, y, z]) for (z, y), *_ in NECK]
    return path, path_frames(path)


def _neck_at(c):
    """Share along the neck's path (0 at the chest) and height toward the crest (1) or throat (-1)."""
    c = np.asarray(c)
    path, fr = _neck_frame()
    best = None
    L = np.cumsum([0.0] + [float(np.linalg.norm(path[i + 1] - path[i])) for i in range(len(path) - 1)])
    for i in range(len(path) - 1):
        a, b = path[i], path[i + 1]
        t = float(np.clip((c - a) @ (b - a) / ((b - a) @ (b - a)), 0, 1))
        p = a + (b - a) * t
        dist = float(np.linalg.norm(c - p))
        if best is None or dist < best[0]:
            v = fr[i][2] * (1 - t) + fr[i + 1][2] * t
            r = NECK[i][2] * (1 - t) + NECK[i + 1][2] * t
            best = (dist, (L[i] + (L[i + 1] - L[i]) * t) / L[-1], unit(v), p, r)
    _, s, v, p, r = best
    return s, float((c - p) @ v) / r


def neck_stripe(c):
    """+ on the green: the crest line, and bars hanging from it on the inner
    rings (as on the body, on the rings' points: a third of the way to the next)."""
    s, up = _neck_at(c)
    bar = max(0.30 * NECK_GAP - abs(s - b) for b in NECK_BARS)
    return max(up - 0.86, bar if up > -0.1 else -1.0)


def neck_colour(c, *_):
    s, up = _neck_at(c)
    if up < -0.15:
        return mix(PALE, FACE, 0.15) if up < -0.45 else mix(PALE, HIDE, 0.55)
    if neck_stripe(c) > 0:
        return mix(GREEN, GREEN_DARK, 0.5 + 0.5 * hash3(np.asarray(c) * 2.7))
    return mottle(c, HIDE, 0.5)


def neck(m, level):
    rows = [NECK[i] for i in ((0, 1, 3, 4) if level == 0 else FAR_NECK)]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path), rows)]
    tmp = Model()
    kw = dict(start=np.array(_u(0.0, 0.29, -0.22)), end="flat", jitter=0.006 if level == 0 else 0.0, seed=1,
              organic=ORGANIC)
    skin(tmp, rings, neck_colour, **kw)
    V, T, _ = tmp.arrays()
    if level == 0 and STRIPE_CUT:
        V, T = split_at(V, T, neck_stripe, 0.0, lambda P: _neck_at(P)[1] > 0.0)
    tone = 0.03 + 0.06 * ORGANIC
    m.add(V, T, [np.clip(neck_colour(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


HEAD_BACK = np.array(_u(0.0, 0.478, -0.330))
HEAD_NOSE = np.array(_u(0.0, 0.452, -0.500))


def _head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_at(s):
    """For views.py's eye.png: the axis point in the built model's frame (less Z0)."""
    return _head_at(s) - np.array([0.0, 0.0, Z0])


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.45 * w, 0.95 * a), (brow * w, 0.66 * a), (w, 0.20 * a), (0.96 * w, -0.12 * b),
           (jaw * w, -0.32 * b), (0.74 * jaw * w, -0.86 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 8)]


HEAD = [(s, (w * U, a * U, b * U, br, j)) for s, (w, a, b, br, j) in [
    # s: half-width, above the axis, below it, brow, jaw (metres). A broad skull at the
    # big eyes, the long snout narrowing to a pointed nose
    (0.00, (0.022, 0.020, 0.024, 0.90, 0.95)),  # inside the neck's end
    (0.10, (0.034, 0.031, 0.038, 0.92, 0.80)),
    (0.30, (0.038, 0.038, 0.036, 0.92, 0.74)),  # the eyes
    (0.52, (0.030, 0.032, 0.025, 0.88, 0.80)),
    (0.74, (0.022, 0.024, 0.016, 0.86, 0.92)),
    (0.97, (0.010, 0.011, 0.007, 0.80, 0.92)),
]]
NEAR_HEAD = (0, 1, 2, 4, 5)
FAR_HEAD = (0, 2, 5)
EYE_S = 0.40
EYE_UP = 0.011 * U  # the eye's height above the axis, for views.py


def head(m, level):
    rows = [HEAD[i] for i in (NEAR_HEAD if level == 0 else FAR_HEAD)]
    path = [_head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = [0, 2, 3, 4, 6, 8]  # the six-point profile at both levels

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if p == 4 and 0.30 <= s:  # the lower face: the sheet's thin mouth line is too thin for a row
            return mix(mix(FACE, PALE, 0.45), MOUTH, 0.18)
        if p >= 5:
            return PALE
        if p == 4:
            return mix(FACE, PALE, 0.55)
        if (p == 0 and s <= 0.62) or (p <= 1 and s <= 0.22):  # the green line over the crown
            return mix(GREEN, GREEN_DARK, 0.5 + 0.5 * hash3(np.asarray(c) * 2.7))
        return mottle(c, FACE, 0.3)

    skin(m, rings, col, start=_head_at(-0.05) + np.array([0, 0.02, 0.0]),
         end=_head_at(1.005) + np.array([0, 0.01, 0]), jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under a brow, looking out and a little forward. The
    # sheet's eye is large, a quarter of the head's depth.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([_head_at(EYE_S - 0.02), _head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 4  # far: a dark diamond, no lid
    for side in (-1, 1):
        look = unit(u * side * 0.62 - t * 0.78 + v * 0.10)
        c0 = _head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 2.0, -u * side)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.085, y * 0.064 - 0.004 * max(0.0, x)))
        big = [(x * 1.40, y * 1.40) for x, y in ring]
        if level:
            inner = np.array([c + o * 0.004 + tt * x + vv * y for x, y in ring])
            skin(m, [inner], lambda *_: EYE, end=c + o * 0.006)
            continue
        # near: an eight-point almond seated on the face, a low cone whose top
        # faces are the lid (8 triangles seen; the back cone sinks into the head)
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.006, sink=0.004, depth=0.0)
        level_ = float((ball - c) @ o)
        skin(m, [rim], lambda c_, i, j: LID if float((c_ - c) @ vv) > 0.012 else EYE, start=c - o * 0.03, end=c + o * (level_ + 0.005))
    return t, u, v


# ------------------------------------------------------------------ arms
# Short arms held forward as the sheet holds them: shoulder, elbow back and
# down, forearm forward, the hand hanging with three claws.
# x, z, y, half-width, half-depth along the arm's path (metres).
ARM = [_u(*r) for r in [
    (0.034, -0.250, 0.300, 0.020, 0.022),  # inside the shoulder
    (0.052, -0.222, 0.236, 0.014, 0.016),  # elbow
    (0.052, -0.254, 0.210, 0.012, 0.013),  # forearm
    (0.050, -0.282, 0.190, 0.010, 0.010),  # wrist
    (0.049, -0.288, 0.166, 0.011, 0.008),  # the hand
]]
FAR_ARM = (0, 1, 3, 4)
# three fingers from the hand's end: x offset, end (z, y) and the claw's tip
FINGERS = [(dx * U, _u(*e), _u(*t)) for dx, e, t in [
    (-0.004, (-0.291, 0.152), (-0.280, 0.140)), (0.004, (-0.293, 0.151), (-0.282, 0.138))]]  # two of the
# sheet's three claws, for the 614 budget


def arm(m, level, side):
    rows = [ARM[i] for i in (FAR_ARM if level == 0 else (0, 1, 4))]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, d) in zip(path, path_frames(path, flip_up=False), rows):
        rings.append(place(p, u, v, [(w * math.cos(2 * math.pi * k / sides), d * math.sin(2 * math.pi * k / sides))
                                     for k in range(sides)]))
    skin(m, rings, lambda c, i, j: mottle(c, mix(HIDE, PALE, 0.3 if c[1] < 0.22 * U else 0.0), 0.4),
         start=path[0] + UP * 0.05, end="flat", jitter=0.0, seed=8 + side, organic=0.8 * ORGANIC)
    hand = path[-1]
    for dx, (fz, fy), (cz, cy) in FINGERS:
        a = hand + np.array([dx * side, 0.03, 0.0])
        b = np.array([(rows[-1][0] + dx) * side, fy, fz])
        tip = np.array([(rows[-1][0] + dx) * side, cy, cz])
        # each finger one three-sided cone from inside the hand to the claw's tip
        fr = path_frames([a, tip], flip_up=False)
        skin(m, [place(a, fr[0][1], fr[0][2], [(0.030, 0.0), (-0.015, 0.030), (-0.015, -0.030)])],
             lambda c, i, j: CLAW, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach (metres): thigh forward
# to the knee, shin back to the ankle, the long foot forward again to the ball
# of the toes. The near legs square under the body at rest; the sheet's pose
# steps the far leg forward.

HIND = [_u(*r) for r in [
    (0.040, -0.060, 0.340, 0.030, 0.058, 0.058),  # inside the hip
    (0.066, -0.062, 0.292, 0.034, 0.066, 0.058),  # the thigh's mass, a little proud of the haunch
    (0.069, -0.046, 0.236, 0.022, 0.034, 0.029),  # above the knee: keeps the thigh's faces on the thigh
    (0.069, -0.040, 0.208, 0.019, 0.029, 0.025),  # knee
    (0.068, -0.022, 0.160, 0.015, 0.020, 0.016),  # shin
    (0.067, 0.002, 0.116, 0.012, 0.015, 0.014),  # ankle
    (0.066, -0.010, 0.064, 0.010, 0.012, 0.011),  # the long foot
    (0.066, -0.022, 0.022, 0.012, 0.015, 0.012),  # ball of the toes
]]
FAR_HIND = (0, 1, 2, 3, 5, 7)  # the same rows round the knee as the near level
# three toes from the ball: yaw out from straight ahead, length (work units)
TOES = [(-0.40, 0.050 * U), (0.0, 0.072 * U), (0.38, 0.052 * U)]


def leg(m, level, side, pose="rest"):
    keep = list(FAR_HIND)  # the same rows at both levels (budget)
    rows = [HIND[i] for i in keep]
    stride = -0.13 * U if (pose == "sheet" and side > 0) else 0.0
    hip = HIND[0][2]
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / hip)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        rings.append(place(p, u, v, pts))
    lower = SHIN if side < 0 else SHIN_FAR

    def col(c, i, j):
        top = mottle(c, mix(LEG, body_colour(np.array([c[0], max(c[1], 0.30 * U), c[2]])),
                            smooth(0.25 * U, 0.32 * U, c[1])), 0.35)
        low = mix(FOOT, lower, smooth(0.05 * U, 0.09 * U, c[1]))
        return mix(low, top, smooth(0.13 * U, 0.19 * U, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.06, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    ball = path[-1]
    for k, (yaw, ln) in enumerate(TOES):
        yaw = yaw * side * -1.0  # the outer toe turns out (to -x on the left foot)
        d = np.array([math.sin(yaw), 0.0, -math.cos(yaw)])
        a = ball + np.array([0.0, -0.04, 0.0]) - d * 0.04
        end = ball + d * ln + np.array([0.0, -0.10, 0.0])
        tip = end + d * 0.07 + np.array([0.0, -0.03, 0.0])
        # each toe one cone from inside the ball to the claw's tip
        fr = path_frames([a, tip], flip_up=False)
        w0 = 0.060 if yaw == 0 else 0.050
        q, (t, u, v) = a, fr[0]
        sec = [(0.0, w0), (w0, -0.5 * w0), (-w0, -0.5 * w0)]
        skin(m, [place(q, u, v, sec)], lambda c, i, j: FOOT,
             start="flat", end=tip)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array(_u(0.0, 0.32, -0.26))
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.32 * U, 0.47 * U, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck 1.3 rad and the head by feed_head
# more; a carnivore feeds at a kill the same way. Measured by script (the
# posed snout's height): at 0.10 the snout is 4 mm up and touches at the
# nibble's top (+0.08); the gallimimus's 0.5 put it 9 mm underground. No
# crouch: the rigid foot bone pushes the toes into the ground at any crouch.
FEED = {"feed_head": 0.10, "feed_crouch": 0.0}

# The library rig's bones and parents (library/creatures/compsognathus.json),
# in work units; blends are game metres (export.py reads them on the scaled
# model), so they are given in traced metres times SIZE.
BONES = [(b, p, _u(*j), bl * SIZE) for b, p, j, bl in [
    ("body", None, (0.0, 0.330, -0.080), 0.0),
    ("neck", "body", (0.0, 0.270, -0.180), 0.08),
    ("head", "neck", (0.0, 0.420, -0.320), 0.07),
    ("arm_l", "body", (-0.040, 0.300, -0.250), 0.022),
    ("arm_r", "body", (0.040, 0.300, -0.250), 0.022),
    ("tail_1", "body", (0.0, 0.330, 0.080), 0.06),
    ("tail_2", "tail_1", (0.0, 0.335, 0.280), 0.07),
    ("leg_l", "body", (-0.060, 0.310, -0.060), 0.045),
    ("leg_l_low", "leg_l", (-0.069, 0.208, -0.040), 0.027),
    ("leg_r", "body", (0.060, 0.310, -0.060), 0.045),
    ("leg_r_low", "leg_r", (0.069, 0.208, -0.040), 0.027),
]]


def build(level=0, head_turn=0.0, rest=False, pose="rest"):
    if rest:
        head_turn, pose = 0.0, "rest"
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck+head", neck, ()), ("head", "head", head, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"arm_{s}", f"arm_{s}", arm, (side,)),
                  (f"leg_{s}", f"leg_{s}+leg_{s}_low", leg, (side, pose))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["head"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    shift = np.array([0.0, 0.0, Z0])
    JOINTS.update({b: (np.array(j) - shift) * SCALE for b, _, j, _ in BONES})
    return (V - shift) * SCALE, T, C


HEAD_FOCUS = tuple(np.array(HEAD_FOCUS) * SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
