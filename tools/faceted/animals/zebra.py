"""Plains zebra, from the horse (horse.py) with no sheet.

The horse's tables and rig (the voxel zebra is `like` horse at 0.92), with its
own parts swapped in for the length of `build()` (_form.swapped): the body,
neck, head and legs rebuilt from the horse's tables with a ring on every
stripe's edge, so each stripe is a band of whole faces rather than a smudge of
painted facets (the skill's coat-pattern notes; `kit.split_at` cost more here).
Black stripes on white: upright bands round the body and neck that line up
where the neck leaves the chest, a black line down the spine, level bands
round the legs and across the haunch, bands across the face to a black muzzle.
An upright brush of a mane (as the foal's), striped and tipped black; a thin
tail ending in a black tuft; big ears, white with black tips.

The part functions read the base module `B`, so zebra_juvenile.py runs the
same code on the foal (horse_juvenile.py) in its own colours.
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import horse  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, Model, hash3, split_at, full_ring, horn, mix, path_frames, place, poly, rgb, seat_eye, skin, surface_hit, unit  # noqa: E402,F401

NAME = "zebra"
TITLE = "Plains zebra"
GAME_CREATURE = "zebra"
B = horse                    # the module whose tables and rig this builds on
K = 0.92                     # the zebra entry's scale against the horse
SCALE = 1.2389 * K           # the horse's final size (tools/faceted/sizes.json) times that
REFS = {}
ORGANIC = 0.45               # low, so the stripes' edges stay bands

WHITE = rgb(240, 236, 228)
WHITE_LOW = rgb(222, 218, 210)   # belly and inner legs, a little shaded
BLACK = rgb(24, 24, 30)
MANE_TIP = rgb(20, 20, 24)
MUZZLE = rgb(36, 34, 36)
EAR_IN = rgb(200, 196, 190)
HOOF = rgb(46, 44, 44)
LID = rgb(30, 28, 30)
EYE = rgb(12, 11, 11)
ACCENTS = [BLACK, HOOF, LID, EYE]

PERIOD = 0.165      # body and neck: one black and one white band, metres along z
LEG_BANDS = 4      # black bands round each fore leg, elbow to fetlock
HIND_BANDS = 5     # and round each hind leg, haunch to fetlock
FACE_BANDS = 3     # black bands across the face between the eye and the muzzle


def body_edges():
    """Every stripe edge along z, shared by the neck and the body, so the bands
    line up where the neck leaves the chest."""
    z0 = min(r[0] for r in B.NECK) - 0.03
    z1 = B.BODY[-1][0] - 0.06
    n = int(round((z1 - z0) / PERIOD))
    return np.linspace(z0, z1, 2 * n + 1)


def black_band(x, edges):
    """True between edges 2k+1 and 2k+2 (counting from 1): every other band, starting black."""
    b = int(np.searchsorted(edges, x))
    return 1 <= b <= len(edges) - 1 and b % 2 == 1


def interp_rows(table, key, at):
    """Rows of `table` (tuples) at the values `at` of column `key`, every column interpolated."""
    xs = [r[key] for r in table]
    order = np.argsort(xs)
    xs = np.array(xs)[order]
    return [tuple(float(np.interp(a, xs, np.array([r[c] for r in table])[order])) for c in range(len(table[0])))
            for a in at]


# ------------------------------------------------------------------ body

def section(top, bot, w, keel, level):
    d = top - bot
    if level == 0:
        return [(0, top), (0.22 * w, top - 0.008 * d), (0.80 * w, top - 0.10 * d), (w, top - 0.42 * d),
                (keel * w * 1.2, top - 0.86 * d), (0, bot)]
    return [(0, top), (0.80 * w, top - 0.12 * d), (w, top - 0.45 * d), (keel * w, top - 0.86 * d), (0, bot)]


def body(m, level):
    E = body_edges()
    zs = [B.BODY[0][0]] + [e for e in E if B.BODY[0][0] + 0.02 < e < B.BODY[-1][0] - 0.02] + [B.BODY[-1][0]]
    rows = interp_rows(B.BODY, 0, zs)
    rings = [np.array([(x, y, z) for x, y in full_ring(section(top, bot, w, k, level))]) for z, top, bot, w, k in rows]
    k = len(rings[0])

    def col(c, i, j):
        if level == 0 and min(j, k - 1 - j) == 0 and 0 < i < len(rows) - 1:
            return BLACK  # the line down the spine
        if black_band(c[2], E):
            return BLACK
        return WHITE_LOW if c[1] < B.BODY[3][2] + 0.10 else WHITE

    f, l = rows[0], rows[-1]
    skin(m, rings, col, start=(0, (f[1] + f[2]) / 2, f[0] - 0.02), end=(0, (l[1] + l[2]) / 2, l[0] + 0.03),
         jitter=0.004 if level == 0 else 0.003, organic=ORGANIC)


# ------------------------------------------------------------------ neck, mane

def neck(m, level):
    E = body_edges()
    n0, n1 = B.NECK[0][0], B.NECK[-1][0]  # the root (inside the shoulders) and the end in the head
    zs = [n0] + [e for e in E[::-1] if n1 + 0.02 < e < n0 - 0.02] + [n1]
    rows = interp_rows(B.NECK, 0, zs)
    # the root slice sunk under the withers: left standing as the neck dropped to graze,
    # its crest showed over the shoulders as a flap
    rows[0] = (rows[0][0], rows[0][1] - 0.09, rows[0][2], rows[0][3])
    rings = []
    for z, top, bot, w in rows:
        a = (top - bot) / 2
        c = (top + bot) / 2
        rings.append(np.array([(x, c + y, z) for x, y in full_ring(B.neck_half(a, w, a))]))

    def col(c, i, j):
        return BLACK if black_band(c[2], E) else WHITE

    z, top, bot, w = rows[-1]
    skin(m, rings, col, start="flat", end=(0, (top + bot) / 2 + 0.03, z - 0.05), jitter=0.005 if level == 0 else 0.003,
         seed=1, organic=ORGANIC)


def mane(m, level):
    """An upright brush along the crest, striped as the neck under it, the tips black."""
    E = body_edges()
    zs_rows = [r[0] for r in MANE_ROWS()]
    lo, hi = min(zs_rows), max(zs_rows)
    zs = [lo] + [e for e in E if lo + 0.015 < e < hi - 0.015] + [hi]
    rings = []
    for i, z in enumerate(zs):
        h, t = (np.interp(z, zs_rows, [r[k] for r in MANE_ROWS()]) for k in (1, 2))
        _, crest = B.neck_side(z, 0.0)
        half = [(0.0, crest + h), (t * 0.6, crest + h * 0.62), (t, crest + 0.005), (0.0, crest - 0.045)]
        rings.append(np.array([(x, y, z) for x, y in full_ring(half)]))
    k = len(rings[0])

    def col(c, i, j):
        if min(j, k - 1 - j) == 0:
            return MANE_TIP
        return BLACK if black_band(c[2], E) else WHITE

    skin(m, rings, col, start="flat", end="flat", jitter=0.0, seed=9, organic=0.0)


def MANE_ROWS():
    """z, height over the crest and half-thickness, from the neck's crest: from the poll to the withers."""
    zb = B.NECK[0][0] - 0.12  # stops short of the withers, or it stood up as a fin when grazing
    zf = B.NECK[-1][0] - 0.06
    L = zb - zf
    return [(zf, 0.05, 0.020), (zf + 0.12 * L, 0.10, 0.026), (zf + 0.45 * L, 0.11, 0.028),
            (zf + 0.80 * L, 0.08, 0.024), (zb - 0.02, 0.02, 0.014)]


