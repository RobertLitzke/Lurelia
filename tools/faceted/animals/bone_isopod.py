"""Bone isopod, traced from refs/bone_isopod_sheet.jpg (the user's sheet, 2000x1125
four-view: front top-left, side top-right, top bottom-left, 3/4 bottom-right).

The bone crab's companion on Ribshore: a giant sea louse in bleached bone. A
skull-like head shield with two big amber-brown eyes in bony sockets, long
jointed antennae and small mouthparts; eleven overlapping back plates shaped
like vertebrae, each with a raised spinous ridge and flanks that run down to
points; a tapering tail ending in four pointed uropods; fourteen thin jointed
legs with knobs at the joints and dark claw tips.

Code copied from the bone crab (bone_crab.py): the palette, `spike`, `seat`,
the socket and the knobbed bone legs. Unlike the crab it is built and rigged
in the kit's own frame (facing -z, right at +x), because it walks forward.

The rig (library/creatures/bone_isopod.json) names no plan, so motors.rs moves
it as a quadruped: each one-bone leg swings fore and aft about its hip by
pitch, the pair 0 legs a quarter-cycle off the rest. motors.rs `crab` only
walks sideways (it pitches each leg along its own length, toward the side the
crab walks to), and `sprawler` rolls every leg up by 0.5 while walking, which
lifts a splayed foot about 15 cm off the ground. The fourteen legs are three
bones a side: leg_fr the front three legs (pair 1), leg_mr the next two and
leg_hr the hind two (both pair 0; see GROUPS for why). The antennae and mouthparts are on `head`, the tail and
uropods on `body`.

Size: 1.0 m from the head shield's front to the uropod tips (a fantasy giant,
about a dog's size), 0.52 m to the tops of the ridges, the back plates 0.46 m
across, the feet 0.80 m across. Side panel 0.123 cm a pixel. The top panel is
drawn at about the side panel's scale (head to uropods); the front panel paints
the plates a fifth wider than the top panel: widths take the middle.

The side panel is cut by saturation (`--bg sat`, which keeps the legs apart),
the top panel by `rows`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bone_isopod"
TITLE = "Bone isopod"
GAME_CREATURE = "bone_isopod"
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.31, -0.46)  # the face (compare.py's head shot)
ORGANIC = 1.0
K = 1.0 / 810  # metres a pixel of the side panel
REFS = {
    "side": dict(image="refs/bone_isopod_sheet.jpg", crop=(970, 90, 1930, 580), floor_cut=465, bg="sat",
                 nose_px=140, rump_px=950, ground_px=472, nose_z=-0.5, length=1.0),
    "top": dict(image="refs/bone_isopod_sheet.jpg", crop=(90, 610, 940, 1090), bg="rows",
                nose_px=125, rump_px=830, mid_px=245, nose_z=-0.5, length=1.0),
}

# The bone crab's palette (bone_crab.py), and the isopod's own eyes.
BONE_LIGHT = rgb(226, 212, 180)   # the plates' lit tops, the head shield
BONE = rgb(200, 180, 142)          # the plates and legs
BONE_MID = rgb(174, 150, 112)      # the plates' fronts, under the plate before
BONE_SHADE = rgb(138, 116, 86)     # the plates' undersides, the joints' creases
UNDER = rgb(126, 106, 80)          # the body between and under the plates
TIP = rgb(82, 62, 48)              # leg, uropod and mouthpart tips
SOCKET = rgb(38, 26, 18)           # the eye sockets' floors
EYE = rgb(168, 104, 36)            # amber-brown
ACCENTS = [SOCKET, EYE, TIP]


def glow(c):
    """Nothing glows: the sheet's eyes are glossy, not lit."""
    return 0.0


# ------------------------------------------------------------------ helpers

def append(m, V, T, C, tags):
    V, T = np.asarray(V, float), np.asarray(T, int)
    m.V.append(V)
    m.T.append(T + m.nv)
    m.C.extend(list(C))
    m.tags.extend(tags if isinstance(tags, list) else [tags] * len(V))
    m.nv += len(V)


