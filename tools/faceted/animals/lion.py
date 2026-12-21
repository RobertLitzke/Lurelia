"""Male lion, traced from refs/lion_sheet.jpg (the user's four-view sheet).

Started from the coyote (coyote.py): the same tables (body rings, neck
slices, head rows, traced leg tables), traced from the side and top panels
at 2.2 m nose to rump. A cat: a short broad head with a deep muzzle, thick
legs on big round paws, a long tail with a dark tuft. The mane is the neck's
skin, a big shaggy shell from the shoulders forward that frames the face,
golden in front and dark brown down the chest; its front slices narrow to a
forelock over the brow and a beard under the chin, so the face shows between.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "lion"
TITLE = "Lion"
GAME_CREATURE = "lion"  # the library creature compare.py sets it against
# Traced at a real lion's size (2.2 m nose to rump, 1.25 m at the back). The
# game's voxel lion is 1.07 m at the back; the user asked for slightly larger:
# 1.15 m at the back, 2.0 m nose to rump.
SCALE = 0.92
HEAD_FOCUS = tuple(np.array([0.0, 1.30, -1.05]) * SCALE)  # where views.py and compare.py aim their head shots (after SCALE)
ORGANIC = 1.0
REFS = {
    "side": dict(image="refs/lion_sheet.jpg", crop=(1080, 70, 1860, 580), nose_px=21, rump_px=656,
                 ground_px=500, nose_z=-1.30, length=2.2, floor_cut=478, bg="rows"),
    "top": dict(image="refs/lion_sheet.jpg", crop=(140, 700, 1000, 1010), nose_px=18, rump_px=668,
                mid_px=153, nose_z=-1.30, length=2.2, bg="rows"),
}


COAT = rgb(206, 164, 104)       # tawny sides
COAT_TOP = rgb(196, 152, 94)    # the back, a little darker
BELLY = rgb(224, 196, 146)      # under the belly and inside the legs
PAW = rgb(222, 194, 146)
MANE_GOLD = rgb(198, 138, 64)   # the mane round the face and over the crown
MANE_MID = rgb(150, 96, 48)
MANE_DARK = rgb(92, 58, 34)     # behind and down the chest
FACE = rgb(204, 156, 96)
BROW = rgb(186, 136, 78)
MUZZLE = rgb(228, 200, 150)
CHIN = rgb(238, 228, 208)       # the white chin and whisker pads
NOSE = rgb(120, 74, 64)         # the pinkish-brown nose leather
DARK = rgb(52, 34, 26)          # lip line, nose top, ear backs
TUFT = rgb(70, 46, 32)          # the tail's tuft
LID = rgb(44, 30, 22)
EYE = rgb(14, 11, 9)
ACCENTS = [NOSE, DARK, TUFT, LID, EYE]  # export.py keeps these exact, out of the coat's k-means


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: the side view's back and belly lines, widths from the top view
    (-0.66, 1.06, 0.72, 0.14, 0.45),   # brisket, inside the mane
    (-0.58, 1.22, 0.64, 0.21, 0.36),
    (-0.48, 1.30, 0.60, 0.240, 0.30),  # under the shoulder mass
    (-0.36, 1.31, 0.57, 0.250, 0.32),
    (-0.24, 1.29, 0.555, 0.238, 0.38),  # the crease behind the shoulder
    (-0.10, 1.255, 0.55, 0.255, 0.48),  # ribs, full
    (0.04, 1.235, 0.56, 0.258, 0.50),
    (0.18, 1.24, 0.61, 0.215, 0.48),   # flank hollow, the belly tucked up
    (0.32, 1.26, 0.645, 0.205, 0.45),  # under the haunch mass
    (0.48, 1.27, 0.66, 0.232, 0.45),
    (0.64, 1.225, 0.67, 0.222, 0.45),
    (0.76, 1.13, 0.69, 0.175, 0.50),
    (0.85, 0.99, 0.73, 0.095, 0.55),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad back, full upper ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.04 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.82 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body_colour(c, *_):
    y = c[1]
    col = mix(BELLY, COAT, smooth(0.62, 0.80, y))  # pale belly
    return mix(col, COAT_TOP, smooth(1.10, 1.24, y))


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11, 12)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.92, -0.70), end=(0, 0.88, 0.88), jitter=0.004 if level == 0 else 0.003,
         organic=ORGANIC)


# ------------------------------------------------------------------ the mane (the neck's skin)


# The mane is the neck's one skin, bound body+neck+head: it stays on the
# shoulders behind the neck joint, rides the head ahead of the head joint
# and stretches between when the head drops to feed. export.py splits
# a skin between bones by planes square to each bone's axis, which runs from
# the neck joint to the head joint: with the head joint level with the neck
# joint the planes stand upright, and the shoulder crest stays on the body.
# (A head joint up in the skull leaned them back, so the whole crest rode the
# neck and swung up like a hood.)
MANE_ROWS = [  # z, crest, lower edge, half-width: vertical slices from the side and front views
    (-0.24, 1.33, 0.76, 0.25),   # behind the shoulders, sunk into the back
    (-0.34, 1.44, 0.62, 0.31),
    (-0.46, 1.53, 0.50, 0.35),   # the chest apron, down to the elbows
    (-0.58, 1.60, 0.48, 0.37),
    (-0.70, 1.65, 0.53, 0.39),
    (-0.80, 1.67, 0.61, 0.39),   # widest, round the back of the head
    (-0.88, 1.67, 0.66, 0.29),   # the ruff behind the cheeks
    (-0.97, 1.61, 0.78, 0.13),   # forelock over the brow, beard under the chin: the face shows between
]
MANE_END = np.array([0.0, 1.36, -1.08])  # inside the forehead
# The shell's shag (points pushed out and in) at the front and over the
# stretch; it was 0.13 and 0.05 before hair cards carried the locks.
MANE_SHAG = (0.05, 0.03)


def mane_half(a, w, b):
    """Spine to chest through the full side: a lion's mane is broad and round."""
    angs = (90, 66, 42, 18, -8, -34, -60, -90)
    return [(w * math.cos(math.radians(t)) ** 0.8 if abs(t) < 90 else 0.0,
             (a if t > 0 else b) * math.sin(math.radians(t))) for t in angs]


