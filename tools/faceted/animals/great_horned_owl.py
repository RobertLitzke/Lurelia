"""Great horned owl, traced from refs/great_horned_owl_perched.jpeg and
refs/great_horned_owl_flying_sheet.jpeg (the user's two four-view sheets: perched,
and flying with the wings spread).

Started from the eagle (animals/eagle.py): a bird drawn perched upright on
two-bone wings, with folded twins as the heron's. Its rig is the library
owl's (library/creatures/great_horned_owl.json): body, head, two-bone wings,
tail and one-bone legs, with no neck bone, so the head sits on the body and
the neck is the body's top.

- The rest pose is the perched owl with its wings spread. In flight the body
  tips forward by FLY_TIP and the head turns back up by as much
  (anim/flight.rs). The rig's 0.6 left the upright owl leaning back in the
  air; the mesh file's own `fly_tip` (FEED) is FLY_TIP. The wings are built
  level in their own frame and tilted head-up by FLY_TIP about the shoulder.
- The mesh's body is the sleek flying one; the round perched body and the
  folded wings are its twins (build_folded), which the game swaps in as the
  wings fold.
- Its colours are named after the library entry's materials (BODY, HEAD,
  WING, TAIL, LEGS, TALONS, DISC, RING, EYE, PUPIL, TUFTS, BIB, MOTTLE, BARS,
  BEAK): the barn and tawny owls (barn_owl.py, tawny_owl.py) are this module
  with those swapped, TUFTED off, and a FACE, bill and breast MARKS of their own.

Traced at 0.56 m bill tip to tail tip on the perched side view (0.59 m to the
crown, 0.63 m to the tufts); the flying top view at that body length gives a
1.2 m span.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "great_horned_owl"
TITLE = "Great horned owl"
GAME_CREATURE = "great_horned_owl"
HEAD_FOCUS = (0.0, 0.50, -0.12)
SCALE = 1.0
ORGANIC = 1.0
# The rig's fly_tip is 0.6, which left the upright owl leaning back in a
# glide; at 0.7 the body flies about 25 degrees head-up and the tail near
# level, as the flying side view draws it. FEED writes it into the mesh file.
# Feedback, 2026-12-17: bodies and heads flew too upright. At 0.90 the body still
# flew 12 degrees head-up; 1.15 flies it a little nose-down. The face is drawn
# looking ahead on an upright bird, so the head turns back up by most of that
# (FLY_HEAD), the bill a little down.
FLY_TIP = 1.15
FLY_HEAD = 0.75
FEED = {"fly_tip": FLY_TIP, "fly_head": FLY_HEAD}
# The span is short against the body in a glide (1.6 lengths, the sheet's 2.1)
# and the wings thin: the wing past the shoulder and its chord, grown.
SPAN_K = 1.2
TAIL_DROOP = 0.15  # the tail hangs this much steeper, so it flies near level (the full 0.25 put its tip on the ground perched)
TOP_IMAGE = "../../shots/faceted/great_horned_owl/flying_top.png"  # the sheet's top view turned so the head points left
REFS = {
    "side": dict(image="refs/great_horned_owl_perched.jpeg", crop=(1700, 80, 2360, 800), floor_cut=680, nose_px=31,
                 rump_px=637, ground_px=700, nose_z=-0.22, length=0.56, build=dict(wings="folded")),
    # the flying top view (from behind and above), turned a quarter left, at
    # the body's length (0.56 m over 562 px); the model posed as in a glide
    "top": dict(image=TOP_IMAGE, bg="rows", nose_px=25, rump_px=587, mid_px=629, nose_z=-0.305, length=0.5614,
                build=dict(wings="flight")),
}

# The library entry's materials, coloured after the sheet.
BODY = rgb(196, 152, 104)    # the warm buff breast and belly
HEAD = rgb(108, 82, 62)      # crown, nape and back
WING = rgb(110, 82, 60)      # coverts
TAIL = rgb(118, 86, 60)
LEGS = rgb(214, 180, 136)    # feathered legs and toes
TALONS = rgb(36, 31, 28)
DISC = rgb(202, 128, 66)     # the tawny facial disc
RING = rgb(36, 27, 23)       # its thin dark rim
EYE = rgb(246, 194, 36)
PUPIL = rgb(10, 9, 9)
TUFTS = rgb(52, 40, 34)
BIB = rgb(240, 232, 214)     # the white throat, brows and whiskers
MOTTLE = rgb(96, 66, 46)     # the breast's bars and blotches
BARS = rgb(62, 45, 35)       # the bars across the flight feathers and tail
FEATHER_BODY = 0.35          # how much of BODY lightens the upper flight feathers (a hook for forms)
BEAK = rgb(74, 74, 78)
BROW = BIB                   # the line from the bill up to the tufts
WHISKER = BIB                # beside the bill
LID = RING                   # the skin round the eye
CHIN = BIB                   # the face's lower edge, from spoke CHIN_FROM on
CHIN_FROM = 8
BRIDGE = None                # the top of the bridge; None: the crown's colour runs down to the bill
GLINT = rgb(250, 250, 246)   # the catchlight on the pupil
ACCENTS = [EYE, PUPIL, TALONS, RING, BEAK, GLINT]

TUFTED = True   # the barn and tawny owls have none
MARKS = "bars"  # the breast: "bars" (horned), "streaks" (tawny) or "specks" (barn)


def shade(c, k):
    return np.clip(c * k, 0, 1)


# ---------------------------------------------------------------- body
# A spine from under the head down to the vent, perched, nearly upright; at
# each point the depth to the back (up) and to the breast (down) square to it,
# cast onto the side view's outline (the back less the folded wing's lift),
# and the half-width from the front panel less the folded wings. This is the
# round perched body; the flying one is SLEEK of it.
BODY_ROWS = [  # z, y, up, down, half-width
    (-0.067, 0.470, 0.074, 0.058, 0.080),
    (-0.069, 0.422, 0.128, 0.104, 0.114),
    (-0.068, 0.381, 0.163, 0.128, 0.130),
    (-0.055, 0.335, 0.182, 0.136, 0.142),
    (-0.035, 0.285, 0.188, 0.132, 0.145),
    (0.020, 0.190, 0.160, 0.102, 0.134),
    (0.044, 0.150, 0.128, 0.092, 0.120),
    (0.062, 0.112, 0.088, 0.072, 0.092),
]
SLEEK = (0.74, 0.72)  # half-width, depth: the flying sheet's body against the fluffed perched one


def body_half(up, down, w, level=0):
    pts = [(0, up), (0.52 * w, 0.94 * up), (0.86 * w, 0.64 * up), (w, 0.14 * up), (0.97 * w, -0.32 * down),
           (0.80 * w, -0.68 * down), (0.44 * w, -0.93 * down), (0, -down)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5, 7)]


def spine_z(y):
    ys = [r[1] for r in BODY_ROWS][::-1]
    return float(np.interp(y, ys, [r[0] for r in BODY_ROWS][::-1]))


def breast_colour(c):
    """The front's ground colour: the white bib tapering down the middle to a
    cream belly, buff either side. The marks over it are breast_marks()."""
    y, ax = c[1], abs(c[0])
    if MARKS == "specks":
        return mix(BODY, BIB, 0.5 * (1 + hash3(c * 13.0)))
    if MARKS == "streaks":
        return mix(BODY, BIB, 0.42 + 0.35 * smooth(0.10, 0.02, ax) + 0.08 * hash3(c * 13.0))
    if y > 0.412:  # the brown collar between the white chin and the bib
        return mix(HEAD, BODY, 0.45 + 0.2 * hash3(c * 29.0))
    bib = 0.012 + 0.066 * smooth(0.30, 0.42, y)
    if ax < bib and y > 0.29:
        return mix(BIB, BODY, 0.06 * (1 + hash3(c * 29.0)))
    cream = 0.5 * smooth(0.085, 0.02, ax) + 0.12 * (1 + hash3(c * 13.0))
    return mix(BODY, BIB, cream)


def back_colour(c):
    tone = 0.5 + 0.3 * math.sin(math.floor((c[2] * 0.6 + c[1] * 0.8) / 0.035) * 2.4) + 0.2 * hash3(c * 13.0)
    return mix(HEAD, WING, tone)


def body_colour(c, i, j):
    z, y = c[2], c[1]
    back = z - spine_z(y)
    if back > 0.035 or (back > -0.01 and abs(c[0]) < 0.05 and y > 0.40):
        return back_colour(c)
    side = abs(c[0]) > 0.11 and back > -0.03
    if side:  # the flanks, toward the back: darker buff
        return mix(breast_colour(c), HEAD, 0.25)
    return breast_colour(c)


def body(m, level, round_=False):
    rows = BODY_ROWS if level == 0 else [BODY_ROWS[i] for i in (0, 2, 4, 5, 7)]
    if not round_:
        kw, kd = SLEEK
        # the top ring is under the head and stays as it is
        g = [0.4] + [1.0] * (len(rows) - 1)
        rows = [(z, y, up * (1 + (kd - 1) * f), dn * (1 + (kd - 1) * f), w * (1 + (kw - 1) * f))
                for (z, y, up, dn, w), f in zip(rows, g)]
    path = [np.array([0.0, y, z]) for z, y, *_ in rows]
    # the spine is upright, so which way is "up" the frame goes by the back (+z):
    # path_frames' own test turned rings front to back where the spine leans forward
    fr = [(t, u, v) if v[2] > 0 else (t, -u, -v) for t, u, v in path_frames(path, flip_up=False)]
    rings = [place(p, u, v, full_ring(body_half(up, dn, w, level))) for p, (t, u, v), (_, _, up, dn, w) in zip(path, fr, rows)]
    # slid here, not by skin's organic=, which also merges rows and dented the chest
    if level == 0:
        rings = slide_rings([fit_ring(r) for r in rings], 0.5 * ORGANIC, 1)
    skin(m, rings, body_colour, start=path[0] - fr[0][0] * 0.03, end=path[-1] + fr[-1][0] * 0.035,
         jitter=0.002 if level == 0 else 0.0, seed=1)
    breast_marks(m, level, (m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))), round_)


def add_open(m, V, T, C):
    """Open pieces lying on another part, wound already (Model.add turns a
    part by its volume, which means nothing for these)."""
    m.V.append(np.asarray(V, float))
    m.T.append(np.asarray(T, int) + m.nv)
    m.C.extend(C)
    m.tags.extend([m.tag] * len(V))
    m.nv += len(V)


MARK_LIFT = 0.005


def mark_list(round_):
    """Each mark on the breast: angle round from the front (degrees), height,
    outline in metres (across, up), colour. Right side only; mirrored."""
    out = []
    if MARKS == "bars":
        for ph, y, w, h in ((28, 0.386, 0.028, 0.042), (48, 0.378, 0.028, 0.040),
                            (21, 0.345, 0.026, 0.038), (39, 0.337, 0.028, 0.040)):
            out.append((ph, y, [(0, h / 2), (w / 2, h * 0.1), (0, -h / 2), (-w / 2, h * 0.1)], shade(MOTTLE, 0.85)))
        for ph in (12, 33, 54):  # the brown collar between the white chin and the bib
            out.append((ph, 0.411 + 0.0004 * ph, [(-0.021, 0.008), (0.021, 0.008), (0.004, -0.007)], shade(MOTTLE, 0.9)))
        for r in range(7 if round_ else 6):
            y = 0.298 - 0.0245 * r
            for q in range(3):
                ph = 14 + 19 * q + (7 if r % 2 else 0)
                w = 0.036 - 0.003 * q
                out.append((ph, y, [(-w / 2, 0.007), (w / 2, 0.007), (0, -0.008)], MOTTLE))
    elif MARKS == "streaks":
        for r in range(6 if round_ else 5):
            y = 0.392 - 0.043 * r
            for q in range(3 if r else 2):
                ph = (8 if r % 2 else 19) + 21 * q
                h = 0.046
                out.append((ph, y, [(0, h / 2), (0.0065, 0.004), (0, -h / 2), (-0.0065, 0.004)], MOTTLE))
    else:
        for ph, y in ((22, 0.330), (44, 0.352), (36, 0.290), (58, 0.306), (20, 0.250), (50, 0.246), (36, 0.212)):
            s_ = 0.0065
            out.append((ph, y, [(0, s_), (s_, 0), (0, -s_), (-s_, 0)], MOTTLE))
    return out


def breast_marks(m, level, mesh, round_):
    """The breast's pattern: thin flat marks laid on the body's faces, so it
    keeps its rows whatever the facets under it do. The far level has none
    but the horned owl's and tawny's, every other one."""
    BV, BT = mesh
    V, T, C = [], [], []
    marks = mark_list(round_)
    if level:
        marks = [] if MARKS == "specks" else marks[::3]
    kw = 1.0 if round_ else SLEEK[0]
    for ph, y, shape, col in marks:
        for side in (-1, 1):
            pts = []
            for dx, dy in shape:
                a = math.radians(ph) + dx / (0.135 * kw)
                d = np.array([side * math.sin(a), 0.0, -math.cos(a)])
                o = np.array([0.0, y + dy, spine_z(y + dy)])
                p, n = surface_hit(BV, BT, o + d * 0.5, -d)
                if p is None:
                    break
                pts.append(p + n * MARK_LIFT)
            if len(pts) < len(shape):
                continue
            k = len(V)
            V += pts
            out = np.array([side * math.sin(math.radians(ph)), 0.0, -math.cos(math.radians(ph))])
            for q in range(1, len(pts) - 1):
                t = (k, k + q, k + q + 1)
                nn = np.cross(pts[q] - pts[0], pts[q + 1] - pts[0])
                T.append(t if nn @ out > 0 else (t[0], t[2], t[1]))
                C.append(col)
    if T:
        add_open(m, V, T, C)


# ---------------------------------------------------------------- head
# One closed mesh of explicit points: the face (two dished discs round the
# eyes, the brows between them, the bridge the bill grows from, the chin) and
# a cranium lofted back from the face's outer edge, sharing its points, so the
# two can't part. Right half given, x mirrored. The face wraps round the head:
# its outer edge lies 0.11 m behind the bridge.
#
# Round each eye twelve spokes run from the lid out over the dish to the edge
# of the disc: spoke 0 at the bill's root, up over the brow (1-3), round the
# outside (4-8), and back under (9-10) to beside the bill (11).
FACE = dict(
    eye=(0.053, 0.510, -0.160),   # the eye's centre
    look=(0.40, 0.0, -1.0),       # and where it faces
    lid=0.0285, iris=0.0245, pupil=0.0125,  # radii
    lid_top=(0.0185, 0.40),       # the brow cuts the eye's top: height over the centre, slope up outward
    dish=0.008,                   # how deep the disc is hollowed between lid and edge
    # the disc's edge, spoke by spoke
    edge=[(0.012, 0.508, -0.198), (0.027, 0.527, -0.193), (0.045, 0.542, -0.178), (0.071, 0.557, -0.147),
          (0.095, 0.553, -0.114), (0.110, 0.532, -0.096), (0.115, 0.505, -0.090), (0.109, 0.478, -0.096),
          (0.093, 0.459, -0.114), (0.066, 0.449, -0.142), (0.037, 0.456, -0.170), (0.012, 0.478, -0.194)],
    # the band outside it (the brow, the dark rim, the chin), spokes 1-10
    band=[None, (0.018, 0.540, -0.203), (0.038, 0.559, -0.188), (0.066, 0.575, -0.156), (0.100, 0.566, -0.110),
          (0.120, 0.538, -0.086), (0.126, 0.505, -0.080), (0.120, 0.472, -0.086), (0.102, 0.447, -0.104),
          (0.071, 0.433, -0.132), (0.036, 0.428, -0.166), None],
    # the midline: chin, under the bill, the bill's root, forehead, crown's front
    mid=[(0.422, -0.184), (0.470, -0.200), (0.508, -0.207), (0.533, -0.209), (0.560, -0.202), (0.584, -0.178)],
)
# The cranium's girth by z: half-width, above and below HEAD_Y.
HEAD_Y = 0.503
SKULL = [  # z, half-width, above, below
    (-0.110, 0.130, 0.093, 0.084),
    (-0.063, 0.134, 0.090, 0.090),
    (-0.017, 0.124, 0.068, 0.092),
    (0.010, 0.096, 0.038, 0.084),
]
SKULL_BACK = (0.478, 0.026)  # y, z: the nape


def face_colour(part, k, c):
    """`part` is where on the face a triangle lies, k its spoke."""
    n = hash3(c * 37.0)
    if part == "lid":
        return LID
    if part in ("inner", "disc"):
        if k in (10, 11):
            return mix(WHISKER, DISC, 0.10 * (1 + n))
        if k in (0, 1) or (k == 2 and part == "inner"):  # the hollow between eye and brow
            return mix(WHISKER, RING, 0.22 if k else 0.12)
        return mix(DISC, BIB, 0.10 * (1 + n)) if part == "inner" else shade(DISC, 0.92 + 0.10 * n)
    if part == "band":
        if k < 3:
            return BROW
        return RING if k < CHIN_FROM else mix(CHIN, DISC, 0.06 * (1 + n))
    if part == "bridge":
        return mix(WHISKER, DISC, 0.15)
    if part == "root" and BRIDGE is not None:
        return BRIDGE
    if part == "chin":
        return WHISKER
    return crown_colour(c)


def crown_colour(c):
    """Dark flecked crown, warmer mottled sides."""
    n = hash3(c * 43.0)
    if c[1] > 0.548:
        return mix(HEAD, TUFTS, 0.55) if n > 0.0 else mix(HEAD, BODY, 0.22)
    return mix(HEAD, BODY, 0.55) if n > -0.2 else mix(HEAD, TUFTS, 0.15)


def head(m, level):
    F = FACE
    V, T, C = [], [], []

    def pt(p):
        V.append(np.asarray(p, float))
        return len(V) - 1

    core = np.array([0.0, HEAD_Y, -0.045])

    def tri(a, b, c, part, k=0, out=None):
        if len({a, b, c}) < 3:
            return
        P = [V[a], V[b], V[c]]
        cen = sum(P) / 3
        n = np.cross(P[1] - P[0], P[2] - P[0])
        T.append((a, b, c) if n @ (cen - core if out is None else out) > 0 else (a, c, b))
        col = part if isinstance(part, np.ndarray) else face_colour(part, k, cen)
        tone = 0.0 if isinstance(part, np.ndarray) else 0.045 * hash3(cen * 3.3)
        C.append(np.clip(col * (1 + tone), 0, 1))

    spokes = list(range(12)) if level == 0 else [0, 1, 2, 4, 6, 8, 10, 11]
    ns = len(spokes)
    mid = [pt((0.0, y, z)) for y, z in F["mid"]]
    halves = []
    for side in (1, -1):
        mir = np.array([side, 1.0, 1.0])
        o = unit(np.array(F["look"]) * mir)
        lat = unit(X * side - o * (X[0] * side * o[0]))
        up = unit(UP - o * (UP @ o))
        eye = np.array(F["eye"]) * mir
        h0, sl = F["lid_top"]

        def ring(r, lift, n=ns, clip=True):
            pts = []
            for q in range(n):
                th = math.pi - math.radians(30 * spokes[q]) if n == ns else math.pi - 2 * math.pi * q / n
                x_, y_ = r * math.cos(th), r * math.sin(th)
                if clip:
                    y_ = min(y_, h0 * r / F["lid"] + sl * x_)
                pts.append(eye + lat * x_ + up * y_ + o * lift)
            return pts

        S3 = ring(F["lid"], 0.0)
        edge = [np.array(F["edge"][k]) * mir for k in spokes]
        S = [pt(p) for p in S3]
        B = [pt(p) for p in edge]
        band = {k: pt(np.array(F["band"][k]) * mir) for k in spokes if F["band"][k] is not None}
        # the dish
        if level == 0:
            M = [pt(a * 0.52 + b * 0.48 - o * F["dish"] * (0.25 if k in (0, 11) else 1.0)) for a, b, k in zip(S3, edge, spokes)]
            rows = [(S, M, "inner"), (M, B, "disc")]
        else:
            rows = [(S, B, "disc")]
        for a, b, part in rows:
            for q in range(ns):
                r_ = (q + 1) % ns
                k = spokes[q]
                if q % 2:
                    tri(a[q], a[r_], b[r_], part, k), tri(a[q], b[r_], b[q], part, k)
                else:
                    tri(a[q], a[r_], b[q], part, k), tri(a[r_], b[r_], b[q], part, k)
        # the eye, set back inside its lid
        I = [pt(p) for p in ring(F["iris"], -0.0025)]
        np_ = 8 if level == 0 else 6
        P3 = ring(F["pupil"], -0.0008, np_, clip=False)
        for q in range(ns):
            r_ = (q + 1) % ns
            tri(S[q], S[r_], I[q], "lid", 0, o), tri(S[r_], I[r_], I[q], "lid", 0, o)
        cen = pt(eye - o * 0.0008)
        for q in range(ns):  # the iris runs on under the pupil
            tri(I[q], I[(q + 1) % ns], cen, EYE, 0, o)
        P = [pt(p + o * 0.0016) for p in P3]
        for q in range(1, np_ - 1):
            tri(P[0], P[q], P[q + 1], PUPIL, 0, o)
        if level == 0:
            g = F["pupil"]
            a, b, c = (pt(eye + X * x_ * g + up * y_ * g + o * 0.0022) for x_, y_ in ((-0.62, 0.30), (-0.05, 0.72), (-0.02, 0.18)))
            tri(a, b, c, GLINT, 0, o)
        # the band outside the disc
        Bk = dict(zip(spokes, B))
        ks = [k for k in spokes if k in band]
        for a, b in zip(ks[:-1], ks[1:]):
            tri(Bk[a], Bk[b], band[b], "band", a), tri(Bk[a], band[b], band[a], "band", a)
        # chin, bridge, forehead, to the midline
        tri(mid[0], mid[1], Bk[10], "chin"), tri(mid[0], Bk[10], band[10], "band", 11), tri(mid[1], Bk[11], Bk[10], "chin")
        tri(mid[1], mid[2], Bk[11], "bridge"), tri(Bk[11], mid[2], Bk[0], "bridge")
        tri(mid[2], mid[3], Bk[0], "root"), tri(Bk[0], mid[3], Bk[1], "root"), tri(Bk[1], mid[3], band[1], "brow")
        tri(band[1], mid[3], mid[4], "crown"), tri(band[1], mid[4], band[2], "crown"), tri(band[2], mid[4], mid[5], "crown")
        halves.append([band[k] for k in ks[1:]])
    # the cranium, back from the face's outer edge
    loop = [mid[5]] + halves[0] + [mid[0]] + halves[1][::-1]
    zs = [r[0] for r in SKULL]
    prev = loop
    for f, zt in ((0.50, -0.045), (0.95, -0.012), (1.0, 0.010)) if level == 0 else ((0.6, -0.030), (1.0, 0.008)):
        nxt = []
        for i in loop:
            p = V[i]
            z = p[2] + (zt - p[2]) * f
            w, a, b = (float(np.interp(z, zs, [r[q] for r in SKULL])) for q in (1, 2, 3))
            th = math.atan2(p[0] / w, (p[1] - HEAD_Y) / (a if p[1] > HEAD_Y else b))
            sx, sy = math.sin(th), math.cos(th)
            nxt.append(pt((w * math.copysign(abs(sx) ** 0.85, sx) if abs(p[0]) > 1e-9 else 0.0,
                           HEAD_Y + (a if sy > 0 else b) * math.copysign(abs(sy) ** 0.85, sy), z)))
        n = len(loop)
        for q in range(n):
            r_ = (q + 1) % n
            if (min(q, n - 1 - q) % 2 == 0) != (q >= n / 2):
                tri(prev[q], prev[r_], nxt[r_], "skull"), tri(prev[q], nxt[r_], nxt[q], "skull")
            else:
                tri(prev[q], prev[r_], nxt[q], "skull"), tri(prev[r_], nxt[r_], nxt[q], "skull")
        prev = nxt
    back = pt((0.0, *SKULL_BACK))
    for q in range(len(prev)):
        tri(prev[q], prev[(q + 1) % len(prev)], back, "skull")
    m.add(V, T, C)


# The bill: grows out of the bridge between the discs, a keel down its front,
# and hooks over at the tip.
BEAK_PATH = [  # z, y, half-width, half-depth
    (-0.196, 0.516, 0.004, 0.008),
    (-0.204, 0.496, 0.011, 0.013),
    (-0.211, 0.470, 0.0125, 0.015),
    (-0.213, 0.448, 0.0085, 0.011),
]
BEAK_HOOK = np.array([0.0, 0.424, -0.212])


def beak(m, level):
    rows = BEAK_PATH if level == 0 else [BEAK_PATH[i] for i in (0, 2)]
    rings = [np.array([(0.0, y, z - d), (w, y, z - 0.1 * d), (0.0, y, z + d), (-w, y, z - 0.1 * d)]) for z, y, w, d in rows]
    skin(m, rings, lambda c, i, j: mix(shade(BEAK, 1.25), shade(BEAK, 0.6), 0.33 * max(i, 0)), start="flat", end=BEAK_HOOK)


# The ear tufts: from the end of each brow, up, out and back; a dark plume
# with a tawny inner edge, and a shorter tawny one in front of it.
TUFT = [  # base, tip (right side), half-width, half-thickness, tawny
    ((0.080, 0.553, -0.118), (0.139, 0.636, -0.070), 0.021, 0.008, False),
    ((0.064, 0.562, -0.130), (0.116, 0.634, -0.092), 0.014, 0.007, True),
]


def tufts(m, level):
    if not TUFTED:
        return
    for side in (-1, 1):
        mir = np.array([side, 1.0, 1.0])
        for base, tip, w, th, tawny in TUFT if level == 0 else TUFT[:1]:
            b, t = np.array(base) * mir, np.array(tip) * mir
            d = unit(t - b)
            fwd = np.array([0.25 * side, 0.1, -1.0])
            nrm = unit(fwd - d * (fwd @ d))
            wd = unit(np.cross(nrm, d)) * side  # toward the outside
            if wd[0] * side < 0:
                wd = -wd
            rings = [np.array([p + wd * w * k, p + nrm * th, p - wd * w * k, p - nrm * th])
                     for p, k in ((b, 0.75), (b + (t - b) * 0.42, 1.0))]

            def col(c, i, j, b=b, d=d, wd=wd, nrm=nrm, tawny=tawny):
                q = c - b
                if tawny:
                    return mix(DISC, BIB, 0.25) if q @ nrm > 0 else mix(TUFTS, DISC, 0.4)
                return mix(DISC, TUFTS, 0.35) if q @ wd < 0 and q @ nrm > 0 else TUFTS

            skin(m, rings, col, start="flat", end=t)


# ---------------------------------------------------------------- tail
# A short rounded fan from inside the rump, down and back under the folded
# primaries, barred across. It hangs steeper than the sheet's (38 degrees
# below level), so it flies near level once the body tips by FLY_TIP.
TAIL_ROWS = [  # z, y, half-width, half-thickness, droop
    (0.085, 0.210, 0.045, 0.030, 0.000),
    (0.148, 0.161, 0.068, 0.020, 0.006),
    (0.211, 0.111, 0.090, 0.014, 0.010),
    (0.258, 0.075, 0.108, 0.010, 0.012),
    (0.282, 0.056, 0.116, 0.008, 0.012),
]


def tail_half(w, h, droop, level=0):
    pts = [(0, h), (0.6 * w, 0.8 * h - 0.45 * droop), (w, -droop), (0.6 * w, -0.8 * h - 0.45 * droop), (0, -h)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4)]


def tail(m, level):
    rows = TAIL_ROWS if level == 0 else [TAIL_ROWS[i] for i in (0, 2, 4)]
    z0, y0 = rows[0][0], rows[0][1]
    cd, sd = math.cos(TAIL_DROOP), math.sin(TAIL_DROOP)
    path = [np.array([0.0, y0 + (y - y0) * cd - (z - z0) * sd, z0 + (z - z0) * cd + (y - y0) * sd]) for z, y, *_ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(tail_half(w, h, dr, level))) for p, (t, u, v), (_, _, w, h, dr) in zip(path, fr, rows)]
    last = rings[-1]
    rings.append(np.array([p + fr[-1][0] * (0.022 * (1.0 - abs(p[0]) / 0.125)) for p in last]))
    n = len(rings)

    def col(c, i, j):
        if i == 0:
            return back_colour(c)
        if (i % 2 == 1) == (level == 0):
            return mix(BARS, TAIL, 0.25 + 0.15 * hash3(c * 29.0))
        return mix(TAIL, BODY, 0.25 + 0.2 * hash3(c * 29.0))

    skin(m, rings, col, start=path[0] - fr[0][0] * 0.02, end="flat", organic=0.4 * ORGANIC, seed=5)


# ---------------------------------------------------------------- wings
# The planform from the flying top view at its 1.2 m span: for each station
# its distance out from the midline (x), the leading and trailing edges (z,
# back from the root's leading edge) and the thickness. Broad and rounded,
# the leading edge running a little forward to the wrist, with five fingered
# primaries. Built level in the wing's own frame, then tilted head-up by
# FLY_TIP about the shoulder.
SHOULDER = np.array([0.062, 0.410, -0.010])  # the right wing's joint, inside the body
WRIST_X = 0.30
WING_ROWS = [  # x, lead, trail, thickness
    (0.040, 0.010, 0.220, 0.030),
    (0.100, 0.004, 0.238, 0.026),
    (0.170, -0.004, 0.246, 0.021),
    (0.240, -0.030, 0.240, 0.017),
    (WRIST_X, -0.052, 0.222, 0.014),
    (0.420, -0.066, 0.160, 0.009),
    (0.480, -0.080, 0.126, 0.007),
    (0.505, -0.088, 0.106, 0.006),
]
FINGERS = [  # root (x, z), tip (x, z), root width
    ((0.490, -0.068), (0.556, -0.088), 0.052),
    ((0.497, -0.020), (0.590, -0.026), 0.056),
    ((0.497, 0.030), (0.592, 0.044), 0.056),
    ((0.488, 0.076), (0.560, 0.104), 0.050),
]
CHORD = 1.1  # a little broader than the sheet's (2026-12-17: wings thin)
# The flying top view puts the root's leading edge just behind the head, 0.11
# m ahead of where the shoulder joint lies in a glide: the wing frame starts
# WING_FWD ahead of the joint.
WING_FWD = 0.105


def tilt(p):
    """Wing frame -> rest frame, about the shoulder: pitch the level wing up
    by FLY_TIP (turns -z toward +y)."""
    c, s = math.cos(FLY_TIP), math.sin(FLY_TIP)
    p = np.asarray(p, float)
    return np.stack([p[..., 0], p[..., 1] * c - p[..., 2] * s, p[..., 1] * s + p[..., 2] * c], -1)


def wing_point(side, x, y, z):
    """A point of the right-hand wing frame (x from the midline, y up from the
    shoulder, z back from its leading edge) in the rest frame, on `side`."""
    q = tilt(np.array([(x - SHOULDER[0]) * SPAN_K, y, z - WING_FWD]))
    return np.array([side * (SHOULDER[0] + q[0]), SHOULDER[1] + q[1], SHOULDER[2] + q[2]])


def airfoil(lead, trail, t, level=0):
    trail = lead + (trail - lead) * CHORD
    c = trail - lead
    pts = [(lead, 0.0), (lead + 0.10 * c, 0.50 * t), (lead + 0.34 * c, 0.62 * t), (lead + 0.68 * c, 0.38 * t),
           (trail, 0.03 * t), (lead + 0.66 * c, -0.12 * t), (lead + 0.30 * c, -0.28 * t), (lead + 0.08 * c, -0.30 * t)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 4, 6)]


def wing(m, level, side):
    rows = WING_ROWS if level == 0 else [WING_ROWS[i] for i in (0, 2, 4, 5, 7)]
    rings = []
    for k, (x, lead, trail, t) in enumerate(rows):
        if level == 0 and k % 2 and x > 0.1:
            trail += 0.012  # feather tips along the trailing edge
        rings.append(np.array([wing_point(side, x, y, z) for z, y in airfoil(lead, trail, t, level)]))
    top_n = 5 if level == 0 else 3  # ring points 0..top_n-1 are the upper surface

    def col(c, i, j):
        x = abs(c[0])
        under = j >= top_n - 1
        f = (j if not under else (len(rings[0]) - j)) / max(top_n - 1, 1)  # 0 leading edge, 1 trailing edge
        bar = math.floor(x / 0.045) % 2 == 0
        if under:  # the pale barred underwing
            base = mix(BODY, BIB, 0.3)
            return mix(base, BARS, 0.35) if bar and f > 0.45 else base
        if f < 0.45:  # coverts
            return mix(WING, HEAD, 0.5 * (1 + hash3(c * 17.0)) * 0.6)
        feather = mix(WING, BODY, FEATHER_BODY)
        return mix(BARS, feather, 0.2) if bar else feather

    skin(m, rings, col, start="flat", end="flat", organic=0.4 * ORGANIC, seed=3 + side)
    m.tag = f"wing_{'l' if side < 0 else 'r'}_tip"
    for q, ((rx, rz), (tx, tz), wd) in enumerate(FINGERS if level == 0 else FINGERS[::2]):
        d = np.array([tx - rx, tz - rz])
        n2 = np.array([-d[1], d[0]]) / np.linalg.norm(d) * wd / 2
        pts = []
        for s, wscale in ((0.0, 1.0), (0.6, 0.8)):
            cx, cz = rx + d[0] * s, rz + d[1] * s
            th = 0.005 * (1.0 - 0.5 * s)
            pts.append([wing_point(side, cx + a * n2[0] * wscale, yy, cz + a * n2[1] * wscale) for a, yy in
                        ((-1, 0.0), (0, th), (1, 0.0), (0, -th * 0.5))])
        tipp = wing_point(side, tx, 0.0, tz)
        skin(m, [np.array(p) for p in pts],
             lambda c, i, j: (mix(BARS, WING, 0.3) if i == 0 else mix(WING, BODY, 0.3)) if j < 2 else mix(BODY, BIB, 0.3),
             start="flat", end=tipp)


# ---------------------------------------------------------------- folded wings
# What the perched owl shows of its wings: a thin shell over each flank, laid
# out in the side view along the wing's long axis, from the bend below the
# head back to the primaries crossing over the tail, and cast across onto the
# round body. Past the body the primaries hang free, narrowing to FOLD_TIP.
FOLD_BEND = np.array([-0.080, 0.410])  # z, y: the wing's front, where the wrist folds
FOLD_TIP = np.array([0.034, 0.100, 0.330])  # x, y, z
FOLD_S = [0.02, 0.10, 0.22, 0.36, 0.50, 0.64, 0.78, 0.90, 1.0]
LIFT = 0.021   # the wing stands this far off the flank, so its edge shows from the front
THICK = 0.016
def fold_width(s):
    """The folded wing's extent across its long axis at s (0 the bend, 1 the
    tip): toward the back (+) and toward the belly (-), metres, from the
    side view."""
    hi = float(np.interp(s, [0.0, 0.10, 0.2, 0.45, 0.7, 0.9, 1.0], [0.020, 0.080, 0.112, 0.112, 0.080, 0.036, 0.0]))
    lo = float(np.interp(s, [0.0, 0.05, 0.2, 0.37, 0.5, 0.7, 0.9, 1.0], [0.066, 0.092, 0.110, 0.108, 0.085, 0.050, 0.024, 0.0]))
    return hi, lo


def folded_wing(m, level, side, body_mesh):
    BV, BT = body_mesh
    n = 5 if level == 0 else 3
    rows = FOLD_S if level == 0 else [FOLD_S[i] for i in (0, 2, 4, 6, 8)]
    tip2 = FOLD_TIP[[2, 1]]
    ax = tip2 - FOLD_BEND
    L = float(np.linalg.norm(ax))
    ax = ax / L
    across = np.array([ax[1], -ax[0]])  # in (z, y): up and back
    if across[1] < 0:
        across = -across
    outer_rings, inner_rings = [], []
    lift = LIFT if level == 0 else LIFT + 0.008  # the coarse body bulges further between its rows
    last_x = None
    for s in rows[:-1]:
        hi, lo = fold_width(s)
        o, i_ = [], []
        xs = []
        for q in range(n):
            w = -lo + (hi + lo) * q / (n - 1)
            z, y = FOLD_BEND + ax * L * s + across * w
            p, nrm = surface_hit(BV, BT, np.array([side * 0.5, y, z]), np.array([-side, 0.0, 0.0]))
            if p is None:
                xs.append(None)
                o.append(np.array([0.0, y, z]))
                i_.append(np.array([0.0, y, z]))
                continue
            xs.append(1)
            o.append(p + nrm * lift)
            i_.append(p + nrm * (lift - THICK))
        # where the body has fallen away behind, the shell hangs free: carry
        # the x of the last ring that lay on the body in toward the tip
        for q in range(n):
            if xs[q] is None:
                xo = (last_x[q] if last_x is not None else side * 0.06) * (1.0 - 0.35 * s)
                xo = side * max(abs(xo), abs(FOLD_TIP[0]) + 0.01)
                o[q] = np.array([xo, o[q][1], o[q][2]])
                i_[q] = np.array([xo - side * THICK, o[q][1], o[q][2]])
        last_x = [p[0] for p in o]
        outer_rings.append(o)
        inner_rings.append(i_)
    rings = [np.array(o + i[::-1]) for o, i in zip(outer_rings, inner_rings)]
    front = np.mean(rings[0], 0) - np.array([0.0, 0.0, 0.010])
    tip = FOLD_TIP[[0, 1, 2]] * np.array([side, 1.0, 1.0])
    k = len(rings[0])
    nr = len(rings)

    def col(c, i, j):
        if j >= n - 1 and j != k - 1:  # the inner face
            return shade(WING, 0.8)
        f = (i + 0.5) / nr
        if j in (0, k - 1) and f < 0.6:  # the lower edge: long dark feathers
            return mix(WING, BARS, 0.7)
        if f > 0.55:  # the primaries, barred
            return mix(BARS, WING, 0.25) if i % 2 == 0 else mix(WING, BODY, 0.35)
        # the coverts, in rows: a dark face and a pale one to each feather
        return mix(WING, BARS, 0.35) if hash3(c * 31.0) < 0.1 else mix(WING, BODY, 0.38 if (i + j) % 2 else 0.12)

    skin(m, rings, col, start=front, end=tip, organic=0.0)
    # the inner face against the body is never seen; it shows only past the rump
    at = m.nv - len(m.V[-1])
    seen = [not all(v - at < 5 * k and (v - at) % k >= n for v in t) for t in m.T[-1]] if level == 0 else None
    if seen:
        nt = len(m.T[-1])
        m.C[-nt:] = [c for c, s in zip(m.C[-nt:], seen) if s]
        m.T[-1] = m.T[-1][np.array(seen)]


def build_folded(level=0):
    """The round body and the folded wings, in the rest frame, each tagged
    with its bone: (V, T, C, tags), for export.py's `folded`."""
    mb = Model()
    body(mb, 0, round_=True)
    bm = (mb.V[0], mb.T[0])
    m = Model()
    m.tag = "body"
    body(m, level, round_=True)
    for side, nm in ((-1, "wing_l"), (1, "wing_r")):
        m.tag = nm
        folded_wing(m, level, side, bm)
    V, T, C = m.arrays()
    return V * SCALE, T, C, list(m.tags)


