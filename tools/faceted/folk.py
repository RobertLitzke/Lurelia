"""Faceted townsfolk: the people of the explore worlds' towns.

    python -I tools/faceted/folk.py            write library/meshes/town_*.json
    python -I tools/faceted/folk.py --look DIR  draw contact sheets there

One body is shaped here in metres (a man of 1.75 m, head toward -z) and warped
to the other shapes (`SHAPES`): a woman, a child, an old man, an old woman.
Each file is a mesh as export.py writes one, on the humanoid's rig, with three
more keys the game reads (crates/lur_play/src/folk/looks.rs):

  roles   what each colour paints ("skin", "coat", "hat"), one per colour, so
          a town can dye the same body its own way;
  shade   how light that colour is against its role's own;
  extras  parts worn or left off by name (hair, hats, beards, skirts, a
          basket), each with its near and far triangles per bone, and `hides`:
          the bones of the body it covers.

`near` and `far` are the bare body: face, trunk, arms, legs.
"""
import argparse
import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import export  # noqa: E402

ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
UP = np.array([0.0, 1.0, 0.0])

# Colours for the contact sheets and for a mesh drawn as an ordinary creature.
PAINT = {
    "skin": (206, 158, 126), "blush": (206, 148, 118), "lip": (168, 98, 84), "white": (232, 228, 218), "eye": (44, 34, 28),
    "hair": (74, 52, 36), "coat": (86, 96, 108), "trim": (66, 74, 86), "shirt": (222, 214, 196), "trousers": (92, 78, 62),
    "boot": (52, 40, 32), "skirt": (122, 66, 58), "apron": (214, 206, 190), "hat": (70, 62, 54), "band": (42, 36, 32),
    "shawl": (150, 120, 82), "straw": (196, 166, 104),
}


def hash1(p):
    s = math.sin(abs(p[0]) * 127.1 + p[1] * 311.7 + p[2] * 74.7) * 43758.5453
    return s - math.floor(s)


class Mesh:
    """Triangles, each with a role; every vertex with the bone tag it binds to."""

    def __init__(self):
        self.V, self.T, self.R, self.tags = [], [], [], []
        self.fixed = {}  # vertex -> weight, where a piece sets its own (skirts)
        self.tag = "chest"

    def add(self, V, T, roles, out=None):
        """out: a point inside the piece; faces turn away from it (else by volume)."""
        V = np.asarray(V, float)
        T = [list(t) for t in T]
        if out is None:
            P = V[np.array(T)]
            if np.einsum("ij,ij->i", P[:, 0] - V.mean(0), np.cross(P[:, 1] - V.mean(0), P[:, 2] - V.mean(0))).sum() < 0:
                T = [t[::-1] for t in T]
        else:
            for t in T:
                a, b, c = V[t[0]], V[t[1]], V[t[2]]
                if np.cross(b - a, c - a) @ ((a + b + c) / 3 - np.asarray(out, float)) < 0:
                    t.reverse()
        n = len(self.V)
        self.V += [v for v in V]
        self.T += [[i + n for i in t] for t in T]
        self.R += list(roles)
        self.tags += [self.tag] * len(V)
        return n


def loft(m, rings, role, start=None, end=None, closed=True):
    """Join rings point to point. role(row, column, centroid) -> a role, or
    None to leave that face out. start/end: a point to close on."""
    k, n = len(rings[0]), len(rings)
    V = [np.asarray(p, float) for r in rings for p in r]
    T, R = [], []

    def put(t, i, j):
        r = role(i, j, (V[t[0]] + V[t[1]] + V[t[2]]) / 3)
        if r:
            T.append(t)
            R.append(r)

    for i in range(n - 1):
        for j in range(k if closed else k - 1):
            a0, a1 = i * k + j, i * k + (j + 1) % k
            b0, b1 = a0 + k, a1 + k
            if (i + min(j, k - 1 - j)) % 2 == (1 if j * 2 >= k else 0):
                put((a0, a1, b1), i, j), put((a0, b1, b0), i, j)
            else:
                put((a0, a1, b0), i, j), put((a1, b1, b0), i, j)
    for cap, i in ((start, 0), (end, n - 1)):
        if cap is None:
            continue
        V.append(np.asarray(cap, float))
        for j in range(k):
            a, b = i * k + j, i * k + (j + 1) % k
            put((b, a, len(V) - 1) if i == 0 else (a, b, len(V) - 1), i if i else -1, j)
    return m.add(V, T, R)


def mirror(half):
    """A half ring (front midline to back midline) made whole, right side first."""
    return list(half) + [(-p[0],) + tuple(p[1:]) for p in half[-2:0:-1]]


# ------------------------------------------------------------------- head
# Rows from the chin up: height over the chin, then the half outline (x, z) at
# eight columns: midline, beside the nose, under the eye, cheekbone, temple,
# before the ear, behind it, back of the skull.
HEAD = [
    (0.000, [(0, -.074), (.013, -.073), (.026, -.064), (.036, -.046), (.043, -.024), (.047, .000), (.040, .034), (0, .046)]),
    (0.018, [(0, -.090), (.015, -.087), (.030, -.074), (.044, -.052), (.054, -.025), (.058, .003), (.048, .048), (0, .066)]),
    (0.041, [(0, -.085), (.015, -.083), (.031, -.073), (.050, -.050), (.062, -.022), (.066, .006), (.055, .060), (0, .080)]),
    (0.053, [(0, -.092), (.014, -.088), (.030, -.075), (.053, -.050), (.065, -.021), (.069, .008), (.059, .066), (0, .086)]),
    (0.069, [(0, -.093), (.015, -.089), (.032, -.079), (.058, -.053), (.068, -.019), (.071, .009), (.063, .072), (0, .091)]),
    (0.080, [(0, -.116), (.017, -.092), (.034, -.081), (.061, -.053), (.070, -.018), (.072, .010), (.065, .076), (0, .095)]),
    (0.113, [(0, -.098), (.012, -.083), (.032, -.075), (.058, -.056), (.069, -.018), (.073, .012), (.068, .083), (0, .101)]),
    (0.130, [(0, -.095), (.014, -.094), (.036, -.087), (.060, -.062), (.070, -.018), (.073, .012), (.069, .085), (0, .104)]),
    (0.162, [(0, -.095), (.018, -.093), (.040, -.081), (.060, -.055), (.069, -.014), (.072, .014), (.067, .083), (0, .102)]),
    (0.200, [(0, -.079), (.018, -.077), (.038, -.065), (.054, -.041), (.061, -.008), (.063, .018), (.056, .069), (0, .087)]),
    (0.226, [(0, -.043), (.012, -.041), (.025, -.033), (.036, -.018), (.040, .003), (.040, .021), (.034, .045), (0, .055)]),
]
CROWN = 0.237
CHIN = 1.513  # the man's chin, metres
HEAD_Z = -0.012


def head_point(j, y, out=0.0):
    """A point on the skull at column j (0 front to 7 back) and height y over the
    chin, `out` metres proud of it. Below the chin it runs on down the neck."""
    ys = [r[0] for r in HEAD]
    x = np.interp(y, ys, [r[1][j][0] for r in HEAD])
    z = np.interp(y, ys, [r[1][j][1] for r in HEAD])
    if y > ys[-1]:
        k = max(0.0, (CROWN - y) / (CROWN - ys[-1]))
        x, z = x * k, 0.006 + (z - 0.006) * k
    d = np.array([x, z - 0.004])
    n = np.linalg.norm(d)
    lift = max(0.0, (y - 0.15) / (CROWN - 0.15))
    d = d / n if n > 1e-6 else np.array([0.0, 0.0])
    side = math.cos(lift * math.pi / 2)
    return np.array([x + d[0] * out * side, CHIN + y + out * math.sin(lift * math.pi / 2), HEAD_Z + z + d[1] * out * side])