def left_tag(t):
    """leg_fr -> leg_fl; head and body stay."""
    base, rigid = (t[:-6], ":rigid") if t.endswith(":rigid") else (t, "")
    if base.startswith("leg_") and base.endswith("r"):
        base = base[:-1] + "l"
    return base + rigid


def both_sides(m, build_right):
    """Build a part on the right (+x) and add it and its mirror image."""
    tmp = Model()
    tmp.tag = m.tag
    build_right(tmp)
    if not tmp.V:
        return
    V, T, C = tmp.arrays()
    append(m, V, T, C, list(tmp.tags))
    append(m, V * np.array([-1.0, 1.0, 1.0]), T[:, ::-1], C, [left_tag(t) for t in tmp.tags])


def last_part(m):
    off = m.nv - len(m.V[-1])
    return m.V[-1], m.T[-1] - off


def lerp(a, b, t):
    return np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t


def frame(t):
    t = unit(t)
    up = UP if abs(t @ UP) < 0.9 else np.array([0.0, 0.0, -1.0])
    u = unit(np.cross(up, t))
    return u, np.cross(t, u)


def spike(m, base, a, L, r, col, sides=4, tip_col=None):
    """A pyramid sunk into a surface at `base`, pointing along a (bone_crab.py)."""
    a = unit(a)
    u, v = frame(a)
    b = np.asarray(base, float) - a * 0.01
    ring = [b + (u * math.cos(2 * math.pi * k / sides + 0.4) + v * math.sin(2 * math.pi * k / sides + 0.4)) * r
            for k in range(sides)]
    tip_col = BONE_LIGHT if tip_col is None else tip_col
    skin(m, [np.array(ring)], lambda c, i, j: mix(col, tip_col, 0.5) if i >= 0 else col,
         start=b - a * 0.005, end=b + a * (L + 0.01))


def seat(V, T, target, a, reach=1.0):
    hit, _ = surface_hit(V, T, np.asarray(target, float) + unit(a) * reach, -unit(a))
    return hit


# ------------------------------------------------------------------ body under the plates

CORE = [  # z, top, bottom, half-width: the soft body the plates ride on, dark in the gaps
    (-0.40, 0.38, 0.24, 0.12),
    (-0.30, 0.42, 0.225, 0.17),
    (-0.15, 0.44, 0.22, 0.185),
    (0.00, 0.43, 0.22, 0.185),
    (0.15, 0.39, 0.215, 0.165),
    (0.28, 0.32, 0.205, 0.13),
    (0.38, 0.26, 0.20, 0.09),
]


def core(m, level):
    rows = CORE if level == 0 else [CORE[i] for i in (0, 2, 4, 6)]
    rings = []
    for z, t, b, w in rows:
        h = t - b
        half = [(0.0, t), (0.75 * w, t - 0.25 * h), (w, b + 0.45 * h), (0.70 * w, b + 0.05 * h), (0.0, b)]
        rings.append(place(np.array([0.0, 0.0, z]), X, UP, full_ring(half)))
    skin(m, rings, lambda c, *_: mix(UNDER, BONE_SHADE, smooth(0.2, 0.32, c[1])),
         start="flat", end="flat", seed=3.0, organic=0.6 * ORGANIC)


# ------------------------------------------------------------------ back plates

PLATES = [  # z of the middle, top (without the ridge), rim (the flank points), half-width, ridge length:
    # the side panel's bands, widths between the top and front panels
    (-0.362, 0.445, 0.270, 0.180, 0.030),
    (-0.265, 0.462, 0.268, 0.205, 0.042),
    (-0.191, 0.478, 0.266, 0.218, 0.048),
    (-0.123, 0.484, 0.264, 0.225, 0.050),
    (-0.056, 0.478, 0.262, 0.228, 0.050),
    (0.012, 0.466, 0.258, 0.226, 0.048),
    (0.080, 0.447, 0.252, 0.218, 0.046),
    (0.141, 0.422, 0.245, 0.205, 0.042),
    (0.204, 0.398, 0.236, 0.188, 0.038),
    (0.266, 0.361, 0.226, 0.168, 0.032),
    (0.315, 0.330, 0.216, 0.148, 0.026),
    (0.364, 0.293, 0.205, 0.126, 0.020),
]
PLATE_LEN = [0.115] + [0.050] * 11  # front edge to back edge along the crown: dark gaps between
SWEEP = 0.040  # how far back a plate's flank points run past its crown (more toward the tail)
WAIST = 0.024  # how much shorter a plate is at its shoulders than at the crown and the flank


