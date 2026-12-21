"""Manta ray, traced from refs/manta_sheet.jpeg (the user's four-view sheet, 2720x1530).

No earlier module is a ray; the plumbing (REFS, BONES, build, colours by
region) follows the harbour seal (harbor_seal.py), the shape is new:

- a thick body, a broad flat head with a wide terminal mouth across its front
  (a recess: a lip ring, a dark inner ring and a dark back), the eyes on the
  head's outer corners;
- two cephalic lobes hanging from the head's front corners, curling down and
  in, forward of the mouth;
- the pectoral fins as two wings, each its own skin of airfoil sections at
  stations along x (the rig's wing chain bends at its joints, which sit on
  stations), the root section sunk in the body's side. The leading edge
  droops, so the pale underside shows from the front as the sheet paints it,
  and the tips rise a little (the front panel's gull curve);
- a small dorsal fin over the tail root, and a thin tail as long again as the
  disc behind it.

Traced at 4.98 m from the lobes' tips to the tail's tip, which puts the span
at 4.49 m (the library's "about 4.5 m across"). SCALE then brings it to the
voxel manta's size (see SCALE). Afloat: there is no floor; the lowest point
(the lobes' tips) sits 0.31 m up at the traced size, where the voxel manta's
lowest voxel is, so the mesh stands at the voxel model's height in the water.

Colours are the sheet's: a slate blue-grey back and a cream belly. The voxel
manta is near-black over white; its forms (reef_manta and the rest) take their
library entries' colours through `paint()`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "manta_ray"
TITLE = "Manta ray"
GAME_CREATURE = "manta_ray"
# The voxel manta is 4.48 m across, 4.2 m from the lobes to the tail's tip and
# 0.84 m from its lowest to its highest voxel. The sheet's ray, at 4.49 m
# across, is 4.98 m long and 0.95 m deep (lobe tips to wing tips): 0.88 sits
# between the length (0.84) and the depth (0.89), and leaves the span 4.0 m.
SCALE = 0.88
ORGANIC = 1.0
HEAD_FOCUS = tuple(np.array((0.0, 0.78, -1.95)) * SCALE)

REFS = {
    "side": dict(image="refs/manta_sheet.jpeg", crop=(1440, 250, 2640, 560), nose_px=26, rump_px=1163,
                 ground_px=338, nose_z=-2.49, length=4.98, bg="edges"),
    "top": dict(image="refs/manta_sheet.jpeg", crop=(340, 660, 1260, 1480), nose_px=33, rump_px=878,
                mid_px=414, nose_z=-2.49, length=4.98, bg="edges"),
}

# ------------------------------------------------------------------ colours
# Medians over patches of the side, top and front panels.
BACK = rgb(78, 88, 95)          # slate back, top panel
BACK_LIGHT = rgb(100, 108, 114)  # the head and shoulders, a shade lighter
CHEVRON = rgb(132, 138, 140)    # pale shoulder patches (the library's chevrons; faint on the sheet)
BELLY = rgb(178, 170, 150)      # cream belly and wing undersides
BELLY_SHADE = rgb(150, 146, 134)
DARK = rgb(37, 41, 45)          # inside the mouth
EYE = rgb(10, 10, 12)
TAIL_COL = rgb(62, 70, 77)
GLOW = rgb(170, 120, 255)       # the glowing forms' spots (SPOTS); unused on the manta
ACCENTS = [EYE, DARK]


def paint(c):
    """The colour constants from a library entry's `colors` (rgb 0-255): back,
    belly, dark, eye, chevron, glow. For the forms."""
    out = {}
    if "back" in c:
        b = rgb(*c["back"][:3])
        out.update(BACK=b, BACK_LIGHT=np.clip(b * 1.14 + 0.02, 0, 1), TAIL_COL=b * 0.85)
    if "belly" in c:
        w = rgb(*c["belly"][:3])
        out.update(BELLY=w, BELLY_SHADE=w * 0.86)
    if "dark" in c:
        out["DARK"] = rgb(*c["dark"][:3])
    if "eye" in c:
        out["EYE"] = rgb(*c["eye"][:3])
    if "chevron" in c:
        out["CHEVRON"] = rgb(*c["chevron"][:3])
    if "glow" in c:
        out["GLOW"] = rgb(*c["glow"][:3])
    return out


def entry(name):
    """A library creature's colours (merged key by key up its `like` chain, as
    the game resolves them) and its size over the manta's (each `scale` on
    the way multiplied), for the forms."""
    import json
    lib = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "library", "creatures")
    chain = []
    while name:
        e = json.load(open(os.path.join(lib, f"{name}.json"), encoding="utf-8"))
        chain.append(e)
        if name == "manta_ray":
            break
        name = e.get("like")
    colours, k = {}, 1.0
    for e in reversed(chain):
        colours.update(e.get("colors", {}))
        if e["name"] != "manta_ray":
            k *= e.get("scale", 1.0)
    return colours, k


def tone(c, amount=0.07):
    """Per-face variation for the parts that can't take `organic` (wings, lobes)."""
    return 1.0 + amount * hash3(np.asarray(c) * 4.1 + 0.7)


