"""Colour a finished mesh file's triangles from a reference sheet.

    python -I tools/faceted/project.py MESH.json SHEET.json OUT.json [--check DIR]

SHEET.json names the picture and, per panel, its crop and how the model's
metres map to the crop's pixels (all of the user's panels so far share one scale):

  {"image": "refs/cow_sheet.jpg", "scale": 288,
   "side":  {"crop": [x0,y0,x1,y1], "nose": px, "ground": py},  # viewed from -x, nose left
   "front": {"crop": [...], "mid": px, "ground": py},            # viewed from -z
   "top":   {"crop": [...], "nose": px, "mid": py},              # from above, nose left, -x down
   "keep_below": 0.35, "buff": [r, g, b]}

Each triangle takes its colour from the panel that sees it best, scored by
max(0, n . view)^2; blending panels turned patch edges grey. A panel counts
only where the face is the nearest thing at that pixel (a z-buffer of
triangle ids drawn per view), so the near legs never paint the flank behind
them. The right side (+x) samples the side panel at the same z and y, a mirror
of the left. Pixels are taken from the panel's mask shrunk by 2 px, and the
median over the face's visible pixels drops the thin outline strokes. Faces
no panel sees well (weight under keep_below: undersides, the rear) keep
their colour, except leg faces turned in toward the midline, which take
`buff` (the sheet's clean leg colour), not the shadow between the legs, and so
do body and neck faces turned down (the painting's shadow under the barrel)
unless they are darker than `dark` (a black patch).

--add F splits edges a patch edge on the sheet crosses, adding F times the
level's triangles (the user gave the cow 20% more to round its patches). The
split edge's new vertex goes where the colour changes along the edge, on the
face's plane, so the patch outline follows the sheet and the shape doesn't
change. Each split turns the edge's two faces into four. The longest, most
contrasting crossings go first, in rounds, so a boundary is refined along its
length before any one stretch of it is.

"tones" (a list of rgb) pulls every unsaturated face toward the tone nearest
its brightness, keeping `tone_keep` (0.25) of the difference: the cow's
painted shading baked into the samples read as dusty grey in the game's own
light. "tone_bias" scales each tone's brightness for that choice (below 1
lets a tone take more of the mid greys).

--check DIR writes each panel with the model's outline over it, to check the
mapping before trusting the colours.
"""
import argparse
import json
import os
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as nd

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from trace_ref import segment  # noqa: E402

VIEW = {"side": np.array([-1.0, 0, 0]), "front": np.array([0, 0, -1.0]), "top": np.array([0, 1.0, 0])}


def to_px(P, name, p, s):
    """Model points to the panel's crop pixels, and a depth (smaller is nearer)."""
    x, y, z = P[:, 0], P[:, 1], P[:, 2]
    if name == "side":
        return np.column_stack([p["nose"] + (z - p["z_nose"]) * s, p["ground"] - y * s]), x
    if name == "side_r":  # the right side, mirrored onto the left's picture
        return np.column_stack([p["nose"] + (z - p["z_nose"]) * s, p["ground"] - y * s]), -x
    if name == "front":
        return np.column_stack([p["mid"] - x * s, p["ground"] - y * s]), z
    return np.column_stack([p["nose"] + (z - p["z_nose"]) * s, p["mid"] - x * s]), -y


def id_buffer(XY, depth, T, size, faces):
    """Triangle ids per pixel, nearest drawn last (painter's order)."""
    im = Image.new("I", size, -1)
    dr = ImageDraw.Draw(im)
    d = depth[T].mean(1)
    for f in sorted(faces, key=lambda f: -d[f]):
        dr.polygon([tuple(XY[i]) for i in T[f]], fill=int(f))
    return np.asarray(im)


