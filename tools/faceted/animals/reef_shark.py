"""Grey reef shark, traced from refs/reef_shark_sheet.jpeg (the user's four-view
sheet, 2576x1449: front top-left, side top-right, top bottom-left, 3/4
bottom-right).

Built on the herring's plan (animals/herring.py): a body of rings with the
countershading painted by span, every fin a thin lens (one rim ring capped by
a point either side of its middle), a small black eye of five points. What a
shark adds:

- a six-point half-profile (spine, the back's lower edge, the widest point,
  the white belly's edge, the belly's flat, the keel). The white edge is a
  ring point placed per ring from the side panel, so grey back and white
  belly meet along a line with no cuts;
- a tall falcate first dorsal, a small second dorsal and anal fin, long
  swept pectorals, small pelvics, and a heterocercal tail (the upper lobe
  longer, with its subterminal notch);
- gill slits: thin dark strips cast onto the flank and lifted 2 mm, four
  faces each, and a dark mouth line the same way;
- the fins' dark margins (the caudal's trailing edge, the tips of the
  pectorals, second dorsal and anal fin) painted by rim segment.

Traced at the voxel reef shark's size: 1.48 m from the snout to the upper
lobe's tip (the voxel model is 1.48 m long, 0.68 m tall with its fins; a real
grey reef shark is 1.5-1.9 m), so SCALE is 1. The body's axis sits 0.30 m up,
where the voxel one's does, x and z centred as compare.py centres it.

The game's fish plan (crates/lur_play/src/creatures/swim.rs) has two bones,
body and tail. It yaws the tail bone sin(wag) by 0.35-0.6 rad. The body skin
is one chain split at the tail joint, just behind the pelvic fins, with a
long blend so the rear half of the body bends in a curve and the tail fin
sweeps with it.

The sixgill (animals/sixgill_shark.py) is this module with its tables
swapped (_form.swapped): build() and the part functions read them as
globals when they run.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "reef_shark"
TITLE = "Grey reef shark"
GAME_CREATURE = "reef_shark"
SCALE = 1.0
ORGANIC = 1.0
HEAD_FOCUS = (0.0, 0.32, -0.55)  # after SCALE

REFS = {
    "side": dict(image="refs/reef_shark_sheet.jpeg", crop=(1320, 170, 2480, 650), nose_px=26, rump_px=1131,
                 ground_px=470, nose_z=-0.74, length=1.48, bg="corner"),
    # The top panel spreads the pectorals flat and curves the tail stock to
    # one side: only the body's widths are taken from it.
    "top": dict(image="refs/reef_shark_sheet.jpeg", crop=(190, 800, 1310, 1400), nose_px=17, rump_px=1097,
                mid_px=301, nose_z=-0.74, length=1.48, bg="rows"),
}

# ------------------------------------------------------------------ colours
# Medians over the side panel, pulled toward the library's (112, 120, 126)
# grey and (236, 236, 230) belly. The sheet's warm tan on the mid flank is its
# lighting, kept only as a faint warmth.
BACK = rgb(108, 114, 120)       # the back, darkest along the spine
SHARK = rgb(132, 134, 136)      # the upper flank
FLANK = rgb(150, 148, 144)      # the flank down to the belly's edge
BELLY = rgb(228, 228, 220)      # the white belly
FIN = rgb(126, 122, 120)        # the fins
FIN_DARK = rgb(52, 50, 50)      # their dark margins
SLIT = rgb(40, 38, 38)          # gill slits and the mouth
EYE = rgb(16, 14, 14)
ACCENTS = [EYE]

# ------------------------------------------------------------------ body
# Rings along z, snout to tail stock: (z, top, bottom, half-width, white
# edge's height). Tops and bottoms from the side panel (under the fins
# interpolated), half-widths from the top panel, the white edge from where
# the side panel's grey meets the belly's white.
BODY = [
    (-0.705, 0.320, 0.274, 0.050, 0.290),
    (-0.650, 0.346, 0.242, 0.084, 0.270),
    (-0.570, 0.374, 0.208, 0.108, 0.255),
    (-0.470, 0.404, 0.180, 0.131, 0.242),
    (-0.370, 0.426, 0.164, 0.141, 0.234),
    (-0.270, 0.440, 0.156, 0.147, 0.230),
    (-0.170, 0.452, 0.153, 0.143, 0.230),
    (-0.070, 0.440, 0.155, 0.126, 0.236),
    (0.030, 0.418, 0.163, 0.104, 0.246),
    (0.130, 0.394, 0.178, 0.086, 0.262),
    (0.230, 0.374, 0.197, 0.066, 0.278),
    (0.330, 0.352, 0.230, 0.048, 0.292),
    (0.430, 0.334, 0.257, 0.034, 0.300),
]
BODY_FAR = (0, 1, 3, 5, 7, 9, 11, 12)
PROFILE_FAR = (0, 1, 2, 3, 5)   # far level: drops the belly's flat
NOSE = (0.0, 0.300, -0.745)
BODY_END = (0.0, 0.298, 0.500)
UPPER, WIDEST = 0.26, 0.47      # the back's lower edge and the widest point, as a share of the depth from the top
BELLY_FLAT = 0.84


def section(top, bot, w, edge, level=0):
    """Half-profile, spine to keel: points on a superellipse through the top,
    the widest point and the keel, at the heights of the profile's points."""
    d = top - bot
    fe = (top - edge) / d
    fw = min(WIDEST, fe - 0.14)
    fu = min(UPPER, fw - 0.14)
    fb = max(BELLY_FLAT, fe + 0.12)
    yw = top - fw * d
    pts = []
    for f in (0.0, fu, fw, fe, fb, 1.0):
        y = top - f * d
        if y >= yw:
            u, n = (y - yw) / max(top - yw, 1e-6), 2.2
        else:
            u, n = (yw - y) / max(yw - bot, 1e-6), 2.6   # a flatter belly
        u = min(max(u, 0.0), 1.0)
        pts.append((w * (1 - u ** n) ** (1 / n), y))
    pts[0], pts[-1] = (0.0, top), (0.0, bot)
    return pts if level == 0 else [pts[i] for i in PROFILE_FAR]


