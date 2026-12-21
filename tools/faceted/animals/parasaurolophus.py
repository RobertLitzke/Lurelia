"""Parasaurolophus, traced from refs/parasaurolophus_sheet.jpeg (the user's four-view sheet, 2720x1530).

Started from the stegosaurus (stegosaurus.py: body, tail, two-bone legs, the
`hips` bone) with the triceratops's head code. Traced from the side panel at
9.5 m from the bill to the tail tip (the library's length), widths from the
top panel and the front panel, which is at the side panel's scale.

The sheet stands the animal on its hind legs with the arms raised off the
ground. The game's rig is a quadruped that grazes on all fours (the library's
notes, and the voxel model's fore feet are on the ground), so the rest pose
lowers the arms straight down to the ground: the forelimb is longer than the
sheet's by about the height its hands are held up. The side REFS entry builds
the sheet's pose (`arms="sheet"`) so the overlay compares like with like.

The crest is its own skin swept back from inside the snout along a catmull
path, tagged `head:rigid`. The neck is one skin along a path (it rises at
about 50 degrees, so vertical slices would be tall thin rings), tagged
`neck_1+neck_2+head` on the rig's two neck bones.

Every panel is cut with `--bg sat`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "parasaurolophus"
TITLE = "Parasaurolophus"
GAME_CREATURE = "parasaurolophus"
# The tables are in the trace's frame (bill at z -3.8, tail tip 5.7); build()
# moves the model back by Z0 so it is centred on z = 0, as the voxel one is.
Z0 = 0.95
REFS = {
    "side": dict(image="refs/parasaurolophus_sheet.jpeg", crop=(1480, 80, 2660, 800), nose_px=24, rump_px=1134,
                 ground_px=697, nose_z=-3.8 - Z0, length=9.5, bg="sat", build=dict(arms="sheet")),
    # the top panel lays the neck out flat ahead, so its nose is 0.45 m further
    # forward than the side view's; scaled at the side panel's pixels a metre
    "top": dict(image="refs/parasaurolophus_sheet.jpeg", crop=(200, 970, 1400, 1335), nose_px=14, rump_px=1176,
                mid_px=186, nose_z=-4.25 - Z0, length=9.95, bg="sat", build=dict(arms="sheet")),
}
# The sheet's animal at 9.5 m is 4.38 m over the hips and 5.72 m to the crest
# tip; the voxel one is 9.73 m long, 3.2 m over the hips and 3.77 m to the
# crest. One scale can't match both: 0.82 gives 7.8 m long (0.80 of the voxel
# length), 3.6 m over the hips (1.13x) and 4.7 m to the crest (1.24x).
SCALE = 0.82
HEAD_FOCUS = (0.0, 4.6, -3.0 - Z0)  # before SCALE; scaled below
ORGANIC = 1.0


# From the side panel: an orange-tan hide in painted facets, some olive,
# some rust; a pale cream-green throat and belly; a salmon crest over the
# snout; the tail in rust and olive bands.
HIDE = rgb(188, 128, 88)
HIDE_LIGHT = rgb(214, 160, 112)
OLIVE = rgb(162, 152, 104)
RUST = rgb(178, 106, 80)
BELLY = rgb(206, 194, 150)
FACE = rgb(212, 172, 122)
JAW = rgb(214, 196, 152)
CREST = rgb(204, 116, 88)
CREST_LIGHT = rgb(222, 146, 112)
CREST_DARK = rgb(160, 84, 66)
BILL = rgb(150, 98, 72)
MOUTH = rgb(92, 56, 44)
NOSTRIL = rgb(70, 44, 36)
LEG = rgb(188, 126, 84)
LEG_FAR = rgb(150, 108, 88)
FOOT = rgb(170, 112, 76)
CLAW = rgb(96, 90, 86)
LID = rgb(110, 70, 48)
EYE = rgb(22, 16, 12)
ACCENTS = [LID, EYE, MOUTH, NOSTRIL, CLAW]


def mottle(c, base, k=1.0):
    """The sheet's patchwork: some faces olive, some rust, some lighter."""
    h = hash3(np.asarray(c) * 1.7 + 3.1)
    if h > 0.45:
        return mix(base, OLIVE, 0.75 * k)
    if h < -0.55:
        return mix(base, RUST, 0.6 * k)
    if h < -0.25:
        return mix(base, HIDE_LIGHT, 0.6 * k)
    return base


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side columns between the legs, widths from top and front
    (-1.72, 3.55, 2.50, 0.50, 0.50),  # chest front, inside the neck
    (-1.45, 3.98, 2.24, 0.74, 0.45),  # over the shoulders
    (-1.05, 4.20, 2.05, 0.82, 0.50),
    (-0.55, 4.34, 2.07, 0.88, 0.55),
    (-0.05, 4.34, 2.08, 0.90, 0.58),
    (0.45, 4.25, 2.15, 0.98, 0.58),   # the haunch
    (0.95, 4.17, 2.18, 0.92, 0.55),
    (1.40, 4.03, 2.14, 0.70, 0.50),
    (1.80, 3.82, 2.26, 0.54, 0.55),   # into the tail
]
FAR_BODY = (0, 1, 3, 5, 7, 8)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.90 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    under = 2.55 + 0.10 * max(0.0, c[2] - 1.5)
    base = mix(BELLY, HIDE, smooth(under - 0.2, under + 0.35, c[1]))
    if c[2] > 1.6:  # the tail's bands, rust and olive
        band = int(math.floor((c[2] - 1.6) / 0.55)) % 2
        base = mix(base, RUST if band else OLIVE, 0.55 * smooth(under - 0.1, under + 0.4, c[1]))
        return mottle(c, base, 0.4)
    return mottle(c, base, smooth(under - 0.3, under + 0.3, c[1]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 3.05, -1.85), end=(0, 3.05, 1.95), jitter=0.015 if level == 0 else 0.01,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip
    (1.70, 3.88, 2.20, 0.56),
    (2.20, 3.65, 2.40, 0.45),
    (2.80, 3.39, 2.39, 0.38),
    (3.45, 3.07, 2.31, 0.29),
    (4.10, 2.85, 2.31, 0.21),
    (4.75, 2.71, 2.35, 0.15),
    (5.30, 2.65, 2.44, 0.09),
]
TAIL_TIP = (0.0, 2.56, 5.70)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.72 * w, top - 0.16 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.86 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.012 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

