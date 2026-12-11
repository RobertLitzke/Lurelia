"""The great ribcage of Bonebight Bay as the engine lays it: a copy of the
`ribcage` skeleton's arithmetic (crates/lur_world/src/world/chronicle/events/
skeleton/ribcage.rs), so the course can wind its gantry round the bone.

The skeleton event in worlds/bonebight_bay/chronicle.json gives its own
`seed`, which fixes the event's dice: cx.seed = hash32(world seed ^ seed *
0x9e3779b9) (chronicle/mod.rs). Keep the numbers here and there the same.
"""

import math

MASK = 0xFFFFFFFF

WORLD_SEED = 9511
EVENT_SEED = 7020
PATH = ((300.0, 530.0), (300.0, 146.0))
RIBS = 6
RIB_HEIGHT = 140.0
RIB_SPAN = 34.0
GAP = 58.0
RIB_RADIUS = 16.5
FLOOR = 30.0   # the ground under the spine (the lane's floor)
FLAT = 0.62
SEGS = 28


def hash32(x):
    x &= MASK
    x ^= x >> 16
    x = (x * 0x7FEB352D) & MASK
    x ^= x >> 15
    x = (x * 0x846CA68B) & MASK
    x ^= x >> 16
    return x


class Dice:
    def __init__(self, s):
        self.s = s & MASK

    def next(self):
        self.s = hash32((self.s + 0x9E3779B9) & MASK)
        return (self.s >> 8) * (1.0 / 16777216.0)

    def range(self, a, b):
        return a + (b - a) * self.next()


def event_seed(world_seed=WORLD_SEED, key=EVENT_SEED):
    return hash32(world_seed ^ ((key * 0x9E3779B9) & MASK))


def cubic(c, t):
    m = 1.0 - t
    return tuple(c[0][i] * m * m * m + c[1][i] * 3 * m * m * t + c[2][i] * 3 * m * t * t + c[3][i] * t * t * t for i in range(3))


def ribs(key=EVENT_SEED, gap=GAP, rib_radius=RIB_RADIUS, floor=FLOOR):
    """Every rib: a dict with its row ('w' or 'e'), z, rb, the curve pt(t)
    -> (x, y, z), radius(t), and the root knob."""
    (x0, z0), (x1, z1) = PATH
    length = math.hypot(x1 - x0, z1 - z0)
    d = ((x1 - x0) / length, (z1 - z0) / length)
    lat = (-d[1], d[0])  # Vec2(-d.y, d.x)
    t3 = (d[0], 0.0, d[1])
    dice = Dice(event_seed(key=key) ^ 0x71B5)
    nr = RIBS
    spacing = length / nr
    out = []
    for i in range(nr):
        u = i / (nr - 1)
        shape = max(math.sin(math.pi * (0.15 + 0.85 * u ** 0.8)), 0.3)
        s = (i + 0.5) * spacing
        p = (x0 + d[0] * s, z0 + d[1] * s)
        g = floor
        ph = RIB_HEIGHT * (0.55 + 0.45 * shape) * dice.range(0.9, 1.05)
        pout = RIB_SPAN * (0.7 + 0.3 * shape) * dice.range(0.9, 1.1)
        psweep = dice.range(-0.04, 0.1)
        ptip = dice.range(0.15, 0.4)
        for sgn in (-1.0, 1.0):
            if dice.next() < 0.04:
                out.append({"missing": True, "i": i, "row": "w" if sgn < 0 else "e", "z": p[1]})
                continue
            h = ph * dice.range(0.96, 1.04)
            o = pout * dice.range(0.95, 1.05)
            sweep = psweep * h
            side = (lat[0] * sgn, 0.0, lat[1] * sgn)
            rb = rib_radius * dice.range(0.88, 1.12) * (0.75 + 0.25 * shape)
            mid = (p[0], g, p[1])
            gq = gap * dice.range(0.97, 1.03)
            base = tuple(mid[k] + side[k] * gq for k in range(3))
            base = (base[0], base[1] - rb * 0.6, base[2])
            c1 = tuple(base[k] + side[k] * o * 0.9 for k in range(3))
            c1 = (c1[0], c1[1] + h * 0.32, c1[2])
            c2 = tuple(mid[k] + side[k] * (gap + o * 0.35) + t3[k] * sweep * 0.5 for k in range(3))
            c2 = (c2[0], c2[1] + h * 1.12, c2[2])
            c3 = tuple(mid[k] + side[k] * gap * ptip + t3[k] * sweep for k in range(3))
            c3 = (c3[0], c3[1] + h, c3[2])
            dice.next()  # broken? (the event's broken is 0)
            w0 = dice.range(0.0, 6.28)
            w1 = dice.range(0.002, 0.006) * h
            ctrl = (base, c1, c2, c3)

            def pt(t, ctrl=ctrl, w0=w0, w1=w1, side=side):
                c = cubic(ctrl, t)
                a = w1 * math.sin(t * 9.0 + w0)
                b = w1 * 0.6 * math.sin(t * 6.0 + w0 * 1.7)
                return tuple(c[k] + t3[k] * a + side[k] * b for k in range(3))

            def radius(t, rb=rb):
                return max(rb * (1.0 - 0.8 * t ** 1.3), 0.5)

            knob = (tuple(base[k] - side[k] * 0.4 * rb for k in range(3)),
                    (base[0] + side[0] * 0.4 * rb, base[1] + 0.4 * rb, base[2] + side[2] * 0.4 * rb), rb * 1.3, rb * 1.1)
            out.append({"missing": False, "i": i, "row": "w" if sgn < 0 else "e", "z": p[1], "rb": rb, "h": h,
                        "pt": pt, "radius": radius, "knob": knob, "side": side, "base": base})
    return out