# ------------------------------------------------------------------ body
# Rings along z, from the lip back to the tail's root: (z, top, bottom,
# half-width, height of the side edge). Tops and bottoms from the side panel
# (under the near wing, whose raised tip makes the outline's top from z -0.4
# to 0.2), half-widths from the top panel, the edge where the front panel's
# body side meets the wing root.

MOUTH = (-1.88, 0.84, 0.61, 0.42, 0.72)  # the inner mouth ring: z, top, bottom, half-width, edge
BODY = [
    (-1.99, 0.92, 0.54, 0.60, 0.74),  # the lip: the head's flat front
    (-1.82, 1.01, 0.47, 0.66, 0.76),  # the eyes
    (-1.45, 1.12, 0.40, 0.66, 0.80),
    (-0.95, 1.19, 0.36, 0.64, 0.84),
    (-0.40, 1.21, 0.39, 0.62, 0.86),
    (0.10, 1.12, 0.45, 0.60, 0.86),
    (0.42, 0.98, 0.53, 0.46, 0.82),
    (0.66, 0.90, 0.60, 0.24, 0.78),
]
BODY_FAR = (0, 2, 5, 7)
BODY_END = (0.0, 0.78, 0.80)


def section(top, bot, w, edge):
    """Half-profile, spine to belly: a domed back, the side drawn to an edge
    where the wing leaves it, a flatter belly."""
    d = top - bot
    return [(0, top), (0.62 * w, top - 0.10 * d), (w, edge), (0.62 * w, bot + 0.06 * d), (0, bot)]


_SHIFT = [0]  # 1 at the far level, which has no inner mouth ring: the lip's cap is the mouth