def plate_section(top, rim, w, level, back):
    """A thick arch: the crown, the shoulder, the flank running down to a point
    at the rim, and the inner edge back up inside the body."""
    h = top - rim
    tip = rim - (0.015 if back else 0.0)
    inner = rim + 0.42 * h
    if level == 0:
        half = [(0.0, top), (0.42 * w, top - 0.10 * h), (0.80 * w, top - 0.42 * h), (w, tip),
                (0.72 * w, inner - 0.12 * h), (0.0, inner)]
    else:
        half = [(0.0, top), (0.75 * w, top - 0.35 * h), (w, tip), (0.0, inner)]
    return full_ring(half)


def plate_colour(top, rim):
    def col(c, i, j):
        if i < 0:  # the caps: the back edge's face, in shade
            return BONE_MID
        if c[1] < rim + 0.25 * (top - rim):
            return mix(BONE_SHADE, BONE, smooth(rim - 0.01, rim + 0.25 * (top - rim), c[1]))
        return mix(BONE, BONE_LIGHT, smooth(rim + 0.4 * (top - rim), top, c[1]) * 0.85)
    return col


def plates(m, level):
    """Each plate is a band of two rings closed flat at both ends, the front a
    little smaller, with a gap to the next where the dark body shows."""
    tops = []
    for k, (z, top, rim, w, _) in enumerate(PLATES):
        L = PLATE_LEN[k]
        zf, zb = z - L / 2, z + L / 2
        front = place(np.array([0.0, 0.0, zf]), X, UP, plate_section(top - 0.006, rim + 0.012, w * 0.96, level, False))
        back = place(np.array([0.0, 0.0, zb]), X, UP, plate_section(top, rim, w, level, True))
        sweep = SWEEP * (1.0 + 0.6 * k / len(PLATES))
        for r in (front, back):  # the flanks sweep back, as the top panel's
            r[:, 2] += sweep * (np.abs(r[:, 0]) / w) ** 1.5
        if k:  # a waist at the shoulders, where the top panel shows the dark body through
            sh = np.abs(front[:, 0]) / w
            front[:, 2] += WAIST * np.exp(-((sh - 0.45) / 0.22) ** 2) * (front[:, 1] > rim + 0.3 * (top - rim))
        skin(m, [front, back], plate_colour(top, rim), start="flat", end="flat", seed=40.0 + k,
             organic=0.4 * ORGANIC if level == 0 else 0.0)
        tops.append((z, top))
    return tops


def ridges(m, level):
    """The spinous ridge on each plate: a blade, long front to back and thin
    across, leaning back like a vertebra's spine."""
    for k, (z, top, rim, w, L) in enumerate(PLATES):
        if level and k % 2:
            continue
        a = unit(np.array([0.0, 1.0, 0.45]))
        b = np.array([0.0, top - 0.012, z + 0.012])
        fz = unit(np.array([0.0, -a[2], a[1]]))  # along the plate, square to a
        ring = [b + X * 0.011, b + fz * 0.026, b - X * 0.011, b - fz * 0.020]
        tip = b + a * (L + 0.012) + fz * 0.008
        skin(m, [np.array(ring)], lambda c, i, j: mix(BONE, BONE_LIGHT, 0.6), start=b - a * 0.01, end=tip)


# ------------------------------------------------------------------ tail

