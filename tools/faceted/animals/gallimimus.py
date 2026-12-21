"""Gallimimus, traced from refs/gallimimus_sheet.jpg (the user's four-view sheet, 2000x1125).

The first theropod. Started from the parasaurolophus (parasaurolophus.py: the
nearest dinosaur, with a body ring table, a tail table, a neck skin along a
path and two-bone legs) rather than a bird: the bird modules carry wings,
folded twins and flight numbers this rig has none of, while the parasaur's
tables only needed the fore legs turned into short arms and the hind legs
into a running theropod's (thigh forward to the knee, shin back to the ankle,
the long foot forward again, three toes as their own skins).

Traced from the side panel at 5.5 m from the snout to the tail tip (the
library's length and the voxel model's), widths from the top and front
panels; the front panel is at the side panel's scale (144 px a metre). The
sheet's head has no beak (the library notes give it a small toothless beak):
it follows the sheet, a lizard's head with a pale jaw. Sandy tan with a pale
throat and belly after the sheet, where the library notes say sandy with a
darker back stripe.

Every panel is cut with `--bg sat`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "gallimimus"
TITLE = "Gallimimus"
GAME_CREATURE = "gallimimus"
# The tables are in the trace's frame (snout at z -2.57, tail tip 2.95); the
# voxel model is centred on its bounding box, 0.2 m further forward, so
# build() moves the model forward by Z0 and the hips meet the voxel ones.
Z0 = 0.20
REFS = {
    "side": dict(image="refs/gallimimus_sheet.jpg", crop=(1100, 80, 1920, 580), nose_px=15, rump_px=807,
                 ground_px=491, nose_z=-2.57 - Z0, length=5.5, bg="sat", build=dict(pose="sheet")),
    # the top panel lays the neck out flat, so its snout is a little further forward
    "top": dict(image="refs/gallimimus_sheet.jpg", crop=(140, 740, 970, 990), nose_px=15, rump_px=813,
                mid_px=112, nose_z=-2.61 - Z0, length=5.54, bg="sat", build=dict(pose="sheet")),
}
# At 5.5 m the sheet's animal is 3.37 m to the crown and 2.4 m over the
# shoulders; the voxel one is 5.5 m long, 3.38 m to the crown and 2.56 m
# over the back. One scale matches.
SCALE = 1.0
HEAD_FOCUS = (0.0, 3.15, -2.10 - Z0)
ORGANIC = 1.0


# From the side panel: a sandy tan hide in painted facets, lighter and
# darker; a pale cream throat, jaw and belly; the shins and feet a darker
# brown; dark claws.
HIDE = rgb(194, 146, 98)
HIDE_LIGHT = rgb(216, 176, 128)
HIDE_DARK = rgb(166, 116, 76)
PALE = rgb(224, 202, 160)
FACE = rgb(198, 150, 102)
LEG = rgb(184, 132, 88)
SHIN = rgb(156, 106, 72)
SHIN_FAR = rgb(124, 86, 64)
CLAW = rgb(72, 52, 42)
MOUTH = rgb(96, 60, 44)
NOSTRIL = rgb(80, 52, 40)
LID = rgb(112, 72, 48)
EYE = rgb(22, 16, 12)
ACCENTS = [LID, EYE, MOUTH, CLAW]


def mottle(c, base, k=1.0):
    """The sheet's patchwork: some faces lighter, some darker."""
    h = hash3(np.asarray(c) * 1.9 + 2.3)
    if h > 0.50:
        return mix(base, HIDE_LIGHT, 0.65 * k)
    if h < -0.55:
        return mix(base, HIDE_DARK, 0.6 * k)
    return base


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side columns between the legs, widths from top and front
    (-1.45, 2.26, 1.72, 0.26, 0.50),  # chest front, inside the neck
    (-1.20, 2.33, 1.47, 0.34, 0.42),
    (-0.85, 2.41, 1.40, 0.39, 0.42),
    (-0.15, 2.33, 1.42, 0.42, 0.55),
    (0.20, 2.25, 1.47, 0.44, 0.58),   # the haunch
    (0.50, 2.17, 1.58, 0.36, 0.58),
    (0.80, 2.11, 1.66, 0.25, 0.58),   # into the tail
]
FAR_BODY = (0, 1, 2, 4, 6)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.90 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