def head(m, far, jaw=1.0, nose=1.0, eyes=1.0, cheek=1.0):
    """jaw, nose and cheek scale those parts of the man's face, eyes the eyes."""
    m.tag = "head:rigid"
    table = []
    for y, h in HEAD:
        k = jaw + (1 - jaw) * min(1.0, y / .10)
        c = 1 + (cheek - 1) * max(0.0, 1 - abs(y - .060) / .05)
        h = [(x * k * c, z) for x, z in h]
        if .06 < y < .12:  # the nose stands less far off the face
            h[0] = (0, h[1][1] + (h[0][1] - h[1][1]) * nose)
        table.append((y, h))
    rows = table if not far else [table[i] for i in (0, 1, 3, 5, 6, 7, 9)]
    cols = range(8) if not far else (0, 1, 3, 4, 6, 7)
    ys = [y for y, _ in rows]
    rings = [mirror([(h[j][0], CHIN + y, HEAD_Z + h[j][1]) for j in cols]) for y, h in rows]
    k = len(rings[0])

    def role(i, j, c):
        s = min(j, k - 1 - j)  # the cell's place from the front
        y = c[1] - CHIN
        if i < 0:
            return "skin"
        if i >= len(ys) - 1 or (y > 0.182 and not (far or y < .20 and c[2] - HEAD_Z < -.03)) or (y > 0.12 and c[2] - HEAD_Z > 0.02):
            return "scalp"
        if y > 0.02 and c[2] - HEAD_Z > 0.045:
            return "scalp"
        if 0.041 <= y <= 0.054 and s <= (1 if not far else 0):
            return "lip"
        if 0.072 < y < 0.108 and 0.034 < abs(c[0]) < .062 and c[2] - HEAD_Z < -0.03:
            return "blush"
        if 0.070 < y < 0.084 and abs(c[0]) < 0.014:
            return "blush"
        return "skin"

    loft(m, rings, role, start=(0, CHIN + 0.006, HEAD_Z - 0.012), end=(0, CHIN + CROWN, HEAD_Z + 0.006))
    for s in (-1, 1):
        ear(m, s, far)
        eye(m, s, far, eyes)


def ear(m, s, far):
    b = np.array([0.071 * s, CHIN, HEAD_Z])
    pts = [(0, .126, .006), (0, .080, .008), (0, .122, .030), (0, .090, .026), (.013, .124, .022), (.009, .090, .020)]
    V = [b + np.array([x * s, y, z]) for x, y, z in pts]
    T = [(0, 1, 5), (0, 5, 4), (4, 5, 3), (4, 3, 2), (0, 4, 2)]
    m.add(V, T, ["blush", "skin", "skin", "skin", "skin"], out=(0.03 * s, CHIN + 0.1, HEAD_Z + 0.018))


def eye(m, s, far, size=1.0):
    """An almond of white, a dark iris, a lash line over it, and the brow."""
    c = np.array([0.0325 * s, CHIN + 0.1125, HEAD_Z - 0.0825])
    r = np.array([0.93 * s, 0.0, 0.36])  # outward along the lid
    f = np.array([0.36 * s, 0.0, -0.93])
    at = lambda x, y, z=0.0: c + r * x * size + UP * y * (size if y < .012 else 1.0) + f * z  # noqa: E731
    inside = (0, CHIN + 0.11, HEAD_Z + 0.02)
    if far:
        m.add([at(-.013, -.002), at(.015, .001), at(.001, .008), at(.001, -.006)], [(0, 1, 2), (0, 3, 1)], ["eye", "eye"], out=inside)
    else:
        m.add([at(-.0145, -.0015), at(.0005, .0070), at(.0160, .0015), at(.0010, -.0060)], [(0, 1, 2), (0, 2, 3)], ["white"] * 2, out=inside)
        m.add([at(-.0050, .0064, .0012), at(.0056, .0062, .0012), at(.0050, -.0050, .0012), at(-.0044, -.0050, .0012)], [(0, 1, 2), (0, 2, 3)], ["eye"] * 2, out=inside)
        m.add([at(-.0155, .0010, .002), at(.0005, .0098, .003), at(.0175, .0030, .002), at(.0005, .0060, .0022)], [(0, 1, 3), (1, 2, 3)], ["hair"] * 2, out=inside)
    m.add([at(-.016, .0175, .008), at(.004, .0235, .009), at(.021, .0165, .004), at(.004, .0180, .0095)], [(0, 1, 3), (1, 2, 3)], ["hair"] * 2, out=inside)


# ---------------------------------------------------- what the head wears

def shell(m, starts, thick, role, rows=4, edge=0.006, top=CROWN, far=False, lift=0.0):
    """A cap over the skull: each column from its own start height (over the
    chin) up to the crown, `thick` metres proud. Hair, caps, scarves, hoods."""
    if far:
        rows = max(2, rows - 2)
    grid = []
    for i in range(rows + 1):
        u = i / rows
        half = []
        for j in range(8):
            y0 = starts[j]
            y = y0 + (top - 0.012 - y0) * u ** 0.85
            out = edge + (thick - edge) * math.sin(min(1.0, u * 1.8) * math.pi / 2)
            p = head_point(j, max(y, 0.0) if j < 5 else max(y, 0.018), out)
            if y < 0.018 and j >= 5:  # down the neck
                p[1] = CHIN + y
                p[2] += 0.02 * (0.018 - y) / 0.1
            if j in (0, 7):
                p[0] = 0.0
            p[1] += lift * u
            half.append(tuple(p))
        grid.append(mirror(half))
    inner = []
    for j in range(8):
        p = np.array(grid[0][j])
        c = np.array([0.0, p[1], HEAD_Z + 0.004])
        q = c + (p - c) * 0.90
        inner.append(tuple(q))
    m.tag = "head:rigid"
    tip = head_point(0, top, thick)
    top_of = lambda c: "hairtop" if role == "hair" and c[1] > CHIN + .186 else role  # noqa: E731
    loft(m, [mirror(inner)] + grid, lambda i, j, c: top_of(c), end=(0, tip[1] + lift, HEAD_Z + 0.006))


def hair_short(m, far):
    shell(m, [.186, .184, .172, .150, .112, .124, .040, .026], .014, "hair", far=far)


def hair_parted(m, far):
    shell(m, [.178, .182, .164, .138, .092, .112, .018, .004], .019, "hair", far=far)


def hair_bald(m, far):
    """A fringe round the back; the crown is the scalp, painted as skin."""
    m.tag = "head:rigid"
    lo, hi = [.100, .118, .045, .030], [.158, .162, .150, .146]
    cols = (4, 5, 6, 7)
    a = [tuple(head_point(j, y, .004)) for j, y in zip(cols, lo)]
    b = [tuple(head_point(j, (y0 + y1) / 2, .012)) for j, y0, y1 in zip(cols, lo, hi)]
    c = [tuple(head_point(j, y, .002)) for j, y in zip(cols, hi)]
    whole = lambda r: r + [(-p[0], p[1], p[2]) for p in r[-2::-1]]  # noqa: E731
    n = len(m.T)
    loft(m, [whole(a), whole(b), whole(c)], lambda i, j, c: "hair", closed=False)
    turn_out(m, n, (0, CHIN + 0.1, HEAD_Z + 0.01))


