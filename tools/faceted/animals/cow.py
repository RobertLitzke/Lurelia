"""Holstein cow, traced from refs/cow_calf_sheet.jpg (the user's four-view sheet of a calf).

Built on the aurochs (aurochs.py) without its horns and dewlap: black and white
in patches, a white face with black round the eyes and ears, a white tuft on
the poll, a pink nose, white legs. The user wanted one model for the cow and the
calf, the calf only smaller, so this is `cow_female` and cow_juvenile.py is the
same mesh under the calf's name (the game draws a juvenile at 0.62 of its
model). The painting is a calf, so the head is big and the legs long; it is
traced at the replaced import's length, 2.35 m nose to rump, which puts the
withers at 1.53 m, about a Holstein cow's.

The game's cow is `like` bison and shares its rig, so the graze numbers go in
the mesh file (FEED). The sheet has no udder; nor does this cow.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "cow"
TITLE = "Cow"
GAME_CREATURE = "cow_female"
REFS = {
    "side": dict(image="refs/cow_calf_sheet.jpg", crop=(1060, 90, 1780, 590), floor_cut=455, nose_px=31,
                 rump_px=640, ground_px=474, nose_z=-1.47, length=2.35),
}
SCALE = 1.0  # the size of the cow_female mesh it replaces
HEAD_FOCUS = (0.0, 1.35, -1.2)

ORGANIC = 1.0

WHITE = rgb(232, 226, 212)
WHITE_LOW = rgb(214, 206, 192)   # the barrel's underside and the inner legs, in the sheet's shade
BLACK = rgb(46, 45, 50)
BLACK_TOP = rgb(58, 58, 64)
STAIN = rgb(190, 172, 150)       # the tan smudges on knees and hocks
NOSE = rgb(214, 158, 156)
NOSE_DARK = rgb(150, 98, 100)    # nostrils and the mouth line
EYE = rgb(20, 17, 18)
EAR_IN = rgb(160, 104, 104)
HOOF = rgb(104, 92, 86)
TUFT = rgb(118, 112, 108)
ACCENTS = [NOSE, NOSE_DARK, EYE, HOOF]


# ------------------------------------------------------------------ markings
# Black patches on the side view, (z, y, half-length, half-height), from the sheet's
# side panel. Mirrored, as every organic part is; a patch shows on the flank, and
# the spine is white except over the neck and withers (the top panel).

PATCHES = [
    (-0.68, 1.22, 0.30, 0.42),   # the neck and shoulder, down to the elbow
    (-0.44, 1.02, 0.14, 0.30),   # its lower edge running back behind the shoulder
    (-0.18, 1.33, 0.14, 0.12),   # over the ribs
    (-0.07, 1.00, 0.13, 0.20),   # the barrel
    (0.22, 1.38, 0.13, 0.11),    # mid-back
    (0.60, 1.17, 0.12, 0.15),    # the rump
    (0.80, 1.40, 0.10, 0.09),    # by the tail head
]


def patch(c):
    """How black a point is, 0 to 1, by the patches; the edges are sharp, the
    facets make them ragged."""
    z, y, x = c[2], c[1], abs(c[0])
    best = 0.0
    for pz, py, rz, ry in PATCHES:
        d = ((z - pz) / rz) ** 2 + ((y - py) / ry) ** 2
        best = max(best, smooth(1.15, 0.85, d))
    if z > -0.55:  # the white saddle along the spine behind the withers
        best *= smooth(0.06, 0.13, x) if y > 1.35 else 1.0
    # the white chest and brisket between the fore legs (front panel)
    best *= 1.0 - smooth(-0.55, -0.68, z) * smooth(0.15, 0.09, x) * smooth(1.20, 1.05, y)
    return best


def body_colour(c, *_):
    col = mix(WHITE, WHITE_LOW, smooth(0.95, 0.70, c[1]))
    return mix(col, mix(BLACK, BLACK_TOP, smooth(1.2, 1.5, c[1])), patch(c))


# ------------------------------------------------------------------ body


BODY = [  # (z, top, bottom, half-width, keel): side view columns, widths between the top and front panels
    (-0.80, 1.18, 0.80, 0.20, 0.30),   # kept low: the neck skin makes the withers, so nothing
    (-0.70, 1.38, 0.70, 0.27, 0.30),   # stands up as a shelf over the neck when it drops to graze
    (-0.55, 1.53, 0.65, 0.32, 0.36),   # under the shoulder mass
    (-0.38, 1.53, 0.64, 0.31, 0.45),   # the crease behind the shoulder
    (-0.18, 1.50, 0.66, 0.36, 0.55),   # ribs
    (0.05, 1.49, 0.63, 0.37, 0.60),
    (0.22, 1.51, 0.66, 0.34, 0.55),
    (0.36, 1.52, 0.74, 0.31, 0.50),    # flank hollow
    (0.50, 1.55, 0.82, 0.33, 0.48),    # haunch
    (0.66, 1.53, 0.92, 0.32, 0.45),
    (0.78, 1.51, 1.00, 0.27, 0.45),
    (0.86, 1.46, 1.08, 0.20, 0.50),
    (0.91, 1.38, 1.16, 0.11, 0.50),
]


def section(top, bot, w, keel, level):
    """Half-profile, spine to belly: a broad flat back, full ribs, sides falling in to a keel."""
    d = top - bot
    if level == 0:
        return [(0, top), (0.55 * w, top - 0.03 * d), (0.92 * w, top - 0.20 * d), (w, top - 0.45 * d),
                (0.90 * w, top - 0.70 * d), (keel * w, top - 0.92 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.10 * d), (w, top - 0.45 * d), (keel * w, top - 0.88 * d), (0, bot)]


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in (0, 1, 3, 5, 7, 9, 11, 12)]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 1.12, -0.83), end=(0, 1.27, 0.94), jitter=0.007 if level == 0 else 0.005,
         organic=ORGANIC)


# ------------------------------------------------------------------ neck, head


NECK = [  # z, crest, throat, half-width: from inside the withers into the head; short and deep
    (-0.50, 1.50, 0.86, 0.27),   # inside the body, so the neck stretches out of it when it drops
    (-0.66, 1.53, 0.80, 0.27),
    (-0.78, 1.58, 0.88, 0.24),
    (-0.89, 1.64, 1.00, 0.21),
    (-0.99, 1.64, 1.13, 0.17),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.62, a * 0.80), (w, a * 0.10), (w * 0.88, -b * 0.45), (w * 0.45, -b * 0.88), (0.0, -b)]


def neck(m, level):
    rings = []
    for z, top, bot, w in [NECK[i] for i in ((0, 1, 2, 3, 4) if level == 0 else (0, 1, 3, 4))]:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(neck_half(a, w, a))]))

    def col(c, *_):
        # black over the neck, the throat white where it meets the chest
        white = smooth(1.05, 0.88, c[1]) * smooth(0.10, 0.04, abs(c[0])) + smooth(0.95, 0.80, c[1])
        return mix(mix(BLACK, BLACK_TOP, smooth(1.3, 1.6, c[1])), WHITE, min(white, 1.0))

    skin(m, rings, col, start="flat", end=(0, 1.38, -1.03), jitter=0.007 if level == 0 else 0.005, seed=1,
         organic=ORGANIC)


HEAD_BACK = np.array([0.0, 1.44, -1.00])
HEAD_NOSE = np.array([0.0, 1.19, -1.47])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, jaw):
    """Top, bridge, brow, eye line, cheek, jaw, lower jaw, chin."""
    return [(0, a), (0.55 * w, 0.96 * a), (brow * w, 0.70 * a), (w, 0.20 * a), (0.98 * w, -0.30 * b),
            (jaw * w, -0.70 * b), (0.55 * jaw * w, -0.97 * b), (0, -b)]


# s along the head: half-width, above the axis, below it (square to it, cast onto the
# side view's outline), brow, jaw; widths between the top and front panels. A calf's
# head: a broad flat forehead, a short face, a deep muzzle.
HEAD = [
    (-0.05, (0.19, 0.27, 0.30, 0.92, 0.90)),
    (0.10, (0.21, 0.28, 0.30, 0.98, 1.00)),
    (0.28, (0.215, 0.25, 0.28, 0.97, 0.95)),
    (0.45, (0.18, 0.205, 0.245, 0.92, 0.92)),
    (0.62, (0.15, 0.13, 0.21, 0.92, 0.92)),
    (0.78, (0.14, 0.085, 0.175, 0.95, 0.92)),
    (0.90, (0.145, 0.06, 0.135, 0.96, 0.88)),
    (0.97, (0.125, 0.035, 0.09, 0.95, 0.85)),
]


EYE_S = 0.28


def head_colour(c, *_):
    """White face and blaze, black round the eyes and down the cheeks, a pink nose."""
    rel = c - HEAD_BACK
    ax = HEAD_NOSE - HEAD_BACK
    s = rel @ ax / (ax @ ax)
    w = float(np.interp(s, [r for r, _ in HEAD], [h[0] for _, h in HEAD]))
    x = abs(c[0]) / w
    if s >= 0.86:
        return NOSE
    if s >= 0.80:
        return mix(WHITE, NOSE, 0.35)
    if s < 0.05 and x < 0.45:
        return mix(WHITE, TUFT, 0.15)  # the tuft on the poll
    blaze = float(np.interp(s, [0.0, 0.3, 0.6, 0.8], [0.40, 0.38, 0.55, 0.9]))
    above = (c - head_at(s)) @ unit(np.cross(np.array([1.0, 0, 0]), unit(ax)))  # square to the axis, up
    # black from the ears down the cheek; the white forehead comes down to the top of
    # the eye, so the eye shows against it, and the lower jaw stays white
    cap = 0.08 if s > 0.16 else 1.0
    if x > blaze and s < 0.66 and -0.11 < above < cap:
        return BLACK
    return WHITE


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in (0, 2, 4, 6, 7)]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    skin(m, rings, head_colour, start=head_at(-0.15), end=head_at(1.0) + fr[-1][2] * 0.01,
         jitter=0.004 if level == 0 else 0.0, seed=2, organic=0.6 * ORGANIC)

    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a, b, brow, jaw = dict(HEAD)[EYE_S]
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        # seated by a ray from the side, then turned a little forward (the front panel shows both eyes)
        c0 = head_at(EYE_S) + v * (0.34 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.6, -u * side)
        look = unit(u * side * 0.75 - t * 0.25 + v * 0.05)
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.25 * max(0.0, x)
            ring.append((x * 0.058, y * 0.042 - 0.004 * max(0.0, x)))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: BLACK * 0.7, start="flat", end="flat")
        skin(m, [lid], lambda *_: EYE, end=ball)


def ear(m, level, side):
    """Big and broad, out from the back of the skull and a little up and back, the
    pink hollow forward: a spoon (rabbit.py). Black outside."""
    sx = -side
    base = np.array([sx * 0.15, 1.58, -1.00])
    tip = np.array([sx * 0.46, 1.71, -0.82])  # front panel: tips at +-0.54, at the eyes' height; side: up behind the poll
    axis = unit(tip - base)
    face = unit(np.array([0.25 * sx, 0.1, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    rows = [(-0.30, 0.03, 0.02), (0.15, 0.07, 0.03), (0.45, 0.10, 0.03), (0.75, 0.085, 0.025), (0.98, 0.02, 0.01)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s - UP * 0.03 * max(s, 0.0) ** 2
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        return EAR_IN if j == 1 and 0.08 < f < 0.92 else BLACK

    skin(m, rings, col, start="flat", end=base + axis * L * 1.02 - UP * 0.03)


# ------------------------------------------------------------------ legs
# x, z, y, lateral half-width, front reach, back reach; the near legs, standing square.


FORE = [
    (0.20, -0.52, 1.40, 0.08, 0.12, 0.12),    # top of the shoulder blade
    (0.27, -0.55, 1.12, 0.14, 0.26, 0.22),    # shoulder mass
    (0.25, -0.50, 0.86, 0.12, 0.20, 0.16),    # point of the shoulder, upper arm
    (0.22, -0.47, 0.64, 0.10, 0.15, 0.11),    # elbow, top of the forearm
    (0.21, -0.465, 0.46, 0.09, 0.12, 0.10),   # forearm
    (0.20, -0.465, 0.32, 0.085, 0.115, 0.10),  # knee
    (0.20, -0.465, 0.18, 0.072, 0.10, 0.085),  # cannon
    (0.20, -0.47, 0.08, 0.075, 0.105, 0.08),  # fetlock
    (0.20, -0.49, 0.0, 0.08, 0.11, 0.06),     # hoof
]


HIND = [
    (0.20, 0.55, 1.42, 0.08, 0.15, 0.15),    # hip
    (0.27, 0.58, 1.15, 0.14, 0.30, 0.30),    # haunch
    (0.25, 0.64, 0.90, 0.12, 0.24, 0.20),    # thigh, stifle
    (0.22, 0.71, 0.68, 0.10, 0.14, 0.14),    # gaskin
    (0.21, 0.785, 0.50, 0.085, 0.10, 0.10),  # hock, pointed behind
    (0.20, 0.81, 0.33, 0.075, 0.07, 0.07),   # cannon
    (0.20, 0.80, 0.19, 0.07, 0.07, 0.07),
    (0.20, 0.80, 0.08, 0.075, 0.08, 0.07),   # fetlock
    (0.20, 0.79, 0.0, 0.08, 0.10, 0.06),     # hoof
]


def leg(m, level, side, fore, rest=False):
    rows = FORE if fore else HIND
    keep = (0, 1, 2, 3, 4, 5, 7, 8) if level == 0 else (0, 1, 3, 5, 7, 8)
    rows = [rows[i] for i in keep]
    # side -1 is the near side in the side view; the far legs step forward
    stride, top = ((0.0, 1.0) if side < 0 else (-0.12, 1.3)) if fore else ((0.0, 1.0) if side < 0 else (-0.29, 1.3))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for k in range(sides):
            a = 2 * math.pi * k / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    n = len(rows)
    joint = 0.32 if fore else 0.50  # the knee or hock, stained tan on the sheet

    def col(c, i, j):
        if i >= n - 2 and c[1] < 0.07:
            return HOOF
        leg_col = mix(WHITE_LOW, STAIN, 0.6 * smooth(0.09, 0.03, abs(c[1] - joint)))
        return mix(leg_col, body_colour(c), smooth(0.70, 0.95, c[1]))

    skin(m, rings, col, start=path[0] + UP * 0.04, end="flat", jitter=0.006 if level == 0 else 0.0, seed=3 + side,
         organic=0.8 * ORGANIC)


def tail(m, level):
    """Rooted inside the rump, hanging close behind the thighs to a grey tuft at the hocks."""
    path = [(0, 1.46, 0.84), (0, 1.43, 0.92), (0, 1.25, 0.945), (0, 0.95, 0.955), (0, 0.72, 0.98), (0, 0.58, 1.00)]
    widths = (0.05, 0.035, 0.028, 0.025, 0.05, 0.04)
    if level:
        path, widths = [path[i] for i in (0, 2, 4, 5)], [widths[i] for i in (0, 2, 4, 5)]
    path = [np.array(p) for p in path]
    fr = path_frames(path, flip_up=False)
    rings = [place(p, u, v, poly(4, w, w * 0.8, math.pi / 4)) for p, (t, u, v), w in zip(path, fr, widths)]
    n = len(rings)
    skin(m, rings, lambda c, i, j: TUFT if i >= n - 2 else (BLACK if c[1] > 1.30 else WHITE), start="flat",
         end=(0, 0.52, 1.00), organic=0.5 * ORGANIC, seed=5)


def turn_head(V, start_neck, start_head, end_head, deg):
    pivot = np.array([0.0, 1.15, -0.62])
    out = V.copy()
    for i in range(start_neck, end_head):
        p = V[i]
        share = 1.0 if i >= start_head else smooth(-0.66, -0.98, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


RANGES = {}
TAGS = []
JOINTS = {}

# The bison's rig (library/creatures/bison.json; the cow is `like` bison). Joints in
# metres on the rest pose. The neck joint is placed so the graze motor's 1.3 rad turn
# carries the head joint to just above the grass before the fore hooves.
BONES = [
    ("body", None, (0.0, 1.10, 0.05), 0.0),
    ("neck", "body", (0.0, 1.08, -0.52), 0.60),
    ("head", "neck", (0.0, 1.42, -0.98), 0.22),
    ("leg_fl", "body", (-0.24, 1.10, -0.52), 0.18),
    ("leg_fl_low", "leg_fl", (-0.20, 0.34, -0.465), 0.07),
    ("leg_fr", "body", (0.24, 1.10, -0.52), 0.18),
    ("leg_fr_low", "leg_fr", (0.20, 0.34, -0.465), 0.07),
    ("leg_hl", "body", (-0.24, 1.12, 0.58), 0.18),
    ("leg_hl_low", "leg_hl", (-0.21, 0.50, 0.785), 0.07),
    ("leg_hr", "body", (0.24, 1.12, 0.58), 0.18),
    ("leg_hr_low", "leg_hr", (0.21, 0.50, 0.785), 0.07),
    ("tail", "body", (0.0, 1.44, 0.88), 0.05),
]

FEED = {"feed_head": -0.12, "feed_crouch": 0.10}


def build(level=0, head_turn=15.0, shape=None, rest=False, scale=None):
    sc = SCALE if scale is None else scale
    if rest:
        head_turn = 0.0
    m = Model()
    m.tag = "body"
    body(m, level)
    n0 = m.nv
    m.tag = "neck+head"  # not body+neck+head, which left the face weighted to the neck: see the skill (the boar)
    neck(m, level)
    n1 = m.nv
    m.tag = "head"
    head(m, level)
    for side in (-1, 1):
        ear(m, level, side)
    n2 = m.nv
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        m.tag = f"leg_f{s}+leg_f{s}_low"
        leg(m, level, side, True, rest)
        m.tag = f"leg_h{s}+leg_h{s}_low"
        leg(m, level, side, False, rest)
    m.tag = "tail"
    tail(m, level)
    V, T, C = m.arrays()
    V = V.copy()
    RANGES.update(body=(0, n0), neck=(n0, n1), head=(n1, n2), legs=(n2, len(V)))
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * sc for b, _, j, _ in BONES if j is not None})
    if head_turn:
        V = turn_head(V, n0, n1, n2, head_turn)
    return V * sc, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
