"""Ember drake, traced from refs/ember_drake_sheet.jpg (a four-view sheet,
2026-12-18). It replaces the old winged ember drake (a small pteranodon form).

A stocky, low, wingless drake on four upright legs: soot-black faceted plates
over glowing lava seams, a glowing chevron-plated chest and throat, glowing
eyes and mouth, a dragon's head with two big swept-back horns and smaller
spikes at the cheeks and brows, a row of tall plate-spikes down the back whose
bases glow, a spike on each shoulder, heavy clawed feet, and a long tail
ending in a glowing flame-shaped spade.

Built like the bear (body rings, neck slices, head rows, traced leg tables,
organic facets) with the T. rex's split jaw and teeth, the stegosaurus's lens
plates for the back spikes, and kit.horn for the horns. The glow is painted
by `glow(rgb)` (export.py's fourth colour value) on the lava colours only.
Seams narrower than the faces under them would vanish, and split_at cuts
on organic shells cost hundreds of slivers, so each seam is a narrow span of
its skin's own rings (a close pair of profile points or of rings) painted
lava, at the near level only.

The sheet's backdrop has a lit floor and soft shadows that no `segment()`
cut separated from the legs, so the side, top and front views use masks cut
by darkness (`refs/ember_drake_*_mask.png`; the animal is near black or
saturated orange, the shadow mid grey). The top view's lower half is lost in
its cast shadow, so its mask is the clean upper half mirrored.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F401,F403
from _form import nearest_glow  # noqa: E402

NAME = "ember_drake"
TITLE = "Ember drake"
GAME_CREATURE = "ember_drake"
# Traced at 2.8 m nose to tail tip, 0.92 m at the shoulders under the spikes
# (1.1 m to the spike tips), as the user's brief asked (2.5-3 m, 0.9 m).
SCALE = 1.0
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.85, -0.82)
REFS = {
    "side": dict(image="refs/ember_drake_sheet.jpg", crop=(1040, 60, 1990, 490), mask="refs/ember_drake_side_mask.png",
                 nose_px=30, rump_px=912, ground_px=408, nose_z=-1.05, length=2.8),
    "top": dict(image="refs/ember_drake_sheet.jpg", crop=(60, 640, 990, 1110), mask="refs/ember_drake_top_mask.png",
                nose_px=20, rump_px=902, mid_px=200, nose_z=-1.05, length=2.8),
}

# ------------------------------------------------------------------ colours
# Medians over the side panel's plates (charcoal with a brown-red undertone),
# kept a little off black so the facets read in game light.
PLATE = rgb(70, 57, 54)
PLATE_LIGHT = rgb(98, 82, 77)
PLATE_DARK = rgb(46, 37, 35)
UNDER = rgb(58, 44, 40)        # the belly and the insides of the legs
FOOT = rgb(42, 34, 32)
CLAW = rgb(30, 25, 24)
TOOTH = rgb(92, 80, 74)        # the sheet's teeth are dark, not ivory
HORN = rgb(54, 45, 44)
HORN_TIP = rgb(36, 30, 30)
# The lava
SEAM = rgb(236, 84, 22)        # the cracks between the plates
LAVA = rgb(232, 74, 18)        # the chest and throat plates
LAVA_HOT = rgb(255, 150, 40)   # the chevrons' bright middles, the spade's tongues
MOUTH = rgb(255, 120, 34)
EYE = rgb(255, 196, 80)
SPIKE_BASE = rgb(244, 98, 26)
ACCENTS = [EYE, MOUTH, CLAW, TOOTH, SEAM, LAVA, LAVA_HOT, SPIKE_BASE]

glow = nearest_glow(
    dict(PLATE=PLATE, PLATE_LIGHT=PLATE_LIGHT, PLATE_DARK=PLATE_DARK, UNDER=UNDER, FOOT=FOOT, CLAW=CLAW, TOOTH=TOOTH,
         HORN=HORN, HORN_TIP=HORN_TIP, SEAM=SEAM, LAVA=LAVA, LAVA_HOT=LAVA_HOT, MOUTH=MOUTH, EYE=EYE,
         SPIKE_BASE=SPIKE_BASE),
    dict(SEAM=1.5, LAVA=1.4, LAVA_HOT=1.8, MOUTH=1.6, EYE=2.0, SPIKE_BASE=1.5))


def plates(c, base=PLATE):
    """The painted plates: each face a little lighter or darker, lit from above."""
    h = hash3(np.array(c) * 6.1)
    col = mix(base, PLATE_LIGHT, 0.35 * max(0.0, h) + 0.25 * smooth(0.55, 0.95, c[1]))
    return mix(col, PLATE_DARK, 0.45 * max(0.0, -h))


# ------------------------------------------------------------------ seams
# A crack narrower than the faces under it vanishes, and split_at cuts cost
# hundreds of slivers on organic shells. So each seam is a narrow span of the
# skin's own rings: a close pair of points in every ring (a seam running
# along the part: the spine, the flank, the tail's side) or a close pair of
# rings (a seam round it: the legs), painted lava by span index. The organic
# slide is done here first (kit.slide_rings), and the pairs put in after it,
# so the slide can't pull a pair apart or across each other; the skin is then
# joined without organic (no merges), and its faces vary by `plates()`.


def side_j(j, k):
    """The half-profile span a ring span lies in (the left mirrors the right)."""
    return min(j, k - 1 - j)


def mirror_full(half):
    """A full ring from its right half (top to bottom, both on the midline)."""
    half = [np.asarray(p, float) for p in half]
    return np.array(half + [p * np.array([-1.0, 1.0, 1.0]) for p in reversed(half[1:-1])])


def seamed(rings, h, seams, spine=0.0):
    """Slid rings with seams put in: `rings` are full rings of h-point halves;
    `seams` lists (half span s, width): a pair of points `width` apart in the
    middle of span s. `spine`: a point that far out from the top midline
    point, so span 0 is a band down the spine. Returns the rings and the new
    half-profile span index of each seam (the spine's is 0)."""
    out = []
    for r in rings:
        half = [r[q] for q in range(h)]
        new = [half[0]]
        if spine:
            d = half[1] - half[0]
            new.append(half[0] + d * min(0.45, spine / max(abs(d[0]), 1e-6)))
        for q in range(1, h):
            for s, w in seams:
                if q - 1 == s:
                    d = half[q] - half[q - 1]
                    L = float(np.linalg.norm(d))
                    t = min(0.2, 0.5 * w / max(L, 1e-6))
                    new += [half[q - 1] + d * (0.5 - t), half[q - 1] + d * (0.5 + t)]
            new.append(half[q])
        out.append(mirror_full(new))
    idx = []
    for s, _ in seams:
        before = (1 if spine else 0) + 2 * sum(1 for s2, _ in seams if s2 < s)
        idx.append(s + before + 1)
    return out, idx


# ------------------------------------------------------------------ body

BODY = [  # z, top, bottom, half-width, keel: the side view's columns under the spikes; widths from the top and front
    (-0.46, 0.80, 0.50, 0.19, 0.55),   # chest front: low on top, the neck skin makes the front of the shoulders
    (-0.36, 0.88, 0.42, 0.25, 0.55),
    (-0.22, 0.91, 0.38, 0.28, 0.58),   # over the shoulders
    (-0.06, 0.92, 0.36, 0.28, 0.60),
    (0.10, 0.92, 0.36, 0.27, 0.62),
    (0.26, 0.89, 0.38, 0.26, 0.62),
    (0.42, 0.86, 0.41, 0.26, 0.62),    # the haunch
    (0.58, 0.82, 0.44, 0.25, 0.62),
    (0.72, 0.76, 0.47, 0.20, 0.62),
    (0.84, 0.69, 0.48, 0.15, 0.62),    # into the tail
]
NEAR_BODY = (0, 1, 2, 3, 4, 6, 7, 8, 9)
FAR_BODY = (0, 2, 4, 6, 8, 9)
SPINE_W = 0.035   # the glowing line down the spine, each side of the midline
SEAM_W = 0.018    # a crack's width


def section(top, bot, w, keel, level):
    """A broad back, full sides, a flat keeled belly."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.60 * w, top - 0.05 * d), (0.93 * w, top - 0.22 * d), (w, top - 0.50 * d),
                (0.93 * w, top - 0.76 * d), (keel * w, top - 0.95 * d), (0, bot)]
    return [(0, top), (0.84 * w, top - 0.12 * d), (w, top - 0.48 * d), (keel * w, top - 0.90 * d), (0, bot)]


CHEST_BAND = 0.065
CHEST_EDGES = [(lambda P, k=k: P[1] - 0.8 * abs(P[0]) - (0.40 + CHEST_BAND * k),
                lambda P: abs(P[0]) < 0.15 and 0.40 < P[1] < 0.70 and P[2] < -0.34) for k in range(1, 5)]


def chest_cut(m, rings, col, **kw):
    """Skin the rings, then cut the chevron bands' edges into the chest's
    faces (only there: the rest of the skin keeps its facets)."""
    tmp = Model()
    skin(tmp, rings, col, **kw)
    V, T, C = tmp.arrays()
    n = len(T)
    for f, where in CHEST_EDGES:
        V, T = split_at(V, T, f, 0.0, where)
    V, T = np.array(V), np.array(T)
    if len(T) == n:
        m.add(V, T, list(C))
        return
    # recolour: faces on the chest by position, the rest by nearest old face
    old = tmp.arrays()
    cen0 = old[0][old[1]].mean(1)
    cols = []
    for t in T:
        c = V[t].mean(0)
        ch = chest(c)
        cols.append(ch if ch is not None else C[int(np.argmin(((cen0 - c) ** 2).sum(1)))])
    m.add(V, T, cols)


def chest(c):
    """The glowing chevron plates on the chest's front and the throat: bands
    of lava and hot lava, V-shaped, pointing down. None off the chest."""
    x, y, z = c
    if abs(x) > 0.15 or y > 0.70 or z > -0.36 + 0.6 * max(0.0, abs(x) - 0.08):
        return None
    band = int(math.floor((y - 0.8 * abs(x) - 0.40) / CHEST_BAND))
    return LAVA_HOT if band % 2 == 0 else LAVA


def body(m, level):
    rows = [BODY[i] for i in (NEAR_BODY if level == 0 else FAR_BODY)]
    halves = [section(t, b, w, k, level) for z, t, b, w, k in rows]
    h = len(halves[0])
    rings = [np.array([(x, y, z) for x, y in full_ring(hf)]) for hf, (z, *_) in zip(halves, rows)]
    rings = slide_rings(rings, ORGANIC, 0.0)
    seam = []
    if level == 0:
        rings, seam = seamed(rings, h, [(2, SEAM_W), (3, SEAM_W)], spine=SPINE_W)
    k = len(rings[0])

    def col(c, i, j):
        ch = chest(c)
        if ch is not None:
            return ch
        hj = side_j(j, k)
        if level == 0:
            if hj == 0 and c[1] > 0.6:
                return SEAM
            if hj == seam[0] and -0.36 < c[2] < 0.80:   # under the back's plate rows
                return SEAM
            if hj == seam[1] and -0.05 < c[2] < 0.45:   # along the ribs, between shoulder and haunch
                return SEAM
        return plates(c, mix(UNDER, PLATE, smooth(0.40, 0.55, c[1])))

    if level == 0:
        chest_cut(m, rings, col, start=(0, 0.66, -0.48), end=(0, 0.60, 0.87))
    else:
        skin(m, rings, col, start=(0, 0.66, -0.48), end=(0, 0.60, 0.87))


# ------------------------------------------------------------------ neck

NECK = [  # z, crest, throat, half-width: a thick neck arching down from the shoulders into the head
    (-0.28, 0.90, 0.46, 0.22),   # inside the shoulders
    (-0.37, 0.92, 0.46, 0.21),
    (-0.44, 0.92, 0.49, 0.20),
    (-0.51, 0.92, 0.54, 0.19),
    (-0.57, 0.92, 0.59, 0.175),
    (-0.63, 0.92, 0.63, 0.16),
    (-0.69, 0.91, 0.66, 0.15),   # on into the head past its back ring
]
NEAR_NECK = range(7)
FAR_NECK = (0, 3, 6)


def neck_half(a, w, b, level=0):
    pts = [(0.0, a), (w * 0.62, a * 0.84), (w, a * 0.12), (w * 0.94, -b * 0.45), (w * 0.58, -b * 0.88), (0.0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 2, 4, 5)]


def neck(m, level):
    rows = [NECK[i] for i in (NEAR_NECK if level == 0 else FAR_NECK)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a, level))]))
    h = len(neck_half(1, 1, 1, level))
    rings = slide_rings(rings, ORGANIC, 1.0)
    seam = []
    if level == 0:
        rings, seam = seamed(rings, h, [(2, SEAM_W)], spine=SPINE_W)
    k = len(rings[0])

    def col(c, i, j):
        hj = side_j(j, k)
        ch = chest(c)
        if ch is not None:
            return ch
        if level == 0 and (hj == 0 or hj == seam[0]):
            return SEAM
        if c[1] < 0.60 + 0.3 * (c[2] + 0.69) and abs(c[0]) < 0.14:  # the throat's glowing plates under the jaw
            return LAVA if i % 2 else LAVA_HOT
        return plates(c, mix(UNDER, PLATE, smooth(0.55, 0.70, c[1])))

    if level == 0:
        chest_cut(m, rings, col, start="flat", end=(0, 0.80, -0.73))
    else:
        skin(m, rings, col, start="flat", end=(0, 0.80, -0.73))


# ------------------------------------------------------------------ head
# The skull and upper jaw along this axis, ending at the upper lip; the lower
# jaw is its own skin under it, a little open, the mouth glowing.
HEAD_BACK = np.array([0.0, 0.84, -0.62])
HEAD_NOSE = np.array([0.0, 0.79, -1.06])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, lip, level=0):
    """Top, crown, brow ridge, eye line, cheek, upper lip, lip's inner edge,
    palate, midline: a flat crown out to the brow ridges."""
    pts = [(0, a), (0.55 * w, 0.98 * a), (brow * w, 0.72 * a), (w, 0.20 * a), (0.97 * w, -0.45 * b),
           (lip * w, -0.95 * b), (0.80 * lip * w, -1.0 * b), (0.42 * w, -0.86 * b), (0, -0.80 * b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it (to the lip), brow, lip
    (0.00, (0.160, 0.150, 0.100, 0.94, 0.92)),   # inside the neck's end
    (0.15, (0.178, 0.165, 0.100, 0.98, 0.92)),   # over the jaw muscles
    (0.34, (0.162, 0.155, 0.090, 1.00, 0.90)),   # the brow ridges
    (0.50, (0.138, 0.130, 0.085, 1.00, 0.90)),   # the eyes
    (0.68, (0.100, 0.085, 0.080, 0.96, 0.92)),
    (0.85, (0.082, 0.065, 0.070, 0.92, 0.92)),
    (0.98, (0.058, 0.040, 0.050, 0.86, 0.92)),   # the blunt nose
]
NEAR_HEAD = (0, 1, 2, 3, 4, 6)
FAR_HEAD = (0, 2, 4, 6)
EYE_S = 0.50
EYE_UP = 0.065  # the eye's height above the axis, for views.py


def _upper_lip(s):
    ss = [h[0] for h in HEAD]
    w = float(np.interp(s, ss, [h[1][0] * h[1][4] for h in HEAD]))
    b = float(np.interp(s, ss, [h[1][2] for h in HEAD]))
    p = head_at(s)
    return w, p[1] - 0.95 * b, p[2]


def head(m, level):
    rows = [HEAD[i] for i in (NEAR_HEAD if level == 0 else FAR_HEAD)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 5, 7, 8]

    def col(c, i, j):
        p = pick[min(j, k - j) if j else 0]
        s = ss[max(min(i, len(ss) - 1), 0)]
        if p >= 6:  # the palate, glowing in the gape
            return MOUTH
        return plates(c, PLATE if p <= 3 else mix(PLATE, PLATE_DARK, 0.3))

    skin(m, rings, col, start=head_at(-0.05) + np.array([0, 0.02, 0.0]),
         end=head_at(1.005) + np.array([0, -0.01, 0]), jitter=0.0, seed=2, organic=0.6 * ORGANIC)
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))

    # Eyes: glowing almonds under the brow ridge, turned well forward (the
    # sheet's front panel shows both), a low cone whose top faces are the lid.
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    n_lid = 8 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.60 - t * 0.75 + v * 0.10)
        c0 = head_at(EYE_S) + v * EYE_UP
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        o = unit(n * 0.55 + look * 0.45)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.042, y * 0.022 - 0.005 * max(0.0, x)))
        if level:
            inner = np.array([c + o * 0.004 + tt * x + vv * y for x, y in ring])
            skin(m, [inner], lambda *_: EYE, end=c + o * 0.008)
            continue
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.0)
        lv = float((ball - c) @ o)
        skin(m, [rim], lambda c_, i, j: PLATE_DARK if float((c_ - c) @ vv) > 0.012 else EYE, start=c - o * 0.03,
             end=c + o * (lv + 0.003))
    return t, u, v


JAW_BACK = np.array([0.0, 0.71, -0.63])
JAW_TIP = np.array([0.0, 0.675, -1.03])
JAW = [  # s: half-width, the lip above the axis, the underside below it
    (0.00, (0.125, 0.045, 0.075)),   # inside the cheek
    (0.30, (0.118, 0.036, 0.074)),   # the mouth's corner
    (0.70, (0.080, 0.028, 0.058)),
    (0.93, (0.058, 0.024, 0.042)),
]
FAR_JAW = (0, 2, 3)


def jaw_at(s):
    return JAW_BACK + (JAW_TIP - JAW_BACK) * s


def jaw_half(w, a, b, level=0):
    """The tongue's midline, the lip's inner edge, the lip, the jaw's side,
    its lower edge, the chin's underside."""
    pts = [(0, 0.35 * a), (0.78 * w, 0.92 * a), (w, a * 0.70), (0.98 * w, -0.35 * b), (0.66 * w, -0.88 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def jaw(m, level):
    rows = JAW if level == 0 else [JAW[i] for i in FAR_JAW]
    path = [jaw_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(jaw_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    k = len(rings[0])
    pick = list(range(6)) if level == 0 else [0, 2, 3, 5]

    def col(c, i, j):
        p = pick[min(j, k - j) if j else 0]
        if p <= 1:  # the inside of the mouth, glowing
            return MOUTH
        return plates(c, mix(PLATE, PLATE_DARK, 0.25))

    skin(m, rings, col, start=jaw_at(-0.04), end=jaw_at(1.0) + np.array([0.0, 0.01, 0.0]), jitter=0.0, seed=4,
         organic=0.5 * ORGANIC)


# Teeth: short dark fangs, the upper row hanging into the glowing gape, the
# lower standing up inside the upper lip. s along the head or the jaw, length.
UPPER_TEETH = [(0.58, 0.034), (0.76, 0.040), (0.92, 0.046)]
LOWER_TEETH = [(0.86, 0.036)]


def teeth(m, level):
    if level:
        return
    for side in (-1, 1):
        for s, ln in UPPER_TEETH:
            w, y, z = _upper_lip(s)
            base = np.array([side * (w - 0.010), y + 0.010, z])
            r = 0.010 + 0.12 * ln
            ring = [base + np.array([side * r * 0.4, 0.0, -r]), base + np.array([side * r * 0.4, 0.0, r]),
                    base + np.array([-side * r * 0.6, 0.0, 0.0])]
            tip = base + np.array([0.0, -ln - 0.010, -0.006])
            skin(m, [np.array(ring)], lambda *_: TOOTH, start=base + UP * 0.015, end=tip)
        for s, ln in LOWER_TEETH:
            p = jaw_at(s)
            h = float(np.interp(s, [j[0] for j in JAW], [j[1][0] for j in JAW]))
            a = float(np.interp(s, [j[0] for j in JAW], [j[1][1] for j in JAW]))
            base = np.array([side * (0.85 * h), p[1] + 0.75 * a, p[2]])
            r = 0.009 + 0.12 * ln
            ring = [base + np.array([side * r * 0.5, 0.0, r]), base + np.array([side * r * 0.5, 0.0, -r]),
                    base + np.array([-side * r * 0.5, 0.0, 0.0])]
            tip = base + np.array([0.0, ln + 0.008, -0.006])
            skin(m, [np.array(ring)], lambda *_: TOOTH, start=base - UP * 0.015, end=tip)


# ------------------------------------------------------------------ horns and spikes
# Horns: from inside the skull up, then swept back and a little out (the
# side panel's tip at z -0.40, 1.22 m up; the front's 0.22 m out).
HORN_PTS = [(0.075, 0.91, -0.69), (0.100, 1.01, -0.665), (0.145, 1.11, -0.59), (0.185, 1.175, -0.50),
            (0.212, 1.21, -0.42)]


def horns(m, level):
    for side in (-1, 1):
        pts = [np.array([x * side, y, z]) for x, y, z in HORN_PTS]
        if level:
            pts = [pts[0], pts[2], pts[4]]
        else:
            pts = [pts[0], pts[1], pts[2], pts[4]]
        horn(m, pts, 0.072, 0.016, 5 if level == 0 else 4, 0.05, HORN, tip_from=0.4, mid_col=HORN,
             tip_col=HORN_TIP)


def spike(m, base, tip, r, sides=4, glow_base=False, sink=0.03):
    """A faceted cone from inside the surface at `base` to `tip`."""
    d = unit(tip - base)
    fr = transport([base - d * sink, base + d * 0.01])
    t, u, v = fr[0]
    ring = place(base - d * sink, u, v, poly(sides, r, r, 0.4))
    L = float(np.linalg.norm(tip - base))

    def col(c, *_):
        f = float((c - base) @ d) / L
        if glow_base and f < 0.30:
            return SPIKE_BASE
        return mix(HORN, HORN_TIP, smooth(0.3, 0.9, f))

    skin(m, [ring], col, start=base - d * (sink + r * 0.3), end=tip)


# Cheek and brow spikes: (base, tip), right side; mirrored.
FACE_SPIKES = [
    ((0.140, 0.82, -0.70), (0.265, 0.88, -0.55), 0.032),   # the upper cheek, swept back
    ((0.125, 0.71, -0.70), (0.235, 0.67, -0.56), 0.026),   # the jaw's angle
    ((0.110, 0.95, -0.80), (0.165, 1.03, -0.70), 0.022),   # over the eye
]


def face_spikes(m, level):
    for side in (-1, 1):
        for b, t, r in (FACE_SPIKES if level == 0 else FACE_SPIKES[:2]):
            spike(m, np.array(b) * [side, 1, 1], np.array(t) * [side, 1, 1], r, sides=4 if level == 0 else 3)


SHOULDER_SPIKE = ((0.29, 0.76, -0.14), (0.40, 1.00, 0.02), 0.045)


def shoulder_spikes(m, level):
    b, t, r = SHOULDER_SPIKE
    for side in (-1, 1):
        spike(m, np.array(b) * [side, 1, 1], np.array(t) * [side, 1, 1], r, sides=5 if level == 0 else 4,
              glow_base=True)


def back_top(z):
    """The back's height on the midline along z: neck crest, body and tail."""
    zs = [-0.62, -0.50, -0.40, -0.28] + [r[0] for r in BODY[2:]] + [r[0] for r in TAIL[2:]]
    ys = [0.91, 0.92, 0.92, 0.91] + [r[1] for r in BODY[2:]] + [r[1] + r[2] for r in TAIL[2:]]
    return float(np.interp(z, zs, ys))


# The back's plate-spikes: z, height, length along the back, lean back
# (radians), bone. Tallest over the shoulders, as the sheet paints them.
BACK_SPIKES = [
    (-0.58, 0.08, 0.09, 0.55, "neck"), (-0.47, 0.11, 0.10, 0.55, "neck"),
    (-0.35, 0.15, 0.12, 0.50, "body"), (-0.21, 0.18, 0.13, 0.50, "body"), (-0.07, 0.19, 0.13, 0.50, "body"),
    (0.07, 0.18, 0.13, 0.50, "body"), (0.21, 0.16, 0.12, 0.50, "body"), (0.35, 0.14, 0.12, 0.55, "body"),
    (0.49, 0.13, 0.11, 0.60, "body"), (0.63, 0.12, 0.11, 0.65, "body"), (0.76, 0.10, 0.10, 0.70, "tail_1"),
    (0.92, 0.085, 0.10, 0.75, "tail_1"), (1.09, 0.07, 0.09, 0.80, "tail_1"), (1.26, 0.055, 0.08, 0.90, "tail_2"),
]
FAR_SPIKES = (1, 3, 5, 7, 9, 11, 12)


def plate_spike(m, z, h, L, lean, level):
    """A lens-section plate standing on the spine, leaning back: one rim ring
    capped by a point each side of its middle. Its base glows."""
    L = max(L, 0.85 * h + 0.05)  # broad plates, as the sheet paints them
    y0 = back_top(z)
    sl = (back_top(z + 0.02) - back_top(z - 0.02)) / 0.04  # the back's slope here
    up = unit(np.array([0.0, 1.0, -sl]))
    fwd = unit(np.array([0.0, sl, 1.0]))  # along the back, toward the tail
    base = np.array([0.0, y0, z])
    tip = base + up * h + fwd * h * math.tan(lean)
    rim = [base - fwd * L * 0.5 - up * 0.04, base + (tip - base) * 0.50 - fwd * L * 0.15, tip,
           base + (tip - base) * 0.40 + fwd * L * 0.22, base + fwd * L * 0.5 - up * 0.04]
    if level:
        rim = [rim[0], rim[2], rim[4]]
    rim = np.array(rim)
    mid = rim.mean(0)
    th = 0.012 + 0.03 * h
    gl = base + up * 0.04

    def col(c, *_):
        return SPIKE_BASE if float((c - gl) @ up) < 0.0 else mix(HORN, HORN_TIP, 0.4)

    tmp = Model()
    skin(tmp, [rim], col, start=mid - X * th, end=mid + X * th)
    V, T, C = tmp.arrays()
    m.add(V, T, list(C))


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: from the shoulder or
# hip inside the body down to the sole. The far legs stride (leg()).

FORE = [
    (0.21, -0.17, 0.84, 0.09, 0.12, 0.12),    # inside the shoulder
    (0.29, -0.15, 0.64, 0.12, 0.17, 0.16),    # the shoulder mass, standing out from the chest (the front panel)
    (0.32, -0.11, 0.46, 0.11, 0.14, 0.14),    # the elbow
    (0.34, -0.22, 0.17, 0.075, 0.08, 0.08),   # the wrist, ahead of the elbow: the sheet's fore legs reach forward
    (0.35, -0.27, 0.07, 0.090, 0.12, 0.08),   # the heavy paw
    (0.35, -0.28, 0.0, 0.095, 0.14, 0.08),
]

HIND = [
    (0.18, 0.52, 0.84, 0.10, 0.14, 0.14),     # the hip inside the body
    (0.26, 0.55, 0.62, 0.13, 0.19, 0.17),     # the haunch
    (0.29, 0.50, 0.44, 0.11, 0.14, 0.12),     # above the knee
    (0.30, 0.48, 0.34, 0.09, 0.10, 0.10),     # the knee
    (0.31, 0.68, 0.22, 0.075, 0.08, 0.08),    # the shin back to the hock
    (0.33, 0.67, 0.05, 0.090, 0.12, 0.08),    # the foot
    (0.33, 0.66, 0.0, 0.095, 0.15, 0.08),
]
LEG_SEAM = 1   # the seam's two rings go between these rows: under the shoulder or haunch mass
FAR_FORE = (0, 1, 2, 3, 5)
FAR_HIND = (0, 1, 2, 3, 4, 6)
LEG_SIDES = 6
THICK = 1.15


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    rows = rows if level == 0 else [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # the far legs (side 1) stride as painted: the fore forward, the hind back
    stride, top = ((0.0, 1.0) if side < 0 else (-0.20, 0.80)) if fore else ((0.0, 1.0) if side < 0 else (-0.10, 0.80))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = LEG_SIDES if level == 0 else 5
    rings = []
    for i, (p, (t, u, v), (x, z, y, w, f, b)) in enumerate(zip(path, path_frames(path, flip_up=False), rows)):
        pts = []
        if y < 0.75:  # the sheet's legs are heavy
            w, f, b = w * THICK, f * THICK, b * THICK
        for q in range(sides):
            ang = 2 * math.pi * q / sides + 0.3
            ca, sa = math.cos(ang), math.sin(ang)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))

    rings = slide_rings(rings, 0.8 * ORGANIC, 3.0 + (0 if fore else 10))
    if level == 0:
        a, b = rings[LEG_SEAM], rings[LEG_SEAM + 1]
        L = float(np.linalg.norm(b.mean(0) - a.mean(0)))
        t = 0.5 * SEAM_W * 1.2 / L
        rings = rings[:LEG_SEAM + 1] + [a + (b - a) * (0.5 - t), a + (b - a) * (0.5 + t)] + rings[LEG_SEAM + 1:]

    def col(c, i, j):
        if c[1] < 0.10:
            return plates(c, FOOT)
        if level == 0 and i == LEG_SEAM + 1:
            return SEAM
        return plates(c, mix(UNDER, PLATE, 0.6 + 0.4 * smooth(0.2, 0.6, abs(c[0]) - 0.15)))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat")
    # three heavy claws along the front of the paw, curving down to the ground
    foot = path[-1]
    reach = rows[-1][4]
    for k in ((-1, 0, 1) if level == 0 else (0,)):
        b = foot + np.array([k * 0.062 * side, 0.035, -reach * 0.80 + 0.02 * abs(k)])
        tip = b + np.array([k * 0.025 * side, -0.035, -0.075])
        spike(m, b, tip, 0.018, sides=3, sink=0.02)


# ------------------------------------------------------------------ tail

TAIL = [  # z, centre height, half-height, half-width: from inside the rump to the spade
    (0.72, 0.61, 0.15, 0.17),
    (0.82, 0.58, 0.12, 0.14),
    (0.95, 0.51, 0.10, 0.12),
    (1.08, 0.43, 0.085, 0.10),
    (1.21, 0.37, 0.072, 0.082),
    (1.33, 0.34, 0.060, 0.066),
    (1.45, 0.35, 0.050, 0.055),
]
NEAR_TAIL = (0, 1, 2, 3, 4, 6)
FAR_TAIL = (0, 2, 4, 6)
def tail_half(a, w):
    return [(0.0, a), (0.70 * w, 0.80 * a), (w, 0.10 * a), (0.75 * w, -0.70 * a), (0.0, -a)]


def tail(m, level):
    rows = [TAIL[i] for i in (NEAR_TAIL if level == 0 else FAR_TAIL)]
    rings = [np.array([(x, c + y, z) for x, y in full_ring(tail_half(a, w))]) for z, c, a, w in rows]
    rings = slide_rings(rings, ORGANIC, 5.0)
    seam = []
    if level == 0:
        rings, seam = seamed(rings, 5, [(1, SEAM_W * 0.8)])  # along the tail's side, under its plates
    k = len(rings[0])

    def col(c, i, j):
        if level == 0 and side_j(j, k) == seam[0] and c[2] > 0.78:
            return SEAM
        return plates(c, mix(UNDER, PLATE, 0.7))

    skin(m, rings, col, start="flat", end=(0, 0.36, 1.50))


# The flame spade: a lens of tongues round a glowing heart, the tongues swept
# back and up. z along the tail, its rings' tongue radii.
SPADE_Z = [1.42, 1.50, 1.58, 1.67]
SPADE_TIP = np.array([0.0, 0.56, 1.78])


def spade_centre(z):
    return np.array([0.0, float(np.interp(z, [1.42, 1.78], [0.36, 0.50])), z])


def spade(m, level):
    rings = []
    zs = SPADE_Z if level == 0 else [SPADE_Z[0], SPADE_Z[2]]
    for i, z in enumerate(zs):
        c = spade_centre(z)
        big = [0.05, 0.12, 0.12, 0.08][SPADE_Z.index(z)]
        pts = []
        n = 8
        for q in range(n):
            ang = 2 * math.pi * q / n + math.pi / 2
            ca, sa = math.cos(ang), math.sin(ang)
            r = big * (1.0 if q % 2 == 0 else 0.45)
            # a flat spade: deeper than wide, tongues swept back
            pts.append(c + np.array([ca * r * 0.80, sa * r, 0.05 * (q % 2 == 0) * (i > 0)]))
        rings.append(np.array(pts))

    def col(c, i, j):
        f = (c[2] - SPADE_Z[0]) / (SPADE_TIP[2] - SPADE_Z[0])
        if f < 0.12:
            return SEAM
        return LAVA_HOT if (j % 2 == 0 and f > 0.4) else LAVA

    skin(m, rings, col, start=spade_centre(1.36), end=SPADE_TIP)


# ------------------------------------------------------------------ rig

def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 0.80, -0.35])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.40, -0.66, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


# Feeding at a kill: the neck joint low at the chest's front swings the head
# down ahead of the fore paws; the head lifts a little on the neck.
FEED = {"feed_head": -0.35, "feed_crouch": 0.05}

RANGES = {}
TAGS = []
JOINTS = {}

# The game's rig (library/creatures/ember_drake.json): bone, parent, joint in
# metres, blend. The lower leg bones start at the elbow and the knee, as the
# bear's; the tail is two bones, the second carrying the spade.
BONES = [
    ("body", None, (0.0, 0.66, 0.15), 0.0),
    ("neck", "body", (0.0, 0.68, -0.36), 0.25),
    ("head", "neck", (0.0, 0.82, -0.62), 0.10),
    ("leg_fl", "body", (-0.24, 0.78, -0.16), 0.16),
    ("leg_fl_low", "leg_fl", (-0.32, 0.44, -0.11), 0.08),
    ("leg_fr", "body", (0.24, 0.78, -0.16), 0.16),
    ("leg_fr_low", "leg_fr", (0.32, 0.44, -0.11), 0.08),
    ("leg_hl", "body", (-0.22, 0.80, 0.53), 0.16),
    ("leg_hl_low", "leg_hl", (-0.30, 0.38, 0.49), 0.08),
    ("leg_hr", "body", (0.22, 0.80, 0.53), 0.16),
    ("leg_hr_low", "leg_hr", (0.30, 0.38, 0.49), 0.08),
    ("tail_1", "body", (0.0, 0.62, 0.80), 0.15),
    ("tail_2", "tail_1", (0.0, 0.38, 1.22), 0.12),
]


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "neck+head", neck, ()), ("head", "head", head, ()), ("jaw", "head", jaw, ()),
              ("teeth", "head", teeth, ()), ("horns", "head:rigid", horns, ()), ("face_spikes", "head:rigid", face_spikes, ())]
    marks += [("fore_l", "leg_fl+leg_fl_low", leg, (-1, True, rest)), ("fore_r", "leg_fr+leg_fr_low", leg, (1, True, rest)),
              ("hind_l", "leg_hl+leg_hl_low", leg, (-1, False, rest)), ("hind_r", "leg_hr+leg_hr_low", leg, (1, False, rest)),
              ("shoulder_spikes", "body:rigid", shoulder_spikes, ()),
              ("tail", "tail_1+tail_2", tail, ()), ("spade", "tail_2:rigid", spade, ())]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    a = m.nv
    picks = range(len(BACK_SPIKES)) if level == 0 else FAR_SPIKES
    for i in picks:
        z, h, L, lean, bone = BACK_SPIKES[i]
        m.tag = bone + ":rigid"
        plate_spike(m, z, h, L, lean, level)
    RANGES["spikes"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["face_spikes"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        for k, (a, b) in RANGES.items():
            pass
