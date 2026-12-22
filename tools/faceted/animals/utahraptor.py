"""Utahraptor, traced from refs/utahraptor_sheet.jpg (the user's four-view sheet, 2576x1449).

A copy of the gallimimus (gallimimus.py: the knee row, the far level's
picks, the S neck on a path), by way of the compsognathus (compsognathus.py:
the cheap eyes, fingers and toes), with every table retraced.

Traced from the side panel at 6.0 m from the snout to the tail tip (the
library's length); widths from the top panel, which lays the head and neck
out a little longer, so only widths come from it. At 6 m the sheet's animal
stands 1.75 m at the hip joint and 2.2 m over the hips, taller than the
library's 1.5 m at the hips: the sheet is followed.

Feathers are left to sprite cards (alpha-cut textured quads on bones, drawn
by the engine, not built yet): the mesh is the smooth body under them, with
the feathered areas painted in the sheet's colours (the dark brown mantle
over the neck and back, cream on the forearms' trailing edge and the tail
tip, a darker crest patch on the crown). `FEATHERS` below lists where the
cards go; export.py writes them to the mesh file's `feathers` and the game
draws them up close (anim/facets.rs `Card`, scene.wgsl `fs_entity_feather`).

Panels (crop on the full sheet) and cuts: side 1340,140,2500,760 and top
180,930,1290,1290, both `--bg sat`. The masks include the feathers, so the
bare mesh's IoU is lower than the gallimimus's where the sheet's feathers
stand out (the arm fans, the tail fan, the crest and the mantle's spikes).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import _raptor  # noqa: E402
from kit import *  # noqa: E402,F401,F403

NAME = "utahraptor"
TITLE = "Utahraptor"
GAME_CREATURE = "utahraptor"
MAX_TRIS = (907, 511)  # (near, far) after export: no more than the model it replaced
# The voxel model is centred on its bounding box, its hips 0.68 m ahead of
# the middle; the trace's hips are 0.30 m ahead, so build() moves the model
# forward by Z0.
Z0 = 0.30
REFS = {
    "side": dict(image="refs/utahraptor_sheet.jpg", crop=(1340, 140, 2500, 760), nose_px=32, rump_px=1138,
                 ground_px=598, nose_z=-3.0 - Z0, length=6.0, bg="sat", build=dict(pose="sheet")),
    "top": dict(image="refs/utahraptor_sheet.jpg", crop=(180, 930, 1290, 1290), nose_px=22, rump_px=1066,
                mid_px=168, nose_z=-3.0 - Z0, length=6.0, bg="sat", build=dict(pose="sheet")),
}
# The voxel one is 6.2 m long (the trace's length) but crouched, about 0.7
# of the sheet's height; length matches, so the traced size is kept.
SIZE = 1.0
SCALE = SIZE
HEAD_FOCUS = (0.0, 2.65, -2.40 - Z0)
ORGANIC = 1.0


# From the side panel: a red-orange hide in painted facets, lighter and
# darker; a dark brown mantle (the feathers' colour) down the back of the
# neck, the back and the tail's top; a cream jaw, throat and tail's
# underside; a dark red mask round the eye; the shins darker red; dark claws.
HIDE = rgb(204, 98, 52)
HIDE_LIGHT = rgb(226, 136, 72)
HIDE_DARK = rgb(164, 54, 32)
MANTLE = rgb(98, 70, 62)
MANTLE_DARK = rgb(76, 56, 52)
CREST = rgb(84, 58, 50)
CREAM = rgb(226, 188, 132)
FEATHER_TIP = rgb(232, 204, 152)
PALE = rgb(214, 160, 104)
FACE = rgb(208, 104, 52)
MASK = rgb(160, 64, 48)
LEG = rgb(196, 90, 48)
SHIN = rgb(150, 50, 30)
SHIN_FAR = rgb(110, 58, 48)
FOOT = rgb(176, 100, 66)
CLAW = rgb(52, 42, 40)
MOUTH = rgb(92, 44, 34)
LID = rgb(120, 46, 36)
EYE = rgb(22, 16, 12)
ACCENTS = [EYE, CLAW]


def mottle(c, base, k=1.0):
    """The sheet's patchwork: some faces lighter, some darker."""
    h = hash3(np.asarray(c) * 1.9 + 2.3)
    if h > 0.45:
        return mix(base, HIDE_LIGHT, 0.6 * k)
    if h < -0.50:
        return mix(base, HIDE_DARK, 0.6 * k)
    return base