def level_arrays(level):
    """One level's parts as global arrays: vertices, weights, triangles, the
    part of each triangle and of each vertex, colours."""
    V, W, T, fp, vp, C, n0 = [], [], [], [], [], [], 0
    for b, part in level.items():
        v = np.array(part["v"], float).reshape(-1, 3)
        V.append(v)
        W += list(part["w"])
        T.append(np.array(part["t"]).reshape(-1, 3) + n0)
        fp += [b] * (len(part["t"]) // 3)
        vp += [b] * len(v)
        C += list(part["c"])
        n0 += len(v)
    return np.vstack(V), np.array(W, float), np.vstack(T), fp, vp, C


def write_level(level, V, W, T, fp, vp, C):
    for b in list(level):
        vi = [i for i, p in enumerate(vp) if p == b]
        m = {g: k for k, g in enumerate(vi)}
        fi = [f for f, p in enumerate(fp) if p == b]
        level[b] = {"v": [round(float(x), 4) for x in V[vi].ravel()], "w": [round(float(W[i]), 3) for i in vi],
                    "t": [m[int(i)] for f in fi for i in T[f]], "c": [int(C[f]) for f in fi]}


def normals(V, T):
    N = np.cross(V[T[:, 1]] - V[T[:, 0]], V[T[:, 2]] - V[T[:, 0]])
    return N / np.maximum(np.linalg.norm(N, axis=1, keepdims=True), 1e-12)


def view_list(panels):
    for name in panels:
        for vname in (("side", "side_r") if name == "side" else (name,)):
            yield name, vname, (VIEW["side"] * (-1 if vname == "side_r" else 1)) if name == "side" else VIEW[name]


def split_edges(V, W, T, fp, vp, C, panels, s, want):
    """Split up to `want` edges where the sheet's colour changes along them."""
    done = 0
    while done < want:
        N = normals(V, T)
        z_nose = V[:, 2].min()
        cands = []
        edges = {}
        for f, t in enumerate(T):
            for k in range(3):
                a, b = int(t[k]), int(t[(k + 1) % 3])
                edges.setdefault((min(a, b), max(a, b)), []).append(f)
        bufs = []
        for name, vname, vdir in view_list(panels):
            p, pic, mask, lum = panels[name]
            p["z_nose"] = z_nose
            w = np.maximum(0, -(N @ vdir)) ** 2
            XY, depth = to_px(V, vname, p, s)
            ids = id_buffer(XY, depth, T, (pic.shape[1], pic.shape[0]), np.where(w > 0.02)[0])
            bufs.append((w, ids, mask, lum, vname, p))
        ts = np.linspace(0.05, 0.95, 13)
        for (a, b), fs in edges.items():
            if len(fs) != 2 or fp[fs[0]] != fp[fs[1]]:
                continue  # an open seam or a part's edge: leave it whole
            w, ids, mask, lum, vname, p = max(bufs, key=lambda B: B[0][fs[0]] + B[0][fs[1]])
            if w[fs[0]] + w[fs[1]] < 0.5:
                continue
            P = V[a] + ts[:, None] * (V[b] - V[a])
            XY, _ = to_px(P, vname, p, s)
            xi, yi = np.round(XY[:, 0]).astype(int), np.round(XY[:, 1]).astype(int)
            ok = (xi >= 0) & (yi >= 0) & (xi < lum.shape[1]) & (yi < lum.shape[0])
            ok[ok] &= np.isin(ids[yi[ok], xi[ok]], fs) & mask[yi[ok], xi[ok]]
            if ok.sum() < 6:
                continue
            L, tt = lum[yi[ok], xi[ok]], ts[ok]
            if L.max() - L.min() < 70:
                continue
            k = int(np.argmax(np.abs(np.diff(L))))
            t = (tt[k] + tt[k + 1]) / 2
            if 0.15 <= t <= 0.85:
                cands.append(((L.max() - L.min()) * np.linalg.norm(V[b] - V[a]), a, b, t, fs))
        if not cands:
            break
        cands.sort(key=lambda c: -c[0])
        used = set()
        per_round = max(8, (want - done) // 3)
        newT, newF = [list(t) for t in T], []
        for _, a, b, t, fs in cands:
            if done >= want or len(newF) >= per_round:
                break
            if used & set(fs):
                continue
            used |= set(fs)
            m = len(V)
            V = np.vstack([V, V[a] + t * (V[b] - V[a])])
            W = np.append(W, W[a] + t * (W[b] - W[a]))
            vp.append(vp[a])
            for f in fs:
                tri = newT[f]
                i = tri.index(a)
                j = tri.index(b)
                o = 3 - i - j
                # keep the winding: the edge runs tri[x] -> tri[x+1]
                if (i + 1) % 3 == j:
                    newT[f] = [a, m, tri[o]]
                    newF.append(([m, b, tri[o]], f))
                else:
                    newT[f] = [b, m, tri[o]]
                    newF.append(([m, a, tri[o]], f))
            done += 1
        for tri, f in newF:
            newT.append(tri)
            fp.append(fp[f])
            C.append(C[f])
        T = np.array(newT)
    return V, W, T, done


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mesh")
    ap.add_argument("sheet")
    ap.add_argument("out")
    ap.add_argument("--check")
    ap.add_argument("--level", default="near,far")
    ap.add_argument("--add", type=float, default=0.0, help="split edges for this share more triangles")
    a = ap.parse_args()
    d = json.load(open(a.mesh, encoding="utf-8"))
    cfg = json.load(open(a.sheet, encoding="utf-8"))
    root = os.path.dirname(os.path.abspath(a.sheet))
    img = os.path.join(root, cfg["image"]) if not os.path.isabs(cfg["image"]) else cfg["image"]
    s = cfg["scale"]
    pal = np.array([c[:3] for c in d["colours"]], float)
    panels = {}
    for name in ("side", "front", "top"):
        if name not in cfg:
            continue
        p = dict(cfg[name])
        pic = np.asarray(Image.open(img).convert("RGB").crop(tuple(p["crop"]))).astype(float)
        mask = segment(img, p["crop"], p.get("floor_cut"), p.get("bg", "corner"))
        lum = nd.gaussian_filter(pic.mean(2), 1.5)
        panels[name] = (p, pic, nd.binary_erosion(mask, iterations=2), lum)
    newcols = []
    for level in a.level.split(","):
        V, W, T, fp, vp, C = level_arrays(d[level])
        if a.add:
            n_before = len(T)
            V, W, T, n = split_edges(V, W, T, fp, vp, C, panels, s, int(a.add * len(T) / 2))
            print(f"{level}: split {n} edges, {n_before} -> {len(T)} triangles")
            write_level(d[level], V, W, T, fp, vp, C)
        owner = [(b, k) for b in d[level] for k in range(len(d[level][b]["c"]))]
        V, W, T, fp, vp, C = level_arrays(d[level])
        N = normals(V, T)
        z_nose = V[:, 2].min()
        acc = np.zeros((len(T), 3))
        best = np.zeros(len(T))
        for name, (p, pic, mask, _) in panels.items():
            p["z_nose"] = z_nose
            views = [("side", VIEW["side"]), ("side_r", VIEW["side"] * -1)] if name == "side" else [(name, VIEW[name])]
            for vname, vdir in views:
                w = np.maximum(0, -(N @ vdir)) ** 2  # vdir points from the camera into the scene
                faces = np.where(w > 0.02)[0]
                XY, depth = to_px(V, vname, p, s)
                ids = id_buffer(XY, depth, T, (pic.shape[1], pic.shape[0]), faces)
                ys, xs = np.nonzero((ids >= 0) & mask)
                fid = ids[ys, xs]
                order = np.argsort(fid)
                fid, ys, xs = fid[order], ys[order], xs[order]
                starts = np.searchsorted(fid, faces)
                ends = np.searchsorted(fid, faces, side="right")
                for f, s0, e0 in zip(faces, starts, ends):
                    # the view that sees the face best gives its colour alone:
                    # blending views turned the cow's patch edges grey
                    if e0 - s0 >= 3 and w[f] > best[f]:
                        acc[f] = np.median(pic[ys[s0:e0], xs[s0:e0]], axis=0)
                        best[f] = w[f]
                if a.check and level == "near" and vname != "side_r":
                    o = pic * 0.6
                    sil = ids >= 0
                    edge = sil ^ np.roll(sil, 1, 0) | sil ^ np.roll(sil, 1, 1)
                    o[edge] = [255, 220, 0]
                    os.makedirs(a.check, exist_ok=True)
                    Image.fromarray(o.astype(np.uint8)).save(os.path.join(a.check, f"proj_{name}.png"))
        cols = np.array([pal[d[level][b]["c"][k]] for b, k in owner])
        seen = best >= cfg.get("keep_below", 0.35)
        cols[seen] = acc[seen]
        # the painting shades the barrel's underside: a face turned down takes
        # the clean buff unless it sits in a dark patch
        down = (N[:, 1] < -0.3) & np.array([b in ("body", "neck") for b, _ in owner]) & (cols.mean(1) > cfg.get("dark", 75))
        if "buff" in cfg:
            cols[down] = cfg["buff"]
        legs = np.array([b.startswith("leg_") for b, _ in owner])
        inward = legs & (N[:, 0] * V[T].mean(1)[:, 0] < -0.3 * np.abs(V[T].mean(1)[:, 0]))
        if "buff" in cfg:
            cols[inward & ~seen] = cfg["buff"]
        if "tones" in cfg:
            # the painting's own light and shade, baked into the samples, made
            # the cow's white read dusty grey under the game's light: pull each
            # unsaturated face toward its nearest tone, keeping some variation
            tones = np.array(cfg["tones"], float)
            mx, mn = cols.max(1), cols.min(1)
            grey = (mx - mn) / np.maximum(mx, 1) < cfg.get("tone_sat", 0.18)  # horns, nose and udder stay
            L = cols.mean(1)
            near = np.argmin(np.abs(L[:, None] - tones.mean(1)[None, :] * np.array(cfg.get("tone_bias", [1.0] * len(tones)))), axis=1)
            keep = cfg.get("tone_keep", 0.25)
            cols[grey] = tones[near[grey]] + keep * (cols[grey] - tones[near[grey]])
        print(f"{level}: {seen.sum()} of {len(T)} faces coloured from the sheet, {(inward & ~seen).sum()} inner leg faces buff")
        newcols.append((level, owner, cols))
    # one palette, as export.py: dark accents exact, k-means on the rest
    from scipy.cluster.vq import kmeans2
    allc = np.vstack([c for _, _, c in newcols])
    k = min(cfg.get("colours", 128), len(np.unique(np.round(allc), axis=0)))
    rng = np.random.default_rng(1)
    cp, lab = kmeans2(allc, allc[rng.choice(len(allc), k, replace=False)], iter=40, minit="matrix", seed=1)
    keys, inv = np.unique(np.round(np.clip(cp, 0, 255)).astype(int), axis=0, return_inverse=True)
    lab = inv.ravel()[lab]
    d["colours"] = keys.tolist()
    at = 0
    for level, owner, cols in newcols:
        for (b, k_), c in zip(owner, lab[at:at + len(owner)]):
            d[level][b]["c"][k_] = int(c)
        at += len(owner)
    print(f"{len(keys)} colours")
    d["_generated_by"] = (d.get("_generated_by", "") + f" | tools/faceted/project.py {os.path.basename(a.sheet)}").lstrip(" |")
    with open(a.out, "w", encoding="utf-8", newline="") as f:
        json.dump(d, f, separators=(",", ":"))
        f.write("\n")
    print("wrote", a.out)


if __name__ == "__main__":
    main()
