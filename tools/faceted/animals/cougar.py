"""Cougar, traced from refs/cougar_sheet.jpeg (the user's four-view sheet).

Built from the lion and lioness (lion.py, lion_female.py): the same body
section, head rows, two-bone legs and tail code, with the cougar's own
tables, traced from the side and top panels at 1.40 m nose to rump. A long
low tan cat with a small head, a white muzzle and chin with black marks at
the whisker pads, dark-backed ears, a plain neck pale down the throat and a
long thick tail with a black tip.

The side panel's mask is refs/cougar_side_mask.png: the `sat` cut, which is
clean everywhere but the white muzzle, joined with the corner cut round the
head. The front panel is about 1.17 times the top view's widths; the body's
widths are the top view's times 1.06, between the two.

The forms (cougar_juvenile, jaguar, tiger) are modules that swap this one's
colours and tables through _form.swapped, and add their markings through
MARKS, called after each part is built.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "cougar"
TITLE = "Cougar"
GAME_CREATURE = "cougar"
# Traced at 1.40 m nose to rump (the sheet's back is 0.86 m, its belly 0.38).
# The voxel cougar is 1.34 m nose to rump, 0.78-0.80 m at the back, belly
# 0.38: the sheet's cat stands a little taller for its length, so 0.94 splits
# the difference (1.32 m long, back 0.78-0.83 m).
SCALE = 0.94
HEAD_FOCUS = tuple(np.array([0.0, 0.82, -0.78]) * SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/cougar_sheet.jpeg", crop=(1380, 140, 2460, 745), nose_px=28, rump_px=818,
                 ground_px=593, nose_z=-0.90, length=1.40, mask="refs/cougar_side_mask.png"),
    "top": dict(image="refs/cougar_sheet.jpeg", crop=(200, 960, 1330, 1270), nose_px=16, rump_px=845,
                mid_px=141, nose_z=-0.90, length=1.40, bg="rows"),
}

COAT = rgb(198, 144, 92)        # tawny sides
COAT_TOP = rgb(184, 130, 82)    # the back, a little darker
BELLY = rgb(228, 208, 178)      # under the belly and inside the legs
CREAM = rgb(234, 222, 200)      # throat and chest
PAW = rgb(200, 150, 100)
FACE = rgb(204, 158, 106)
BROW = rgb(186, 138, 90)
MUZZLE = rgb(236, 230, 216)     # the white whisker pads
CHIN = rgb(240, 236, 226)
NOSE = rgb(150, 98, 88)         # the dusky pink-brown nose leather
DARK = rgb(40, 32, 26)          # the black marks at the whisker pads, lip line, ear backs
EAR_BACK = rgb(92, 72, 58)
TUFT = rgb(40, 32, 26)          # the tail's black tip
LID = rgb(44, 32, 24)
EYE = rgb(14, 11, 9)             # the pupil
IRIS = rgb(196, 146, 54)        # the amber eye
ACCENTS = [NOSE, DARK, TUFT, LID, EYE, IRIS]  # export.py keeps these exact, out of the coat's k-means

MARKS = None  # a form's markings: MARKS(m, level, part, args, rest) after each part is added


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the side columns between the legs, widths the top view's x 1.06
    (-0.565, 0.86, 0.52, 0.105, 0.45),   # brisket, inside the neck
    (-0.50, 0.890, 0.44, 0.145, 0.36),
    (-0.42, 0.885, 0.41, 0.168, 0.30),  # under the shoulder mass
    (-0.33, 0.872, 0.38, 0.186, 0.32),
    (-0.24, 0.840, 0.372, 0.178, 0.38),  # the crease behind the shoulder
    (-0.06, 0.845, 0.380, 0.184, 0.50),  # ribs, full
    (0.12, 0.870, 0.420, 0.158, 0.48),  # flank hollow, the belly tucked up
    (0.23, 0.880, 0.470, 0.180, 0.45),  # under the haunch mass
    (0.35, 0.862, 0.510, 0.184, 0.45),
    (0.465, 0.800, 0.555, 0.135, 0.50),
    (0.505, 0.735, 0.590, 0.070, 0.55),
]
BODY_FAR = (0, 1, 3, 5, 6, 8, 9, 10)


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad back, full upper ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, COAT, smooth(0.42, 0.56, y))  # pale belly
    col = mix(col, COAT_TOP, smooth(0.76, 0.86, y))
    return mix(col, CREAM, smooth(-0.40, -0.54, c[2]) * smooth(0.66, 0.56, y))  # the pale chest


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.72, -0.59), end=(0, 0.67, 0.53), jitter=0.003 if level == 0 else 0.002,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck


NECK = [  # z, crest, throat, half-width: the side columns; the top view's 0.115-0.135
    (-0.40, 0.860, 0.46, 0.140),   # inside the shoulders
    (-0.555, 0.925, 0.53, 0.120),
    (-0.61, 0.945, 0.61, 0.122),
    (-0.665, 0.950, 0.69, 0.118),  # into the back of the head, inside its back ring, as wide as it
]
NECK_FAR = (0, 1, 3)
NECK_END = np.array([0.0, 0.82, -0.71])


def neck_half(a, w, b):
    """Crest to throat through the full side (the lion's mane section, smaller)."""
    angs = (90, 66, 42, 18, -8, -34, -60, -90)
    return [(w * math.cos(math.radians(t)) ** 0.8 if abs(t) < 90 else 0.0,
             (a if t > 0 else b) * math.sin(math.radians(t))) for t in angs]


def neck_colour(c, *_):
    zs = [z for z, *_ in NECK][::-1]
    lo = np.interp(c[2], zs, [b for _, _, b, _ in NECK][::-1])
    hi = np.interp(c[2], zs, [t for _, t, _, _ in NECK][::-1])
    f = (c[1] - lo) / max(hi - lo, 1e-6)
    col = mix(CREAM, COAT, smooth(0.22, 0.45, f))  # pale down the throat and chest
    return mix(col, COAT_TOP, smooth(0.75, 0.95, f))


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in NECK_FAR]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        half = neck_half(a, w, a)
        if level:
            half = [half[q] for q in (0, 2, 4, 6, 7)]
        rings.append(np.array([(x, (top + bot) / 2 + y, z) for x, y in full_ring(half)]))
    skin(m, rings, neck_colour, start="flat", end=NECK_END, jitter=0.003 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 0.835, -0.665])
