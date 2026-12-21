"""Marine iguana, traced from refs/marine_iguana_sheet.png (the user's four-view sheet, 1344x756).

Starts from the crocodile (crocodile.py), whose rig it shares: body, head
with no neck bone, `tail` and `tail_tip`, four one-bone sprawling legs
(library/creatures/marine_iguana.json, plan `sprawler`, movement `haulout`).
Traced at 1.28 m from the nose to the tail tip: the top panel's body (nose
to vent 0.67 m) with its tail lengthened a sixth, since the side panel's
tail, hanging off the rock, is far longer than the top panel's.

The sheet's animal sits on a dark rock. The side panel is cut by hand
(refs/marine_iguana_side_mask.png: dark or salt-white pixels, the rock
removed by a polygon, the feet on it kept where they are darker than it);
its tail hangs over the rock's edge and curls back, so its REFS entry builds
the tail curled (`sheet=True`). The top panel cuts cleanly with `--bg fit`.

Short neck as its own skin tagged `head`; the head joint sits low in the
chest so tipping the head brings the mouth to the rocks. The tail is one
skin tagged `tail+tail_tip`, flattened side to side, with a row of small
cones down its top edge for the serration, as on the back and the tall nape
crest; each cone is tagged with the skin under it. The salt crust is painted
by position on the crown and in patches down the back. Toes are thin
three-sided skins with pale claws.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from kit import *  # noqa: E402,F401,F403

NAME = "marine_iguana"
TITLE = "Marine iguana"
GAME_CREATURE = "marine_iguana"
REFS = {
    # side: 494 px a metre (the shoulder-hip span against the top panel's), ground under the belly
    "side": dict(image="refs/marine_iguana_sheet.png", crop=(700, 60, 1290, 400), mask="refs/marine_iguana_side_mask.png",
                 nose_px=20, rump_px=514, ground_px=234, nose_z=-0.42, length=1.0, build=dict(sheet=True)),
    "top": dict(image="refs/marine_iguana_sheet.png", crop=(90, 420, 700, 720), nose_px=14, rump_px=595,
                mid_px=148, nose_z=-0.42, length=1.2, bg="fit", build=dict(rest=True)),
}
SCALE = 1.0
HEAD_FOCUS = (0.0, 0.30, -0.33)
ORGANIC = 1.0

# From the side and top panels: black-grey with rust-brown facets, a white salt crust.
HIDE = rgb(62, 60, 57)
HIDE_DARK = rgb(40, 38, 37)
RUST = rgb(106, 72, 57)
RUST_DARK = rgb(80, 54, 45)
SALT = rgb(208, 199, 184)
SALT_SHADE = rgb(166, 158, 146)
SPINE = rgb(182, 169, 150)
SPINE_DARK = rgb(120, 110, 98)
BELLY = rgb(80, 68, 58)
LEG = rgb(56, 53, 51)
CLAW = rgb(200, 190, 170)
EYE = rgb(14, 12, 10)
LID = rgb(80, 76, 72)
FACE = rgb(92, 92, 86)
MOUTH = rgb(28, 25, 24)
ACCENTS = [EYE, LID, MOUTH, SALT, CLAW]


def coat(c, base=None):
    """The black-grey hide with the sheet's rust-brown and darker facets scattered through it."""
    h = hash3(np.array([abs(c[0]), c[1], c[2]]) * 23.1 + 4.0)  # mirrored
    base = HIDE if base is None else base
    if h > 0.70:
        return mix(base, RUST, 0.65)
    if h > 0.50:
        return mix(base, RUST_DARK, 0.5)
    if h < -0.45:
        return HIDE_DARK
    return base


def salt_field(x, z):
    """Above 0 where the back carries salt: a broad band down the spine from the
    nape to mid-back, broken into patches (mirrored, from the top panel)."""
    ax = abs(x)
    f = (0.55 * math.sin(z * 37.0 + 1.1) + 0.45 * math.sin(z * 19.0 - ax * 28.0 + 0.4)
         + 0.35 * math.sin(ax * 61.0 + z * 11.0))
    band = smooth(0.10, 0.03, ax) * smooth(-0.26, -0.20, z) * smooth(0.20, 0.08, z)
    return f * 0.55 + 0.45 * band - 0.75