# ---------------------------------------------------------------- legs
# Short legs feathered to the toes, from inside the belly; three toes forward,
# one back, each with a dark curved talon.
HIP = np.array([0.050, 0.165, 0.000])
LEG_ROWS = [  # x, y, z, radius: loose thigh feathers narrowing to the toes
    (0.052, 0.170, -0.004, 0.060),
    (0.057, 0.108, -0.014, 0.052),
    (0.061, 0.056, -0.022, 0.030),
    (0.063, 0.022, -0.026, 0.021),
]
TOES = [(-0.40, 0.074), (0.0, 0.086), (0.42, 0.070), (math.pi, 0.050)]


def leg(m, level, side):
    rows = LEG_ROWS if level == 0 else [LEG_ROWS[i] for i in (0, 2, 3)]
    path = [np.array([x * side, y, z]) for x, y, z, _ in rows]
    fr = path_frames(path, flip_up=False)
    n = 5 if level == 0 else 4
    rings = [place(p, u, v, poly(n, r, r * 1.08, 0.3)) for p, (t, u, v), (_, _, _, r) in zip(path, fr, rows)]
    foot = path[-1]
    skin(m, rings, lambda c, i, j: mix(LEGS, BODY, 0.75 * smooth(0.05, 0.13, c[1]) + 0.12 * (1 + hash3(c * 19.0))), start=path[0] + UP * 0.02,
         end=foot - UP * 0.012, organic=0.0)
    for ang, ln in TOES if level == 0 else TOES[:3]:
        a = ang * side
        d = np.array([math.sin(a), 0.0, -math.cos(a)])
        p0 = np.array([foot[0], 0.014, foot[2]]) + d * 0.008
        p2 = np.array([foot[0], 0.010, foot[2]]) + d * ln
        fr2 = path_frames([p0, p2], lateral=UP) if abs(d[2]) > 0.3 else path_frames([p0, p2])
        r = 0.014 if level == 0 else 0.015
        k_ = 3
        rings = [place(p, u, v, poly(k_, rr, rr, math.pi / 2)) for p, (t, u, v), rr in zip((p0, p2), fr2, (r, r * 0.8))]
        claw = p2 + d * 0.024 - UP * 0.014
        if level == 1:
            skin(m, rings, lambda c, i, j: LEGS, start="flat", end=claw)
            continue
        skin(m, rings, lambda c, i, j: LEGS, start="flat", end=None)
        skin(m, [rings[-1]], lambda *_: TALONS, end=claw)