TAIL = [  # z, top, bottom, half-width: the pleotelson behind the last plate
    (0.36, 0.27, 0.20, 0.10),
    (0.41, 0.235, 0.19, 0.08),
    (0.45, 0.205, 0.18, 0.05),
]
TAIL_TIP = (0.0, 0.185, 0.49)
UROPODS = [  # the right uropods: base, middle, tip, base radius
    ([(0.080, 0.205, 0.39), (0.115, 0.175, 0.45), (0.130, 0.150, 0.52)], 0.024),
    ([(0.045, 0.195, 0.42), (0.060, 0.170, 0.48), (0.068, 0.155, 0.545)], 0.020),
]


def tail(m, level):
    rows = TAIL if level == 0 else TAIL[::2]
    rings = []
    for z, t, b, w in rows:
        h = t - b
        half = [(0.0, t), (0.8 * w, t - 0.2 * h), (w, b + 0.35 * h), (0.5 * w, b), (0.0, b)]
        rings.append(place(np.array([0.0, 0.0, z]), X, UP, full_ring(half)))
    skin(m, rings, lambda c, *_: mix(BONE_SHADE, BONE_LIGHT, smooth(0.18, 0.26, c[1])),
         start="flat", end=np.array(TAIL_TIP), seed=7.0, organic=0.5 * ORGANIC)


def uropods(m, level):
    def right(t):
        for pts, r in (UROPODS if level == 0 else UROPODS[:1]):
            horn(t, pts, r, r * 0.45, 4, 0.03, BONE, tip_from=0.45, mid_col=BONE_LIGHT, tip_col=TIP)
    both_sides(m, right)


# ------------------------------------------------------------------ head

HEAD = [  # z, top, bottom, half-width: the side panel's outline, widths between the top and front panels
    (-0.36, 0.400, 0.235, 0.120),
    (-0.42, 0.372, 0.228, 0.132),
    (-0.46, 0.346, 0.228, 0.124),
    (-0.495, 0.312, 0.237, 0.092),
]
HEAD_TIP = (0.0, 0.276, -0.52)


def head_section(top, bot, w, level):
    h = top - bot
    if level == 0:
        half = [(0.0, top), (0.45 * w, top - 0.04 * h), (0.90 * w, top - 0.28 * h), (w, bot + 0.45 * h),
                (0.70 * w, bot + 0.10 * h), (0.30 * w, bot), (0.0, bot + 0.02 * h)]
    else:
        half = [(0.0, top), (0.9 * w, top - 0.25 * h), (w, bot + 0.4 * h), (0.4 * w, bot), (0.0, bot)]
    return full_ring(half)


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 3)]
    rings = [place(np.array([0.0, 0.0, z]), X, UP, head_section(t, b, w, level)) for z, t, b, w in rows]
    col = lambda c, *_: mix(BONE_SHADE, BONE_LIGHT, smooth(0.22, 0.34, c[1]))  # noqa: E731
    skin(m, rings, col, start="flat", end=np.array(HEAD_TIP), seed=2.0, organic=0.5 * ORGANIC)


# (aim, look, half-width, half-height, eye radius, slant): the eyes on the head's front corners
EYES = (np.array([0.090, 0.320, -0.455]), unit(np.array([0.62, 0.12, -0.78])), 0.036, 0.034, 0.031, -0.15)


