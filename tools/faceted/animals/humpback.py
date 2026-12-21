"""Humpback whale, traced from refs/humpback_sheet.jpeg (the user's four-view sheet, 2720x1530).

The first whale. The plumbing (REFS, BONES, build, colours by region, the
`entry()` colour helper) follows the manta ray (manta_ray.py); the shape is new:

- one body skin from the rostrum to the end of the tail stock, no neck: a
  broad flat head whose lower jaw is wider than the rostrum, a deep round
  chest, a hump under a small dorsal fin, then a tail stock deep and narrow;
- the ventral throat grooves are the ring's lower spans, painted pale and
  grey by turns from the chin back to the navel (`BAND_FROM`), under a dark
  lower-jaw band, with the mouth line and the throat's edge cut into the
  faces (`kit.split_at`);
- long pectoral flippers, each its own airfoil skin along its span (rig:
  one bone each, the joint at the root inside the body), the leading-edge
  point pushed forward at every other station for the tubercles, the
  underside and the knobs white;
- the flukes, one airfoil skin from tip to tip with a notch in the middle,
  white beneath with a dark trailing margin;
- knobs (tubercles) on the rostrum and lower jaw as small tetrahedra, eyes as
  six-point almonds.

Traced at 14.0 m from the rostrum to the fluke tips (the library's "about
14 m"). Afloat: the belly sits 0.6 m up as the voxel whale's lowest voxel
does, the rest pose has the flippers out, swept back and a little down, and
the flukes level. The side panel paints the flukes and flippers lower; its
REFS entry passes `build=` to pose them so (`FIN_POSE`, `FLUKE_DROOP`).

For the orca (`like` humpback at 0.6): every table (BODY, FIN, FLUKE, DORSAL,
KNOBS) is module-level, and the colours are module constants that `paint()`
fills from a library entry's `colors`, so a form can swap them for the length
of `build()` (see _form.swapped).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "humpback"
TITLE = "Humpback whale"
GAME_CREATURE = "humpback"
# The voxel humpback is 14.5 m from the rostrum to the fluke tips and its body
# 3.6 m deep (belly to the top of the back, the hump and fin to 4.4 m); the
# sheet's whale at 14.0 m is 3.1 m deep. 1.07 sits between the length (1.04)
# and the depth (1.16): 15.0 m long, 3.3 m deep.
SCALE = 1.07
ORGANIC = 0.8
HEAD_FOCUS = tuple(np.array((0.0, 2.4, -5.2)) * SCALE)

REFS = {
    "side": dict(image="refs/humpback_sheet.jpeg", crop=(1340, 190, 2640, 690), nose_px=15, rump_px=1279,
                 ground_px=384, nose_z=-7.0, length=14.0, bg="corner",
                 build=dict(fin_pose=(0.44, 0.72), fluke_droop=0.55)),
    "top": dict(image="refs/humpback_sheet.jpeg", crop=(150, 690, 1290, 1525), nose_px=28, rump_px=1108,
                mid_px=394, nose_z=-7.0, length=14.0, bg="rows", build=dict(fin_pose=(0.30, 0.58))),
}

# ------------------------------------------------------------------ colours
# Medians over patches of the side panel (the back is lit, the flanks in shade).
BACK = rgb(88, 104, 117)         # blue-grey back
BACK_LIGHT = rgb(108, 122, 130)  # the rostrum and the lit top of the head
FLANK = rgb(62, 74, 86)           # the shaded flank
JAW = rgb(70, 78, 86)            # the lower jaw between the mouth line and the throat
CREAM = rgb(214, 208, 192)       # the throat between the grooves
GROOVE = rgb(150, 148, 140)      # the grooves
BELLY = rgb(84, 96, 108)         # the belly behind the navel
PATCH = rgb(150, 160, 166)       # the pale splash on the flank behind the flipper
FIN_TOP = rgb(124, 138, 144)     # flipper's upper side
WHITE = rgb(228, 226, 218)       # flipper underside, tubercles, fluke underside
DARK = rgb(40, 44, 50)           # fluke margin, mouth line
KNOB = rgb(150, 158, 164)        # tubercles
EYE = rgb(14, 16, 20)
ACCENTS = [EYE]


def paint(c):
    """The colour constants from a library entry's `colors` (rgb 0-255), by
    the voxel whale's material names: whale, whale_belly, white, dark,
    whale_knob. For the forms (the orca)."""
    out = {}
    if "whale" in c:
        b = rgb(*c["whale"][:3])
        out.update(BACK=b, BACK_LIGHT=np.clip(b * 1.15 + 0.03, 0, 1), FLANK=b * 0.75, JAW=b * 0.72, FIN_TOP=b * 1.1)
    if "whale_belly" in c:
        w = rgb(*c["whale_belly"][:3])
        out.update(BELLY=w * 0.6, PATCH=w)
    if "white" in c:
        w = rgb(*c["white"][:3])
        out.update(WHITE=w, CREAM=w * 0.95, GROOVE=w * 0.7)
    if "dark" in c:
        out["DARK"] = rgb(*c["dark"][:3])
    if "whale_knob" in c:
        out["KNOB"] = rgb(*c["whale_knob"][:3])
    return out


def entry(name):
    """A library creature's colours (merged key by key up its `like` chain, as
    the game resolves them) and its size over the humpback's (each `scale` on
    the way multiplied), for the forms."""
    import json
    lib = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", "library", "creatures")
    chain = []
    while name:
        e = json.load(open(os.path.join(lib, f"{name}.json"), encoding="utf-8"))
        chain.append(e)
        if name == "humpback":
            break
        name = e.get("like")
    colours, k = {}, 1.0
    for e in reversed(chain):
        colours.update(e.get("colors", {}))
        if e["name"] != "humpback":
            k *= e.get("scale", 1.0)
    return colours, k


def tone(c, amount=0.06):
    """Per-face variation for the parts that can't take `organic` (flippers, flukes)."""
    return 1.0 + amount * hash3(np.asarray(c) * 4.1 + 0.7)