# ------------------------------------------------------------------ body

BODY = [  # z, top, bottom, half-width, keel: the skin under the mantle's feathers
    (-1.62, 1.98, 1.58, 0.20, 0.50),  # chest front, inside the neck
    (-1.40, 2.30, 1.36, 0.34, 0.42),
    (-1.00, 2.36, 1.28, 0.42, 0.45),
    (-0.55, 2.31, 1.30, 0.44, 0.55),
    (-0.20, 2.23, 1.38, 0.48, 0.58),  # the haunch
    (0.10, 2.18, 1.52, 0.38, 0.58),
    (0.35, 2.14, 1.62, 0.29, 0.58),  # into the tail
]
NEAR_BODY = (0, 1, 2, 3, 4, 5, 6)
FAR_BODY = (0, 2, 4, 6)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.55 * w, top - 0.05 * d), (0.93 * w, top - 0.24 * d), (w, top - 0.48 * d),
           (0.90 * w, top - 0.72 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


TAIL = [  # z, top, bottom, half-width: from inside the rump to the tip, held stiff and level
    (0.30, 2.16, 1.58, 0.31),
    (0.70, 2.11, 1.76, 0.24),
    (1.20, 2.08, 1.86, 0.17),
    (1.70, 2.06, 1.92, 0.12),
    (2.20, 1.98, 1.88, 0.085),
    (2.65, 1.83, 1.76, 0.05),
]
TAIL_TIP = (0.0, 1.69, 2.98)

# the back's top line and the depth to the belly, for the mantle
_TOP_Z = [r[0] for r in BODY[1:6]] + [r[0] for r in TAIL[1:]] + [TAIL_TIP[2]]
_TOP_Y = [r[1] for r in BODY[1:6]] + [r[1] for r in TAIL[1:]] + [TAIL_TIP[1] + 0.03]
_BOT_Y = [r[2] for r in BODY[1:6]] + [r[2] for r in TAIL[1:]] + [TAIL_TIP[1] - 0.03]


def depth_t(c):
    """0 at the spine, 1 at the belly, along the body and tail."""
    top = float(np.interp(c[2], _TOP_Z, _TOP_Y))
    bot = float(np.interp(c[2], _TOP_Z, _BOT_Y))
    return (top - c[1]) / max(top - bot, 1e-6)


def body_colour(c, *_):
    z = c[2]
    t = depth_t(c)
    # the belly and the tail's underside cream, the flanks red-orange
    base = mix(HIDE, PALE, smooth(0.70, 0.90, t))
    base = mottle(c, base, 1.0 - smooth(0.70, 0.90, t))
    if z > 1.75 and t > 0.55:  # the tail fan's cream under the tip
        return mix(PALE, CREAM, 0.6)
    # the mantle: over the shoulders and back down to a third of the depth,
    # narrowing to a dorsal band along the tail, ending at the fan
    reach = float(np.interp(z, [-1.6, -1.0, -0.3, 0.3, 1.0, 1.8, 2.3], [0.32, 0.27, 0.20, 0.20, 0.20, 0.18, 0.0]))
    if t < reach:
        return mix(MANTLE, MANTLE_DARK, 0.5 + 0.5 * hash3(np.asarray(c) * 2.7))
    return base


def body(m, level):
    rows = [BODY[i] for i in (NEAR_BODY if level == 0 else FAR_BODY)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.78, -1.70), end=(0, 1.86, 0.42), jitter=0.008 if level == 0 else 0.005,
         organic=ORGANIC)


