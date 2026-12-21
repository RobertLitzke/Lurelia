"""Shared pieces for faceted low-poly animals (see .claude/skills/faceted-animal).

Every animal is skins over hand-shaped cross-sections: half-profiles mirrored
about the midline, joined ring to ring, drawn flat-shaded. No voxels, grids or
distance fields. Metres; x lateral, y up (ground 0), z back (head toward -z).
"""
import math
import numpy as np


UP = np.array([0.0, 1.0, 0.0])


X = np.array([1.0, 0.0, 0.0])


def unit(v):
    return v / max(np.linalg.norm(v), 1e-12)


def rgb(*c):
    return np.array(c, float) / 255


def mix(a, b, t):
    t = float(np.clip(t, 0, 1))
    return a * (1 - t) + b * t


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return float(t * t * (3 - 2 * t))


def hash3(p):
    """Deterministic noise in -1..1, the same for x and -x."""
    q = np.array([abs(p[0]), p[1], p[2]])
    s = math.sin(q @ np.array([127.1, 311.7, 74.7])) * 43758.5453
    return 2 * (s - math.floor(s)) - 1


class Model:
    """Triangles with a colour each. `tag` names the bones whatever is added
    next is bound to (export.py): one bone ("neck"), a chain split at each
    joint ("leg_fl+leg_fl_low"), or ":rigid" after it for a piece that
    follows its bone outright with no blend toward the parent (antlers)."""

    def __init__(self):
        self.V, self.T, self.C = [], [], []
        self.nv = 0
        self.tag = "body"
        self.tags = []

    def add(self, V, T, C):
        V, T = np.asarray(V, float), np.asarray(T, int)
        P = V[T]
        vol = np.einsum("ij,ij->i", P[:, 0], np.cross(P[:, 1], P[:, 2])).sum()
        if vol < 0:
            T = T[:, ::-1]
        self.V.append(V)
        self.T.append(T + self.nv)
        self.C.extend(C)
        self.tags.extend([self.tag] * len(V))
        self.nv += len(V)

    def arrays(self):
        return np.vstack(self.V), np.vstack(self.T), np.array(self.C)


def full_ring(half):
    """Top (x=0) down the right side to the bottom (x=0), then back up the left."""
    pts = list(half) + [(-x, y) for x, y in reversed(half[1:-1])]
    return pts


def place(c, u, v, pts2):
    return np.array([c + u * x + v * y for x, y in pts2])


# Faceting v2 (2026-12-17, chosen from shots/faceted/variants): every
# ring across the midline is refit to a smooth profile r(theta) = r0 + a1 cos
# + a2 cos 2 + a3 cos 3 (cosines only, so it stays mirror-symmetric), its area
# matched to that curve; rings off the midline are left as traced (refit,
# the horse's shoulder rings stood out of the chest as plates). Cell diagonals
# run in a checkerboard mirrored about x = 0 instead of at random. Set both
# False for the old faceting (export.py --legacy does).
RING_FIT = True
FIT_KEEP = 0.12
FIT_STATS = [0, 0]  # points kept as traced, points refit (for checking)
CHECKER = True


