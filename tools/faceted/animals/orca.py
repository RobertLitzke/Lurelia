"""Orca, traced from refs/orca_sheet.jpeg (the user's four-view sheet, 2720x1530).

The library orca is `like` humpback at 0.6, so it takes the humpback's rig
(body, tail, fin_l, fin_r). It is built on humpback.py the way the lioness is
on the lion: build() swaps the humpback module's tables and part functions for
the length of one call (_form.swapped) and runs the humpback's build(). What
changes:

- the body: a rounder section of nine points a side (spine, the saddle's lower
  edge, the eye patch's top and bottom, the widest point, the white flank
  lobe's top and bottom, the belly's white edge, the keel), placed per ring at
  the pattern's edges, so the black-and-white pattern is painted by span and
  ring with no cuts. The rings stand at the pattern's ends along z (the eye
  patch's front and back, the saddle's front, the lobe's front and back);
- a tall falcate dorsal fin, paddle flippers and flukes without knobs, no
  throat grooves and no tubercles (GROOVES 0, empty knob lists);
- the pattern after the sheet: white chin and throat back to the flippers,
  a white belly from the chin to behind the navel, a white lobe up the flank
  behind the dorsal fin, an oval white patch over and behind the eye, a grey
  saddle behind the fin, black elsewhere. Flippers black, flukes black above
  and grey below.

The sheet's side panel draws the tail stock bent down about 24 degrees behind
the lobe, and the flukes further. The rest pose is straight (the game swims
it), so the rear rings were traced along the drawn midline and straightened;
`bend()` puts the bend back for the side REFS.

Traced at 7.06 m along the body from the snout to the fluke tips (6.86 m as
drawn, bent). SCALE 1.23 matches the voxel orca (the humpback's voxel model at
0.6: 8.7 m long, 2.1 m deep, belly 0.37 m up), so it is 1.23x a 7 m orca.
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

NAME = "orca"
TITLE = "Orca"
GAME_CREATURE = "orca"
# The voxel orca is 8.7 m long and 2.1 m deep (belly 0.37 m up); the trace is
# 7.06 m along the body and 1.71 m deep: 1.23 and 1.22.
SCALE = 1.23
ORGANIC = 0.8
HEAD_FOCUS = tuple(np.array((0.0, 1.25, -2.7)) * SCALE)

REFS = {
    "side": dict(image="refs/orca_sheet.jpeg", crop=(1440, 100, 2640, 680), nose_px=27, rump_px=1170,
                 ground_px=514, nose_z=-3.5, length=6.858, bg="corner",
                 build=dict(fin_pose=(0.52, 0.60), fluke_droop=0.25, bent=True)),
    "top": dict(image="refs/orca_sheet.jpeg", crop=(190, 860, 1310, 1430), nose_px=22, rump_px=1096,
                mid_px=297, nose_z=-3.5, length=7.06, bg="rows", build=dict(fin_pose=(0.53, 0.56))),
}

# ------------------------------------------------------------------ colours
# From the side panel. Its black is a slate blue-grey (medians 56-70 on the
# flank); kept a little darker than that, between the sheet and the library's
# near-black (18, 18, 22).
BLACK = rgb(44, 50, 58)
WHITE = rgb(234, 232, 224)       # the eye patch, the flank lobe
CHIN = rgb(232, 224, 206)        # the chin and throat: the sheet paints them a warm cream
BELLY = rgb(226, 228, 226)       # the belly's white
SADDLE = rgb(108, 114, 122)      # the grey saddle behind the fin
FIN_DARK = rgb(50, 60, 68)       # flippers
FLUKE_UNDER = rgb(124, 134, 140)  # the flukes' underside (the sheet's far fluke)
EYE = rgb(10, 11, 14)
ACCENTS = [EYE]

# ------------------------------------------------------------------ body
# Rings along z, the snout to the tail stock: (z, top, bottom, half-width,
# depth of the widest point as a share of the height from the top). Tops and
# bottoms from the side panel (behind z 0.70 straightened from the drawn bend),
# half-widths from the top panel (by the flippers interpolated).

BODY = [
    (-3.40, 1.180, 0.854, 0.171, 0.50),
    (-3.18, 1.436, 0.730, 0.316, 0.52),
    (-2.92, 1.570, 0.630, 0.447, 0.52),
    (-2.62, 1.674, 0.528, 0.578, 0.52),  # the eye patch's front, the eye
    (-2.25, 1.770, 0.450, 0.657, 0.52),
    (-1.90, 1.864, 0.409, 0.715, 0.52),  # the eye patch's back, the chin's white ends
    (-1.40, 1.950, 0.358, 0.785, 0.52),
    (-0.90, 2.002, 0.307, 0.815, 0.50),
    (-0.40, 1.971, 0.312, 0.815, 0.50),  # the saddle's front, under the fin
    (0.05, 1.938, 0.384, 0.756, 0.50),   # the flank lobe's front
    (0.55, 1.800, 0.468, 0.664, 0.50),
    (1.20, 1.609, 0.631, 0.513, 0.50),   # the lobe's back
    (1.75, 1.493, 0.747, 0.362, 0.50),
    (2.25, 1.416, 0.824, 0.243, 0.50),
    (2.62, 1.268, 0.972, 0.191, 0.50),
]
BODY_FAR = (0, 2, 3, 5, 7, 8, 9, 11, 12, 14)
PROFILE_FAR = (0, 1, 2, 3, 4, 5, 6, 8)  # the half-profile's points kept at the far level (drops the belly edge)
NOSE = (0.0, 1.01, -3.50)
BODY_END = (0.0, 1.12, 2.85)
GROOVES = 0

# The pattern's edges, (z, y) along each. The rings put a point on each where
# it shows, and the faces between are painted by span.
CHIN_EDGE = [(-3.45, 1.00), (-3.30, 0.97), (-3.06, 0.96), (-2.82, 0.99), (-2.58, 1.02), (-2.34, 1.00),
             (-2.10, 0.90), (-1.90, 0.80)]
CHIN_END = -1.90
EYE_PATCH = [(-2.62, 1.29, 1.22), (-2.25, 1.38, 1.15), (-1.90, 1.36, 1.26)]  # z, top, bottom
SADDLE_DEPTH = [(-0.40, 0.46), (0.05, 0.32), (0.55, 0.12)]  # z, depth of its lower edge under the spine
SADDLE_Z = (-0.40, 0.45)
LOBE = [(0.05, 0.86, 0.70), (0.55, 1.15, 0.78), (1.20, 0.98, 0.85)]  # z, top, bottom
BELLY_END = 1.55   # the belly's white runs back to here
FRAC = [0.0, 0.10, 0.24, 0.37, None, 0.62, 0.74, 0.88, 1.0]  # the half-profile's default heights (share of the depth)
EYE_TOP, EYE_BOT, WIDEST, CHIN_AT, LOBE_TOP, LOBE_BOT, BELLY_AT = 2, 3, 4, 5, 5, 6, 7


def _row(table, z, tol=0.02):
    for r in table:
        if abs(r[0] - z) < tol:
            return r
    return None


def levels(z, top, bot, wy):
    """The heights of the half-profile's nine points on the ring at z, with
    the pattern's edges where they cross this ring."""
    d = top - bot
    fixed = {0: top, 8: bot}
    chin = z <= CHIN_END + 0.01
    if chin:
        fixed[CHIN_AT] = float(np.interp(z, *zip(*CHIN_EDGE)))
    e = _row(EYE_PATCH, z)
    if e:
        fixed[EYE_TOP], fixed[EYE_BOT] = e[1], e[2]
    s = _row(SADDLE_DEPTH, z)
    if s:
        fixed[1] = top - s[1]
    lb = _row(LOBE, z)
    if lb:
        fixed[LOBE_TOP], fixed[LOBE_BOT] = lb[1], lb[2]
    yw = top - wy * d
    if e and chin:
        yw = (e[2] + fixed[CHIN_AT]) / 2  # between the eye patch and the chin
    elif chin:
        yw = min(yw, fixed[CHIN_AT] + 0.08 * d)
    elif lb:
        yw = max(yw, lb[1] + 0.06 * d)
    fixed[WIDEST] = yw
    ys = []
    keys = sorted(fixed)
    for k in range(9):
        if k in fixed:
            ys.append(fixed[k])
            continue
        a = max(q for q in keys if q < k)
        b = min(q for q in keys if q > k)
        fa = FRAC[a] if FRAC[a] is not None else (top - fixed[a]) / d
        fb = FRAC[b] if FRAC[b] is not None else (top - fixed[b]) / d
        # place it at its default share if that falls between its anchors, else halfway
        f = FRAC[k] if fa < FRAC[k] < fb else (fa + fb) / 2
        ys.append(fixed[a] + (fixed[b] - fixed[a]) * (f - fa) / (fb - fa))
    for k in range(8):
        assert ys[k] - ys[k + 1] > 0.02, (z, k, ys)
    return ys, yw