def tail(m, level):
    rows = [TAIL[i] for i in ((0, 1, 2, 3, 4, 5) if level == 0 else (0, 2, 4, 5))]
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
# path. A thick neck, rising steeply.
NECK = [
    ((-1.30, 1.90), 0.26, 0.30, 0.32),  # deep in the chest
    ((-1.55, 2.03), 0.23, 0.25, 0.30),  # the throat's front from the side mask, square to the path
    ((-1.70, 2.23), 0.21, 0.25, 0.26),
    ((-1.83, 2.43), 0.20, 0.25, 0.25),
    ((-2.02, 2.55), 0.18, 0.27, 0.24),  # inside the head's back
]
NEAR_NECK = (0, 1, 2, 3, 4)
FAR_NECK = (0, 2, 4)


def neck_half(w, a, b):
    return [(0.0, a), (w * 0.70, a * 0.74), (w, a * 0.05), (w * 0.88, -b * 0.52), (w * 0.50, -b * 0.90), (0.0, -b)]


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


def neck_colour(c, *_):
    s, up = _neck_at(c)
    if up < -0.35:  # the cream throat
        return mix(CREAM, PALE, 0.35) if up < -0.6 else mix(PALE, HIDE, 0.4)
    if up > 0.25:  # the mantle down the back of the neck, the crest's colour near the head
        return mix(MANTLE, CREST, smooth(0.7, 0.95, s))
    return mottle(c, HIDE, 0.5)


def neck(m, level):
    rows = [NECK[i] for i in (NEAR_NECK if level == 0 else FAR_NECK)]
    path = [np.array([0.0, y, z]) for (z, y), *_ in rows]
    rings = [place(p, u, v, full_ring(neck_half(w, a, b)))
             for p, (t, u, v), (_, w, a, b) in zip(path, path_frames(path), rows)]
    skin(m, rings, neck_colour, start=np.array([0.0, 1.70, -1.15]), end="flat",
         jitter=0.006 if level == 0 else 0.0, seed=1, organic=ORGANIC)


# The head is _raptor.py's, point for point the sheet's: (0, 0, 0) of its pixels, by
# the snout's tip, sits here, at the side panel's scale.
NOSE_AT = (0.0, 2.539, -3.0)
HEAD_PX = 6.0 / 1106
HEAD_AXIS = (0.0, 0.0, 1.0)
HEAD_PTS = _raptor.P
HEAD_KW = dict(teeth=(2, 2, 2, 1, 0), cap=(248, 116))
HEAD_OVER = {}
IRIS = rgb(226, 190, 80)
SNOUT_TIP = rgb(168, 108, 80)  # the bare grey-pink snout


def _head_ends():
    nose = np.array(NOSE_AT)
    return nose + unit(np.array(HEAD_AXIS)) * 180 * HEAD_PX, nose


HEAD_BACK, HEAD_NOSE = _head_ends()
EYE_S, EYE_UP = 1 - 118 / 180, 43 * HEAD_PX  # for views.py


def _head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_at(s):
    """For views.py's eye.png: the axis point in the built model's frame (less Z0)."""
    return _head_at(s) - np.array([0.0, 0.0, Z0])


def head(m, level):
    cols = _raptor.colours(FACE, CREST, CREAM, MASK, SNOUT_TIP, MOUTH, IRIS, **HEAD_OVER)
    _raptor.head(m, level, HEAD_PTS, cols, NOSE_AT, HEAD_PX, HEAD_AXIS, **HEAD_KW)