HEAD_NOSE = np.array([0.0, 0.735, -0.905])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, top=0.75, level=0, lift=0.66, crease=1.0):
    """Top, crown, brow, eye line, lower cheek, jaw, chin, under the chin. The crown point keeps
    the forehead broad (a top point straight to the brow corner made a ridge); `lift` raises the
    brow over the eyes and `crease` drops the top a little for the furrow down the forehead."""
    pts = [(0, crease * a), (top * w, 0.95 * a), (brow * w, lift * a), (w, 0.10 * a), (0.90 * w, -0.40 * b),
           (jaw * w, -0.80 * b), (0.30 * w, -0.98 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in FAR_POINTS]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw, crown: above and below cast square to the axis
    # on the side mask, widths from the front panel (at the side's scale) and the top view. A short round
    # skull, a broad flat face at the eyes, then a squared muzzle block, deep at the front, with a strong chin
    (0.00, (0.128, 0.118, 0.115, 0.90, 0.62, 0.66)),
    (0.14, (0.146, 0.136, 0.130, 0.92, 0.66, 0.70)),
    (0.28, (0.152, 0.138, 0.124, 0.92, 0.66, 0.70)),   # the cheeks, widest
    (0.45, (0.142, 0.128, 0.114, 0.94, 0.66, 0.66)),
    (0.57, (0.124, 0.110, 0.108, 0.94, 0.70, 0.62)),   # the eyes, on a broad flat face
    (0.68, (0.100, 0.088, 0.104, 0.55, 0.78, 0.26)),   # the bridge, narrow between the eyes
    (0.79, (0.086, 0.068, 0.102, 0.92, 0.86, 0.72)),   # the muzzle block, whisker pads
    (0.90, (0.076, 0.050, 0.090, 0.92, 0.88, 0.76)),
    (1.00, (0.064, 0.036, 0.070, 0.90, 0.86, 0.78)),   # its deep front
]
HEAD_FAR = (0, 2, 4, 6, 7, 8)
FAR_POINTS = (0, 2, 3, 4, 5, 7)  # the far ring: top, brow, eye line, lower cheek, jaw, under the chin
EYE_S = 0.47
EYE_UP = 0.045      # the eye's height above the axis (views.py aims eye.png there)
EYE_X = 0.058       # its centre's distance from the midline: the front panel's eyes, on the broad face
EYE_SIZE = (0.031, 0.019)  # the almond's half-length and half-height