# ------------------------------------------------------------------ head

EYE_RISE = {"horse": 0.42, "horse_juvenile": 0.27}  # the eye's height above the axis, a share of the head's
EYE_K = {"horse": 1.0, "horse_juvenile": 1.35}


def head_rows():
    e = B.EYE_S
    face = list(np.linspace(e + 0.08, 0.78, 2 * FACE_BANDS + 1))
    ss = [B.HEAD[0][0], e - 0.11, e - 0.05] + face + [0.86, 0.93, B.HEAD[-1][0]]
    hs = [s for s, _ in B.HEAD]
    rows = []
    for s in ss:
        h = tuple(float(np.interp(s, hs, [p[c] for _, p in B.HEAD])) for c in range(5))
        rows.append((s, h))
    return rows, face


def head(m, level):
    rows, face = head_rows()
    if level:
        rows = [rows[i] for i in range(len(rows)) if i not in (len(rows) - 3,)]
    path = [B.head_at(s) for s, _ in rows]
    fr = path_frames(path)
    rings = [place(p, u, v, full_ring(B.head_half(*h, level=1))) for p, (t, u, v), (_, h) in zip(path, fr, rows)]
    hb, hn = np.array(B.HEAD_BACK), np.array(B.HEAD_NOSE)
    ax = hn - hb
    e = B.EYE_S

    def col(c, i, j):
        s = float((c - hb) @ ax / (ax @ ax))
        if s > 0.80:
            return MUZZLE
        if e - 0.11 < s < e - 0.05:
            return BLACK  # the stripe behind the eye
        if s >= face[0] and black_band(s, np.array(face)):
            return BLACK
        return WHITE

    skin(m, rings, col, start=B.head_at(-0.24), end=B.head_at(1.0) - fr[-1][2] * 0.02, jitter=0.002 if level == 0 else 0.0,
         seed=2, organic=0.4)

    # Eyes: horse.py's almond lid round a black dome, seated by a ray from the side
    HV, HT = m.V[-1], m.T[-1] - (m.nv - len(m.V[-1]))
    t, u, v = path_frames([B.head_at(e - 0.02), B.head_at(e + 0.02)])[0]
    w, a, b, brow, jaw = dict(rows)[e] if e in dict(rows) else [float(np.interp(e, [s for s, _ in B.HEAD], [p[c] for _, p in B.HEAD])) for c in range(5)]
    n_lid = 6 if level == 0 else 4
    k_eye = EYE_K.get(B.NAME, 1.0)
    for side in (-1, 1):
        look = unit(u * side * 0.85 + t * 0.15 + v * 0.1)
        c0 = B.head_at(e) + v * (EYE_RISE.get(B.NAME, 0.42) * a)
        c, n = surface_hit(HV, HT, c0 + u * side * 0.4, -u * side)
        o = unit(n * 0.7 + look * 0.3)
        tt = unit(t - o * (t @ o))
        vv = unit(np.cross(o, tt) * side)
        if vv @ UP < 0:
            vv = -vv
        ring = []
        for q in range(n_lid):
            ang = 2 * math.pi * q / n_lid
            x, y = math.cos(ang), math.sin(ang)
            y *= 1.0 - 0.35 * max(0.0, x)
            ring.append((x * 0.036 * k_eye, (y * 0.023 - 0.006 * max(0.0, x)) * k_eye))
        outer, lid, ball = seat_eye(HV, HT, c, o, tt, vv, ring)
        skin(m, [outer, lid], lambda *_: LID)
        skin(m, [lid], lambda *_: EYE, end=ball)
    return t, u, v