# the colour of each span down the half-profile at the near level
SPAN_COLOURS = ["BACK", "SHARK", "FLANK", "BELLY", "BELLY"]
_SPAN = [10, list(range(5))]


def body_colour(c, i, j):
    k, spans = _SPAN
    b = j if j < k // 2 else k - 1 - j
    name = SPAN_COLOURS[spans[min(b, len(spans) - 1)]]
    col = globals()[name]
    x, y, z = c
    if name == "BACK":
        col = mix(col, SHARK, 0.35 * smooth(-0.45, -0.70, z))   # the snout's top a little lighter
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in BODY_FAR]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, e, level))])
             for z, top, bot, w, e in rows]
    keep = list(range(6)) if level == 0 else list(PROFILE_FAR)
    # each span at this level takes the colour of the near span at its upper end
    _SPAN[:] = [len(rings[0]), keep[:-1]]
    skin(m, rings, body_colour, start=NOSE, end=BODY_END, jitter=0.0015 if level == 0 else 0.0, seed=1,
         organic=ORGANIC)


# ------------------------------------------------------------------ fins
# Each fin is one rim ring, closed by a point either side of its middle: a
# thin lens. Rims are (z, y) in the midline plane for the dorsal, anal and
# tail fins, from the side panel; roots sunk a centimetre or two into the
# body. DARK lists the rim segments (from point i to i+1) painted as the dark
# margin.

DORSAL1 = [(-0.215, 0.432), (-0.150, 0.510), (-0.100, 0.563), (-0.060, 0.592), (-0.036, 0.602),
           (-0.032, 0.530), (-0.022, 0.470), (0.017, 0.428), (-0.060, 0.418)]
