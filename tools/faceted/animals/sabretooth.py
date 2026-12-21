"""Sabretooth cat, traced from refs/sabretooth_sheet.jpg (the user's four-view sheet).

Built on the lion (lion.py) the way the lioness is: it swaps the lion
module's tables and colours for the length of build(), with its own plain
neck and the sabres. Traced at 2.0 m nose to rump: a high shoulder hump
(1.30 m) and a back that slopes down to the rump, a deep chest and belly,
thick fore legs on big paws, a broad head with pale cheek ruffs, a short
muzzle, and a bobbed tail with a dark tip. The game's sabretooth is `like`
the cougar, as the lion is, so it takes the same rig (feedback: use the lion's
rigging).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import lion as base  # noqa: E402

NAME = "sabretooth"
TITLE = "Sabretooth"
GAME_CREATURE = "sabretooth"
# Traced at 2.0 m nose to rump. The voxel sabretooth is the cougar at 1.3
# against the lion's 1.35, so it is drawn at the lion's SCALE times 1.3/1.35.
SCALE = base.SCALE * 1.30 / 1.35
HEAD_FOCUS = tuple(np.array([0.0, 1.15, -0.98]) * SCALE)
ORGANIC = base.ORGANIC
REFS = {
    "side": dict(image="refs/sabretooth_sheet.jpg", crop=(1470, 150, 2420, 790), nose_px=13, rump_px=850,
                 ground_px=624, nose_z=-1.18, length=2.0, bg="sat"),
}

COLOURS = dict(
    COAT=rgb(198, 144, 86),
    COAT_TOP=rgb(184, 132, 80),
    BELLY=rgb(214, 202, 180),
    PAW=rgb(200, 156, 106),
    FACE=rgb(202, 150, 92),
    BROW=rgb(188, 138, 84),
    MUZZLE=rgb(229, 207, 170),
    CHIN=rgb(238, 228, 208),
    NOSE=rgb(140, 86, 72),
    DARK=rgb(60, 42, 30),
    TUFT=rgb(84, 60, 42),
)
CREAM = rgb(226, 214, 192)  # throat, chest and cheek ruffs
SABRE = rgb(234, 224, 196)
SABRE_ROOT = rgb(206, 190, 156)
ACCENTS = [COLOURS["NOSE"], COLOURS["DARK"], COLOURS["TUFT"], base.LID, base.EYE, SABRE]

# ------------------------------------------------------------------ body and legs
# back and belly lines from the side columns; widths the lion's, the shoulders full
_Z = [-0.66, -0.58, -0.48, -0.36, -0.24, -0.10, 0.04, 0.18, 0.32, 0.48, 0.64, 0.76, 0.85]
_TOP = [1.10, 1.24, 1.31, 1.30, 1.29, 1.21, 1.185, 1.18, 1.18, 1.17, 1.13, 1.07, 0.98]
_BOT = [0.74, 0.64, 0.57, 0.53, 0.51, 0.52, 0.52, 0.54, 0.57, 0.62, 0.66, 0.71, 0.77]
BODY = [(z, t, b, w * (1.04 if z < -0.2 else 1.0), k)
        for (z, _, _, w, k), t, b in zip(base.BODY, _TOP, _BOT)]

# fore legs a little further back than the lion's, closer in and thicker (front panel)
FORE = [(x * (0.80 if y > 0.95 else 0.90), z + 0.09, y, w * (0.95 if y > 0.95 else 1.15), f * 1.05, b * 1.05)
        for x, z, y, w, f, b in base.FORE]  # the top rows tucked in, or they stand out as a plank


def _hind_drop(y):
    """Lower the hind leg's top rows with the back, which slopes to the rump."""
    return 0.10 if y > 1.1 else 0.06 if y > 0.9 else 0.03 if y > 0.75 else 0.0


HIND = [(x, z + 0.03, y - _hind_drop(y), w, f, b) for x, z, y, w, f, b in base.HIND]

TAIL = [  # a bobbed tail: rooted in the rump, hanging, then out to a dark tip
    ((0.0, 1.06, 0.78), 0.050),
    ((0.0, 0.99, 0.855), 0.046),
    ((0.0, 0.88, 0.900), 0.040),
    ((0.0, 0.80, 0.950), 0.038),
    ((0.0, 0.765, 1.010), 0.040),
    ((0.0, 0.76, 1.050), 0.036),
]
TAIL_TIP = (0.0, 0.76, 1.085)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(base.COAT, base.TUFT, smooth(0.96, 1.02, c[2]))

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