def ear(m, level, side):
    """A big ear with a rounded tip, upright and a little out, a spoon open to the front
    (rabbit.py): white, black at the tip, pale grey inside."""
    s3 = np.array([side, 1.0, 1.0])
    base = B.EAR_BASE * s3
    tip = (B.EAR_BASE + (B.EAR_TIP - B.EAR_BASE) * 1.22 + np.array([0.012, 0.0, 0.0])) * s3
    axis = unit(tip - base)
    face = unit(np.array([0.40 * side, 0.0, -1.0]))
    face = unit(face - axis * (face @ axis))
    across = unit(np.cross(axis, face))
    L = np.linalg.norm(tip - base)
    k = EYE_K.get(B.NAME, 1.0) ** 0.5
    rows = [(-0.25, 0.026, 0.022), (0.10, 0.050, 0.030), (0.45, 0.060, 0.030), (0.74, 0.048, 0.024), (0.93, 0.024, 0.014)]
    if level:
        rows = [rows[i] for i in (0, 2, 4)]
    rings = []
    for s, w, th in rows:
        c = base + axis * L * s
        w, th = w * k, th * k
        rings.append(np.array([c + across * w + face * th * 0.45,
                               c + across * 0.45 * w - face * th * 0.15,
                               c - across * 0.45 * w - face * th * 0.15,
                               c - across * w + face * th * 0.45,
                               c - across * 0.70 * w - face * th,
                               c + across * 0.70 * w - face * th]))

    def col(c, i, j):
        f = (c - base) @ axis / L
        if f > 0.76:
            return BLACK
        if j in (0, 1, 2) and 0.05 < f < 0.76:
            return EAR_IN
        return BLACK if 0.38 < f < 0.52 else WHITE

    skin(m, rings, col, start="flat", end=base + axis * L * 1.0)


