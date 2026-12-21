"""Cut an animal's outline out of a reference picture and print it in metres.

    python -I tools/faceted/trace_ref.py IMAGE --view side [--crop x0,y0,x1,y1]
        [--floor-cut Y] [--nose PX --rump PX --ground PX --length M --nose-z Z]
        [--mid PX] [--edge top|bottom] [--step 10] [--out PREFIX]

Writes PREFIX_mask.png (look at it: the outline must be the animal alone, with
no shadow or floor) and prints:
  - the bounding box and guesses for the landmarks (check them on the mask);
  - side view: for every column, the runs of animal from top to bottom, as
    (top, bottom) heights in metres at that z, and for every row in the lower
    half, the runs along z (the legs);
  - top view: for every column, the half-width in metres at that z. When the
    cast shadow joins one side of the body (it did on both elk sheets), use
    --edge with the clean side: half-widths are then measured from that edge
    to the midline, which defaults to the row of the nose tip.
Pixel coordinates are relative to the crop. Without --length the table is in
pixels. A sheet with several views: crop each panel.
"""
import argparse
import os

import numpy as np
from PIL import Image
from scipy import ndimage as nd


def segment(path, crop=None, floor_cut=None, bg="corner"):
    """Mask of the animal: saturated or far from the backdrop colour, the
    largest piece, holes filled. floor_cut: rows below it keep only columns
    the animal holds just above it (drops a cast shadow joined to the hooves).
    bg "rows": the backdrop blends from the crop's top rows to its bottom rows,
    for a top view on a gradient (the corner colour takes half the panel in)."""
    img = Image.open(path).convert("RGB")
    if crop:
        img = img.crop(tuple(crop))
    im = np.asarray(img).astype(float) / 255
    s = np.asarray(img.convert("HSV")).astype(float)[..., 1] / 255
    H, W, _ = im.shape
    # Backdrop colour from the top-left corner. Smarter estimates (row medians,
    # a blurred backdrop) filled the gaps between the legs on the user's sheets; the
    # floor under the hooves is handled by --floor-cut instead.
    if bg == "edges":
        # A quadratic in x and y fitted to an 8 px band round the crop: for a
        # backdrop that lightens toward the floor and the middle (the deer
        # sheet), where the corner colour takes the floor in with the animal.
        yy, xx = np.mgrid[0:H, 0:W] / np.array([H, W])[:, None, None]
        A = np.stack([np.ones_like(xx), xx, yy, xx * yy, xx ** 2, yy ** 2], -1)
        band = np.zeros((H, W), bool)
        band[:8], band[-8:], band[:, :8], band[:, -8:] = True, True, True, True
        coef, *_ = np.linalg.lstsq(A[band], im[band], rcond=None)
        back = A @ coef
        m = (s > 0.25) | (np.linalg.norm(im - back, axis=2) > 0.10)
    elif bg == "fit":
        # A cubic in x and y fitted to the backdrop, refitted six times
        # leaving out what stands off it: for a sheet whose white patches are
        # near the backdrop's colour (the pronghorn), where a fit to the
        # crop's edges takes the floor in or loses the belly.
        yy, xx = np.mgrid[0:H, 0:W] / np.array([H, W])[:, None, None]
        A = np.stack([np.ones_like(xx), xx, yy, xx * yy, xx ** 2, yy ** 2, xx ** 2 * yy, xx * yy ** 2, xx ** 3,
                      yy ** 3], -1)
        use = np.ones((H, W), bool)
        for _ in range(6):
            coef, *_ = np.linalg.lstsq(A[use], im[use], rcond=None)
            d = np.linalg.norm(im - A @ coef, axis=2)
            use = d < max(0.05, np.percentile(d[use], 60) * 2)
        m = d > 0.07
    elif bg == "sat":
        # Saturation alone: for a grey backdrop with a radial gradient and a
        # grey cast shadow round a saturated animal (the protoceratops, whose
        # lit middle the other cuts took in between the legs).
        m = s > 0.24
    elif bg == "rows":
        t = np.linspace(0, 1, H)[:, None, None]
        back = np.median(im[:6], 0)[None] * (1 - t) + np.median(im[-6:], 0)[None] * t
        m = (s > 0.25) | (np.linalg.norm(im - back, axis=2) > 0.18)
    else:
        back = np.median(im[:20, :20].reshape(-1, 3), 0)
        m = (s > 0.22) | (np.linalg.norm(im - back, axis=2) > 0.25)
    m = nd.binary_opening(m, iterations=1)
    lab, n = nd.label(m)
    if n == 0:
        raise SystemExit("nothing found: the animal may be too close to the backdrop colour")
    m = lab == (np.argmax(nd.sum(m, lab, range(1, n + 1))) + 1)
    if floor_cut is not None:
        # Before filling holes: a shadow joining two hooves otherwise closes
        # the gap between the legs and it fills in.
        keep = nd.binary_dilation(m[floor_cut - 6], iterations=3)
        m[floor_cut:] &= keep
        lab, n = nd.label(m)
        m = lab == (np.argmax(nd.sum(m, lab, range(1, n + 1))) + 1)
    m = nd.binary_closing(m, iterations=2)
    m = nd.binary_fill_holes(m)
    return m