# ------------------------------------------------------------------ body
# Rings along z, rostrum to the tail stock: (z, top, bottom, half-width,
# depth of the widest point as a share of the ring's height from the top).
# Tops and bottoms from the side panel (the belly under the flippers
# interpolated), half-widths from the top panel. The head's widest point is
# low, at the lower jaw, which is wider than the rostrum.

BODY = [
    (-6.85, 2.47, 1.95, 0.40, 0.55),
    (-6.40, 2.74, 1.58, 0.66, 0.62),
    (-5.60, 2.98, 1.50, 0.97, 0.62),
    (-4.60, 3.30, 1.21, 1.18, 0.60),
    (-3.60, 3.40, 0.87, 1.42, 0.56),
    (-2.60, 3.52, 0.68, 1.56, 0.52),
    (-1.40, 3.63, 0.60, 1.64, 0.50),
    (-0.20, 3.67, 0.63, 1.58, 0.50),
    (0.90, 3.74, 0.92, 1.36, 0.48),
    (1.90, 3.56, 1.18, 1.10, 0.47),
    (2.90, 3.18, 1.56, 0.72, 0.48),
    (3.80, 2.80, 1.55, 0.48, 0.50),
    (4.50, 2.45, 1.52, 0.37, 0.50),
]
BODY_FAR = (0, 2, 4, 6, 8, 10, 12)
NOSE = (0.0, 2.22, -7.0)
BODY_END = (0.0, 2.0, 4.85)

# The mouth line (the rostrum's edge over the lower jaw), back to its corner
# under the eye, and the throat's upper edge back to the navel: (z, y). The
# rings put a point on each (section()'s widest point on the mouth line, its
# fifth on the throat's edge), so the bands are painted by span with no cuts.
LIP = [(-7.0, 2.40), (-5.7, 2.30), (-4.6, 2.16), (-3.85, 2.04), (-3.30, 1.94)]
LIP_END = -3.30
THROAT = [(-7.0, 1.92), (-6.0, 1.62), (-3.8, 1.46), (-2.4, 1.28), (-1.0, 1.04), (0.6, 0.90)]
THROAT_END = 0.60
THROAT_LOW = 0.80   # behind the throat, the fifth point's share of the depth
PATCH_AT = (1.1, 2.3, 1.20, 1.75)  # z0, z1, y0, y1 of the pale splash on the flank
WIDE = 3   # the half-profile's index of the widest point (the mouth line on the head)
THROAT_AT = 4  # and of the throat's upper edge: the spans below it are the grooves
GROOVES = 5    # spans under the throat's edge, a side, painted pale and grey by turns


def lip_y(z):
    return float(np.interp(z, *zip(*LIP)))


def throat_y(z):
    return float(np.interp(z, *zip(*THROAT)))