def brow_lift(s):
    """The profile's brow height, raised over the eyes."""
    return 0.66 + 0.12 * smooth(0.36, 0.50, s) * smooth(0.66, 0.54, s) - 0.34 * smooth(0.58, 0.68, s) * smooth(0.86, 0.76, s)
    # ...and low on the bridge's shoulders in front of the eyes, which sat in a pocket behind them


def crease(s):
    return 1.0 - 0.05 * smooth(0.10, 0.30, s) * smooth(0.70, 0.55, s)


def face_colour(s, f, level):
    """The head's colour by row (s along the axis) and span of the profile (f, 0 the top: crown, brow,
    eye line to lower cheek, lower cheek to jaw, jaw to chin, under the chin)."""
    if 0.70 <= s < 0.84 and f == 4:
        return mix(DARK, FACE, 0.55)  # the dark edge down the muzzle's side, behind the whisker pads
    if f >= 5 and s >= 0.40:
        return CHIN  # the white chin and lower lip
    if (s >= 0.74 and f in (3, 4)) or (s >= 0.90 and f == 2):
        return MUZZLE  # the white muzzle
    col = mix(FACE, BROW, 0.6 * (f <= 1) * smooth(0.75, 0.55, s))
    if 0.42 <= s < 0.68 and f == 3:
        col = mix(col, CHIN, 0.55)  # the pale cheek under the eye
    return col


ALMOND = [(1.0, -0.25), (0.45, 0.75), (-0.35, 0.95), (-1.0, 0.15), (-0.40, -0.75), (0.40, -0.80)]
DIAMOND = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]


def seat(HV, HT, centre, look, side):
    """Where a ray along -look from in front of `centre` meets the head, the face's normal there and
    two axes in the face: h level and toward the midline, vv up."""
    c, n = surface_hit(HV, HT, centre + look * 0.3, -look)
    if c is None:
        return None
    h = unit(np.cross(UP, n))
    if h[0] * side > 0:
        h = -h
    vv = unit(np.cross(n, h))
    if vv[1] < 0:
        vv = -vv
    return c, n, h, vv


def flat_mark(HV, HT, frame, ring, size, colour, lift, level=0, at=(0.0, 0.0), rings=2, project=False):
    """A flat polygon on the face (ring: unit points, scaled by size, offset by `at` in metres along
    h and vv), cast along the face's normal and lifted a hair, so it lies flush. Near, two rings and a
    middle, each point as high as the face anywhere between it and the middle, so a facet ridge
    can't cut a piece off it; far, one ring."""
    c0, n, h, vv = frame
    c = c0 + h * at[0] + vv * at[1]
    if project:
        return decal(HV, HT, c, n, h, vv, ring, size, colour, lift, level, rings)
    # lay the mark on the plane that best fits the face under it, not on the one facet the ray hit:
    # where two facets meet in a crease the hit facet's plane dives under the other
    pts = []
    for x in (-1.0, -0.5, 0.0, 0.5, 1.0):
        for y in (-1.0, 0.0, 1.0):
            q = c + h * x * size[0] + vv * y * size[1]
            hit, _ = surface_hit(HV, HT, q + n * 0.03, -n)
            if hit is not None:
                pts.append(hit)
    if len(pts) >= 6:
        P = np.array(pts)
        mid = P.mean(0)
        nn = np.linalg.svd(P - mid)[2][2]
        if nn @ n < 0:
            nn = -nn
        if nn @ n > 0.7:
            n = unit(nn)
            c = mid + n * float((c - mid) @ n) - n * float((c - mid) @ n)  # the plane's point under c
            c = c - n * float((c - mid) @ n)
            h = unit(h - n * (h @ n))
            vv = unit(np.cross(n, h))
            if vv[1] < 0:
                vv = -vv

    def height(x, y):
        q = c + h * x * size[0] + vv * y * size[1]
        hit, _ = surface_hit(HV, HT, q + n * 0.03, -n)
        return float(((q if hit is None else hit) - c) @ n)

    k = len(ring)
    fs = (1.0, 0.5) if level == 0 and k > 4 and rings == 2 else (1.0,)
    V = []
    for f in fs:
        for x, y in ring:
            top = max(height(x * g, y * g) for g in (f, 0.75 * f, 0.5 * f, 0.25 * f, 0.0))
            V.append(c + h * x * f * size[0] + vv * y * f * size[1] + n * (top + lift))
    V.append(c + n * (height(0.0, 0.0) + lift))
    mid = len(V) - 1
    last = (len(fs) - 1) * k
    T = [(last + q, last + (q + 1) % k, mid) for q in range(k)]
    if len(fs) == 2:
        T += [(q, (q + 1) % k, k + (q + 1) % k) for q in range(k)] + [(q, k + (q + 1) % k, k + q) for q in range(k)]
    T = outward(V, T, [n] * len(T))
    return V, T, [colour * (1.0 if q % 2 else 0.96) for q in range(len(T))]