def turn_out(m, first, inside):
    for t in m.T[first:]:
        a, b, c = (m.V[i] for i in t)
        if np.cross(b - a, c - a) @ ((a + b + c) / 3 - np.asarray(inside, float)) < 0:
            t.reverse()


def hair_long(m, far):
    shell(m, [.182, .184, .160, .118, .040, .000, -.060, -.075], .020, "hair", rows=5, far=far)


def hair_bun(m, far):
    shell(m, [.182, .180, .160, .134, .100, .100, .030, .020], .016, "hair", far=far)
    ball(m, (0, CHIN + .140, HEAD_Z + .128), (.034, .034, .030), "hair", far)


def hair_braids(m, far):
    shell(m, [.182, .180, .160, .134, .096, .080, .026, .016], .016, "hair", far=far)
    for s in (-1, 1):
        path = [(.066, .050, .036), (.080, -.02, .040), (.092, -.09, .010), (.088, -.17, -.050), (.084, -.24, -.078)]
        tube(m, [np.array([x * s, CHIN + y, HEAD_Z + z]) for x, y, z in path], [.013, .017, .016, .014, .006], "hair", 4)


def beard(m, far):
    m.tag = "head:rigid"
    # from the sideburns down under the chin, clear of the mouth
    top = [.036, .038, .046, .066, .094]
    low = [-.018, -.016, -.012, .004, .050]
    out = [.020, .019, .015, .011, .005]
    a = [tuple(head_point(j, max(t, 0), .003)) for j, t in enumerate(top)]
    b = [tuple(head_point(j, max((t + lo) / 2, 0.004), o)) for j, (t, lo, o) in enumerate(zip(top, low, out))]
    c = []
    for j, (lo, o) in enumerate(zip(low, out)):
        p = head_point(j, max(lo, 0.0), o * 0.7)
        p[1] = CHIN + lo
        c.append(tuple(p))
    u = [(p[0] * 0.6, CHIN + max(lo, -0.004) + .004, HEAD_Z + (p[2] - HEAD_Z) * 0.45) for p, lo in zip(c, low)]
    whole = lambda r: [(-p[0], p[1], p[2]) for p in r[:0:-1]] + r  # noqa: E731
    n = len(m.T)
    loft(m, [whole(a), whole(b), whole(c), whole(u)], lambda i, j, c: "hair", closed=False)
    turn_out(m, n, (0, CHIN + 0.03, HEAD_Z + 0.0))
    moustache(m, far)


def moustache(m, far):
    m.tag = "head:rigid"
    for s in (-1, 1):
        V = [np.array([x * s, CHIN + y, HEAD_Z + z]) for x, y, z in
             [(0, .069, -.095), (0, .058, -.101), (.018, .066, -.095), (.016, .054, -.098), (.036, .050, -.078)]]
        m.add(V, [(0, 1, 3), (0, 3, 2), (2, 3, 4)], ["hair"] * 3, out=(0, CHIN + .06, HEAD_Z))


def ball(m, c, r, role, far=False, sides=8, tag="head:rigid"):
    m.tag = tag
    sides = sides if not far else 5
    rows = (-.7, 0.0, .7) if not far else (-.4, .5)
    rings = []
    for h in rows:
        w = math.sqrt(1 - h * h)
        rings.append([(c[0] + r[0] * w * math.sin(a), c[1] + r[1] * h, c[2] - r[2] * w * math.cos(a)) for a in np.arange(sides) * 2 * math.pi / sides])
    loft(m, rings, lambda *_: role, start=(c[0], c[1] - r[1], c[2]), end=(c[0], c[1] + r[1], c[2]))


def tube(m, path, radii, role, sides=5, cap=True):
    P = [np.asarray(p, float) for p in path]
    rings = []
    for i, p in enumerate(P):
        t = P[min(i + 1, len(P) - 1)] - P[max(i - 1, 0)]
        t = t / np.linalg.norm(t)
        ref = np.array([0.0, 0.0, 1.0]) if abs(t[2]) < 0.8 else np.array([1.0, 0, 0])
        u = np.cross(t, ref)
        u /= np.linalg.norm(u)
        v = np.cross(t, u)
        rings.append([tuple(p + radii[i] * (u * math.cos(a) + v * math.sin(a))) for a in np.arange(sides) * 2 * math.pi / sides])
    loft(m, rings, lambda *_: role, start=P[0] if cap else None, end=P[-1])


def hat_brim(m, far, crown=.105, wide=.070, curl=.012, taper=.80, back=0.0, crease=.018, droop=0.0):
    """A felt or straw hat: a crown over the skull, a band, and a brim turned
    up `curl` at the sides or hanging `droop` all round."""
    m.tag = "head:rigid"
    sides = 12 if not far else 8
    y0 = CHIN + .168
    ang = (np.arange(sides) + 0.0) * 2 * math.pi / sides
    base = lambda a, g: (math.sin(a) * (.076 + g), HEAD_Z + .004 - math.cos(a) * (.100 + g))  # noqa: E731

    def ring(y, g, k=1.0):
        out = []
        for a in ang:
            x, z = base(a, g)
            out.append((x * k, y, HEAD_Z + .004 + (z - HEAD_Z - .004) * k))
        return out
    lower, upper = [], []
    for a in ang:
        g = wide + back * max(0.0, -math.cos(a))
        x, z = base(a, g)
        up = curl * math.sin(a) ** 2 - droop - 0.4 * droop * max(0.0, -math.cos(a))
        lower.append((x, y0 + up - .003, z))
        upper.append((x, y0 + up + .003, z))
    under = ring(y0 - .004, .000)
    rings = [under, lower, upper, ring(y0 + .005, .008), ring(y0 + .024, .007), ring(y0 + crown * .86, .004, taper + .04), ring(y0 + crown, -.006, taper - .06)]
    if far:
        rings = [under, lower, ring(y0 + .005, .008), ring(y0 + crown, -.004, taper)]
    band = 3 if not far else -5
    loft(m, rings, lambda i, j, c: "band" if i == band else "hat", end=(0, y0 + crown - crease, HEAD_Z + .004))


def hat_felt(m, far):
    hat_brim(m, far)


def hat_wide(m, far):
    hat_brim(m, far, crown=.115, wide=.105, curl=.040, taper=.82, crease=.030)


def hat_straw(m, far):
    hat_brim(m, far, crown=.090, wide=.100, curl=.006, taper=.84, crease=-.006, droop=.010)


def hat_souwester(m, far):
    hat_brim(m, far, crown=.080, wide=.030, curl=0.0, taper=.72, back=.055, crease=-.010, droop=.022)


def hat_flat_cap(m, far):
    shell(m, [.176, .176, .172, .164, .160, .158, .140, .136], .028, "hat", rows=3, far=far, lift=-.004)
    m.tag = "head:rigid"
    # the peak
    a = [(x, CHIN + .176, HEAD_Z + z) for x, z in [(-.056, -.066), (-.030, -.094), (0, -.102), (.030, -.094), (.056, -.066)]]
    b = [(x, CHIN + y, HEAD_Z + z) for x, y, z in [(-.056, .168, -.086), (-.034, .160, -.128), (0, .158, -.140), (.034, .160, -.128), (.056, .168, -.086)]]
    c = [(x, y - .006, z) for x, y, z in b]
    d = [(x, y - .010, z) for x, y, z in a]
    loft(m, [a, b, c, d], lambda i, j, c: "hat", closed=False)
    turn_out(m, len(m.T) - 24, (0, CHIN + .165, HEAD_Z - .06))


