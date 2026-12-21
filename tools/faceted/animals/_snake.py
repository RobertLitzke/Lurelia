"""The shared snake builder (2026-12-18). No sheets:
each snake is built in the rattlesnake voxel model's frame (0.0403 m voxels, grid
32 x 32 x 40, pivot (16, 0, 20)), on the rattlesnake's serpent rig (head, n1, b1..b8,
tail in one chain, joints every 2.233 voxels along z at y 2.01), then scaled by its
entry's `scale` (a `like` child's voxels are its parent's times its scale, so the rig's
joints scale with it).

The body is one skin from the snout to the tail tagged with the whole chain, three
rings to each bone so it bends smoothly where the voxel snake bent as stiff pieces,
and no ring gap holding two joints (a corner shared by a bone and its grandchild
cracks when the body bends; see giant_millipede.py). Eight-point rings near: a low
rounded back over a flat belly; six-point rings and two to a bone far. The head is
the skin's front rings: a viper's broad triangle with brow corners, or a colubrid's
narrow oval. Eyes are small closed pyramids on the head; the rattle is its own skin
of beads on the tail.

A snake module calls `install(globals(), ...)`, which sets NAME's tables, BONES,
build() and the rest that export.py and compare.py read.
"""
import numpy as np

from kit import Model, mix, rgb, skin  # noqa: F401
import _tube

VOX = 0.0403
PIVOT_Z = 20.0
RIG = ["head", "n1", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "tail"]
J0, JD = 5.484, 2.2332
JOINT_Z = [J0 + JD * k for k in range(len(RIG))]
JOINT_Y = 2.01
BELLY = 1.0          # the belly's height, voxels (the voxel snake's lowest voxels)

HEADS = {
    # (z, half-width, half-height, centre y), voxels: snout to the neck
    "viper": [(1.7, 0.72, 0.52, 1.58), (2.5, 1.12, 0.72, 1.7), (3.4, 1.55, 0.9, 1.84),
              (4.4, 1.9, 1.0, 1.94), (5.3, 1.98, 0.98, 1.96), (6.1, 1.35, 0.95, 2.0),
              (6.8, 0.98, 0.92, 2.02)],
    "colubrid": [(1.7, 0.58, 0.48, 1.6), (2.5, 0.92, 0.68, 1.74), (3.4, 1.16, 0.82, 1.86),
                 (4.4, 1.26, 0.88, 1.92), (5.3, 1.22, 0.88, 1.96), (6.1, 1.08, 0.9, 2.02),
                 (6.8, 1.02, 0.94, 2.06)],
}
SNOUT_Z = 1.15
HEAD_SHAPE = [(0.0, 1.0), (0.74, 0.86), (1.0, 0.1), (0.8, -0.72), (0.0, -0.92)]
BODY_SHAPE = [(0.0, 1.0), (0.6, 0.84), (1.0, 0.1), (0.86, -0.74), (0.0, -0.96)]
FAR_SHAPE = [(0.0, 1.0), (0.92, 0.42), (0.85, -0.72), (0.0, -0.96)]
BODY_W, BODY_H = 1.3, 1.15


def mirror(half):
    """A half profile from the top round +x to the bottom, made whole."""
    return half + [(-a, b) for a, b in reversed(half[1:-1])]


def vox(p):
    return (np.asarray(p, float) - np.array([0.0, 0.0, PIVOT_Z])) * VOX