# ------------------------------------------------------------------ neck and head

NECK = [  # z, crest, throat, half-width: from the side columns
    (-0.40, 1.30, 0.62, 0.22),   # inside the shoulders
    (-0.52, 1.35, 0.64, 0.21),
    (-0.62, 1.36, 0.80, 0.19),
    (-0.70, 1.38, 0.88, 0.17),
    (-0.78, 1.39, 0.94, 0.145),  # into the back of the head
]
NECK_END = np.array([0.0, 1.20, -0.84])


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 4)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        half = base.mane_half(a, w, a)
        if level:
            half = [half[q] for q in (0, 2, 4, 6, 7)]
        rings.append(np.array([(x, (top + bot) / 2 + y, z) for x, y in full_ring(half)]))
    zs = [z for z, *_ in NECK][::-1]

    def col(c, *_):
        lo = np.interp(c[2], zs, [b for _, _, b, _ in NECK][::-1])
        hi = np.interp(c[2], zs, [t for _, t, _, _ in NECK][::-1])
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        col = mix(CREAM, base.COAT, smooth(0.20, 0.42, f))  # cream down the throat and chest
        return mix(col, base.COAT_TOP, smooth(0.75, 0.95, f))

    skin(m, rings, col, start="flat", end=NECK_END, jitter=0.004 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.16, -0.78])
HEAD_NOSE = np.array([0.0, 1.07, -1.17])
EYE_S = 0.48
HEAD = [  # s: half-width, above the axis, below it, brow, jaw, flat top. Heights from the side
    # outline square to the axis; widths the skull's, narrower than the front panel,
    # whose outline at the eyes is the cheek ruffs (painted on in build())
    (0.00, (0.115, 0.165, 0.160, 0.92, 1.00, 0.85)),
    (0.15, (0.145, 0.205, 0.200, 0.94, 1.04, 0.85)),
    (0.30, (0.158, 0.210, 0.210, 0.96, 1.04, 0.85)),   # the cheeks
    (0.40, (0.152, 0.200, 0.215, 1.00, 1.02, 0.85)),
    (0.48, (0.142, 0.185, 0.200, 1.06, 0.88, 0.86)),   # the brow over the eyes
    (0.62, (0.118, 0.140, 0.170, 0.98, 0.82, 0.62)),   # the stop
    (0.74, (0.108, 0.105, 0.130, 0.94, 0.80, 0.55)),   # the whisker pads
    (0.85, (0.096, 0.080, 0.092, 0.92, 0.82, 0.55)),
    (0.93, (0.080, 0.055, 0.075, 0.90, 0.90, 0.58)),
    (1.00, (0.052, 0.030, 0.040, 0.90, 0.85, 0.60)),
]
EAR_BASE = np.array([0.140, 1.32, -0.80])
EAR_TIP = np.array([0.190, 1.395, -0.775])


def sabres(m, level):
    """Two long flat canines hanging from the upper lip, curving back to the tip."""
    path = [(0.085, 1.01, -1.045), (0.088, 0.93, -1.030), (0.090, 0.85, -1.005), (0.088, 0.785, -0.975),
            (0.086, 0.75, -0.955)]
    sizes = [(0.034, 0.014), (0.030, 0.013), (0.024, 0.011), (0.016, 0.008), (0.009, 0.005)]  # front-back, side
    if level:
        path, sizes = [path[i] for i in (0, 2, 4)], [sizes[i] for i in (0, 2, 4)]
    for side in (-1, 1):
        pts = np.array([np.array(p) * np.array([side, 1.0, 1.0]) for p in path])
        fr = transport(pts)
        rings = []
        for p, (t, u, v), (d, w) in zip(pts, fr, sizes):
            fb = unit(np.array([0.0, 0.0, -1.0]) - t * (-t[2]))  # forward, across the blade
            lat = unit(np.cross(t, fb))
            # a blade: sharp front edge, rounded back
            rings.append(place(p, lat, fb, [(0, d), (w, 0.1 * d), (0.7 * w, -0.7 * d), (-0.7 * w, -0.7 * d), (-w, 0.1 * d)]))
        n = len(rings)
        skin(m, rings, lambda c, i, j: SABRE_ROOT if i <= 0 else SABRE, start=pts[0] + UP * 0.01,
             end=pts[-1] - UP * 0.02 + np.array([0, 0, 0.006]))