def body_colour(c, *_):
    under = np.interp(c[2], [-1.5, -0.5, 0.5, 1.5, 3.0], [1.85, 1.70, 1.80, 1.86, 1.90])
    base = mix(PALE, HIDE, smooth(under - 0.15, under + 0.25, c[1]))
    return mottle(c, base, smooth(under - 0.2, under + 0.2, c[1]))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 2.00, -1.55), end=(0, 1.92, 0.92), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip, held level
    (0.65, 2.14, 1.63, 0.30),
    (1.05, 2.08, 1.70, 0.20),
    (1.50, 2.08, 1.82, 0.13),
    (2.40, 2.05, 1.91, 0.066),
    (2.75, 1.96, 1.86, 0.042),
]
TAIL_TIP = (0.0, 1.85, 2.95)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 4)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.72 * w, top - 0.16 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.86 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.006 if level == 0 else 0.0, seed=5,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head

# The S neck along a path from inside the chest to inside the head: centre
# (z, y), then half-width, the crest side and the throat side, square to the
# path. Checked against the side mask's crest and throat lines.
NECK = [
    ((-1.15, 1.92), 0.28, 0.30, 0.30),  # deep in the chest
    ((-1.45, 2.06), 0.22, 0.22, 0.25),
    ((-1.72, 2.32), 0.155, 0.16, 0.17),
    ((-1.78, 2.60), 0.135, 0.155, 0.16),
    ((-1.82, 3.08), 0.12, 0.13, 0.13),  # inside the head's back
]
FAR_NECK = (0, 1, 3, 4)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.70, a * 0.74), (w, a * 0.05), (w * 0.88, -b * 0.52), (w * 0.50, -b * 0.90), (0.0, -b)]


def neck_colour(c, *_):
    # pale down the throat (the front, toward -z), hide over the back
    zt = np.interp(c[1], [1.7, 2.0, 2.3, 2.6, 3.0], [-1.45, -1.70, -1.86, -1.89, -1.91])
    base = mix(PALE, HIDE, smooth(zt - 0.02, zt + 0.06, c[2]))
    return mottle(c, base, smooth(zt, zt + 0.06, c[2]))


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in FAR_NECK]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path), rows)]
    skin(m, rings, neck_colour, start=np.array([0.0, 1.75, -0.95]), end="flat",
         jitter=0.006 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 3.15, -1.72])
HEAD_NOSE = np.array([0.0, 3.03, -2.57])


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


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A broad skull at the eyes on a
    # slim neck, the snout narrowing to a blunt lizard's nose; no beak
    (0.00, (0.12, 0.08, 0.13, 0.90, 0.95)),  # inside the neck's end
    (0.10, (0.165, 0.16, 0.19, 0.92, 0.80)),
    (0.30, (0.19, 0.25, 0.19, 0.92, 0.72)),  # the eyes
    (0.52, (0.155, 0.25, 0.13, 0.88, 0.78)),
    (0.72, (0.11, 0.19, 0.085, 0.86, 0.92)),
    (0.97, (0.052, 0.105, 0.045, 0.80, 0.92)),
]
FAR_HEAD = (0, 2, 4, 5)
EYE_S = 0.40
EYE_UP = 0.15  # the eye's height above the axis, for views.py


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [_head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if p == 4 and s >= 0.25:  # the mouth line along the jaw
            return MOUTH
        if p >= 5:
            return PALE
        if p == 4:
            return mix(FACE, PALE, 0.55)
        if p <= 1 and s >= 0.80:  # nostrils on the snout's top
            return FACE
        if p <= 1:
            return mix(FACE, HIDE_DARK, 0.35)
        return mottle(c, FACE, 0.3)

    skin(m, rings, col, start=_head_at(-0.05) + np.array([0, 0.02, 0.0]),
         end=_head_at(1.005) + np.array([0, 0.01, 0]), jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under a brow, looking out and a little forward (prey).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([_head_at(EYE_S - 0.02), _head_at(EYE_S + 0.02)])[0]
    n_lid = 6 if level == 0 else 4  # far: a dark diamond, no lid
    for side in (-1, 1):
        look = unit(u * side * 0.78 - t * 0.50 + v * 0.10)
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
            ring.append((x * 0.046, y * 0.035 - 0.004 * max(0.0, x)))
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        if level:
            inner = np.array([c + o * 0.004 + tt * x + vv * y for x, y in ring])
            skin(m, [inner], lambda *_: EYE, end=c + o * 0.006)
            continue
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.006, sink=0.004, depth=0.0)
        level_ = float((ball - c) @ o)
        rim = np.array([r + o * (0.008 * max(0.0, float((r - c) @ vv)) / 0.035) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.014) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.35) if i == 0 else LID,
             start="flat", end="flat")
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.008))
    return t, u, v


