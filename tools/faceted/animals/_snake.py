"""The shared snake builder (rebuilt 2026-12-21). No sheets.

Every snake is built in metres on the library serpent rig (rattlesnake.json): a head and
RIG_N - 1 more bones in one chain, head first. The mesh file carries the joints, so a
snake's length and girth are its module's own, whatever its library entry's voxel size.

The body is one skin from the snout to the tail tagged with the whole chain, two rings
to a bone near and one far, each a quarter or a half of the way along so no ring gap
holds two joints (a corner shared by a bone and its grandchild cracks when the body
bends). The mover (creatures/snake.rs) lays the joints along the head's own track, so
short bones are what make a coil or a bend look round.

The neck is slim, the middle thick and the tail a long taper. The head is its own set of
rings at the front of the same skin: a viper's broad triangle with overhanging brows, or
a colubrid's narrow oval. Eyes are small closed pyramids with a dark pupil on each; the
rattle is a skin of beads on the last bone.

Patterns are laid on the ring grid by row (`i`, half a bone each) and by column (angle
from the spine), so their edges follow the facets.

A snake module calls `install(globals(), ...)`, which sets NAME's tables, BONES,
build() and the rest that export.py and compare.py read.
"""
import numpy as np

from kit import Model, mix, rgb, skin  # noqa: F401
import _tube

RIG_N = 26
RIG = ["head", "n1"] + [f"b{k}" for k in range(1, RIG_N - 2)] + ["tail"]

# (share of the head's length from the snout, half-width, half-height, centre height), in
# body half-widths
HEADS = {
    "viper": [(0.10, 0.42, 0.30, 0.52), (0.30, 0.66, 0.44, 0.58), (0.50, 0.92, 0.54, 0.64),
              (0.72, 1.18, 0.56, 0.66), (0.90, 1.10, 0.54, 0.66), (1.08, 0.72, 0.52, 0.66)],
    "colubrid": [(0.10, 0.38, 0.30, 0.52), (0.30, 0.58, 0.44, 0.58), (0.50, 0.72, 0.53, 0.63),
                 (0.72, 0.78, 0.55, 0.65), (0.90, 0.72, 0.54, 0.65), (1.08, 0.62, 0.52, 0.65)],
}
HEAD_LEN = {"viper": 3.3, "colubrid": 2.9}  # in body half-widths
# half sections from the spine round +x to the belly: (across, up) shares
HEAD_SHAPE = [(0.0, 0.94), (0.66, 1.0), (1.0, 0.30), (0.94, -0.42), (0.0, -0.95)]   # flat crown, brow, lip, jaw
BODY_SHAPE = [(0.0, 1.0), (0.66, 0.74), (1.0, 0.02), (0.74, -0.80), (0.0, -0.96)]
FAR_SHAPE = [(0.0, 1.0), (0.95, 0.30), (0.70, -0.88)]
EYE_S = 0.47


def mirror(half):
    """A half profile from the top round +x, made whole. A half that ends off the
    midline (the far one) keeps its last point on both sides."""
    back = half[1:-1] if abs(half[-1][0]) < 1e-9 else half[1:]
    return half + [(-a, b) for a, b in reversed(back)]