def capsules(rib):
    """The rib as capsules (a, b, ra, rb, squashed): its knob and SEGS pieces."""
    caps = [(rib["knob"][0], rib["knob"][1], rib["knob"][2], rib["knob"][3], False)]
    pt, rad = rib["pt"], rib["radius"]
    prev = pt(0.0)
    for j in range(1, SEGS + 1):
        w0, w1 = (j - 1) / SEGS, j / SEGS
        cur = pt(w1)
        caps.append((prev, cur, rad(w0), rad(w1), True))
        prev = cur
    return caps


def centre_at(rib, y):
    """Where the rib's centreline stands at height y on its way up: (x, z, t)."""
    pt = rib["pt"]
    lo, hi = 0.0, 0.5
    for _ in range(40):
        m = (lo + hi) / 2
        if pt(m)[1] < y:
            lo = m
        else:
            hi = m
    q = pt(lo)
    return q[0], q[2], lo


def section(rib, y):
    """The rib's cut at height y: centre (x, z), half width along the lane and
    half width across it (the bone is FLAT across, and leans as it bows)."""
    x, z, t = centre_at(rib, y)
    pt = rib["pt"]
    a, b = pt(max(t - 0.01, 0)), pt(min(t + 0.01, 1))
    dx, dy = math.hypot(b[0] - a[0], b[2] - a[2]), b[1] - a[1]
    lean = math.atan2(dx, max(dy, 1e-6))
    r = rib["radius"](t)
    return x, z, r, FLAT * r / max(math.cos(lean), 0.3)


def dist_to_bone(caps, p):
    """Roughly how far p is outside the bone (negative inside). Squashed
    pieces are thin (FLAT) out of the rib's plane... in the plane that
    holds the curve, across it; along the lane they keep their radius."""
    best = 1e9
    for a, b, ra, rb, sq in caps:
        ab = tuple(b[k] - a[k] for k in range(3))
        l2 = sum(v * v for v in ab) or 1e-9
        t = max(0.0, min(1.0, sum((p[k] - a[k]) * ab[k] for k in range(3)) / l2))
        q = tuple(a[k] + ab[k] * t for k in range(3))
        r = ra + (rb - ra) * t
        v = [p[k] - q[k] for k in range(3)]
        if sq:
            # Squashed pieces keep their radius along the lane (z) and are
            # FLAT as thick across it, in the rib's own plane.
            along, rest = v[2], math.hypot(v[0], v[1])
            e = math.hypot(along / r, rest / (r * FLAT))
            d = (e - 1.0) * r * FLAT
        else:
            d = math.sqrt(sum(c * c for c in v)) - r
        best = min(best, d)
    return best


if __name__ == "__main__":
    for key in range(7000, 7040):
        rs = ribs(key)
        miss = sum(r["missing"] for r in rs)
        if miss:
            continue
        a = [r for r in rs if not r["missing"] and r["i"] == 3]
        print(key, " ".join(f"{r['row']} rb {r['rb']:.1f} h {r['h']:.0f}" for r in a))