# ---------------------------------------------------------------- rig
RANGES = {}
TAGS = []
JOINTS = {}


def wrist(side):
    return wing_point(side, WRIST_X, 0.0, -0.052)


# The library owl's rig (library/creatures/great_horned_owl.json): no neck
# bone, the head turning on the top of the body. Bone, parent, joint, blend.
BONES = [
    ("body", None, (0.0, 0.300, 0.000), 0.0),
    ("head", "body", (0.0, 0.440, -0.065), 0.05),
    ("wing_l", "body", tuple(SHOULDER * np.array([-1.0, 1.0, 1.0])), 0.04),
    ("wing_l_tip", "wing_l", tuple(wrist(-1)), 0.05),
    ("wing_r", "body", tuple(SHOULDER), 0.04),
    ("wing_r_tip", "wing_r", tuple(wrist(1)), 0.05),
    ("tail", "body", (0.0, 0.205, 0.100), 0.04),
    ("leg_l", "body", tuple(HIP * np.array([-1.0, 1.0, 1.0])), 0.03),
    ("leg_r", "body", tuple(HIP), 0.03),
]

# How flight.rs steers the wings while they shrink into the shoulders as the
# folded twins grow (pitch, yaw, up for the right wing, as the eagle's).
FOLD_INNER = dict(back=27.0, lean=33.4, turn=0.0)
FOLD_HAND = dict(back=90.0, lean=36.4, turn=1.9)