def section(z, top, bot, w, wy, level=0):
    """Half-profile, spine to belly: a broad back, the widest point (on the
    mouth line over the head), then the throat's edge and GROOVES spans under it
    for the grooves, laid round an ellipse below the widest point."""
    d = top - bot
    if z < LIP_END:
        wy = min(max((top - lip_y(z)) / d, 0.30), 0.62)
    tf = (top - throat_y(z)) / d if z < THROAT_END else THROAT_LOW
    tf = min(max(tf, wy + 0.12), 0.88)
    yw = top - wy * d
    t0 = math.asin((tf - wy) / (1 - wy))
    low = []
    for k in range(GROOVES):
        t = t0 + (math.pi / 2 - t0) * k / GROOVES
        low.append((w * math.cos(t), yw - (1 - wy) * d * math.sin(t)))
    pts = [(0, top), (0.50 * w, top - 0.05 * d), (0.85 * w, top - 0.22 * wy / 0.5 * d), (w, yw)] + low + [(0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 4, 6, 8, 9)]


def top_at(z):
    return float(np.interp(z, [r[0] for r in BODY], [r[1] for r in BODY]))


def coat(c):
    """The body's colour at a point above the throat, by position: back,
    lit rostrum, flank, belly, the flank's pale splash."""
    x, y, z = c
    top = top_at(z)
    f = (top - y) / max(top - 0.6, 0.5)  # 0 on the spine, 1 at the belly
    col = mix(BACK, FLANK, smooth(0.30, 0.75, f))
    col = mix(col, BACK_LIGHT, smooth(-4.0, -6.0, z) * smooth(0.5, 0.1, f))
    if z >= THROAT_END:
        col = mix(col, BELLY, smooth(0.70, 0.92, f))
    z0, z1, y0, y1 = PATCH_AT
    if z0 < z < z1 and y0 < y < y1:
        col = mix(col, PATCH, 0.6)
    return col


_RING = [16, WIDE, THROAT_AT]  # the ring's size and the two indices at this level


def body_colour(c, i, j):
    k, wide, thr = _RING
    b = j if j < k // 2 else k - 1 - j  # the span's index down the half-profile; its mirror takes the same
    z = c[2]
    if b >= thr and z < THROAT_END:
        return GROOVE if (b - thr) % 2 else CREAM
    if b == wide and z < LIP_END + 0.4:
        return JAW
    return coat(c)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(z, top, bot, w, wy, level))])
             for z, top, bot, w, wy in rows]
    _RING[:] = [len(rings[0]), WIDE if level == 0 else 2, THROAT_AT if level == 0 else 3]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.012 if level == 0 else 0.006, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ flippers
# Stations along the span from the root (inside the body): (s, chord, half
# thickness, tubercle). The chord is laid square to the span, the leading edge
# 0.42 of it ahead of the axis; a tubercle pushes the leading-edge point
# forward by KNOB_OUT. From the top panel's planform (the flipper about a
# third of the body's length, widest just past the root, narrowing to the tip).

FIN_ROOT = (0.95, 1.45, -2.35)
FIN = [
    (0.00, 1.10, 0.20, 0),
    (0.55, 1.18, 0.17, 0),
    (1.05, 1.14, 0.15, 1),
    (1.55, 1.04, 0.13, 0),
    (2.05, 0.94, 0.11, 1),
    (2.55, 0.84, 0.095, 0),
    (3.05, 0.73, 0.08, 1),
    (3.55, 0.61, 0.065, 0),
    (4.05, 0.47, 0.05, 1),
]
FIN_FAR = (0, 1, 3, 5, 7)
FIN_LEN = 4.65
KNOB_OUT = 0.11
FIN_POSE = (0.28, 0.63)  # at rest: droop (tip down) and sweep (tip back), radians


def fin_frame(droop, sweep):
    """The flipper's span, chord and thickness directions on the right side:
    the span out along +x, turned down by `droop`, then back by `sweep`."""
    cd, sd, cs, ss = math.cos(droop), math.sin(droop), math.cos(sweep), math.sin(sweep)
    a = np.array([cd * cs, -sd, cd * ss])
    c = np.array([-ss, 0.0, cs])  # back along the body, square to the span
    n = unit(np.cross(c, a))
    if n[1] < 0:
        n = -n
    return a, c, n


def fin_colour(c, i, j, knobs):
    if j in (2, 3):  # the underside: white
        return WHITE * tone(c)
    tip = smooth(2.6, 4.2, abs(c[0]))  # the outer third goes pale, as the sheet paints it
    if j == 0:  # the leading edge's upper face: pale at the tubercles
        knob = i < len(knobs) - 1 and knobs[i + 1]
        return mix(FIN_TOP, WHITE, 0.25 * knob + 0.45 * tip) * tone(c)
    return mix(FIN_TOP, WHITE, 0.25 * tip) * tone(c)


