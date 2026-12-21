"""The drift-bell: Bonebight's tethered giant jellyfish, as a faceted mesh.

Drawn by world.json's tide platforms (`"mesh": "drift_bell"`), not by a
creature, so it has no rig: one part, `body`, its joint at the origin. No
reference sheet: a jellyfish is a solid of revolution, so it is built from
profiles here rather than traced. Writes library/meshes/props/drift_bell.json
and, with --shots, renders under shots/faceted/drift_bell/.

Metres, origin on the model's bottom centre (the tentacle tips), y up. The
platform hangs it `model_drop` below its plate, which sits at the waterline,
so the dome top stands about TOP - DROP above the water.

    python -I -B tools/faceted/props/drift_bell.py [--shots]
"""

import json
import math
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(HERE, ".."))

# Sizes, metres (the voxel drift_bell: dome 1.6 m across, 1.2 m high, 2.25 m in all).
RIM_Y = 1.05      # the bell's rim
TOP = 2.25        # the crown
R = 0.80          # the bell's radius at the rim
RIBS = 8          # ribs down the dome
RIB_HALF = 0.045  # half a rib's width, radians (about 7 cm at the rim)
# Colours, sRGB with glow (the drift_bell_dome and drift_bell_rib materials).
DOME = (212, 202, 236, 0.35)
DOME_HI = (238, 232, 246, 0.35)
RIB = (176, 120, 186, 0.5)
UNDER = (150, 100, 172, 0.55)
SKIRT = (196, 150, 210, 0.5)
TENT = (184, 128, 192, 0.45)
TENT_TIP = (226, 196, 232, 0.6)


def rnd(i, salt=0.0):
    """A repeatable value in -1..1 for integer i."""
    x = math.sin(i * 12.9898 + salt * 78.233) * 43758.5453
    return (x - math.floor(x)) * 2 - 1


class Mesh:
    def __init__(self):
        self.V, self.T, self.C = [], [], []
        self.colours = []

    def col(self, c):
        if c not in self.colours:
            self.colours.append(c)
        return self.colours.index(c)

    def v(self, p):
        self.V.append(tuple(float(x) for x in p))
        return len(self.V) - 1

    def tri(self, a, b, c, col):
        self.T.append((a, b, c))
        self.C.append(self.col(col))


def columns(between):
    """The bell's columns, radians: each rib a narrow strip between two
    columns RIB_HALF either side of it, `between` columns in each gap.
    Returns the angles and, per column, whether the strip from it to the
    next is a rib."""
    angles, rib = [], []
    for k in range(RIBS):
        a = k / RIBS * math.tau
        angles += [a - RIB_HALF, a + RIB_HALF]
        rib += [True, False]
        gap = math.tau / RIBS - 2 * RIB_HALF
        for g in range(between):
            angles.append(a + RIB_HALF + gap * (g + 1) / (between + 1))
            rib.append(False)
    return angles, rib


def bell(m, between, rows, organic):
    """The dome, rim to crown, with ribs, then its hollow underside."""
    # Profile: a broad bell with a rounded shoulder and a flattish crown.
    prof = []
    for j in range(rows + 1):
        t = j / rows                      # 0 at the rim, 1 at the crown
        phi = t * math.pi / 2
        r = R * math.cos(phi) ** 0.7
        y = RIM_Y + (TOP - RIM_Y) * math.sin(phi)
        prof.append((r, y))
    angles, ribbed = columns(between)
    segs = len(angles)
    rings = []
    for j, (r, y) in enumerate(prof[:-1]):
        ring = []
        for i, a0 in enumerate(angles):
            edge = ribbed[i] or ribbed[i - 1]
            a = a0 if edge else a0 + 0.25 * organic * rnd(i * 5 + j, 4.0) * math.tau / segs
            rr = r * (1.03 if edge and j > 0 else 1.0)
            rr *= 1.0 + (0 if edge else 0.025 * organic * rnd(i * 31 + j))
            yy = y + 0.02 * organic * rnd(i * 17 + j, 1.0) * (j > 0)
            ring.append(m.v((rr * math.cos(a), yy, rr * math.sin(a))))
        rings.append(ring)
    crown = m.v((0.0, TOP, 0.0))

    def colour(j, i):
        if ribbed[i] and j < rows - 1:
            return RIB
        return DOME_HI if j >= rows - 2 else DOME

    for j in range(len(rings) - 1):
        lo, hi = rings[j], rings[j + 1]
        for i in range(segs):
            i2 = (i + 1) % segs
            a, b, c, d = lo[i], lo[i2], hi[i2], hi[i]
            flip = rnd(i * 7 + j * 13, 2.0) > 0 if organic else (i + j) % 2
            if flip:
                m.tri(a, d, c, colour(j, i))
                m.tri(a, c, b, colour(j, i))
            else:
                m.tri(a, d, b, colour(j, i))
                m.tri(b, d, c, colour(j, i))
    top = rings[-1]
    for i in range(segs):
        m.tri(top[i], crown, top[(i + 1) % segs], DOME_HI)
    # The underside: a shallow hollow up into the bell, darker.
    rim = rings[0]
    inner = []
    for i in range(segs):
        a = angles[i]
        inner.append(m.v((0.62 * R * math.cos(a), RIM_Y + 0.22, 0.62 * R * math.sin(a))))
    mid = m.v((0.0, RIM_Y + 0.40, 0.0))
    for i in range(segs):
        i2 = (i + 1) % segs
        m.tri(rim[i], rim[i2], inner[i2], UNDER)
        m.tri(rim[i], inner[i2], inner[i], UNDER)
        m.tri(inner[i], inner[i2], mid, UNDER)
    return rim


