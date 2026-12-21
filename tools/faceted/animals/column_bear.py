"""Column bear: the black bear (bear.py) grown over with basalt.

From its sheet (refs/column_bear_sheet.jpg, 2026-12-18): a large nocturnal bear of
the icy worlds, charcoal fur tinted blue, glowing blue eyes, a mosaic of
hexagonal basalt plates over the neck and back with blue light in the joints
between them, a crown of tall crystal columns along the spine, a cluster on
each shoulder, a sheath of columns up the outside of each forearm and a few
studs on the hind legs.

The bear's mesh, rig and tables are used as they are; only the colours change
(through `_form.swapped`) and the stone is added on top. Every plate and column
is a closed hexagonal prism seated on the bear with `surface_hit` and tagged
rigid to the bone under it. The glow is painted afterwards by place: the body
under the mosaic (it shows only in the gaps between plates) and the fur round
the foot of every column.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import bear as base  # noqa: E402
from _form import nearest_glow, swapped  # noqa: E402
from kit import Model, hash3, mix, rgb, surface_hit, unit  # noqa: E402

NAME = "column_bear"
TITLE = "Column bear"
GAME_CREATURE = "column_bear"
SIZE = 1.5                       # the library entry is the bear at 1.5
SCALE = base.SCALE * SIZE
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * SIZE)
REFS = {}
BONES = [(b, p, j, blend * SIZE) for b, p, j, blend in base.BONES]
FEED = base.FEED
RANGES = {}
TAGS = []
JOINTS = {}

# medians of the sheet's side panel
COLOURS = dict(
    COAT=rgb(58, 61, 66),
    COAT_LIGHT=rgb(84, 90, 99),
    HUMP=rgb(44, 47, 54),
    DARK=rgb(36, 38, 44),
    BELLY=rgb(30, 31, 35),
    FACE=rgb(60, 63, 70),
    MUZZLE=rgb(90, 91, 96),
    EAR_IN=rgb(26, 27, 31),
    PAW=rgb(34, 35, 40),
    CLAW=rgb(150, 154, 160),
    NOSE=rgb(26, 27, 30),
    LID=rgb(30, 32, 38),
    EYE=rgb(150, 220, 250),       # glowing blue
)
STONE = rgb(66, 76, 90)           # column sides
STONE_DARK = rgb(50, 58, 68)
STONE_TOP = rgb(104, 114, 126)    # the flat and cut faces
GLOW = rgb(120, 200, 240)         # the light between the stones
ACCENTS = [COLOURS[k] for k in ("NOSE", "LID", "EYE", "CLAW")] + [GLOW]

glow = nearest_glow(
    dict(COLOURS, STONE=STONE, STONE_DARK=STONE_DARK, STONE_TOP=STONE_TOP, GLOW=GLOW),
    {"EYE": 2.0, "GLOW": 1.6},
)


# ------------------------------------------------------------------ stone


def hexring(c, axis, u, r):
    """Six points round c, square to axis, a vertex along u (so the flats face
    the neighbours in a lattice whose rows run along u)."""
    axis = unit(axis)
    u = unit(u - axis * (u @ axis))
    v = np.cross(axis, u)
    return np.array([c + r * (math.cos(a) * u + math.sin(a) * v) for a in np.arange(6) * math.pi / 3])


def prism(m, foot, axis, u, r, length, cut, top_col, side_col, sink=0.04, band=None):
    """A closed hexagonal column from `sink` under foot to length past it.
    cut: 'flat' for a plate's flat top, else a slanted tip (0..1, how far the
    apex leans toward u). band: a glowing ring from the sunk foot to `band`
    above the surface, the seam where the stone comes out of the fur."""
    axis = unit(axis)
    rings = [hexring(foot - axis * sink, axis, u, r)]
    cols = []
    if band:
        rings.append(hexring(foot + axis * band, axis, u, r))
    top = foot + axis * length
    tip = None
    if cut == "flat":
        rings.append(hexring(top, axis, u, r))
    else:
        rings.append(hexring(top - axis * r * 1.1, axis, u, r))
        tip = top + unit(u - axis * (u @ axis)) * r * cut
    V = [p for ring in rings for p in ring]
    T = []
    for i in range(len(rings) - 1):
        col = GLOW if (band and i == 0) else side_col
        for j in range(6):
            a, b = i * 6 + j, i * 6 + (j + 1) % 6
            c, d = a + 6, b + 6
            T += [(a, b, d), (a, d, c)]
            tone = 0.85 + 0.3 * hash3(np.array([j * 1.7, i * 2.3, length * 13.0]))
            cols += [np.clip(col * tone, 0, 1)] * 2 if col is not GLOW else [col] * 2
    # the sunk foot: a fan of four
    T += [(0, 2, 1), (0, 3, 2), (0, 4, 3), (0, 5, 4)]
    cols += [STONE_DARK] * 4
    last = (len(rings) - 1) * 6
    if tip is None:
        T += [(last, last + 1, last + 2), (last, last + 2, last + 3), (last, last + 3, last + 4), (last, last + 4, last + 5)]
        cols += [top_col] * 4
    else:
        V.append(tip)
        k = len(V) - 1
        for j in range(6):
            T.append((last + j, last + (j + 1) % 6, k))
            cols.append(mix(top_col, side_col, 0.5 * (j % 2)))
    m.add(np.array(V), np.array(T), cols)


def theta_max(z):
    """How far down the sides the mosaic runs (radians from the top) at z, from
    the top panel: narrow on the neck, widest over the shoulders, out by mid-rump."""
    return math.radians(np.interp(z, [-0.74, -0.62, -0.42, -0.10, 0.20, 0.42, 0.56], [22, 38, 62, 58, 44, 30, 0]))


AXIS_Y = 0.74
MOSAIC_Z = (-0.72, 0.52)
LATTICE = 0.122   # plate centre to centre
PLATE_R = 0.063   # circumradius: about 1 cm of glow between neighbours

# the crown along the spine: z, angle off the top (deg, mirrored), length, radius,
# lean forward (+) or back (-), lean out; from the side and front panels
CROWN = [
    (-0.54, 12, 0.20, 0.045, 0.30, 0.25),
    (-0.42, 0, 0.34, 0.058, 0.08, 0.0),
    (-0.31, 20, 0.27, 0.052, -0.12, 0.35),
    (-0.18, 0, 0.29, 0.052, -0.40, 0.0),
    (-0.09, 28, 0.19, 0.046, -0.25, 0.45),
    (0.05, 0, 0.11, 0.042, -0.20, 0.0),
    (0.18, 16, 0.10, 0.040, -0.20, 0.30),
    (0.33, 0, 0.08, 0.038, -0.15, 0.0),
]
# the cluster on each shoulder: z, height of its foot on the flank, length, radius, forward, out
SHOULDER = [
    (-0.36, 0.80, 0.31, 0.060, 0.10, 0.35),
    (-0.47, 0.72, 0.21, 0.046, 0.25, 0.50),
    (-0.25, 0.74, 0.19, 0.046, -0.12, 0.45),
    (-0.42, 0.62, 0.13, 0.040, 0.05, 0.65),
    (-0.30, 0.61, 0.11, 0.036, -0.05, 0.65),
]
# up the outside of each forearm: z off the leg's line, foot height, length, radius, forward, out
FOREARM = [
    (0.00, 0.20, 0.44, 0.052, -0.15, 0.20),
    (-0.06, 0.24, 0.34, 0.046, -0.05, 0.26),
    (0.07, 0.26, 0.36, 0.046, -0.25, 0.28),
    (0.02, 0.33, 0.24, 0.040, -0.30, 0.45),
    (-0.04, 0.16, 0.20, 0.038, 0.0, 0.50),
]
# studs low on the back of the hind legs: z, height, length, radius, forward, out
HIND = [
    (0.60, 0.30, 0.09, 0.034, -0.45, 0.50),
    (0.62, 0.19, 0.07, 0.030, -0.40, 0.55),
    (0.55, 0.23, 0.06, 0.028, -0.30, 0.65),
]


def lean(normal, fwd, out, side):
    """A column's axis: the surface normal turned toward up, then forward
    (-z) and out (+x on the right)."""
    d = unit(normal) * 0.5 + np.array([0, 1.0, 0])
    d = d + np.array([0, 0, -1.0]) * fwd + np.array([1.0, 0, 0]) * out * side
    return unit(d)


def mesh_of(V, T, tags, want):
    keep = np.array([any(tags[i].startswith(w) for w in want) for i in T[:, 0]])
    return T[keep]


def stone(V, T, tags, level):
    """The plates and columns on the bear mesh (V, T) at the traced size. Returns
    the Model and the feet of the columns, for the glow round them."""
    m = Model()
    feet = []
    body_T = mesh_of(V, T, tags, ("body", "neck"))
    # the mosaic: a hex lattice in (arc length from the spine, z), cast from
    # outside down onto the body
    R = 0.36
    rows = np.arange(MOSAIC_Z[0], MOSAIC_Z[1] + 1e-6, LATTICE * math.sqrt(3) / 2)
    for i, z in enumerate(rows):
        if level and i % 2:
            continue
        off = 0.0 if i % 2 == 0 else LATTICE / 2
        for k in range(-8, 9):
            s = k * LATTICE + off
            if s < -1e-9:
                continue
            th = s / R
            if th > theta_max(z):
                continue
            for side in ((1,) if s < 1e-9 else (1, -1)):
                d = np.array([math.sin(th) * side, math.cos(th), 0.0])
                o = np.array([0.0, AXIS_Y, z])
                hit, n = surface_hit(V, body_T, o + d * 2.0, -d)
                if hit is None:
                    continue
                m.tag = ("neck:rigid" if z < -0.56 else "hips:rigid" if z > 0.25 else "body:rigid")
                h = 0.040 + 0.012 * hash3(np.array([abs(s) * 7.0, z * 5.0, 1.0]))
                top = mix(STONE_TOP, STONE, 0.35 * hash3(np.array([abs(s) * 3.0, z * 9.0, 2.0])))
                prism(m, hit, n, np.array([0, 0, 1.0]), PLATE_R, h, "flat", top, STONE_DARK, sink=0.03)
    band = None if level else 0.012
    # the crown
    for z, deg, L, r, fwd, out in CROWN:
        for side in ((1,) if deg == 0 else (1, -1)):
            th = math.radians(deg) * side
            d = np.array([math.sin(th), math.cos(th), 0.0])
            hit, n = surface_hit(V, body_T, np.array([0.0, AXIS_Y, z]) + d * 2.0, -d)
            if hit is None:
                continue
            m.tag = "hips:rigid" if z > 0.25 else "body:rigid"
            prism(m, hit, lean(n, fwd, out, side), np.array([0, 0, 1.0]), r, L, 0.45, STONE_TOP, STONE, sink=0.06, band=band)
            feet.append(hit)
    # each shoulder, cast in from the side onto the body or the shoulder mass
    for side in (1, -1):
        legs = mesh_of(V, T, tags, ("body", "leg_f" + ("r" if side > 0 else "l")))
        for z, y, L, r, fwd, out in SHOULDER:
            hit, n = surface_hit(V, legs, np.array([2.0 * side, y, z]), np.array([-1.0 * side, 0, 0]))
            if hit is None:
                continue
            m.tag = "body:rigid"
            prism(m, hit, lean(n, fwd, out, side), np.array([0, 0, 1.0]), r, L, 0.45, STONE_TOP, STONE, sink=0.05, band=band)
            feet.append(hit)
        # the forearm sheath, on the lower leg
        bone = "leg_f" + ("r" if side > 0 else "l") + "_low"
        fore = mesh_of(V, T, tags, ("leg_f" + ("r" if side > 0 else "l"),))
        zl = base.FORE[3][1]
        for dz, y, L, r, fwd, out in FOREARM:
            hit, n = surface_hit(V, fore, np.array([2.0 * side, y, zl + dz]), np.array([-1.0 * side, 0, 0]))
            if hit is None:
                continue
            m.tag = bone + ":rigid"
            prism(m, hit, lean(n, fwd, out, side), np.array([0, 0, 1.0]), r, L, 0.45, STONE_TOP, STONE, sink=0.04, band=band)
            feet.append(hit)
        if level:
            continue
        bone = "leg_h" + ("r" if side > 0 else "l") + "_low"
        hind = mesh_of(V, T, tags, ("leg_h" + ("r" if side > 0 else "l"),))
        for z, y, L, r, fwd, out in HIND:
            hit, n = surface_hit(V, hind, np.array([2.0 * side, y, z]), np.array([-1.0 * side, 0, 0]))
            if hit is None:
                continue
            m.tag = bone + ":rigid"
            prism(m, hit, lean(n, fwd, out, side), np.array([0, 0, 1.0]), r, L, 0.45, STONE_TOP, STONE, sink=0.03)
    return m, feet


def light(V, T, C, tags, feet):
    """Paint the glow on the bear: the back under the mosaic, and the fur round
    the foot of each column."""
    C = C.copy()
    cen = V[T].mean(1)
    for f, c in enumerate(cen):
        t = tags[T[f, 0]]
        if t.startswith(("body", "neck")):
            z = c[2]
            if MOSAIC_Z[0] - 0.02 <= z <= MOSAIC_Z[1]:
                th = math.atan2(abs(c[0]), c[1] - AXIS_Y)
                if th < theta_max(z) - math.radians(4) and c[1] > AXIS_Y:
                    C[f] = GLOW
                    continue
        if feet and np.min(np.linalg.norm(np.array(feet) - c, axis=1)) < 0.045:
            C[f] = GLOW
    return C


def build(level=0, head_turn=20.0, rest=False):
    if rest:
        head_turn = 0.0
    V, T, C = swapped(base, dict(COLOURS, SCALE=1.0), base.build, level, 0.0, rest)
    tags = list(base.TAGS)
    m, feet = stone(V, T, tags, level)
    C = light(V, T, C, tags, feet)
    Vs, Ts, Cs = m.arrays()
    if head_turn:
        r = base.RANGES
        V = base.turn_head(V, r["neck"][0], r["head"][0], r["ear_r"][1], head_turn)
        neck = np.array([t.startswith("neck") for t in m.tags])
        if neck.any():
            Vs[neck] = base.turn_head(Vs[neck], 0, len(Vs[neck]), len(Vs[neck]), head_turn)
    RANGES.clear()
    RANGES.update(base.RANGES)
    RANGES["stone"] = (len(V), len(V) + len(Vs))
    TAGS[:] = tags + m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    V = np.vstack([V, Vs])
    T = np.vstack([T, Ts + RANGES["stone"][0]])
    C = np.vstack([C, Cs])
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
