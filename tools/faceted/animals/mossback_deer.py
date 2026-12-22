"""Mossback deer stag: the whitetail buck (deer.py) in the mossback's colours, with
moss along its back and faintly glowing green antlers. No sheet.

library/creatures/mossback_deer.json is `like: deer` at `scale` 1.05: an olive-brown
coat, a tan belly, a moss ellipsoid over the back and another on the neck's crest,
antlers 190,240,170 glowing 1.4. Here the moss is a band of moss-green faces along
the spine from the withers to the rump and up the neck's crest, its lower edge
wavy, with flat moss tufts lying on it (stars seated with surface_hit from above,
lifted a little at the tips, as the mammoth's hair tufts). The antlers keep the
whitetail's shape in pale green; `glow` lights every bright green face.

The doe (mossback_deer_female.py) runs the same swaps over deer_female.py.
Size: 1.05 of the faceted deer's final size (deer.SCALE times its sizes.json 1.1824).
"""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import _whitetail as wt  # noqa: E402
import deer as base  # noqa: E402
from _form import swapped  # noqa: E402
from kit import UP, mix, rgb, skin, smooth, surface_hit, unit  # noqa: E402

NAME = "mossback_deer"
TITLE = "Mossback deer stag"
GAME_CREATURE = "mossback_deer"
K = 1.1824 * 1.05
SCALE = base.SCALE * K
HEAD_FOCUS = tuple(np.array(base.HEAD_FOCUS) * K)
REFS = base.REFS
HEAD_BACK, HEAD_NOSE, head_at, SHAPE = base.HEAD_BACK, base.HEAD_NOSE, base.head_at, base.SHAPE

COLOURS = dict(
    COAT=rgb(118, 106, 72),
    COAT_TOP=rgb(108, 98, 66),
    HIND_LEG=rgb(106, 94, 64),
    COAT_DARK=rgb(132, 118, 84),
    MANE=rgb(104, 94, 64),
    FACE=rgb(116, 104, 72),
    MUZZLE=rgb(104, 92, 64),
    NOSE_PAD=rgb(30, 28, 24),
    NOSE=rgb(20, 18, 16),
    LEG=rgb(100, 88, 60),
    HOOF=rgb(40, 36, 30),
    RUMP=rgb(108, 98, 66),
    WHITE=rgb(214, 186, 146),  # the entry's tan belly in place of the whitetail's white
    ANT_BASE=rgb(150, 200, 128),
    ANT_MID=rgb(190, 240, 170),
    ANT_TIP=rgb(222, 252, 206),
    EAR_IN=rgb(196, 176, 140),
    EAR_RIM=rgb(70, 62, 44),
)
EYE_RING = rgb(186, 166, 126)
MOSS = rgb(74, 116, 50)
MOSS_LIGHT = rgb(98, 140, 62)
MOSS_DARK = rgb(56, 92, 40)
ACCENTS = [COLOURS["NOSE"], COLOURS["NOSE_PAD"], COLOURS["ANT_MID"]]


def glow(c):
    """The entry's 1.4 on the antlers: every bright, clearly green face (the moss is
    too dark to pass, the coat not green)."""
    r, g, b = (np.asarray(c, float) * 255)[:3] if max(c[:3]) <= 1.0 else np.asarray(c, float)[:3]
    return 1.4 if g > 165 and g > r + 25 and g > b + 25 else 0.0


def wave(x, z):
    """A mirrored wobble for the moss's lower edge, in metres."""
    return 0.035 * math.sin(9.0 * z + 1.3) + 0.02 * math.sin(23.0 * z + 14.0 * abs(x))


