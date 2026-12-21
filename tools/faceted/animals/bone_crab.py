"""Bone crab, traced from refs/bone_crab_sheet.jpg (the user's redesign, 2000x1125
four-view: front top-left, side top-right, top bottom-left, 3/4 bottom-right).

A crab made of bleached bone: a spiky carapace shaped like a skull at the front
(two deep sockets with small amber eyes glowing in them, a dark nasal notch,
fangs hanging under the face, two small palps), spines round the rim and along
a central ridge, a ridged abdomen like vertebrae trailing behind, eight long
jointed walking legs drawn as bones with knobs at the joints and dark tips, and
two big claws on segmented arms.

The first arthropod, and the template for later crabs, spiders and scorpions:

- Built in the kit's frame (x right, y up, facing -z; "sheet frame"), so
  `skin`'s midline refit and organic facets work as on every other animal, then
  turned a quarter round to the crab rig's frame ("game frame"): the face along
  -X and the right side at -Z, which is how motors.rs `crab` poses it (it walks
  sideways, to its right). `build()` gives the game frame unless `head_turn` is
  passed, which overlay.py and views.py do: they look at the sheet frame.
- A leg is one skin of five-sided rings along coxa -> knee -> ankle -> tip,
  wide rings at the joints (the knobs) and narrow ones on the shafts, tagged
  `leg_rN+leg_rN_low`, so export.py splits it at the knee. A claw is the arm and
  palm as one skin tagged `claw_r_arm+claw_r` (split at the wrist), with the
  two fingers as rigid pieces of `claw_r`.
- Each side's limbs are built once, on the right, and mirrored to the left
  vertex for vertex (`both_sides`). tidy.py's own mirror reflects in x, which on
  this rig would swap the claws' fronts and backs, so `_hook_tidy` turns it off
  for crab bones and gives tidy's hidden-face test the crab's own poses
  (`crab_pose`, the sums of motors.rs `crab`, `crab_key` and `claws`).

Size: there is no real-world size, so it is traced at the voxel bone crab's
size: 0.3 cm a pixel of the side panel, which makes the carapace 1.0 m long and
1.0 m across (1.3 m over the rim spines; the voxel shell is 0.85 x 1.24 m) and
the claws reach 1.1 m ahead of the middle (voxel 1.0-1.4). The sheet's crab
stands on longer legs than the squat voxel one: 1.4 m to the spine tips against
0.95 m, and 2.1 m across the feet against 2.8 m.

The side panel is cut by the corner colour with a floor cut at row 508; the top
panel by `rows`. The top panel is drawn at 0.79 of the side panel's scale
(face to abdomen tip), and the front panel paints the carapace a fifth wider
than the top view: widths take the middle.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "bone_crab"
TITLE = "Bone crab"
GAME_CREATURE = "bone_crab"
SCALE = 1.0  # traced at the voxel crab's size (see above)
HEAD_FOCUS = (-0.50, 1.02, 0.0)  # the face, in the game frame (compare.py's head shot)
ORGANIC = 1.0
K = 0.003  # metres a pixel of the side panel
REFS = {
    "side": dict(image="refs/bone_crab_sheet.jpg", crop=(1080, 30, 1840, 575), floor_cut=508,
                 nose_px=9, rump_px=720, ground_px=538, nose_z=(9 - 370) * K, length=711 * K),
    "top": dict(image="refs/bone_crab_sheet.jpg", crop=(170, 610, 880, 1100), bg="rows",
                nose_px=215, rump_px=620, mid_px=240, nose_z=-0.495, length=405 * 0.0038),
}

# Medians over patches of the side and front panels, evened out.
BONE_LIGHT = rgb(226, 212, 180)   # lit bone: the claw palms, the face
BONE = rgb(200, 180, 142)          # the carapace's and legs' main tone
BONE_MID = rgb(174, 150, 112)      # the abdomen, the shafts in shade
BONE_SHADE = rgb(138, 116, 86)     # the carapace's underside, the joints' creases
UNDER = rgb(126, 106, 80)          # the underbody between the legs
TIP = rgb(82, 62, 48)              # claw and leg tips
SOCKET = rgb(38, 26, 18)           # the eye sockets and the nasal notch
EYE = rgb(240, 150, 40)            # amber, glowing
ACCENTS = [SOCKET, EYE, TIP]


def glow(c):
    """The amber eyes alone glow (export.py writes it as each colour's fourth value)."""
    c = np.asarray(c, float)
    return 0.85 if (c[0] > 0.75 and 0.4 < c[1] < 0.75 and c[2] < 0.3) else 0.0


# ------------------------------------------------------------------ helpers

def to_game(V):
    """Sheet frame (facing -z, right at +x) to the crab rig's (facing -X, right at -Z)."""
    V = np.asarray(V, float)
    return np.column_stack([V[:, 2], V[:, 1], -V[:, 0]])


def append(m, V, T, C, tags):
    """Add triangles as they are wound (Model.add turns a part by its volume,
    which means nothing for an open piece), one tag per vertex."""
    V, T = np.asarray(V, float), np.asarray(T, int)
    m.V.append(V)
    m.T.append(T + m.nv)
    m.C.extend(list(C))
    m.tags.extend(tags if isinstance(tags, list) else [tags] * len(V))
    m.nv += len(V)


def both_sides(m, build_right):
    """Build a limb on the right (+x) and add it and its mirror image: the
    left is the right reflected vertex for vertex, its tags renamed r -> l."""
    tmp = Model()
    build_right(tmp)
    if not tmp.V:
        return
    V, T, C = tmp.arrays()
    append(m, V, T, C, list(tmp.tags))
    left = [t.replace("_r", "_l") for t in tmp.tags]
    append(m, V * np.array([-1.0, 1.0, 1.0]), T[:, ::-1], C, left)


def last_part(m):
    """The vertices and triangles of the part added last, indexed from 0."""
    off = m.nv - len(m.V[-1])
    return m.V[-1], m.T[-1] - off


def lerp(a, b, t):
    return np.asarray(a, float) + (np.asarray(b, float) - np.asarray(a, float)) * t


def frame(t):
    """A ring's sideways and upward axes, square to t."""
    t = unit(t)
    up = UP if abs(t @ UP) < 0.9 else np.array([0.0, 0.0, -1.0])
    u = unit(np.cross(up, t))
    return u, np.cross(t, u)


def spike(m, base, a, L, r, col, sides=4, tip_col=None):
    """A pyramid sunk into a surface at `base`, pointing along a."""
    a = unit(a)
    u, v = frame(a)
    b = np.asarray(base, float) - a * 0.02
    ring = [b + (u * math.cos(2 * math.pi * k / sides + 0.4) + v * math.sin(2 * math.pi * k / sides + 0.4)) * r
            for k in range(sides)]
    tip_col = BONE_LIGHT if tip_col is None else tip_col
    skin(m, [np.array(ring)], lambda c, i, j: mix(col, tip_col, 0.5) if i >= 0 else col,
         start=b - a * 0.01, end=b + a * (L + 0.02))


def seat(V, T, target, a, reach=1.0):
    """Where a ray from outside (target + a * reach) back along -a meets (V, T)."""
    hit, _ = surface_hit(V, T, np.asarray(target, float) + unit(a) * reach, -unit(a))
    return hit


# ------------------------------------------------------------------ carapace

CARA = [  # z, top, rim height, bottom, half-width: side panel's outline, widths between the top and front panels
    (-0.460, 1.18, 1.09, 0.95, 0.30),
    (-0.380, 1.28, 1.11, 0.95, 0.42),
    (-0.250, 1.34, 1.12, 0.95, 0.49),
    (-0.080, 1.37, 1.12, 0.96, 0.52),
    (0.100, 1.36, 1.11, 0.97, 0.51),
    (0.260, 1.30, 1.08, 0.98, 0.44),
    (0.380, 1.18, 1.04, 0.98, 0.33),
    (0.470, 1.07, 1.01, 0.98, 0.20),
]
FAR_CARA = (0, 1, 3, 5, 6, 7)
FACE_TIP = (0.0, 1.10, -0.49)
CARA_END = (0.0, 1.02, 0.53)


def cara_at(z):
    zs = [r[0] for r in CARA]
    return [float(np.interp(z, zs, [r[k] for r in CARA])) for k in range(1, 5)]


def cara_section(top, rim, bot, w, level):
    h = top - rim
    if level == 0:
        half = [(0.0, top), (0.30 * w, top - 0.06 * h), (0.62 * w, top - 0.32 * h), (0.88 * w, rim + 0.22 * h),
                (w, rim), (0.84 * w, rim - 0.55 * (rim - bot)), (0.42 * w, bot + 0.012), (0.0, bot)]
    else:
        half = [(0.0, top), (0.50 * w, top - 0.15 * h), (0.90 * w, rim + 0.20 * h), (w, rim),
                (0.60 * w, bot + 0.01), (0.0, bot)]
    return full_ring(half)


def cara_colour(c, *_):
    top, rim, bot, w = cara_at(c[2])
    y = c[1]
    if y < rim - 0.02:
        return mix(BONE_SHADE, BONE, smooth(bot, rim, y))
    return mix(BONE, BONE_LIGHT, smooth(rim, top, y) * 0.8)


def carapace(m, level):
    rows = CARA if level == 0 else [CARA[i] for i in FAR_CARA]
    rings = [place(np.array([0.0, 0.0, z]), X, UP, cara_section(t, r, b, w, level)) for z, t, r, b, w in rows]
    skin(m, rings, cara_colour, start=np.array(FACE_TIP), end=np.array(CARA_END), seed=1.0, organic=ORGANIC)


# rim spines (z, length), the flank row (z, length) and the central ridge (z, length)
RIM_SPINES = [(-0.40, 0.12), (-0.08, 0.20), (0.10, 0.16), (0.25, 0.14), (0.38, 0.10)]
FLANK_SPINES = [(-0.27, 0.13), (0.02, 0.12), (0.27, 0.10)]
RIDGE_SPINES = [(-0.28, 0.13), (-0.02, 0.12), (0.22, 0.10)]


def cara_spines(m, V, T, level):
    rim = RIM_SPINES if level == 0 else RIM_SPINES[::2]
    flank = FLANK_SPINES if level == 0 else FLANK_SPINES[:1]
    sides = 4 if level == 0 else 3
    for z, L in RIDGE_SPINES[:: (1 if level == 0 else 2)]:
        a = unit(np.array([0.0, 1.0, 0.45]))
        hit = seat(V, T, (0.0, cara_at(z)[0], z), a)
        if hit is not None:
            spike(m, hit, a, L, 0.035 + 0.12 * L, BONE, sides)

    def right(t):
        for z, L in rim:
            top, ry, bot, w = cara_at(z)
            a = unit(np.array([1.0, 0.22, 0.30 if z > -0.3 else 0.0]))
            hit = seat(V, T, (w, ry, z), a)
            if hit is not None:
                spike(t, hit, a, L, 0.030 + 0.10 * L, BONE, sides)
        for z, L in flank:
            top, ry, bot, w = cara_at(z)
            a = unit(np.array([0.55, 1.0, 0.35]))
            hit = seat(V, T, (0.55 * w, top - 0.2 * (top - ry), z), a)
            if hit is not None:
                spike(t, hit, a, L, 0.030 + 0.10 * L, BONE, sides)
    both_sides(m, right)


# ------------------------------------------------------------------ face

SKULL = [  # z, top, bottom, half-width: the skull face under the carapace's front, from the front and side panels
    (-0.30, 1.17, 0.88, 0.25),
    (-0.42, 1.17, 0.87, 0.26),
    (-0.49, 1.13, 0.87, 0.23),
    (-0.535, 1.06, 0.89, 0.14),
]
SKULL_TIP = (0.0, 0.98, -0.555)


def skull_section(top, bot, w, level):
    h = top - bot
    if level == 0:
        half = [(0.0, top), (0.45 * w, top - 0.03 * h), (0.92 * w, top - 0.20 * h), (w, bot + 0.55 * h),
                (0.45 * w, bot + 0.20 * h), (0.25 * w, bot), (0.0, bot + 0.03 * h)]
    else:
        half = [(0.0, top), (0.9 * w, top - 0.2 * h), (w, bot + 0.4 * h), (0.4 * w, bot), (0.0, bot)]
    return full_ring(half)


def skull(m, level):
    rows = SKULL if level == 0 else [SKULL[i] for i in (0, 2, 3)]
    rings = [place(np.array([0.0, 0.0, z]), X, UP, skull_section(t, b, w, level)) for z, t, b, w in rows]
    col = lambda c, *_: mix(BONE_SHADE, BONE_LIGHT, smooth(0.88, 1.12, c[1]))  # noqa: E731
    skin(m, rings, col, start="flat", end=np.array(SKULL_TIP), seed=2.0, organic=0.5 * ORGANIC)


# (aim, look, half-width, half-height, eye): the eye sockets on the skull's
# face (front panel: y 1.08, 0.165 m out) and the eyeless fossae on the
# carapace's sides (the holes the side and top panels show)
# and a slant (radians; the face's sockets drop toward the nose, as the sheet's scowl)
EYE_SOCKETS = (np.array([0.13, 1.08, -0.50]), unit(np.array([0.32, 0.12, -0.94])), 0.072, 0.048, True, -0.38)
FOSSAE = (np.array([0.47, 1.13, -0.24]), unit(np.array([0.85, 0.30, -0.42])), 0.080, 0.052, False, 0.0)


def socket(t, V, T, level, aim, look, A, B, with_eye, slant, ring=None):
    """A deep socket: a bony rim raised round an almond (or `ring`, 2D points),
    a wall down to a dark floor just proud of the surface (V, T), and on the
    face a small amber eye on the floor."""
    n = look
    c = seat(V, T, aim, n)
    if c is None:
        raise SystemExit(f"socket at {aim} missed its surface")
    tt = unit(np.cross(UP, n))
    if tt[2] > 0:
        tt = -tt  # toward the face's front
    vv = np.cross(n, tt)
    if ring is None:
        k = 8 if level == 0 else 5
        ring = [(A * math.cos(2 * math.pi * i / k), B * math.sin(2 * math.pi * i / k)) for i in range(k)]
    cs, sn = math.cos(slant), math.sin(slant)
    ring = [(x * cs - y * sn, x * sn + y * cs) for x, y in ring]

    def on(x, y):
        q = c + tt * x + vv * y
        hit = seat(V, T, q, n, 0.3)
        return q if hit is None else hit

    top = max(float((on(x * s, y * s) - c) @ n) for x, y in ring for s in (1.3, 0.9, 0.5))
    outer = np.array([on(x * 1.55, y * 1.55) - n * 0.015 for x, y in ring])
    lvl = lambda s, h: np.array([c + tt * x * s + vv * y * s + n * (top + h) for x, y in ring])  # noqa: E731
    rings = [outer, lvl(1.28, 0.040), lvl(1.0, 0.034), lvl(0.9, 0.004)]
    col = lambda cc, i, j: (BONE_LIGHT, BONE, SOCKET, SOCKET)[min(max(i, 0), 3)]  # noqa: E731
    skin(t, rings, col, start="flat", end="flat")
    if not with_eye:
        return
    e = c + n * (top + 0.016)
    r = 0.022
    kk = 6 if level == 0 else 4
    er = np.array([e + (tt * math.cos(2 * math.pi * i / kk) + vv * math.sin(2 * math.pi * i / kk)) * r for i in range(kk)])
    skin(t, [er], lambda *_: EYE, start=e - n * 0.012, end=e + n * 0.016)


def sockets(m, V, T, level, spec):
    both_sides(m, lambda t: socket(t, V, T, level, *spec))


# the nasal notch on the skull's midline: an inverted triangle socket, no eye
NASAL = (np.array([0.0, 0.985, -0.50]), unit(np.array([0.0, 0.15, -1.0])), 0.05, 0.05, False, 0.0)
NASAL_RING = [(0.0, -0.040), (0.034, 0.020), (-0.034, 0.020)]


def nasal(m, V, T, level):
    socket(m, V, T, level, *NASAL, ring=NASAL_RING)


FANGS = [  # the right fangs, base to tip, and their base radius
    ([(0.045, 0.93, -0.50), (0.050, 0.86, -0.535), (0.026, 0.78, -0.52)], 0.042),
    ([(0.115, 0.93, -0.47), (0.128, 0.87, -0.505), (0.098, 0.81, -0.49)], 0.034),
]
PALP = [(0.15, 0.90, -0.40), (0.21, 0.80, -0.55), (0.11, 0.63, -0.58)]  # base, knee, tip


def fangs(m, level):
    def right(t):
        for pts, r in FANGS:
            horn(t, pts, r, r * 0.45, 4, 0.03, BONE_LIGHT, tip_from=0.5, mid_col=BONE_LIGHT, tip_col=mix(BONE_LIGHT, TIP, 0.35))
        # a palp: a thin bone with a knob at its knee and a dark hooked tip
        a, k, tip = (np.array(p) for p in PALP)
        cs = [a, lerp(a, k, 0.5), k, lerp(k, tip, 0.55)]
        rs = [0.030, 0.026, 0.036, 0.024]
        ts = [unit(k - a), unit(k - a), unit(tip - a), unit(tip - k)]
        rings = []
        for p, r, d in zip(cs, rs, ts):
            u, v = frame(d)
            rings.append(place(p, u, v, poly(4, r, r, 0.4)))
        skin(t, rings, lambda c, i, j: mix(BONE, TIP, smooth(0.72, 0.64, c[1])), start=a - unit(k - a) * 0.02, end=tip)
    both_sides(m, right)


# ------------------------------------------------------------------ underbody and abdomen

UNDER_RINGS = [  # z, top (inside the carapace), bottom, half-width
    (-0.42, 1.00, 0.76, 0.20),
    (-0.30, 1.00, 0.70, 0.30),
    (-0.10, 1.00, 0.67, 0.34),
    (0.10, 1.00, 0.67, 0.34),
    (0.30, 1.00, 0.70, 0.30),
    (0.44, 0.98, 0.76, 0.20),
]


def underbody(m, level):
    rows = UNDER_RINGS if level == 0 else UNDER_RINGS[::2] + [UNDER_RINGS[-1]]
    rings = []
    for z, t, b, w in rows:
        half = [(0.0, t), (0.9 * w, t - 0.1 * (t - b)), (w, b + 0.45 * (t - b)), (0.6 * w, b + 0.02), (0.0, b)]
        rings.append(place(np.array([0.0, 0.0, z]), X, UP, full_ring(half)))
    skin(m, rings, lambda c, *_: mix(UNDER, BONE_SHADE, smooth(0.7, 0.95, c[1])),
         start="flat", end="flat", seed=4.0, organic=0.6 * ORGANIC)


ABDOMEN = [  # z, centre height, half-width, half-depth: the side panel's outline, widths from the top panel
    (0.36, 0.92, 0.25, 0.12),
    (0.50, 0.91, 0.27, 0.135),
    (0.63, 0.87, 0.265, 0.145),
    (0.76, 0.82, 0.24, 0.135),
    (0.88, 0.76, 0.20, 0.115),
    (0.98, 0.68, 0.14, 0.08),
]
ABD_TIP = (0.0, 0.62, 1.05)
RIDGE = 1.10   # a segment's ridge, against its neighbours' joins
VALLEY = 0.86


def abd_section(w, d, level):
    if level == 0:
        half = [(0.0, d), (0.62 * w, 0.78 * d), (w, 0.05 * d), (0.66 * w, -0.72 * d), (0.0, -d)]
    else:
        half = [(0.0, d), (w, 0.05 * d), (0.0, -d)]
    return full_ring(half)


def abdomen(m, level):
    """Vertebra-like segments: a ring at each segment's ridge, a narrower one
    at each join. Rings stand square to the line through their middles."""
    path, scale = [], []
    for k, row in enumerate(ABDOMEN):
        path.append(row)
        scale.append(VALLEY if k else 0.95)
        if k + 1 < len(ABDOMEN):
            nxt = ABDOMEN[k + 1]
            path.append(tuple((a + b) / 2 for a, b in zip(row, nxt)))
            scale.append(RIDGE)
    if level:
        path, scale = path[::2], [1.0] * len(path[::2])
    P = [np.array([0.0, y, z]) for z, y, _, _ in path]
    fr = path_frames(P, lateral=X, flip_up=True)
    rings = []
    for (z, y, w, d), s, p, (t, u, v) in zip(path, scale, P, fr):
        rings.append(place(p, u, v, abd_section(w * s, d * s, level)))

    def col(c, i, j):
        ridge = i % 2 == 1 and level == 0
        base = mix(BONE_MID, BONE, 0.6) if ridge else BONE_SHADE
        return mix(base, BONE_LIGHT, 0.25 * smooth(0.75, 1.0, c[1]))
    skin(m, rings, col, start=P[0] - np.array([0.0, 0.0, 0.05]), end=np.array(ABD_TIP), seed=6.0, organic=0.5 * ORGANIC)
    return path, scale


def abd_spikes(m, V, T, level, path, scale):
    ridges = [(row, s) for row, s in zip(path, scale) if s == RIDGE]
    if level:
        ridges = ridges[::2]
    for (z, y, w, d), s in ridges:
        a = unit(np.array([0.0, 1.0, 0.7]))
        hit = seat(V, T, (0.0, y + d * s, z), a)
        if hit is not None:
            spike(m, hit, a, 0.07, 0.03, BONE, 3 if level else 4)

    def right(t):
        for (z, y, w, d), s in ridges:
            a = unit(np.array([1.0, 0.25, 0.6]))
            hit = seat(V, T, (w * s, y, z), a)
            if hit is not None:
                spike(t, hit, a, 0.055, 0.025, BONE, 3)
    both_sides(m, right)


# ------------------------------------------------------------------ legs

LEGS = [  # the right legs, front to back: coxa (the rig's leg joint), knee (_low joint), ankle, tip
    ((0.24, 0.80, -0.24), (0.66, 0.94, -0.30), (0.87, 0.38, -0.47), (0.91, 0.0, -0.50)),
    ((0.28, 0.78, -0.06), (0.77, 0.95, -0.08), (1.04, 0.36, -0.12), (1.09, 0.0, -0.13)),
    ((0.28, 0.78, 0.12), (0.74, 0.94, 0.20), (0.98, 0.36, 0.50), (1.03, 0.0, 0.53)),
    ((0.23, 0.80, 0.30), (0.56, 0.92, 0.46), (0.68, 0.36, 0.98), (0.70, 0.0, 1.03)),
]
# Splayed out (2026-12-18): each knee, ankle and tip moved out from its coxa
# by about a fifth, as the sheet's front panel spreads them; heights kept.
# (segment, share along it, radius, knob): from inside the body to the dactyl
LEG_RINGS = [
    (0, -0.20, 0.058, False),
    (0, 0.0, 0.080, True),     # the coxa's knob at the body
    (0, 0.20, 0.056, False),
    (0, 0.80, 0.053, False),
    (1, 0.0, 0.084, True),     # the knee
    (1, 0.13, 0.050, False),
    (1, 0.85, 0.042, False),
    (2, 0.0, 0.064, True),     # the ankle
    (2, 0.30, 0.040, False),
    (2, 0.72, 0.024, False),
]
FAR_LEG = (0, 1, 3, 4, 6, 7, 9)


def leg_colour(knobs):
    """Bone, lighter on the knobs, darkening to the tip below 0.3 m."""
    def col(c, i, j):
        y = c[1]
        if y < 0.34:
            return mix(BONE_MID, TIP, smooth(0.30, 0.10, y))
        return BONE_LIGHT if knobs[min(max(i, 0), len(knobs) - 1)] else BONE
    return col


def leg(m, level, k):
    """Two skins sharing the knee's knob ring: the femur (leg_rN) from inside
    the body to the knee, the tibia and dactyl (leg_rN_low) from the knee to
    the tip. One skin split at the knee failed here: the knee folds tighter
    than a right angle, so export.py's test of which side of the joint a
    point lies on put the whole femur past it."""
    pts = [np.array(p, float) for p in LEGS[k]]
    rows = LEG_RINGS if level == 0 else [LEG_RINGS[i] for i in FAR_LEG]
    sides = 5 if level == 0 else 4
    cs, rs, ts = [], [], []
    for seg, s, r, knob in rows:
        a, b = pts[seg], pts[seg + 1]
        cs.append(lerp(a, b, s))
        rs.append(r)
        d = unit(b - a)
        if knob and seg > 0:  # a joint's ring halves the bend
            d = unit(unit(b - a) + unit(a - pts[seg - 1]))
        ts.append(d)
    fr = transport(cs)
    rings = []
    for p, r, d, (t, u, v) in zip(cs, rs, ts, fr):
        u = unit(u - d * (u @ d))
        v = np.cross(d, u)
        rings.append(place(p, u, v, poly(sides, r, r, 0.3)))
    knee = next(i for i, row in enumerate(rows) if row[0] == 1 and row[3])
    knobs = [row[3] for row in rows]
    m.tag = f"leg_r{k}"
    femur = unit(pts[1] - pts[0])
    skin(m, rings[:knee + 1], leg_colour(knobs[:knee + 1]), start="flat", end=pts[1] + femur * 0.05,
         seed=10.0 + k, organic=0.5 * ORGANIC)
    m.tag = f"leg_r{k}_low"
    tibia = unit(pts[2] - pts[1])
    skin(m, rings[knee:], leg_colour(knobs[knee:]), start=pts[1] - tibia * 0.05, end=pts[3],
         seed=30.0 + k, organic=0.5 * ORGANIC)


# ------------------------------------------------------------------ claws

CLAW_S = np.array([0.24, 0.80, -0.32])   # shoulder: claw_r_arm's joint
CLAW_E = np.array([0.52, 0.86, -0.42])   # elbow
CLAW_W = np.array([0.50, 0.70, -0.56])   # wrist: claw_r's joint
PALM_F = np.array([0.45, 0.50, -0.78])   # the palm's front, where the fingers start
PALM_H, PALM_T = 0.19, 0.19              # the palm's half-height and half-thickness at its middle
UPPER = [(0.0, 0.08), (0.15, 0.09), (0.28, 0.03), (0.36, -0.06)]   # the dactyl: (ahead, up) off the palm's front
LOWER = [(0.0, -0.09), (0.14, -0.13), (0.26, -0.13), (0.33, -0.08)]  # the pollex
TEETH = 3
CLAW_ROLL = 0.35


def claw_frame():
    """The palm's axis (ahead), its upward axis in the claw's plane, and sideways."""
    d = unit(PALM_F - CLAW_W)
    side = unit(np.cross(UP, d))
    if side[0] < 0:
        side = -side
    up = unit(np.cross(d, side))
    if up[1] < 0:
        up = -up
    # the claw's plane rolls out by CLAW_ROLL: the dactyl on the outer side, so
    # the gap between the fingers shows from ahead as well as from the side
    c, s = math.cos(CLAW_ROLL), math.sin(CLAW_ROLL)
    return d, unit(up * c + side * s), unit(side * c - up * s)


def claw_colour(c, i, j):
    return mix(BONE_LIGHT, BONE, smooth(0.75, 0.55, c[1]) * 0.6)


def claw(m, level):
    d, up, side = claw_frame()
    hexa = lambda r: [(r * math.cos(math.pi * k / 3 + math.pi / 6), r * math.sin(math.pi * k / 3 + math.pi / 6)) for k in range(6)]  # noqa: E731
    # a tall hexagon: points at the top and bottom, flat sides
    lens = lambda h, w: [(w * math.cos(math.pi * k / 3 + math.pi / 6), h * math.sin(math.pi * k / 3 + math.pi / 6)) for k in range(6)]  # noqa: E731
    S, E, W, F = CLAW_S, CLAW_E, CLAW_W, PALM_F
    segs = [  # centre, axis, 2D ring, in the claw's own up/side frame where it reaches the palm
        (S - unit(E - S) * 0.06, unit(E - S), hexa(0.06)),
        (S, unit(E - S), hexa(0.085)),
        (lerp(S, E, 0.5), unit(E - S), hexa(0.068)),
        (E, unit(unit(E - S) + unit(W - E)), hexa(0.095)),
        (lerp(E, W, 0.5), unit(W - E), hexa(0.080)),
        (W, unit(unit(W - E) + d), hexa(0.10)),
        (W + d * 0.05, d, lens(PALM_H * 0.80, PALM_T * 0.85)),
        (lerp(W, F, 0.5), d, lens(PALM_H, PALM_T)),
        (F, d, lens(PALM_H * 0.85, PALM_T * 0.85)),
    ]
    if level:
        segs = [segs[i] for i in (0, 1, 3, 5, 7, 8)]
    rings = []
    for p, ax, ring in segs:
        s2 = unit(side - ax * (side @ ax))
        u2 = np.cross(ax, s2)
        if u2 @ up < 0:
            u2 = -u2
        rings.append(place(p, s2, u2, ring))
    skin(m, rings, claw_colour, start="flat", end=F + d * 0.03, seed=20.0, organic=0.5 * ORGANIC)
    m.tag = "claw_r:rigid"
    # spines along the palm's top edge
    for s, L in ((0.25, 0.06), (0.55, 0.075), (0.85, 0.05)):
        base = lerp(W + d * 0.05, F, s) + up * PALM_H * (0.8 + 0.2 * (1 - abs(s - 0.5) * 2))
        spike(m, base, unit(up + d * 0.6 + side * 0.4), L, 0.025, BONE, 3)
    # the fingers: curved tapering bones, dark from their middles, teeth on the inner edges
    for fing, inner in ((UPPER, -1.0), (LOWER, 1.0)):
        cs = [F + d * a + up * b for a, b in fing]
        cs[-1] = cs[-1] - side * 0.04  # the tips turn in toward the mouth
        rs = [0.080, 0.066, 0.045, 0.024]
        fr = transport(cs)
        rings = []
        for p, r, (t, u, v) in zip(cs, rs, fr):
            rings.append(place(p, u, v, poly(5 if level == 0 else 4, r * 0.85, r, 0.3)))
        tip = cs[-1] + unit(cs[-1] - cs[-2]) * 0.07 + up * inner * 0.03
        n_f = len(cs)
        skin(m, rings, lambda c, i, j, n_f=n_f: mix(BONE_LIGHT, TIP, smooth(0.3, 0.75, (i + 0.5) / n_f)),
             start=cs[0] - d * 0.03, end=tip, seed=22.0 + inner, organic=0.0)
        if level == 0:
            for k in range(TEETH):
                s = 0.25 + 0.22 * k
                p = lerp(cs[1], cs[2], s * 1.4) if s * 1.4 <= 1 else lerp(cs[2], cs[3], s * 1.4 - 1)
                spike(m, p + up * inner * 0.025, unit(up * inner + d * 0.3), 0.035, 0.014, BONE_LIGHT, 3)


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/bone_crab.json, plan "crab"); joints in the
# sheet frame, turned to the game frame in build(); blends in game metres.
BONES = [("body", None, (0.0, 0.86, 0.0), 0.0)]
for _k, (_c, _kn, _a, _t) in enumerate(LEGS):
    for _s, _x in (("r", 1.0), ("l", -1.0)):
        BONES += [(f"leg_{_s}{_k}", "body", (_c[0] * _x, _c[1], _c[2]), 0.05),
                  (f"leg_{_s}{_k}_low", f"leg_{_s}{_k}", (_kn[0] * _x, _kn[1], _kn[2]), 0.04)]
