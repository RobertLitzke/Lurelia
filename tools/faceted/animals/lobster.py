"""American lobster, with no sheet: built from the library entry and the voxel lobster.

library/creatures/lobster.json: about half a metre with the claws, dark
mottled olive-brown above, orange-tinged beneath, the claws and legs tipped
red-orange, long red antennae. Its rig is the octopus plan (anim: creatures/
octopus.rs): a body, a `tail` bone for the abdomen and fan, and eight
two-bone `arm` chains (leg_rN, leg_rN_low) that the creep mover lays out on
the bed like an octopus's arms. There are no claw bones: the voxel claws are
on the body, and so are these.

The only crustacean module was the bone crab (bone_crab.py); its frame is the
crab rig's (turned a quarter) and its legs are bones with knobs, so this keeps
only its way of building a limb (rings along a path, wider at the joints,
dark tips) and is built in the kit's own frame, facing -z with the right at
+x, at the voxel lobster's size. Parts, each its own skin:

- the carapace: rounded rings from a short rostrum back to the abdomen, a
  groove (a tighter ring) behind the head;
- the abdomen: six segments, each a full ring and a tighter one at its seam,
  so it reads as plates; tagged `tail` with its root inside the carapace;
- the tail fan: a telson and two uropods a side, thin lens plates, on `tail`;
- two big claws on short arms: a swollen hand and two fingers, the right a
  heavier crusher; on `body`;
- eight walking legs, four-sided, up to a knee and down to a red tip, each
  tagged `leg_rN+leg_rN_low`;
- eyes on short stalks and two long antennae, thin three-sided strips that
  sweep forward and out, then back; on `body`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "lobster"
TITLE = "American lobster"
GAME_CREATURE = "lobster"
SCALE = 1.0  # built in metres at the voxel lobster's size
HEAD_FOCUS = (0.0, 0.07, -0.17)
ORGANIC = 1.0
REFS = {}

# library/creatures/lobster.json
SHELL = rgb(66, 74, 56)
DARK = rgb(38, 42, 34)
UNDER = rgb(150, 112, 64)
LEG = rgb(112, 82, 56)
TIP = rgb(176, 76, 42)
EYE = rgb(12, 12, 12)
SHELL_LIGHT = mix(SHELL, UNDER, 0.25)
ACCENTS = [EYE]


def mottle(c, base=SHELL):
    h = hash3(np.asarray(c) * 61.0 + 1.7)
    if h > 0.35:
        return mix(base, DARK, 0.55)
    if h < -0.55:
        return mix(base, SHELL_LIGHT, 0.6)
    return base


def shell_colour(c, mid_y, bot_y):
    """Olive above, orange-tinged below the side's middle."""
    t = smooth(mid_y, bot_y, c[1])
    return mix(mottle(c), UNDER, 0.85 * t)


# ------------------------------------------------------------------ carapace
CARA = [  # z, top, bottom, half-width
    (-0.165, 0.074, 0.052, 0.014),
    (-0.140, 0.084, 0.044, 0.028),
    (-0.110, 0.095, 0.034, 0.041),
    (-0.085, 0.098, 0.030, 0.046),  # the groove behind the head
    (-0.060, 0.104, 0.026, 0.053),
    (-0.010, 0.107, 0.025, 0.056),
    (0.040, 0.100, 0.030, 0.051),
]
FAR_CARA = (0, 2, 4, 6)
ROSTRUM = (0.0, 0.070, -0.195)
CARA_END = (0.0, 0.064, 0.050)


def section(top, bot, w, level):
    d = top - bot
    half = [(0.0, top), (0.62 * w, top - 0.08 * d), (0.97 * w, top - 0.36 * d), (w, top - 0.62 * d),
            (0.70 * w, bot + 0.05 * d), (0.0, bot)]
    return full_ring(half if level == 0 else [half[i] for i in (0, 2, 4, 5)])