# ------------------------------------------------------------------ body


BODY = [  # z, top, bottom, half-width, keel: side panel between the legs, widths from the top panel
    (-0.21, 0.29, 0.11, 0.075, 0.8),   # chest front, inside the neck
    (-0.16, 0.322, 0.072, 0.098, 0.8),  # over the shoulders
    (-0.09, 0.322, 0.050, 0.117, 0.85),
    (-0.01, 0.305, 0.044, 0.130, 0.9),
    (0.06, 0.280, 0.044, 0.134, 0.9),
    (0.13, 0.242, 0.048, 0.112, 0.85),
    (0.20, 0.200, 0.050, 0.092, 0.8),   # the hips
    (0.27, 0.162, 0.048, 0.068, 0.75),  # into the tail
]
FAR_BODY = (0, 1, 3, 5, 7)


def section(top, bot, w, keel, level):
    d = top - bot
    pts = [(0, top), (0.45 * w, top - 0.05 * d), (0.85 * w, top - 0.26 * d), (w, top - 0.56 * d),
           (0.88 * w, top - 0.86 * d), (keel * 0.6 * w, bot), (0, bot)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 5, 6)]


def body_top(z):
    zs = [b[0] for b in BODY] + [t[0] for t in TAIL[2:]]
    ts = [b[1] for b in BODY] + [t[1] for t in TAIL[2:]]
    return float(np.interp(z, zs, ts))


def body_colour(c, *_):
    x, y, z = c
    bot = float(np.interp(z, [b[0] for b in BODY], [b[2] for b in BODY]))
    col = mix(BELLY, coat(c), smooth(bot + 0.01, bot + 0.05, y))
    top = body_top(z)
    if y > top - 0.08 and salt_field(x, z) > 0 and hash3(np.array([abs(x), y, z]) * 7.9 + 0.6) > -0.2:
        h = hash3(np.array([abs(x), y, z]) * 31.0 + 1.7)
        col = SALT if h > -0.3 else SALT_SHADE
    elif y > top - 0.09 and -0.24 < z < 0.17 and abs(x) < 0.12:
        h = hash3(np.array([abs(x), y, z]) * 13.7 + 5.1)
        if h > 0.05:  # broken patches between, a face at a time
            col = SALT if h > 0.45 else SALT_SHADE
    return col


def body(m, level):
    rows = BODY if level == 0 else [BODY[i] for i in FAR_BODY]
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    skin(m, rings, body_colour, start=(0, 0.20, -0.235), end=(0, 0.11, 0.29), jitter=0.004 if level == 0 else 0.002,
         seed=4, organic=ORGANIC)


# ------------------------------------------------------------------ tail

TAIL = [  # z, top, bottom, half-width: from inside the hips to the tip, flattened side to side
    (0.22, 0.185, 0.052, 0.085),
    (0.30, 0.150, 0.036, 0.060),
    (0.40, 0.122, 0.026, 0.048),
    (0.52, 0.096, 0.017, 0.036),
    (0.64, 0.072, 0.010, 0.026),
    (0.76, 0.048, 0.006, 0.016),
]
TAIL_END = 0.865
TAIL_END_Y = 0.022
FAR_TAIL = (0, 1, 3, 5)
CURL_FROM = 0.30  # sheet pose: where the tail starts to hang over the rock


