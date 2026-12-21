"""Ankylosaurus, traced from refs/ankylosaurus_sheet.jpg (the user's four-view sheet).

Started from the stegosaurus (stegosaurus.py: body, legs, eye socket) with the
triceratops's beak and horns (triceratops.py). Traced from the side panel at
6.9 m from the beak to the club's tip (the voxel ankylosaurus's length), then
built at SCALE 0.80: the sheet's animal is much taller for its length than the
voxel one (2.9 m to the spike tips at 6.9 m long, against the voxel's 1.73 m),
so no one scale matches both; 0.80 splits the difference (5.5 m long, 2.3 m
to the spike tips, 2.2 m at the back).

Widths from the front panel (at the side panel's scale) and the top panel's
valleys between the spikes. A low, wide armoured body as deep as it is wide,
a short neck, a broad flat head with two horns at each back corner and a
beak, a stiff tail ending in a faceted club.

The osteoderms are open pyramids seated on the skin with `surface_hit`: a
diamond of four base points sunk into the hide and an apex, four triangles
each (three on the tail). The base is never seen, so it has no cap.

The game's rig (library/creatures/ankylosaurus.json): body, neck, head,
tail_1, tail_2 and two-bone legs; no hips bone, so the body skin is `body`.
Cut with `--bg sat` (the sheet's backdrop is grey, the animal saturated).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "ankylosaurus"
TITLE = "Ankylosaurus"
GAME_CREATURE = "ankylosaurus"
SCALE = 0.80
HEAD_FOCUS = (0.0, 1.85 * SCALE, -2.35 * SCALE)  # after SCALE
REFS = {
    "side": dict(image="refs/ankylosaurus_sheet.jpg", crop=(1040, 190, 1930, 590), nose_px=25, rump_px=872,
                 ground_px=379, nose_z=-2.9, length=6.9, bg="sat"),
    "top": dict(image="refs/ankylosaurus_sheet.jpg", crop=(140, 670, 970, 1020), nose_px=16, rump_px=811,
                mid_px=184, nose_z=-2.9, length=6.9, bg="sat"),
}
ORGANIC = 1.0


# From the sheet's side panel (medians over patches): a warm tan hide, an
# olive-brown armour over the back in bands, pale bone studs and spikes.
HIDE = rgb(176, 134, 88)
HIDE_TOP = rgb(140, 104, 70)   # the armour over the back
CREASE = rgb(112, 84, 58)      # the dark lines between the armour bands
BELLY = rgb(196, 166, 120)
FACE = rgb(186, 140, 88)
FACE_TOP = rgb(156, 118, 80)   # the scutes on the skull
BROW = rgb(110, 82, 60)        # the dark band from the nostril back over the eye
JAW = rgb(198, 162, 112)
BEAK = rgb(124, 104, 80)
BEAK_TIP = rgb(84, 70, 56)
MOUTH = rgb(86, 62, 46)
STUD = rgb(222, 204, 164)      # bone, lit
STUD_DARK = rgb(160, 136, 100)
HORN = rgb(226, 210, 172)
HORN_BASE = rgb(170, 146, 108)
CLUB = rgb(214, 192, 148)
CLUB_DARK = rgb(170, 146, 108)
CLAW = rgb(214, 196, 160)
LEG = rgb(184, 138, 90)
LID = rgb(92, 64, 44)
EYE = rgb(16, 12, 10)
ACCENTS = [LID, EYE, MOUTH, BEAK_TIP]


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the back under the studs (the side panel's valleys)
    (-1.75, 2.08, 1.32, 0.58, 0.55),  # chest front, inside the neck
    (-1.45, 2.22, 1.12, 0.86, 0.50),
    (-1.05, 2.42, 0.98, 1.00, 0.50),  # over the shoulders
    (-0.60, 2.64, 0.90, 1.07, 0.50),
    (-0.15, 2.73, 0.86, 1.09, 0.52),
    (0.30, 2.75, 0.85, 1.09, 0.52),
    (0.75, 2.68, 0.92, 1.04, 0.50),   # the haunch
    (1.15, 2.50, 1.08, 0.88, 0.50),
    (1.50, 2.27, 1.22, 0.64, 0.55),   # into the tail
]
FAR_BODY = (0, 2, 4, 6, 7, 8)


def section(top, bot, w, keel, level):
    """A broad armoured back (the front panel is wide high up), widest a
    little above the middle, the belly a blunt keel."""
    d = top - bot
    pts = [(0, top), (0.62 * w, top - 0.05 * d), (0.93 * w, top - 0.21 * d), (w, top - 0.45 * d),
           (0.93 * w, top - 0.68 * d), (keel * w, top - 0.91 * d), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 6)]


BAND = 0.44  # the armour bands across the back, as the top panel paints them


def armour(c, base):
    """Alternate bands a shade apart over the back and flanks, a dark crease
    at each band's front."""
    if c[1] < 1.75:
        return base
    f = (c[2] + 10.0) / BAND
    k = int(math.floor(f))
    col = mix(base, CREASE, 0.10 if k % 2 else 0.0)
    return mix(col, CREASE, 0.45 * smooth(0.16, 0.0, f - k) * smooth(1.75, 2.05, c[1]))