def fold_frame(back, lean, turn):
    p, b, y = map(math.radians, (back, lean, turn))
    d = np.array([-math.sin(y) * math.sin(p), -math.cos(p), math.cos(y) * math.sin(p)])
    up = np.array([0.0, math.sin(p), math.cos(p)])
    up = unit(up - d * (up @ d))
    out = unit(np.cross(up, d))
    c = unit(up * math.cos(b) - out * math.sin(b))
    return d, np.cross(c, d), c


def to_euler(R):
    """R = Ry(yaw) Rx(pitch) Rz(roll) (glam EulerRot::YXZ), the smaller of the two solutions."""
    b = math.asin(max(-1.0, min(1.0, -R[1, 2])))
    a = math.atan2(R[0, 2], R[2, 2])
    c = math.atan2(R[1, 0], R[1, 1])
    alt = (a - math.copysign(math.pi, a), math.copysign(math.pi, b) - b, c - math.copysign(math.pi, c))
    one = (b, a, c)
    two = (alt[1], alt[0], alt[2])
    return min((one, two), key=lambda e: sum(abs(x) for x in e))


def euler_yxz(pitch, yaw, roll):
    cy, sy = math.cos(yaw), math.sin(yaw)
    cp, sp = math.cos(pitch), math.sin(pitch)
    cr, sr = math.cos(roll), math.sin(roll)
    Ry = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    Rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    Rz = np.array([[cr, -sr, 0], [sr, cr, 0], [0, 0, 1]])
    return Ry @ Rx @ Rz