def tail_path(sheet, zs):
    """Centre points and frames of the tail at the table's z values (and the
    tip). At rest it lies straight back along its table; on the sheet it bends
    down over the rock's edge and curls back under, as painted."""
    cy = [(t + b) / 2 for _, t, b, _ in TAIL] + [TAIL_END_Y]
    zt = [r[0] for r in TAIL] + [TAIL_END]
    pts = []
    if not sheet:
        pts = [np.array([0.0, float(np.interp(z, zt, cy)), z]) for z in zs]
    else:
        p = np.array([0.0, float(np.interp(CURL_FROM, zt, cy)), CURL_FROM])
        ang = math.atan2(cy[-1] - cy[0], zt[-1] - zt[0])  # rest slope (down is negative)
        s, ds = CURL_FROM, 0.005
        out = {}
        for z in sorted(zs):
            while s < z - 1e-9:
                k = (s - CURL_FROM) / (TAIL_END - CURL_FROM)
                bend = -(0.45 * k + 2.9 * k ** 2.5)  # radians: down, then curling back under
                d = np.array([0.0, math.sin(ang + bend), math.cos(ang + bend)])
                p = p + d * ds
                s += ds
            out[z] = p.copy()
        for z in zs:
            if z <= CURL_FROM:
                pts.append(np.array([0.0, float(np.interp(z, zt, cy)), z]))
            else:
                pts.append(out[z])
    return pts


def tail_section(top, bot, w, level):
    a = (top - bot) / 2
    pts = [(0, a), (0.45 * w, a * 0.78), (w, a * 0.08), (0.85 * w, -a * 0.62), (0.4 * w, -a * 0.97), (0, -a)]
    return pts if level == 0 else [pts[i] for i in (0, 2, 3, 5)]


def tail_colour(c, *_):
    x, y, z = c
    band = math.sin(z * 2 * math.pi / 0.085) > 0.2
    base = coat(c, mix(HIDE, RUST_DARK, 0.45) if band else HIDE_DARK)
    return base


def tail(m, level, sheet=False):
    rows = TAIL if level == 0 else [TAIL[i] for i in FAR_TAIL]
    zs = [r[0] for r in rows] + [TAIL_END]
    path = tail_path(sheet, zs)
    fr = path_frames(path, flip_up=False)
    rings = []
    for (z, top, bot, w), p, (t, u, v) in zip(rows, path, fr):
        rings.append(place(p, u, v, full_ring(tail_section(top, bot, w, level))))
    skin(m, rings, tail_colour, start="flat", end=path[-1] + fr[-1][0] * 0.0, jitter=0.0, seed=5, organic=ORGANIC)
    return path, fr, rows


# ------------------------------------------------------------------ neck, head


NECK = [  # z, top, bottom, half-width: from inside the shoulders into the back of the head
    (-0.12, 0.290, 0.080, 0.088),
    (-0.18, 0.326, 0.105, 0.084),
    (-0.225, 0.346, 0.150, 0.077),
    (-0.255, 0.352, 0.168, 0.074),
]


def neck_half(a, w, b):
    return [(0.0, a), (w * 0.55, a * 0.92), (w, a * 0.10), (w * 0.85, -b * 0.62), (0.0, -b)]


def neck_colour(c, *_):
    x, y, z = c
    col = coat(c)
    if y < 0.17:
        col = mix(col, RUST_DARK, 0.5)  # the rust-brown throat the front panel paints
    if y > 0.31 and salt_field(x, z) > 0.15:
        col = SALT_SHADE
    return col


def neck(m, level):
    rings = []
    for z, top, bot, w in NECK:
        a = (top - bot) / 2
        c = (top + bot) / 2
        pts = neck_half(a, w, a)
        if level:
            pts = [pts[k] for k in (0, 2, 4)]
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(pts)]))
    skin(m, rings, neck_colour, start="flat", end="flat", jitter=0.003 if level == 0 else 0.0, seed=1, organic=ORGANIC)


HEAD_BACK = np.array([0.0, 0.29, -0.23])
HEAD_NOSE = np.array([0.0, 0.285, -0.42])


def head_at(s):
    return HEAD_BACK + (HEAD_NOSE - HEAD_BACK) * s