DORSAL1_FAR = (0, 2, 4, 6, 7, 8)
DORSAL1_TH = 0.011
DORSAL1_DARK = ()
DORSAL2 = [(0.262, 0.352), (0.300, 0.383), (0.342, 0.400), (0.346, 0.372), (0.373, 0.343), (0.330, 0.338)]
DORSAL2_FAR = (0, 2, 4, 5)
DORSAL2_TH = 0.004
DORSAL2_DARK = (2,)
ANAL = [(0.282, 0.228), (0.312, 0.206), (0.346, 0.188), (0.350, 0.214), (0.383, 0.246), (0.330, 0.245)]
ANAL_FAR = (0, 2, 4, 5)
ANAL_TH = 0.004
ANAL_DARK = (2,)
# Upper lobe's leading edge to its tip, the subterminal notch, the trailing
# edge down to the fork, the lower lobe's tip and its leading edge back to
# the stock.
CAUDAL = [(0.425, 0.326), (0.503, 0.352), (0.570, 0.400), (0.637, 0.463), (0.738, 0.526), (0.704, 0.445),
          (0.674, 0.440), (0.650, 0.400), (0.604, 0.335), (0.560, 0.265), (0.572, 0.200), (0.600, 0.124),
          (0.557, 0.148), (0.503, 0.200), (0.450, 0.252), (0.425, 0.272)]
CAUDAL_FAR = (0, 2, 4, 6, 8, 9, 11, 13, 15)
CAUDAL_MID = (0.520, 0.300)
CAUDAL_TH = 0.010
CAUDAL_DARK = (4, 5, 6, 7, 8, 9, 10, 11)


def lens(m, rim, mid, normal, th, col, dark=(), level=0):
    rim = np.asarray(rim, float)
    mid = np.asarray(mid, float)
    n = unit(np.asarray(normal, float))
    k = len(rim)

    def colour(c, i, j):
        base = FIN_DARK if j in dark else col
        return base * (1.0 + 0.05 * hash3(c * 53.0))
    skin(m, [rim], colour, start=mid - n * th, end=mid + n * th)


def _far(pts, keep, dark, level):
    """The rim at this level and its dark segments renumbered: a kept segment
    is dark if any near segment it spans is."""
    if level == 0 or keep is None:
        return pts, dark
    idx = list(keep)
    out = []
    for q in range(len(idx)):
        a, b = idx[q], idx[(q + 1) % len(idx)]
        span = range(a, b) if b > a else list(range(a, len(pts))) + list(range(0, b))
        if any(s in dark for s in span):
            out.append(q)
    return [pts[i] for i in idx], tuple(out)


def midline_fin(m, level, pts, keep, th, col, dark=(), mid=None):
    pts, dark = _far(pts, keep, dark, level)
    rim = [(0.0, y, z) for z, y in pts]
    if mid is None:
        mid = np.mean(rim, axis=0)
    else:
        mid = (0.0, mid[1], mid[0])
    lens(m, rim, mid, (1.0, 0.0, 0.0), th, col, dark)


def dorsal1(m, level):
    midline_fin(m, level, DORSAL1, DORSAL1_FAR, DORSAL1_TH, FIN, DORSAL1_DARK)


def dorsal2(m, level):
    midline_fin(m, level, DORSAL2, DORSAL2_FAR, DORSAL2_TH, FIN, DORSAL2_DARK)


def anal(m, level):
    midline_fin(m, level, ANAL, ANAL_FAR, ANAL_TH, FIN, ANAL_DARK)


def caudal(m, level):
    midline_fin(m, level, CAUDAL, CAUDAL_FAR, CAUDAL_TH, FIN, CAUDAL_DARK, mid=CAUDAL_MID)