def hat_knit(m, far):
    shell(m, [.158, .156, .150, .142, .124, .112, .090, .084], .020, "hat", rows=3, far=far, lift=.012)
    ring = []
    for y, out in ((-.004, .012), (.000, .025), (.026, .026), (.030, .014)):
        half = [head_point(j, s + y, out) for j, s in enumerate([.158, .156, .150, .142, .124, .112, .090, .084])]
        half[0][0] = half[7][0] = 0.0
        ring.append(mirror([tuple(p) for p in half]))
    m.tag = "head:rigid"
    if far:
        ring = ring[::3]
    loft(m, ring, lambda i, j, c: "band")


def hat_scarf(m, far):
    """A headscarf tied under the chin."""
    shell(m, [.176, .172, .150, .112, .046, .008, -.020, -.028], .017, "hat", rows=5, far=far)
    m.tag = "head:rigid"
    for s in (-1, 1):
        p = [head_point(4, .046, .012), head_point(5, .010, .012), np.array([.004, CHIN - .010, HEAD_Z - .070]), np.array([.010, CHIN - .030, HEAD_Z - .064])]
        V = [np.array([q[0] * s, q[1], q[2]]) for q in p]
        m.add(V, [(0, 1, 2), (1, 3, 2)], ["hat"] * 2, out=(0, CHIN + .03, HEAD_Z + .01))


# ------------------------------------------------------------------- body
# A ring round the trunk: the half outline as shares of half width and of the
# reach before and behind, front midline to back midline.
ROUND = [(0, 1.0), (.36, .97), (.74, .74), (.98, .26), (.96, -.34), (.66, -.84), (0, -1.0)]


def trunk_ring(y, w, f, b, z=0.0, outline=ROUND):
    return mirror([(u * w, y, z - v * f if v > 0 else z - v * b) for u, v in outline])


# height, half width, reach before, reach behind, centre z
MAN = [
    (0.850, .172, .112, .128, .008),
    (0.930, .170, .116, .130, .008),
    (1.050, .152, .116, .104, .006),
    (1.170, .166, .126, .108, .004),
    (1.285, .188, .130, .118, .004),
    (1.375, .184, .108, .112, .008),
    (1.428, .150, .074, .084, .012),
    (1.462, .078, .058, .060, .010),
]
WOMAN = [
    (0.850, .182, .116, .138, .008),
    (0.930, .176, .114, .136, .008),
    (1.050, .134, .102, .092, .006),
    (1.165, .146, .116, .098, .004),
    (1.270, .164, .142, .106, .004),
    (1.370, .162, .102, .102, .008),
    (1.428, .138, .066, .078, .012),
    (1.462, .068, .052, .056, .010),
]
ELDER = [
    (0.850, .176, .132, .130, .008),
    (0.930, .176, .146, .130, .004),
    (1.050, .168, .152, .110, .002),
    (1.170, .170, .140, .116, .006),
    (1.285, .182, .124, .128, .010),
    (1.375, .174, .102, .124, .014),
    (1.428, .146, .070, .094, .016),
    (1.462, .074, .056, .062, .012),
]


def trunk(m, table, far):
    m.tag = "pelvis+spine+chest"
    rows = table if not far else [table[i] for i in (0, 2, 4, 5, 7)]
    outline = ROUND if not far else [ROUND[i] for i in (0, 1, 3, 4, 6)]
    rings = [trunk_ring(*r, outline=outline) for r in rows]
    k = len(rings[0])

    def role(i, j, c):
        s = min(j, k - 1 - j)
        if i == len(rows) - 1:
            return None
        if c[2] < 0 and s == 0 and c[1] > 1.0:  # between the fronts of the coat
            return "vest" if c[1] < 1.27 else "shirt"
        if c[2] < 0 and s == 1 and c[1] > 1.24 and abs(c[0]) < 0.115:
            return "trim"
        if c[1] > 1.43:
            return "trim"
        return "coat"

    loft(m, rings, role, start=(0, .845, .01))
    if not far:  # the collar, standing off the neck
        m.tag = "chest"
        a = trunk_ring(1.446, .092, .066, .072, .010)
        b = trunk_ring(1.490, .070, .058, .062, .010)
        k = len(a)
        n = len(m.T)
        loft(m, [a, b], lambda i, j, c: "trim" if min(j, k - 1 - j) > 0 else None)
        turn_out(m, n, (0, 1.46, .01))


def neck(m, far):
    m.tag = "neck:rigid"
    sides = 8 if not far else 5
    rings = []
    for y, r, z in ((1.425, .062, .014), (1.475, .054, .010), (1.545, .053, .002)):
        rings.append([(r * math.sin(a), y, z - r * 1.06 * math.cos(a)) for a in (np.arange(sides) + .5) * 2 * math.pi / sides])
    loft(m, rings, lambda i, j, c: "shirt" if c[1] < 1.462 and False else "skin")


def oval(c, rx, f, b, sides, turn=0.0, tilt=0.0):
    """A level ring round c: half width rx, reach f before and b behind. tilt
    lifts its outer side."""
    out = []
    for k in range(sides):
        a = 2 * math.pi * (k + turn) / sides
        x, z = math.sin(a) * rx, -math.cos(a)
        out.append((c[0] + x, c[1] + tilt * x, c[2] + (z * f if z < 0 else z * b)))
    return out


def arm(m, s, far):
    m.tag = "arm_S+fore_S+hand_S".replace("S", "l" if s < 0 else "r")
    sides = 6 if not far else 4
    rows = [  # x, y, z, half width, before, behind
        (.166, 1.415, .010, .030, .046, .048),
        (.180, 1.375, .010, .048, .060, .062),
        (.192, 1.300, .010, .047, .056, .056),
        (.199, 1.150, .012, .039, .045, .046),
        (.203, 1.070, .004, .040, .046, .044),
        (.210, 0.915, -.012, .034, .037, .036),
    ]
    if far:
        rows = [rows[i] for i in (0, 1, 3, 5)]
    rings = [oval((x * s, y, z), w, f, b, sides, .5, .35 * s if i == 0 else 0.0) for i, (x, y, z, w, f, b) in enumerate(rows)]
    n = len(rows)
    loft(m, rings, lambda i, j, c: "cuff" if i == n - 2 and c[1] < .95 else "coat", start=(.150 * s, 1.420, .010), end=(.210 * s, .918, -.012))
    # the hand: a wrist, the palm, fingers curled a little toward the thigh
    hx = .210
    hand = [(hx, .925, -.012, .017, .022, .022), (hx + .002, .880, -.016, .016, .034, .028), (hx + .001, .842, -.022, .014, .038, .028), (hx - .006, .800, -.028, .011, .030, .024), (hx - .018, .768, -.028, .008, .020, .018)]
    if far:
        hand = [hand[0], hand[2], hand[4]]
    loft(m, [oval((x * s, y, z), w, f, b, sides, .5) for x, y, z, w, f, b in hand], lambda i, j, c: "skin" if i < 2 else "blush", end=((hx - .022) * s, .764, -.028))
    if not far:
        V = [np.array([x * s, y, z]) for x, y, z in [(hx - .012, .888, -.040), (hx + .008, .888, -.040), (hx - .002, .862, -.030), (hx - .010, .838, -.066), (hx + .001, .826, -.060)]]
        m.add(V, [(0, 1, 4), (0, 4, 3), (0, 3, 2), (1, 2, 4), (2, 3, 4)], ["skin"] * 5, out=((hx - .003) * s, .862, -.044))