def decal(HV, HT, c, n, h, vv, ring, size, colour, lift, level, rings):
    """A mark projected onto the face along n (the way it is looked at), each point on the surface
    under it and lifted along n, so it follows the facets and reads its true shape from the front."""
    k = len(ring)
    fs = (1.0, 0.5) if level == 0 and k > 4 and rings == 2 else (1.0,)

    def height(x, y):
        q = c + h * x * size[0] + vv * y * size[1]
        hit, _ = surface_hit(HV, HT, q + n * 0.03, -n)
        d = None if hit is None else float((hit - c) @ n)
        if d is None or d < -0.02 or d > 0.010:  # or the face in front stands well clear of the eye
            return 0.0  # the ray started inside the bridge in front and went out the back: the corner goes under it
        return d

    def on(x, y):
        # as far forward as the face anywhere between here and the middle, so a ridge between two
        # points can't cut through the mark
        top = max(height(x * g, y * g) for g in (1.0, 0.75, 0.5, 0.25, 0.0))
        return c + h * x * size[0] + vv * y * size[1] + n * (top + lift)

    V = [on(x * f, y * f) for f in fs for x, y in ring] + [on(0.0, 0.0)]
    mid = len(V) - 1
    last = (len(fs) - 1) * k
    T = [(last + q, last + (q + 1) % k, mid) for q in range(k)]
    if len(fs) == 2:
        T += [(q, (q + 1) % k, k + (q + 1) % k) for q in range(k)] + [(q, k + (q + 1) % k, k + q) for q in range(k)]
    T = outward(V, T, [n] * len(T))
    return V, T, [colour * (1.0 if q % 2 else 0.97) for q in range(len(T))]