def socket(t, V, T, level, aim, look, A, B, er, slant):
    """bone_crab.py's socket: a bony rim raised round an oval, a wall down to a
    dark floor, here filled by a big glossy eye that stands proud of the rim."""
    n = look
    c = seat(V, T, aim, n)
    if c is None:
        raise SystemExit(f"socket at {aim} missed its surface")
    tt = unit(np.cross(UP, n))
    if tt[2] > 0:
        tt = -tt
    vv = np.cross(n, tt)
    k = 7 if level == 0 else 5
    ring = [(A * math.cos(2 * math.pi * i / k), B * math.sin(2 * math.pi * i / k)) for i in range(k)]
    cs, sn = math.cos(slant), math.sin(slant)
    ring = [(x * cs - y * sn, x * sn + y * cs) for x, y in ring]

    def on(x, y):
        q = c + tt * x + vv * y
        hit = seat(V, T, q, n, 0.3)
        return q if hit is None else hit

    top = max(float((on(x * s, y * s) - c) @ n) for x, y in ring for s in (1.3, 0.9, 0.5))
    outer = np.array([on(x * 1.45, y * 1.45) - n * 0.012 for x, y in ring])
    lvl = lambda s, h: np.array([c + tt * x * s + vv * y * s + n * (top + h) for x, y in ring])  # noqa: E731
    rings = [outer, lvl(1.2, 0.016), lvl(1.02, 0.010)] if level == 0 else [outer, lvl(1.15, 0.016)]
    col = lambda cc, i, j: (BONE_LIGHT, BONE, SOCKET)[min(max(i, 0), 2)]  # noqa: E731
    skin(t, rings, col, start="flat", end="flat")
    # the eye: a low faceted dome on the socket's floor
    e = c + n * (top + 0.004)
    kk = 6 if level == 0 else 5
    base = np.array([e + (tt * math.cos(2 * math.pi * i / kk) + vv * math.sin(2 * math.pi * i / kk)) * er for i in range(kk)])
    mid = np.array([e + n * er * 0.55 + (tt * math.cos(2 * math.pi * (i + 0.5) / kk) + vv * math.sin(2 * math.pi * (i + 0.5) / kk)) * er * 0.72
                    for i in range(kk)])
    if level == 0:
        skin(t, [base, mid], lambda cc, i, j: EYE if i < 1 else mix(EYE, BONE_LIGHT, 0.25),
             start=e - n * 0.01, end=e + n * er * 0.95)
    else:
        skin(t, [base], lambda *_: EYE, start=e - n * 0.01, end=e + n * er * 0.9)


MOUTH = [  # the right mouthparts under the head's front: base, middle, tip, base radius
    ([(0.032, 0.240, -0.47), (0.042, 0.200, -0.50), (0.024, 0.165, -0.49)], 0.020),
    ([(0.078, 0.240, -0.44), (0.092, 0.195, -0.47), (0.072, 0.160, -0.47)], 0.016),
]
ANTENNA = [(0.045, 0.272, -0.505), (0.110, 0.272, -0.560), (0.190, 0.240, -0.610), (0.260, 0.180, -0.645),
           (0.300, 0.150, -0.665)]


def mouth_and_antennae(m, level):
    def right(t):
        for pts, r in MOUTH[:1]:
            horn(t, pts, r, r * 0.5, 4, 0.02, BONE_LIGHT, tip_from=0.5, mid_col=BONE, tip_col=TIP)
        # the antenna: a thin jointed bone, knobs at the joints, darkening to the tip
        P = catmull(ANTENNA, 2 if level == 0 else 1)
        fr = transport(P)
        rings = []
        for i, (p, (tt, u, v)) in enumerate(zip(P, fr)):
            r = (0.015 - 0.007 * i / (len(P) - 1)) * (1.25 if i % 2 == 0 else 0.85)
            rings.append(place(p, u, v, poly(4, r, r, 0.4)))
        n = len(rings)
        skin(t, rings, lambda c, i, j: mix(BONE, TIP, smooth(0.55, 1.0, (i + 0.5) / n)),
             start=P[0] - fr[0][0] * 0.02, end=P[-1] + fr[-1][0] * 0.05, seed=9.0)
    both_sides(m, right)


# ------------------------------------------------------------------ legs