def fold_angles():
    rest = np.stack([X, tilt(np.array([0.0, 1.0, 0.0])), tilt(np.array([0.0, 0.0, 1.0]))], 1)  # span, normal, chord
    R0 = np.stack(fold_frame(**FOLD_INNER), 1) @ rest.T
    R1 = R0.T @ np.stack(fold_frame(**FOLD_HAND), 1) @ rest.T
    out = []
    for R in (R0, R1):
        p, y, r = to_euler(R)
        assert np.allclose(euler_yxz(p, y, r), R, atol=1e-6)
        out.append((round(p, 3), round(y, 3), round(r, 3)))
    return out


def build(level=0, head_turn=0.0, rest=False, wings="spread"):
    m = Model()
    marks = [("body", "body", body, ()), ("head", "head", head, ()), ("beak", "head", beak, ()),
             ("tufts", "head", tufts, ()), ("tail", "tail", tail, ()),
             ("wing_l", "wing_l+wing_l_tip", wing, (-1,)), ("wing_r", "wing_r+wing_r_tip", wing, (1,)),
             ("leg_l", "leg_l", leg, (-1,)), ("leg_r", "leg_r", leg, (1,))]
    for name, tag, fn, args in marks:
        a = m.nv
        m.tag = tag
        fn(m, level, *args)
        RANGES[name] = (a, m.nv)
    V, T, C = m.arrays()
    TAGS[:] = m.tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    if head_turn and not rest:
        J = np.array(BONES[1][2])
        sel = np.array(TAGS) == "head"
        V[sel] = J + (V[sel] - J) @ euler_yxz(0.0, math.radians(head_turn), 0.0).T
    if wings == "folded":
        # as the game draws it perched: the spread wings gone into the
        # shoulders, the folded ones on the flanks, the round body for the sleek
        V = pose_wings(V, "none")
        a, b = RANGES["body"]
        keep = ~((T >= a) & (T < b)).any(1)
        T, C = T[keep], np.asarray(C)[keep]
        FV, FT, FC, ftags = build_folded(level)
        T = np.vstack([T, FT + len(V)])
        V = np.vstack([V, FV / SCALE])
        C = np.vstack([C, FC])
        TAGS.extend(t + ":folded" for t in ftags)
    elif wings != "spread":
        V = pose_wings(V, wings)
    return V * SCALE, T, C