def head_half(w, a, b, brow, level=0, bump=0.0):
    """Crown, the crown's edge (over the eyes), the side, the mouth line (at 0,
    the widest: the jowls), the jaw's side, the jaw's underside, chin. `bump`
    raises the crown's points by a few mm for the knobbly salt cap."""
    pts = [(0, a + bump), (0.62 * w, brow * a + bump * 0.6), (0.94 * w, 0.70 * a), (w, 0.07 * a),
           (0.97 * w, -0.06 * b), (0.78 * w, -0.72 * b), (0, -b)]
    return pts if level == 0 else [pts[i] for i in (0, 1, 3, 5, 6)]


LIP = 3  # the mouth line runs between profile points 3 and 4

HEAD = [  # s: half-width, above the axis, below it, brow
    (-0.05, (0.072, 0.066, 0.140, 1.00)),  # inside the neck's end
    (0.12, (0.082, 0.088, 0.128, 1.00)),   # the jowls
    (0.32, (0.081, 0.094, 0.095, 1.06)),
    (0.52, (0.072, 0.090, 0.065, 1.06)),   # the eyes stand under the crown's edge
    (0.72, (0.058, 0.078, 0.048, 1.00)),
    (0.90, (0.038, 0.055, 0.036, 1.00)),   # the blunt snout
]
FAR_HEAD = (0, 1, 3, 5)
EYE_S = 0.47
EYES = []  # the eyes' centres, for the salt cap's colour (set by the first build)
NOSE_TIP = np.array([0.0, 0.292, -0.424])
BUMPS = (0.0, 0.004, 0.009, 0.006, 0.008, 0.002)  # the crown's knobs, row by row


def head_colour(rows, level):
    ss = [s for s, _ in rows]
    pick = list(range(7)) if level == 0 else [0, 1, 3, 5, 6]
    lip = pick.index(LIP)
    k = 2 * len(pick) - 2

    def col(c, i, j):
        s = ss[max(min(i, len(ss) - 1), 0)]
        jj = min(j, k - j)
        x, y, z = c
        ax = head_at(min(max((z - HEAD_BACK[2]) / (HEAD_NOSE[2] - HEAD_BACK[2]), -0.2), 1.0))
        dy = y - ax[1]
        if jj == lip:
            return mix(MOUTH, HIDE, 0.25)  # the mouth line
        if jj > lip:
            return coat(c, mix(FACE, RUST_DARK, 0.3))  # the jaw and throat
        eye_d = min(np.linalg.norm(c - e) for e in EYES) if EYES else 1.0
        if dy > 0.062 - 0.026 * smooth(0.55, 0.95, s) and -0.03 < s and eye_d > 0.022:
            h = hash3(np.array([abs(x), y, z]) * 41.0 + 0.3)
            return SALT if h > -0.35 else SALT_SHADE  # the salt cap, knobbly
        return coat(c, FACE)

    return col


def head(m, level):
    rows = HEAD if level == 0 else [HEAD[i] for i in FAR_HEAD]
    bumps = BUMPS if level == 0 else [BUMPS[i] for i in FAR_HEAD]
    path = [head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(head_half(*h, level=level, bump=bp)))
             for p, (t, u, v), (_, h), bp in zip(path, fr, rows, bumps)]
    if not EYES:
        for side in (-1, 1):
            EYES.append(head_at(EYE_S) + np.array([0.074 * side, 0.046, 0.0]))
    skin(m, rings, head_colour(rows, level), start=head_at(-0.12) + np.array([0, 0.0, 0.0]), end=NOSE_TIP,
         jitter=0.0, seed=2, organic=0.6 * ORGANIC)

    # Eyes: an almond under the crown's edge, looking out and a little forward
    # and up. Seated with a ray straight in from the side, then turned.
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([head_at(EYE_S - 0.02), head_at(EYE_S + 0.02)])[0]
    w, a = 0.076, 0.092
    n_lid = 6 if level == 0 else 4
    for side in (-1, 1):
        look = unit(u * side * 0.85 - t * 0.42 + v * 0.12)
        c0 = head_at(EYE_S) + v * (0.50 * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 1.0, -u * side)
        if c is None:
            c, n = c0 + u * side * w, u * side
        o = unit(n * 0.6 + look * 0.4)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            ring.append((math.cos(ang) * 0.016, math.sin(ang) * 0.011))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring, lift=0.002, sink=0.002, depth=0.0015)
        skin(m, [outer, lid], lambda c_, i, j: EYE if i >= 1 else LID, start="flat", end=ball)
    return t, u, v