def runs(line):
    idx = np.nonzero(line)[0]
    if len(idx) == 0:
        return []
    parts = np.split(idx, np.nonzero(np.diff(idx) > 1)[0] + 1)
    return [(int(p[0]), int(p[-1])) for p in parts]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("image")
    ap.add_argument("--view", choices=("side", "top"), default="side")
    ap.add_argument("--crop", type=lambda s: [int(v) for v in s.split(",")])
    ap.add_argument("--floor-cut", type=int)
    ap.add_argument("--nose", type=float)
    ap.add_argument("--rump", type=float)
    ap.add_argument("--ground", type=float)
    ap.add_argument("--mid", type=float, help="top view: the row of the midline")
    ap.add_argument("--edge", choices=("top", "bottom"), help="top view: measure from this edge to the midline")
    ap.add_argument("--length", type=float, help="nose to rump in metres")
    ap.add_argument("--nose-z", type=float, default=None, help="z of the nose tip (default -length*0.62)")
    ap.add_argument("--step", type=int, default=10)
    ap.add_argument("--bg", choices=("corner", "rows", "edges", "fit", "sat"), default="corner",
                    help="rows: backdrop blended top to bottom (a top view on a gradient); edges: a smooth fit to the crop's border (a lit floor)")
    ap.add_argument("--out")
    a = ap.parse_args()

    m = segment(a.image, a.crop, a.floor_cut, a.bg)
    out = a.out or os.path.splitext(a.image)[0] + f"_{a.view}"
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    Image.fromarray((m * 255).astype(np.uint8)).save(out + "_mask.png")
    ys, xs = np.nonzero(m)
    top, bottom, left, right = ys.min(), ys.max(), xs.min(), xs.max()
    print(f"mask {m.shape[1]}x{m.shape[0]} -> {out}_mask.png; box x {left}..{right}, y {top}..{bottom}")

    nose = a.nose if a.nose is not None else left
    if a.view == "side":
        ground = a.ground if a.ground is not None else bottom
        band = range(int(ground - 0.75 * (ground - top)), int(ground - 0.5 * (ground - top)))
        rump_guess = max(max(x for _, x in runs(m[y])) for y in band if runs(m[y]))
        print(f"guesses (check on the mask): nose x {left}, ground y {bottom}, back of the rump x {rump_guess}")
        rump = a.rump if a.rump is not None else rump_guess
    else:
        cen = [(r0 + r1) / 2 for x in range(left, right) for r0, r1 in runs(m[:, x])[:1]]
        mid_guess = float(np.median(cen))
        def tip_row(x):
            r = runs(m[:, x])
            return (r[0][0] + r[0][1]) / 2 if r else mid_guess
        nose_row, tail_row = tip_row(min(left + 3, right)), tip_row(max(right - 3, left))
        if a.edge:
            # the median is pulled toward a shadow on the other side; the nose
            # and tail tips are on the midline unless the head is turned
            mid_guess = (nose_row + tail_row) / 2
        print(f"guesses (check on the mask): nose x {left}, rump x {right}, midline y {mid_guess:.0f} "
              f"(rows of the nose tip {nose_row:.0f}, tail tip {tail_row:.0f})")
        rump = a.rump if a.rump is not None else right
        mid = a.mid if a.mid is not None else mid_guess

    if a.length:
        k = a.length / (rump - nose)
        nz = a.nose_z if a.nose_z is not None else -a.length * 0.62
        Z = lambda px: nz + (px - nose) * k
        if a.view == "side":
            Y = lambda py: (ground - py) * k
        unit = "m"
        print(f"{k * 100:.3f} cm a pixel; z = {nz:.2f} at the nose")
    else:
        Z = lambda px: px
        Y = lambda py: py
        unit = "px"

    if a.view == "side":
        print(f"\ncolumns ({unit}): z: (top, bottom) runs from the top down")
        for x in range(left, right + 1, a.step):
            r = runs(m[:, x])
            print(f"  {Z(x):7.2f}: " + "  ".join(f"({Y(t):.2f}, {Y(b):.2f})" for t, b in r))
        print(f"\nrows below the middle ({unit}): y: [front, back] runs along z (the legs)")
        for y in range(int((top + ground) / 2), int(ground) + 1, max(4, a.step // 2)):
            r = runs(m[y])
            print(f"  {Y(y):6.2f}: " + "  ".join(f"[{Z(p):.2f}, {Z(q):.2f}]" for p, q in r))
    else:
        print(f"\ncolumns ({unit}): z: " + (f"half-width from the {a.edge} edge" if a.edge else "half-width (and centre offset) of each run"))
        kk = (a.length / (rump - nose)) if a.length else 1.0
        for x in range(left, right + 1, a.step):
            r = runs(m[:, x])
            if a.edge and r:
                e = (mid - r[0][0]) if a.edge == "top" else (r[-1][1] - mid)
                print(f"  {Z(x):7.2f}: {e * kk:.3f}")
                continue
            print(f"  {Z(x):7.2f}: " + "  ".join(f"{(q - p) / 2 * kk:.3f} (at {((p + q) / 2 - mid) * kk:+.3f})" for p, q in r))


if __name__ == "__main__":
    main()
