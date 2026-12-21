"""Grey wolf, traced from refs/wolf_sheet.jpg (the user's four-view sheet).

Started from the coyote (coyote.py): the same parts and rig, the tables traced
again from the side and top panels at 1.18 m nose to rump. Against the
coyote: a broad skull with a cheek ruff and a high ruff over the nape, a deep
muzzle, shorter ears, a deeper chest, longer legs on bigger paws, a dark
grey saddle and a dark band from the eye back.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "wolf"
TITLE = "Grey wolf"
GAME_CREATURE = "wolf"  # the library creature compare.py sets it against
HEAD_FOCUS = (0.0, 1.07, -0.81)  # where views.py and compare.py aim their head shots (after SCALE)
# The tables are traced at a real grey wolf's size (1.18 m nose to rump, 0.78 m
# at the shoulder). The voxel wolf is the voxel coyote at 1.3, about 1.25
# times a real wolf. Built 15% over the coyote's SCALE (2026-12-13: at
# the coyote's, the wolf looked too small beside it). overlay.py undoes it.
SCALE = 1.15 * 1.15
# How far kit.skin breaks up the ring grid (0: rows of quads, 1: fully uneven)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/wolf_sheet.jpg", crop=(1080, 40, 1820, 600), nose_px=31, rump_px=605,
                 ground_px=527, nose_z=-0.74, length=1.18, floor_cut=502, bg="edges"),
    "top": dict(image="refs/wolf_sheet.jpg", crop=(140, 740, 940, 960), nose_px=16, rump_px=645,
                mid_px=108, nose_z=-0.74, length=1.18, bg="rows"),
}


COAT = rgb(152, 136, 118)      # tan-grey sides
COAT_TOP = rgb(128, 124, 118)  # grizzled grey back
SADDLE = rgb(84, 82, 80)       # the dark grey patches over the back, the crest and the top of the tail
CREAM = rgb(214, 200, 176)     # throat, chest, belly, cheeks, inside the ears, the fronts of the legs
FACE = rgb(136, 131, 124)      # forehead and crown, grey
MASK = rgb(104, 98, 90)        # the dark band from the eye back to the ear
LIP = rgb(230, 224, 212)       # white lips, cheeks under the eyes and the sides of the muzzle
EYE_LINE = rgb(62, 56, 50)     # the dark line from the eye's outer corner back
MUZZLE = rgb(160, 144, 118)    # the bridge of the muzzle, grey-tan (sampled from the sheet)
EAR_BACK = rgb(166, 124, 88)   # tawny backs of the ears
LEG = rgb(192, 172, 144)
PAW = rgb(212, 196, 170)
NOSE = rgb(28, 26, 24)
TAIL_TIP = rgb(38, 37, 33)
LID = rgb(40, 34, 30)
EYE = rgb(14, 12, 11)


# ------------------------------------------------------------------ body


BODY = [  # traced from the side view (1.18 m nose to rump), widths from the top view; they carve the muscle groups:
    (-0.40, 0.66, 0.45, 0.075, 0.45),  # brisket
    (-0.36, 0.73, 0.40, 0.11, 0.32),
    (-0.30, 0.78, 0.37, 0.128, 0.30),  # under the shoulder mass
    (-0.22, 0.795, 0.355, 0.132, 0.32),
    (-0.14, 0.785, 0.355, 0.126, 0.38),  # the crease behind the shoulder
    (-0.05, 0.765, 0.37, 0.145, 0.48),  # ribcage, full
    (0.03, 0.758, 0.385, 0.147, 0.50),
    (0.11, 0.758, 0.41, 0.125, 0.48),  # flank hollow, the belly tucked up
    (0.19, 0.765, 0.43, 0.118, 0.45),  # under the haunch mass
    (0.28, 0.755, 0.45, 0.122, 0.45),
    (0.36, 0.73, 0.47, 0.10, 0.45),
    (0.42, 0.69, 0.50, 0.062, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a narrow back, full upper ribs, sides that
    fall in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.50 * w, top - 0.05 * d), (0.90 * w, top - 0.22 * d), (w, top - 0.45 * d),
                (0.88 * w, top - 0.68 * d), (keel * w, top - 0.90 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y, z = c[1], c[2]
    col = mix(mix(CREAM, COAT, 0.35), COAT, smooth(0.42, 0.54, y))  # pale belly
    col = mix(col, COAT_TOP, smooth(0.56, 0.70, y))
    # the saddle: dark over the back from the withers to the loin, and down
    # behind the shoulder
    sad = smooth(0.60, 0.72, y) * smooth(-0.28, -0.14, z) * smooth(0.36, 0.20, z)
    sad = max(sad, smooth(0.50, 0.66, y) * smooth(-0.20, -0.14, z) * smooth(-0.02, -0.08, z))
    col = mix(col, SADDLE, 0.85 * sad)
    # the chest front is cream
    return mix(col, CREAM, smooth(-0.31, -0.39, z) * smooth(0.66, 0.54, y))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.55, -0.43), end=(0, 0.60, 0.45), jitter=0.003 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: vertical slices traced from the side view; a thick ruff
    # that runs high behind the ears and hangs below the jaw
    (-0.24, 0.825, 0.42, 0.14),
    (-0.30, 0.866, 0.42, 0.158),
    (-0.36, 0.905, 0.44, 0.160),
    (-0.41, 0.928, 0.48, 0.150),
    (-0.46, 0.93, 0.53, 0.128),
    (-0.50, 0.915, 0.58, 0.105),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for i, (z, top, bot, w) in enumerate(NECK):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = neck_half(a, w, a)
        if level == 0 and i > 0:
            # the ruff (not on the first slice, inside the shoulders): side points
            # pushed out and in, the pattern shifting each slice
            half = [(x * (1 + 0.07 * (1 if (i + q) % 2 else -1)) if 0 < q < len(half) - 1 else x, y)
                    for q, (x, y) in enumerate(half)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))

    zs = [z for z, *_ in NECK][::-1]
    crest = [t for _, t, _, _ in NECK][::-1]
    throat = [b for _, _, b, _ in NECK][::-1]

    def col(c, *_):
        # grey-tan ruff over the top and sides, a cream band down the throat
        hi, lo = np.interp(c[2], zs, crest), np.interp(c[2], zs, throat)
        f = (c[1] - lo) / max(hi - lo, 1e-6)
        col = mix(CREAM, mix(COAT, COAT_TOP, 0.55), smooth(0.16, 0.30, f))
        return mix(col, SADDLE, 0.45 * smooth(0.80, 0.90, c[1]))

    skin(m, rings, col, start="flat", end=(0, 0.80, -0.52), jitter=0.008 if level == 0 else 0.003, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.818, -0.45])


HEAD_NOSE = np.array([0.0, 0.728, -0.735])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, ruff=0.0, top=0.74, level=0):
    """Top, bridge, brow, upper side (eye line), cheek, lower cheek, jaw, lower jaw, chin.
    brow pushes the brow ridge out over the eye; jaw widens the jaw's lower edge;
    ruff flares the cheek fur out behind the eyes; top is how wide the flat
    top runs (the skull's broad, the muzzle's bridge narrow)."""
    pts = [(0, a), (top * w, 0.98 * a), (brow * w + 0.5 * ruff, 0.82 * a), (w + 1.1 * ruff, 0.22 * a), (0.98 * w + 0.9 * ruff, -0.25 * b),
           (jaw * w + 0.5 * ruff, -0.60 * b), (0.78 * jaw * w + 0.2 * ruff, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


# s along the head: half-width, above the axis, below it, brow, jaw, ruff. A
# broad skull, level on top between the ears (0.93 m up), the brow rising from
# the muzzle in a near-straight line to the ears, as the sheet's brow line runs
# (its side-view outline over the forehead is the far ear, painted forward of
# the near one: traced as the forehead, it made a box-headed cub), then a
# straight muzzle narrowing to the nose pad. The cheek ruff flares to 0.15 m a
# side from the brow down to the jaw, as in the sheet's front and top views;
# without it, the narrow egg-shaped head read as a bull terrier.


HEAD = [  # in metres, from the side view's columns, widths from the front and top views
    (0.04, (0.094, 0.114, 0.124, 0.92, 1.05, 0.044)),
    (0.14, (0.098, 0.130, 0.118, 0.94, 1.04, 0.060)),
    (0.24, (0.096, 0.138, 0.108, 0.98, 1.02, 0.058)),
    (0.34, (0.089, 0.134, 0.098, 1.04, 0.97, 0.040)),
    (0.42, (0.068, 0.124, 0.090, 1.06, 0.92, 0.012, 0.60)),
    (0.50, (0.052, 0.108, 0.080, 1.00, 1.04, 0.004, 0.40)),
    (0.58, (0.049, 0.090, 0.072, 0.94, 1.00, 0.0, 0.30)),
    (0.68, (0.044, 0.066, 0.070, 0.90, 0.94, 0.0, 0.30)),
    (0.78, (0.040, 0.048, 0.060, 0.90, 0.90, 0.0, 0.32)),
    (0.88, (0.034, 0.038, 0.042, 0.90, 0.84, 0.0, 0.36)),
    (0.93, (0.030, 0.035, 0.030, 0.92, 0.80, 0.0, 0.45)),
]
# From the eyes forward the head narrows to the sheet's front view: eyes 5.7
# cm either side of the midline, and a bridge between them that is a ridge
# about 3 cm across (top 0.30-0.40), not a plateau. At 8 cm apart with a flat
# 13 cm bridge, the user saw the face as wrong.


EYE_S = 0.50
EYE_UP = 0.060  # the eye's centre above the head axis: 0.83 m up, as on the sheet


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8, 10)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2  # the chin's index
    lip = 6 if level == 0 else 4  # the jaw point: the mouth line runs along it

    def col(c, i, j):
        return col_face(c, i, j, min(j, k - 1 - j))

    def col_face(c, i, j, side_j):
        if i >= len(rows) - 1:
            return NOSE if side_j <= 3 else mix(CREAM, NOSE, 0.45)  # nose pad over the lip
        s = ss[max(i, 0)]
        if s >= 0.88 and side_j <= 1:
            return NOSE  # the top of the nose pad
        low = (4 <= side_j <= half) if level == 0 else (3 <= side_j <= half)
        if low:
            # white lips, chin and cheeks under the eyes; the ruff behind them
            # grey, darkest along its flared edge, as on the sheet's front view
            if s < 0.34 and side_j == (4 if level == 0 else 3):
                return mix(FACE, MASK, 0.4)
            return mix(mix(CREAM, FACE, 0.45), LIP, smooth(0.16, 0.46, s))
        top = side_j <= 1
        base = mix(FACE, MUZZLE, smooth(0.54, 0.68, s) if top else smooth(0.56, 0.70, s))  # tan down the bridge from between the eyes
        if side_j == 0 and 0.12 <= s <= 0.58:
            base = mix(base, MASK, 0.6)  # the dark line down the middle of the forehead
        # side_j 2 is the face from the brow down to the eye line, and holds the eye
        if side_j == 2 and 0.22 <= s < 0.42:
            base = mix(base, EYE_LINE, 0.5)  # the dark line from the eye's outer corner back toward the ear
        elif side_j == 2 and 0.42 <= s < 0.50:
            base = mix(base, CREAM, 0.4)  # the pale spot over the eye
        if side_j == 3 and s >= 0.34:
            base = mix(base, LIP, smooth(0.34, 0.50, s) * 0.7)  # white under the eye, pale muzzle sides
        if s >= 0.66 and side_j == lip - 1 and j < half + 3:
            return mix(base, NOSE, 0.6)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.002 if level == 0 else 0.0, seed=2,
         organic=0.6 * ORGANIC)

    # Eyes: a thin dark lid line flush with the face around a black domed eye,
    # under the brow (an amber iris read oddly at this size; the user asked for black). Every point is cast onto the head's
    # surface (kit.surface_hit), as on the elk.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(u * side * 0.75 + t * 0.45 + v * 0.1)  # looking forward as on the sheet
        c0 = head_at(EYE_S) + v * EYE_UP
        # found by a ray straight in from the side: one along `look` entered the
        # muzzle 6 cm ahead of EYE_S, and one from behind hit the ruff
        c, n = surface_hit(HV, HT, c0 + u * side * 0.3, -u * side)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            # almond: pointed toward the nose, the front corner dropped, slanted
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.022, y * 0.0130 - 0.0050 * max(0.0, x)))

        # kit.seat_eye levels the lid over the stop's facet ridges: laid point
        # by point on the face, the lid crumpled over them
        outer, lid, _ = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.0012, sink=0.0008)
        mid = lid.mean(0)
        iris = mid + (lid - mid) * 0.86
        skin(m, [outer, lid, iris], lambda *_: LID)
        skin(m, [iris], lambda *_: EYE, end=mid + o * 0.0024)  # a black domed eye

    # Nostrils: comma slits on the front of the nose pad, cast onto it.
    tn, un, vn = path_frames([head_at(0.94), head_at(0.99)])[0]
    for side in (-1, 1):
        o = unit(un * side * 0.45 + tn * 0.9)
        c, _ = surface_hit(HV, HT, head_at(0.97) + un * side * 0.012 + vn * 0.004 + o * 0.1, -o)
        along = unit(vn * 0.6 + un * side * 0.6)  # the slit curls up and out
        across = unit(np.cross(o, along))
        sl = [c + along * 0.009 * math.cos(q * 2 * math.pi / 5) + across * 0.004 * math.sin(q * 2 * math.pi / 5)
              for q in range(5)]
        sl = [(h if h is not None else q) + o * 0.0015 for q in sl for h in [surface_hit(HV, HT, q + o * 0.05, -o)[0]]]
        skin(m, [np.array(sl)], lambda *_: NOSE * 0.3, end=c + o * 0.0005)
    return t, u, v


EAR_BASE = np.array([0.088, 0.930, -0.490])


EAR_TIP = np.array([0.138, 1.036, -0.512])


def ear(m, level, side):
    """A pointed ear, broad at the root, cupped open to the front; shorter
    than the coyote's for the head."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.25 * side, 0.0, -1.0]))  # the opening looks forward and a little out
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    # the root runs narrow and deep into the skull: a wide root at the
    # skull's edge left the ear's outer corner hanging in the air beside it
    rows = [(-0.34, 0.032, 0.020), (-0.04, 0.066, 0.034), (0.30, 0.055, 0.030), (0.62, 0.032, 0.020), (0.86, 0.012, 0.008)]  # broad at the root, as on the sheet
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        # front edge, the hollow, the other front edge, the back
        rings.append(np.array([c + across * w + face * th * 0.3, c - face * th * 0.55, c - across * w + face * th * 0.3,
                               c - face * th]))

    def col(c, i, j):
        if j in (0, 1):  # inside: pale fur at the root, dark up the hollow
            return mix(CREAM, EYE_LINE, 0.6 * smooth(0.15, 0.55, (c - base) @ axis / L)) if i >= 0 else FACE
        return mix(EAR_BACK, SADDLE, 0.55 * smooth(0.4, 0.95, (c - base) @ axis / L))

    skin(m, rings, col, start="flat", end=tip)


