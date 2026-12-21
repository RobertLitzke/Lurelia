"""Sprite hair cards for any faceted animal module.

Generalised from the mammoth's hair_layout (animals/mammoth.py): each card's
base is cast onto the module's rest mesh, sunk a few cm into the skin, and put
on the bone that skin is tagged to, so the engine bends it with the skin under
it (anim/facets.rs `pack_feathers` takes the weight of the nearest skin
vertex in that bone's part). A module builds a `Coat`, lays cards with
`sweep` (rings of rays round an axis) and `add` (one ray), and exports
`FEATHERS` and `feather_quads()` from `coat.result()` and `card_quads`.

Cards are in the trace's metres, as export.py expects.
"""
import math

import numpy as np

from kit import unit

UP = np.array([0.0, 1.0, 0.0])
X = np.array([1.0, 0.0, 0.0])


def cast(V, T, p, d):
    """The nearest hit of a ray on the mesh: point, outward normal, triangle."""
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
        return None, None, None
    i = np.flatnonzero(hit)[np.argmin(dist[hit])]
    n = unit(np.cross(e1[i], e2[i]))
    return p + d * dist[i], (n if n @ d < 0 else -n), i


class Coat:
    """Hair cards for one module. skip: RANGES names whose faces take no cards
    (and don't block rays); parts tagged ':rigid' (horns, ears) are skipped
    too unless rigid=True. ground: no tip lower than this at rest (trace m)."""

    def __init__(self, mod, seed=7, skip=(), rigid=False, ground=0.06, sink=0.03):
        V, T, C = mod.build(0, rest=True)
        self.V = V / mod.SCALE
        C = np.asarray(C, float)
        C = C / 255.0 if C.max() > 1.5 else C
        rig = np.array([":rigid" in t for t in mod.TAGS])
        dark = (C[:, :3].sum(1) < 0.30) & ~rig[T].any(1)  # eyes, lids, nostrils: kept clear of cards
        self.dark = self.V[T[dark]].mean(1) if dark.any() else np.zeros((0, 3))
        tags = list(mod.TAGS)
        drop = np.zeros(len(self.V), bool)
        for name in skip:
            a, b = mod.RANGES[name]
            drop[a:b] = True
        if not rigid:
            drop |= np.array([":rigid" in t for t in tags])
        keep = ~drop[T].any(1)
        self.T = T[keep]
        # each triangle's bone as export.py binds it (carry() included: the
        # body's skin over the withers that turns with the neck goes to the
        # neck), so a card rides the part the skin under it is exported in
        import export
        tri_bone, _ = export.bind(mod, np.asarray(V, float), np.asarray(T))
        self.tri_bone = [b for b, k in zip(tri_bone, keep) if k]
        # each triangle's part, by the module's RANGES (body, neck, head, ...)
        names = {}
        for name, (a, b) in getattr(mod, "RANGES", {}).items():
            if b - a < len(V):  # skip catch-alls (the mammoth's skin)
                for i in range(a, b):
                    names.setdefault(i, name)
        self.tri_part = [names.get(int(t[0])) for t in self.T]
        self.tags = tags
        self.J = {b: np.array(j, float) for b, _, j, _ in mod.BONES if j is not None}
        self.rng = np.random.default_rng(seed)
        self.ground, self.sink = ground, sink
        self.cards, self.sides = [], []

    def clear(self, p, r):
        """No eye, lid or nostril within r of p."""
        return not len(self.dark) or float(np.min(np.linalg.norm(self.dark - p, axis=1))) > r

    def r(self, a, b):
        return float(self.rng.uniform(a, b))

    def bone_of(self, ti, hit):
        """The bone export.py gives the hit triangle."""
        return self.tri_bone[ti]

    def hide(self, *parts):
        """Leave these RANGES parts out of the casts until hide() again: to reach
        skin that another part covers at rest but bares in a pose (the body's
        withers under the neck, which a grazing neck uncovers)."""
        self._live = np.flatnonzero([tp not in parts for tp in self.tri_part]) if parts else None

    def hit(self, p, d):
        live = getattr(self, "_live", None)
        T = self.T if live is None else self.T[live]
        h, n, ti = cast(self.V, T, np.asarray(p, float), unit(np.asarray(d, float)))
        if h is None:
            return None
        if live is not None:
            ti = int(live[ti])
        self.last_part = self.tri_part[ti]
        return h, n, self.bone_of(ti, h)

    def card(self, hit, n, bone, ln, w, col, lean=(0.0, -1.0, 0.0), out_k=0.1, twist=0.3, flat=False, sink=None):
        """One card from a hit: its run is the lean (laid into the skin's plane
        when flat) plus out_k of the normal. Returns False if it was dropped."""
        lean = np.asarray(lean, float)
        if flat:  # laid into the skin's plane; where the lean meets the skin square on, back or down instead
            for want in (lean, np.array([0.0, 0.0, 1.0]), np.array([0.0, -1.0, 0.0])):
                flat_l = want - n * (n @ want)
                if np.linalg.norm(flat_l) > 0.35 * np.linalg.norm(want):
                    break
            lean = unit(flat_l)
        run = unit(lean + n * out_k)
        base = hit - n * (self.sink if sink is None else sink)
        ln = ln * self.r(0.85, 1.15)
        if run[1] < -1e-3:  # no tip below the ground at rest
            room = (base[1] - self.ground) / -run[1]
            if room < ln:
                if room < 0.4 * ln:
                    return False
                ln = room
        side = unit(np.cross(run, n)) if abs(run @ n) < 0.98 else unit(np.cross(run, X))
        a = self.r(-twist, twist)  # turned about its run, so the coat has depth from every side
        side = unit(side * math.cos(a) + np.cross(run, side) * math.sin(a))
        if isinstance(col, (list, tuple)) and len(col) and not np.isscalar(col[0]):
            col = col[int(self.rng.integers(len(col)))]
        self.cards.append((bone, tuple(round(float(v), 3) for v in base), tuple(round(float(v), 3) for v in run),
                           round(float(ln), 3), round(float(w * self.r(0.9, 1.1)), 3),
                           tuple(int(round(float(v) * 255)) for v in col), "hair"))
        self.sides.append(tuple(round(float(v), 4) for v in side))
        return True

    def add(self, p, d, spec):
        """Cast one ray; spec(hit, normal, bone) returns the card's keywords or None."""
        h = self.hit(p, d)
        if h is None:
            return False
        kw = spec(*h)
        return bool(kw) and self.card(*h, **kw)

    def sweep(self, centres, angles, spec, axis="z", reach=3.0, jit=0.03, ajit=4.0):
        """Rays in from a ring round each centre, square to the axis ('z': along
        the body, angle 0 straight down onto the back, 90 from +x, 180 from under
        it; 'y': round a leg, angle 0 from the front (-z), 90 from +x), each
        jittered a little. spec as in add."""
        for c in centres:
            for a in angles:
                t = math.radians(a + self.r(-ajit, ajit))
                if axis == "z":
                    o = np.array([math.sin(t), math.cos(t), 0.0])
                    j = np.array([0.0, 0.0, self.r(-jit, jit)])
                else:
                    o = np.array([math.sin(t), 0.0, -math.cos(t)])
                    j = np.array([0.0, self.r(-jit, jit), 0.0])
                self.add(np.asarray(c, float) + o * reach + j, -o, spec)

    def grid(self, d, centre, half_u, half_v, step, spec, reach=4.0):
        """Parallel rays along d through a rectangle square to it round centre
        (u across in x, v the other way), jittered by a third of the step."""
        d = unit(np.asarray(d, float))
        u = unit(np.cross(UP, d)) if abs(d[1]) < 0.95 else X
        v = unit(np.cross(d, u))
        c = np.asarray(centre, float) - d * reach
        for a in np.arange(-half_u, half_u + 1e-6, step):
            for b in np.arange(-half_v, half_v + 1e-6, step):
                j = step / 3
                self.add(c + u * (a + self.r(-j, j)) + v * (b + self.r(-j, j)), d, spec)

    def result(self):
        return self.cards, self.sides


def card_quads(cards, sides):
    """Each card's four corners (base left, base right, tip right, tip left)
    in the trace's frame, with its rgb and kind, as export.py reads them."""
    out = []
    for (bone, base, d, ln, w, col, kind), s in zip(cards, sides):
        b, d, s = np.array(base, float), np.array(d, float), np.array(s, float)
        out.append((np.array([b - s * w / 2, b + s * w / 2, b + d * ln + s * w * 0.45, b + d * ln - s * w * 0.45]),
                    col, kind))
    return out


def counts(cards):
    return {b: sum(1 for c in cards if c[0] == b) for b in sorted({c[0] for c in cards})}
