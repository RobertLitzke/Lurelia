"""Atlantic herring, traced from refs/herring_sheet.jpeg (the user's four-view
sheet, 2576x1449: front top-left, side top-right, top bottom-left, 3/4
bottom-right).

The first fish. A schooling fish drawn ten to a hundred and fifty at once, so
it is built as cheaply as it reads: a body of six-point rings (spine, the
back's lower edge, the flank's lower edge, keel), so the blue-green back,
silver flank and pale belly are painted by span with no cuts; every fin a thin
lens (one rim ring capped by a point each side); a big black eye of five
points. The flank faces take a faint tint each (green, rose, blue) for the
sheet's iridescent scales.

Traced at the voxel herring's size (0.315 m from the snout to the tail's tips;
a real herring is about 0.30 m), so SCALE is 1. The body sits where the voxel
one does: its axis 0.076 m up, x and z centred.

The game's fish plan (crates/lur_play/src/creatures/swim.rs) has two bones,
body and tail. It pitches the body to the swim's climb and yaws the tail bone
sin(wag) by 0.35-0.6 rad (0.15 in the air). The body skin is one chain split
at the tail joint, which sits where the body starts to narrow to the tail
stock, so the rear third flexes and the tail fin swings with it.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "herring"
TITLE = "Herring"
GAME_CREATURE = "herring"
SCALE = 1.0
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.078, -0.11)  # after SCALE

REFS = {
    "side": dict(image="refs/herring_sheet.jpeg", crop=(1330, 180, 2430, 630), nose_px=25, rump_px=1082,
                 ground_px=494, nose_z=-0.1575, length=0.315, bg="rows"),
    # The top panel spreads the tail's lobes flat, left and right, and the
    # pectoral fins straight out: only the body's widths are taken from it.
    # The midline is row 189; overlay.py's camera, 0.5 degrees off vertical
    # and aimed 1 m up, shifts a model 0.08 m up by 27 px, hence 162.
    "top": dict(image="refs/herring_sheet.jpeg", crop=(180, 910, 1240, 1290), nose_px=17, rump_px=1047,
                mid_px=162, nose_z=-0.1575, length=0.315, bg="rows"),
}

# ------------------------------------------------------------------ colours
# Medians over the side panel, the back pulled toward the library's
# blue-green (62, 92, 104).
BACK = rgb(66, 94, 112)         # blue-green back
SILVER = rgb(176, 182, 186)     # the flank
BELLY = rgb(204, 206, 212)      # the pale belly
CHEEK = rgb(186, 204, 204)      # the gill cover's greenish silver
SNOUT = rgb(62, 74, 86)         # the top of the snout
FIN = rgb(160, 156, 146)        # the fins: a translucent grey-tan
EYE = rgb(14, 14, 18)
# the scales' sheen: each flank face leans a little toward one of these
SHEEN = [rgb(170, 200, 188), rgb(200, 184, 196), rgb(164, 186, 206)]
SHEEN_K = 0.30
SPOT = rgb(40, 46, 58)          # sardine.py's row of flank spots
SPOTS = []                      # (z, y) on the flank, both sides; none on a herring
ACCENTS = [EYE]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width). Tops and
# bottoms from the side panel's columns (under the dorsal and pelvic fins
# interpolated), half-widths from the top panel's.

BODY = [
    (-0.135, 0.093, 0.058, 0.0150),  # behind the mouth, before the eye
    (-0.088, 0.109, 0.042, 0.0232),  # the gill cover's back edge
    (-0.040, 0.115, 0.036, 0.0265),  # the deepest, before the dorsal fin
    (0.010, 0.111, 0.040, 0.0238),
    (0.055, 0.100, 0.054, 0.0150),
    (0.098, 0.092, 0.065, 0.0068),   # the tail stock, the tail fin's root
]
BODY_FAR = (0, 1, 2, 4, 5)
NOSE = (0.0, 0.0735, -0.1575)
BODY_END = (0.0, 0.079, 0.106)
UPPER, LOWER = 0.32, 0.72    # the back's and the flank's lower edges, as a share of the depth from the top


def section(top, bot, w):
    d = top - bot
    return [(0.0, top), (0.90 * w, top - UPPER * d), (0.86 * w, top - LOWER * d), (0.0, bot)]


def sheen(c, k=SHEEN_K):
    h = hash3(np.asarray(c) * 61.0 + 0.3)
    return SHEEN[int((h + 1) * 1.5) % 3], k * (0.5 + 0.5 * abs(hash3(np.asarray(c) * 37.0 - 1.1)))


def body_colour(c, i, j):
    x, y, z = c
    band = min(j, 5 - j)  # 0 the back, 1 the flank, 2 the belly
    if band == 0:
        col = mix(BACK, SNOUT, smooth(-0.11, -0.15, z))
    elif band == 1:
        col = mix(SILVER, CHEEK, smooth(-0.075, -0.095, z))
        tint, k = sheen(c)
        col = mix(col, tint, k)
    else:
        col = mix(BELLY, CHEEK, 0.4 * smooth(-0.075, -0.095, z))
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w))]) for z, top, bot, w in rows]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.0003 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring, closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane for the dorsal, anal and
# tail fins, from the side panel's mask; roots sunk a few mm into the body.

DORSAL = [(-0.031, 0.110), (-0.017, 0.127), (0.000, 0.1405), (0.021, 0.112), (0.019, 0.104)]
DORSAL_FAR = (0, 2, 3, 4)
ANAL = [(0.042, 0.052), (0.050, 0.040), (0.082, 0.059), (0.080, 0.064)]
TAIL = [(0.096, 0.087), (0.125, 0.1055), (0.158, 0.1185), (0.145, 0.0955), (0.130, 0.0775),
        (0.145, 0.0590), (0.157, 0.0372), (0.128, 0.0480), (0.096, 0.069)]
TAIL_FAR = (0, 2, 4, 6, 8)
TAIL_MID = (0.110, 0.078)


def lens(m, rim, mid, normal, th, col):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    n = unit(np.asarray(normal, float))
    skin(m, [rim], lambda c, *_: col * (1.0 + 0.05 * hash3(c * 53.0)), start=mid - n * th, end=mid + n * th)


def midline_fin(m, pts, th, col, mid=None):
    rim = [(0.0, y, z) for z, y in pts]
    if mid is None:
        mid = np.mean(rim, axis=0)
    else:
        mid = (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col)


def dorsal(m, level):
    pts = DORSAL if level == 0 else [DORSAL[i] for i in DORSAL_FAR]
    midline_fin(m, pts, 0.0012, FIN)


def anal(m, level):
    midline_fin(m, ANAL, 0.0010, FIN)


def tail(m, level):
    pts = TAIL if level == 0 else [TAIL[i] for i in TAIL_FAR]
    midline_fin(m, pts, 0.0016, FIN, mid=TAIL_MID)


# Paired fins: root (the side of the body, sunk in), then rim points along the
# fin, laid out from the root along `run` (back, out and down) and `across`.
# The side panel lays the pectorals back along the flank; the front and top
# panels spread them out and down. Here they stand out about 30 degrees.
PECTORAL = dict(root=(0.018, 0.053, -0.086), run=(0.45, -0.25, 0.86), length=0.040, chord=0.009)
PELVIC = dict(root=(0.010, 0.040, -0.016), run=(0.30, -0.60, 0.74), length=0.026, chord=0.007)


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    run = unit(np.array(fin["run"]) * s3)
    up = unit(UP - run * (UP @ run))
    L, ch = fin["length"], fin["chord"]
    rim = [root + up * ch * 0.5, root + run * L * 0.55 + up * ch * 0.35, root + run * L,
           root + run * L * 0.60 - up * ch * 0.15, root - up * ch * 0.5]
    if level:
        rim = [rim[0], rim[2], rim[4]]
    normal = np.cross(run, up)
    lens(m, rim, root + run * L * 0.35, normal, 0.0008, FIN)


# ------------------------------------------------------------------ eyes
# Big and black, high on the head behind the mouth (the side panel), facing out
# and a little forward: five points round a low dome, and a point inside.

EYE_AT = (0.0, 0.0832, -0.1245)
EYE_R = 0.0050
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


def spots(m, level, BV, BT):
    """A row of small dark spots on each flank (the sardine's), cast in from
    the side: a rim of SPOT_SIDES points sunk under the skin, so no edge
    shows, round a point standing just proud of it. SPOT_SIDES faces each."""
    for z, y in SPOTS:
        for side in (-1, 1):
            d = np.array([side, 0.0, 0.0])
            c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.1, -d)
            if c is None:
                continue
            tt = unit(np.array([0.0, 0.0, -1.0]) - n * (-n[2]))
            vv = unit(np.cross(n, tt))
            if vv @ UP < 0:
                vv = -vv
            r = SPOT_R
            rim = []
            for q in range(SPOT_SIDES):
                a = 2 * math.pi * q / SPOT_SIDES + math.pi / 2
                rim.append(c + tt * math.cos(a) * r * 1.2 + vv * math.sin(a) * r - n * 0.0001)
            skin(m, [np.array(rim)], lambda *_: SPOT, end=c + n * 0.0004)


SPOT_R = 0.0040
SPOT_SIDES = 3

# ------------------------------------------------------------------ rig
# library/creatures/herring.json "rig" (plan "fish"): body and tail. The tail
# joint is where the body narrows to the stock, behind the anal fin's front;
# the blend runs on to the stock so the rear of the body bends in a curve.
# Joints in traced metres; blends in game metres (export.py reads them on the
# scaled model).

BONES = [
    ("body", None, (0.0, 0.076, -0.040), 0.0),
    ("tail", "body", (0.0, 0.078, 0.045), 0.050),
]

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    """The herring at rest, straight. No head bone, so head_turn does nothing."""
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

    # the body's skin is one chain split at the tail joint; nothing else is
    # tagged plain "body", so export.py takes the body's axis toward the tail
    add("body", "body+tail", body)
    add("eyes", "body:rigid", eyes, *parts["body"])
    if SPOTS and level == 0:
        add("spots", "body:rigid", spots, *parts["body"])
    add("dorsal", "body:rigid", dorsal)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    if PELVICS and (level == 0 or PELVIC_FAR):
        add("pelv_l", "body:rigid", paired, -1, PELVIC)
        add("pelv_r", "body:rigid", paired, 1, PELVIC)
    add("anal", "body+tail", anal)
    add("tail", "tail", tail)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


PELVICS = True       # the sardine drops them to pay for its spots
PELVIC_FAR = False   # too small to see at the far level

# views.py's eye.png aims here: an axis through the eyes' height
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.06])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.1575])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 4)} .. {np.round(V.max(0), 4)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