def section(z, top, bot, w, wy, level=0):
    """Half-profile, spine to keel: each point on a full superellipse through
    the ring's top, widest point and keel, at the heights levels() gives."""
    ys, yw = levels(z, top, bot, wy)
    pts = []
    for y in ys:
        if y >= yw:
            u = (y - yw) / max(top - yw, 1e-6)
            n = 2.3
        else:
            u = (yw - y) / max(yw - bot, 1e-6)
            n = 2.1
        u = min(max(u, 0.0), 1.0)
        pts.append((w * (1 - u ** n) ** (1 / n), y))
    pts[0], pts[-1] = (0.0, top), (0.0, bot)
    return pts if level == 0 else [pts[i] for i in PROFILE_FAR]


def pattern(c, b):
    """The colour of a body face from its centroid and its span down the
    half-profile (numbered at the near level's nine points)."""
    x, y, z = c
    if b == 7 and z < BELLY_END:
        return BELLY
    if z < CHIN_END and b >= CHIN_AT:
        return CHIN
    if b == EYE_TOP and EYE_PATCH[0][0] < z < EYE_PATCH[-1][0]:
        return WHITE
    if b == LOBE_TOP and LOBE[0][0] < z < LOBE[-1][0]:
        return WHITE
    if b == 0 and SADDLE_Z[0] < z < SADDLE_Z[1]:
        return SADDLE
    return BLACK