LEG = [  # x, y, z, half width, before, behind
    (.080, .905, .006, .078, .098, .112),
    (.090, .800, .004, .077, .086, .094),
    (.088, .650, .002, .064, .072, .072),
    (.086, .500, -.002, .053, .060, .056),
    (.085, .400, .006, .051, .052, .062),
    (.083, .240, .010, .045, .046, .050),
    (.082, .115, .010, .044, .050, .046),
]


def leg(m, s, far):
    side = "l" if s < 0 else "r"
    m.tag = f"thigh_{side}+shin_{side}"
    sides = 6 if not far else 5
    rows = LEG if not far else [LEG[i] for i in (0, 2, 3, 6)]
    rings = [oval((x * s, y, z), w, f, b, sides, .5) for x, y, z, w, f, b in rows]
    loft(m, rings, lambda i, j, c: "trousers" if c[1] > .30 else "shin", start=(.06 * s, .93, .006))
    foot(m, s, far)


def foot(m, s, far):
    side = "l" if s < 0 else "r"
    m.tag = f"shin_{side}+foot_{side}"
    x = .082
    # half outlines from the ankle down to the sole: x half width at heel, instep, ball, toe
    shaft = [oval((x * s, y, .012), w, f, b, 6 if not far else 5, .5) for y, w, f, b in ((.150, .043, .050, .047), (.095, .040, .056, .044))]
    loft(m, shaft, lambda *_: "boot")
    m.tag = f"foot_{side}:rigid"

    def slab(y, k, toe):
        out = [(0, .072), (.030, .056), (.034, .000), (.040, -.090), (.030, -.140), (0, toe)]
        r = [((x + u * k) * s, y, z * (1.0 if z > 0 else 1.0)) for u, z in out] + [((x - u * k * .86) * s, y, z) for u, z in out[-2:0:-1]]
        return r
    rows = [slab(0.0, 1.06, -.168), slab(.026, 1.08, -.170), [((x + (p[0] * s - x) * .90) * s, h, max(p[2], lim)) for p, h, lim in zip(slab(0, 1, -.160), (.105, .104, .100, .066, .046, .044, .046, .066, .100, .104), (0, 0, -.045, -.092, -.138, -.156, -.138, -.092, -.045, 0))]]
    loft(m, rows, lambda i, j, c: "sole" if i == 0 else "boot", end=(x * s, .100, -.005), start=(x * s, 0.0, -.05))


# ------------------------------------------------------------- worn parts

def skirt(m, table, far, hem, flare, tag_role="skirt", top=1.055, opening=False, sit=False):
    """Cloth from the waist to `hem`, over both legs. Each side turns with its
    own thigh by a share that grows from the hip down and from the midline out,
    so the front and back of the cloth stay whole however the legs go."""
    outline = ROUND if not far else [ROUND[i] for i in (0, 1, 3, 4, 6)]
    ys = [r[0] for r in table]
    at = lambda y: [float(np.interp(y, ys, [r[c] for r in table])) for c in range(1, 5)]  # noqa: E731
    n = 4 if not far else 3
    if sit:
        flare *= .45
    rings = []
    for i in range(n + 1):
        u = i / n
        y = top + (hem - top) * u
        w, f, b, z = at(max(y, .850))
        g = .012 + flare * max(0.0, u - .12) ** 0.9
        rings.append(trunk_ring(y, w + g * .80, f + g, b + g, z, outline))
    k = len(rings[0])

    def role(i, j, c):
        s = min(j, k - 1 - j)
        if opening and c[2] < 0 and s == 0:
            return None
        if tag_role == "skirt" and c[2] < 0 and s == 0:
            return "apron"
        return tag_role

    if sit and hem < .45:  # a ring at the knee, for the cloth to bend at
        rings[2 if not far else 1] = trunk_ring(.505, *[a + b for a, b in zip(at(.85)[:3], [.05, .06, .06])], at(.85)[3], outline)
    first = len(m.V)
    m.tag = "skirt"
    ft = len(m.T)
    loft(m, rings, role)
    turn_out(m, ft, (0, .7, .006))
    hip = .879
    for q in range(first, len(m.V)):
        p = m.V[q]
        d = max(0.0, min(1.0, (hip - p[1] + .02) / .30))
        across = min(1.0, abs(p[0]) / .11)
        if sit:
            m.fixed[q] = 1.0 - max(0.0, min(1.0, (hip - p[1] + .05) / .12))
        else:
            m.fixed[q] = 1.0 - .62 * d * across


def shawl(m, table, far, low=1.12):
    m.tag = "chest"
    rows = [(1.472, .088, .066, .074, .010), (1.440, .176, .094, .108, .012), (1.385, .246, .130, .140, .010), (1.260, .266, .152, .154, .008), (low, .262, .162, .164, .006)]
    if far:
        rows = [rows[i] for i in (0, 2, 4)]
    outline = ROUND if not far else [ROUND[i] for i in (0, 1, 3, 4, 6)]
    rings = [trunk_ring(*r, outline=outline) for r in rows]
    for q, p in enumerate(rings[-1]):  # longest before and behind, short over the arms
        rings[-1][q] = (p[0], p[1] + .09 * min(1.0, abs(p[0]) / .22), p[2])
    n = len(m.T)
    loft(m, rings, lambda i, j, c: "shawl")
    turn_out(m, n, (0, 1.3, .006))


def basket(m, far):
    m.tag = "hand_r:rigid"
    c = np.array([.232, .640, -.030])
    sides = 8 if not far else 5
    rings = [[(c[0] + w * .80 * math.sin(a), c[1] + y, c[2] - w * 1.25 * math.cos(a)) for a in np.arange(sides) * 2 * math.pi / sides] for y, w in ((-.055, .070), (.010, .092), (.040, .094), (.034, .080))]
    loft(m, rings, lambda i, j, p: "band" if i == 1 and not far else "straw", start=c - UP * .055, end=c + UP * .030)
    path = [c + np.array([0, .030 + .125 * math.sin(a), -.112 * math.cos(a)]) for a in np.linspace(0, math.pi, 6 if not far else 4)]
    tube(m, path, [.006] * len(path), "straw", 3)


def cane(m, far):
    m.tag = "hand_r:rigid"
    tube(m, [(.206, .845, -.060), (.206, .815, -.045), (.208, .400, -.060), (.210, .015, -.075)], [.010, .010, .009, .008], "band", 4)
    tube(m, [(.206, .828, .020), (.206, .846, -.020), (.206, .836, -.066)], [.010, .012, .010], "band", 4)


# ------------------------------------------------------------------ shapes
JOINTS = {
    "pelvis": (0, .925, .006), "spine": (0, 1.010, .006), "chest": (0, 1.175, .006), "neck": (0, 1.448, .014), "head": (0, 1.538, .004),
    "arm_S": (.178, 1.392, .010), "fore_S": (.200, 1.138, .010), "hand_S": (.210, .905, -.012),
    "thigh_S": (.088, .879, .006), "shin_S": (.086, .492, .000), "foot_S": (.082, .090, .012),
}
BLEND = {"pelvis": 0, "spine": .06, "chest": .08, "neck": .05, "head": .03, "arm_S": .07, "fore_S": .05, "hand_S": .02, "thigh_S": .08, "shin_S": .06, "foot_S": .02}
PARENT = {"spine": "pelvis", "chest": "spine", "neck": "chest", "head": "neck", "arm_S": "chest", "fore_S": "arm_S", "hand_S": "fore_S", "thigh_S": "pelvis", "shin_S": "thigh_S", "foot_S": "shin_S"}