def face_marks(HV, HT, level):
    """The eyes and the markings that make the face a cat's: a pale surround, an amber almond with a
    slit pupil and a white patch over each eye, a dark tear line from the inner corner down beside the
    nose, a broad dusky nose leather on the muzzle's front, the dark lip line and whisker-pad spots."""
    t = unit(head_at(EYE_S + 0.02) - head_at(EYE_S - 0.02))
    pieces = []
    ex, ey = EYE_SIZE
    for side in (-1, 1):
        centre = head_at(EYE_S) + np.array([EYE_X * side, EYE_UP, 0.0])
        look = unit(np.array([0.14 * side, 0.04, -1.0]))  # level and straight ahead, a touch out (along the head
        # axis, which tips down, the ray came up from below and seated the eye on the muzzle)
        fr = seat(HV, HT, centre, look, side)
        if fr is None:
            continue
        h = unit(np.cross(UP, look))
        if h[0] * side > 0:
            h = -h
        fr = (fr[0], look, h, unit(np.cross(look, h)) * (1 if np.cross(look, h)[1] > 0 else -1))
        pieces.append(flat_mark(HV, HT, fr, ALMOND, (ex * 1.30, ey * 1.65), mix(CHIN, FACE, 0.30), 0.0030, level,
                                at=(0.0, -0.20 * ey), rings=1, project=True))  # the pale surround
        pieces.append(flat_mark(HV, HT, fr, ALMOND, (ex, ey), IRIS, 0.0060, level, project=True))  # 3 mm a layer, or they fight in the depth buffer
        pieces.append(flat_mark(HV, HT, fr, DIAMOND, (0.40 * ey, 0.62 * ey), EYE, 0.0090, level,
                                at=(0.0, 0.12 * ey), project=True))  # the pupil, its middle clear of the iris's (seams.py welds by the mm)
        if level == 0:
            pieces.append(flat_mark(HV, HT, fr, DIAMOND, (0.6 * ex, 0.40 * ey), mix(CHIN, FACE, 0.25), 0.0030, level,
                                    at=(-0.2 * ex, 2.0 * ey), project=True))  # the white patch over the eye
            # the tear line, from the inner corner down beside the nose to the muzzle's edge
            out = unit(np.array([0.25 * side, 0.10, 0.0]) + t)
            pts = [centre + np.array([-side * 0.70 * ex, -1.0 * ey, 0.0]), centre + np.array([-side * 0.74 * ex, -2.2 * ey, 0.0]),
                   centre + np.array([-side * 0.60 * ex, -3.6 * ey, 0.0])]
            st = stripe(HV, HT, [(q + out * 0.3, -out) for q in pts], (0.0, 0.0045, 0.0), (1.0, 0.0, 0.0), DARK, 0.005)
            if st:
                pieces.append(st)
            # the lip line, from under the nose round the mouth's corner
            out = unit(np.array([0.8 * side, -0.25, 0.0]) + t * 0.6)
            pts = [head_at(0.99) + np.array([side * 0.010, -0.050, 0.0]), head_at(0.93) + np.array([side * 0.046, -0.052, 0.0]),
                   head_at(0.84) + np.array([side * 0.066, -0.050, 0.0]), head_at(0.74) + np.array([side * 0.072, -0.036, 0.0])]
            st = stripe(HV, HT, [(q + out * 0.2, -out) for q in pts], (0.003, 0.004, 0.004, 0.0), (0.0, 1.0, 0.0), DARK, 0.004)
            if st:
                pieces.append(st)
            # dark spots on the whisker pad
            spots = [(head_at(0.86) + np.array([side * 0.090, -0.010, 0.0]), 0.007, 0.005),
                     (head_at(0.80) + np.array([side * 0.092, -0.024, 0.0]), 0.006, 0.004)]
            casts = [(p, (-side, 0.0, 0.25), L, W, 0.4, 0, DARK) for p, L, W in spots]  # one angle both sides is the mirror (spot_shapes turns in y-z)
            pieces.append(spot_shapes(HV, HT, casts, lift=0.003))
    # the nose leather: a broad triangle on the muzzle's front, point down, and the line from it to the lip
    front = unit(np.array([0.0, 0.35, 0.0]) + t)
    fr = seat(HV, HT, head_at(1.0) + np.array([0.0, 0.020, 0.0]), front, 1)
    if fr is not None:
        pieces.append(flat_mark(HV, HT, fr, [(-1.0, 0.55), (1.0, 0.55), (0.0, -1.0)], (0.032, 0.021), NOSE, 0.004, 1, project=True))
        if level == 0:
            pieces.append(flat_mark(HV, HT, fr, DIAMOND, (0.0035, 0.016), DARK, 0.004, 1, at=(0.0, -0.034), project=True))
    return pieces


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in HEAD_FAR]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h[:5], top=h[5], level=level, lift=brow_lift(s), crease=crease(s))))
             for p, (t, u, v), (s, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    # the rings stood square to the axis, which tips down, so the whole face leaned forward: the
    # forehead stood in front of the eyes and the muzzle sloped back to a weak chin. Shear every ring
    # upright (0.42, the axis's slope), so the face is an upright plane from brow to nose
    for r, p in zip(rings, path):
        r[:, 2] += (r[:, 1] - p[1]) * 0.42

    def col(c, i, j):
        f = min(j, k - 1 - j)
        if level:
            f = FAR_POINTS[f]
        if i >= len(rows) - 1:
            return FACE if f <= 1 else MUZZLE if f <= 4 else CHIN
        return face_colour(ss[max(i, 0)], f, level)

    skin(m, rings, col, start=head_at(-0.16), end=head_at(1.0) + fr[-1][2] * 0.004, jitter=0.0,  # jitter is not mirrored: it twisted the face
         seed=2, organic=0.6 * ORGANIC)
    HV, HT = part_mesh(m)
    add_pieces(m, face_marks(HV, HT, level))
    return path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]


EAR_BASE = np.array([0.100, 0.904, -0.686])  # set wide on the crown's sides, at the back of the skull
EAR_TIP = np.array([0.160, 0.984, -0.662])
EAR_W = 1.0  # the ear's width, a share of the cougar's (a kitten's are bigger)


