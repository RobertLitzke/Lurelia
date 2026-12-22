"""The raptors' head (utahraptor, velociraptor, compsognathus), placed point by point
from the utahraptor sheet (2026-12-22; the first ones looked like a bullet with
an eye on it).

refs/utahraptor_sheet.jpg in pixels: x out from the front panel's midline (column 685),
y up from row 270 of the side panel, z back from the snout's tip (column 1374). What
makes it a raptor: a brow ridge standing out over an eye sunk in a dark socket, the
hollow in the cheek ahead of it, a snout narrower than the jaw behind it, nostrils on
a blunt end, and a gape with a row of teeth. The teeth and the dark between them are
one zigzag strip, so they cost nothing beyond the strip.
"""
import numpy as np

from _sculpt import eye, mesh
from kit import mix, rgb
from tidy import qem

P = dict(
    # down the midline: crown to snout, then the lower jaw back to the throat
    nape=(0, 57, 200), crown=(0, 74, 140), fore=(0, 66, 100), nasal=(0, 54, 64), snout=(0, 38, 26), tip=(0, 20, 5), lip=(0, -15, 1),
    jaw_t=(0, -24, 8), jaw_f=(0, -36, 14), jaw_b=(0, -42, 32), jaw_m=(0, -37, 90), throat=(0, -44, 150), nape_b=(0, -48, 200),
    # the snout's side
    nos_t=(12, 30, 15), nos_f=(13, 8, 5), nos_b=(17, 12, 24), sn_s=(17, 38, 44), sn_l=(20, -16, 14),
    na_s=(17, 50, 70), lip_a=(25, -14, 44), lip_b=(31, -8, 82), lip_c=(42, 1, 122), lip_d=(53, 6, 176),
    # the hollow ahead of the eye: its rim, sunk in the middle
    f_t=(22, 40, 78), f_b=(28, 6, 70), f_f=(20, 20, 46), f_r=(33, 20, 98), f_c=(18, 23, 74),
    # brow ridge and eye socket
    br_f=(23, 50, 88), br_m=(43, 70, 112), br_r=(53, 63, 144), e_f=(30, 42, 98), e_t=(40, 57, 114), e_r=(49, 48, 138), e_b=(43, 27, 122),
    po=(54, 34, 152), ck=(47, 16, 128), tem=(50, 58, 174),
    # the lower jaw
    j_a=(18, -26, 18), j_b=(24, -22, 46), j_c=(30, -15, 82), j_d=(41, -5, 122), jl_f=(15, -40, 30), jl_m=(27, -34, 80), jl_b=(41, -34, 130),
    jang=(50, -22, 172),
    bk_t=(27, 52, 200), bk_m=(40, 22, 202), bk_l=(35, -30, 200),
)
F = [
    ("CREST", "nape", "crown", "tem", "bk_t"), ("CREST", "crown", "br_r", "tem"), ("CREST", "crown", "fore", "br_m", "br_r"),
    ("SNOUT", "fore", "br_f", "br_m"), ("SNOUT", "fore", "nasal", "na_s", "br_f"), ("SNOUT", "nasal", "snout", "sn_s", "na_s"),
    ("TIP", "snout", "tip", "nos_t"), ("TIP", "snout", "nos_t", "nos_b", "sn_s"), ("NOSTRIL", "nos_t", "nos_f", "nos_b"),
    ("TIP", "tip", "nos_f", "nos_t"), ("TIP", "tip", "lip", "sn_l", "nos_f"), ("TIP", "nos_f", "sn_l", "nos_b"),
    ("SIDE", "nos_b", "sn_l", "lip_a", "f_f"), ("SIDE", "sn_s", "nos_b", "f_f"), ("SIDE", "na_s", "sn_s", "f_f", "f_t"),
    ("SIDE", "f_f", "lip_a", "f_b"), ("SIDE", "lip_a", "lip_b", "f_b"), ("SIDE", "f_b", "lip_b", "f_r"), ("SIDE", "lip_b", "lip_c", "ck", "f_r"),
    ("HOLLOW", "f_t", "f_f", "f_c"), ("HOLLOW", "f_f", "f_b", "f_c"), ("HOLLOW", "f_b", "f_r", "f_c"), ("HOLLOW", "f_r", "f_t", "f_c"),
    ("SIDE", "br_f", "na_s", "f_t"), ("SIDE", "br_f", "f_t", "f_r", "e_f"),
    ("SOCKET", "br_f", "e_f", "e_t", "br_m"), ("SOCKET", "br_m", "e_t", "e_r", "br_r"), ("SOCKET", "e_f", "f_r", "ck", "e_b"),
    ("SOCKET", "e_b", "ck", "po", "e_r"), ("SIDE", "br_r", "e_r", "po", "tem"),
    ("SIDE", "ck", "lip_c", "lip_d", "po"), ("SIDE", "tem", "po", "bk_m", "bk_t"), ("SIDE", "po", "lip_d", "bk_m"),
    ("JAW", "jaw_t", "j_a", "jl_f", "jaw_f"), ("JAW", "jaw_f", "jl_f", "jaw_b"), ("JAW", "j_a", "j_b", "jl_f"), ("JAW", "j_b", "j_c", "jl_m", "jl_f"),
    ("JAW", "j_c", "j_d", "jl_b", "jl_m"), ("JAW", "j_d", "lip_d", "jang", "jl_b"), ("THROAT", "jaw_b", "jl_f", "jl_m", "jaw_m"),
    ("THROAT", "jaw_m", "jl_m", "jl_b", "throat"), ("THROAT", "throat", "jl_b", "jang", "bk_l", "nape_b"), ("JAW", "lip_d", "bk_m", "bk_l", "jang"),
]
UPPER = ("lip", "sn_l", "lip_a", "lip_b", "lip_c", "lip_d")
LOWER = ("jaw_t", "j_a", "j_b", "j_c", "j_d", "lip_d")
EYE_RIM = ("e_f", "e_t", "e_r", "e_b")