def swaps(mod, colours, with_antlers, tufts_body, tufts_neck, band=0.15):
    """The names to set on `mod` (deer or deer_female) for a mossback; tufts_* are
    (x, z) where a tuft is cast down onto the body or neck."""
    plain_body_colour, plain_body, plain_neck = mod.body_colour, mod.body, mod.neck
    zs = [r[0] for r in mod.BODY]
    tops = [r[1] for r in mod.BODY]
    nz = [r[0] for r in mod.NECK][::-1]
    crests = [r[1] for r in mod.NECK][::-1]
    z_front, z_back = mod.BODY[1][0] + 0.10, mod.BODY[-1][0] - 0.06

    def moss_col(c):
        n = math.sin(31.0 * c[2] + 17.0 * abs(c[0])) + math.sin(13.0 * c[2] - 29.0 * abs(c[0]))
        return MOSS_LIGHT if n > 0.9 else (MOSS_DARK if n < -0.9 else MOSS)

    def body_colour(c, *a):
        col = plain_body_colour(c, *a)
        top = np.interp(c[2], zs, tops)
        on = c[1] > top - band - wave(c[0], c[2]) and z_front < c[2] < z_back
        return moss_col(c) if on else col

    def tufts(m, spots, cap):
        """Flat moss stars lying on the part just built, cast down from above."""
        HV = m.V[-1]
        HT = m.T[-1] - sum(len(v) for v in m.V[:-1])
        for k, (x, z) in enumerate(spots):
            hit, n = surface_hit(HV, HT, np.array([x, 4.0, z]), -UP)
            if hit is None:
                continue
            t1 = unit(np.array([0.0, 0.0, 1.0]) - n * n[2])
            t2 = unit(np.cross(n, t1))
            ring = []
            spikes = 5
            for q in range(2 * spikes):
                a = math.pi * q / spikes + 0.4 * k
                r = (0.15 if q % 2 == 0 else 0.07) * cap
                lift = 0.02 if q % 2 == 0 else 0.008
                ring.append(hit + n * lift + (t1 * math.cos(a) + t2 * math.sin(a)) * r)
            colr = MOSS_LIGHT if k % 2 == 0 else MOSS
            skin(m, [np.array(ring)], lambda *_: colr, start=hit - n * 0.03, end=hit + n * 0.025)

    def body(m, level):
        plain_body(m, level)
        tufts(m, tufts_body if level == 0 else tufts_body[::2], 1.0)

    def neck(m, level):
        k0, c0 = len(m.V), len(m.C)
        plain_neck(m, level)
        V = m.V[k0]
        T = m.T[k0] - sum(len(v) for v in m.V[:k0])
        for f, tri in enumerate(T):
            c = V[tri].mean(0)
            crest = np.interp(c[2], nz, crests)
            if c[1] > crest - 0.11 - wave(c[0], c[2]) and abs(c[0]) < 0.16 and c[2] > nz[0] + 0.12:
                m.C[c0 + f] = moss_col(c)
        if level == 0:
            tufts(m, tufts_neck, 0.8)

    head = wt.coat(mod.head, colours["MANE"], colours["MUZZLE"], EYE_RING)
    out = dict(colours, body_colour=body_colour, body=body, neck=neck, head=head)
    if not with_antlers:
        out.pop("ANT_BASE"), out.pop("ANT_MID"), out.pop("ANT_TIP")
    return out


TUFTS_BODY = [(0.0, -0.55), (0.10, -0.15), (-0.10, -0.15), (0.0, 0.25), (0.11, 0.60), (-0.11, 0.60)]
TUFTS_NECK = [(0.0, -0.95)]
NECK_J = (0.0, 1.10, -0.58)  # low in the chest, as the mule deer and lechwe: the nose reaches the grass
BONES = [(b, p, NECK_J if b == "neck" else j, (0.60 if b == "neck" else L) * K) for b, p, j, L in base.BONES]
RANGES = base.RANGES
TAGS = base.TAGS
JOINTS = base.JOINTS
FEED = {"feed_head": 0.15, "feed_crouch": 0.05}
SWAP = swaps(base, COLOURS, True, TUFTS_BODY, TUFTS_NECK)


def build(level=0, head_turn=22.0, antlers=True, shape=None, rest=False):
    """deer.build with the mossback's swaps; the deer's module is put back afterwards."""
    sh = dict(shape or {}, scale=SCALE)
    return swapped(base, dict(SWAP, BONES=BONES), base.build, level, head_turn, antlers, sh, rest)


if __name__ == "__main__":
    for lv in (0, 1):
        V, T, C = build(lv)
        print(f"level {lv}: {len(V)} verts, {len(T)} tris, extent {np.round(V.min(0), 2)} .. {np.round(V.max(0), 2)}")