# The man's landmarks up the body, and where each shape has them: sole, ankle,
# knee, hip, waist, shoulder, collar, chin.
MARKS = [0.0, .090, .492, .879, 1.050, 1.392, 1.462, CHIN]
SHAPES = {
    # limb: thickness of the limbs; width: of the trunk; head: its size
    "town_man": dict(title="Townsman", marks=MARKS, limb=1.0, width=1.0, shoulder=1.0, head=1.0, stoop=0.0, table=MAN),
    "town_woman": dict(title="Townswoman", marks=[0.0, .084, .462, .828, .990, 1.300, 1.366, 1.418], limb=.86, width=.97, shoulder=.875, head=.95, stoop=0.0, table=WOMAN),
    "town_child": dict(title="Town child", marks=[0.0, .062, .310, .562, .692, .920, .966, .996], limb=.72, width=.72, shoulder=.70, head=.92, stoop=0.0, table=MAN),
    "town_elder": dict(title="Old townsman", marks=[0.0, .088, .478, .846, 1.012, 1.335, 1.402, 1.445], limb=.94, width=.98, shoulder=.95, head=.99, stoop=.24, table=ELDER),
    "town_elder_woman": dict(title="Old townswoman", marks=[0.0, .084, .446, .796, .946, 1.232, 1.296, 1.340], limb=.86, width=1.0, shoulder=.875, head=.95, stoop=.28, table=WOMAN),
}

HAIR = {"hair_short": hair_short, "hair_parted": hair_parted, "hair_bald": hair_bald, "hair_long": hair_long, "hair_bun": hair_bun, "hair_braids": hair_braids}
HATS = {"hat_felt": hat_felt, "hat_wide": hat_wide, "hat_straw": hat_straw, "hat_souwester": hat_souwester, "hat_flat_cap": hat_flat_cap, "hat_knit": hat_knit, "hat_scarf": hat_scarf}
LEGS = ["thigh_l", "thigh_r"]
WORN = {
    "town_man": ["hair_short", "hair_parted", "hair_long", "beard", "moustache", "hat_felt", "hat_wide", "hat_straw", "hat_souwester", "hat_flat_cap", "hat_knit", "tails", "shawl", "basket"],
    "town_woman": ["hair_long", "hair_bun", "hair_braids", "hat_felt", "hat_wide", "hat_straw", "hat_knit", "hat_scarf", "skirt_long", "skirt_mid", "shawl", "basket"],
    "town_child": ["hair_short", "hair_parted", "hair_long", "hair_braids", "hat_straw", "hat_flat_cap", "hat_knit", "skirt_mid"],
    "town_elder": ["hair_short", "hair_bald", "beard", "moustache", "hat_felt", "hat_wide", "hat_straw", "hat_flat_cap", "hat_knit", "tails", "shawl", "cane"],
    "town_elder_woman": ["hair_bun", "hair_braids", "hat_straw", "hat_scarf", "skirt_long", "shawl", "cane", "basket"],
}


def warp(shape, P):
    """The man's point (or points) on another shape's body."""
    P = np.atleast_2d(np.asarray(P, float)).copy()
    marks = shape["marks"]
    top, chin = MARKS[-1], marks[-1]
    y = P[:, 1]
    hs = shape["head"]
    is_head = y > top - .012
    ny = np.interp(y, MARKS, marks)
    # the limbs hang outside the trunk: thin them about their own axes
    ax = np.interp(y, [.0, .49, .879, .905, 1.138, 1.392], [.082, .086, .088, .210, .200, .178])
    out = P.copy()
    trunk_x = np.interp(y, [0.0, .879, 1.05, 1.30, 1.392, 1.462], [shape["width"], shape["width"], shape["width"], shape["shoulder"], shape["shoulder"], shape["head"]])
    out[:, 0] = P[:, 0] * trunk_x
    out[:, 2] = P[:, 2] * np.interp(y, [0.0, .879, 1.392, 1.462], [shape["limb"], shape["width"], shape["width"], shape["head"]])
    arm_like = (np.abs(P[:, 0]) > .150) & (y > .70) & (y < 1.44) & (np.abs(np.abs(P[:, 0]) - ax) < .062)
    del arm_like  # the arms are warped by tag (see `assemble`)
    out[:, 1] = ny
    hp = P[is_head]
    if len(hp):
        out[is_head, 0] = hp[:, 0] * hs
        out[is_head, 1] = chin + (hp[:, 1] - top) * hs
        out[is_head, 2] = (hp[:, 2] - HEAD_Z) * hs + HEAD_Z * shape["width"]
    return out


def warp_tagged(shape, V, tags):
    V = np.asarray(V, float)
    out = warp(shape, V)
    tags = np.array(tags)
    marks, limb, sh, wd = shape["marks"], shape["limb"], shape["shoulder"], shape["width"]
    for i, (p, t) in enumerate(zip(V, tags)):
        side = -1.0 if p[0] < 0 else 1.0
        if t.startswith("arm_") or t.startswith("hand_"):
            side = -1.0 if "_l" in t.split(":")[0].split("+")[0] else 1.0
            ax = np.interp(p[1], [.905, 1.138, 1.392], [.210, .200, .178]) * side
            az = np.interp(p[1], [.905, 1.138, 1.392], [-.012, .010, .010])
            hand = p[1] < .905
            thick = limb * 1.06 if hand else limb
            out[i, 0] = ax * sh + (p[0] - ax) * thick
            out[i, 2] = az * wd + (p[2] - az) * thick
            wrist = float(np.interp(.905, MARKS, marks))
            drop = (marks[5] - wrist)
            # an arm keeps its own length against the body's
            arm_k = (marks[-1] + .237 * shape["head"]) / 1.75
            out[i, 1] = marks[5] + (p[1] - 1.392) * arm_k if not hand else marks[5] - .487 * arm_k + (p[1] - .905) * limb * 1.02
            del drop
        elif t.startswith(("thigh_", "shin_", "foot_")):
            ax = .086 * side
            k = np.interp(p[1], [0, .12, .879], [limb * 1.04, limb, max(limb, wd)])
            out[i, 0] = ax * wd + (p[0] - ax) * k
            out[i, 2] = p[2] * k
            if t.startswith("foot_"):
                out[i, 1] = p[1] * marks[1] / MARKS[1]
        elif t.startswith("head"):
            out[i, 0] = p[0] * shape["head"]
            out[i, 1] = marks[-1] + (p[1] - CHIN) * shape["head"]
            out[i, 2] = (p[2] - HEAD_Z) * shape["head"] + HEAD_Z * wd
    # an old back: bent forward from the waist up, the head carried level
    s = shape["stoop"]
    if s:
        y0 = marks[4] - .05
        lift = np.maximum(0.0, out[:, 1] - y0)
        out[:, 2] -= s * lift ** 2 * 1.0
        out[:, 1] -= s * lift ** 2 * .30
    return out