def flipper(m, level, side, pose):
    rows = FIN if level == 0 else [FIN[i] for i in FIN_FAR]
    a, cdir, n = fin_frame(*pose)
    root = np.array(FIN_ROOT)
    rings, knobs = [], []
    for s, chord, th, knob in rows:
        o = root + a * s
        le = o - cdir * (0.42 * chord + (KNOB_OUT if knob and level == 0 else 0.0))
        te = o + cdir * 0.58 * chord
        mid = o - cdir * 0.12 * chord
        rings.append(np.array([le, mid + n * th, te, mid - n * th]))
        knobs.append(bool(knob) and level == 0)
    tip = root + a * FIN_LEN + cdir * 0.05
    rings = [r * np.array([side, 1.0, 1.0]) for r in rings]
    tip = tip * np.array([side, 1.0, 1.0])
    skin(m, rings, lambda c, i, j: fin_colour(c, i, j, knobs), start="flat", end=tip,
         jitter=0.01 if level == 0 else 0.0, seed=3)


# ------------------------------------------------------------------ flukes
# Stations across x, from the middle out: (x, leading edge z, trailing edge
# z, half thickness), from the top panel. The middle station's trailing edge
# is the notch; its leading edge is buried in the tail stock.

FLUKE = [
    (0.00, 4.55, 6.12, 0.20),
    (0.45, 4.92, 6.42, 0.13),
    (0.95, 5.20, 6.56, 0.10),
    (1.45, 5.48, 6.66, 0.075),
    (1.90, 5.92, 6.78, 0.055),
]
FLUKE_FAR = (0, 2, 4)
FLUKE_TIP = (2.25, 7.0)
FLUKE_Y = 2.0
FLUKE_PIVOT = (0.0, 2.0, 4.5)
FLUKE_DROOP = 0.0  # at rest: level


def fluke_colour(c, i, j):
    x = abs(c[0])
    if j in (0, 1):  # upper side: the back's grey
        return BACK * tone(c)
    if j == 2:  # the trailing half of the underside: dark margin, white inboard
        return (DARK if x > 1.6 or x < 0.3 else mix(WHITE, DARK, 0.35)) * tone(c)
    return WHITE * tone(c)


def flukes(m, level, droop):
    rows = FLUKE if level == 0 else [FLUKE[i] for i in FLUKE_FAR]
    half = [(x, le, te, th) for x, le, te, th in rows]
    stations = [(-x, le, te, th) for x, le, te, th in reversed(half[1:])] + half
    rings = []
    for x, le, te, th in stations:
        zt = le + 0.35 * (te - le)
        rings.append(np.array([(x, FLUKE_Y, le), (x, FLUKE_Y + th, zt), (x, FLUKE_Y, te), (x, FLUKE_Y - th, zt)]))
    tx, tz = FLUKE_TIP
    start, end = np.array([-tx, FLUKE_Y, tz]), np.array([tx, FLUKE_Y, tz])
    if droop:
        rings = [_droop(r, droop) for r in rings]
        start, end = _droop(start[None], droop)[0], _droop(end[None], droop)[0]
    skin(m, rings, fluke_colour, start=start, end=end, jitter=0.0, seed=7)


def _droop(P, a):
    """Turn points down about the fluke's pivot (x axis), for the side panel's pose."""
    p = np.array(FLUKE_PIVOT)
    q = np.asarray(P, float) - p
    c, s = math.cos(a), math.sin(a)
    y = q[:, 1] * c - q[:, 2] * s
    z = q[:, 1] * s + q[:, 2] * c
    return np.column_stack([q[:, 0], y, z]) + p


# ------------------------------------------------------------------ dorsal fin
# A small fin on the hump: a base ring sunk in the back, one ring part way
# up, the tip leaning back.

DORSAL = [
    [(0.0, 3.62, 0.75), (0.10, 3.70, 1.35), (0.0, 3.56, 1.98), (-0.10, 3.70, 1.35)],
    [(0.0, 3.82, 1.40), (0.05, 3.84, 1.58), (0.0, 3.80, 1.84), (-0.05, 3.84, 1.58)],
]
DORSAL_TIP = (0.0, 3.96, 1.76)


def dorsal(m, level):
    rings = [np.array(r) for r in (DORSAL if level == 0 else DORSAL[:1])]
    skin(m, rings, lambda c, *_: BACK * tone(c), start="flat", end=DORSAL_TIP)


# ------------------------------------------------------------------ tubercles
# Knobs on the rostrum (cast from above: x, z) and along the lower jaw (cast
# from the side: y below the mouth line, z). Each a tetrahedron, its base
# sunk in the skin.