for _s, _x in (("r", 1.0), ("l", -1.0)):
    BONES += [(f"claw_{_s}_arm", "body", tuple(CLAW_S * (_x, 1, 1)), 0.05),
              (f"claw_{_s}", f"claw_{_s}_arm", tuple(CLAW_W * (_x, 1, 1)), 0.04)]
CARRY = []  # no neck: nothing to carry


def build(level=0, head_turn=None, rest=True, frame="auto"):
    """The crab in the game frame (facing -X, right at -Z), or with frame="sheet"
    (or any head_turn passed, as overlay.py and views.py do) in the kit's frame
    facing -z, as the sheet's side and top panels see it."""
    sheet = frame == "sheet" or (frame == "auto" and head_turn is not None)
    m = Model()

    def mark(name, tag, fn, *args):
        a = m.nv
        m.tag = tag
        out = fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        return out

    mark("carapace", "body", carapace)
    CV, CT = last_part(m)
    CV, CT = CV.copy(), CT.copy()
    a = m.nv
    cara_spines(m, CV, CT, level)
    sockets(m, CV, CT, level, FOSSAE)
    m.tag = "body"
    skull(m, level)
    SV, ST = last_part(m)
    SV, ST = SV.copy(), ST.copy()
    sockets(m, SV, ST, level, EYE_SOCKETS)
    nasal(m, SV, ST, level)
    for i in range(len(m.tags) - (m.nv - a), len(m.tags)):
        m.tags[i] = "body"
    RANGES["face and spines"] = (a, m.nv)
    mark("underbody", "body", underbody)
    path, scale = mark("abdomen", "body", abdomen)
    AV, AT = last_part(m)
    AV, AT = AV.copy(), AT.copy()
    a = m.nv
    abd_spikes(m, AV, AT, level, path, scale)
    for i in range(len(m.tags) - (m.nv - a), len(m.tags)):
        m.tags[i] = "body"
    RANGES["abdomen spikes"] = (a, m.nv)
    a = m.nv
    fangs(m, level)
    for i in range(len(m.tags) - (m.nv - a), len(m.tags)):
        m.tags[i] = "body"
    RANGES["fangs and palps"] = (a, m.nv)
    for k in range(len(LEGS)):
        a = m.nv

        def right(t, k=k):
            leg(t, level, k)
        both_sides(m, right)
        RANGES[f"legs {k}"] = (a, m.nv)
    a = m.nv

    def right_claw(t):
        t.tag = "claw_r_arm+claw_r"
        claw(t, level)
    both_sides(m, right_claw)
    RANGES["claws"] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    J = {b: np.array(j, float) for b, _, j, _ in BONES}
    if not sheet:
        V = to_game(V)
        J = {b: to_game([j])[0] for b, j in J.items()}
    JOINTS.clear()
    JOINTS.update({b: j * SCALE for b, j in J.items()})
    return V * SCALE, T, C