def fit_ring(r):
    r = np.asarray(r, float)
    k = len(r)
    if k < 5:
        return r
    c = r.mean(0)
    q = r - c
    if np.abs(q).max() < 1e-4:
        return r
    _, _, vt = np.linalg.svd(q)
    nrm = vt[2]
    midline = abs(r[0][0]) < 1e-6 and abs(nrm[0]) < 0.08
    if midline:
        b = np.array([1.0, 0, 0]) - nrm * nrm[0]
        b /= np.linalg.norm(b)
        a = np.cross(nrm, b)
        if np.dot(a, q[0]) < 0:
            a = -a
        c = c - b * np.dot(c - np.array([0, c[1], c[2]]), b)  # centre on the midline
        q = r - c
    else:
        return r  # off the midline (legs, ears, horns): left as traced
    x, y = q @ a, q @ b
    th = np.arctan2(y, x)
    rad = np.hypot(x, y)
    order = 3 if midline else 2
    cols = [np.ones(k)]
    for m in range(1, order + 1):
        cols.append(np.cos(m * th))
        if not midline:
            cols.append(np.sin(m * th))
    A = np.array(cols).T
    if A.shape[1] >= k:
        return r
    coef, *_ = np.linalg.lstsq(A, rad, rcond=None)
    fr = A @ coef
    # match the polygon's area to the fitted curve's: chords cut inside it
    tt = np.linspace(-np.pi, np.pi, 721)
    B = [np.ones_like(tt)]
    for m in range(1, order + 1):
        B.append(np.cos(m * tt))
        if not midline:
            B.append(np.sin(m * tt))
    rc = np.array(B).T @ coef
    curve_area = 0.5 * np.trapezoid(rc ** 2, tt)
    px, py = fr * np.cos(th), fr * np.sin(th)
    poly_area = 0.5 * abs(np.dot(px, np.roll(py, -1)) - np.dot(py, np.roll(px, -1)))
    s = math.sqrt(curve_area / poly_area) if poly_area > 1e-9 else 1.0
    s = min(s, 1.15)
    fs = fr * s
    # a point the curve misses by more than FIT_KEEP of the ring's mean radius is
    # a feature (a crest, a keel, a flat crown's corner): it keeps its traced place
    # (the langur's crest and the kinkajou's flat crown were rounded off)
    keep = np.abs(rad - fs) > FIT_KEEP * rad.mean()
    fs = np.where(keep, rad, fs)
    FIT_STATS[0] += int(keep.sum())
    FIT_STATS[1] += k
    out = c + np.outer(fs * np.cos(th), a) + np.outer(fs * np.sin(th), b)
    if midline:
        out[np.abs(r[:, 0]) < 1e-6, 0] = 0.0
    out += np.outer(q @ nrm, nrm)  # keep any out-of-plane offset
    return out



def skin(model, rings, colour, start=None, end=None, jitter=0.0, seed=0.0, organic=0.0):
    """Join rings of equal size into a closed shell. start/end: a point to
    close that end on (a cone), or 'flat' for a fan to the ring's centre.
    colour(face_centroid, span, side) -> rgb.

    organic (0..1, default 0: the plain grid): breaks the rows of quads a ring
    grid makes under flat shading. Vertices slide along the surface (along the
    part and around the ring) so rows stop lining up, each cell takes a random
    diagonal, some vertices merge with the next ring's to make larger, uneven
    triangles, and faces vary more in tone, like the painted facets of the user's
    sheets. All of it is mirror-symmetric about x = 0."""
    if RING_FIT:
        rings = [fit_ring(r) for r in rings]
    k = len(rings[0])
    n = len(rings)
    if organic:
        rings = slide_rings(rings, organic, seed)
    V = [p for r in rings for p in r]
    idx = [[i * k + j for j in range(k)] for i in range(n)]
    T = []
    spans = []
    for i in range(n - 1):
        for j in range(k):
            a0, a1 = idx[i][j], idx[i][(j + 1) % k]
            b0, b1 = idx[i + 1][j], idx[i + 1][(j + 1) % k]
            if CHECKER:
                cen = (V[a0] + V[a1] + V[b0] + V[b1]) / 4
                if abs(rings[i][0][0]) < 1e-6:  # across the midline: cell j mirrors cell k-1-j
                    flip = ((i + min(j, k - 1 - j)) % 2 == 0) != (cen[0] < 0)
                else:
                    flip = (i + j) % 2 == 0
            elif organic:
                cen = (V[a0] + V[a1] + V[b0] + V[b1]) / 4
                flip = (hash3(cen * 7.3 + seed + 2.0) > 0) != (cen[0] < 0)  # the mirror cell takes the mirror diagonal
            else:
                flip = (i + j) % 2
            if flip:
                T += [(a0, a1, b1), (a0, b1, b0)]
            else:
                T += [(a0, a1, b0), (a1, b1, b0)]
            spans += [(i, j), (i, j)]
    for which, cap in (("start", start), ("end", end)):
        if cap is None:
            continue
        ring = idx[0] if which == "start" else idx[-1]
        r = rings[0] if which == "start" else rings[-1]
        p = np.mean(r, axis=0) if isinstance(cap, str) else np.asarray(cap, float)
        V.append(p)
        c = len(V) - 1
        si = -1 if which == "start" else n - 1
        if which == "start":
            start_c = c
        for j in range(k):
            T.append((ring[j], ring[(j + 1) % k], c))
            spans.append((si, j))
    V = np.array(V, float)
    if organic and n >= 4:
        T, spans = merge_rows(V, T, spans, idx, organic, seed)
    if start is not None:
        # the start cap faces in as built above: turn it out. The game culls
        # back faces, and an inward cap is a hole (the bison calf's head
        # showed only a rim over the poll from behind). Turned after the
        # merge, so every animal's shape stays as it was.
        T = [(t[1], t[0], t[2]) if start_c in t else t for t in T]
    if jitter:
        for i in range(len(V)):
            p = V[i]
            nz = np.array([hash3(p + seed), hash3(p * 1.7 + 3.1 + seed), hash3(p * 2.3 - 1.3 + seed)])
            nz[0] *= np.sign(p[0]) if abs(p[0]) > 1e-6 else 0  # keep the midline on the midline
            V[i] = p + nz * jitter
    C = []
    tone = 0.03 + 0.06 * organic
    for t, (i, j) in zip(T, spans):
        cen = V[list(t)].mean(0)
        col = colour(cen, i, j)
        C.append(np.clip(col * (1 + tone * hash3(cen * 3.3)), 0, 1))
    model.add(V, T, C)


