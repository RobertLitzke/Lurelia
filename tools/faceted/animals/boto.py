"""Boto (Amazon river dolphin), traced from refs/boto_sheet.jpg (the user's four-view sheet,
2576x1449).

Built on humpback.py the way the orca is: build() swaps the humpback module's tables and
part functions for the length of one call (_form.swapped) and runs the humpback's build().
The library boto has the cetacean rig (body, tail, fin_l, fin_r) of its own, with the same
bones as the humpback's. What changes from the orca:

- the body: one skin from the tip of the long beak to the tail stock, a seven-point
  half-section, the beak narrow and round, the melon rising steeply behind it, the
  widest point low on the head (the jaw) and mid-depth on the body;
- the sheet paints the dolphin pink all over, a lighter lilac-pink on the back, a paler
  belly and a cream throat and lower jaw below the mouth line, so the colour goes by
  the height of each face on its ring;
- broad paddle flippers, flukes from the top panel, and a falcate dorsal fin as the side
  panel draws it (the library's notes say a low ridge; the sheet is followed);
- a small eye seated close on the head (the humpback's eye stands 3 cm proud, which on a
  2 m animal is a bulge).

The side panel draws the tail stock bent down about 29 degrees behind the dorsal fin and
the flukes a little further. The rest pose is straight; the stock's rings were traced along
the drawn midline and straightened, and `bend()` (the orca's) puts the bend back for the
side REFS.

Traced at 2.2 m from the beak to the fluke tips (the library's "about 2.2 m"). The voxel
boto is 2.31 m long and its body 0.60 m deep, against the trace's 2.2 m and 0.52 m:
SCALE 1.13 matches the geometric mean of the two.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
import humpback as base  # noqa: E402
from _form import swapped  # noqa: E402

NAME = "boto"
TITLE = "Boto (Amazon river dolphin)"
GAME_CREATURE = "boto"
SCALE = 1.13
ORGANIC = 0.8
HEAD_FOCUS = tuple(np.array((0.0, 0.40, -0.80)) * SCALE)

REFS = {
    "side": dict(image="refs/boto_sheet.jpg", crop=(1350, 180, 2430, 640), nose_px=15, rump_px=1049,
                 ground_px=392, nose_z=-1.10, length=2.2, bg="edges",
                 build=dict(fin_pose=(0.49, 0.82), fluke_droop=0.35, bent=True)),
    "top": dict(image="refs/boto_sheet.jpg", crop=(180, 860, 1220, 1340), nose_px=18, rump_px=1019,
                mid_px=237, nose_z=-1.10, length=2.181, bg="rows", build=dict(fin_pose=(0.20, 0.55))),
}

# ------------------------------------------------------------------ colours
# Medians over bands of the side panel.
BACK = rgb(232, 180, 182)      # the lit back and melon, a lilac-pink
PINK = rgb(222, 158, 160)      # the flanks
SHADE = rgb(204, 136, 142)     # the lower flank
BELLY = rgb(228, 198, 194)     # the pale belly
THROAT = rgb(234, 208, 198)    # the lower jaw and throat, below the mouth line
BEAK = rgb(220, 160, 160)
FIN_COL = rgb(224, 160, 164)
FLUKE_COL = rgb(214, 148, 152)
EYE = rgb(22, 16, 18)
ACCENTS = [EYE]

# ------------------------------------------------------------------ body
# Rings along z, the beak to the tail stock: (z, top, bottom, half-width, depth of the
# widest point as a share of the height from the top). Tops and bottoms from the side
# panel (the belly over the flippers and the back under the dorsal fin interpolated),
# half-widths from the top panel (by the flippers interpolated). Behind z 0.30 the
# stock is straightened from the drawn bend: its depth measured square to the midline.

BODY = [
    (-1.075, 0.306, 0.245, 0.030, 0.50),
    (-1.030, 0.328, 0.236, 0.043, 0.50),
    (-0.960, 0.352, 0.238, 0.052, 0.52),
    (-0.900, 0.390, 0.247, 0.062, 0.58),
    (-0.850, 0.478, 0.248, 0.080, 0.62),  # the melon's front
    (-0.770, 0.545, 0.232, 0.128, 0.62),
    (-0.674, 0.570, 0.219, 0.168, 0.58),  # the eye
    (-0.610, 0.585, 0.207, 0.181, 0.56),
    (-0.547, 0.598, 0.196, 0.190, 0.54),
    (-0.398, 0.630, 0.167, 0.205, 0.52),
    (-0.238, 0.653, 0.141, 0.218, 0.50),
    (-0.068, 0.656, 0.132, 0.222, 0.50),
    (0.102, 0.639, 0.149, 0.200, 0.50),
    (0.251, 0.621, 0.166, 0.163, 0.50),
    (0.392, 0.567, 0.215, 0.128, 0.50),
    (0.482, 0.548, 0.234, 0.108, 0.50),
    (0.576, 0.516, 0.266, 0.082, 0.50),
    (0.673, 0.496, 0.286, 0.058, 0.50),
    (0.770, 0.461, 0.321, 0.042, 0.50),  # the stock thins to the flukes
]
BODY_FAR = (0, 2, 4, 5, 6, 9, 11, 13, 15, 17, 18)
FRAC = [0.0, 0.16, 0.34, None, 0.70, 0.86, 1.0]  # the half-profile's heights (share of the depth)
PROFILE_FAR = (0, 1, 3, 5, 6)
NOSE = (0.0, 0.275, -1.100)
BODY_END = (0.0, 0.391, 0.860)
GROOVES = 0
MOUTH = [(-1.10, 0.268), (-0.90, 0.300), (-0.76, 0.325)]  # the mouth line (z, y)


def section(z, top, bot, w, wy, level=0):
    """Half-profile, spine to keel, on a superellipse through the ring's top, widest
    point and keel."""
    d = top - bot
    yw = top - wy * d
    pts = []
    for f in FRAC:
        y = yw if f is None else top - f * d
        if y >= yw:
            u, n = (y - yw) / max(top - yw, 1e-6), 2.2
        else:
            u, n = (yw - y) / max(yw - bot, 1e-6), 2.0
        u = min(max(u, 0.0), 1.0)
        pts.append((w * (1 - u ** n) ** (1 / n), y))
    pts[0], pts[-1] = (0.0, top), (0.0, bot)
    return pts if level == 0 else [pts[i] for i in PROFILE_FAR]


_Z = np.array([r[0] for r in BODY])
_TOP = np.array([r[1] for r in BODY])
_BOT = np.array([r[2] for r in BODY])


def coat(c):
    """The colour of a body face from its centroid: by its height on the ring, the throat
    under the mouth line."""
    x, y, z = c
    top, bot = np.interp(z, _Z, _TOP), np.interp(z, _Z, _BOT)
    f = (top - y) / max(top - bot, 1e-6)
    if z < MOUTH[-1][0] and y < np.interp(z, *zip(*MOUTH)):
        return THROAT
    if z < -0.86:
        return BEAK if f < 0.75 else THROAT
    if f < 0.22:
        return BACK
    if f < 0.58:
        return PINK
    if f < 0.76:
        return SHADE
    return BELLY


def body_colour(c, i, j):
    return coat(c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(z, top, bot, w, wy, level))])
             for z, top, bot, w, wy in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.002 if level == 0 else 0.001, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ flippers
# Broad paddles: (s along the span from the root inside the body, chord, half thickness,
# tubercle). From the side and top panels: about 0.22 m at the body, a rounded tip.

FIN_ROOT = (0.10, 0.22, -0.42)
FIN = [
    (0.00, 0.22, 0.035, 0),
    (0.12, 0.21, 0.028, 0),
    (0.26, 0.17, 0.022, 0),
    (0.38, 0.12, 0.016, 0),
    (0.46, 0.07, 0.010, 0),
]
FIN_FAR = (0, 2, 4)
FIN_LEN = 0.52
KNOB_OUT = 0.0
FIN_POSE = (0.34, 0.80)  # at rest: down and back, the tips clear of the floor (the sheet's 0.49 dips under it)


def fin_colour(c, i, j, knobs):
    return (FIN_COL if j in (0, 1) else SHADE) * base.tone(c, 0.06)


# ------------------------------------------------------------------ flukes
# (x out from the middle, leading edge z, trailing edge z, half thickness), from the top
# panel. The middle station's trailing edge is the notch.

FLUKE = [
    (0.00, 0.75, 0.985, 0.040),
    (0.06, 0.815, 1.020, 0.024),
    (0.13, 0.863, 1.030, 0.017),
    (0.20, 0.903, 1.040, 0.012),
    (0.26, 0.968, 1.068, 0.008),
]
FLUKE_FAR = (0, 2, 4)
FLUKE_TIP = (0.295, 1.08)
FLUKE_Y = 0.391
FLUKE_PIVOT = (0.0, 0.391, 0.76)
FLUKE_DROOP = 0.0


def fluke_colour(c, i, j):
    return (FLUKE_COL if j in (0, 1) else SHADE) * base.tone(c, 0.06)


# ------------------------------------------------------------------ dorsal fin
# Falcate, as the side panel draws it: a base ring sunk in the back, three rings up the
# fin, the tip hooked back. (le z, te z, y, half thickness)

DORSAL_ROWS = [(-0.17, 0.28, 0.615, 0.030), (-0.07, 0.215, 0.690, 0.022), (0.02, 0.210, 0.740, 0.015),
               (0.10, 0.232, 0.785, 0.008)]
DORSAL_TIP = (0.0, 0.812, 0.20)


def dorsal(m, level):
    rows = DORSAL_ROWS if level == 0 else DORSAL_ROWS[::2]
    rings = []
    for le, te, y, th in rows:
        zm = le + 0.38 * (te - le)
        rings.append(np.array([(0.0, y, le), (th, y, zm), (0.0, y, te), (-th, y, zm)]))
    skin(m, rings, lambda c, *_: BACK * base.tone(c, 0.06), start="flat", end=DORSAL_TIP)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.15, 0.391, -0.667)
EYE_LOOK = (0.85, 0.08, -0.5)
EYE_R = (0.017, 0.011)


def eyes(m, level, BV, BT):
    n_pts = 6 if level == 0 else 4
    for side in (-1, 1):
        x, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 1.0, -d)
        if c is None:
            c, n = np.array([x * side, y, z]), d
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts
            p = c + tt * math.cos(a) * EYE_R[0] + vv * math.sin(a) * EYE_R[1]
            h, _ = surface_hit(BV, BT, p + o * 0.1, -o)
            rim.append((p if h is None else h) + o * 0.002)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.01, end=c + o * 0.005)


# ------------------------------------------------------------------ the sheet's bend
# The side panel's midline: level to z 0.24, then turning down to 29 degrees over
# 0.33 m (a smoothstep in the angle). bend() maps the straight model onto it, for the
# side REFS. (The orca's code, with the boto's numbers.)
BEND_Z, BEND_S, BEND_TH, BEND_Y = 0.24, 0.33, 0.50, 0.391


def bend(V):
    V = np.array(V, float)
    s = np.linspace(0.0, 2.0, 801)
    u = np.clip(s / BEND_S, 0, 1)
    th = BEND_TH * u * u * (3 - 2 * u)
    ds = s[1] - s[0]
    cz = BEND_Z + np.concatenate([[0], np.cumsum(np.cos(th[:-1]) * ds)])
    cy = BEND_Y - np.concatenate([[0], np.cumsum(np.sin(th[:-1]) * ds)])
    m = V[:, 2] > BEND_Z
    q = V[m, 2] - BEND_Z
    t = np.interp(q, s, th)
    d = V[m, 1] - BEND_Y
    V[m, 2] = np.interp(q, s, cz) + d * np.sin(t)
    V[m, 1] = np.interp(q, s, cy) + d * np.cos(t)
    return V


# ------------------------------------------------------------------ rig
# library/creatures/boto.json "rig" (plan "cetacean"): body, tail, fin_l, fin_r, the
# humpback's bones. The tail joint sits behind the dorsal fin, where the stock starts to
# narrow, its blend long so the back bends in a curve; the flipper joints at the roots,
# inside the body. Joints in traced metres; blends in game metres.

BONES = [
    ("body", None, (0.0, 0.39, -0.30), 0.0),
    ("tail", "body", (0.0, 0.39, 0.30), 0.35),
    ("fin_l", "body", (-FIN_ROOT[0], FIN_ROOT[1], FIN_ROOT[2]), 0.08),
    ("fin_r", "body", FIN_ROOT, 0.08),
]

RANGES = {}
TAGS = []
JOINTS = {}

SWAP = dict(
    SCALE=SCALE, ORGANIC=ORGANIC, BODY=BODY, NOSE=NOSE, BODY_END=BODY_END,
    GROOVES=GROOVES, body=body, section=section, body_colour=body_colour,
    FIN_ROOT=FIN_ROOT, FIN=FIN, FIN_FAR=FIN_FAR, FIN_LEN=FIN_LEN, KNOB_OUT=KNOB_OUT, FIN_POSE=FIN_POSE,
    fin_colour=fin_colour,
    FLUKE=FLUKE, FLUKE_FAR=FLUKE_FAR, FLUKE_TIP=FLUKE_TIP, FLUKE_Y=FLUKE_Y, FLUKE_PIVOT=FLUKE_PIVOT,
    FLUKE_DROOP=FLUKE_DROOP, fluke_colour=fluke_colour,
    dorsal=dorsal, eyes=eyes, KNOBS_TOP=[], KNOBS_JAW=[],
    EYE_AT=EYE_AT, EYE_LOOK=EYE_LOOK, EYE_R=EYE_R, EYE=EYE, BONES=BONES,
    BACK=BACK, DARK=SHADE, WHITE=BELLY,
)


def build(level=0, head_turn=0.0, rest=False, fin_pose=None, fluke_droop=None, bent=False):
    """The boto afloat at rest: straight, flippers down and back, flukes level.
    `fin_pose`, `fluke_droop` and `bent` pose it as a panel of the sheet does, for
    overlay.py."""
    V, T, C = swapped(base, SWAP, base.build, level, head_turn, rest, fin_pose, fluke_droop)
    TAGS[:] = base.TAGS
    RANGES.clear()
    RANGES.update(base.RANGES)
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if bent:
        V = bend(V / SCALE) * SCALE
    return V, T, C


# views.py's eye.png aims here: an axis through the eyes' height
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.45])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -1.10])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