def shaped(x=1.0, y=1.0, z=1.0, snout=1.0, thin=1.0, eyes=1.0, move=None):
    """The head stretched: snout longer ahead of the eye, thin its height and width there, eyes the socket's size."""
    out, ec = {}, np.mean([P[n] for n in EYE_RIM], axis=0)
    for n, p in P.items():
        q = np.array(p, float)
        if n in EYE_RIM:
            q = ec + (q - ec) * eyes
        ahead = np.clip((90 - q[2]) / 90, 0, 1)
        q[2] -= (90 * (snout - 1)) * ahead
        k = 1 + (thin - 1) * ahead
        q = np.array([q[0] * k * x, ((q[1] + 8) * k - 8) * y, q[2] * z])
        out[n] = tuple(q + (np.array(move[n], float) if move and n in move else 0))
    return out


def colours(face, crest, cream, mask, tip, mouth, iris, **over):
    ink = rgb(30, 18, 15)
    out = dict(CREST=crest, SNOUT=face, TIP=tip, NOSTRIL=ink, SIDE=mix(face, mask, 0.18), HOLLOW=mix(face, mask, 0.75), SOCKET=mix(mask, ink, 0.45),
               JAW=cream, THROAT=mix(cream, tip, 0.4), LID=ink, IRIS=iris, PUPIL=rgb(12, 9, 8), TOOTH=rgb(240, 234, 214), MOUTH=mouth)
    out.update(over)
    return out


def _through(faces, a, b, mid, pts):
    """Put the points `mid` into the skin face whose edge runs a to b, fanned from the corner farthest from it."""
    if not mid:
        return
    for k, (col, *f) in enumerate(faces):
        if col in ("TOOTH", "MOUTH") or a not in f or b not in f:
            continue
        i, n = f.index(a), len(f)
        if f[(i + 1) % n] == b:
            ring = [a, *mid, b]
        elif f[(i - 1) % n] == b:
            ring = [b, *mid[::-1], a]
        else:
            continue
        i = f.index(ring[-1])
        rest = [f[(i + q) % n] for q in range(1, n - 1)]
        edge = (np.array(pts[a], float) + np.array(pts[b], float)) / 2
        far = max(range(len(rest)), key=lambda q: np.linalg.norm(np.array(pts[rest[q]], float) - edge))
        faces[k] = (col, *rest[far:], *ring, *rest[:far])
        return
    raise SystemExit(f"raptor: no face on the lip {a}-{b}")