def mane_colour(c, i, j):
    zs = [z for z, *_ in MANE_ROWS][::-1]
    hi = np.interp(c[2], zs, [t for _, t, _, _ in MANE_ROWS][::-1])
    lo = np.interp(c[2], zs, [b for _, _, b, _ in MANE_ROWS][::-1])
    f = (c[1] - lo) / max(hi - lo, 1e-6)
    # golden round the face and over the crown, dark behind and down the chest
    front = smooth(-0.62, -0.86, c[2])
    col = mix(MANE_DARK, MANE_MID, smooth(0.25, 0.65, f) * 0.8 + 0.2 * front)
    col = mix(col, MANE_GOLD, max(front * smooth(0.15, 0.45, f), smooth(0.70, 0.92, f) * 0.7))
    # painted shards: neighbouring locks a shade apart
    return col * (1.08 if (i + j) % 3 == 0 else 0.94 if (i + j) % 3 == 1 else 1.0)


def mane_rings(rows, level, shag_from):
    rings = []
    for i, (z, top, bot, w) in enumerate(rows):
        a = (top - bot) / 2
        c = (top + bot) / 2
        half = mane_half(a, w, a)
        if level == 0 and i >= shag_from:
            # shaggy: points pushed out and in, the pattern shifting each slice
            g = MANE_SHAG[0] if z < -0.66 else MANE_SHAG[1]  # small where the neck stretches, or the locks spike
            half = [(x * (1 + g * (1 if (i + q) % 2 else -1)), y * (1 + 0.4 * g * (1 if (i + q) % 2 else -1)))
                    if 0 < q < len(half) - 1 else (x, y) for q, (x, y) in enumerate(half)]
        if level:
            half = [half[q] for q in (0, 2, 4, 6, 7)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(half)]))
    return rings


def mane(m, level):
    rows = MANE_ROWS if level == 0 else [MANE_ROWS[i] for i in (0, 2, 4, 5, 6, 7)]
    skin(m, mane_rings(rows, level, 1), mane_colour, start="flat", end=MANE_END,
         jitter=0.012 if level == 0 else 0.006, seed=1, organic=ORGANIC)