def slide_rings(rings, amount, seed):
    """Move each ring point a random share of the way to its neighbours, along
    the part and around the ring; the end rings only slide around. Midline
    points stay on the midline, and a point and its mirror slide alike."""
    rings = [np.asarray(r, float) for r in rings]
    n, k = len(rings), len(rings[0])
    out = [r.copy() for r in rings]
    for i in range(n):
        for j in range(k):
            p = rings[i][j]
            q = np.array([abs(p[0]), p[1], p[2]])
            if 0 < i < n - 1:
                out[i][j] = out[i][j] + (rings[i + 1][j] - rings[i - 1][j]) / 2 * 0.30 * amount * hash3(q * 5.1 + seed + 11.0)
            if abs(p[0]) > 1e-6:
                around = (rings[i][(j + 1) % k] - rings[i][j - 1]) / 2 * np.sign(p[0])
                out[i][j] = out[i][j] + around * 0.30 * amount * hash3(q * 3.7 + seed + 5.0)
    return out


def merge_rows(V, T, spans, idx, amount, seed):
    """Merge some ring points into the matching point of the next ring (at
    their midpoint), dropping the triangles that close up. Gives vertices of
    uneven valence and larger triangles among the small ones. Never on the end
    rings, never two neighbours, so caps and joins to other parts keep their rings."""
    n, k = len(idx), len(idx[0])
    score = {}
    for i in range(1, n - 2):
        for j in range(k):
            p = V[idx[i][j]]
            h = hash3(np.array([abs(p[0]), p[1], p[2]]) * 9.7 + seed + 23.0) * 0.5 + 0.5
            if h <= 0.32 * amount:
                score[(i, j)] = h
    # a merge is kept if it scores lowest among the merges it would touch:
    # independent of the order the rings are walked in, so mirror pairs agree
    into = {}
    for (i, j), h in score.items():
        rivals = [score.get((i + di, (j + dj) % k)) for di in (-2, -1, 0, 1, 2) for dj in (-1, 0, 1) if (di, dj) != (0, 0)]
        if any(r is not None and r <= h for r in rivals):
            continue
        a, b = idx[i][j], idx[i + 1][j]
        V[b] = (V[a] + V[b]) / 2
        V[a] = V[b]
        into[a] = b
    T2, S2 = [], []
    for t, sp in zip(T, spans):
        t = tuple(into.get(v, v) for v in t)
        if len(set(t)) == 3:
            T2.append(t)
            S2.append(sp)
    return T2, S2