def body_colour(c, i, j):
    x, y, z = c
    i += _SHIFT[0]
    lower = 2 <= j <= 5
    if i <= 0:  # the mouth: dark inside, the lower lip pale
        return BELLY_SHADE if (i == 0 and lower and y < 0.62) else DARK
    if lower:
        return mix(BELLY, BELLY_SHADE, 0.5 * smooth(0.55, 0.30, abs(x)) * smooth(-1.6, -1.95, z))
    col = mix(BACK, BACK_LIGHT, smooth(-0.6, -1.5, z))
    if -1.65 < z < -0.85 and 0.22 < abs(x) < 0.62:  # pale chevrons on the shoulders
        col = mix(col, CHEVRON, 0.55)
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    _SHIFT[0] = 0 if level == 0 else 1
    rings = [np.array([(x, y, MOUTH[0]) for x, y in full_ring(section(*MOUTH[1:]))])] if level == 0 else []
    rings += [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, e))]) for z, top, bot, w, e in rows]
    skin(m, rings, body_colour, start="flat", end=BODY_END, jitter=0.006 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ wings
# Stations along x: (x, leading edge z, trailing edge z, top, bottom, leading
# edge's height, trailing edge's height). Edges from the top panel's
# planform, heights from the front panel's outline (its bottom there is the
# drooped leading edge). The root is sunk in the body's side. The rig's wing
# joints sit on the stations at 0.70, 1.30 and 1.90, so each bone's faces end
# on a ring.

WING = [
    (0.40, -1.70, 0.30, 1.10, 0.66, 0.84, 0.88),
    (0.70, -1.63, 0.25, 1.08, 0.86, 0.73, 0.98),
    (1.00, -1.30, -0.01, 1.09, 0.89, 0.80, 1.02),
    (1.30, -1.14, -0.16, 1.15, 0.98, 0.91, 1.10),
    (1.60, -0.96, -0.25, 1.22, 1.08, 1.03, 1.18),
    (1.90, -0.72, -0.27, 1.25, 1.16, 1.11, 1.22),
    (2.10, -0.52, -0.22, 1.23, 1.18, 1.14, 1.21),
]
WING_FAR = (0, 1, 3, 5)
WING_TIP = (2.245, 1.18, -0.30)
THICK_AT = (0.36, 0.40, 0.34, 0.40, 0.36, 0.40, 0.38)  # where along the chord the section is thickest: varied, so rows don't line up


def wing_colour(c, i, j, n):
    x, y, z = c
    if j in (0, 1):  # the upper surface
        col = mix(BACK_LIGHT, BACK, smooth(0.6, 1.1, abs(x)))
    else:
        col = mix(BELLY, BELLY_SHADE, 0.6 * smooth(1.5, 2.2, abs(x)))
    return col * tone(c)


def wing(m, level, side):
    rows = WING if level == 0 else [WING[i] for i in WING_FAR]
    th = THICK_AT if level == 0 else [THICK_AT[i] for i in WING_FAR]
    rings = []
    for (x, le, te, top, bot, yle, yte), f in zip(rows, th):
        zc = le + (te - le) * f
        rings.append(np.array([(x * side, yle, le), (x * side, top, zc), (x * side, yte, te), (x * side, bot, zc)]))
    tip = np.array(WING_TIP) * np.array([side, 1.0, 1.0])
    n = len(rings)
    skin(m, rings, lambda c, i, j: wing_colour(c, i, j, n), start="flat", end=tip,
         jitter=0.004 if level == 0 else 0.0, seed=3)


# ------------------------------------------------------------------ cephalic lobes
# Curled plates hanging from the head's front corners: rings along z, each
# the band from its top edge T to its curled bottom B (x, y), h its half-thickness.
# From the top panel (the lobes' middles 0.45 m out at their roots, 0.30 at
# the tips), the side panel (down to 0.31 m) and the front panel (curling in).

LOBE = [
    (-1.90, (0.52, 0.74), (0.40, 0.50), 0.065),
    (-2.12, (0.51, 0.68), (0.31, 0.34), 0.055),
    (-2.34, (0.43, 0.59), (0.27, 0.33), 0.045),
]
LOBE_TIP = (0.31, 0.42, -2.49)


def lobe(m, level, side):
    rows = LOBE if level == 0 else [LOBE[0], LOBE[2]]
    rings = []
    for z, T, B, h in rows:
        T, B = np.array(T), np.array(B)
        M = (T + B) / 2
        d = unit(B - T)
        out = np.array([-d[1], d[0]])
        if out[0] < 0:
            out = -out
        o = M + out * h
        i = M - out * h + d * 0.02  # the inner face hollowed a little toward the curl
        rings.append(np.array([(p[0] * side, p[1], z) for p in (T, o, B, i)]))
    tip = np.array(LOBE_TIP) * np.array([side, 1.0, 1.0])

    def col(c, i, j):
        if j == 2 or (j == 3 and c[1] < 0.48):  # the inner face, down and in: pale, as the front panel paints it
            return BELLY * tone(c)
        return (BACK_LIGHT if c[1] > 0.55 else BACK) * tone(c)

    skin(m, rings, col, start="flat", end=tip, jitter=0.003 if level == 0 else 0.0, seed=5)


# ------------------------------------------------------------------ eyes

EYE_AT = (0.64, 0.76, -1.86)   # on the head's outer corner (side and front panels)
EYE_LOOK = (0.75, 0.15, -0.55)  # out, a little up and forward: the front panel shows them
EYE_R = (0.066, 0.054)          # half-length and half-height of the almond
EYE_FROM = (1.0, 0.0, 0.0)      # the eye is cast onto the head from this side (x mirrored): a stingray's from above


def eyes(m, level, BV, BT):
    n_pts = 6 if level == 0 else 3
    for side in (-1, 1):
        x, y, z = EYE_AT
        d = np.array(EYE_FROM) * np.array([side, 1.0, 1.0])
        c, n = surface_hit(BV, BT, np.array([x * side, y, z]) + d * 2.0, -d)
        if c is None:
            c, n = np.array([x * side, y, z]), np.array([side, 0.0, 0.0])
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts
            px, py = math.cos(a) * EYE_R[0], math.sin(a) * EYE_R[1]
            p = c + tt * px + vv * py
            h, _ = surface_hit(BV, BT, p + o * 0.2, -o)
            rim.append((p if h is None else h) + o * 0.004)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.03, end=c + o * 0.016)


# ------------------------------------------------------------------ fin and tail

FIN = [(0.0, 0.93, 0.42), (0.035, 0.92, 0.58), (0.0, 0.80, 0.76), (-0.035, 0.92, 0.58)]
FIN_TIP = (0.0, 1.09, 0.77)

# (z, centre height, half-width, half-depth): the side panel's columns and the top panel's widths
TAIL = [
    (0.55, 0.80, 0.10, 0.12),  # inside the body
    (0.85, 0.755, 0.085, 0.075),
    (1.35, 0.74, 0.062, 0.045),
    (1.95, 0.73, 0.045, 0.030),
]
TAIL_FAR = (0, 1, 3)
TAIL_TIP = (0.0, 0.69, 2.49)