def joints(shape):
    names, P, tags = [], [], []
    for b, p in JOINTS.items():
        for side, s in (("l", -1), ("r", 1)) if b.endswith("_S") else (("", 1),):
            names.append(b.replace("_S", "_" + side) if side else b)
            P.append((p[0] * s, p[1], p[2]))
            tags.append(names[-1] if names[-1] not in ("head",) else "head")
    J = warp_tagged(shape, P, tags)
    return dict(zip(names, J))


FACES = {"town_man": {}, "town_woman": dict(jaw=.88, nose=.84, eyes=1.10), "town_child": dict(jaw=.92, nose=.62, eyes=1.28, cheek=1.06),
         "town_elder": dict(nose=1.10, eyes=.92), "town_elder_woman": dict(jaw=.92, nose=.95)}


def pieces(name, far):
    """The body and every worn part as (name, Mesh), in the man's metres."""
    table = SHAPES[name]["table"]
    m = Mesh()
    head(m, far, **FACES[name]), trunk(m, table, far), neck(m, far)
    for s in (-1, 1):
        arm(m, s, far), leg(m, s, far)
    out = [("body", m)]
    make = dict(HAIR, **HATS)
    make.update(beard=beard, moustache=moustache, basket=basket, cane=cane, shawl=lambda m, f: shawl(m, table, f),
                skirt_long=lambda m, f: skirt(m, table, f, .125, .130), skirt_mid=lambda m, f: skirt(m, table, f, .400, .105),
                tails=lambda m, f: skirt(m, table, f, .540, .050, "coat", top=.960, opening=True),
                skirt_long_sit=lambda m, f: skirt(m, table, f, .125, .130, sit=True), skirt_mid_sit=lambda m, f: skirt(m, table, f, .400, .105, sit=True),
                tails_sit=lambda m, f: skirt(m, table, f, .540, .050, "coat", top=.960, opening=True, sit=True))
    for w in WORN[name]:
        for v in [w] + ([w + "_sit"] if w + "_sit" in make else []):
            p = Mesh()
            make[v](p, far)
            out.append((v, p))
    return out


class Mod:
    """What export.bind asks of an animal module."""
    CARRY = []


def bones():
    out = []
    for b in JOINTS:
        sides = ("_l", "_r") if b.endswith("_S") else ("",)
        for s in sides:
            par = PARENT.get(b)
            out.append((b.replace("_S", s), par.replace("_S", s) if par else None, None, float(BLEND[b])))
    order = ["pelvis", "spine", "chest", "neck", "head", "arm_l", "fore_l", "hand_l", "arm_r", "fore_r", "hand_r", "thigh_l", "shin_l", "foot_l", "thigh_r", "shin_r", "foot_r"]
    return sorted(out, key=lambda b: order.index(b[0]))


TONES = [.90, .97, 1.04]
SKIN_TONES = [.955, .985, 1.015]


def build(name):
    """The mesh file's object for one shape."""
    shape = SHAPES[name]
    J = joints(shape)
    B = bones()
    palette, index = [], {}

    def slot(role, cen):
        tone = int(hash1(cen * 31.7) * len(TONES)) if role not in ("eye", "white", "lip") else 2
        key = (role, tone)
        if key not in index:
            index[key] = len(palette)
            palette.append(key)
        return index[key]

    out = {"_generated_by": "tools/faceted/folk.py", "name": name,
           "notes": f"{shape['title']}, faceted, on the humanoid's rig. Metres, facing -z. roles, shade and extras are read by crates/lur_play/src/folk/looks.rs.",
           "joints": {b: [round(float(x), 4) for x in J[b]] for b, *_ in B}, "merged": ["jaw"], "extras": {}}
    for level, far in (("near", False), ("far", True)):
        ps = pieces(name, far)
        mod = Mod()
        mod.BONES, mod.JOINTS = B, J
        for pname, m in ps:
            V = warp_tagged(shape, m.V, m.tags)
            V[:, 1] = np.maximum(V[:, 1], 0.0)
            T = [t for t in m.T]
            is_skirt = [m.tags[t[0]] == "skirt" for t in T]
            rest = [t for t, s in zip(T, is_skirt) if not s]
            bone_of, weight = [], None
            if rest:
                mod.TAGS = [t if t != "skirt" else "pelvis" for t in m.tags]
                bone_of, weight = export.bind(mod, V, rest)
            it = iter(bone_of)
            groups = {}
            for t, s, r in zip(T, is_skirt, m.R):
                cen = V[t].mean(0)
                b = next(it) if not s else ("thigh_l" if cen[0] < 0 else "thigh_r")
                if s and pname.endswith("_sit") and max(m.V[i][1] for i in t) < .51:
                    b = b.replace("thigh", "shin")
                which = pname
                if r == "scalp":  # drawn only where no hair or hat covers it
                    which, r = "scalp", "skin"
                elif r == "hairtop":  # and this only with no hat over it
                    which, r = pname + "_top", "hair"
                shin = s and b.startswith("shin")  # past the knee a sitter's skirt hangs with the shins
                g = groups.setdefault(which, {}).setdefault(b, {"map": {}, "v": [], "w": [], "t": [], "c": []})
                for i in t:
                    if i not in g["map"]:
                        g["map"][i] = len(g["w"])
                        g["v"] += [round(float(x), 4) for x in V[i]]
                        g["w"].append(round((1.0 - min(1.0, max(0.0, .505 - m.V[i][1]) / .12) if shin else m.fixed[i]) if i in m.fixed else weight(b, i), 3))
                    g["t"].append(g["map"][i])
                g["c"].append(slot(r, cen))
            for which, parts in groups.items():
                for g in parts.values():
                    del g["map"]
                if which == "body":
                    out[level] = parts
                else:
                    e = out["extras"].setdefault(which, {})
                    e[level] = parts
                    if which.startswith("skirt"):
                        e["hides"] = ["pelvis"] + LEGS
    # a mesh's own colours, for the creature page and the zoo
    base = dict(PAINT, vest=PAINT["trim"], cuff=PAINT["coat"], sole=PAINT["band"], shin=PAINT["trousers"])
    out["roles"] = [r for r, _ in palette]
    out["shade"] = [1.0 if r in ("eye", "white", "lip") else (SKIN_TONES if r in ("skin", "blush") else TONES)[t] for r, t in palette]
    out["colours"] = [[int(min(255, round(c * s))) for c in base[r]] for r, s in zip(out["roles"], out["shade"])]
    # drawn as an ordinary creature it wears this (anim/facets.rs `load`)
    out["wears"] = {"town_man": ["hair_short", "hat_flat_cap"], "town_woman": ["hair_bun", "skirt_long"], "town_child": ["hair_parted"],
                    "town_elder": ["hair_bald", "beard", "cane"], "town_elder_woman": ["hat_scarf", "skirt_long", "shawl"]}[name]
    return out