def ear(m, level, side):
    """A rounded triangular ear, cupped forward and out, dark-backed with a pale inside."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.75 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.40, 0.024, 0.015), (0.0, 0.046, 0.018), (0.62, 0.040, 0.015), (0.92, 0.022, 0.010)]  # a rounded tip
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w *= EAR_W
        rings.append(np.array([c + across * w + face * th * 0.45, c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15, c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th, c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (1, 2) and 0.0 < f < 0.88:
            return mix(CHIN, FACE, 0.35)  # pale inside
        if j in (4, 5):
            return mix(FACE, EAR_BACK, smooth(-0.1, 0.3, f))  # the dark back
        return mix(FACE, EAR_BACK, smooth(0.25, 0.75, f))  # the rim, dark toward the tip

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0, organic=0.0)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).


FORE = [
    (0.080, -0.36, 0.800, 0.038, 0.060, 0.060),   # top of the shoulder blade
    (0.118, -0.40, 0.680, 0.058, 0.100, 0.090),   # the shoulder mass
    (0.124, -0.44, 0.550, 0.058, 0.095, 0.085),   # point of the shoulder, upper arm
    (0.122, -0.35, 0.410, 0.054, 0.075, 0.090),   # elbow
    (0.118, -0.33, 0.300, 0.052, 0.068, 0.065),   # forearm
    (0.113, -0.33, 0.100, 0.043, 0.050, 0.047),   # wrist
    (0.113, -0.335, 0.055, 0.050, 0.060, 0.046),  # pastern
    (0.113, -0.350, 0.025, 0.062, 0.092, 0.047),  # paw
    (0.113, -0.355, 0.0, 0.060, 0.094, 0.046),    # sole
]
FORE_FAR = (0, 1, 2, 3, 4, 5, 7, 8)

HIND = [
    (0.070, 0.26, 0.800, 0.038, 0.064, 0.064),   # hip
    (0.105, 0.34, 0.680, 0.058, 0.155, 0.135),   # the haunch, inside the rump's outline
    (0.112, 0.36, 0.560, 0.057, 0.135, 0.120),   # thigh
    (0.112, 0.39, 0.430, 0.050, 0.100, 0.085),   # stifle
    (0.110, 0.44, 0.320, 0.042, 0.068, 0.070),   # gaskin
    (0.108, 0.50, 0.225, 0.036, 0.048, 0.050),   # hock, pointed behind
    (0.108, 0.47, 0.150, 0.033, 0.044, 0.040),   # cannon
    (0.108, 0.445, 0.029, 0.046, 0.075, 0.042),  # paw
    (0.108, 0.440, 0.0, 0.045, 0.078, 0.040),    # sole
]
HIND_FAR = (0, 1, 2, 4, 5, 6, 7, 8)
# the far legs (side 1) stand as painted: the fore a little forward, the hind further
STRIDE = {True: (-0.08, 0.58), False: (-0.22, 0.58)}  # (stride at the sole, height where it fades out)
LEG_SIDES = (5, 5)


def leg_path(side, fore, rest=False, level=0):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FORE_FAR if fore else HIND_FAR)]
    stride, top = STRIDE[fore]
    if rest or side < 0:
        stride = 0.0
    return [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows], rows


def leg_colour(c, i, j, n, path):
    if i >= n - 3:
        # paws, toe lines painted on the front
        front = (c[2] - path[-1][2]) < -0.055
        return mix(PAW, DARK, 0.35) if front and c[1] < 0.015 and j % 2 else PAW
    body_c = body_colour(np.array([c[0], max(c[1], 0.46), c[2]]))
    return mix(mix(COAT, BELLY, 0.3), body_c, smooth(0.40, 0.60, c[1]))


def leg(m, level, side, fore, rest=False):
    path, rows = leg_path(side, fore, rest, level)
    sides = LEG_SIDES[1 if level else 0]
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides
            ca, sa = math.cos(ang), math.sin(ang)
            reach = b if sa > 0 else f
            pts.append((w * ca, reach * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)
    skin(m, rings, lambda c, i, j: leg_colour(c, i, j, n, path), start=path[0] + UP * 0.015, end="flat",
         jitter=0.003 if level == 0 else 0.0, seed=3 + side, organic=0.8 * ORGANIC)


TAIL = [  # centre line from inside the rump, hanging down and curling back up to the tip; the top view's half-widths
    ((0.0, 0.735, 0.430), 0.050),
    ((0.0, 0.745, 0.490), 0.046),
    ((0.0, 0.695, 0.535), 0.042),
    ((0.0, 0.440, 0.582), 0.037),
    ((0.0, 0.320, 0.612), 0.037),
    ((0.0, 0.235, 0.662), 0.038),
    ((0.0, 0.175, 0.795), 0.044),   # the black tip starts here
    ((0.0, 0.192, 0.852), 0.042),
]
TAIL_FAR = (0, 1, 3, 4, 6, 7)
TAIL_TIP = (0.0, 0.215, 0.893)
TIP_FROM = 0.765


def tail_colour(c, *_):
    return mix(COAT, TUFT, smooth(TIP_FROM - 0.01, TIP_FROM + 0.02, c[2]) * smooth(0.30, 0.26, c[1]))


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]
    skin(m, rings, tail_colour, start="flat", end=TAIL_TIP, jitter=0.003 if level == 0 else 0.0, seed=7,
         organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the neck by
    a share that grows toward the head, so it looks at something."""
    pivot = np.array([0.0, 0.72, -0.42])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.44, -0.64, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# ------------------------------------------------------------------ markings, for the forms