KNOBS_TOP = [(0.24, -6.50), (0.50, -5.85), (0.28, -5.20), (0.68, -4.60)]
KNOBS_JAW = [(-0.16, -6.45), (-0.22, -5.55), (-0.26, -4.60)]  # (below the lip, z)
KNOB_R = 0.11
KNOB_H = 0.07


def _tetra(m, hit, n, r, h, col):
    n = unit(n)
    e1 = unit(np.cross(n, np.array([0.0, 0.0, 1.0])))
    e2 = np.cross(n, e1)
    base = [hit - n * 0.03 + (e1 * math.cos(a) + e2 * math.sin(a)) * r for a in (0.3, 0.3 + 2.094, 0.3 + 4.189)]
    V = np.array(base + [hit + n * h])
    T = np.array([(0, 2, 1), (0, 1, 3), (1, 2, 3), (2, 0, 3)])
    m.add(V, T, [col * tone(V[3] + q, 0.05) for q in range(4)])


def knobs(m, level, BV, BT):
    if level:
        return
    for x, z in KNOBS_TOP:
        for side in (-1, 1):
            hit, n = surface_hit(BV, BT, np.array([x * side, 5.0, z]), -UP)
            if hit is not None:
                _tetra(m, hit, n, KNOB_R, KNOB_H, KNOB)
    for dy, z in KNOBS_JAW:
        for side in (-1, 1):
            d = np.array([side, 0.0, 0.0])
            hit, n = surface_hit(BV, BT, np.array([0.0, lip_y(z) + dy, z]) + d * 3.0, -d)
            if hit is not None:
                _tetra(m, hit, n, KNOB_R * 0.9, KNOB_H * 0.9, mix(JAW, KNOB, 0.5))


# ------------------------------------------------------------------ eyes

EYE_AT = (1.0, 2.26, -3.53)    # just over the mouth's corner (side panel)
EYE_LOOK = (0.9, 0.05, -0.45)  # out and a little forward: the front panel shows them
EYE_R = (0.12, 0.07)           # half-length and half-height of the almond


def eyes(m, level, BV, BT):
    n_pts = 6 if level == 0 else 4
    for side in (-1, 1):
        x, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 3.0, -d)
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
            h, _ = surface_hit(BV, BT, p + o * 0.3, -o)
            rim.append((p if h is None else h) + o * 0.01)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.05, end=c + o * 0.03)


# ------------------------------------------------------------------ rig
# library/creatures/humpback.json "rig" (plan "cetacean"): body, tail, fin_l,
# fin_r. swim.rs pitches the tail bone (+-0.3 swimming, 1.2 in a spyhop's
# slap) and rolls each flipper about z (+-0.12, 0.5 in a breach). The tail
# joint sits behind the dorsal fin, where the stock starts to narrow, with a
# long blend so the back bends in a curve; the flipper joints at the roots,
# inside the body. fin_l is on -x, as the library's joint (x 17 of 44) is.
# Joints in traced metres; blends in game metres (export.py reads them on the
# scaled model).

BONES = [
    ("body", None, (0.0, 2.2, -2.0), 0.0),
    ("tail", "body", (0.0, 2.3, 2.3), 1.6),
    ("fin_l", "body", (-FIN_ROOT[0], FIN_ROOT[1], FIN_ROOT[2]), 0.6),
    ("fin_r", "body", FIN_ROOT, 0.6),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False, fin_pose=None, fluke_droop=None):
    """The whale afloat at rest: flippers out and a little down, flukes level.
    No head bone, so head_turn does nothing. `fin_pose` (droop, sweep) and
    `fluke_droop` pose it as a panel of the sheet does, for overlay.py."""
    m = Model()
    parts = {}
    pose = FIN_POSE if fin_pose is None else fin_pose
    droop = FLUKE_DROOP if fluke_droop is None else fluke_droop

    def add(name, tag, fn, *args):
        a, t0 = m.nv, len(m.T)
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        if len(m.T) > t0:
            V = np.vstack(m.V[t0:])
            T = np.vstack([t - a for t in m.T[t0:]])
            parts[name] = (V, T)

    # the body's skin is one chain split at the tail joint; nothing else is
    # tagged plain "body", so export.py takes the body's axis toward the tail
    add("body", "body+tail", body)
    add("eyes", "body:rigid", eyes, *parts["body"])
    add("knobs", "body:rigid", knobs, *parts["body"])
    add("dorsal", "body:rigid", dorsal)
    add("fin_l", "fin_l", flipper, -1, pose)
    add("fin_r", "fin_r", flipper, 1, pose)
    add("flukes", "tail", flukes, droop)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here: an axis through the eyes' height
HEAD_BACK = np.array([0.0, EYE_AT[1], -2.5])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -7.0])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