# ------------------------------------------------------------------ arms
# Short arms folded forward as the sheet holds them: shoulder, elbow back and
# down, forearm forward, the long hand hanging with three claws.
# x, z, y, half-width, half-depth along the arm's path.
ARM = [
    (0.24, -1.12, 1.98, 0.12, 0.13),  # inside the shoulder
    (0.36, -1.06, 1.50, 0.085, 0.095),  # elbow
    (0.32, -1.30, 1.37, 0.070, 0.075),  # forearm
    (0.27, -1.50, 1.24, 0.058, 0.062),  # wrist
    (0.26, -1.56, 1.06, 0.070, 0.050),  # the hand
]
FAR_ARM = (0, 1, 3, 4)
# three fingers from the hand's end: x offset, end (z, y) and the claw's tip
FINGERS = [(-0.04, (-1.56, 0.95), (-1.45, 0.86)), (0.0, (-1.59, 0.93), (-1.48, 0.84)),
           (0.04, (-1.56, 0.95), (-1.46, 0.87))]


def arm(m, level, side):
    rows = ARM if level == 0 else [ARM[i] for i in FAR_ARM]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, d) in zip(path, path_frames(path, flip_up=False), rows):
        rings.append(place(p, u, v, [(w * math.cos(2 * math.pi * k / sides), d * math.sin(2 * math.pi * k / sides))
                                     for k in range(sides)]))
    skin(m, rings, lambda c, i, j: mottle(c, mix(HIDE, PALE, 0.25 if c[1] < 1.5 else 0.0), 0.4),
         start=path[0] + UP * 0.05, end="flat", jitter=0.0, seed=8 + side, organic=0.8 * ORGANIC)
    hand = path[-1]
    for dx, (fz, fy), (cz, cy) in FINGERS:
        a = hand + np.array([dx * side, 0.03, 0.0])
        b = np.array([(rows[-1][0] + dx) * side, fy, fz])
        tip = np.array([(rows[-1][0] + dx) * side, cy, cz])
        fpath = [a, b]
        fr = path_frames(fpath, flip_up=False)
        frings = [place(q, u, v, [(0.026, 0.0), (-0.013, 0.026), (-0.013, -0.026)]) for q, (t, u, v) in zip(fpath, fr)]
        skin(m, frings, lambda c, i, j: CLAW if i >= 1 else SHIN, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: thigh forward to the
# knee, shin back to the ankle, the long foot forward again to the ball of
# the toes. The near legs square under the body at rest; the sheet's pose
# steps the far leg a little forward.

HIND = [
    (0.26, -0.05, 2.05, 0.17, 0.32, 0.32),  # inside the hip
    (0.39, -0.12, 1.72, 0.18, 0.40, 0.34),  # the thigh's mass, a few cm proud of the haunch
    (0.40, -0.25, 1.30, 0.125, 0.19, 0.16),  # above the knee: the thigh's faces end here, so they stay on
    # the thigh bone (with the knee the next row, export bound them all to the shin)
    (0.40, -0.26, 1.16, 0.11, 0.16, 0.14),  # knee
    (0.39, -0.12, 0.90, 0.10, 0.14, 0.12),  # shin
    (0.38, 0.03, 0.66, 0.085, 0.11, 0.10),  # ankle
    (0.37, -0.07, 0.38, 0.070, 0.085, 0.08),  # the long foot
    (0.37, -0.15, 0.13, 0.090, 0.11, 0.09),  # ball of the toes
]
FAR_HIND = (0, 1, 2, 3, 5, 7)  # the same rows round the knee as the near level
# three toes from the ball: yaw out from straight ahead, length; the claw
# turns down at the end
TOES = [(-0.40, 0.34), (0.0, 0.52), (0.38, 0.36)]


def leg(m, level, side, pose="rest"):
    keep = list(range(len(HIND))) if level == 0 else list(FAR_HIND)
    rows = [HIND[i] for i in keep]
    stride = -0.10 if (pose == "sheet" and side > 0) else 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / 2.0)]) for x, z, y, *_ in rows]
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
        top = mottle(c, mix(LEG, body_colour(np.array([c[0], max(c[1], 1.9), c[2]])), smooth(1.5, 2.0, c[1])), 0.35)
        return mix(lower, top, smooth(0.70, 1.05, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.06, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    ball = path[-1]
    for k, (yaw, ln) in enumerate(TOES):
        yaw = yaw * side * -1.0  # the outer toe turns out (to -x on the left foot)
        d = np.array([math.sin(yaw), 0.0, -math.cos(yaw)])
        a = ball + np.array([0.0, -0.04, 0.0]) - d * 0.04
        end = ball + d * ln + np.array([0.0, -0.10, 0.0])
        tip = end + d * 0.07 + np.array([0.0, -0.03, 0.0])
        tpath = [a, end]
        fr = path_frames(tpath, flip_up=False)
        w0 = 0.060 if yaw == 0 else 0.050
        trings = []
        for q, (t, u, v), s in zip(tpath, fr, (1.0, 0.55)):
            trings.append(place(q, u, v, [(0.0, w0 * s), (w0 * s, -0.5 * w0 * s), (-w0 * s, -0.5 * w0 * s)]))
        skin(m, trings, lambda c, i, j: CLAW if i >= 1 else lower, start="flat", end=tip)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 2.0, -1.3])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(2.0, 3.0, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck 1.3 rad and the head by feed_head
# more. The upright neck on long legs only reaches the grass with a long
# lever: the neck joint low in the chest and the head joint a third of the
# way up the neck, so the head bone bends the upper neck down too (the
# vicuna's and parasaur's way). Searched by script (the posed snout's
# height): with the neck joint at the withers the snout stopped 0.6-0.9 m
# up. No crouch: the rigid foot bone pushes the toes 5-7 cm into the ground
# at any crouch. The snout ends 8 cm up and touches at the nibble's top.
FEED = {"feed_head": 0.50, "feed_crouch": 0.0}

# The library rig's bones and parents (library/creatures/gallimimus.json), in
# the trace's frame.
BONES = [
    ("body", None, (0.0, 2.00, -0.40), 0.0),
    ("neck", "body", (0.0, 1.55, -0.95), 0.45),
    ("head", "neck", (0.0, 2.45, -1.72), 0.40),
    ("arm_l", "body", (-0.30, 1.95, -1.12), 0.12),
    ("arm_r", "body", (0.30, 1.95, -1.12), 0.12),
    ("tail_1", "body", (0.0, 1.90, 0.60), 0.35),
    ("tail_2", "tail_1", (0.0, 1.98, 1.80), 0.40),
    ("leg_l", "body", (-0.36, 1.84, -0.06), 0.25),
    ("leg_l_low", "leg_l", (-0.40, 1.15, -0.26), 0.15),
    ("leg_r", "body", (0.36, 1.84, -0.06), 0.25),
    ("leg_r_low", "leg_r", (0.40, 1.15, -0.26), 0.15),
]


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
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