def surface_hit(V, T, p, d):
    """First point where the ray from p along d meets the mesh (V, T), and the
    face normal there turned to face back along the ray. None if it misses.
    Used to seat details (eyelids) on a curved surface instead of a flat plane."""
    P = V[T]
    e1, e2 = P[:, 1] - P[:, 0], P[:, 2] - P[:, 0]
    h = np.cross(d, e2)
    det = np.einsum("ij,ij->i", e1, h)
    ok = np.abs(det) > 1e-12
    inv = np.where(ok, 1.0 / np.where(ok, det, 1.0), 0.0)
    s = p - P[:, 0]
    bu = np.einsum("ij,ij->i", s, h) * inv
    q = np.cross(s, e1)
    bv = (q @ d) * inv
    dist = np.einsum("ij,ij->i", e2, q) * inv
    hit = ok & (bu >= 0) & (bv >= 0) & (bu + bv <= 1) & (dist > 0)
    if not hit.any():
        return None, None
    i = np.flatnonzero(hit)[np.argmin(dist[hit])]
    n = unit(np.cross(e1[i], e2[i]))
    return p + d * dist[i], (n if n @ d < 0 else -n)



def seat_eye(V, T, c, o, tt, vv, ring, lift=0.010, sink=0.004, depth=0.007):
    """An eyelid seated on a head mesh (V, T) around c, facing o, with the 2D
    almond `ring` laid out along tt (toward the nose) and vv (up). Returns the
    outer ring (just under the face), the lid ring and the eyeball's centre.

    The lid is levelled `lift` above the highest point of the face inside the
    eye, so a facet ridge across the eye (organic heads have them) can't
    poke through it; the outer ring follows the face, making the skirt. The
    eyeball sits `depth` below the lid. A lid laid on the face point by point
    let a ridge through on the calf's big eye."""
    def height(x, y):
        q = c + tt * x + vv * y
        hit, _ = surface_hit(V, T, q + o * 0.3, -o)
        return q if hit is None else hit

    pts = [height(x, y) for x, y in ring]
    inner = [(x * 0.78, y * 0.72) for x, y in ring]
    samples = inner + [(x * 0.4, y * 0.4) for x, y in ring] + [(0.0, 0.0)]
    top = max(float((height(x, y) - c) @ o) for x, y in samples)
    outer = np.array([p - o * sink for p in pts])
    lid = np.array([c + tt * x + vv * y + o * (top + lift) for x, y in inner])
    return outer, lid, c + o * (top + lift - depth)

def path_frames(path, lateral=X, flip_up=True):
    P = np.array(path, float)
    n = len(P)
    out = []
    for i in range(n):
        t = unit(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
        u = unit(lateral - t * (lateral @ t))
        v = np.cross(t, u)
        if flip_up and v @ UP < 0:
            v, u = -v, -u
        out.append((t, u, v))
    return out


def poly(n, w, d, phase=0.0):
    return [(w * math.cos(2 * math.pi * k / n + phase), d * math.sin(2 * math.pi * k / n + phase)) for k in range(n)]


def catmull(pts, per):
    P = [np.array(p, float) for p in pts]
    P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for s in range(per):
            u = s / per
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * u + (2 * p0 - 5 * p1 + 4 * p2 - p3) * u * u
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * u ** 3))
    out.append(P[-2])
    return np.array(out)


def transport(path):
    """Frames along a 3D curve by parallel transport."""
    P = np.array(path)
    n = len(P)
    t0 = unit(P[1] - P[0])
    u = unit(np.cross(t0, UP)) if abs(t0 @ UP) < 0.95 else unit(np.cross(t0, X))
    out = []
    for i in range(n):
        t = unit(P[min(i + 1, n - 1)] - P[max(i - 1, 0)])
        u = unit(u - t * (u @ t))
        out.append((t, u, np.cross(t, u)))
    return out