LEGS = [  # the right legs, front to back: coxa, knee, ankle, tip (library/creatures/bone_isopod.json's voxel legs)
    # the first pair held up and hooked forward under the head, as the side and front panels draw it
    ((0.10, 0.240, -0.37), (0.17, 0.200, -0.44), (0.17, 0.110, -0.48), (0.13, 0.060, -0.465)),
    ((0.14, 0.240, -0.29), (0.27, 0.200, -0.32), (0.34, 0.090, -0.35), (0.36, 0.0, -0.36)),
    ((0.15, 0.240, -0.20), (0.29, 0.200, -0.21), (0.37, 0.090, -0.225), (0.39, 0.0, -0.23)),
    ((0.15, 0.240, -0.11), (0.30, 0.200, -0.105), (0.38, 0.090, -0.10), (0.40, 0.0, -0.10)),
    ((0.15, 0.240, -0.02), (0.29, 0.200, 0.008), (0.37, 0.090, 0.03), (0.39, 0.0, 0.04)),
    ((0.15, 0.235, 0.07), (0.28, 0.195, 0.12), (0.35, 0.085, 0.165), (0.37, 0.0, 0.18)),
    ((0.13, 0.230, 0.16), (0.25, 0.190, 0.235), (0.31, 0.080, 0.30), (0.33, 0.0, 0.32)),
]
# (bone, pair, legs). The pair is chosen for motors.rs `key` lying, which
# pitches pair 0 legs by -1.45 and the rest by +1.45 about the bone's joint:
# legs whose feet reach back must be pair 0 to fold up, not down into the
# ground, and legs reaching forward the rest. So the middle and hind bones
# are both pair 0 and the front bone (the first three legs) pair 1; the walk
# only uses the pair to set the front-or-hind phase.
GROUPS = [("leg_fr", 1, (0, 1, 2)), ("leg_mr", 0, (3, 4)), ("leg_hr", 0, (5, 6))]
# (segment, share along it, radius, knob): from inside the body to the dactyl
LEG_RINGS = [
    (0, 0.0, 0.020, True),     # the coxa's knob, under the plate
    (1, 0.0, 0.021, True),     # the knee
    (1, 0.50, 0.012, False),
    (2, 0.0, 0.017, True),     # the ankle
    (2, 0.50, 0.010, False),
]
FAR_LEG = (0, 1, 3, 4)


def leg_colour(knobs):
    def col(c, i, j):
        y = c[1]
        if y < 0.075:
            return mix(BONE_MID, TIP, smooth(0.07, 0.03, y))
        return BONE_LIGHT if knobs[min(max(i, 0), len(knobs) - 1)] else BONE
    return col


def leg(m, level, k):
    pts = [np.array(p, float) for p in LEGS[k]]
    rows = LEG_RINGS if level == 0 else [LEG_RINGS[i] for i in FAR_LEG]
    cs, rs, ts = [], [], []
    for seg, s, r, knob in rows:
        a, b = pts[seg], pts[seg + 1]
        cs.append(lerp(a, b, s))
        rs.append(r)
        d = unit(b - a)
        if knob and seg > 0 and s == 0.0:
            d = unit(unit(b - a) + unit(a - pts[seg - 1]))
        ts.append(d)
    fr = transport(cs)
    rings = []
    for p, r, d, (t, u, v) in zip(cs, rs, ts, fr):
        u = unit(u - d * (u @ d))
        v = np.cross(d, u)
        rings.append(place(p, u, v, poly(4, r, r, 0.4)))
    knobs = [row[3] for row in rows]
    # the dactyl curls in a little at its point
    tip = pts[3]
    skin(m, rings, leg_colour(knobs), start="flat", end=tip, seed=10.0 + k, organic=0.4 * ORGANIC)


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bone_isopod.json, no plan: a quadruped's
# motors). A leg bone's joint is the middle of its legs' coxae.
BONES = [("body", None, (0.0, 0.30, 0.0), 0.0), ("head", "body", (0.0, 0.30, -0.40), 0.0)]
for _name, _pair, _ks in GROUPS:
    _c = np.mean([LEGS[k][0] for k in _ks], axis=0)
    BONES += [(_name, "body", (float(_c[0]), float(_c[1]), float(_c[2])), 0.0),
              (_name[:-1] + "l", "body", (-float(_c[0]), float(_c[1]), float(_c[2])), 0.0)]
CARRY = []