# ------------------------------------------------------------------ legs and feet
# Sprawling: each leg runs out from the flank to the elbow or knee, then down
# to the wrist or ankle and a flat palm. Rows: point (x, y, z) on the near
# (x < 0) side, then the ring's half-width across the path and its reach
# forward and back. Toes are separate thin skins fanned out from the palm.

FORE = [
    ((0.060, 0.170, -0.150), 0.050, 0.050, 0.050),  # inside the shoulder
    ((0.120, 0.155, -0.140), 0.042, 0.045, 0.045),  # upper arm
    ((0.165, 0.105, -0.125), 0.032, 0.034, 0.034),  # elbow
    ((0.172, 0.036, -0.180), 0.024, 0.024, 0.024),  # wrist
    ((0.175, 0.008, -0.200), 0.026, 0.028, 0.022),  # palm
]
HIND = [
    ((0.060, 0.140, 0.170), 0.055, 0.055, 0.055),  # inside the hip
    ((0.140, 0.125, 0.180), 0.048, 0.050, 0.050),  # thigh
    ((0.215, 0.090, 0.175), 0.034, 0.036, 0.036),  # knee
    ((0.235, 0.036, 0.200), 0.025, 0.025, 0.025),  # ankle
    ((0.245, 0.008, 0.188), 0.028, 0.030, 0.026),  # palm
]
FAR_LEG = (0, 2, 3, 4)
# toes: heading of the foot (x out, z back), fan angles (degrees, inner toe
# first), lengths in metres
FORE_TOES = ((0.35, -0.94), (-58, -28, 0, 26, 52), (0.026, 0.040, 0.050, 0.054, 0.036))
HIND_TOES = ((0.85, -0.53), (-62, -32, -4, 24, 58), (0.028, 0.044, 0.055, 0.068, 0.040))
ZB = np.array([0.0, 0.0, 1.0])


def toes(m, centre, heading, fan, lengths, side, level):
    hx, hz = heading
    base_ang = math.atan2(hx * side, hz)
    for k, (deg, L) in enumerate(zip(fan, lengths)):
        if level and k in (0, 4):
            continue  # the far level keeps the middle three
        a = base_ang + math.radians(deg) * (1 if side > 0 else -1)
        d = np.array([math.sin(a), 0.0, math.cos(a)])
        e = np.array([d[2], 0.0, -d[0]])
        b = centre + d * 0.018 + np.array([0, 0.004, 0])
        kn = b + d * (0.70 * L) + np.array([0, 0.003, 0])
        tip = b + d * L + np.array([0, -0.003, 0])
        r0, r1 = 0.0065, 0.0048
        rings = []
        for p, r in ((b, r0), (kn, r1)):
            rings.append(np.array([p + UP * r, p - UP * r * 0.6 + e * r, p - UP * r * 0.6 - e * r]))
        skin(m, rings, lambda c_, i, j: CLAW if i >= 1 else LEG, start="flat", end=tip)