def body_colour(c, *_):
    y = c[1] - 0.35 * max(0.0, c[2] - 1.3)  # the tail runs lower: its belly line too
    col = mix(BELLY, HIDE, smooth(1.05, 1.55, y))
    col = mix(col, HIDE_TOP, smooth(1.72, 1.95, y))
    return armour(c, col)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.75, -1.85), end=(0, 1.80, 1.62), jitter=0.007 if level == 0 else 0.0,
         organic=ORGANIC)


TAIL = [  # z, top, bottom, half-width: from inside the rump to inside the club
    (1.35, 2.38, 1.18, 0.74),
    (1.85, 2.07, 1.22, 0.42),
    (2.30, 1.81, 1.20, 0.29),
    (2.75, 1.62, 1.22, 0.19),
    (3.15, 1.52, 1.25, 0.15),
]
TAIL_TIP = (0.0, 1.42, 3.45)  # inside the club


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 1, 3, 4)]
    rings = []
    for z, top, bot, w in rows:
        d = top - bot
        pts = [(0, top), (0.75 * w, top - 0.15 * d), (w, top - 0.50 * d), (0.70 * w, top - 0.88 * d), (0, bot)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(pts)]))
    skin(m, rings, body_colour, start="flat", end=TAIL_TIP, jitter=0.0, seed=5, organic=ORGANIC)


CLUB_RINGS = [  # z, half-width, half-height about y 1.44: the club, a faceted knob
    (3.12, 0.16, 0.13),
    (3.32, 0.36, 0.23),
    (3.58, 0.42, 0.27),
    (3.82, 0.33, 0.21),
]
CLUB_Y = 1.44
CLUB_TIP = (0.0, 1.45, 4.00)


def club(m, level):
    rows = CLUB_RINGS if level == 0 else [CLUB_RINGS[i] for i in (0, 2, 3)]
    rings = []
    for z, w, h in rows:
        pts = [(0, h), (0.72 * w, 0.70 * h), (w, 0.0), (0.72 * w, -0.70 * h), (0, -h)]
        rings.append(np.array([(x, CLUB_Y + y, z) for x, y in full_ring(pts)]))

    def col(c, i, j):
        lit = smooth(CLUB_Y - 0.2, CLUB_Y + 0.25, c[1])
        return mix(mix(CLUB_DARK, CLUB, 0.4 + 0.6 * lit), CLUB_DARK, 0.5 * smooth(3.25, 3.0, c[2]))

    skin(m, rings, col, start="flat", end=CLUB_TIP)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the chest into the back of the head
    (-1.40, 2.22, 1.14, 0.62),
    (-1.62, 2.14, 1.24, 0.50),
    (-1.80, 2.09, 1.30, 0.43),
    (-1.96, 2.05, 1.36, 0.38),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.70, a * 0.80), (w, a * 0.10), (w * 0.92, -b * 0.45), (w * 0.55, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rows = NECK if level == 0 else [NECK[i] for i in (0, 2, 3)]
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))
    skin(m, rings, lambda c, *_: armour(c, mix(BELLY, HIDE_TOP, smooth(1.50, 1.95, c[1]))), start="flat",
         end=(0, 1.72, -2.02), jitter=0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.75, -1.85])
