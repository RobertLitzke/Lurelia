"""Atlantic cod, no sheet: built from the salmon and catfish modules
(salmon.py, channel_catfish.py) as a stylised cod, as few triangles as still
read as one.

library/creatures/cod.json is `like` herring at scale 2.8, so it takes the
herring's fish rig (body and tail). The tables are in units of the fish's
length (snout at z -0.5, the tail's edge at +0.5) and SCALE is the voxel
cod's length, 0.88 m.

What makes it a cod: a heavy body with a big head and an overhanging upper
jaw; three rounded dorsal fins and two anal fins in a row; a single barbel
under the chin; a square tail; olive mottled with darker and lighter faces
over a pale belly, with the pale lateral line as a thin strip along each
side, arching over the pectoral fin.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

ORGANIC = 1.0
STRETCH = 1.0
BODY_TAG = "body+tail"
REFS = {}
EYE = rgb(12, 12, 16)
EYE_LOOK = (0.92, 0.05, -0.38)
EYE_PTS = 4
SECTION = (0.30, 0.68, 0.94, 0.90)   # upper, lower, upper width, lower width

NAME = "cod"
TITLE = "Atlantic cod"
GAME_CREATURE = "cod"
SCALE = 0.88
SEED = 23
HEAD_FOCUS = (0.0, 0.25 * SCALE, -0.36 * SCALE)  # after SCALE

# ------------------------------------------------------------------ colours
# The entry: herring (118, 112, 74) the back, silver (204, 184, 144) the
# belly, fin (118, 112, 74).
BACK = rgb(118, 112, 74)
MOTTLE_D = rgb(88, 84, 54)
MOTTLE_L = rgb(150, 140, 96)
FLANK = rgb(160, 148, 106)
BELLY = rgb(214, 200, 166)
FIN = rgb(108, 102, 68)
LINE = rgb(226, 218, 186)
BARBEL = rgb(150, 140, 104)
ACCENTS = [EYE, LINE]

# ------------------------------------------------------------------ body
BODY = [
    (-0.420, 0.292, 0.172, 0.060),   # behind the jaw
    (-0.270, 0.345, 0.130, 0.090),   # the big head's back
    (-0.080, 0.356, 0.122, 0.092),   # deepest
    (0.140, 0.320, 0.150, 0.068),
    (0.320, 0.268, 0.200, 0.024),    # the tail stock
]
BODY_FAR = (0, 1, 2, 4)
NOSE = (0.0, 0.240, -0.500)
BODY_END = (0.0, 0.234, 0.345)


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    h = hashed(c, 0.9)
    if band == 0:
        return MOTTLE_D if h > 0.35 else MOTTLE_L if h < -0.45 else BACK
    if band == 1:
        return MOTTLE_D if h > 0.55 else mix(FLANK, BACK, 0.4) if flank_f(c) < 0.5 else FLANK
    return BELLY


# ------------------------------------------------------------------ fins
D1 = [(-0.180, 0.345), (-0.140, 0.425), (-0.050, 0.352)]
D2 = [(-0.010, 0.344), (0.040, 0.410), (0.150, 0.318)]
D3 = [(0.180, 0.300), (0.215, 0.360), (0.300, 0.272)]
A1 = [(-0.010, 0.128), (0.040, 0.068), (0.150, 0.150)]
A2 = [(0.180, 0.170), (0.215, 0.115), (0.300, 0.198)]
TAIL = [(0.300, 0.262), (0.420, 0.332), (0.500, 0.342), (0.500, 0.128), (0.420, 0.136), (0.300, 0.206)]
TAIL_FAR = (0, 2, 3, 5)
TAIL_MID = (0.390, 0.234)
PECTORAL = dict(root=(0.075, 0.200, -0.260), run=(0.50, -0.30, 0.81), length=0.100, chord=0.050,
                rim=[(0.0, 0.5), (1.0, 0.0), (0.0, -0.5)])
# the lateral line, (z, y): high over the pectoral, falling to mid-flank
LATERAL = [(-0.250, 0.296), (-0.020, 0.300), (0.240, 0.246), (0.240, 0.238), (-0.020, 0.290), (-0.250, 0.288)]


def dorsal(m, level):
    for pts in (D1, D2, D3):
        midline_fin(m, pts, 0.004, FIN)


def anal(m, level):
    for pts in (A1, A2):
        midline_fin(m, pts, 0.004, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.005, FIN, mid=TAIL_MID)


def barbel(m, level):
    strip(m, (0.0, 0.180, -0.440), (0.0, -0.75, 0.66), 0.060, 0.012, 0.002, BARBEL)


def lateral(m, level, BV, BT):
    for side in (-1, 1):
        rim, n, mid = on_side(BV, BT, side, LATERAL, 0.005, 0.0, LINE)
        lens(m, rim, mid, n, 0.001, LINE)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.272, -0.360)
EYE_R = 0.0150

# ------------------------------------------------------------------ rig
# The herring's fish rig (cod -> herring): body and tail.
BONES = [
    ("body", None, (0.0, 0.234, -0.120), 0.0),
    ("tail", "body", (0.0, 0.234, 0.150), 0.160 * SCALE),
]


# ------------------------------------------------------------------ shared pieces
# (as in salmon.py, koi.py and channel_catfish.py)

def section(top, bot, w, up, lo, ku, kl):
    d = top - bot
    return [(0.0, top), (ku * w, top - up * d), (kl * w, top - lo * d), (0.0, bot)]


def ring(row):
    z, top, bot, w = row[:4]
    shape = row[4:] if len(row) > 4 else SECTION
    return np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, *shape))])


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


def flank_f(c):
    """0 at the back's top, 1 at the belly, for a point on the body."""
    top, bot = depth_at(c[2])
    return (top - c[1]) / max(top - bot, 1e-6)