# The neck along a path from inside the chest to inside the head: centre
# (z, y), then half-width, the crest side and the throat side, square to the
# path. Checked against the side mask's crest and throat lines.
NECK = [
    ((-1.05, 2.80), 0.56, 0.58, 0.58),  # deep in the chest, round neck_1's joint
    ((-1.40, 3.25), 0.56, 0.60, 0.60),
    ((-1.80, 3.50), 0.50, 0.55, 0.58),
    ((-2.10, 3.86), 0.44, 0.45, 0.52),
    ((-2.33, 4.24), 0.40, 0.42, 0.42),
    ((-2.48, 4.48), 0.34, 0.34, 0.32),  # inside the head's back
]
FAR_NECK = (0, 1, 3, 5)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.66, a * 0.78), (w, a * 0.05), (w * 0.90, -b * 0.50), (w * 0.52, -b * 0.90), (0.0, -b)]


def neck_colour(c, *_):
    # pale down the throat (the front, toward -z), hide over the back
    zt = np.interp(c[1], [3.0, 3.5, 3.9, 4.3], [-1.85, -2.05, -2.25, -2.45])
    base = mix(BELLY, HIDE, smooth(zt - 0.05, zt + 0.30, c[2]))
    return mottle(c, base, smooth(zt, zt + 0.3, c[2]))


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path), rows)]
    skin(m, rings, neck_colour, start=np.array([0.0, 2.55, -0.85]), end="flat",
         jitter=0.012 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 4.47, -2.32])
HEAD_NOSE = np.array([0.0, 4.22, -3.80])


def _head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_at(s):
    """For views.py's eye.png: the axis point in the built model's frame (less Z0)."""
    return _head_at(s) - np.array([0.0, 0.0, Z0])


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.55 * w, 0.90 * a), (brow * w, 0.62 * a), (w, 0.15 * a), (0.99 * w, -0.30 * b),
           (jaw * w, -0.64 * b), (0.74 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A deep skull behind the eye,
    # the snout tapering to a flat duck's bill that flares a little at the front
    (0.00, (0.36, 0.42, 0.48, 0.92, 0.95)),  # inside the neck's end
    (0.17, (0.42, 0.50, 0.44, 0.92, 1.00)),
    (0.34, (0.40, 0.49, 0.34, 0.90, 0.98)),  # the eyes
    (0.55, (0.32, 0.45, 0.22, 0.88, 0.94)),
    (0.75, (0.27, 0.36, 0.23, 0.86, 0.95)),  # the bill
    (0.92, (0.27, 0.22, 0.17, 0.80, 0.95)),
]
FAR_HEAD = (0, 2, 3, 4, 5)
EYE_S = 0.35
EYE_UP = 0.27  # the eye's height above the axis, for views.py


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [_head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if s >= 0.70:  # the bill: darker, a mouth line along its side, nostrils on top
            if p == 5:
                return MOUTH
            if p <= 2 and i >= len(rows) - 2:
                return mix(CREST, BILL, 0.4)
            return mix(BILL, JAW, 0.55) if p >= 6 else mix(FACE, BILL, 0.35)
        if p == 5 and s >= 0.50:
            return mix(JAW, MOUTH, 0.6)
        if p >= 5:
            return JAW
        if p <= 1:
            return mix(FACE, HIDE, 0.5)
        return mottle(c, FACE, 0.3)

    skin(m, rings, col, start=_head_at(-0.05) + np.array([0, 0.03, 0.0]), end=_head_at(1.01) + np.array([0, -0.02, 0]),
         jitter=0.010 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under a brow, looking out and a little forward (prey).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([_head_at(EYE_S - 0.02), _head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[0.34][1]
    n_lid = 6
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.30 + v * 0.05)
        c0 = _head_at(EYE_S) + v * (0.55 * a)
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
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.095, y * 0.062 - 0.008 * max(0.0, x)))
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.012, sink=0.005, depth=0.0)
        level_ = float((ball - c) @ o)
        rim = np.array([r + o * (0.016 * max(0.0, float((r - c) @ vv)) / 0.062) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.030) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.35) if i == 0 else LID)
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.020))
    return t, u, v