IVORY_MID = rgb(186, 166, 130)
IVORY_TIP = rgb(232, 222, 198)


def horn(m, pts, r0, r1, sides, tip_len, base_col, tip_from=0.55, mid_col=None, tip_col=None):
    """A tapered faceted tube closed in a point; colour from base to ivory tip."""
    pts = np.array(pts, float)
    fr = transport(pts)
    n = len(pts)
    rings = []
    for i, (p, (t, u, v)) in enumerate(zip(pts, fr)):
        r = r0 + (r1 - r0) * (i / (n - 1)) ** 0.8
        rings.append(place(p, u, v, poly(sides, r, r, 0.3)))
    tip = pts[-1] + fr[-1][0] * tip_len

    def col(c, i, j):
        f = (i + 0.5) / n
        mid = IVORY_MID if mid_col is None else mid_col
        tip = IVORY_TIP if tip_col is None else tip_col
        return mix(mix(base_col, mid, smooth(0.0, 0.5, f)), tip, smooth(tip_from, 1.0, f))

    skin(m, rings, col, start=pts[0] - fr[0][0] * r0 * 0.5, end=tip)


def stretch_legs(V, k=1.25, at=1.0):
    y = V[:, 1]
    V = V.copy()
    V[:, 1] = np.where(y < at, y * k, y + at * (k - 1))
    return V


# Proportions fitted to the reference model sheet (fit_sheet.py).


def split_at(V, T, f, level, where):
    """Cut the triangles that a level line of the field f crosses along
    that line, where `where` holds at either end of the crossed edge. A cut
    edge gets one new point, shared by the triangles either side, so the
    surface stays closed; a triangle with one cut edge splits in two."""
    V = [np.asarray(v, float) for v in V]
    val = [float(f(v)) - level for v in V]
    cut = {}

    def mid(a, b):
        k = (min(a, b), max(a, b))
        if k not in cut:
            t = val[a] / (val[a] - val[b])
            V.append(V[a] + (V[b] - V[a]) * t)
            val.append(0.0)
            cut[k] = len(V) - 1
        return cut[k]

    inside = [bool(where(v)) for v in V]

    def cuts(a, b):
        return (val[a] > 0) != (val[b] > 0) and (inside[a] or inside[b])

    out = []
    for tri in T:
        sg = [val[i] > 0 for i in tri]
        if all(sg) or not any(sg) or any(abs(val[i]) < 1e-9 for i in tri):
            out.append(tuple(tri))
            continue
        # rotate so the vertex alone on its side comes first, keeping the winding
        r = next(k for k in range(3) if sg[k] != sg[(k + 1) % 3] and sg[k] != sg[(k + 2) % 3])
        a, b, c = tri[r], tri[(r + 1) % 3], tri[(r + 2) % 3]
        cab, cac = cuts(a, b), cuts(a, c)
        if cab and cac:
            ab, ac = mid(a, b), mid(a, c)
            out += [(a, ab, ac), (ab, b, c), (ab, c, ac)]
        elif cab:
            ab = mid(a, b)
            out += [(a, ab, c), (ab, b, c)]
        elif cac:
            ac = mid(a, c)
            out += [(a, b, ac), (ac, b, c)]
        else:
            out.append(tuple(tri))
    return np.array(V), np.array(out, int)


def write_obj(path, V, T, C):
    """Flat-shaded OBJ with vertex colours (Blender and most viewers read them)."""
    with open(path, "w", newline="\n") as f:
        f.write("# faceted bull elk, metres, y up, head toward -z\n")
        for t, c in zip(T, C):
            for v in t:
                p = V[v]
                f.write(f"v {p[0]:.4f} {p[1]:.4f} {p[2]:.4f} {c[0]:.3f} {c[1]:.3f} {c[2]:.3f}\n")
        for i in range(len(T)):
            f.write(f"f {3*i+1} {3*i+2} {3*i+3}\n")