HEAD_NOSE = np.array([0.0, 1.56, -2.88])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (0.60 * w, 0.98 * a), (brow * w, 0.78 * a), (w, 0.20 * a), (0.99 * w, -0.30 * b),
           (jaw * w, -0.64 * b), (0.72 * jaw * w, -0.90 * b), (0.30 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw. A broad, flat-topped skull,
    # widest at the back corners, tapering to the beak
    (0.00, (0.40, 0.38, 0.40, 0.94, 0.95)),  # inside the neck's end
    (0.16, (0.48, 0.42, 0.36, 0.95, 1.00)),
    (0.40, (0.47, 0.43, 0.30, 0.93, 1.00)),  # the eyes
    (0.58, (0.38, 0.39, 0.25, 0.91, 0.95)),
    (0.74, (0.28, 0.31, 0.19, 0.88, 0.88)),
    (0.86, (0.21, 0.22, 0.15, 0.86, 0.80)),  # inside the beak
]
FAR_HEAD = (0, 2, 3, 4, 5)


EYE_S = 0.42


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    pick = list(range(9)) if level == 0 else [0, 2, 3, 4, 6, 7, 8]

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        p = pick[min(j, k - j) if j else 0]
        if p == 5 and s >= 0.45:
            return mix(JAW, MOUTH, 0.6)  # the mouth line back from the beak
        if p >= 5:
            return JAW
        if p == 2 and 0.25 <= s:
            return mix(FACE, BROW, 0.75)  # the dark band over the eye
        return FACE_TOP if p <= 1 else FACE

    skin(m, rings, col, start=head_at(-0.05) + np.array([0, 0.03, 0.0]), end=head_at(0.93),
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: a small almond set deep under the brow, looking out and forward
    # (the front panel shows both).
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[0.40][1]
    n_lid = 6
    for side in (-1, 1):
        look = unit(u * side * 0.70 - t * 0.60 + v * 0.05)
        c0 = head_at(EYE_S) + v * (0.50 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 2.0, -u * side)
        o = unit(n * 0.5 + look * 0.5)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.30 * max(0.0, x)
            ring.append((x * 0.075, y * 0.048 - 0.008 * max(0.0, x)))
        big = [(x * 1.45, y * 1.45) for x, y in ring]
        outer, rim, ball = seat_eye(HV, HT, c, o, tt, vv, big, lift=0.010, sink=0.004, depth=0.0)
        level_ = float((ball - c) @ o)
        rim = np.array([r + o * (0.014 * max(0.0, float((r - c) @ vv)) / 0.048) for r in rim])
        inner = np.array([c + tt * x + vv * y + o * (level_ - 0.024) for x, y in ring])
        skin(m, [outer, rim, inner], lambda c_, i, j: mix(FACE, LID, 0.35) if i == 0 else LID)
        skin(m, [inner], lambda *_: EYE, end=c + o * (level_ - 0.016))
    return t, u, v


def beak_ring(w, h):
    """Half of a beak's section, top to keel."""
    return [(0.0, h), (0.62 * w, 0.82 * h), (w, 0.15 * h), (0.55 * w, -0.65 * h), (0.0, -h)]


def beak(m, level):
    """The upper beak, a short blunt hook at the snout's front, and the lower
    beak under it (the side and front panels: grey horn, 0.42 m across)."""
    path = [np.array(p) for p in ((0.0, 1.64, -2.56), (0.0, 1.63, -2.76), (0.0, 1.56, -2.88), (0.0, 1.45, -2.89))]
    sizes = [(0.22, 0.16), (0.19, 0.14), (0.13, 0.10), (0.07, 0.06)]
    if level:
        path, sizes = [path[i] for i in (0, 2, 3)], [sizes[i] for i in (0, 2, 3)]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: mix(BEAK, BEAK_TIP, 0.5 * smooth(n - 2.0, n - 0.5, i)), start="flat",
         end=np.array([0.0, 1.39, -2.84]))
    path = [np.array(p) for p in ((0.0, 1.46, -2.42), (0.0, 1.43, -2.62), (0.0, 1.44, -2.78))]
    sizes = [(0.20, 0.08), (0.16, 0.07), (0.08, 0.05)]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(beak_ring(w, h))) for p, (t, u, v), (w, h) in zip(path, fr, sizes)]
    skin(m, rings, lambda *_: mix(BEAK, JAW, 0.25), start="flat", end=np.array([0.0, 1.45, -2.83]))