# ------------------------------------------------------------------ arms
# Long arms held folded forward as the sheet holds them: shoulder, elbow back
# and down, forearm forward and down, the big hand hanging with three claws.
# x, z, y, half-width, half-depth along the arm's path.
ARM = [
    (0.30, -1.42, 1.74, 0.15, 0.16),  # inside the shoulder
    (0.41, -1.31, 1.38, 0.130, 0.145),  # elbow
    (0.42, -1.50, 1.21, 0.110, 0.125),  # forearm
    (0.41, -1.66, 1.06, 0.085, 0.092),  # wrist
    (0.40, -1.69, 0.92, 0.080, 0.060),  # the hand
]
NEAR_ARM = (0, 1, 2, 3, 4)
FAR_ARM = (0, 1, 3, 4)
# three fingers from the hand's end: x offset, end (z, y) and the claw's tip, hooked back
FINGERS = [(-0.045, (-1.71, 0.84), (-1.62, 0.72)), (0.0, (-1.74, 0.81), (-1.66, 0.69)),
           (0.045, (-1.71, 0.84), (-1.63, 0.73))]


def arm(m, level, side):
    rows = [ARM[i] for i in (NEAR_ARM if level == 0 else FAR_ARM)]
    path = [np.array([x * side, y, z]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, d) in zip(path, path_frames(path, flip_up=False), rows):
        rings.append(place(p, u, v, [(w * math.cos(2 * math.pi * k / sides), d * math.sin(2 * math.pi * k / sides))
                                     for k in range(sides)]))
    # the forearm's trailing edge (behind and below the path) cream, under the fan of feathers
    fore = path[1]

    def col(c, i, j):
        if c[1] < 1.36 and c[2] > float(np.interp(c[1], [0.9, 1.36], [-1.62, -1.30])) - 0.03:
            return mix(CREAM, PALE, 0.3)
        return mottle(c, HIDE, 0.4)

    skin(m, rings, col, start=path[0] + UP * 0.05, end="flat", jitter=0.0, seed=8 + side, organic=0.8 * ORGANIC)
    hand = path[-1]
    for dx, (fz, fy), (cz, cy) in FINGERS:
        a = hand + np.array([dx * side, 0.03, 0.0])
        b = np.array([(rows[-1][0] + dx) * side, fy, fz])
        tip = np.array([(rows[-1][0] + dx) * side, cy, cz])
        # a finger, then its claw hooked back
        fpath = [a, b]
        fr = path_frames(fpath, flip_up=False)
        frings = [place(q, u, v, [(0.030, 0.0), (-0.015, 0.030), (-0.015, -0.030)]) for q, (t, u, v) in zip(fpath, fr)]
        skin(m, frings, lambda c, i, j: CLAW if i >= 1 else SHIN, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: a heavy thigh forward
# to the knee, the shin back to the ankle, the short foot forward again to the
# ball of the toes. The near legs square under the body at rest; the sheet's
# pose steps the far leg forward.

HIND = [
    (0.30, -0.30, 1.95, 0.20, 0.42, 0.42),  # inside the hip
    (0.44, -0.32, 1.55, 0.21, 0.45, 0.38),  # the thigh's mass, a few cm proud of the haunch
    (0.45, -0.22, 1.17, 0.14, 0.20, 0.17),  # above the knee: keeps the thigh's faces on the thigh bone
    (0.45, -0.20, 1.03, 0.12, 0.16, 0.14),  # knee
    (0.44, -0.04, 0.82, 0.11, 0.14, 0.12),  # shin
    (0.43, 0.10, 0.62, 0.095, 0.11, 0.10),  # ankle
    (0.42, 0.00, 0.36, 0.080, 0.095, 0.085),  # the foot
    (0.42, -0.10, 0.13, 0.095, 0.12, 0.09),  # ball of the toes
]
NEAR_HIND = (0, 1, 2, 3, 4, 5, 6, 7)
FAR_HIND = (0, 1, 2, 3, 5, 7)  # the same rows round the knee as the near level
# the two toes on the ground (digits III and IV): yaw out from straight
# ahead, length; the second toe carries the sickle claw, held up
TOES = [(-0.05, 0.40), (0.28, 0.34)]
# The sickle claw on the second toe, on the foot's inner side: from inside
# the ball up and forward to the toe's raised joint, then the claw curving
# down and forward; (inward offset, up, forward) from the ball, and the
# section's half-width along it.
SICKLE = [((0.05, 0.04, 0.00), 0.070), ((0.06, 0.17, -0.09), 0.060), ((0.065, 0.30, -0.16), 0.052),
          ((0.065, 0.37, -0.28), 0.036), ((0.065, 0.32, -0.40), 0.020), ((0.065, 0.20, -0.45), 0.0)]


def leg(m, level, side, pose="rest"):
    keep = list(NEAR_HIND if level == 0 else FAR_HIND)
    rows = [HIND[i] for i in keep]
    stride = -0.85 if (pose == "sheet" and side > 0) else 0.0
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
        top = mottle(c, mix(LEG, body_colour(np.array([c[0], max(c[1], 1.9), c[2]])), smooth(1.6, 2.0, c[1])), 0.35)
        low = mix(FOOT, lower, smooth(0.25, 0.50, c[1]))
        return mix(low, top, smooth(0.80, 1.15, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.06, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    ball = path[-1]
    for k, (yaw, ln) in enumerate(TOES):
        yaw = yaw * side * -1.0  # the outer toe turns out (to -x on the left foot)
        d = np.array([math.sin(yaw), 0.0, -math.cos(yaw)])
        a = ball + np.array([0.0, -0.04, 0.0]) - d * 0.04
        end = ball + d * ln + np.array([0.0, -0.08, 0.0])
        tip = end + d * 0.09 + np.array([0.0, -0.04, 0.0])
        # a toe, then its claw
        tpath = [a, end]
        fr = path_frames(tpath, flip_up=False)
        w0 = 0.070
        trings = [place(q, u, v, [(0.0, w0 * s), (w0 * s, -0.5 * w0 * s), (-w0 * s, -0.5 * w0 * s)])
                  for q, (t, u, v), s in zip(tpath, fr, (1.0, 0.6))]
        skin(m, trings, lambda c, i, j: CLAW if i >= 1 else FOOT, start="flat", end=tip)
    # the sickle claw: geometry, a curved cone held off the ground
    inward = np.array([-side, 0.0, 0.0])
    pts = [ball + inward * di + UP * du + np.array([0.0, 0.0, dz]) for (di, du, dz), _ in SICKLE]
    spath = pts[:-1]
    fr = path_frames(spath, flip_up=False)
    srings = [place(q, u, v, [(0.0, w), (w * 0.8, -0.6 * w), (-w * 0.8, -0.6 * w)])
              for q, (t, u, v), (_, w) in zip(spath, fr, SICKLE[:-1])]
    skin(m, srings, lambda c, i, j: CLAW if i >= 2 else FOOT, start="flat", end=pts[-1])


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 1.95, -1.40])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(1.95, 2.65, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Feeding at a kill (motors.rs graze: the neck down 1.3 rad, the head by
# feed_head more). The neck joint sits low in the chest (y 1.55) for the
# lever, as on the gallimimus; with it at 1.70 the snout stopped 6 cm up and
# then tucked back. Measured by script: at 0 the snout is 4 cm up and touches
# at the nibble's top (+0.08). No crouch: the rigid foot bone pushes the toes
# into the ground at any crouch.
FEED = {"feed_head": 0.0, "feed_crouch": 0.0}

# The library rig's bones and parents (library/creatures/utahraptor.json), in
# the trace's frame.
BONES = [
    ("body", None, (0.0, 1.95, -0.60), 0.0),
    ("neck", "body", (0.0, 1.55, -1.15), 0.45),
    ("head", "neck", (0.0, 2.35, -1.75), 0.40),
    ("arm_l", "body", (-0.32, 1.72, -1.42), 0.14),
    ("arm_r", "body", (0.32, 1.72, -1.42), 0.14),
    ("tail_1", "body", (0.0, 1.90, 0.35), 0.35),
    ("tail_2", "tail_1", (0.0, 1.98, 1.50), 0.40),
    ("leg_l", "body", (-0.40, 1.80, -0.30), 0.25),
    ("leg_l_low", "leg_l", (-0.45, 1.03, -0.20), 0.15),
    ("leg_r", "body", (0.40, 1.80, -0.30), 0.25),
    ("leg_r_low", "leg_r", (0.45, 1.03, -0.20), 0.15),
]


# ------------------------------------------------------------------ feathers
# Where the sprite feather cards go (2026-12-17: the next experiment,
# alpha-cut cards bound to bones and drawn by the engine; export.py writes
# them). Each card: (bone, base point, direction it points, length,
# width, colour, kind), in the rest pose's metres in the trace's frame (the
# same frame as BONES; build() shifts by Z0 and SCALE). The base sits on the
# skin; the direction is the feather's run from base to tip. Kinds: "contour"
# lies close along the body (the mantle), "fan" stands out as a spread vane
# (the forearm and tail), "crest" rises from the crown and nape.


# 1: the first layout, 75 cards; 2: about twice as many, the back and tail
# rows closer (2026-12-17: "a bit denser if performance allows").
FEATHER_DENSITY = 2


def _feathers(dense=FEATHER_DENSITY):
    out = []
    two = dense >= 2

    def add(bone, base, d, ln, w, col, kind):
        out.append((bone, tuple(round(float(v), 3) for v in base), tuple(round(float(v), 3) for v in unit(np.array(d))),
                    ln, w, tuple(int(round(v * 255)) for v in col), kind))

    # the crest: spiky feathers up and back from the crown and down the nape
    for k, (z, y, up, ln) in enumerate([(-2.32, 2.88, 1.0, 0.20), (-2.22, 2.88, 0.9, 0.26), (-2.12, 2.86, 0.8, 0.30),
                                        (-2.02, 2.82, 0.7, 0.30), (-1.94, 2.74, 0.5, 0.28)]):
        for x in ((0.0,) if k % 2 == 0 else (-0.06, 0.06)):
            add("head", (x, y, z), (x * 2.0, up, 1.0), ln, 0.09, CREST, "crest")
    # the mantle on the neck: contour feathers lying back down the crest of the neck,
    # based on the neck's skin (its path, out along the crest side) and lifted 3 cm
    path, fr = _neck_frame()
    for i in (1, 2, 3, 4):
        (z, y), w, a, _ = NECK[i]
        t, u, v = fr[i]
        for x in ((-0.7, -0.35, 0.0, 0.35, 0.7) if two else (-0.6, 0.0, 0.6)):
            base = np.array([0.0, y, z]) + v * a * (1.0 - 0.25 * x * x) + X * w * 0.75 * x + v * 0.03
            add("neck", base, -t + X * x * 0.5 + v * 0.15, 0.36, 0.17, MANTLE, "contour")
    # the mantle on the back: rows of contour feathers from the withers to the hips, on the
    # body's top line (section() puts the skin 0.05 of the depth down at 0.55 of the width)
    for z in (np.linspace(-1.30, -0.10, 9) if two else (-1.30, -1.00, -0.70, -0.40, -0.10)):
        top = float(np.interp(z, [b[0] for b in BODY], [b[1] for b in BODY]))
        bot = float(np.interp(z, [b[0] for b in BODY], [b[2] for b in BODY]))
        hw = float(np.interp(z, [b[0] for b in BODY], [b[3] for b in BODY]))
        for f in ((-0.9, -0.6, -0.3, 0.0, 0.3, 0.6, 0.9) if two else (-0.9, -0.45, 0.0, 0.45, 0.9)):
            x = f * 0.55 * hw
            drop = 0.05 * (top - bot) * f * f
            # denser rows take smaller feathers, or the mantle closes into one sheet
            add("body", (x, top - drop + 0.03, z), (f * 0.35, -0.10 * abs(f), 1.0), 0.36 if two else 0.44,
                0.15 if two else 0.20, MANTLE, "contour")
    # the forearm fans: from the forearm's trailing edge, hanging back and down to the sheet's
    # outline (to y 0.75 at the wrist, 1.15 at the elbow)
    for side, bone in ((-1, "arm_l"), (1, "arm_r")):
        for f in np.linspace(0.0, 1.0, 9 if two else 6):
            # along the forearm from the elbow (z -1.30, y 1.38) to the hand (-1.69, 0.92)
            z = -1.30 + (-1.69 + 1.30) * f
            y = 1.38 + (0.92 - 1.38) * f
            ln = 0.26 + 0.16 * f
            add(bone, (0.44 * side, y, z + 0.05), (0.15 * side, -1.0, 0.55 - 0.3 * f), ln, 0.13,
                mix(MANTLE, FEATHER_TIP, 0.35 + 0.4 * f), "fan")
    # the tail fan: a spread of feathers either side of the last third of the tail, longest at the tip
    for z in (np.linspace(1.60, 2.90, 12) if two else (1.70, 1.95, 2.20, 2.45, 2.70, 2.90)):
        f = max(0.0, (z - 1.70) / 1.20)
        y = float(np.interp(z, [t[0] for t in TAIL] + [TAIL_TIP[2]], [(t[1] + t[2]) / 2 for t in TAIL] + [TAIL_TIP[1]]))
        ln = 0.30 + 0.22 * f
        for side in (-1, 1):
            add("tail_2", (0.06 * side, y - 0.03, z), (side * 0.9, -0.35, 0.6 + 0.3 * f), ln, 0.12,
                mix(CREAM, FEATHER_TIP, f), "fan")
        add("tail_2", (0.0, y - 0.06, z), (0.0, -1.0, 0.5), 0.22 + 0.10 * f, 0.12, mix(CREAM, FEATHER_TIP, f), "fan")
    add("tail_2", (0.0, TAIL_TIP[1], TAIL_TIP[2] - 0.02), (0.0, -0.1, 1.0), 0.40, 0.09, FEATHER_TIP, "fan")
    return out


FEATHERS = _feathers()

# How a card is turned about its direction. "contour": it lies on the skin,
# its face along the normal out from the bone's axis through the base.
# "fan" and "crest": it stands across the bone, its plane holding the
# feather's direction and the bone's axis (the forearm's fans hang in the
# side plane, the tail's spread flat either side of it, the crest stands in
# the midline). The axes are the rest pose's.
CARD_AXIS = {
    "head": tuple(unit(HEAD_NOSE - HEAD_BACK)),
    "neck": tuple(unit(np.array([0.0, 2.45 - 2.02, -1.86 + 1.57]))),
    "body": (0.0, 0.0, 1.0),
    "arm_l": tuple(unit(np.array([0.0, 0.92 - 1.38, -1.69 + 1.31]))),
    "arm_r": tuple(unit(np.array([0.0, 0.92 - 1.38, -1.69 + 1.31]))),
    "tail_2": (0.0, 0.0, 1.0),
}


def feather_quads():
    """Each card as four corners (base left, base right, tip right, tip left) in the
    trace's frame, with its rgb 0-255 and kind, for previews."""
    out = []
    for bone, base, d, ln, w, col, kind in FEATHERS:
        b, d = np.array(base, float), np.array(d, float)
        ax = np.array(CARD_AXIS[bone], float)
        if kind == "contour":
            # out from the bone's axis through the base: for the body and neck, up and out
            n = unit(np.array([b[0], 1.0, 0.0]) - d * (d @ np.array([b[0], 1.0, 0.0])))
            side = unit(np.cross(d, n))
        else:
            side = unit(np.cross(d, np.cross(ax, d))) if abs(ax @ d) < 0.98 else unit(np.cross(d, X))
        tipw = w * (0.55 if kind == "crest" else 0.85)
        out.append((np.array([b - side * w / 2, b + side * w / 2, b + d * ln + side * tipw / 2,
                              b + d * ln - side * tipw / 2]), col, kind))
    return out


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
    print(len(FEATHERS), "feather cards")