# ------------------------------------------------------------------ legs
# Legs traced from the side view: x, z, y, lateral half-width, front reach, back reach.
# These are the near legs; the far fore steps forward and the far hind further (leg()).


FORE = [
    (0.070, -0.19, 0.70, 0.025, 0.050, 0.050),  # top of the shoulder blade
    (0.112, -0.26, 0.60, 0.052, 0.100, 0.090),  # shoulder mass
    (0.115, -0.30, 0.49, 0.050, 0.070, 0.075),  # point of the shoulder, upper arm
    (0.108, -0.235, 0.39, 0.046, 0.060, 0.070),  # elbow
    (0.100, -0.222, 0.30, 0.036, 0.042, 0.042),  # forearm
    (0.095, -0.220, 0.20, 0.029, 0.034, 0.034),
    (0.092, -0.228, 0.12, 0.031, 0.038, 0.036),  # wrist
    (0.092, -0.243, 0.065, 0.031, 0.036, 0.034),  # pastern
    (0.092, -0.268, 0.030, 0.040, 0.060, 0.040),  # paw
    (0.092, -0.278, 0.0, 0.040, 0.068, 0.040),   # sole
]


HIND = [
    (0.065, 0.26, 0.69, 0.030, 0.070, 0.070),   # hip
    (0.112, 0.31, 0.56, 0.058, 0.130, 0.120),   # haunch
    (0.114, 0.32, 0.44, 0.056, 0.100, 0.100),   # thigh
    (0.108, 0.335, 0.35, 0.046, 0.070, 0.080),  # stifle
    (0.100, 0.38, 0.29, 0.038, 0.055, 0.060),   # gaskin, running down and back
    (0.095, 0.43, 0.22, 0.032, 0.040, 0.050),   # hock, pointed behind
    (0.092, 0.435, 0.14, 0.029, 0.033, 0.033),  # hind cannon
    (0.092, 0.425, 0.065, 0.030, 0.035, 0.034),
    (0.092, 0.405, 0.030, 0.038, 0.058, 0.040),  # paw
    (0.092, 0.398, 0.0, 0.038, 0.064, 0.040),   # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 6, 8, 9) if fore else (0, 1, 2, 4, 5, 7, 8, 9)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand a little forward of the near ones, as in the painting
    stride, top = ((0.0, 1.0) if side < 0 else (-0.05, 0.74)) if fore else ((0.0, 1.0) if side < 0 else (-0.13, 0.69))
    if rest:  # standing square, for the game's rig
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 6 if level == 0 else 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        # v points back along the leg; the front of the leg is -v
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:  # the sole: flat on the ground
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)

    def col(c, i, j):
        if i >= n - 3:
            return PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.48), c[2]]))
        return mix(LEG, body_c, smooth(0.36, 0.50, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.005, end="flat", jitter=0.002 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)
    if level == 0:
        # claws: four dark points along the front of the paw
        sole = path[-1]
        for q in (-1.5, -0.5, 0.5, 1.5):
            at = sole + np.array([q * 0.019, 0.011, -rows[-1][4] * 0.92 + abs(q) * 0.009])
            d = unit(np.array([q * 0.15, -0.35, -1.0]))
            horn(m, [at, at + d * 0.012], 0.0062, 0.0045, 3, 0.009, NOSE, tip_from=0.9, mid_col=NOSE, tip_col=NOSE)


TAIL = [  # centre line, from inside the rump down and back to the tip; side view centre, top view half-width
    ((0.0, 0.67, 0.41), 0.040),
    ((0.0, 0.62, 0.47), 0.050),
    ((0.0, 0.52, 0.51), 0.060),
    ((0.0, 0.42, 0.535), 0.066),
    ((0.0, 0.33, 0.565), 0.064),
    ((0.0, 0.26, 0.595), 0.045),
]


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 3, 5)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]
    tip = (0.0, 0.20, 0.64)

    def col(c, *_):
        col = mix(COAT, COAT_TOP, 0.4)
        col = mix(col, SADDLE, 0.6 * smooth(0.45, 0.65, c[1]))
        return mix(col, TAIL_TIP, smooth(0.37, 0.30, c[1]))

    skin(m, rings, col, start="flat", end=tip, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows with height, so it looks at something."""
    pivot = np.array([0.0, 0.66, -0.26])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(0.66, 0.92, p[1])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/coyote.json "rig", which the wolf is `like`): bone, parent, joint in
# metres on the rest pose (standing square, head straight) at the traced size
# (build() applies SCALE), and how far past the joint the surface blends from
# the parent's turn into the bone's own. The neck skin is split three ways:
# body behind the neck's joint, neck, head past the head's. The fore legs'
# lower joint is the wrist and the hind legs' the hock, the narrowest rows.
BONES = [
    ("body", None, (0.0, 0.60, 0.0), 0.0),
    ("neck", "body", (0.0, 0.66, -0.29), 0.14),
    ("head", "neck", (0.0, 0.80, -0.43), 0.08),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.11, 0.55, -0.29), 0.12),
    ("leg_fl_low", "leg_fl", (-0.10, 0.32, -0.225), 0.06),
    ("leg_hl", "body", (-0.105, 0.60, 0.28), 0.12),
    ("leg_hl_low", "leg_hl", (-0.095, 0.22, 0.43), 0.06),
    ("leg_fr", "body", (0.11, 0.55, -0.29), 0.12),
    ("leg_fr_low", "leg_fr", (0.10, 0.32, -0.225), 0.06),
    ("leg_hr", "body", (0.105, 0.60, 0.28), 0.12),
    ("leg_hr_low", "leg_hr", (0.095, 0.22, 0.43), 0.06),
    ("tail", "body", (0.0, 0.66, 0.40), 0.05),
]


def build(level=0, head_turn=22.0, rest=False):
    if rest:  # the pose the game's rig binds to
        head_turn = 0.0
    m = Model()
    # part name, bones it binds to (kit.Model.tag), builder, arguments;
    # side -1 is the left (-x), the near side in the side view
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()),
              ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,))]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
              ("tail", "tail", tail, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["ear_r"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