def fin(m, level):
    skin(m, [np.array(FIN)], lambda c, *_: BACK * tone(c), start="flat", end=FIN_TIP)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    rings = [np.array([(0.0, y + hh, z), (hw, y, z), (0.0, y - hh, z), (-hw, y, z)]) for z, y, hw, hh in rows]

    def col(c, i, j):
        return (TAIL_COL if j in (0, 3) else mix(TAIL_COL, BELLY_SHADE, 0.35)) * tone(c, 0.05)

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.0, seed=7)


# ------------------------------------------------------------------ spots
# The glowing forms' spots (sky_ray's extra_ops: three on each wing's upper
# surface and one near the tail's tip). Each a small flat polygon seated on
# the surface and closed underneath, as the harbour seal's spots.
# (x, z, radius); x > 0, mirrored.

SPOTS = []
TAIL_SPOT = None  # z of the tail's spot, or None
SKY_SPOTS = [(0.95, -0.55, 0.16), (1.45, -0.62, 0.13), (1.05, -0.12, 0.13)]  # about a voxel across, as the voxel spots are


def _seat(m, V, T, origin, d, r, sides):
    hit, n = surface_hit(V, T, origin, d)
    if hit is None:
        return
    n = unit(n)
    e1 = unit(np.cross(n, np.array([0.0, 0.0, 1.0])))
    e2 = np.cross(n, e1)
    rim = []
    for q in range(sides):
        a = 2 * math.pi * q / sides + 0.4
        p = hit + (e1 * math.cos(a) + e2 * math.sin(a)) * r
        h, _ = surface_hit(V, T, p + n * 0.2, -n)
        rim.append((p if h is None else h) + n * 0.004)
    skin(m, [np.array(rim)], lambda *_: GLOW, start=hit - n * 0.01, end=hit + n * 0.006)


# ------------------------------------------------------------------ rig
# library/creatures/manta_ray.json "rig" (plan "ray"): body; three wing bones a
# side, inner to tip; a tail. anim/motors.rs `undulate` rolls each wing bone
# about the body's length (its z), so a joint's x picks where the wing bends;
# each sits on a wing station, at the section's middle height. Long blends
# make the ripple a curve rather than three hinges.

BONES = [
    ("body", None, (0.0, 0.80, -0.60), 0.0),
    ("wing_l", "body", (-0.70, 0.91, -0.69), 0.30),
    ("wing_l_mid", "wing_l", (-1.30, 1.03, -0.65), 0.30),
    ("wing_l_tip", "wing_l_mid", (-1.90, 1.19, -0.50), 0.22),
    ("wing_r", "body", (0.70, 0.91, -0.69), 0.30),
    ("wing_r_mid", "wing_r", (1.30, 1.03, -0.65), 0.30),
    ("wing_r_tip", "wing_r_mid", (1.90, 1.19, -0.50), 0.22),
    ("tail", "body", (0.0, 0.78, 0.74), 0.25),
]

# export.py reads a blend in game metres, on the model after SCALE: the
# table's blends are in traced metres, so scale them here (a form scales
# them again by its K)
BONES = [(b, p, j, L * SCALE) for b, p, j, L in BONES]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The ray afloat, wings level (the game's rest pose). No head bone, so
    head_turn does nothing."""
    m = Model()
    parts = {}

    def add(name, tag, fn, *args):
        a, t0 = m.nv, len(m.T)
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        if len(m.T) > t0:
            V = np.vstack(m.V[t0:])
            T = np.vstack([t - a for t in m.T[t0:]])
            parts[name] = (V, T)

    add("body", "body", body)
    add("eyes", "body", eyes, *parts["body"])
    add("lobe_l", "body", lobe, -1)
    add("lobe_r", "body", lobe, 1)
    add("fin", "body", fin)
    add("wing_l", "wing_l+wing_l_mid+wing_l_tip", wing, -1)
    add("wing_r", "wing_r+wing_r_mid+wing_r_tip", wing, 1)
    add("tail", "tail", tail)
    a = m.nv
    # the spots ride their wing's chain or the tail: tagged one by one
    if SPOTS or TAIL_SPOT is not None:
        for side, tag in ((-1, "wing_l+wing_l_mid+wing_l_tip"), (1, "wing_r+wing_r_mid+wing_r_tip")):
            m.tag = tag
            for x, z, r in SPOTS:
                V, T = parts["wing_r" if side > 0 else "wing_l"]
                _seat(m, V, T, np.array([x * side, 2.0, z]), -UP, r, 3)
        if TAIL_SPOT is not None:
            m.tag = "tail"
            V, T = parts["tail"]
            _seat(m, V, T, np.array([0.0, 2.0, TAIL_SPOT]), -UP, 0.06, 3)
    RANGES["spots"] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here: an axis through the eyes' height
HEAD_BACK = np.array([0.0, EYE_AT[1], -1.50])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -2.00])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