def dressed(data, wears, sit=False):
    """The mesh with these extras on, as looks.rs puts them together."""
    out = dict(data, near={b: dict(p) for b, p in data["near"].items()}, far={b: dict(p) for b, p in data["far"].items()})
    hides = set()
    hat = any(w.startswith("hat_") for w in wears)
    wears = list(wears) + ([] if hat else [w + "_top" for w in wears if w + "_top" in data["extras"]])
    if not any(w.startswith(("hair_", "hat_")) and w != "hair_bald" for w in wears):
        wears.append("scalp")
    for w in wears:
        e = data["extras"].get(w + "_sit", data["extras"][w]) if sit else data["extras"][w]
        hides |= set(e.get("hides", []))
    for level in ("near", "far"):
        parts = {b: p for b, p in out[level].items() if b not in hides}
        for w in wears:
            e = data["extras"].get(w + "_sit", data["extras"][w]) if sit else data["extras"][w]
            for b, p in e.get(level, {}).items():
                q = parts.get(b)
                if q is None:
                    parts[b] = p
                else:
                    n = len(q["w"])
                    parts[b] = dict(v=q["v"] + p["v"], w=q["w"] + p["w"], t=q["t"] + [i + n for i in p["t"]], c=q["c"] + p["c"])
        out[level] = parts
    return out


POSES = {
    "stand": {"arm_l": (-.05, 0, .02), "arm_r": (-.05, 0, -.02), "fore_l": (.22, 0, 0), "fore_r": (.22, 0, 0)},
    "walk": {"thigh_l": (.40, 0, 0), "shin_l": (-.10, 0, 0), "thigh_r": (-.32, 0, 0), "shin_r": (-.35, 0, 0), "foot_r": (-.15, 0, 0),
             "arm_l": (-.32, 0, .02), "arm_r": (.30, 0, -.02), "fore_l": (.25, 0, 0), "fore_r": (.40, 0, 0)},
    "sit": {"thigh_l": (1.45, 0, 0), "thigh_r": (1.45, 0, 0), "shin_l": (-1.5, 0, 0), "shin_r": (-1.5, 0, 0), "arm_l": (.45, 0, -.08), "arm_r": (.45, 0, .08), "fore_l": (.75, 0, 0), "fore_r": (.75, 0, 0), "_root_y": -.42},
    "gesture": {"arm_l": (.10, 0, -.10), "fore_l": (.35, 0, 0), "arm_r": (.55, 0, .25), "fore_r": (1.35, -.2, 0), "head": (.05, .25, 0)},
}
SHEET = [
    ("town_man", ["hair_short", "hat_flat_cap"], {}),
    ("town_man", ["hair_parted", "beard", "tails"], {"coat": (58, 62, 74), "vest": (120, 84, 52), "hair": (120, 78, 44)}),
    ("town_man", ["hat_wide", "hair_short", "moustache"], {"coat": (138, 100, 66), "skin": (150, 102, 74), "blush": (148, 96, 70)}),
    ("town_woman", ["hair_bun", "skirt_long"], {"coat": (112, 74, 88), "trim": (90, 60, 72)}),
    ("town_woman", ["hair_braids", "skirt_mid", "basket"], {"coat": (236, 230, 216), "vest": (236, 230, 216), "trim": (190, 60, 70), "skin": (166, 114, 82), "blush": (164, 109, 79), "hair": (30, 24, 22)}),
    ("town_woman", ["hair_long", "hat_straw", "skirt_long", "shawl"], {}),
    ("town_child", ["hair_short"], {}),
    ("town_child", ["hair_braids", "skirt_mid"], {"coat": (90, 120, 110)}),
    ("town_elder", ["hair_bald", "beard", "cane"], {"hair": (206, 202, 194)}),
    ("town_elder_woman", ["hat_scarf", "skirt_long", "shawl"], {"hair": (200, 198, 194)}),
]


def look(outdir):
    from PIL import Image, ImageDraw
    import posed
    import raster
    os.makedirs(outdir, exist_ok=True)
    made = {n: build(n) for n in SHAPES}
    parents = {b: p for b, p, _, _ in bones()}
    base = dict(PAINT, vest=PAINT["trim"], cuff=PAINT["coat"], sole=PAINT["band"], shin=PAINT["trousers"])

    def mesh(name, wears, paint, pose, level="near"):
        d = dressed(made[name], wears, sit=pose == "sit")
        col = dict(base, **paint)
        if "coat" in paint:
            col["cuff"] = paint["coat"]
            if "vest" not in paint:
                col["vest"] = paint["coat"]
        d["colours"] = [[min(255, c * s) for c in col[r]] for r, s in zip(d["roles"], d["shade"])]
        V, T, C = posed.pose_mesh(d, level, POSES.get(pose, {}), parents)
        return raster.flat(V, T, C), len(T)

    def shot(ms, tgt, az, W, H, span, el=6):
        a, e = math.radians(az), math.radians(el)
        eye = np.array(tgt) + 30 * np.array([math.sin(a) * math.cos(e), math.sin(e), -math.cos(a) * math.cos(e)])
        return Image.fromarray(raster.render(ms, eye, np.array(tgt, float), W, H, fov=math.degrees(2 * math.atan(span / 2 / 30)), ss=2))

    W, H = 230, 420
    for k0 in (0, 5):
        im = Image.new("RGB", (W * 5, H * 3))
        for k, (n, w, p) in enumerate(SHEET[k0:k0 + 5]):
            for r, az in enumerate((0, -45, -90)):
                ms, tris = mesh(n, w, p, "stand")
                im.paste(shot(ms, (0, .95, 0), az, W, H, 2.05), (k * W, r * H))
                ImageDraw.Draw(im).text((k * W + 6, r * H + 4), f"{n} {tris}", fill=(255, 255, 255))
        im.save(os.path.join(outdir, f"folk_{k0}.png"))
    im = Image.new("RGB", (360 * 4, 360 * 2))
    for k, i in enumerate((0, 1, 2, 3, 4, 6, 8, 9)):
        n, w, p = SHEET[i]
        ms, _ = mesh(n, w, p, "rest")
        y = SHAPES[n]["marks"][-1] + .11
        im.paste(shot(ms, (0, y, -.03 - .1 * (SHAPES[n]["stoop"] > 0)), (-30, 0)[k % 2], 360, 360, .46), (k % 4 * 360, k // 4 * 360))
    im.save(os.path.join(outdir, "faces.png"))
    poses = ("stand", "walk", "sit", "gesture")
    im = Image.new("RGB", (W * 8, H * 2))
    for c, (i, az) in enumerate([(0, -60), (3, -60)]):
        for k, pose in enumerate(poses):
            for r, a in enumerate((az, -120)):
                ms, _ = mesh(*SHEET[i], pose)
                im.paste(shot(ms, (0, .9, 0), a, W, H, 2.05), ((c * 4 + k) * W, r * H))
    im.save(os.path.join(outdir, "poses.png"))
    im = Image.new("RGB", (W * 5, H))
    for k, i in enumerate((0, 3, 5, 6, 8)):
        ms, tris = mesh(*SHEET[i], "stand", "far")
        im.paste(shot(ms, (0, .95, 0), -40, W, H, 2.05), (k * W, 0))
        ImageDraw.Draw(im).text((k * W + 6, 4), f"far {tris}", fill=(255, 255, 255))
    im.save(os.path.join(outdir, "far.png"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--look")
    a = ap.parse_args()
    if a.look:
        return look(a.look)
    for name in SHAPES:
        d = build(name)
        path = os.path.join(ROOT, "library", "meshes", f"{name}.json")
        with open(path, "w", encoding="utf-8", newline="") as f:
            json.dump(d, f, separators=(",", ":"))
            f.write("\n")
        n = {lv: sum(len(p["c"]) for p in d[lv].values()) for lv in ("near", "far")}
        print(f"{name}: body {n['near']} near, {n['far']} far; {len(d['extras'])} extras; {len(d['colours'])} colours; {os.path.getsize(path) // 1024} KB")


if __name__ == "__main__":
    main()