# Paired fins: a wing laid out from the root (inside the flank) along `run`
# (out, down and back) with its chord along `fwd` (the leading edge's side).
# The pectorals: from the front panel they stand out and down about 20
# degrees, from the top panel they sweep back to tips 0.36 m out, from the
# side the tip is level with the belly's lowest point less 0.13 m.
PECTORAL = dict(root=(0.085, 0.192, -0.285), tip=(0.360, 0.050, -0.170), chord=0.170, th=0.008,
                lead=0.50, trail=0.10, dark=(1, 2))
PELVIC = dict(root=(0.030, 0.178, 0.135), tip=(0.075, 0.140, 0.205), chord=0.070, th=0.004,
              lead=0.36, trail=0.02, dark=(1, 2))


def paired(m, level, side, fin):
    s3 = np.array([side, 1.0, 1.0])
    root = np.array(fin["root"]) * s3
    tip = np.array(fin["tip"]) * s3
    run = tip - root
    L = np.linalg.norm(run)
    run = run / L
    fwd = unit(np.array([0.0, 0.0, -1.0]) - run * (-run[2]))
    ch = fin["chord"]
    # leading root, the leading edge's convex middle, the tip, the trailing
    # edge's concave middle, the trailing root
    rim = [root + fwd * ch * 0.55,
           root + run * L * 0.50 + fwd * ch * fin["lead"],
           tip,
           root + run * L * 0.55 - fwd * ch * fin["trail"],
           root - fwd * ch * 0.45]
    dark = fin["dark"]
    if level:
        rim, dark = [rim[0], rim[2], rim[4]], (1,)
    normal = np.cross(run, fwd) * side
    if normal @ UP < 0:
        normal = -normal
    lens(m, rim, root + run * L * 0.30, normal, fin["th"], FIN, dark)


# ------------------------------------------------------------------ eyes
# Small, round and black, on the side of the head over the mouth's corner
# (the side panel), facing out and a little forward: five points round a low
# dome, and a point inside.
EYE_AT = (0.0, 0.302, -0.598)
EYE_R = 0.0115
EYE_LOOK = (0.95, 0.05, -0.30)


def eyes(m, level, BV, BT):
    n_pts = 6 if level == 0 else 4
    for side in (-1, 1):
        _, y, z = EYE_AT
        d = np.array([side, 0.0, 0.0])
        c, n = surface_hit(BV, BT, np.array([0.0, y, z]) + d * 0.5, -d)
        look = unit(np.array(EYE_LOOK) * np.array([side, 1.0, 1.0]))
        o = unit(n + look)
        tt = unit(np.array([0.0, 0.0, -1.0]) - o * (-o[2]))
        vv = unit(np.cross(o, tt))
        if vv @ UP < 0:
            vv = -vv
        rim = []
        for q in range(n_pts):
            a = 2 * math.pi * q / n_pts + math.pi / 2
            p = c + tt * math.cos(a) * EYE_R + vv * math.sin(a) * EYE_R
            h, _ = surface_hit(BV, BT, p + o * 0.1, -o)
            rim.append(p if h is None else h)
        # level the rim to within 1.5 mm of its highest point, so a facet
        # ridge of the head under the eye can't poke through it
        hs = [float((q - c) @ o) for q in rim]
        top = max(hs)
        rim = [q + o * (max(hq, top - 0.0015) - hq + 0.0012) for q, hq in zip(rim, hs)]
        skin(m, [np.array(rim)], lambda *_: EYE, start=c - o * 0.008, end=c + o * (top + 0.0040))


# ------------------------------------------------------------------ gill slits, mouth
# Each a thin strip from (z, y) at its top to (z, y) at its bottom, cast in
# from the side: a four-point rim sunk 1 mm under the skin and a ridge point
# lifted 2 mm, four faces. The slits lean back at the top, as the side panel
# draws them.
GILLS = [((-0.405, 0.312), (-0.410, 0.238)), ((-0.378, 0.314), (-0.385, 0.232)),
         ((-0.352, 0.314), (-0.362, 0.228)), ((-0.326, 0.312), (-0.340, 0.226)),
         ((-0.302, 0.308), (-0.322, 0.226))]