# ------------------------------------------------------------------ crest

# The crest's middle line (z, y) from inside the snout's top up and back past
# the neck, and its half-height and half-width there: between the salmon
# band's edges on the side panel, widths from the front panel.
CREST_PATH = [
    ((-3.58, 4.36), 0.10, 0.10),  # sunk in the snout
    ((-3.38, 4.66), 0.20, 0.15),
    ((-3.00, 5.10), 0.19, 0.17),
    ((-2.55, 5.33), 0.18, 0.18),
    ((-2.00, 5.49), 0.17, 0.18),
    ((-1.60, 5.57), 0.15, 0.17),
    ((-1.30, 5.54), 0.11, 0.14),
]
CREST_TIP = (0.0, 5.46, -1.12)


def crest(m, level):
    key = np.array([(0.0, y, z) for (z, y), _, _ in CREST_PATH])
    per = 2 if level == 0 else 1
    path = catmull(key, per)
    hs = np.interp(np.linspace(0, len(key) - 1, len(path)), range(len(key)), [h for _, h, _ in CREST_PATH])
    ws = np.interp(np.linspace(0, len(key) - 1, len(path)), range(len(key)), [w for _, _, w in CREST_PATH])
    fr = path_frames(path)
    sides = 6 if level == 0 else 4
    rings = []
    for p, (t, u, v), h, w in zip(path, fr, hs, ws):
        if sides == 6:  # a flattened hexagon: a ridge on top, a keel below
            pts = [(0, h), (w, 0.45 * h), (w * 0.92, -0.50 * h), (0, -h), (-w * 0.92, -0.50 * h), (-w, 0.45 * h)]
        else:
            pts = [(0, h), (w, 0), (0, -h), (-w, 0)]
        rings.append(place(p, u, v, pts))
    n = len(rings)

    def col(c, i, j):
        f = i / max(n - 1, 1)
        base = mix(CREST, CREST_DARK, 0.5 * smooth(0.75, 1.0, f))
        return mix(base, CREST_LIGHT, 0.55) if c[1] > 0 and hash3(c * 2.3) > 0.3 else base

    skin(m, rings, col, start="flat", end=np.array(CREST_TIP), jitter=0.0, seed=7)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. Rest: the near legs
# square under the body; the sheet's pose comes from the stride and the arms.


FORE = [  # straight down to the ground, as the game's quadruped stands
    (0.42, -1.32, 3.00, 0.30, 0.40, 0.40),  # inside the shoulder
    (0.54, -1.35, 2.45, 0.28, 0.36, 0.34),  # the shoulder mass
    (0.64, -1.38, 1.80, 0.21, 0.26, 0.23),  # upper arm
    (0.66, -1.36, 1.30, 0.17, 0.20, 0.20),  # elbow
    (0.62, -1.42, 0.70, 0.14, 0.16, 0.15),  # forearm
    (0.60, -1.45, 0.24, 0.13, 0.14, 0.13),  # wrist
    (0.60, -1.50, 0.07, 0.16, 0.25, 0.13),  # hand
    (0.60, -1.52, 0.0, 0.17, 0.27, 0.13),   # sole
]
FORE_SHEET = [  # the sheet's raised arm: z, y per row, the same rings
    (-1.32, 3.00), (-1.30, 2.45), (-1.38, 2.00), (-1.46, 1.72), (-1.58, 1.40), (-1.62, 1.16), (-1.66, 1.00),
    (-1.67, 0.93),
]
FAR_FORE = (0, 1, 3, 5, 6, 7)