def carapace(m, level):
    rows = CARA if level == 0 else [CARA[i] for i in FAR_CARA]
    rings = [np.array([(x, y, z) for x, y in section(t, b, w, level)]) for z, t, b, w in rows]

    def col(c, i, j):
        z = c[2]
        top = float(np.interp(z, [r[0] for r in CARA], [r[1] for r in CARA]))
        bot = float(np.interp(z, [r[0] for r in CARA], [r[2] for r in CARA]))
        return shell_colour(c, bot + 0.55 * (top - bot), bot + 0.2 * (top - bot))

    skin(m, rings, col, start=ROSTRUM, end=CARA_END, seed=1, organic=ORGANIC)


# ------------------------------------------------------------------ abdomen and fan
# Six segments from inside the carapace back; each (z, top, bottom, half-width)
# at its middle, with a tighter ring at the seam behind it. It curls down a
# little toward the fan.
SEGS = [
    (0.035, 0.088, 0.030, 0.044),
    (0.070, 0.090, 0.030, 0.046),
    (0.102, 0.088, 0.028, 0.045),
    (0.133, 0.083, 0.026, 0.042),
    (0.162, 0.076, 0.024, 0.037),
    (0.189, 0.067, 0.022, 0.031),
]
SEAM = 0.88  # a seam ring's share of the segment's size
TAIL_END = (0.0, 0.040, 0.214)


def abdomen(m, level):
    rows = []
    for k, (z, t, b, w) in enumerate(SEGS):
        rows.append((z, t, b, w))
        if level == 0 and k < len(SEGS) - 1:
            z2 = 0.5 * (z + SEGS[k + 1][0]) + 0.004
            mid = 0.5 * (t + b)
            rows.append((z2, mid + (t - mid) * SEAM, mid - (mid - b) * SEAM, w * SEAM))
    if level:
        rows = [rows[i] for i in (0, 2, 4, 5)]
    rings = [np.array([(x, y, z) for x, y in section(t, b, w, level)]) for z, t, b, w in rows]

    def col(c, i, j):
        mid = float(np.interp(c[2], [r[0] for r in SEGS], [0.5 * (r[1] + r[2]) for r in SEGS]))
        return shell_colour(c, mid - 0.004, mid - 0.022)

    skin(m, rings, col, start="flat", end=TAIL_END, seed=2, organic=ORGANIC)


# the fan's plates: root (x, y, z), tip (x, y, z), half-width; a thin lens each
FAN = [
    ((0.0, 0.040, 0.200), (0.0, 0.030, 0.290), 0.020),     # the telson
    ((0.014, 0.040, 0.198), (0.042, 0.030, 0.278), 0.018),  # inner uropods
    ((0.024, 0.040, 0.192), (0.060, 0.028, 0.262), 0.016),  # outer uropods
]


def plate(m, root, tip, w, level, col):
    root, tip = np.array(root, float), np.array(tip, float)
    a = unit(tip - root)
    side = unit(np.cross(UP, a))
    if side[0] < 0:
        side = -side
    th = 0.0035
    rings = []
    for s, k in ((0.3, 0.9), (0.75, 0.95)) if level == 0 else ((0.5, 1.0),):
        p = root + (tip - root) * s
        rings.append(np.array([p + side * w * k, p + UP * th, p - side * w * k, p - UP * th]))
    skin(m, rings, col, start=root, end=tip)


def fan(m, level):
    def col(c, i, j):
        return mix(mottle(c), TIP, 0.35 + 0.4 * smooth(0.24, 0.29, c[2]))

    for root, tip, w in FAN:
        for sx in ((1,) if root[0] == 0 else (1, -1)):
            r = (root[0] * sx, root[1], root[2])
            t = (tip[0] * sx, tip[1], tip[2])
            plate(m, r, t, w, level, col)


