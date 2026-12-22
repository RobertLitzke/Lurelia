"""Shared by the recoloured forms (arctic_fox.py, mountain_hare.py, ice_elk.py, ...):
swap a base module's names for the length of one call, and glow by colour.

A form module imports its base, lists the base's colour names (and any
functions) it changes, and builds through `swapped`, which puts the base's
own values back afterwards, so the base in the same process keeps its colours.
`build()` and the part functions look their colours up as globals when they
run, which is why setting them on the module works.
"""
import math

import numpy as np


def swapped(base, names, fn, *a, **k):
    keep = {n: getattr(base, n) for n in names}
    try:
        for n, v in names.items():
            setattr(base, n, v)
        return fn(*a, **k)
    finally:
        for n, v in keep.items():
            setattr(base, n, v)


def nearest_glow(colours, glows):
    """glow(rgb) for export.py: the glow of the nearest named colour, so a
    palette entry k-means made between two shades takes the closer one's.
    `glows` maps some of the names in `colours` to a glow; the rest give 0."""
    names = list(colours)
    table = np.array([colours[n] for n in names], float)
    g = np.array([glows.get(n, 0.0) for n in names], float)

    def glow(c):
        return float(g[np.abs(table - np.asarray(c, float)).sum(1).argmin()])

    return glow


def warped(fn, f):
    """A part function whose vertices go through f (an (n,3) array to an (n,3) array) after
    it has run: longer legs or a shorter body on the parent's own rings. Colours are the
    parent's, worked out before the move, so markings travel with the skin. A joint the
    part returns (an ear's base) is moved too."""
    def run(m, *a, **k):
        n = len(m.V)
        out = fn(m, *a, **k)
        for i in range(n, len(m.V)):
            m.V[i] = f(m.V[i])
        return f(out[None])[0] if isinstance(out, np.ndarray) and out.shape == (3,) else out
    return run


def warped_bones(bones, f):
    """BONES with every joint through f."""
    return [(b, p, None if j is None else tuple(f(np.array([j], float))[0]), w) for b, p, j, w in bones]


def eyes_by(seat_eye, k):
    """kit.seat_eye with the lid's ring k times as big: set as the base's `seat_eye`."""
    return lambda HV, HT, c, o, tt, vv, ring, **kw: seat_eye(HV, HT, c, o, tt, vv, [(x * k, y * k) for x, y in ring], **kw)


def ears_by(ears, k, f=lambda V: V, lift=0.0):
    """An ear function with its ear k times as big about its own base and swung `lift` radians
    up (about the body's long axis), then through f."""
    def run(m, level, side, *a, **kw):
        n = len(m.V)
        base = ears(m, level, side, *a, **kw)
        out = np.sign(np.vstack(m.V[n:])[:, 0].mean() - base[0])
        c, s = np.cos(lift), np.sin(lift) * out
        for i in range(n, len(m.V)):
            d = (m.V[i] - base) * k
            d[:, 0], d[:, 1] = d[:, 0] * c - d[:, 1] * s, d[:, 0] * s + d[:, 1] * c
            m.V[i] = f(base + d)
        return f(base[None])[0]
    return run


class Perch:
    """A bird's perched stance worked out from a level (or wrongly sloped) build:
    the body, tail and folded wings pitched nose up by `slope` about `pivot`, the
    neck bone (if any) raised `bend` more, the head kept level on the end of it,
    everything let down by `drop`, and the legs squashed to `legs` of their height.

    The spread wings only follow their shoulder: their own frame is set by the
    module's FLY_TIP, which has to grow by `slope`. In flight the game takes it all
    out again: `fly_tip` tips the body back by FLY_TIP, `fly_neck` = `bend` leans
    the neck out, and `fly_head` (`fly_head()`) turns the head to where it was.
    """

    def __init__(self, bones, slope, pivot, bend=0.0, drop=0.0, legs=1.0):
        self.old = {b: np.array(j, float) for b, _, j, _ in bones}
        self.slope, self.bend, self.legs = slope, bend, legs
        self.pivot, self.down = np.array(pivot, float), np.array([0.0, -drop, 0.0])
        self.new = {b: self.joint(b) for b in self.old}

    @staticmethod
    def turn(a):
        c, s = math.cos(a), math.sin(a)
        return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])

    def on_body(self, p):
        return self.pivot + (np.asarray(p, float) - self.pivot) @ self.turn(self.slope).T + self.down

    def on_neck(self, p):
        n = self.old["neck"]
        return self.on_body(n) + (np.asarray(p, float) - n) @ self.turn(self.slope + self.bend).T

    def on_leg(self, p):
        return np.asarray(p, float) * np.array([1.0, self.legs, 1.0])

    def joint(self, b):
        j = self.old[b]
        if b.startswith("leg"):
            return self.on_leg(j)
        if b == "head" and "neck" in self.old:
            return self.on_neck(j)
        if b.endswith("_tip"):
            return j + self.on_body(self.old[b[:-4]]) - self.old[b[:-4]]
        return self.on_body(j)

    def bones(self, bones):
        return [(b, p, tuple(self.new[b]), blend) for b, p, _, blend in bones]

    def move(self, V, tags, folded=False):
        """The vertices put where the stance has them, by the bone each is tagged with."""
        V = np.array(V, float)
        first = np.array([t.split("+")[0].split(":")[0] for t in tags])
        for b in set(first):
            on = first == b
            if b.startswith("leg"):
                V[on] = self.on_leg(V[on])
            elif b == "neck":
                V[on] = self.on_neck(V[on])
            elif b == "head" or (b.startswith("wing") and not folded):
                V[on] = V[on] + self.new[b] - self.old[b]
            else:
                V[on] = self.on_body(V[on])
        return V

    def fly_head(self, was_tip, was_head):
        """`fly_head` that leaves the head in flight as FLY_TIP `was_tip` and `fly_head` `was_head` had it."""
        return 1.0 - was_tip * (1.0 - was_head) / (was_tip + self.slope)