_SPAN = [16, list(range(8))]  # the ring's size and the near-level span number of each span at this level


def body_colour(c, i, j):
    k, spans = _SPAN
    b = j if j < k // 2 else k - 1 - j
    return pattern(c, spans[min(b, len(spans) - 1)])


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(z, top, bot, w, wy, level))])
             for z, top, bot, w, wy in rows]
    keep = list(range(9)) if level == 0 else list(PROFILE_FAR)
    # each span at this level takes the colour of the near span at its lower
    # end (at the far level the span from the lobe's bottom to the keel is belly)
    _SPAN[:] = [len(rings[0]), [b - 1 for b in keep[1:]]]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.006 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ flippers
# A broad paddle: (s along the span from the root inside the body, chord,
# half thickness, tubercle). From the top panel's planform: 0.55 m at the body,
# widest (0.72) two thirds out, a rounded tip.

FIN_ROOT = (0.45, 0.72, -1.83)
FIN = [
    (0.00, 0.52, 0.10, 0),
    (0.40, 0.58, 0.085, 0),
    (0.80, 0.69, 0.07, 0),
    (1.15, 0.70, 0.055, 0),
    (1.42, 0.52, 0.04, 0),
]
FIN_FAR = (0, 2, 4)
FIN_LEN = 1.66
KNOB_OUT = 0.0
FIN_POSE = (0.40, 0.60)  # at rest: down and back, the tips clear of the floor (the sheet's 0.52 dips 0.1 m under it)


def fin_colour(c, i, j, knobs):
    return FIN_DARK * base.tone(c, 0.08)


# ------------------------------------------------------------------ flukes
# (x out from the middle, leading edge z, trailing edge z, half thickness),
# from the top panel. The middle station's trailing edge is the notch.

FLUKE = [
    (0.00, 2.50, 3.32, 0.11),
    (0.25, 2.70, 3.45, 0.075),
    (0.50, 2.89, 3.45, 0.055),
    (0.72, 3.03, 3.44, 0.042),
    (0.88, 3.17, 3.49, 0.032),
]
FLUKE_FAR = (0, 2, 4)
FLUKE_TIP = (0.97, 3.56)
FLUKE_Y = 1.12
FLUKE_PIVOT = (0.0, 1.12, 2.55)
FLUKE_DROOP = 0.0