def leg(m, level, side, fore, rest=False, sheet=False):
    rows = FORE if fore else HIND
    if level:
        rows = [rows[i] for i in FAR_LEG]
    # on the sheet the far legs (x > 0) step forward
    stride = (-0.09 if fore else -0.05) if (sheet and side > 0) else 0.0
    path = [np.array([x * side, y, z + stride * smooth(0.16, 0.0, y)]) for (x, y, z), *_ in rows]
    sides = 5
    rings = []
    n = len(rows)
    for i, (p, ((x, y, z), w, f, b)) in enumerate(zip(path, rows)):
        if y <= 0.012:  # the palm, flat
            e1, e2 = ZB, np.array([1.0, 0.0, 0.0])
        else:
            t = unit(path[min(i + 1, n - 1)] - path[max(i - 1, 0)])
            e1 = unit(ZB - t * (ZB @ t))
            e2 = np.cross(t, e1)
        pts = []
        for q in range(sides):
            ang = 2 * math.pi * q / sides + 0.3
            ca, sa = math.cos(ang), math.sin(ang)
            pts.append(p + e1 * (ca * (b if ca > 0 else f)) + e2 * (sa * w))
        pt = np.array(pts)
        if y <= 0.012:
            pt[:, 1] = np.maximum(pt[:, 1], 0.002)
        rings.append(pt)

    def col(c, i, j):
        if c[1] > 0.12:
            return body_colour(c)
        return coat(c, LEG)

    skin(m, rings, col, start=path[0] + np.array([-0.03 * side, 0.02, 0.0]), end=path[-1] + np.array([0, -0.006, 0]),
         jitter=0.002 if level == 0 else 0.0, seed=3 + side + (0 if fore else 7), organic=0.8 * ORGANIC)
    heading, fan, lengths = FORE_TOES if fore else HIND_TOES
    toes(m, path[-1] * np.array([1, 0, 1]), heading, fan, lengths, side, level)


# ------------------------------------------------------------------ spines


def cone(m, base, up, back, h, half_len, half_w, col):
    """A thin three-sided spine: its base a sliver along the spine, sunk into
    the skin under it, the tip leaning back."""
    side = np.cross(up, back)
    tip = base + up * h + back * (0.35 * h)
    ring = np.array([base - back * half_len, base + back * half_len + side * half_w, base + back * half_len - side * half_w])
    skin(m, [ring], lambda c_, i, j: col if c_[1] > base[1] + h * 0.25 or i < 0 else col, start="flat", end=tip)


NAPE = [  # z, height: the tall crest from the nape to the shoulders
    (-0.245, 0.038), (-0.228, 0.058), (-0.210, 0.068), (-0.192, 0.064), (-0.174, 0.052), (-0.156, 0.038),
]
BACK = [(-0.10 + 0.026 * i, 0.044 - 0.0018 * i) for i in range(13)]  # -0.10 .. 0.21
TAIL_SPINES = 17


def spines(m, level, parts, tail_path_fr, sheet=False):
    """Cones down the crest, each seated on the skin under it and tagged with that skin's bones."""
    step = 1 if level == 0 else 2
    for name, rows in (("neck", NAPE), ("body", BACK)):
        if name == "body":
            RANGES["nape"] = (RANGES["nape"][0], m.nv)
        V, T, tag = parts[name]
        m.tag = tag
        for z, h in rows[::step]:
            hit, _ = surface_hit(V, T, np.array([0.0, 1.0, z]), np.array([0.0, -1.0, 0.0]))
            if hit is None:
                continue
            cone(m, hit - UP * 0.006, unit(UP + ZB * 0.15), ZB, h, max(0.006, h * 0.22), 0.0035, SPINE)
    # the tail's serrated top edge: small cones along the top of the tail skin
    path, fr, trows = tail_path_fr
    zs = [r[0] for r in trows] + [TAIL_END]
    m.tag = "tail+tail_tip"
    n = TAIL_SPINES if level == 0 else TAIL_SPINES // 2
    for q in range(n):
        z = 0.25 + (0.80 - 0.25) * q / (n - 1)
        k = int(np.searchsorted(zs, z)) - 1
        k = min(max(k, 0), len(zs) - 2)
        f = (z - zs[k]) / (zs[k + 1] - zs[k])
        p = path[k] * (1 - f) + path[k + 1] * f
        t = unit(fr[k][0] * (1 - f) + fr[k + 1][0] * f)
        v = unit(fr[k][2] * (1 - f) + fr[k + 1][2] * f)
        tops = [r[1] for r in trows] + [TAIL_END_Y]
        bots = [r[2] for r in trows] + [TAIL_END_Y]
        a = (np.interp(z, zs, tops) - np.interp(z, zs, bots)) / 2
        h = 0.022 - 0.014 * (q / (n - 1))
        cone(m, p + v * (a - 0.004), unit(v + t * 0.2), t, h, max(0.006, h * 0.45), 0.0025,
             SPINE if q % 2 == 0 else mix(SPINE, SPINE_DARK, 0.4))