def pose_wings(V, how):
    """The wings taken out ('none'), as the game draws a perched bird under
    its folded twins, or the whole bird posed in a glide ('flight')."""
    V = V.copy()
    tags = np.array(TAGS)
    J = {b: np.array(j) for b, _, j, _ in BONES}
    if how == "flight":  # the body tipped by FLY_TIP, the head turned back up, the legs tucked
        R = euler_yxz(-FLY_TIP, 0.0, 0.0)
        for nm in ("leg_l", "leg_r"):
            sel = tags == nm
            V[sel] = J[nm] + (V[sel] - J[nm]) @ euler_yxz(-1.4, 0.0, 0.0).T
        head = tags == "head"
        V[head] = J["head"] + (V[head] - J["head"]) @ euler_yxz(FLY_TIP * FLY_HEAD, 0.0, 0.0).T
        return J["body"] + (V - J["body"]) @ R.T
    for sd, nm in ((-1, "l"), (1, "r")):
        sel = (tags == f"wing_{nm}+wing_{nm}_tip") | (tags == f"wing_{nm}_tip")
        V[sel] = SHOULDER * np.array([sd, 1.0, 1.0])
    return V


WING_FOLD = fold_angles()


if __name__ == "__main__":
    print("wing_fold", WING_FOLD)
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
        FV, FT, FC, _ = build_folded(lv)
        print(f"   folded: {len(FT)} tris")
        for k, (a, b) in RANGES.items():
            print("   ", k, b - a)