def fluke_colour(c, i, j):
    if j in (0, 1):
        return BLACK * base.tone(c)
    return FLUKE_UNDER * base.tone(c)


# ------------------------------------------------------------------ dorsal fin
# Tall and a little falcate: a base ring sunk in the back, two rings up the
# fin, the tip over the trailing edge. (le z, te z, y, half thickness)

DORSAL_ROWS = [(-1.06, 0.12, 1.86, 0.10), (-0.79, -0.13, 2.25, 0.07), (-0.49, -0.13, 2.62, 0.045)]
DORSAL_TIP = (0.0, 2.98, -0.08)


def dorsal(m, level):
    rows = DORSAL_ROWS if level == 0 else DORSAL_ROWS[::2]
    rings = []
    for le, te, y, th in rows:
        zm = le + 0.38 * (te - le)
        rings.append(np.array([(0.0, y, le), (th, y, zm), (0.0, y, te), (-th, y, zm)]))
    skin(m, rings, lambda c, *_: BLACK * base.tone(c, 0.08), start="flat", end=DORSAL_TIP)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.55, 1.13, -2.66)    # in front of and under the eye patch's front
EYE_LOOK = (0.85, 0.05, -0.5)
EYE_R = (0.055, 0.032)

# ------------------------------------------------------------------ the sheet's bend
# The side panel's midline: level to z 0.70, then turning down to 24 degrees
# over 0.9 m (a smoothstep in the angle). bend() maps the straight model onto
# it, for the side REFS.
BEND_Z, BEND_S, BEND_TH, BEND_Y = 0.70, 0.90, 0.42, 1.12


def bend(V):
    V = np.array(V, float)
    s = np.linspace(0.0, 4.0, 801)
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
# The humpback's bones. The tail joint sits behind the lobe, where the stock
# starts to narrow, its blend long so the back bends in a curve; the flipper
# joints at the roots, inside the body. Joints in traced metres; blends in game
# metres (export.py reads them on the scaled model).

BONES = [
    ("body", None, (0.0, 1.10, -1.0), 0.0),
    ("tail", "body", (0.0, 1.12, 1.20), 1.0),
    ("fin_l", "body", (-FIN_ROOT[0], FIN_ROOT[1], FIN_ROOT[2]), 0.35),
    ("fin_r", "body", FIN_ROOT, 0.35),
]

RANGES = {}
TAGS = []
JOINTS = {}

SWAP = dict(
    SCALE=SCALE, ORGANIC=ORGANIC, BODY=BODY, BODY_FAR=BODY_FAR, NOSE=NOSE, BODY_END=BODY_END,
    GROOVES=GROOVES, body=body, section=section, body_colour=body_colour,
    FIN_ROOT=FIN_ROOT, FIN=FIN, FIN_FAR=FIN_FAR, FIN_LEN=FIN_LEN, KNOB_OUT=KNOB_OUT, FIN_POSE=FIN_POSE,
    fin_colour=fin_colour,
    FLUKE=FLUKE, FLUKE_FAR=FLUKE_FAR, FLUKE_TIP=FLUKE_TIP, FLUKE_Y=FLUKE_Y, FLUKE_PIVOT=FLUKE_PIVOT,
    FLUKE_DROOP=FLUKE_DROOP, fluke_colour=fluke_colour,
    dorsal=dorsal, KNOBS_TOP=[], KNOBS_JAW=[],
    EYE_AT=EYE_AT, EYE_LOOK=EYE_LOOK, EYE_R=EYE_R, EYE=EYE, BONES=BONES,
    BACK=BLACK, DARK=BLACK, WHITE=WHITE,
)


def build(level=0, head_turn=0.0, rest=False, fin_pose=None, fluke_droop=None, bent=False):
    """The orca afloat at rest: straight, flippers down and back, flukes
    level. `fin_pose`, `fluke_droop` and `bent` pose it as a panel of the
    sheet does, for overlay.py."""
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
HEAD_BACK = np.array([0.0, EYE_AT[1], -1.6])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -3.5])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