def skirt(m, segs, organic):
    """A frilled skirt hanging from inside the rim: a thin closed band whose
    hem scallops in and out and up and down."""
    top_r, top_y = R * 0.93, RIM_Y + 0.04
    hem_y, hem_r = RIM_Y - 0.36, R * 0.80
    n = segs
    outer_top, outer_hem, inner_hem, inner_top = [], [], [], []
    for i in range(n):
        a = i / n * math.tau
        ca, sa = math.cos(a), math.sin(a)
        wave = 1 if i % 2 == 0 else -1
        hr = hem_r * (1.0 + 0.07 * wave)
        hy = hem_y + 0.09 * wave + 0.03 * organic * rnd(i, 3.0)
        outer_top.append(m.v((top_r * ca, top_y, top_r * sa)))
        outer_hem.append(m.v((hr * ca, hy, hr * sa)))
        inner_hem.append(m.v(((hr - 0.04) * ca, hy + 0.03, (hr - 0.04) * sa)))
        inner_top.append(m.v(((top_r - 0.05) * ca, top_y, (top_r - 0.05) * sa)))
    for i in range(n):
        i2 = (i + 1) % n
        # outside (faces out)
        m.tri(outer_top[i], outer_hem[i], outer_hem[i2], SKIRT)
        m.tri(outer_top[i], outer_hem[i2], outer_top[i2], SKIRT)
        # hem lip (faces down)
        m.tri(outer_hem[i], inner_hem[i], inner_hem[i2], RIB)
        m.tri(outer_hem[i], inner_hem[i2], outer_hem[i2], RIB)
        # inside (faces in)
        m.tri(inner_hem[i], inner_top[i], inner_top[i2], UNDER)
        m.tri(inner_hem[i], inner_top[i2], inner_hem[i2], UNDER)


def tentacle(m, k, count, sides, rows):
    """One short tentacle from under the rim, tapering and curling out."""
    a0 = (k + 0.5) / count * math.tau
    pts = []
    for j in range(rows + 1):
        t = j / rows
        r = R * (0.62 - 0.10 * t + 0.28 * t * t)        # in, then curling out
        a = a0 + 0.35 * t * (1 if k % 2 else -1)
        y = RIM_Y - 0.02 - (RIM_Y - 0.02) * t
        pts.append(np.array([r * math.cos(a), y, r * math.sin(a)]))
    rings = []
    for j, p in enumerate(pts[:-1]):
        d = pts[j + 1] - p
        d /= np.linalg.norm(d)
        u = np.cross(d, [0.0, 1.0, 0.0])
        if np.linalg.norm(u) < 1e-6:
            u = np.array([1.0, 0.0, 0.0])
        u /= np.linalg.norm(u)
        w = np.cross(u, d)
        rad = 0.075 * (1.0 - j / rows) + 0.012
        ring = []
        for s in range(sides):
            b = s / sides * math.tau + j * 0.6
            ring.append(m.v(p + rad * (math.cos(b) * u + math.sin(b) * w)))
        rings.append(ring)
    tip = m.v(pts[-1])
    for j in range(len(rings) - 1):
        lo, hi = rings[j], rings[j + 1]
        col = TENT if j < len(rings) - 2 else TENT_TIP
        for s in range(sides):
            s2 = (s + 1) % sides
            m.tri(lo[s], hi[s], hi[s2], col)
            m.tri(lo[s], hi[s2], lo[s2], col)
    last = rings[-1]
    for s in range(sides):
        m.tri(last[s], tip, last[(s + 1) % sides], TENT_TIP)
    # The root is hidden inside the bell's hollow: no cap.


