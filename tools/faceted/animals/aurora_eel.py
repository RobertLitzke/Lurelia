"""Aurora eel: a huge glowing eel that swims through the night sky (and the sea)
of Kaldvik and Jokulgil.

From its sheet (refs/aurora_eel_sheet.jpg, 2026-12-18): a long round-bodied eel,
a pointed salmon-pink head with a green eye and a long mouth, a low pink
dorsal fin from behind the head to the tail tip and an anal fin along the back
half, small pectorals behind the gill, and the body in a patchwork of iridescent
facets: pink, rose, mint, teal, slate and plum, all of it glowing.

The rig is a ray's (`plan: ray`) with no wings: a root `body` and a chain of six
tail bones down the body, which motors::undulate runs a wave down when it flies
(`undulate`) or swims (`school`). The body is one skin tagged with the whole
chain; the fins are its own ring points (a crest on top, a keel below). Tables are
fractions of the length from the nose; the model is built 12 m long, nose at -z,
the middle of its length at the origin. It is twice as long
as the first 6 m build, glowing all over (no grey or brown panels), and winding from
side to side rather than corkscrewing, so the chain has twelve bones. Its girth stays
near the first build's: heights and widths are fractions of `G`, not of `L`.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403
import _tube  # noqa: E402

NAME = "aurora_eel"
TITLE = "Aurora eel"
GAME_CREATURE = "aurora_eel"
L = 12.0         # nose to tail tip, metres
G = 8.5          # the girth tables' length: the first 6 m eel, stouter so the 12 m one isn't a whip
CY = 0.62        # the body's centre line above the pivot's ground
SCALE = 1.0
REFS = {}
ORGANIC = 0.8

# medians and a k-means of the sheet's side panel
PINK = rgb(231, 170, 196)
ROSE = rgb(192, 117, 153)
MINT = rgb(166, 220, 185)
TEAL = rgb(109, 172, 149)
SLATE = rgb(96, 150, 220)    # was a grey slate; now a glowing blue
PLUM = rgb(150, 96, 210)     # was a dark plum; now violet
MAUVE = rgb(200, 130, 220)   # was a brown mauve; now lilac
PALE = rgb(200, 186, 236)    # was grey; now pale lavender
HEAD = rgb(221, 150, 143)
JAW = rgb(214, 186, 236)
MOUTH = rgb(120, 60, 130)
FIN = rgb(220, 140, 178)
EYE = rgb(60, 150, 116)
ACCENTS = [EYE, MOUTH]

GLOWS = {"PINK": 1.2, "ROSE": 1.1, "MINT": 1.5, "TEAL": 1.2, "SLATE": 1.2, "PLUM": 1.1, "MAUVE": 1.2,
         "PALE": 1.1, "HEAD": 1.1, "JAW": 1.0, "FIN": 1.3, "EYE": 1.0, "MOUTH": 0.6}
_NAMED = {k: globals()[k] for k in GLOWS}


def glow(c):
    table = np.array(list(_NAMED.values()), float)
    g = np.array([GLOWS[k] for k in _NAMED])
    return float(g[np.abs(table - np.asarray(c, float)).sum(1).argmin()])


# f (from the nose), half-height, half-width, dorsal fin, anal fin, centre drop: fractions of G
STATIONS = [
    (0.000, 0.004, 0.004, 0.000, 0.000, 0.012),
    (0.020, 0.020, 0.018, 0.000, 0.000, 0.008),
    (0.050, 0.036, 0.034, 0.000, 0.000, 0.004),
    (0.090, 0.048, 0.046, 0.000, 0.000, 0.000),
    (0.140, 0.055, 0.058, 0.000, 0.000, 0.000),   # the cheeks, wider than the body
    (0.200, 0.058, 0.060, 0.006, 0.000, 0.000),   # the gill; the dorsal fin starts
    (0.260, 0.058, 0.052, 0.022, 0.000, 0.000),
    (0.350, 0.056, 0.048, 0.030, 0.004, 0.000),
    (0.450, 0.053, 0.044, 0.032, 0.016, 0.000),
    (0.550, 0.049, 0.040, 0.032, 0.022, 0.000),
    (0.650, 0.044, 0.034, 0.031, 0.024, 0.000),
    (0.750, 0.038, 0.028, 0.030, 0.024, 0.000),
    (0.850, 0.030, 0.020, 0.028, 0.022, 0.000),
    (0.930, 0.020, 0.012, 0.022, 0.017, 0.000),
    (0.980, 0.010, 0.006, 0.012, 0.010, 0.000),
]
TIP_F = 1.0
# The head's rings at the first build's spacing in metres (halved as fractions), then
# rings 0.025 apart down the body: at least three a bone, so it bends smoothly.
RING_F = [0.0075, 0.0175, 0.03, 0.045, 0.06, 0.0775, 0.095, 0.115, 0.14] + [round(0.165 + 0.025 * i, 4) for i in range(33)]
EYE_F = 0.036
HEAD_F = 0.095   # where the head's colours end (0.19 of the 6 m build)


def at(f):
    """The girth tables at f of this eel's length. The first 0.2 of the 6 m table (the
    head and gill) keeps its length in metres; the rest stretches over what is left."""
    g = f * L / G if f * L < 0.2 * G else 0.2 + (f - 0.2 * G / L) / (1 - 0.2 * G / L) * 0.8
    fs = [s[0] for s in STATIONS]
    return [float(np.interp(g, fs, [s[i] for s in STATIONS])) for i in range(1, 6)]


def zf(f):
    return (f - 0.5) * L


def half_ring(f, level):
    hh, hw, df, af, drop = (v * G for v in at(f))
    cy = CY - drop
    if level == 0:
        pts = [(0.0, cy + hh), (0.55 * hw, cy + 0.85 * hh), (0.92 * hw, cy + 0.40 * hh),
               (hw, cy - 0.10 * hh), (0.75 * hw, cy - 0.70 * hh), (0.0, cy - hh)]
    else:
        pts = [(0.0, cy + hh), (0.70 * hw, cy + 0.70 * hh), (0.95 * hw, cy - 0.25 * hh),
               (0.30 * hw, cy - 0.95 * hh), (0.0, cy - hh)]
    return pts


def iridescent(c):
    """The patchwork: broad bands of pink, green and violet that wander along the
    body and round it, every face its own shade within its band."""
    x, y, z = c
    f = z / L + 0.5
    hh, hw, df, af, drop = (v * G for v in at(f))
    cy = CY - drop
    if f < HEAD_F:
        # the head: salmon on top, pale lavender under the jaw, a dark mouth line
        rel = (y - cy) / max(hh, 1e-3)
        if f < 0.0175 and abs(rel + 0.1) < 0.3:
            return MOUTH
        col = JAW if rel < -0.2 else HEAD
        return mix(col, PINK, 0.35 * hash3(c * 7.0))
    k = hash3(np.round(c * 3.0, 0) * 1.3)  # patches a few faces across
    band = math.sin(2 * math.pi * (4.4 * f + 0.9 * (y - cy) / max(hh, 1e-3) * 0.25) + 0.8 * x / max(hw, 1e-3)) + 1.2 * (k - 0.5)
    low = (y - cy) / max(hh, 1e-3) < -0.45
    if band > 0.35:
        col = MINT if hash3(c * 11.0) > 0.4 else TEAL
    elif band > -0.75:
        col = PINK if hash3(c * 13.0) > 0.45 else ROSE
    else:
        col = (SLATE, PLUM, MAUVE)[int(hash3(c * 17.0) * 2.999)]
    if low:
        col = mix(col, (PLUM if band < -0.75 else PALE), 0.35)
    return col


def body(m, level):
    fs = RING_F if level == 0 else RING_F[::2] + [RING_F[-1]] * (len(RING_F) % 2 == 0)
    rings = [np.array([(x, y, zf(f)) for x, y in full_ring(half_ring(f, level))]) for f in fs]
    hh0, *_ = at(0.0)
    nose = (0.0, CY - STATIONS[0][5] * G, zf(0.0))
    tail = (0.0, CY, zf(TIP_F))
    skin(m, rings, lambda c, *_: iridescent(c), start=nose, end=tail, jitter=0.0, organic=ORGANIC if level == 0 else 0.0)


def crest(m, level, top):
    """The dorsal (top) or anal fin: a thin lens standing on the body's midline,
    its foot sunk in the body, from where the table starts it to the tail tip."""
    k = 3 if top else 4
    f0 = 0.10 if top else 0.27
    fs = [f for f in RING_F if f >= f0] + [0.995]
    if level:
        fs = fs[::2] + ([fs[-1]] if len(fs) % 2 == 0 else [])
    rings = []
    for f in fs:
        hh, hw, df, af, drop = (v * G for v in at(f))
        h = df if top else af
        sgn = 1.0 if top else -1.0
        root = CY - drop + sgn * (hh - 0.012 * G)
        edge = CY - drop + sgn * (hh + max(h, 0.004 * G))
        t = 0.010 * G * (0.4 + 0.6 * min(1.0, h / (0.02 * G) + 0.2))
        rings.append(np.array([(0.0, root, zf(f)), (t, root + sgn * 0.6 * (edge - root), zf(f)),
                               (0.0, edge, zf(f)), (-t, root + sgn * 0.6 * (edge - root), zf(f))]))
    fin_col = lambda c, i, j: mix(FIN, PINK if top else ROSE, 0.5 * hash3(c * 5.0))
    skin(m, rings, fin_col, start="flat", end=(0.0, CY, zf(1.0)))


def disc(c, n, r, k):
    """A flat k-gon of radius r round c facing n, as a closed shallow cone."""
    n = unit(n)
    u = unit(np.cross(n, [0.0, 1.0, 0.0]))
    v = np.cross(n, u)
    V = [c + r * (math.cos(a) * u + math.sin(a) * v) for a in np.arange(k) * 2 * math.pi / k]
    V += [c + n * r * 0.25, c - n * r * 0.4]
    T = [(i, (i + 1) % k, k) for i in range(k)] + [((i + 1) % k, i, k + 1) for i in range(k)]
    return np.array(V), T


EYE_BODY = []


def eyes(m, level):
    hh, hw, *_ = (v * G for v in at(EYE_F))
    V0, T0 = EYE_BODY
    for side in (1, -1):
        aim = np.array([side * hw, CY + hh * 0.42, zf(EYE_F)])
        o = aim + np.array([side * 1.0, 0.0, 0.0])
        hit, n = surface_hit(V0, T0, o, unit(aim - o))
        if hit is None:
            continue
        n = unit(n + np.array([0.0, 0.25, -0.35]))  # turned a little up and forward
        V, T = disc(hit + n * 0.006, n, 0.075, 6 if level == 0 else 4)
        m.add(V, T, [EYE] * len(T))
        V, T = disc(hit + n * 0.016, n, 0.035, 4)
        m.add(V, T, [MOUTH] * len(T))


def fins(m, level):
    hh, hw, *_ = (v * G for v in at(0.105))
    for side in (1, -1):
        base = np.array([side * hw * 0.8, CY - 0.25 * hh, zf(0.1025)])
        tip = base + np.array([side * 0.12, -0.06, 0.32])
        V, T, _ = _tube.leaf(base, tip, 0.12, 0.015, wdir=(0.0, 1.0, 0.0))
        m.add(V, T, [FIN] * len(T))


VOX = 6.0 / 32.0
CHAIN = [f"t{i}" for i in range(1, 13)]
BONE_F = {"body": 0.14, **{b: round(0.20 + 0.062 * i, 3) for i, b in enumerate(CHAIN)}}
BONES = [("body", None, (0.0, CY, zf(BONE_F["body"])), 0.0)]
BONES += [(b, ("body" if i == 0 else CHAIN[i - 1]), (0.0, CY, zf(BONE_F[b])), 0.35) for i, b in enumerate(CHAIN)]
HEAD_FOCUS = (0.0, CY, zf(0.08))
CARRY = []

RANGES = {}
TAGS = []
JOINTS = {}


def build(level=0, head_turn=0.0, rest=False):
    m = Model()
    chain = "+".join(["body"] + CHAIN)
    mb = Model()
    body(mb, level)
    Vb, Tb, _ = mb.arrays()
    EYE_BODY[:] = [Vb, Tb]
    for name, fn, tag in (("body", body, chain), ("dorsal", lambda m, lv: crest(m, lv, True), chain),
                          ("anal", lambda m, lv: crest(m, lv, False), chain), ("eyes", eyes, "body:rigid"),
                          ("fins", fins, "body:rigid")):
        a = m.nv
        m.tag = tag
        fn(m, level)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