# ------------------------------------------------------------------ horns, studs, spikes


def cone(m, base, tip, r, sides, col_base, col_tip):
    """A horn: a ring sunk into the head and a point."""
    b, t = np.array(base, float), np.array(tip, float)
    d = unit(t - b)
    pts = [b - d * 0.04, b + (t - b) * 0.30]
    fr = transport(np.array(pts))
    rings = [place(p, u, v, poly(sides, rr, rr, 0.0)) for p, (_, u, v), rr in zip(pts, fr, (r, r * 0.72))]
    skin(m, rings, lambda c, i, j: mix(col_base, col_tip, 0.5 * i + 0.3), start="flat", end=t)


HORNS = [  # base, tip, base radius: at the back corners of the skull (side and front panels)
    ((0.38, 2.06, -1.95), (0.64, 2.34, -1.72), 0.13),  # up, out and back
    ((0.42, 1.68, -2.00), (0.74, 1.54, -1.74), 0.11),  # the cheek horn: out, back and down
]


def horns(m, level):
    for base, tip, r in HORNS:
        for side in (-1, 1):
            s = np.array([side, 1.0, 1.0])
            cone(m, s * np.array(base), s * np.array(tip), r, 5 if level == 0 else 4, HORN_BASE, HORN)


def add_open(m, V, T, C):
    """Add an open shell wound as given (Model.add's volume test can't wind a
    shell with no base)."""
    V, T = np.asarray(V, float), np.asarray(T, int)
    m.V.append(V)
    m.T.append(T + m.nv)
    m.C.extend(C)
    m.tags.extend([m.tag] * len(V))
    m.nv += len(V)


def stud(m, c, n, length, width, height, lean=np.zeros(3), sides=4, seed=0):
    """An osteoderm: an open pyramid whose base is sunk 2 cm into the hide at
    c (n the hide's normal), long along the body, its apex `height` out along
    n and `lean` (spikes lean back and down)."""
    n = unit(n)
    t = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])
    b = np.cross(n, t)
    base = c - n * 0.02
    if sides == 4:
        ring = [base + t * length / 2, base + b * width / 2, base - t * length / 2, base - b * width / 2]
    else:
        ring = [base + t * length / 2, base - t * length / 2 + b * width / 2, base - t * length / 2 - b * width / 2]
        ring = [ring[0], ring[1], ring[2]] if np.cross(ring[1] - ring[0], ring[2] - ring[0]) @ n > 0 else \
            [ring[0], ring[2], ring[1]]
    apex = c + n * height + lean
    V = ring + [apex]
    k = len(ring)
    T = [(q, (q + 1) % k, k) for q in range(k)]
    tone = 0.5 + 0.5 * math.sin(seed * 2.3 + 0.7)
    C = []
    for q in range(k):
        fn = unit(np.cross(V[(q + 1) % k] - V[q], apex - V[q]))
        lit = 0.5 + 0.5 * fn[1]
        C.append(mix(STUD_DARK, STUD, min(1.0, 0.25 + 0.75 * lit + 0.1 * tone)))
    add_open(m, V, T, C)


def cast(HV, HT, p, d):
    c, n = surface_hit(HV, HT, np.array(p, float), unit(np.array(d, float)))
    return c, n


# z, x of the ridge spikes either side of the spine (the side panel's crest and
# the front panel's two rows), height, length
RIDGE = [(-1.15, 0.36, 0.16, 0.30), (-0.70, 0.40, 0.19, 0.34), (-0.25, 0.42, 0.20, 0.36), (0.22, 0.42, 0.20, 0.36),
         (0.68, 0.40, 0.18, 0.34), (1.12, 0.36, 0.16, 0.30)]