# ------------------------------------------------------------------ rig

RANGES = {}
TAGS = []
JOINTS = {}

HEAD_JOINT = (0.0, 0.20, -0.15)
# The rig has no neck bone, so feeding tips the head alone about its joint,
# low in the chest (0.92 rad puts the nose 3 cm up, touching at the nibble's
# top); one-bone legs can't bend, so no crouch.
FEED = {"feed_head": 0.92, "feed_crouch": 0.0}  # the nose touches at the nibble's top (+0.08)

BONES = [
    ("body", None, (0.0, 0.17, 0.0), 0.0),
    ("head", "body", HEAD_JOINT, 0.10),
    ("tail", "body", (0.0, 0.13, 0.24), 0.12),
    ("tail_tip", "tail", (0.0, 0.08, 0.53), 0.16),
    ("leg_fl", "body", (-0.08, 0.15, -0.15), 0.04),
    ("leg_fr", "body", (0.08, 0.15, -0.15), 0.04),
    ("leg_hl", "body", (-0.08, 0.12, 0.17), 0.04),
    ("leg_hr", "body", (0.08, 0.12, 0.17), 0.04),
]


def turn_head(V, start, end, deg):
    """Turn the neck and head about the head joint, the neck by a share."""
    pivot = np.array(HEAD_JOINT)
    out = V.copy()
    for i in range(start, end):
        p = V[i]
        share = smooth(-0.13, -0.24, p[2])
        a = math.radians(deg) * share
        d = p - pivot
        ca, sa = math.cos(a), math.sin(a)
        out[i] = pivot + np.array([d[0] * ca + d[2] * sa, d[1], -d[0] * sa + d[2] * ca])
    return out


def build(level=0, head_turn=0.0, rest=False, sheet=False):
    if rest:
        head_turn = 0.0
    m = Model()
    parts = {}

    a0 = m.nv
    m.tag = "body"
    body(m, level)
    RANGES["body"] = (a0, m.nv)
    parts["body"] = (m.V[-1], m.T[-1] - (m.nv - len(m.V[-1])), "body")
    a0 = m.nv
    m.tag = "tail+tail_tip"
    tpf = tail(m, level, sheet)
    RANGES["tail"] = (a0, m.nv)
    a0 = m.nv
    m.tag = "head"
    neck(m, level)
    RANGES["neck"] = (a0, m.nv)
    parts["neck"] = (m.V[-1], m.T[-1] - (m.nv - len(m.V[-1])), "head")
    a0 = m.nv
    m.tag = "head"
    head(m, level)
    RANGES["head"] = (a0, m.nv)
    for side in (-1, 1):
        s = "l" if side < 0 else "r"
        for fore in (True, False):
            a0 = m.nv
            m.tag = f"leg_{'f' if fore else 'h'}{s}"
            leg(m, level, side, fore, rest, sheet)
            RANGES[f"{'fore' if fore else 'hind'}_{s}"] = (a0, m.nv)
    a0 = m.nv
    RANGES["nape"] = (a0, a0)
    spines(m, level, parts, tpf, sheet)
    RANGES["spines"] = (a0, m.nv)
    V, T, C = m.arrays()
    tags = m.tags
    if head_turn:
        V = turn_head(V, RANGES["neck"][0], RANGES["head"][1], head_turn)
        V = turn_head(V, *RANGES["nape"], head_turn)
    TAGS[:] = tags
    JOINTS.clear()
    JOINTS.update({b: np.array(j) * SCALE for b, _, j, _ in BONES})
    return V * SCALE, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 3)} .. {np.round(V.max(0), 3)}")