def body_colour(c, *_):
    col = base_body_colour(c)
    # the cream chest between the fore legs and down the front
    return mix(col, CREAM, smooth(-0.42, -0.60, c[2]) * smooth(1.05, 0.85, c[1]))


base_body_colour = base.body_colour
SWAP = dict(BODY=BODY, FORE=FORE, HIND=HIND, TAIL=TAIL, TAIL_TIP=TAIL_TIP, HEAD_BACK=HEAD_BACK,
            HEAD_NOSE=HEAD_NOSE, HEAD=HEAD, EYE_S=EYE_S, EYE_SIZE=(0.042, 0.018), EAR_BASE=EAR_BASE,
            EAR_TIP=EAR_TIP, SCALE=SCALE, **COLOURS)

RANGES = {}
TAGS = []
JOINTS = {}
# The lion's rig (the cougar's bones), the joints moved to these tables. With
# no mane it feeds like the lioness: the neck joint low at the withers, the
# head joint at the back of the skull.
_J = {
    "body": ("body", None, (0.0, 0.95, 0.0), 0.0),
    "neck": ("neck", "body", (0.0, 0.85, -0.44), 0.22),
    "head": ("head", "neck", (0.0, 1.22, -0.78), 0.08),
    "ear_l": ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    "ear_r": ("ear_r", "head", tuple(EAR_BASE), 0.03),
    "leg_fl": ("leg_fl", "body", (-0.18, 1.02, -0.38), 0.16),
    "leg_fl_low": ("leg_fl_low", "leg_fl", (-0.18, 0.62, -0.37), 0.08),
    "leg_fr": ("leg_fr", "body", (0.18, 1.02, -0.38), 0.16),
    "leg_fr_low": ("leg_fr_low", "leg_fr", (0.18, 0.62, -0.37), 0.08),
    "leg_hl": ("leg_hl", "body", (-0.18, 0.97, 0.55), 0.16),
    "leg_hl_low": ("leg_hl_low", "leg_hl", (-0.17, 0.34, 0.83), 0.07),
    "leg_hr": ("leg_hr", "body", (0.18, 0.97, 0.55), 0.16),
    "leg_hr_low": ("leg_hr_low", "leg_hr", (0.17, 0.34, 0.83), 0.07),
    "tail": ("tail", "body", (0.0, 1.04, 0.80), 0.06),
}
BONES = [_J[b[0]] for b in base.BONES]
FEED = {"feed_head": -0.6, "feed_crouch": 0.10}


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    keep = {k: getattr(base, k) for k in SWAP}
    keep_bc = base.body_colour
    for k, v in SWAP.items():
        setattr(base, k, v)
    base.body_colour = body_colour
    try:
        m = Model()
        marks = [("body", "body", base.body, ())]
        marks += [("neck", "neck+head", neck, ()), ("head", "head", base.head, ()),
                  ("sabres", "head:rigid", sabres, ()),
                  ("ear_l", "ear_l", base.ear, (-1,)), ("ear_r", "ear_r", base.ear, (1,))]
        marks += [("fore_l", "leg_fl+leg_fl_low", base.leg, (-1, True, rest)),
                  ("fore_r", "leg_fr+leg_fr_low", base.leg, (1, True, rest)),
                  ("hind_l", "leg_hl+leg_hl_low", base.leg, (-1, False, rest)),
                  ("hind_r", "leg_hr+leg_hr_low", base.leg, (1, False, rest)),
                  ("tail", "tail", tail, ())]
        for name, tag, fn, args in marks:
            a = m.nv
            m.tag = tag
            fn(m, level, *args)
            RANGES[name] = (a, m.nv)
        V, T, C = m.arrays()
        C = C.copy()
        h0, h1 = RANGES["head"]
        for q, tri in enumerate(T):
            if h0 <= tri[0] < h1:
                c = V[tri].mean(0)
                # pale cheek ruffs behind and below the eyes, down to the jaw
                if abs(c[0]) > 0.08 and -0.97 < c[2] < -0.76 and 0.95 < c[1] < 1.17:
                    C[q] = mix(CREAM, C[q], 0.15)
        if head_turn:
            V = base.turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    finally:
        for k, v in keep.items():
            setattr(base, k, v)
        base.body_colour = keep_bc
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