def hashed(c, salt):
    return hash3(np.array([abs(c[0]), c[1], c[2]]) * 13.0 + salt)


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    skin(m, [ring(r) for r in rows], body_colour, start=NOSE, end=BODY_END,
         jitter=0.001 if level == 0 else 0.0, seed=SEED, organic=ORGANIC)


def lens(m, rim, mid, normal, th, col):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    n = unit(np.asarray(normal, float))
    paint = col if callable(col) else (lambda c, *_: col * (1.0 + 0.05 * hash3(c * 53.0)))
    skin(m, [rim], paint, start=mid - n * th, end=mid + n * th)


def midline_fin(m, pts, th, col, mid=None):
    """A fin in the midline plane: rim (z, y), a thin lens."""
    rim = [(0.0, y, z) for z, y in pts]
    mid = np.mean(rim, axis=0) if mid is None else (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col)


def paired(m, level, side, fin, col):
    """A paired fin: root sunk in the side, the rim laid out along `run` and
    `up`; `rim` is (along, across) as fractions of length and chord."""
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + run * L * a + up * ch * b for a, b in fin["rim"]]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.003, col)


def strip(m, root, run, L, w, th, col):
    """A thin lens strip (barbel, streamer) from root along run."""
    root = np.asarray(root, float)
    d = unit(np.asarray(run, float))
    across = np.cross(d, UP)
    across = unit(across if np.linalg.norm(across) > 1e-6 else np.cross(d, X))
    n = unit(np.cross(d, across))
    rim = [root + across * w * 0.5, root + d * L, root - across * w * 0.5]
    lens(m, rim, root + d * L * 0.3, n, th, col)


def on_side(BV, BT, side, pts, lift, th, col):
    """A thin lens lying on the body's side: rim (z, y) cast in from the side
    and lifted off the surface."""
    rim, ns = [], []
    for z, y in pts:
        d = np.array([side, 0.0, 0.0])
        h, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.5, -d)
        rim.append(h + n * lift)
        ns.append(n)
    # the lens's centre cast onto the surface too: the plain mean of a curved
    # rim lies inside the body and pulls the strip's faces under the skin
    zc, yc = np.mean(pts, axis=0)
    d = np.array([side, 0.0, 0.0])
    h, n = surface_hit(BV, BT, np.array([0.0, yc, zc]) + d * 0.5, -d)
    return rim, unit(np.mean(ns, axis=0)), h + n * lift


def eyes(m, level, BV, BT):
    """The rim lies on the plane of the face the eye's centre hits, lifted a
    little: on a convex body that plane stands outside every face beside it,
    so the eye never breaks up on a ridge."""
    n_pts = EYE_PTS if level == 0 else 4
    for side in (-1, 1):
        _, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.5, -d)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - n * (-n[2]))
        vv = unit(np.cross(n, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = [c + tt * math.cos(a) * EYE_R * 1.1 + vv * math.sin(a) * EYE_R + n * 0.002
               for a in (2 * math.pi * q / n_pts + math.pi / 2 for q in range(n_pts))]
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - n * 0.012, end=c + o * 0.007)


RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The fish at rest, straight. No head bone, so head_turn does nothing."""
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

    add("body", BODY_TAG, body)
    for name, tag, fn, args, near_only, on_body in PARTS:
        if near_only and level:
            continue
        add(name, tag, fn, *(tuple(args) + (parts["body"] if on_body else ())))
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    k = np.array([SCALE, SCALE, SCALE * STRETCH])
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * k for b, _, j, _ in BONES})
    return V * k, T, C


PARTS = [("eyes", "body:rigid", eyes, (), False, True),
    ("lateral", "body+tail", lateral, (), True, True),
    ("barbel", "body:rigid", barbel, (), True, False),
    ("dorsal", "body+tail", dorsal, (), False, False),
    ("anal", "body+tail", anal, (), False, False),
    ("pect_l", "body:rigid", paired, (-1, PECTORAL, FIN), False, False),
    ("pect_r", "body:rigid", paired, (1, PECTORAL, FIN), False, False),
    ("tail", "tail", tail, (), False, False),
]


# views.py's eye.png aims here, in table units (it applies SCALE)
HEAD_BACK = np.array([0.0, EYE_AT[1], EYE_AT[2] + 0.15])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.50])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")