# ------------------------------------------------------------------ poses

def crab_pose(joints, phase=None, w=1.0, feed=0.0, alarm=0.0, lie=0.0, t=0.0, pick=None):
    """motors.rs's crab sums as a posed.py pose ({bone: (pitch, yaw, roll)},
    "_root_y"): `crab_key` lying weighted by lie (0 standing, 1 lying), `crab`
    the scuttle at `phase` weighted by w, `claws` with walk, feed and alarm.
    Joints in the game frame; a bone leads if it lies at -Z of the body."""
    body_z = joints["body"][2]
    lead = {b: (1.0 if j[2] < body_z else -1.0) for b, j in joints.items()}
    uppers = [b for b in joints if b.startswith("leg_") and not b.endswith("_low")]
    leg_m = float(np.mean([joints[b][1] for b in uppers]))
    pose = {b: [0.0, 0.0, 0.0] for b in joints}
    root = 0.0
    if lie:
        for b in uppers:
            pose[b][0] += lead[b] * 0.4 * lie
            pose[b + "_low"][0] += lead[b] * 0.3 * lie
        root -= 0.42 * leg_m * lie
    walk = w if phase is not None else 0.0
    if phase is not None:
        for b in uppers:
            pair = int(b[5])
            off = ((pair + (lead[b] > 0)) % 2) * 0.5 + pair * 0.04
            s, c = math.sin(2 * math.pi * (phase + off)), math.cos(2 * math.pi * (phase + off))
            reach = s * lead[b]
            up = 0.5 * max(c, 0.0) - 0.15 * reach
            pose[b][0] += lead[b] * up * w
            pose[b + "_low"][0] += lead[b] * 0.45 * reach * w
        root -= 0.04 * leg_m * abs(math.sin(4 * math.pi * phase)) * w
    for b in joints:
        if not b.startswith("claw_"):
            continue
        p = pick if pick is not None else 0.5 + 0.5 * math.sin(t * 3.5 + (0.0 if lead[b] > 0 else math.pi))
        if b.endswith("_arm"):
            pose[b][2] -= 0.15 * walk + 0.7 * alarm + 0.25 * feed * p
            pose[b][1] += lead[b] * (0.35 * feed * p - 0.45 * alarm)
        else:
            pose[b][2] -= 0.3 * alarm + 0.35 * feed * p
            pose[b][1] += lead[b] * 0.6 * feed * p
    out = {b: tuple(v) for b, v in pose.items()}
    out["_root_y"] = root
    return out