def head(m, level, points, cols, nose, scale, axis=(0.0, 0.0, 1.0), teeth=(2, 2, 2, 1, 0), iris=(0.60, 0.26), cap=None):
    """nose: where (0, 0, 0) of the pixels goes; axis: which way the head runs back from it.
    teeth: how many each side in each stretch of the lip, front to back. iris: its and the pupil's share
    of the socket. cap: the most triangles, (near, far); the eyes and the mouth's line keep theirs."""
    pts, faces = dict(points), list(F)
    if level:
        teeth = (0,) * 5
        faces = [f for f in faces if f[0] != "HOLLOW"] + [("HOLLOW", "f_t", "f_f", "f_b", "f_r")]
    eye(pts, faces, EYE_RIM, ("LID", "IRIS", "PUPIL"), at=(0.05, 0.12), iris=iris[0], pupil=iris[1], level=level)
    for q, n in enumerate(teeth):  # the gape: white triangles hanging from the upper lip, dark ones standing between
        a, b, c, d = UPPER[q], UPPER[q + 1], LOWER[q], LOWER[q + 1]
        A, B, D0, D1 = (np.array(pts[k], float) for k in (a, b, c, d))
        if n == 0:
            faces.append(("MOUTH", a, b, d, c) if b != d else ("MOUTH", a, b, c))
            continue
        up, lo = [a], []
        for i in range(1, n):
            pts[f"u{q}{i}"] = tuple(A + (B - A) * i / n)
            up.append(f"u{q}{i}")
        up.append(b)
        for i in range(n):
            pts[f"t{q}{i}"] = tuple(D0 + (D1 - D0) * (i + 0.5) / n)
            lo.append(f"t{q}{i}")
        for i in range(n):
            faces.append(("TOOTH", up[i], up[i + 1], lo[i]))
            if i:
                faces.append(("MOUTH", up[i], lo[i - 1], lo[i]))
        faces += [("MOUTH", a, lo[0], c), ("MOUTH", b, d, lo[-1])]
        # the lips run through the teeth's points: the faces above and below take them too
        _through(faces, a, b, up[1:-1], pts)
        _through(faces, c, d, lo, pts)
    nose, ax = np.array(nose, float), np.array(axis, float)
    ax = ax / np.linalg.norm(ax)
    up = np.array([0.0, ax[2], -ax[1]])

    def place(q):
        q = np.asarray(q, float) * scale
        return nose + np.outer(q[:, 0], (1.0, 0, 0)) + np.outer(q[:, 1], up) + np.outer(q[:, 2], ax)

    faces.append(faces.pop(next(i for i, f in enumerate(faces) if f[0] == "THROAT")))
    V, T, C = mesh(pts, [(cols[f[0]], *f[1:]) for f in faces], place)
    if cap and len(T) > cap[level]:
        V, T, C = _trim(V, np.array(T), C, cap[level], place([p for n, p in pts.items() if n[0] in "tu" and n[1:].isdigit() or n in KEEP or n[0] == "i"]))
    m.add(V, T, C)
    return place


KEEP = ("lip", "tip", "nape", "nape_b", "crown", "snout", "bk_t", "bk_m", "bk_l", *UPPER, *LOWER, *EYE_RIM, "br_m", "br_r", "nos_t", "nos_f", "nos_b")


def _trim(V, T, C, target, keep):
    """Collapse the flattest edges down to `target` triangles, the same on both sides, leaving the points in `keep`."""
    V = np.asarray(V, float)
    side = lambda q: np.abs(q) * np.array([1.0, 0, 0]) + q * np.array([0, 1.0, 1.0])  # noqa: E731
    locked = {i for i, v in enumerate(V) if min(np.linalg.norm(keep - side(v), axis=1)) < 1e-6 or abs(v[0]) < 1e-6}
    half = [i for i, t in enumerate(T) if V[t][:, 0].mean() >= 0]
    V2, T2, _, C2 = qem(V, T[half], None, [C[i] for i in half], target // 2, locked)
    flip = {}
    pts = {tuple(np.round(v, 6)): i for i, v in enumerate(V)}
    for i, v in enumerate(V):
        flip[i] = pts[tuple(np.round(v * np.array([-1.0, 1, 1]), 6) + 0.0)]
    T3 = [tuple(t) for t in T2] + [(flip[t[0]], flip[t[2]], flip[t[1]]) for t in T2]
    used = sorted({i for t in T3 for i in t})
    at = {i: k for k, i in enumerate(used)}
    return V[used], [tuple(at[i] for i in t) for t in T3], list(C2) * 2