def build(level):
    m = Mesh()
    if level == "near":
        bell(m, 2, 7, 1.0)
        skirt(m, 32, 1.0)
        for k in range(8):
            tentacle(m, k, 8, 4, 5)
    else:
        bell(m, 0, 4, 1.0)
        skirt(m, 16, 1.0)
        for k in range(6):
            tentacle(m, k, 6, 3, 3)
    return m


def fix_winding(m):
    """Every face outward, judged from the bell's axis: a face whose normal
    points in toward the axis (in x, z) and is not on the underside or the
    skirt's inner wall is flipped. The underside faces down and in on
    purpose, so faces coloured UNDER are left alone."""
    V = np.array(m.V)
    under = m.col(UNDER)
    for k, (a, b, c) in enumerate(m.T):
        if m.C[k] == under:
            continue
        p = (V[a] + V[b] + V[c]) / 3
        n = np.cross(V[b] - V[a], V[c] - V[a])
        out = np.array([p[0], 0.0, p[2]])
        if p[1] >= TOP - 0.05:
            out = np.array([0.0, 1.0, 0.0])
        if np.linalg.norm(out) < 1e-6:
            continue
        if n @ out < 0:
            m.T[k] = (a, c, b)


def part(m):
    return {
        "v": [round(x, 4) for p in m.V for x in p],
        "w": [1.0] * len(m.V),
        "t": [i for t in m.T for i in t],
        "c": m.C,
    }


def main():
    near, far = build("near"), build("far")
    for m in (near, far):
        fix_winding(m)
    # One palette for both levels.
    cols = list(near.colours)
    for c in far.colours:
        if c not in cols:
            cols.append(c)
    far.C = [cols.index(far.colours[i]) for i in far.C]
    near.C = [cols.index(near.colours[i]) for i in near.C]
    out = {
        "_generated_by": "tools/faceted/props/drift_bell.py",
        "notes": "Bonebight's drift-bell, a tethered giant jellyfish, drawn by the drift-bell tide platforms in world.json (platforms.rs `mesh`). No rig: one part on a joint at the origin.",
        "name": "drift_bell",
        "joints": {"body": [0.0, 0.0, 0.0]},
        "colours": [[c[0], c[1], c[2], c[3]] for c in cols],
        "near": {"body": part(near)},
        "far": {"body": part(far)},
    }
    path = os.path.join(ROOT, "library", "meshes", "props", "drift_bell.json")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", newline="") as f:
        json.dump(out, f, separators=(",", ":"))
    print(f"wrote {path}: {len(near.T)} triangles near, {len(far.T)} far, {len(cols)} colours")
    if "--shots" in sys.argv:
        shots(near, far, cols)


def shots(near, far, cols):
    import raster
    from PIL import Image

    d = os.path.join(ROOT, "shots", "faceted", "drift_bell")
    os.makedirs(d, exist_ok=True)
    tiles = []
    for m, eye in ((near, (3.2, 2.6, 3.6)), (near, (0.0, 1.2, 4.6)), (near, (1.5, 5.0, 1.8)), (far, (3.2, 2.6, 3.6))):
        V, T = np.array(m.V), np.array(m.T)
        C = np.array([[cols[i][0], cols[i][1], cols[i][2]] for i in m.C]) / 255.0
        img = raster.render(raster.flat(V, T, C), eye, (0.0, 1.1, 0.0), W=480, H=420, fov=40)
        tiles.append(Image.fromarray(img))
    sheet = Image.new("RGB", (960, 840))
    for i, t in enumerate(tiles):
        sheet.paste(t, ((i % 2) * 480, (i // 2) * 420))
    sheet.save(os.path.join(d, "views.png"))
    print("shots in", d)


if __name__ == "__main__":
    main()