# ------------------------------------------------------------------ claws
# On the right (+x); the left mirrors it, a little slimmer (the cutter; the
# right is the crusher). Arm path, then the hand's rings and the fingers.
ARM = [((0.034, 0.040, -0.100), 0.011), ((0.070, 0.038, -0.130), 0.012), ((0.088, 0.040, -0.165), 0.014)]
HAND = [  # centre, half-width (out), half-height
    ((0.092, 0.042, -0.170), 0.020, 0.016),
    ((0.098, 0.044, -0.200), 0.040, 0.030),
    ((0.100, 0.044, -0.232), 0.044, 0.033),
    ((0.098, 0.043, -0.262), 0.034, 0.025),
]
FINGERS = [  # root offset (out, up) from the hand's end, tip
    ((0.014, 0.008), (0.116, 0.050, -0.318)),  # the dactyl, outer and upper
    ((-0.012, -0.006), (0.090, 0.038, -0.314)),
]


def claw(m, level, side):
    k = 1.0 if side > 0 else 0.86
    mx = np.array([side, 1.0, 1.0])

    def P(p):
        return np.array(p, float) * mx

    # the arm
    path = [P(p) for p, _ in ARM]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r * k, r * k, 0.3)) for p, (t, u, v), (_, r) in zip(path, fr, ARM)]
    skin(m, rings, lambda c, i, j: mix(mottle(c), UNDER, 0.6 * smooth(0.036, 0.028, c[1])), start="flat", end="flat")
    # the hand: a swollen, flattened shell
    rows = HAND if level == 0 else [HAND[i] for i in (0, 1, 3)]
    sides = 8 if level == 0 else 6
    rings = []
    for c, w, h in rows:
        c = P(c)
        rings.append(np.array([c + np.array([w * k * math.cos(a) * side, h * k * math.sin(a), 0.0])
                               for a in (2 * math.pi * q / sides + math.pi / sides for q in range(sides))]))
    end = P(HAND[-1][0])

    def hand_col(c, i, j):
        base = mix(mottle(c), UNDER, 0.7 * smooth(0.032, 0.014, c[1]))
        return mix(base, TIP, 0.7 * smooth(-0.235, -0.265, c[2]))

    skin(m, rings, hand_col, start=P(HAND[0][0]) + np.array([0, 0, 0.01]), end=end + np.array([0, 0, -0.012]))
    # the fingers: three-sided cones, red-orange at the tips
    for (o, u), tip in FINGERS:
        root = end + np.array([o * side, u, -0.004])
        tip = P(tip)
        mid = root + (tip - root) * 0.5
        fpath = [root, mid]
        ff = path_frames(fpath, flip_up=False)
        r0 = 0.014 * k
        frings = [place(p, uu, vv, poly(3, r0 * s_, r0 * s_ * 0.8, 0.5)) for p, (t, uu, vv), s_ in zip(fpath, ff, (1.0, 0.6))]
        skin(m, frings, lambda c, i, j: TIP if i >= 1 else mix(SHELL, TIP, 0.4), start="flat", end=tip)


# ------------------------------------------------------------------ legs
LEG_Z = [-0.066, -0.030, 0.006, 0.040]
HIP = (0.034, 0.042)   # out, up: the leg's root under the carapace's side
KNEE = (0.085, 0.060)  # up to the knee
FOOT = (0.140, 0.002)  # and down to the tip on the bed
LEG_R = [0.0075, 0.0065, 0.0045, 0.0025]


