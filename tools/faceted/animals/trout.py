"""Rainbow trout, no sheet: built from the herring (herring.py) as a stylised
trout, as few triangles as still read as one.

library/creatures/trout.json is `like` herring at scale 1.5, so it takes the
herring's fish rig (body and tail) and is drawn at 1.5 times the herring. The
tables here are in the herring's traced metres (nose at z -0.1575, the tail's
tips at 0.157) and SCALE is 1.5, so the trout is the voxel trout's length.

What makes it a trout and not a herring: a slimmer torpedo, deepest a little
ahead of the dorsal fin; a blunter, bigger head with a rosy gill cover; a thick
tail stock; a square tail with only a shallow notch; the small adipose fin
between the dorsal and the tail; an olive back over the rainbow's pink band
and a white belly; dark spots on the back and tail as single dark faces.

Simpler than the herring: six body rings as the herring's (five far), no pelvic fins, four-point dorsal
and anal fins, a three-point adipose, four-point pectorals.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "trout"
TITLE = "Trout"
GAME_CREATURE = "trout"
SCALE = 1.5
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.078 * 1.5, -0.11 * 1.5)  # after SCALE
REFS = {}

# ------------------------------------------------------------------ colours
# The library's olive (110, 100, 66) on the back, deepened toward green; the
# rainbow's rose band on the upper flank; silver below it; a white belly.
BACK = rgb(92, 98, 58)
SNOUT = rgb(78, 82, 50)
ROSE = rgb(206, 128, 132)     # the lateral band
GILL = rgb(214, 136, 132)     # the gill cover, rosier still
SILVER = rgb(206, 200, 190)
BELLY = rgb(232, 230, 222)
FIN = rgb(128, 122, 88)       # olive-grey fins
SPOT = rgb(54, 52, 34)      # dark olive-brown: black faces this size read as holes
EYE = rgb(14, 14, 18)
ACCENTS = [EYE, SPOT]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width).
BODY = [
    (-0.132, 0.089, 0.058, 0.0160),  # behind the mouth, before the eye
    (-0.085, 0.104, 0.046, 0.0230),  # the gill cover's back edge
    (-0.030, 0.108, 0.044, 0.0235),  # deepest, at the dorsal fin's front
    (0.010, 0.105, 0.049, 0.0210),
    (0.050, 0.098, 0.057, 0.0150),   # over the anal fin
    (0.100, 0.091, 0.065, 0.0075),   # the tail stock, thick on a trout
]
BODY_FAR = (0, 1, 2, 5)
NOSE = (0.0, 0.071, -0.1575)
BODY_END = (0.0, 0.078, 0.108)
UPPER, LOWER = 0.34, 0.70


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.92 * w, top - UPPER * d), (0.86 * w, top - LOWER * d), (0.0, bot)]


def depth_at(z):
    zs = [r[0] for r in BODY]
    return np.interp(z, zs, [r[1] for r in BODY]), np.interp(z, zs, [r[2] for r in BODY])


SPOT_FROM = 0.0    # spots on the back faces behind here, where the faces are small enough
SPOT_CUT = -0.1   # hash threshold: about half those faces


def spotted(c, salt):
    return hash3(np.array([abs(c[0]), c[1], c[2]]) * 41.0 + salt) > SPOT_CUT


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        if SPOT_FROM < z < 0.10 and spotted(c, 0.7):
            return SPOT
        return mix(BACK, SNOUT, smooth(-0.10, -0.145, z))
    if band == 1:
        top, bot = depth_at(z)
        f = (top - y) / max(top - bot, 1e-6)
        # the whole flank carries the band, a shade pinker on its upper half:
        # split by triangle, the band broke wherever a diagonal ran the other way
        col = mix(SILVER, ROSE, 0.80 if f < 0.5 else 0.62)
        # the rosy gill cover behind the eye; the snout ahead of it silver
        col = mix(col, GILL, smooth(-0.07, -0.09, z) * smooth(-0.135, -0.115, z))
        return mix(col, SILVER, smooth(-0.115, -0.135, z))
    return BELLY


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.0003 if level == 0 else 0.0, seed=3,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane, roots sunk into the body.

DORSAL = [(-0.026, 0.104), (-0.012, 0.130), (0.012, 0.124), (0.020, 0.103)]
ADIPOSE = [(0.060, 0.094), (0.073, 0.104), (0.082, 0.093)]
ANAL = [(0.040, 0.060), (0.050, 0.042), (0.074, 0.054), (0.075, 0.065)]
TAIL = [(0.098, 0.086), (0.128, 0.103), (0.157, 0.114), (0.150, 0.0785),
        (0.157, 0.043), (0.128, 0.054), (0.098, 0.070)]
TAIL_FAR = (0, 2, 3, 4, 6)
TAIL_MID = (0.112, 0.078)


def lens(m, rim, mid, normal, th, col):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    n = unit(np.asarray(normal, float))
    paint = col if callable(col) else (lambda c, *_: col * (1.0 + 0.05 * hash3(c * 53.0)))
    skin(m, [rim], paint, start=mid - n * th, end=mid + n * th)


def midline_fin(m, pts, th, col, mid=None):
    rim = [(0.0, y, z) for z, y in pts]
    mid = np.mean(rim, axis=0) if mid is None else (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col)


def tail_colour(c, i, j):
    # the trout's tail is spotted: a few faces dark, the same both sides
    if j == 1:
        return SPOT
    return FIN * (1.0 + 0.05 * hash3(c * 53.0))


def dorsal(m, level):
    midline_fin(m, DORSAL, 0.0012, lambda c, i, j: SPOT if j == 1 else FIN)


def adipose(m, level):
    midline_fin(m, ADIPOSE, 0.0014, BACK)


def anal(m, level):
    midline_fin(m, ANAL, 0.0010, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.0016, tail_colour if level == 0 else FIN, mid=TAIL_MID)


# Paired fins: root sunk in the side, the rim laid out along `run` (back, out
# and down) and `across`.
PECTORAL = dict(root=(0.018, 0.056, -0.084), run=(0.45, -0.30, 0.84), length=0.036, chord=0.010)


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + up * ch * 0.5, root + run * L, root + run * L * 0.55 - up * ch * 0.2, root - up * ch * 0.5]
    if level:
        rim = [rim[0], rim[1], rim[3]]
    lens(m, rim, root + run * L * 0.35, np.cross(run, up), 0.0008, FIN)


# ------------------------------------------------------------------ eyes
EYE_AT = (0.0, 0.0830, -0.1220)
EYE_R = 0.0042
EYE_LOOK = (0.92, 0.05, -0.38)


def eyes(m, level, BV, BT):
    n_pts = 5 if level == 0 else 4
    for side in (-1, 1):
        _, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.1, -d)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts + math.pi / 2
            p = c + tt * math.cos(a) * EYE_R * 1.05 + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.05, -o)
            rim.append((p if h is None else h) + o * 0.0004)
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.004, end=c + o * 0.0016)


# ------------------------------------------------------------------ rig
# The herring's fish rig (trout.json is `like` herring): body and tail.
# Joints in traced metres; blends in game metres on the scaled model.
BONES = [
    ("body", None, (0.0, 0.076, -0.040), 0.0),
    ("tail", "body", (0.0, 0.078, 0.045), 0.050 * SCALE),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The trout at rest, straight. No head bone, so head_turn does nothing."""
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

    add("body", "body+tail", body)
    add("eyes", "body:rigid", eyes, *parts["body"])
    add("dorsal", "body:rigid", dorsal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    add("adipose", "body+tail", adipose)
    add("anal", "body+tail", anal)
    add("tail", "tail", tail)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here, in traced metres (it applies SCALE)
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.06])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.1575])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")