# A face takes the colour at its centre, and the coat's faces are 5-8 cm
# across, so spots and stripes smaller than that are separate thin pieces
# lying a few mm over the part they are on (the hyena's diamonds), one
# m.add per part, tagged as the part is. Each is wound to face out along
# the surface normal where it was cast.


def part_mesh(m, k=1):
    """The k-th piece back of those added (1, the last; the head skin is 2, before its eyes'
    piece): its vertices and triangles, indexed from 0."""
    start = m.nv - sum(len(v) for v in m.V[-k:])
    return m.V[-k], m.T[-k] - start


def outward(V, T, normals):
    """Wind each triangle so its normal agrees with the surface normal it was cast on."""
    out = []
    for t, n in zip(T, normals):
        a, b, c = (np.asarray(V[i]) for i in t)
        out.append(t if np.cross(b - a, c - a) @ n >= 0 else (t[0], t[2], t[1]))
    return out


def spot_shapes(PV, PT, casts, lift=0.004):
    """Diamonds and rosettes on a part. casts: (origin, direction, length, width, angle, hollow, colour);
    a hollow one is a ring of four quads round a coat-coloured middle (a rosette, 8 triangles),
    a solid one a diamond (2). Returns V, T, C for one m.add."""
    V, T, C = [], [], []
    for p, d, L, W, ang, hollow, col in casts:
        c, n = surface_hit(PV, PT, np.asarray(p, float), unit(np.asarray(d, float)))
        if c is None:
            continue
        ref = np.array([0.0, math.sin(ang), math.cos(ang)])
        if abs(ref @ n) > 0.9:
            ref = np.array([math.cos(ang), 0.0, math.sin(ang)])
        a = unit(ref - n * (n @ ref))
        b = np.cross(n, a)
        c = c + n * lift
        i = len(V)
        outer = [c + a * L, c + b * W, c - a * L, c - b * W]
        if hollow:
            k = hollow
            V += outer + [c + a * L * k, c + b * W * k, c - a * L * k, c - b * W * k]
            tris = []
            for q in range(4):
                o0, o1, n0, n1 = i + q, i + (q + 1) % 4, i + 4 + q, i + 4 + (q + 1) % 4
                tris += [(o0, o1, n1), (o0, n1, n0)]
        else:
            V += outer
            tris = [(i, i + 1, i + 2), (i, i + 2, i + 3)]
        T += outward(V, tris, [n] * len(tris))
        C += [col * (1.0 if q % 2 else 0.93) for q in range(len(tris))]
    return V, T, C


def stripe(PV, PT, casts, half_widths, along, colour, lift=0.004):
    """A thin strip cast onto a part, pointed at both ends: casts is a list of
    (origin, direction) rays, half_widths the strip's half-width at each
    (0 at the ends), along the direction the width runs (roughly across the
    stripe). Returns V, T, C, or None if a ray misses."""
    pts, ns = [], []
    for p, d in casts:
        c, n = surface_hit(PV, PT, np.asarray(p, float), unit(np.asarray(d, float)))
        if c is None:
            return None
        pts.append(c + n * lift)
        ns.append(n)
    V, T, normals = [], [], []
    idx = []
    for p, n, w in zip(pts, ns, half_widths):
        if w <= 0:
            idx.append((len(V),))
            V.append(p)
        else:
            b = unit(np.asarray(along, float) - n * (n @ np.asarray(along, float)))
            idx.append((len(V), len(V) + 1))
            V += [p + b * w, p - b * w]
    for q in range(len(idx) - 1):
        a, b = idx[q], idx[q + 1]
        n = unit(ns[q] + ns[q + 1])
        if len(a) == 1 and len(b) == 2:
            T.append((a[0], b[0], b[1])); normals.append(n)
        elif len(a) == 2 and len(b) == 1:
            T.append((a[0], a[1], b[0])); normals.append(n)
        elif len(a) == 2:
            T += [(a[0], a[1], b[1]), (a[0], b[1], b[0])]; normals += [n, n]
    T = outward(V, T, normals)
    return V, T, [colour * (1.0 if q % 2 else 0.94) for q in range(len(T))]