# ------------------------------------------------------------------ head


HEAD_BACK = np.array([0.0, 1.30, -0.82])
HEAD_NOSE = np.array([0.0, 1.19, -1.30])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw, top=0.75, level=0):
    """Top, crown, brow, eye line, cheek, lower cheek, jaw, lower jaw, chin."""
    pts = [(0, a), (top * w, 0.97 * a), (brow * w, 0.74 * a), (w, 0.18 * a), (0.98 * w, -0.28 * b),
           (jaw * w, -0.62 * b), (0.74 * jaw * w, -0.90 * b), (0.32 * w, -0.99 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 4, 6, 7, 8)]


HEAD = [  # s: half-width, above the axis, below it, brow, jaw, flat top. A broad skull, cheek ruffs, a deep square muzzle
    (0.00, (0.120, 0.150, 0.150, 0.90, 1.00, 0.75)),
    (0.14, (0.145, 0.180, 0.180, 0.92, 1.02, 0.75)),
    (0.28, (0.160, 0.190, 0.200, 0.94, 1.03, 0.75)),   # the cheeks
    (0.42, (0.160, 0.200, 0.210, 0.98, 1.00, 0.72)),
    (0.55, (0.140, 0.190, 0.210, 1.04, 0.95, 0.65)),   # the brow over the eyes
    (0.65, (0.118, 0.165, 0.200, 0.96, 0.92, 0.55)),   # the stop
    (0.75, (0.104, 0.130, 0.180, 0.92, 0.92, 0.50)),   # the broad muzzle
    (0.85, (0.096, 0.090, 0.145, 0.92, 0.92, 0.50)),
    (0.93, (0.078, 0.060, 0.105, 0.90, 0.88, 0.55)),
    (1.00, (0.050, 0.035, 0.060, 0.90, 0.85, 0.60)),
]
EYE_S = 0.55
EYE_SIZE = (0.036, 0.024)  # the lid's half-length and half-height


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 8, 9)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h[:5], top=h[5], level=level)))
             for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    ss = [s for s, _ in rows]
    k = len(rings[0])
    half = k // 2
    lip = 6 if level == 0 else 4

    def col(c, i, j):
        side_j = min(j, k - 1 - j)
        f = side_j if level == 0 else (0, 2, 3, 4, 6, 7, 8)[side_j]
        if i >= len(rows) - 1:
            return NOSE if f <= 1 else MUZZLE if f <= 4 else CHIN
        s = ss[max(i, 0)]
        if s >= 0.93 and f <= 1:
            return NOSE  # the nose leather, a small triangle on top of the muzzle's end
        if f >= 6 and s >= 0.35:
            return CHIN  # the white chin and lower lip
        base = mix(FACE, BROW, 0.6 * (f <= 1) * smooth(0.75, 0.55, s))
        if s >= 0.68 and 3 <= f <= 5:
            base = mix(MUZZLE, CHIN, 0.4 * smooth(0.80, 0.95, s))  # the whisker pads
        if s >= 0.70 and f == lip - 1 and j < half + 3:
            return mix(base, DARK, 0.6)  # the mouth line
        return base

    skin(m, rings, col, start=head_at(-0.10), end=head_at(1.0) + fr[-1][2] * 0.01, jitter=0.004 if level == 0 else 0.0,
         seed=2, organic=0.6 * ORGANIC)

    # Eyes: dark almonds set forward under the brow, a cat's look ahead
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    a = dict(HEAD)[EYE_S][1]
    n_lid = 8 if level == 0 else 5
    for side in (-1, 1):
        look = unit(-u * side * 0.75 + t * 0.55 + v * 0.08)  # out and forward (t runs to the nose): backwards, the eyes faced into the skull
        c0 = head_at(EYE_S) + v * (0.32 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.5, -u * side)
        o = unit(n * 0.65 + look * 0.35)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * EYE_SIZE[0], y * EYE_SIZE[1] - 0.005 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.004, sink=0.003, depth=0.005)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball + o * 0.012)  # domed up to the lid, so no face shows inside
    return t, u, v