def leg(m, level, side, n):
    z = LEG_Z[n]
    rake = (n - 1.5) * 0.012  # front legs reach forward, back legs back
    hip = np.array([HIP[0] * side, HIP[1], z])
    knee = np.array([KNEE[0] * side, KNEE[1], z + rake])
    foot = np.array([FOOT[0] * side, FOOT[1], z + 2.6 * rake])
    # a row just short of the knee keeps the upper segment's faces on the upper
    # bone (export.py binds a face to the furthest bone any corner lies past)
    path = [hip - np.array([0.012 * side, 0.0, 0.0]), hip + (knee - hip) * 0.8, knee + (foot - knee) * 0.12,
            knee + (foot - knee) * 0.6, foot + (knee - foot) * 0.12]
    fr = path_frames(path, flip_up=False)
    radii = [LEG_R[0], LEG_R[1], LEG_R[1] * 0.95, LEG_R[2], LEG_R[3]]
    rings = [place(p, u, v, poly(4, r, r, 0.785)) for p, (t, u, v), r in zip(path, fr, radii)]

    def col(c, i, j):
        return TIP if i >= 3 else mix(LEG, UNDER, 0.3) if i == 2 else LEG

    skin(m, rings, col, start="flat", end=foot)


# ------------------------------------------------------------------ head: eyes and antennae
EYE_AT = (0.020, 0.084, -0.150)
ANTENNA = [(0.012, 0.074, -0.168), (0.030, 0.082, -0.215), (0.075, 0.088, -0.270), (0.150, 0.082, -0.300),
           (0.225, 0.066, -0.285), (0.285, 0.048, -0.245)]


def head_bits(m, level, side):
    mx = np.array([side, 1.0, 1.0])
    # an eye: a short stalk and a dark bulb, one skin
    base = np.array(EYE_AT) * mx - np.array([0.008 * side, 0.006, -0.004])
    top = np.array(EYE_AT) * mx
    out = unit(top - base)
    u = unit(np.cross(UP, out)) if abs(out @ UP) < 0.95 else X
    v = np.cross(out, u)
    n = 5 if level == 0 else 4
    ring = [top + (u * math.cos(2 * math.pi * q / n) + v * math.sin(2 * math.pi * q / n)) * 0.0075 for q in range(n)]
    skin(m, [np.array(ring)], lambda *_: EYE, start=base, end=top + out * 0.008)
    # an antenna: a thin three-sided strip along a curve, red, tapering
    pts = catmull([np.array(p) * mx for p in ANTENNA], 2 if level == 0 else 1)
    fr = path_frames(pts, flip_up=False)
    rings = []
    for k, (p, (t, uu, vv)) in enumerate(zip(pts[:-1], fr[:-1])):
        r = 0.0045 * (1.0 - 0.75 * k / (len(pts) - 1))
        rings.append(place(p, uu, vv, poly(3, r, r * 0.7, 0.5)))
    skin(m, rings, lambda c, i, j: TIP if i > 0 else mix(SHELL, TIP, 0.5), start="flat", end=pts[-1])


# ------------------------------------------------------------------ rig
RANGES = {}
TAGS = []
JOINTS = {}
FEED = {}


def _bones():
    out = [("body", None, (0.0, 0.045, -0.003), 0.0), ("tail", "body", (0.0, 0.055, 0.050), 0.03)]
    for n, z in enumerate(LEG_Z):
        rake = (n - 1.5) * 0.012
        for s, side in (("r", 1), ("l", -1)):
            out.append((f"leg_{s}{n}", "body", (HIP[0] * side, HIP[1], z), 0.008))
            out.append((f"leg_{s}{n}_low", f"leg_{s}{n}", (KNEE[0] * side, KNEE[1], z + rake), 0.008))
    return out


BONES = _bones()


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    marks = [("carapace", "body", carapace, ()), ("abdomen", "tail", abdomen, ()), ("fan", "tail:rigid", fan, ())]
    for side, s in ((1, "r"), (-1, "l")):
        marks += [(f"claw_{s}", "body:rigid", claw, (side,)), (f"head_{s}", "body:rigid", head_bits, (side,))]
        marks += [(f"leg_{s}{n}", f"leg_{s}{n}+leg_{s}{n}_low", leg, (side, n)) for n in range(4)]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        print("  " + ", ".join(f"{k} {b - a}" for k, (a, b) in RANGES.items()))
