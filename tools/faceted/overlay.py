"""An animal's model laid over its traced references, with a score.

    python -I tools/faceted/overlay.py ANIMAL [--view side|top] [--out PNG]

ANIMAL is a module in tools/faceted/animals. For each reference in its REFS
(or the one --view names) this renders the model at the reference's scale,
straight from the side or from above, and writes one picture per view: the
reference with the model's outline in cyan, then the model with the
reference's outline in red. It prints IoU (overlap of the two outlines; 1 is a
perfect match). The bull elk reached 0.80 on its side view.

The mapping comes from the REFS entry: nose_px and rump_px are the nose tip and
the back of the rump along the image's x, length the metres between them,
nose_z the model's z at the nose. Side views add ground_px (the row under the
hooves); top views add mid_px (the row of the midline).
"""
import argparse
import importlib
import math
import os
import sys

import numpy as np
from PIL import Image
from scipy import ndimage as nd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, "animals"))
import raster  # noqa: E402
from trace_ref import segment  # noqa: E402


def load(name):
    return importlib.import_module(name)


def ref_image(mod, ref):
    path = ref["image"] if os.path.isabs(ref["image"]) else os.path.join(HERE, ref["image"])
    img = Image.open(path).convert("RGB")
    if ref.get("crop"):
        img = img.crop(tuple(ref["crop"]))
    if ref.get("mask"):  # a mask cut by hand, for a backdrop segment() can't separate (the eagle's flying top view)
        mask = np.asarray(Image.open(os.path.join(HERE, ref["mask"])).convert("L")) > 127
    else:
        mask = segment(path, ref.get("crop"), ref.get("floor_cut"), ref.get("bg", "corner"))
    return np.asarray(img), mask


def view_camera(view, ref, W, H, k):
    """A distant camera that maps the model onto the reference's pixels."""
    d = 200.0
    cz = ref["nose_z"] + (W / 2 - ref["nose_px"]) * k
    if view == "side":
        tgt = np.array([0.0, (ref["ground_px"] - H / 2) * k, cz])
        eye = tgt + np.array([-d, 0.0, 0.0])
    else:
        tgt = np.array([(ref["mid_px"] - H / 2) * k, 1.0, cz])  # image-up is +x seen from above the -x side
        e = math.radians(89.5)
        eye = tgt + d * np.array([-math.cos(e), math.sin(e), 0.0])
    fov = math.degrees(2 * math.atan(H * k / 2 / d))
    return eye, tgt, fov


def coverage(V, T, eye, tgt, W, H, fov):
    e, r, u, f, F = raster.camera(eye, tgt, W, H, fov)
    rel = V - e
    cz = rel @ f
    sx = W / 2 + (rel @ r) / cz * F
    sy = H / 2 - (rel @ u) / cz * F
    zb, tri, _ = raster._raster(sx[T], sy[T], cz[T], W, H, False)
    return tri >= 0


def overlay(mod, view, out):
    ref = mod.REFS[view]
    img, mask = ref_image(mod, ref)
    H, W = mask.shape
    k = ref["length"] / (ref["rump_px"] - ref["nose_px"])
    # a REFS entry's `build` passes the module's build() more arguments: the
    # eagle's perched side view with its wings folded, its top view in flight
    V, T, C = mod.build(0, head_turn=0.0, **ref.get("build", {}))
    V = V / getattr(mod, "SCALE", 1.0)  # REFS are in the traced size; SCALE only sets the size in game
    eye, tgt, fov = view_camera(view, ref, W, H, k)
    mine = coverage(V, T, eye, tgt, W, H, fov)
    pic = raster.render(raster.flat(V, T, C), eye, tgt, W, H, fov=fov, ss=2, ground=(view == "side"))
    iou = (mine & mask).sum() / max((mine | mask).sum(), 1)
    a = img.copy()
    a[mine ^ nd.binary_erosion(mine)] = (0, 230, 255)
    b = pic.copy()
    b[mask ^ nd.binary_erosion(mask)] = (255, 40, 40)
    both = np.concatenate([a, b], 1)
    scale = max(1, 900 // H)
    Image.fromarray(both).resize((both.shape[1] * scale, H * scale), Image.NEAREST).save(out)
    print(f"{view}: IoU {iou:.3f} ({k * 100:.2f} cm a pixel) -> {out}")
    return iou


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("animal")
    ap.add_argument("--view", choices=("side", "top"))
    ap.add_argument("--out", help="PNG path; default shots/faceted/ANIMAL/overlay_VIEW.png")
    a = ap.parse_args()
    mod = load(a.animal)
    views = [a.view] if a.view else list(mod.REFS)
    for v in views:
        out = a.out or os.path.join(HERE, "..", "..", "shots", "faceted", mod.NAME, f"overlay_{v}.png")
        os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
        overlay(mod, v, out)


if __name__ == "__main__":
    main()