# z, y of the diamond studs along the upper flank (two rows, staggered)
FLANK_STUDS = [(-0.85, 2.40), (-0.05, 2.55), (0.72, 2.45), (-0.45, 2.10), (0.32, 2.15), (1.08, 2.05)]
# z, y, length: the big flank spikes along the armour's lower edge, out, down and back
SPIKES = [(-1.30, 1.80, 0.36), (-0.85, 1.80, 0.40), (-0.40, 1.80, 0.40), (0.05, 1.82, 0.38), (0.50, 1.84, 0.34),
          (0.95, 1.86, 0.28)]
# z, length: small spikes out of the tail's sides
TAIL_SPIKES = [(1.70, 0.18), (2.10, 0.16), (2.50, 0.14), (2.88, 0.12)]


def bone_at(z):
    if z >= BONES_Z["tail_2"]:
        return "tail_2"
    if z >= BONES_Z["tail_1"]:
        return "tail_1"
    return "body"


def armour_studs(m, level, BV, BT, TV, TT):
    """All the osteoderms, each rigid to the bone under it."""
    s4 = 4 if level == 0 else 3
    q = 0
    for z, x, h, ln in RIDGE:
        for side in (-1, 1):
            c, n = cast(BV, BT, (side * x, 4.0, z), (0, -1, 0))
            if c is None:
                continue
            m.tag = bone_at(z) + ":rigid"
            stud(m, c, n * 0.4 + UP * 0.6, ln, ln * 0.70, h, lean=np.array([0, 0, 0.06]), sides=s4, seed=q)
            q += 1
    for z, y in FLANK_STUDS:
        for side in (-1, 1):
            c, n = cast(BV, BT, (side * 3.0, y, z), (-side, 0, 0))
            if c is None:
                continue
            m.tag = bone_at(z) + ":rigid"
            stud(m, c, n, 0.30, 0.20, 0.10, sides=s4, seed=q)
            q += 1
    for z, y, ln in SPIKES:
        for side in (-1, 1):
            c, n = cast(BV, BT, (side * 3.0, y, z), (-side, 0, 0))
            if c is None:
                continue
            m.tag = bone_at(z) + ":rigid"
            out = unit(np.array([side * 1.0, 0.0, 0.0]) * 0.5 + unit(n) * 0.5)
            stud(m, c, out, 0.30, 0.18, ln * 0.80, lean=np.array([0, -0.12, 0.24]) * ln / 0.4, sides=s4, seed=q)
            q += 1
    for z, ln in TAIL_SPIKES:
        y = float(np.interp(z, [r[0] for r in TAIL], [(r[1] + r[2]) / 2 for r in TAIL]))
        for side in (-1, 1):
            c, n = cast(TV, TT, (side * 3.0, y + 0.05, z), (-side, 0, 0))
            if c is None:
                continue
            m.tag = bone_at(z) + ":rigid"
            stud(m, c, n, 0.18, 0.12, ln, lean=np.array([0, 0.0, 0.08]), sides=3, seed=q)
            q += 1


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach. The near legs, as
# painted; the far ones step forward (leg()).


FORE = [
    (0.60, -0.80, 1.75, 0.30, 0.42, 0.42),  # inside the shoulder
    (0.80, -0.76, 1.35, 0.33, 0.44, 0.40),  # shoulder mass
    (0.88, -0.72, 0.95, 0.30, 0.36, 0.34),  # elbow
    (0.90, -0.78, 0.55, 0.27, 0.31, 0.29),  # forearm
    (0.90, -0.86, 0.22, 0.25, 0.27, 0.26),  # wrist
    (0.90, -0.92, 0.08, 0.29, 0.40, 0.26),  # foot
    (0.90, -0.94, 0.0, 0.30, 0.43, 0.26),   # sole
]
FAR_FORE = (0, 1, 2, 3, 5, 6)