def forelock(m, level):
    """A short upright tuft between the ears, black and white."""
    at = np.array([0.0, B.EAR_BASE[1] + 0.01, B.EAR_BASE[2] - 0.03])
    dd = unit(UP * 0.85 + np.array([0.0, 0.0, -0.45]))
    L = 0.10
    horn(m, [at, at + dd * L * 0.5], 0.026, 0.018, 4 if level == 0 else 3, L * 0.5, WHITE, tip_from=0.6,
         mid_col=WHITE, tip_col=BLACK)


# ------------------------------------------------------------------ legs

def leg_rows(fore):
    """The leg's rows with one on every band's edge: from the elbow down on the fore
    leg (the shoulder above keeps its traced rows and takes the body's upright bands),
    from just under the hip on the hind, so the haunch is banded too."""
    rows = B.FORE if fore else B.HIND
    # the fore leg starts at the shoulder mass: the horse's shoulder-blade row, carried by
    # the neck as it drops to graze, stood up over the withers as a flap
    top = rows[1:3] if fore else rows[:1]
    if fore:  # and its front edge pulled in and down a little, or it showed as a point once the neck dropped
        x, z, y, w, f, b = top[0]
        top = [(x, z + 0.02, y - 0.05, w, f * 0.72, b)] + list(top[1:])
    y_from = rows[3][2] if fore else rows[0][2] - 0.13
    y_to = rows[-3][2] + 0.05                    # just above the fetlock
    edges = list(np.linspace(y_from, y_to, 2 * (LEG_BANDS if fore else HIND_BANDS)))
    mid = interp_rows(rows, 2, edges)
    out = list(top) + [r for r in mid if r[2] < top[-1][2] - 0.02] + list(rows[-3:])
    return out, np.array(sorted(edges))


def leg(m, level, side, fore, rest=False):
    rows, edges = leg_rows(fore)
    stride, top = ((0.0, 1.0) if side < 0 else (0.15, 1.7)) if fore else ((0.0, 1.0) if side < 0 else (-0.34, 1.3))
    if rest:
        stride = 0.0
    path = [np.array([x * side, y, z + stride * max(0.0, 1.0 - y / top)]) for x, z, y, *_ in rows]
    sides = 5 if level == 0 else 4
    rings = []
    for p, (t, u, v), (x, z, y, w, f, b) in zip(path, path_frames(path, flip_up=False), rows):
        pts = []
        for kk in range(sides):
            a = 2 * math.pi * kk / sides
            ca, sa = math.cos(a), math.sin(a)
            pts.append((w * ca, (b if sa > 0 else f) * sa))
        if y <= 0.001:
            ring = np.array([p + u * x + np.array([0, 0, 1.0]) * yy for x, yy in pts])
        else:
            ring = place(p, u, v, pts)
        rings.append(ring)
    E = body_edges()
    y_band = edges[-1]
    n = len(rows)
    nt = 2 if fore else 1                   # rows above the first band's edge
    L2 = len(rows) - nt - 3                 # the band edges' rows
    P = np.array(path)

    def row_at(c):
        """Where c lies along the leg, in rows (1.5: halfway from row 1 to row 2): the
        rings tilt with the leg, so a face's height alone puts some in the wrong band."""
        best, at = 1e9, 0.0
        for r in range(n - 1):
            d = P[r + 1] - P[r]
            t = min(max(float((c - P[r]) @ d / (d @ d)), 0.0), 1.0)
            dist = float(np.linalg.norm(P[r] + d * t - c))
            if dist < best:
                best, at = dist, r + t
        return at

    def col(c, *_):
        rc = row_at(c)
        if rc >= n - 2:
            return HOOF
        if rc < nt:  # the shoulder or the croup over the haunch: the body's upright bands
            return BLACK if black_band(c[2], E) else WHITE
        e = int(rc - nt)
        if e >= L2 - 1:
            return BLACK  # the fetlock
        return BLACK if e % 2 == 0 else WHITE

    tmp = Model()
    skin(tmp, rings, col, start=path[0] + UP * 0.03, end="flat", jitter=0.003 if level == 0 else 0.0, seed=3 + side,
         organic=0.2)
    V, T, _ = tmp.arrays()
    if level == 0:
        # cut the shoulder's (or croup's) large faces along the body's band edges, so
        # its upright bands meet the body's instead of showing as odd black shards
        top_y = rows[nt][2]
        phase = lambda Q: math.sin(math.pi * float(np.interp(Q[2], E, np.arange(len(E)))))  # noqa: E731
        V, T = split_at(V, T, phase, 0.0, lambda Q: Q[1] > top_y - 0.03)
    tone = 0.03 + 0.06 * 0.2
    m.add(V, T, [np.clip(col(c) * (1 + tone * hash3(c * 3.3)), 0, 1) for c in (V[t].mean(0) for t in T)])


