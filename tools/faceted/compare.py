"""The game's current creature against a faceted animal, both through raster.py.

    python -I tools/faceted/compare.py ANIMAL [OUTDIR]

The current model is the library creature the animal's GAME_CREATURE names,
baked by tools/creature_lod (the Python copy of the game's bake) and drawn
smooth-shaded, as the game draws it; the faceted one is drawn flat. Writes
OUTDIR/sheet.png (3/4, side, rear 3/4, head, and the size a far animal is on
screen), OUTDIR/hero.png (the two side by side) and OUTDIR/ANIMAL.obj (with
vertex colours; Blender reads them). OUTDIR defaults to shots/faceted/ANIMAL.
"""
import json
import math
import os
import pickle
import sys

import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import raster  # noqa: E402
from kit import write_obj  # noqa: E402
from overlay import load  # noqa: E402

FONT = ImageFont.truetype(r"C:\Windows\Fonts\arial.ttf", 17)
SMALL = ImageFont.truetype(r"C:\Windows\Fonts\arial.ttf", 14)
BIG = ImageFont.truetype(r"C:\Windows\Fonts\arialbd.ttf", 22)


def current(name, cache):
    """The game's near mesh for a library creature, in metres, facing -z."""
    if os.path.exists(cache):
        return pickle.load(open(cache, "rb"))
    sys.path.insert(0, os.path.join(HERE, "..", "creature_lod"))
    import meshlab as ml
    g, pal, vox, _ = ml.build(name)
    sq = ml.mesh_square(g)
    V, Q, C, D = ml.mesh_sloped(g)
    T, TC = ml.quads_to_tris(V, Q, C, D)
    half, _ = ml.bake_levels(V, T, TC, 2 * len(sq))
    pts = np.argwhere(g > 0)
    xc = (pts[:, 0].min() + pts[:, 0].max() + 1) / 2
    zc = (pts[:, 2].min() + pts[:, 2].max() + 1) / 2
    Vv, Tt, Cc = half
    out = (np.column_stack([(Vv[:, 0] - xc) * vox, Vv[:, 1] * vox, (Vv[:, 2] - zc) * vox]), Tt, pal[Cc] / 255.0)
    pickle.dump(out, open(cache, "wb"))
    return out


def label(im, lines):
    d = ImageDraw.Draw(im)
    for k, line in enumerate(lines.split("\n")):
        d.text((10, 8 + k * 20), line, fill=(240, 240, 240), font=FONT if k == 0 else SMALL)
    return im


def main(name, outdir=None):
    mod = load(name)
    outdir = outdir or os.path.join(HERE, "..", "..", "shots", "faceted", mod.NAME)
    os.makedirs(outdir, exist_ok=True)
    cur = current(mod.GAME_CREATURE, os.path.join(outdir, f"current_{mod.GAME_CREATURE}.pkl"))
    V, T, C = mod.build(0)
    # the exported mesh when there is one: export.py drops hidden faces and
    # trims the far level, so the module's own build overstates the count (the user
    # asked for the real one)
    tag = f"Faceted (module build, before export)\n{len(T):,} tris, flat-shaded"
    lib = os.path.join(HERE, "..", "..", "library", "meshes", f"{mod.GAME_CREATURE}.json")
    if os.path.exists(lib):
        data = json.load(open(lib, encoding="utf-8"))
        if data.get("_generated_by", "").startswith(f"tools/faceted/export.py {mod.NAME}"):
            import posed
            parents = {b: p for b, p, _, _ in mod.BONES}
            V, T, C = posed.pose_mesh(data, "near", {}, parents)
            far = sum(len(q["c"]) for q in data["far"].values())
            tag = f"Faceted (exported)\n{len(T):,} tris near, {far:,} far, flat-shaded"
    zmid = (V[:, 2].min() + V[:, 2].max()) / 2
    V = V - np.array([0, 0, zmid])
    write_obj(os.path.join(outdir, f"{mod.NAME}.obj"), V, T, C)
    hx, hy, hz = getattr(mod, "HEAD_FOCUS", (0.0, V[:, 1].max() * 0.75, V[:, 2].min() + 0.3))
    head = np.array([hx, hy, hz - zmid])

    cols = [
        (raster.smooth(*cur), f"Current ({mod.GAME_CREATURE}, voxel-baked)\n{len(cur[1]):,} tris, smooth-shaded as in game"),
        (raster.flat(V, T, C), tag),
    ]
    height = max(V[:, 1].max(), cur[0][:, 1].max())
    length = max(np.ptp(V[:, 2]), np.ptp(cur[0][:, 2]))
    size = max(height, length)
    tgt = np.array([0.0, height * 0.5, 0.0])

    def cam(az, el, dist, at=tgt):
        a, e = math.radians(az), math.radians(el)
        return at + dist * np.array([math.sin(a) * math.cos(e), math.sin(e), -math.cos(a) * math.cos(e)])

    dist = size * 3.2
    views = [("3/4 front", cam(-55, 8, dist), tgt), ("side", cam(-90, 4, dist), tgt),
             ("rear 3/4", cam(-140, 14, dist), tgt), ("head", cam(-45, 6, dist * 0.45, head), head)]
    W, H = 420, 380
    rows = [[Image.fromarray(raster.render(m, eye, t, W, H, fov=26, ss=2)) for m, _ in cols] for _, eye, t in views]
    far = []
    for m, _ in cols:
        im = Image.fromarray(raster.render(m, cam(-55, 8, dist), tgt, 140, 127, fov=26 * 2.2, ss=3))
        far.append(im.resize((W, 127 * 3), Image.NEAREST).crop((0, 0, W, H)))
    rows.append(far)
    names = [v[0] for v in views] + ["~60 px\n(3x)"]
    lw, top = 110, 70
    sheet = Image.new("RGB", (lw + W * len(cols), top + H * len(rows)), (250, 250, 250))
    d = ImageDraw.Draw(sheet)
    d.text((10, 10), f"{mod.TITLE}: current voxel-baked mesh against the faceted mesh", fill=(20, 20, 20), font=BIG)
    for c, (_, lab) in enumerate(cols):
        for k, line in enumerate(lab.split("\n")):
            d.text((lw + c * W + 8, 38 + k * 18), line, fill=(30, 30, 30), font=FONT if k == 0 else SMALL)
    for r, row in enumerate(rows):
        for k, line in enumerate(names[r].split("\n")):
            d.text((8, top + r * H + H // 2 - 10 + k * 20), line, fill=(30, 30, 30), font=FONT)
        for c, im in enumerate(row):
            sheet.paste(im, (lw + c * W, top + r * H))
    sheet.save(os.path.join(outdir, "sheet.png"))

    eye = cam(-55, 8, dist * 0.87)
    hero = Image.new("RGB", (1520, 760))
    for c, (m, lab) in enumerate(cols):
        hero.paste(label(Image.fromarray(raster.render(m, eye, tgt, 760, 760, fov=28, ss=2)), lab), (760 * c, 0))
    hero.save(os.path.join(outdir, "hero.png"))
    print("wrote", os.path.abspath(outdir), "sheet.png hero.png", f"{mod.NAME}.obj", f"({len(T):,} tris against {len(cur[1]):,})")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else None)