GILL_W = 0.0060
# the mouth's corner back along the underside of the head, low on its side
MOUTH = ((-0.680, 0.250, 0.030), (-0.565, 0.226, 0.075))   # (z, y, x) at the front and at the corner
MOUTH_W = 0.0045


def strip(m, BV, BT, a, b, w, out):
    """A dark strip on the body from a to b (3D points off the surface), each
    cast onto it along -out."""
    ca, _ = surface_hit(BV, BT, a + out * 0.4, -out)
    cb, _ = surface_hit(BV, BT, b + out * 0.4, -out)
    if ca is None or cb is None:
        return
    mid = (ca + cb) / 2
    cm, n = surface_hit(BV, BT, mid + out * 0.4, -out)
    if cm is None:
        return
    t = unit(cb - ca)
    s = unit(np.cross(n, t))
    rim = [ca - n * 0.001, cm + s * w - n * 0.001, cb - n * 0.001, cm - s * w - n * 0.001]
    rim = [p for p in rim]
    skin(m, [np.array(rim)], lambda *_: SLIT, end=cm + n * 0.002)


def gills(m, level, BV, BT):
    for side in (-1, 1):
        out = np.array([side, 0.0, 0.0])
        for (z0, y0), (z1, y1) in GILLS:
            strip(m, BV, BT, np.array([0.0, y0, z0]), np.array([0.0, y1, z1]), GILL_W, out)


def mouth(m, level, BV, BT):
    (z0, y0, x0), (z1, y1, x1) = MOUTH
    for side in (-1, 1):
        out = unit(np.array([side * 0.55, -1.0, 0.0]))
        strip(m, BV, BT, np.array([side * x0, y0, z0]), np.array([side * x1, y1, z1]), MOUTH_W, out)


# ------------------------------------------------------------------ rig
# library/creatures/reef_shark.json "rig" (plan "fish"): body and tail. The
# tail joint is just behind the pelvic fins, where the body has narrowed to
# two thirds of its depth; the blend runs on most of the way to the stock so
# the rear half bends in a curve. Joints in traced metres; blends in game
# metres (export.py reads them on the scaled model).
BONES = [
    ("body", None, (0.0, 0.300, -0.200), 0.0),
    ("tail", "body", (0.0, 0.300, 0.100), 0.300),
]

RANGES = {}
TAGS = []
JOINTS = {}
PELVIC_FAR = True


def build(level=0, head_turn=0.0, rest=False):
    """The shark at rest, straight. No head bone, so head_turn does nothing."""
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

    RANGES.clear()
    # the body's skin is one chain split at the tail joint; nothing else is
    # tagged plain "body", so export.py takes the body's axis toward the tail
    add("body", "body+tail", body)
    add("eyes", "body:rigid", eyes, *parts["body"])
    if level == 0:
        add("gills", "body:rigid", gills, *parts["body"])
        add("mouth", "body:rigid", mouth, *parts["body"])
    if DORSAL1:
        add("dorsal1", "body+tail", dorsal1)
    if DORSAL2:
        add("dorsal2", "body+tail", dorsal2)
    add("pect_l", "body:rigid", paired, -1, PECTORAL)
    add("pect_r", "body:rigid", paired, 1, PECTORAL)
    if level == 0 or PELVIC_FAR:
        add("pelv_l", "body+tail", paired, -1, PELVIC)
        add("pelv_r", "body+tail", paired, 1, PELVIC)
    if ANAL:
        add("anal", "body+tail", anal)
    add("caudal", "tail", caudal)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


# views.py's eye.png aims here: an axis through the eyes' height
HEAD_BACK = np.array([0.0, EYE_AT[1], -0.40])
HEAD_NOSE = np.array([0.0, EYE_AT[1], -0.745])
EYE_S = (EYE_AT[2] - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a, "verts")