CRAB_POSES = [  # (label, crab_pose arguments)
    ("rest", {}),
    ("scuttle 0", dict(phase=0.0)),
    ("scuttle 0.25", dict(phase=0.25)),
    ("scuttle 0.5", dict(phase=0.5)),
    ("scuttle 0.75", dict(phase=0.75)),
    ("claws up (alarm)", dict(alarm=1.0)),
    ("feeding (both claws in)", dict(feed=1.0, pick=1.0)),
    ("lying", dict(lie=1.0)),
]


def _crab_rig(names):
    return "claw_r" in names and "leg_r0_low" in names


def _hook_tidy():
    """tidy.py (export.py's faceting v2 steps) mirrors left limbs from right
    ones in x and tests hidden faces in posed.py's quadruped poses. On the crab
    rig x runs front to back, so the mirror would put both claws back to front,
    and the quadruped poses never move a crab bone. For a crab rig: no mirror
    (both_sides already makes the sides match) and the crab's own poses."""
    try:
        import tidy
    except Exception:
        return
    if getattr(tidy, "_crab_hooked", False):
        return
    mirror_name = tidy.mirror_name
    poses_for = tidy.poses_for

    def crab_mirror_name(b):
        if b.startswith("claw_") or (b.startswith("leg_") and b[5:6] in "rl" and b[6:7].isdigit()):
            return None
        return mirror_name(b)

    def crab_poses_for(data, parents, rig=None):
        if _crab_rig(data["joints"]):
            J = {b: np.array(j) for b, j in data["joints"].items()}
            return [(lb, crab_pose(J, **kw)) for lb, kw in CRAB_POSES]
        return poses_for(data, parents, rig)

    tidy.mirror_name = crab_mirror_name
    tidy.poses_for = crab_poses_for
    tidy._crab_hooked = True


_hook_tidy()


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        if lv == 0:
            tri_at = np.cumsum([0])
            for k, (a, b) in RANGES.items():
                n = sum(1 for t in T if a <= t[0] < b)
                print(f"  {k}: {n}")