HIND = [
    (0.58, 0.95, 1.85, 0.34, 0.52, 0.52),  # inside the hip
    (0.82, 0.98, 1.40, 0.38, 0.52, 0.46),  # haunch
    (0.90, 1.08, 1.00, 0.33, 0.40, 0.36),  # thigh
    (0.95, 1.18, 0.72, 0.28, 0.30, 0.28),  # knee
    (0.98, 1.34, 0.32, 0.24, 0.24, 0.24),  # ankle
    (0.98, 1.28, 0.08, 0.28, 0.34, 0.28),  # foot
    (0.98, 1.28, 0.0, 0.29, 0.36, 0.28),   # sole
]
FAR_HIND = (0, 1, 2, 3, 5, 6)


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in (FAR_FORE if fore else FAR_HIND)]
    # side -1 is the near side in the side view; the far legs stand ahead, as painted
    stride, top = ((0.0, 1.8) if side < 0 else (-0.15, 1.8)) if fore else ((0.0, 1.9) if side < 0 else (-0.40, 1.9))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:  # the sole flat on the ground
            rings.append(np.array([p + u * xx + np.array([0, 0, 1.0]) * yy for xx, yy in pts]))
        else:
            rings.append(place(p, u, v, pts))
    n = len(rows)

    def col(c, i, j):
        if i >= n - 2:  # the toes, pale claws painted at the front
            return CLAW if c[2] < path[-1][2] - 0.22 else mix(LEG, CLAW, 0.25)
        return mix(LEG, body_colour(np.array([c[0], max(c[1], 1.2), c[2]])), smooth(1.1, 1.6, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.08, end="flat", jitter=0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head about the base of the neck, the neck by a share that
    grows toward the head."""
    pivot = np.array([0.0, 1.8, -1.4])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-1.4, -2.0, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# Grazing (motors.rs graze) drops the neck 1.3 rad and the head more. The
# neck joint sits low in the chest so the short neck swings the head down
# ahead of the fore feet; feed_head lifts the face back toward vertical.
FEED = {"feed_head": -0.55, "feed_crouch": 0.04}

BONES_Z = {"tail_1": 1.45, "tail_2": 2.55}

BONES = [
    ("body", None, (0.0, 1.90, 0.0), 0.0),
    ("neck", "body", (0.0, 1.45, -1.35), 0.35),
    ("head", "neck", (0.0, 1.76, -1.88), 0.12),
    ("tail_1", "body", (0.0, 1.95, BONES_Z["tail_1"]), 0.35),
    ("tail_2", "tail_1", (0.0, 1.55, BONES_Z["tail_2"]), 0.30),
    ("leg_fl", "body", (-0.80, 1.40, -0.78), 0.30),
    ("leg_fl_low", "leg_fl", (-0.88, 0.80, -0.74), 0.15),
    ("leg_fr", "body", (0.80, 1.40, -0.78), 0.30),
    ("leg_fr_low", "leg_fr", (0.88, 0.80, -0.74), 0.15),
    ("leg_hl", "body", (-0.82, 1.45, 0.98), 0.30),
    ("leg_hl_low", "leg_hl", (-0.95, 0.75, 1.16), 0.15),
    ("leg_hr", "body", (0.82, 1.45, 0.98), 0.30),
    ("leg_hr_low", "leg_hr", (0.95, 0.75, 1.16), 0.15),
]
BONES = [(b, p, j, bl * SCALE) for b, p, j, bl in BONES]  # blends in game metres (export.py)


def build(level=0, head_turn=0.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ()), ("tail", "tail_1+tail_2", tail, ()),
             ("neck", "neck+head", neck, ()), ("head", "head", head, ()),
             ("beak_horns", "head:rigid", lambda m_, lv: (beak(m_, lv), horns(m_, lv)), ())]
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        marks += [(f"fore_{s}", f"leg_f{s}+leg_f{s}_low", leg, (side, True, rest)),
                  (f"hind_{s}", f"leg_h{s}+leg_h{s}_low", leg, (side, False, rest))]
    meshes = {}
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
        if name in ("body", "tail"):
            meshes[name] = (m.V[-1], m.T[-1] - (m.nv - len(m.V[-1])))
    a = m.nv
    m.tag = "tail_2:rigid"
    club(m, level)
    RANGES["club"] = (a, m.nv)
    a = m.nv
    armour_studs(m, level, *meshes["body"], *meshes["tail"])
    RANGES["studs"] = (a, m.nv)
    V, T, C = m.arrays()
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][0], RANGES["beak_horns"][1], head_turn)
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
        import collections
        cnt = collections.Counter()
        Tn = np.asarray(T)
        for name, (a, b) in RANGES.items():
            cnt[name] = int(((Tn[:, 0] >= a) & (Tn[:, 0] < b)).sum())
        print(dict(cnt))