def build(level=0, head_turn=None, rest=True):
    m = Model()

    def mark(name, tag, fn, *args):
        a = m.nv
        m.tag = tag
        out = fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        return out

    mark("core", "body", core)
    mark("plates", "body", plates)
    mark("ridges", "body", ridges)
    mark("tail", "body", tail)
    mark("uropods", "body", uropods)
    mark("head", "head", head)
    HV, HT = last_part(m)
    HV, HT = HV.copy(), HT.copy()
    a = m.nv
    m.tag = "head"
    both_sides(m, lambda t: socket(t, HV, HT, level, *EYES))
    RANGES["eyes"] = (a, m.nv)
    mark("mouth and antennae", "head", mouth_and_antennae)
    for name, _, ks in GROUPS:
        a = m.nv

        def right(t, ks=ks, name=name):
            t.tag = name
            for k in ks:
                leg(t, level, k)
        both_sides(m, right)
        RANGES[name[:-1]] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j, float) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# ------------------------------------------------------------------ poses

def iso_pose(joints, phase=None, trot=False, lie=0.0, feed=0.0, look=0.0):
    """motors.rs as it moves this rig, as a posed.py pose: `gait` (no plan, one
    bone legs: a pitch swing and a quarter of the knee lift as more pitch, the
    "front" legs (pair 0: here the middle and hind bones) apart from the
    rest), `key` lying (pair 0 legs -1.45, the rest 1.45, the body down
    0.72 of the hip height), `graze` with the rig's feed_head (0.3) and
    `look`'s yaw on the head."""
    legs = [b for b in joints if b.startswith("leg_")]
    leg_m = float(np.mean([joints[b][1] for b in legs]))
    pose = {b: [0.0, 0.0, 0.0] for b in joints}
    root = 0.0
    for b in legs:
        front, left = b[4] in "mh", b.endswith("l")  # pair 0 (GROUPS)
        pose[b][0] += lie * (-1.45 if front else 1.45)
    root -= 0.72 * leg_m * lie
    if phase is not None:
        a, k = (0.5, 0.85) if trot else (0.32, 0.55)
        for b in legs:
            front, left = b[4] in "mh", b.endswith("l")  # pair 0 (GROUPS)
            if trot:
                off = 0.0 if front == left else 0.5
            else:
                off = {(False, True): 0.0, (True, True): 0.25, (False, False): 0.5, (True, False): 0.75}[(front, left)]
            t = 2 * math.pi * (phase + off)
            pose[b][0] += a * math.sin(t) + k * max(math.cos(t), 0.0) * 0.25 * (1.0 if front else -1.0)
        root -= 0.03 * leg_m * abs(math.sin(4 * math.pi * phase))
    pose["head"][0] -= 0.3 * feed
    pose["head"][1] += look
    out = {b: tuple(v) for b, v in pose.items()}
    out["_root_y"] = root
    return out


ISO_POSES = [
    ("rest", {}),
    ("walk 0", dict(phase=0.0)),
    ("walk 0.25", dict(phase=0.25)),
    ("walk 0.5", dict(phase=0.5)),
    ("walk 0.75", dict(phase=0.75)),
    ("trot 0", dict(phase=0.0, trot=True)),
    ("feeding, looking aside", dict(feed=1.0, look=0.5)),
    ("lying", dict(lie=1.0)),
]


def _isopod_rig(names):
    return "leg_mr" in names and "leg_fr" in names and "head" in names


def _hook_tidy():
    """tidy.py's hidden-face test poses a rig in posed.py's quadruped poses,
    which never move the middle legs and never lie down: give it this rig's
    own poses (iso_pose) instead."""
    try:
        import tidy
    except Exception:
        return
    if getattr(tidy, "_isopod_hooked", False):
        return
    poses_for = tidy.poses_for

    def iso_poses_for(data, parents, rig=None):
        if _isopod_rig(data["joints"]):
            J = {b: np.array(j) for b, j in data["joints"].items()}
            return [(lb, iso_pose(J, **kw)) for lb, kw in ISO_POSES]
        return poses_for(data, parents, rig)

    tidy.poses_for = iso_poses_for
    tidy._isopod_hooked = True


_hook_tidy()


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        for k, (a, b) in RANGES.items():
            n = sum(1 for t in T if a <= t[0] < b)
            print(f"  {k}: {n}")