def install(ns, *, name, title, creature, length, half_w, colours, head="colubrid", head_k=1.0,
            rattle=False, pattern="bands", eye_r=0.17, tail_w=0.12, neck=0.60, accents=()):
    """Fill a snake module's namespace. length and half_w are metres; colours: skin, dark,
    pale, eye (rgb), and optionally `edge`, `stripe` and `belly`."""
    C = {k: rgb(*v) for k, v in colours.items()}
    C.setdefault("edge", C["pale"])
    C.setdefault("stripe", C["pale"])
    C.setdefault("belly", C["pale"])
    W = half_w
    H = 0.86 * W                                   # the body is a little flatter than round
    hl = HEAD_LEN[head] * W * head_k
    z0 = -length / 2                               # the snout
    seg = (length - hl) / (RIG_N - 0.4)            # joint to joint; the tail bone runs on 0.6 past
    JZ = [z0 + hl + seg * k for k in range(RIG_N)]
    tail_end = z0 + length
    joint_y = H
    narrow = pattern == "garter"

    def girth(z):
        """The body's share of its full half-width at z."""
        t = (z - JZ[0]) / (tail_end - JZ[0])
        g = np.interp(t, [0.0, 0.08, 0.30, 0.62, 0.85, 1.0], [neck, neck + 0.06, 1.0, 1.0, 0.60, 0.0])
        return float(tail_w + (1 - tail_w) * g)

    def stations(level):
        """(z, half-width, half-height, centre y, head share, half-bone row) a ring."""
        out = [(z0 + s * hl, w * W * head_k, h * W * head_k, y * W * head_k, 1.0, -1) for s, w, h, y in HEADS[head]]
        fr = (0.25, 0.75) if level == 0 else (0.5,)
        for k in range(RIG_N - 1):
            for q, f in enumerate(fr):
                z = JZ[k] + seg * f
                if z < out[-1][0] + 0.2 * seg:
                    continue
                g = girth(z)
                out.append((z, W * g, H * g, H * g, 0.0, 2 * k + q))
        z = JZ[-1] + 0.25 * seg
        g = girth(z)
        out.append((z, W * g, H * g, H * g, 0.0, 2 * RIG_N - 2))
        return out

    def ring(z, w, h, y, hk, level):
        if level == 0:
            hs, bs = HEAD_SHAPE, BODY_SHAPE
            if narrow:                             # a column of its own for a stripe down the back
                hs = hs[:1] + [(0.24, 0.96)] + hs[1:]
                bs = bs[:1] + [(0.24, 0.93)] + bs[1:]
            shape = mirror([(a * hk + p * (1 - hk), b * hk + q * (1 - hk))
                            for (a, b), (p, q) in zip(hs, bs)])
        else:
            shape = mirror(FAR_SHAPE)
        return np.array([(a * w, max(y + b * h, 0.0), z) for a, b in shape])

    def pattern_colour(row, col):
        """row: half-bones from the neck; col: 0 beside the spine, 1 the flank, 2 the
        lower flank."""
        if pattern == "diamond":                   # pale-edged diamonds, tip to tip
            p = row % 4
            if col == 0:
                return C["dark"] if p != 3 else C["edge"]
            if col == 1:
                return C["dark"] if p == 1 else (C["edge"] if p in (0, 2) else None)
            return C["dark"] if col == 2 and p == 3 else None
        if pattern == "saddles":
            p = row % 4
            if col <= 1:
                return C["dark"] if p in (1, 2) and (col == 0 or p == 1) else None
            return C["dark"] if p == 3 else None
        if pattern == "bands":                     # broad bands, narrow low on the side
            p = row % 5
            return C["dark"] if p in (1, 2) or (col == 0 and p == 3) else None
        if pattern == "garter":
            if col == 2:
                return C["stripe"]
            return C["dark"] if (row + col) % 2 else None
        if pattern == "blotch":                    # an anaconda's paired black blotches
            p = row % 4
            if col == 0:
                return C["dark"] if p in (1, 2) else None
            if col == 1:
                return C["dark"] if p == 1 else None
            return C["edge"] if p == 3 else None
        return None

    def body(m, level):
        st = stations(level)
        rings = [ring(*s[:5], level) for s in st]
        k = len(rings[0])

        def colour(c, i, j):
            i0 = max(min(i, len(st) - 1), 0)
            row, hk = st[i0][5], st[i0][4]
            col = min(j, k - 1 - j)                # 0 beside the spine, up to the belly
            if narrow and level == 0:
                if col == 0 and hk == 0:
                    return C["stripe"]
                col = max(col - 1, 0)
            under = col == 3 if level == 0 else col >= 2
            if hk > 0:
                s = (c[2] - z0) / hl
                if under:
                    return C["belly"]
                if level == 0 and col == 2:        # the lip under the eye line
                    return mix(C["belly"], C["skin"], 0.25)
                if col == 1 and s > EYE_S - 0.02 and head == "viper":
                    return C["dark"]               # the stripe back from the eye
                if col == 1 and s > EYE_S - 0.02 and pattern == "saddles":
                    return C["dark"] if s < 0.8 else C["skin"]
                if col == 0 and pattern not in ("plain", "garter") and 0.62 < s < 1.0:
                    return mix(C["skin"], C["dark"], 0.55)
                return C["skin"]
            if under:
                return C["belly"]
            if rattle and row >= 2 * RIG_N - 9:    # the ringed tail before the rattle
                return C["dark"] if row % 2 else C["pale"]
            p = pattern_colour(row, col)
            if p is None:
                return C["skin"]
            # the pattern fades down the last of the tail
            return mix(p, C["skin"], 0.35) if row > 2 * RIG_N - 10 and pattern != "garter" else p

        h0 = HEADS[head][0]
        y0 = h0[3] * W * head_k
        g = girth(tail_end - 0.3 * seg)
        end = (0.0, H * g, tail_end - (0.45 * seg if rattle else 0.0))
        skin(m, rings, colour, start=np.array((0.0, y0 - 0.04 * W, z0)), end=np.array(end))

    def eyes(m, level):
        rows = HEADS[head]
        w, h, y = (np.interp(EYE_S, [r[0] for r in rows], [r[q] for r in rows]) * W * head_k for q in (1, 2, 3))
        z = z0 + EYE_S * hl
        r = eye_r * W * head_k
        for side in (1, -1):
            out = np.array((side * 0.90, 0.38, -0.20))
            out /= np.linalg.norm(out)
            c = np.array((side * 0.86 * w, y + 0.60 * h, z))
            a = np.cross([0, 1.0, 0], out)
            a /= np.linalg.norm(a)
            b = np.cross(out, a)
            q = 6 if level == 0 else 3
            ang = [2 * np.pi * k / q for k in range(q)]

            def disc(rad, lift):
                return np.array([c + rad * (np.cos(g) * a + np.sin(g) * b) + out * lift for g in ang])
            skin(m, [disc(r * 1.05, -0.5 * r), disc(r, 0.22 * r)], lambda *_: C["eye"], start="flat", end=c + out * 0.45 * r)
            if level == 0:
                skin(m, [disc(r * 0.52, 0.30 * r)], lambda *_: rgb(14, 12, 10), start=c, end=c + out * 0.62 * r)

    def rattle_skin(m, level):
        n = 6 if level == 0 else 3
        za, zb = JZ[-1] + 0.12 * seg, tail_end + 0.35 * seg
        rings, k = [], 2 * n
        for q in range(k):
            t = q / (k - 1)
            w = W * (0.46 - 0.14 * t) * (1.0 if q % 2 else 0.68)
            hh = w * 0.72
            zz = za + (zb - za) * t
            rings.append(np.array([(0, hh * 2, zz), (w, hh, zz), (0, 0, zz), (-w, hh, zz)]) + (0, 0.004, 0))
        tone = mix(C["pale"], C["dark"], 0.30)
        skin(m, rings, lambda c, i, j: C["pale"] if i % 2 else tone, start="flat", end="flat")

    bones = [(b, RIG[k - 1] if k else None, (0.0, joint_y, JZ[k]), seg * 0.9 if k else 0.0) for k, b in enumerate(RIG)]
    RANGES, TAGS, JOINTS = {}, [], {}

    def build(level=0, head_turn=0.0, rest=False):
        m = Model()
        parts = [("body", body, "+".join(RIG)), ("eyes", eyes, "head:rigid")]
        if rattle:
            parts.append(("rattle", rattle_skin, "tail:rigid"))
        for pname, fn, tag in parts:
            a = m.nv
            m.tag = tag
            fn(m, level)
            RANGES[pname] = (a, m.nv)
        V, T, Cs = m.arrays()
        TAGS[:] = m.tags
        JOINTS.clear()
        JOINTS.update({b: np.array(j) for b, _, j, _ in bones})
        return V, T, Cs

    ns.update(NAME=name, TITLE=title, GAME_CREATURE=creature, SCALE=1.0, REFS={},
              BONES=bones, HEAD_FOCUS=(0.0, 0.6 * W, z0 + 0.5 * hl), CARRY=[],
              RANGES=RANGES, TAGS=TAGS, JOINTS=JOINTS, build=build,
              ACCENTS=[C["eye"], rgb(14, 12, 10)] + [rgb(*a) for a in accents])


def lay(mod, level, pts):
    """The mesh bent so its joints lie on `pts`, for looking at a coil or a bend outside
    the game: the weights are export.py's (a corner blends into the bone before it)."""
    V, T, C = mod.build(level)
    J = np.array([mod.JOINTS[b] for b in RIG])
    P = np.asarray(pts, float)
    fr = []
    for k in range(RIG_N):
        d = P[min(k + 1, RIG_N - 1)] - P[min(k, RIG_N - 2)]
        d = d / np.linalg.norm(d)
        x = np.cross([0, 1.0, 0], d)
        x /= np.linalg.norm(x)
        fr.append(np.array([x, np.cross(d, x), d]).T)
    seg = J[1][2] - J[0][2]
    out = np.empty_like(V)
    for i, v in enumerate(V):
        k = int(np.clip(np.floor((v[2] - J[0][2]) / seg), 0, RIG_N - 1))
        w = np.clip(1 - (v[2] - J[k][2]) / (0.9 * seg), 0, 1) if k else 0.0
        a = P[k] + fr[k] @ (v - J[k])
        out[i] = a * (1 - w) + w * (P[k - 1] + fr[k - 1] @ (v - J[k - 1])) if k else a
    return out, T, C