HIND = [
    (0.45, 0.85, 3.25, 0.40, 0.62, 0.62),  # inside the hip
    (0.62, 0.80, 2.50, 0.42, 0.70, 0.62),  # the thigh's mass, a few cm proud of the haunch
    (0.74, 0.88, 1.90, 0.33, 0.48, 0.44),  # lower thigh
    (0.80, 0.98, 1.42, 0.25, 0.34, 0.32),  # knee
    (0.76, 1.10, 0.95, 0.21, 0.25, 0.25),  # shin to the ankle
    (0.74, 1.10, 0.52, 0.18, 0.22, 0.20),  # the long foot
    (0.74, 0.98, 0.14, 0.25, 0.42, 0.24),  # toes
    (0.74, 0.94, 0.0, 0.27, 0.48, 0.26),   # sole
]
FAR_HIND = (0, 1, 3, 4, 5, 7)


def leg(m, level, side, fore, rest=False, arms="ground"):
    rows = FORE if fore else HIND
    keep = list(range(len(rows))) if level == 0 else list(FAR_FORE if fore else FAR_HIND)
    sheet = arms == "sheet" and not rest
    if fore and sheet:
        rows = [(x, z, y, *r) for (x, _, _, *r), (z, y) in zip(rows, FORE_SHEET)]
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view. In the sheet's pose the far
    # hind leg steps forward and the near one a little back.
    stride, top = 0.0, 3.0
    if sheet and not fore:
        stride = 0.18 if side < 0 else -0.95
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    grounded = not (fore and sheet)
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if grounded and y <= 0.001:  # the sole flat on the ground
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)
    skin_col = LEG if side < 0 else mix(LEG, LEG_FAR, 0.35)

    def col(c, i, j):
        if i >= n - 2:  # the toes, dark claws painted at the front
            return CLAW if c[2] < path[-1][2] - (0.20 if fore else 0.32) else FOOT
        return mottle(c, mix(skin_col, body_colour(np.array([c[0], max(c[1], 2.4), c[2]])),
                             smooth(1.9, 2.9, c[1])), 0.35)

    skin(m, rings, col, start=path[0] + UP * 0.08, end="flat", jitter=0.010 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 3.3, -1.5])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-1.5, -2.4, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops neck_1 and neck_2 0.65 rad each and the head
# by feed_head more. The sheet's neck rises steeply from a chest on long legs,
# so the bill only reaches the grass with a long lever: neck_1 low in the
# chest behind the shoulder, neck_2 a third of the way up, and the head joint
# at mid-neck, so the head bone bends the upper neck too (the vicuna's way).
# Searched by script (nose height after posing): with the head joint at the
# head's back the bill stopped 0.5-0.9 m up whatever feed_head was.
FEED = {"feed_head": 0.30, "feed_crouch": 0.04}
CARRY = ["neck_1", "head"]

# The library rig's bones and parents (library/creatures/parasaurolophus.json).
BONES = [
    ("body", None, (0.0, 3.30, -0.40), 0.0),
    ("hips", "body", (0.0, 3.60, 0.10), 0.50),
    ("neck_1", "body", (0.0, 2.30, -1.00), 0.50),
    ("neck_2", "neck_1", (0.0, 2.81, -1.35), 0.40),
    ("head", "neck_2", (0.0, 3.85, -2.05), 0.35),
    ("tail_1", "body", (0.0, 3.20, 1.75), 0.40),
    ("tail_2", "tail_1", (0.0, 2.75, 3.30), 0.35),
    ("leg_fl", "body", (-0.62, 2.55, -1.35), 0.30),
    ("leg_fl_low", "leg_fl", (-0.66, 1.33, -1.36), 0.15),
    ("leg_fr", "body", (0.62, 2.55, -1.35), 0.30),
    ("leg_fr_low", "leg_fr", (0.66, 1.33, -1.36), 0.15),
    ("leg_hl", "body", (-0.78, 2.95, 0.82), 0.35),
    ("leg_hl_low", "leg_hl", (-0.80, 1.42, 0.98), 0.18),
    ("leg_hr", "body", (0.78, 2.95, 0.82), 0.35),
    ("leg_hr_low", "leg_hr", (0.80, 1.42, 0.98), 0.18),
]


def build(level=0, head_turn=0.0, rest=False, arms="ground"):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body+hips", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck_1+neck_2+head", neck, ()), ("head", "head", head, ()),
             ("crest", "head:rigid", crest, ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest, arms)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest, arms))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["crest"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    shift = np.array([0.0, 0.0, Z0])
    JOINTS.update({b: (np.array(j) - shift) * SCALE for b, _, j, _ in BONES})
    return (V - shift) * SCALE, T, C


HEAD_FOCUS = tuple(np.array(HEAD_FOCUS) * SCALE)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