def install(ns, *, name, title, creature, scale, colours, head="colubrid", girth=1.0,
            head_k=1.0, rattle=False, pattern="bands", eye_r=0.34, accents=(), spine_pts=False):
    """Fill a snake module's namespace. colours: skin, dark, pale, eye (rgb), and
    optionally `edge` (the pale rim round a diamond) and `stripe`."""
    C = {k: rgb(*v) for k, v in colours.items()}
    C.setdefault("edge", C["pale"])
    C.setdefault("stripe", C["pale"])
    heads = [(z, w * head_k, h * head_k, y) for z, w, h, y in HEADS[head]]

    def body_size(z):
        """(half-width, half-height) of the body at z past the head."""
        t_neck = np.clip((z - 6.8) / 3.0, 0.0, 1.0)
        k = 0.76 + 0.24 * t_neck                       # the neck swells into the body
        tail_end = 32.1
        t_tail = np.clip((z - 22.0) / (tail_end - 22.0), 0.0, 1.0)
        k *= 1.0 - (0.68 if rattle else 0.78) * t_tail ** 1.4
        return BODY_W * girth * k, BODY_H * girth * k

    def stations(level):
        """(z, half-width, half-height, centre y, head share) per ring, snout first."""
        out = [(z, w, h, y, 1.0) for z, w, h, y in heads]
        per = (1 / 6, 1 / 2, 5 / 6) if level == 0 else (1 / 4, 3 / 4)
        zs = [JOINT_Z[k] + JD * f for k in range(1, len(RIG) - 1) for f in per]
        zs += [28.9, 30.0, 31.1, 32.1] if level == 0 else [29.4, 31.4]
        for z in zs:
            w, h = body_size(z)
            out.append((z, w, h, BELLY + h, 0.0))
        return out

    def ring(z, w, h, y, hk, level):
        if level == 0:
            hs, bs = HEAD_SHAPE, BODY_SHAPE
            if spine_pts:
                hs = hs[:1] + [(0.3, 0.97)] + hs[1:]
                bs = bs[:1] + [(0.28, 0.96)] + bs[1:]
            shape = mirror([(a * hk + b_a * (1 - hk), b * hk + b_b * (1 - hk))
                            for (a, b), (b_a, b_b) in zip(hs, bs)])
        else:
            shape = mirror(FAR_SHAPE)
        return vox([(a * w, y + b * h, z) for a, b in shape])

    st0 = stations(0)
    zs0 = np.array([s[0] for s in st0])

    def at(z):
        """Interpolated (half-width, half-height, centre y) at z."""
        return tuple(np.interp(z, zs0, [s[i] for s in st0]) for i in (1, 2, 3))

    # the pattern, by face centre in voxels
    def seg_frac(z):
        f = (z - JOINT_Z[0]) / JD
        return int(np.floor(f)), f - np.floor(f)

    def pattern_colour(x, y, z, w, h, yc):
        k, f = seg_frac(z)
        top = y > yc + 0.05 * h
        if pattern == "diamond":
            # fitted to the face grid (a ring at 1/6, 1/2 and 5/6 of each bone): each
            # diamond is widest over a joint, the gaps between joined tip to tip by a
            # dark line down the spine, with pale flanks either side of it
            if z < 7.4 or z > 27.6 or y < yc - 0.2 * h:
                return None
            wide = f < 1 / 6 or f >= 5 / 6
            if wide:
                return C["dark"] if abs(x) < 0.78 * w else (C["edge"] if abs(x) < 1.02 * w and y > yc - 0.05 * h else None)
            if abs(x) < 0.4 * w:
                return C["dark"]
            if abs(x) < 0.8 * w:
                return C["edge"]
            return None
        if pattern == "bands":
            return C["dark"] if 0.5 <= f < 0.84 and z > 7.4 else None
        if pattern == "saddles":
            if z > 7.4 and 0.5 <= f < 0.84 and top:
                return C["dark"]
            if z > 7.4 and f < 0.16 and abs(x) > 0.85 * w and y < yc + 0.3 * h:
                return C["dark"]                     # a small blotch low on each side
            return None
        if pattern == "garter":
            # by height on the body, so both triangles of a cell take the same colour
            if z > 7.0 and abs(x) < 0.3 * w and y > yc + 0.8 * h:
                return C["stripe"]                   # the pale stripe down the back
            if abs(x) > 0.6 * w and yc - 0.5 * h < y < yc - 0.1 * h:
                return C["stripe"]                   # and one low on each side
            if z > 7.4 and y > yc + 0.15 * h and (k + (1 if f >= 0.5 else 0)) % 2 == 0:
                return C["dark"]                     # dark checks between them
            return None
        if pattern == "blotch":
            if z < 7.4:
                return None
            side = 1 if k % 2 else -1
            if 0.5 <= f < 0.84 and top and x * side > -0.1 * w:
                return C["dark"]                     # big blotches, staggered either side
            if f < 0.34 and abs(x) > 0.85 * w and abs(y - yc) < 0.35 * h:
                return C["dark"]                     # side spots
            return None
        return None

    def body(m, level):
        rings = [ring(*s, level) for s in stations(level)]

        def colour(c, i, j):
            x, y, z = c[0] / VOX, c[1] / VOX, c[2] / VOX + PIVOT_Z
            w, h, yc = at(z)
            if y < yc - 0.55 * h:
                return C["pale"]
            if rattle and z > JOINT_Z[-1] - 0.4:
                # the black and white bands before the rattle, one per ring gap
                return C["dark"] if (i % 2 == 0) else C["pale"]
            if head == "viper" and 3.7 < z < 5.7 and abs(x) > 0.72 * w and yc - 0.25 * h < y < yc + 0.45 * h:
                return C["dark"]                     # the stripe back from the eye
            if head == "viper" and 3.7 < z < 5.9 and abs(x) > 0.72 * w and yc + 0.45 * h <= y < yc + 0.8 * h:
                return C["edge"]                     # its pale upper edge
            p = pattern_colour(x, y, z, w, h, yc)
            return p if p is not None else C["skin"]
        end = (0.0, BELLY + 0.3, 32.7) if rattle else (0.0, BELLY + 0.2, 34.2)
        skin(m, rings, colour, start=vox((0.0, heads[0][3], SNOUT_Z)), end=vox(end))

    def eyes(m, level):
        z = 3.55
        w, h, yc = at(z)
        for side in (1, -1):
            base = np.array((side * 0.62 * w, yc + 0.42 * h, z))
            tip = np.array((side * (0.95 * w + eye_r * 0.9), yc + 0.5 * h, z - 0.1))
            V, T = _tube.pyramid(base, eye_r * 1.25, tip)
            m.add(vox(V), T, [C["eye"]] * 4)

    BEADS = [(32.0, 0.42, 0.36), (32.6, 0.74, 0.56), (33.2, 0.5, 0.4), (33.8, 0.7, 0.53),
             (34.4, 0.48, 0.38), (35.0, 0.62, 0.47), (35.5, 0.4, 0.32)]

    def rattle_skin(m, level):
        y0 = BELLY + 0.35
        beads = BEADS if level == 0 else BEADS[::2]
        rings = [vox([(0.0, y0 + h, z), (w, y0, z), (0.0, y0 - h, z), (-w, y0, z)]) for z, w, h in beads]
        tone = mix(C["pale"], C["dark"], 0.18)
        skin(m, rings, lambda c, i, j: C["pale"] if i % 2 else tone, end=vox((0.0, y0, 35.95)))

    bones = [(b, RIG[k - 1] if k else None, tuple(vox((0.0, JOINT_Y, JOINT_Z[k])) * scale),
              (0.055 * scale) if k else 0.0) for k, b in enumerate(RIG)]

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
        return V * scale, T, Cs

    ns.update(NAME=name, TITLE=title, GAME_CREATURE=creature, SCALE=scale, REFS={},
              BONES=bones, HEAD_FOCUS=tuple(vox((0.0, 2.0, 4.0)) * scale), CARRY=[],
              RANGES=RANGES, TAGS=TAGS, JOINTS=JOINTS, build=build,
              ACCENTS=[C["eye"]] + [rgb(*a) for a in accents])