def tail(m, level):
    """From inside the rump down the buttocks, thin and banded, to a black tuft at the hocks."""
    r0, r1 = np.array(B.TAIL[0][0]), np.array(B.TAIL[1][0])
    y = r1[1]
    pts = [r0, r1, r1 + np.array([0, -0.12, 0.06]), np.array([0, y * 0.74, r1[2] + 0.09]),
           np.array([0, y * 0.58, r1[2] + 0.10]), np.array([0, y * 0.47, r1[2] + 0.105]),
           np.array([0, y * 0.40, r1[2] + 0.11])]
    widths = [0.040, 0.042, 0.032, 0.024, 0.036, 0.048, 0.030]
    if level:
        keep = (0, 1, 3, 5, 6)
        pts, widths = [pts[i] for i in keep], [widths[i] for i in keep]
    fr = path_frames(pts, flip_up=False)
    rings = [place(p, u, v, poly(5, w, w, math.pi / 2)) for p, (t, u, v), w in zip(pts, fr, widths)]
    tuft = y * 0.62

    def col(c, i, j):
        if c[1] < tuft:
            return MANE_TIP
        return BLACK if i % 2 == 1 else WHITE

    skin(m, rings, col, start="flat", end=np.array([0, y * 0.35, r1[2] + 0.11]), jitter=0.0, seed=7, organic=0.0)


# ------------------------------------------------------------------ rig and build

PARTS = dict(body=body, neck=neck, mane=mane, head=head, ear=ear, forelock=forelock, leg=leg, tail=tail)
RANGES = horse.RANGES
TAGS = horse.TAGS
JOINTS = {}
# The horse's graze numbers left the zebra's nose 18 cm off the grass (the horse's too): the
# neck joint goes lower and further back in the chest, with a longer blend, and the head
# lifts a little on it, so the muzzle touches at the top of the nibble (feed_head + 0.08).
NECK_AT = (0.0, 0.93, -0.39)
NECK_BLEND = 0.30
BONES = [(b, p, NECK_AT if b == "neck" else j, (NECK_BLEND if b == "neck" else L) * SCALE / horse.SCALE)
         for b, p, j, L in horse.BONES]  # blends are game metres on the scaled model
FEED = {"feed_head": -0.38, "feed_crouch": 0.0}
HEAD_BACK, HEAD_NOSE, EYE_S, head_at = horse.HEAD_BACK, horse.HEAD_NOSE, horse.EYE_S, horse.head_at
HEAD_FOCUS = tuple(np.array(horse.HEAD_FOCUS) * SCALE)


def build(level=0, head_turn=22.0, rest=False):
    """B.build with the zebra's parts, at this module's SCALE."""
    V, T, C = swapped(B, dict(PARTS, SCALE=SCALE), B.build, level, head_turn, rest)
    JOINTS.clear()
    JOINTS.update(B.JOINTS)
    JOINTS["neck"] = np.array(NECK_AT) * SCALE
    return V, T, C


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv, rest=True)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