EAR_BASE = np.array([0.130, 1.43, -0.975])  # in front of the mane's ruff, beside the forelock
EAR_TIP = np.array([0.172, 1.535, -0.99])


def ear(m, level, side):
    """A small round ear, cupped forward, standing out of the mane on the crown."""
    s3 = np.array([side, 1.0, 1.0])
    base, tip = EAR_BASE * s3, EAR_TIP * s3
    axis = unit(tip - base)
    face = unit(np.array([0.45 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.40, 0.030, 0.026), (0.0, 0.050, 0.030), (0.35, 0.056, 0.028), (0.68, 0.046, 0.024), (0.92, 0.024, 0.015)]
    if level:
        rows = [rows[0], rows[1], rows[3], rows[4]]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        rings.append(np.array([c + across * w + face * th * 0.45, c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15, c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th, c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if j in (1, 2) and 0.0 < f < 0.85:
            return mix(CHIN, FACE, 0.4)  # pale inside
        return mix(FACE, DARK, 0.7 * smooth(0.4, 0.9, f))  # dark-backed and dark-rimmed

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0, organic=0.0)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach: the near legs; the far ones stride (leg()).


FORE = [
    (0.13, -0.42, 1.20, 0.06, 0.09, 0.09),    # top of the shoulder blade, under the mane
    (0.195, -0.46, 1.02, 0.090, 0.15, 0.14),  # the shoulder mass
    (0.205, -0.51, 0.84, 0.088, 0.13, 0.13),  # point of the shoulder, upper arm
    (0.200, -0.46, 0.64, 0.082, 0.12, 0.14),  # elbow
    (0.190, -0.46, 0.46, 0.082, 0.105, 0.100),  # forearm
    (0.185, -0.46, 0.29, 0.074, 0.088, 0.085),
    (0.180, -0.46, 0.15, 0.068, 0.078, 0.075),  # wrist
    (0.180, -0.47, 0.085, 0.076, 0.085, 0.072),  # pastern
    (0.180, -0.49, 0.040, 0.090, 0.125, 0.072),  # paw
    (0.180, -0.50, 0.0, 0.088, 0.130, 0.070),    # sole
]


HIND = [
    (0.11, 0.45, 1.18, 0.06, 0.10, 0.10),     # hip
    (0.165, 0.55, 1.00, 0.090, 0.24, 0.21),   # the haunch, inside the rump's outline
    (0.175, 0.58, 0.82, 0.088, 0.21, 0.19),   # thigh
    (0.175, 0.62, 0.63, 0.078, 0.15, 0.13),   # stifle
    (0.172, 0.70, 0.47, 0.064, 0.10, 0.10),   # gaskin
    (0.170, 0.80, 0.34, 0.055, 0.070, 0.075),  # hock, pointed behind
    (0.170, 0.79, 0.22, 0.050, 0.064, 0.060),  # cannon
    (0.170, 0.77, 0.10, 0.055, 0.070, 0.060),
    (0.170, 0.74, 0.042, 0.070, 0.110, 0.062),  # paw
    (0.170, 0.73, 0.0, 0.068, 0.120, 0.060),    # sole
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    if level:
        keep = (0, 1, 3, 4, 6, 8, 9) if fore else (0, 1, 2, 4, 5, 7, 8, 9)
        rows = [rows[i] for i in keep]
    # the far legs (side 1) stand as painted: the fore forward, the hind further forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.17, 0.85)) if fore else ((0.0, 1.0) if side < 0 else (-0.32, 0.85))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 7 if level == 0 else 5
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

    def col(c, i, j):
        if i >= n - 3:
            # pale paws, toe lines painted on the front
            front = (c[2] - path[-1][2]) < -0.09
            return mix(PAW, DARK, 0.35) if front and c[1] < 0.02 and j % 2 else PAW
        body_c = body_colour(np.array([c[0], max(c[1], 0.62), c[2]]))
        return mix(mix(COAT, BELLY, 0.3), body_c, smooth(0.6, 0.9, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.02, end="flat", jitter=0.005 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


TAIL = [  # centre line from inside the rump, hanging down and back to the tuft; side view centre, top view half-width
    ((0.0, 1.12, 0.78), 0.050),
    ((0.0, 1.06, 0.845), 0.044),
    ((0.0, 0.88, 0.870), 0.036),
    ((0.0, 0.66, 0.905), 0.032),
    ((0.0, 0.48, 0.965), 0.030),
    ((0.0, 0.38, 1.050), 0.030),
    ((0.0, 0.335, 1.130), 0.055),  # the tuft
    ((0.0, 0.315, 1.200), 0.060),
]
TAIL_TIP = (0.0, 0.30, 1.29)


def tail(m, level):
    rows = TAIL if level == 0 else [TAIL[i] for i in (0, 2, 4, 6, 7)]
    path = [np.array(p) for p, _ in rows]
    fr = path_frames(path, flip_up=False)
    sides = 6 if level == 0 else 5
    rings = [place(p, u, v, poly(sides, w, w * 1.05, math.pi / 2)) for p, (t, u, v), (_, w) in zip(path, fr, rows)]

    def col(c, *_):
        return mix(COAT, TUFT, smooth(1.08, 1.14, c[2]))

    skin(m, rings, col, start="flat", end=TAIL_TIP, jitter=0.004 if level == 0 else 0.0, seed=7, organic=ORGANIC)


def turn_head(V, start_neck, start_head, end_head, deg):
    """Turn the head (and its ears) about the top of the neck, and the mane by
    a share that grows toward the front, so it looks at something."""
    pivot = np.array([0.0, 1.05, -0.45])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.40, -0.85, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The game's lion is `like` the cougar and uses its rig (library/creatures/
# cougar.json): body, neck, head, ears, two-bone legs, tail. Joints in metres
# on the rest pose at the traced size; build() applies SCALE. The neck and
# head joints sit level (see MANE_ROWS).
BONES = [
    ("body", None, (0.0, 1.00, 0.0), 0.0),
    ("neck", "body", (0.0, 0.95, -0.30), 0.50),
    ("head", "neck", (0.0, 0.95, -0.84), 0.10),
    ("ear_l", "head", tuple(EAR_BASE * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("ear_r", "head", tuple(EAR_BASE), 0.03),
    ("leg_fl", "body", (-0.20, 1.02, -0.47), 0.16),
    ("leg_fl_low", "leg_fl", (-0.20, 0.62, -0.46), 0.08),
    ("leg_hl", "body", (-0.18, 1.04, 0.52), 0.16),
    ("leg_hl_low", "leg_hl", (-0.17, 0.34, 0.80), 0.07),
    ("leg_fr", "body", (0.20, 1.02, -0.47), 0.16),
    ("leg_fr_low", "leg_fr", (0.20, 0.62, -0.46), 0.08),
    ("leg_hr", "body", (0.18, 1.04, 0.52), 0.16),
    ("leg_hr_low", "leg_hr", (0.17, 0.34, 0.80), 0.07),
    ("tail", "body", (0.0, 1.10, 0.80), 0.06),
]
FEED = {"feed_head": -0.10, "feed_crouch": 0.08}


def build(level=0, head_turn=18.0, rest=False):
    if rest:
        head_turn = 0.0
    m = Model()
    marks = [("body", "body", body, ())]
    marks += [("neck", "body+neck+head", mane, ()), ("head", "head", head, ()),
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



# ------------------------------------------------------------------ hair cards
# The mane carried by sprite cards (2026-12-17, after the mammoth's), on
# the shell above, whose shag is smoothed under them. hair.py casts each card
# onto the rest mesh and puts it on the bone export.py gives the triangle
# under it, so the mane's back stays on the shoulders, its front rides the
# head and the cards between follow the stretch when it feeds. A full coat:
# a short dense under-layer laid along the shell, then long locks over it:
# from the cheeks out and back round the face, a forelock lying back over the
# crown, falling down the neck and shoulders, and hanging down the chest
# between the fore legs. A tuft at the tail's end.



def lion_hair(seed=19):
    import hair
    coat = hair.Coat(sys.modules[__name__], seed=seed, sink=0.02)
    zs = [z for z, *_ in MANE_ROWS][::-1]
    mid = lambda z: float((np.interp(z, zs, [t for _, t, _, _ in MANE_ROWS][::-1]) +  # noqa: E731
                           np.interp(z, zs, [b for _, _, b, _ in MANE_ROWS][::-1])) / 2)
    face = MANE_ROWS[-2][0]  # the ruff behind the cheeks: ahead of it the locks fan out round the face

    def frac(p):  # 0 at the mane's lower edge, 1 at its crest
        hi = np.interp(p[2], zs, [t for _, t, _, _ in MANE_ROWS][::-1])
        lo = np.interp(p[2], zs, [b for _, _, b, _ in MANE_ROWS][::-1])
        return (p[1] - lo) / max(hi - lo, 1e-6)

    def tone(p):  # the shell's own colour where the card grows: golden round the face, dark behind and down the chest
        return mane_colour(p, 0, 2) * coat.r(0.78, 0.92)  # darker: the strands lighten toward their tips

    def under(p, n, bone):
        if coat.last_part != "neck":
            return None
        return dict(ln=0.16, w=0.17, col=tone(p), lean=(0.0, -1.0, 0.7), out_k=0.3, twist=0.15, flat=True, sink=0.01)

    def over(p, n, bone):
        if coat.last_part != "neck":
            return None
        f = frac(p)
        if p[2] < face + 0.03:  # round the face: out from it and back
            return dict(ln=0.30, w=0.16, col=tone(p), lean=(n[0], n[1] * 0.6, 0.9), out_k=0.3, twist=0.4, sink=0.02)
        if n[1] > 0.55:  # the crest: lying back
            return dict(ln=0.28, w=0.18, col=tone(p), lean=(n[0] * 0.6, -0.4, 1.0), out_k=0.22, flat=True, sink=0.015)
        if n[1] < -0.35 or f < 0.18:  # the chest apron and the lower edge: hanging down
            return dict(ln=0.30, w=0.16, col=tone(p), lean=(0.0, -1.0, 0.1), out_k=0.05, twist=1.0, sink=0.02)
        return dict(ln=0.32, w=0.18, col=tone(p), lean=(n[0] * 0.2, -1.0, 0.5), out_k=0.2, sink=0.02)

    zm = np.arange(MANE_ROWS[-1][0] + 0.01, MANE_ROWS[0][0] - 0.02, 0.045)
    coat.sweep([(0.0, mid(z), z) for z in zm], np.arange(-170.0, 170.1, 11.0), under, jit=0.02)
    coat.sweep([(0.0, mid(z), z) for z in zm + 0.022], np.arange(-170.0, 170.1, 14.0), over, jit=0.02)
    # the ruff's front face round the cheeks and the forelock, which rays round the neck meet edge-on
    coat.grid((0.0, -0.2, 1.0), (0.0, 1.20, -0.92), 0.40, 0.45, 0.05, over)
    coat.grid((0.0, -0.2, 1.0), (0.0, 1.20, -0.92), 0.40, 0.45, 0.04, under)
    # the tail's tuft, from its last rings
    tv = coat.V[[i for i, t in enumerate(coat.tags) if t.split(":")[0] == "tail"]]
    tipv = tv[np.argsort(-tv[:, 2])[:8]].mean(0)
    for q in range(9):
        a = 2 * math.pi * q / 9
        o = np.array([0.0, math.cos(a), math.sin(a) * 0.3]) + np.array([math.sin(a) * 0.8, 0.0, 0.0])
        o = o / np.linalg.norm(o)
        coat.card(tipv - np.array([0.0, 0.0, 0.10]), o, "tail", 0.16, 0.07, (TUFT, MANE_DARK),
                  lean=(0.0, -0.5, 1.0), out_k=0.4, twist=0.0, sink=0.0)
    return coat.result()


FEATHERS, _SIDES = lion_hair()


def feather_quads():
    import hair
    return hair.card_quads(FEATHERS, _SIDES)

if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
    import hair
    print(len(FEATHERS), "hair cards:", hair.counts(FEATHERS))