def add_pieces(m, pieces):
    """One m.add for every piece (V, T, C) cast on the part just added."""
    V, T, C = [], [], []
    for pv, pt, pc in pieces:
        if not pt:
            continue
        n = len(V)
        V += list(pv)
        T += [(a + n, b + n, c + n) for a, b, c in pt]
        C += list(pc)
    if T:
        P = np.asarray(V, float)[np.asarray(T)]
        if np.einsum("ij,ij->i", P[:, 0], np.cross(P[:, 1], P[:, 2])).sum() < 0:
            print("WARNING: markings with negative volume: Model.add turns them inside out")
        m.add(V, T, C)


def body_point(z, f):
    """The body's centre line at z and its height at a share f from the belly (0) to the back (1)."""
    zs = [b[0] for b in BODY]
    top, bot = np.interp(z, zs, [b[1] for b in BODY]), np.interp(z, zs, [b[2] for b in BODY])
    return bot + (top - bot) * f, (top + bot) / 2


def tail_path_at(fracs):
    """Points and half-widths along TAIL at shares of its length (rows for a ringed tail)."""
    P = np.array([p for p, _ in TAIL] + [TAIL_TIP], float)
    W = np.array([w for _, w in TAIL] + [TAIL[-1][1] * 0.8])
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    s /= s[-1]
    return [(tuple(np.array([np.interp(f, s, P[:, k]) for k in range(3)])), float(np.interp(f, s, W))) for f in fracs]


def tail_frac(c):
    """How far along the tail (0 root, 1 tip) a point lies: its nearest point on the centre line."""
    P = np.array([p for p, _ in TAIL] + [TAIL_TIP], float)
    seg = np.diff(P, axis=0)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(seg, axis=1))])
    best, out = 1e9, 0.0
    for k in range(len(seg)):
        t = np.clip((np.asarray(c) - P[k]) @ seg[k] / (seg[k] @ seg[k]), 0, 1)
        d = np.linalg.norm(P[k] + seg[k] * t - c)
        if d < best:
            best, out = d, (s[k] + t * (s[k + 1] - s[k])) / s[-1]
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The cougar's own rig (library/creatures/cougar.json): body, neck, head,
# ears, two-bone legs, tail. Joints in metres on the rest pose at the traced
# size; build() applies SCALE. Blends are game metres (export.py), the
# lioness's times 0.7 for a cat 0.7 times her length. The neck joint sits low
# at the withers, as on the lioness, so the head reaches the kill.
BONES = [
    ("body", None, (0.0, 0.62, 0.0), 0.0),
    ("neck", "body", (0.0, 0.55, -0.42), 0.13),
    ("head", "neck", (0.0, 0.83, -0.67), 0.055),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.02),
    ("ear_r", "head", tuple(EAR_BASE), 0.02),
    ("leg_fl", "body", (-0.12, 0.70, -0.39), 0.11),
    ("leg_fl_low", "leg_fl", (-0.122, 0.41, -0.35), 0.055),
    ("leg_hl", "body", (-0.11, 0.70, 0.33), 0.11),
    ("leg_hl_low", "leg_hl", (-0.108, 0.225, 0.50), 0.05),
    ("leg_fr", "body", (0.12, 0.70, -0.39), 0.11),
    ("leg_fr_low", "leg_fr", (0.122, 0.41, -0.35), 0.055),
    ("leg_hr", "body", (0.11, 0.70, 0.33), 0.11),
    ("leg_hr_low", "leg_hr", (0.108, 0.225, 0.50), 0.05),
    ("tail", "body", (0.0, 0.75, 0.47), 0.04),
]
FEED = {"feed_head": -0.35, "feed_crouch": 0.08}


def parts(rest):
    return [("body", "body", body, ()), ("neck", "neck+head", neck, ()), ("head", "head", head, ()),
            ("ear_l", "ear_l", ear, (-1,)), ("ear_r", "ear_r", ear, (1,)),
            ("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
            ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
            ("tail", "tail", tail, ())]


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    for name, tag, fn, args in parts(rest):
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        if MARKS is not None:
            MARKS(m, level, name, args, rest)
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
