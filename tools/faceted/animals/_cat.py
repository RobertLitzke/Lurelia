"""The big cats' head and ears (cougar, lion, lioness, tiger, jaguar, sabretooth and
the young ones), placed point by point from the sheets (2026-12-22; the old
heads looked goofy: a wedge in profile, eyes stuck flat on it or out on its sides).

The points are the cougar sheet's (refs/cougar_sheet.jpeg: x from the front panel's
midline at 690, y up from row 300, z back from the nose at column 1410 of the side
panel). What makes it a cat: the eyes set back on slanted planes under a brow ledge,
a straight narrow bridge standing between them, a deep white muzzle block with the
nose leather on its front, a chin that comes forward under it, and cheeks that widen
back to a ruff. Each species is this head stretched (`shaped`), by its own sheet where it has
one, with its own colours (`colours`).
"""
import numpy as np

from _sculpt import eye, mesh
from kit import mix, rgb

P = dict(
    # down the midline, poll to throat
    poll=(0, 104, 172), crown=(0, 109, 114), fh2=(0, 102, 80), fh1=(0, 86, 50), br3=(0, 62, 29), br2=(0, 44, 25),
    br1=(0, 15, 9), n_top=(0, -4, 0), n_bot=(0, -25, 10), phil=(0, -35, 17), c_top=(0, -40, 24), c_frt=(0, -52, 25),
    c_bot=(0, -61, 48), thr=(0, -44, 100), thr_b=(0, -48, 172),
    # nose, bridge
    nw_t=(20, -5, 7), nw_o=(22, -13, 19), b1s=(18, 14, 19), b2s=(17, 42, 36), bw_i=(16, 61, 34),
    # muzzle block, mouth, chin
    pad_t=(37, -5, 40), pad_f=(23, -27, 17), pad_b=(25, -43, 29), pad_o=(47, -16, 66), pad_c=(44, -39, 62), mc=(41, -36, 92),
    chin_s=(23, -47, 34), chin_r=(37, -44, 66), chin_l=(19, -60, 42), chin_j=(32, -56, 76),
    # eye and brow
    tear=(26, 29, 43), e_in=(31, 37, 47), e_t=(41, 53, 55), e_u=(52, 55, 69), e_o=(61, 50, 86), e_l=(55, 38, 74), e_b=(43, 32, 58),
    bw_m=(38, 69, 47), bw_o=(65, 61, 81), ue_i=(31, 11, 40), ue_o=(55, 17, 70),
    # forehead, cheek, ruff
    fs1=(31, 92, 64), fs2=(56, 86, 92), cs=(47, 108, 116), temple=(77, 60, 114), ch_mid=(68, 24, 96), ch_low=(62, -10, 100),
    jaw=(47, -43, 110), jawang=(62, -30, 148), ruff_u=(86, 40, 142), ruff=(88, 4, 154), ruff_l=(76, -18, 156),
    bk_t=(50, 98, 174), bk_s=(80, 52, 176), bk_m=(80, 6, 176), bk_l=(56, -36, 176),
)

F = [
    ("NOSE", "n_top", "nw_t", "n_bot"), ("NOSTRIL", "nw_t", "nw_o", "n_bot"),
    ("BRIDGE", "n_top", "br1", "b1s", "nw_t"), ("BRIDGE", "br1", "br2", "b2s", "b1s"), ("BROW", "br2", "br3", "bw_i", "b2s"),
    ("BROW", "br3", "fh1", "fs1", "bw_m", "bw_i"), ("BROW", "fh1", "fh2", "fs1"), ("BROW", "fh2", "crown", "cs", "fs1"),
    ("CROWN", "crown", "poll", "bk_t", "cs"), ("FACE", "fs1", "cs", "fs2"), ("FACE", "fs1", "fs2", "bw_o", "bw_m"),
    ("FACE", "fs2", "temple", "bw_o"), ("FACE", "cs", "temple", "fs2"), ("FACE", "cs", "bk_t", "bk_s", "temple"),
    ("FACE", "temple", "bk_s", "ruff_u"),
    # over the eye pale at the inner corner, the ledge above its outer half
    ("SPOT", "bw_i", "bw_m", "e_t", "e_in"), ("SPOT", "bw_m", "e_u", "e_t"), ("FACE", "bw_m", "bw_o", "e_o", "e_u"),
    ("SIDE", "b2s", "bw_i", "e_in", "tear"), ("TEAR", "tear", "e_in", "e_b"),
    ("UNDER", "tear", "e_b", "ue_i"), ("UNDER", "e_b", "e_l", "ue_o", "ue_i"), ("UNDER", "e_l", "e_o", "ue_o"),
    ("FACE", "e_o", "bw_o", "temple"), ("FACE", "e_o", "temple", "ch_mid"), ("FACE", "e_o", "ch_mid", "ue_o"),
    ("SIDE", "b1s", "b2s", "tear", "ue_i"), ("SIDE", "nw_t", "b1s", "ue_i", "pad_t"),
    # muzzle
    ("MUZZLE", "nw_t", "pad_t", "pad_f", "nw_o"), ("MUZZLE", "nw_o", "pad_f", "n_bot"), ("MUZZLE", "n_bot", "pad_f", "pad_b", "phil"),
    ("MUZZLE", "pad_f", "pad_t", "pad_c", "pad_b"), ("PADS", "pad_t", "pad_o", "pad_c"),
    ("FACE", "pad_t", "ue_i", "ue_o", "pad_o"), ("CHEEK", "ue_o", "ch_mid", "ch_low", "pad_o"), ("CHEEK", "pad_o", "ch_low", "mc", "pad_c"),
    ("LIP", "phil", "pad_b", "chin_s", "c_top"), ("LIP", "pad_b", "pad_c", "chin_r", "chin_s"), ("LIP", "pad_c", "mc", "chin_r"),
    ("CHIN", "c_top", "chin_s", "chin_l", "c_frt"), ("CHIN", "c_frt", "chin_l", "c_bot"), ("CHIN", "chin_s", "chin_r", "chin_j", "chin_l"),
    ("CHIN", "c_bot", "chin_l", "chin_j", "thr"), ("CHIN", "chin_r", "mc", "jaw", "chin_j"), ("JAW", "chin_j", "jaw", "thr"),
    # cheeks back to the ruff
    ("CHEEK", "mc", "ch_low", "jawang", "jaw"), ("JAW", "thr", "jaw", "jawang", "bk_l", "thr_b"),
    ("FACE", "ch_mid", "temple", "ruff_u"), ("CHEEK", "ch_mid", "ruff_u", "ruff", "ch_low"), ("CHEEK", "ch_low", "ruff", "ruff_l", "jawang"),
    ("JAW", "jawang", "ruff_l", "bk_l"), ("FACE", "ruff_l", "ruff", "bk_m", "bk_l"), ("FACE", "ruff", "ruff_u", "bk_s", "bk_m"),
]
EYE_RIM = ("e_in", "e_t", "e_u", "e_o", "e_l", "e_b")
MUZZLE_PTS = ("n_top", "n_bot", "phil", "c_top", "c_frt", "c_bot", "nw_t", "nw_o", "br1", "b1s", "pad_t", "pad_f", "pad_b", "pad_o", "pad_c",
              "chin_s", "chin_r", "chin_l", "chin_j")


def shaped(x=1.0, y=1.0, z=1.0, down=None, muzzle=(1.0, 1.0, 0.0, 0.0), eyes=1.0, ruff=1.0, move=None, base=P):
    """The head stretched: x, y, z for all of it (down, for what lies below the nose, if not y); muzzle (wider, deeper, forward px, down px); eyes the
    opening's size; ruff how far the cheeks stand out; move {point: (dx, dy, dz)} last."""
    out = {}
    ec = np.mean([base[n] for n in EYE_RIM], axis=0)
    for n, p in base.items():
        q = np.array(p, float)
        if n in MUZZLE_PTS:
            w, d, f, dn = muzzle
            q = np.array([q[0] * w, (q[1] + 10) * d - 10 - dn, q[2] - f * np.clip((90 - q[2]) / 90, 0, 1)])
        if n in EYE_RIM:
            q = ec + (q - ec) * eyes
        if n.startswith("ruff") or n in ("jawang", "bk_m", "bk_s"):
            q[0] *= ruff
        q = q * np.array([x, y if q[1] > 0 or down is None else down, z])
        if move and n in move:
            q = q + np.array(move[n], float)
        out[n] = tuple(q)
    return out


def colours(face, brow, white, nose, dark, iris, ear_back, **over):
    """The head's colour roles from a coat's own colours; `over` sets any role outright."""
    ink = rgb(40, 28, 22)
    out = dict(NOSE=nose, NOSTRIL=mix(nose, ink, 0.8), BRIDGE=mix(face, dark, 0.12), BROW=mix(face, brow, 0.8), CROWN=brow, FACE=face,
               SPOT=mix(white, face, 0.35), SIDE=mix(face, dark, 0.22), TEAR=ink, UNDER=mix(white, face, 0.35), MUZZLE=white,
               PADS=mix(white, dark, 0.35), CHEEK=mix(face, white, 0.40), LIP=ink, CHIN=white, JAW=mix(face, white, 0.55), LID=ink, IRIS=iris,
               PUPIL=rgb(14, 11, 9), EAR_IN=mix(white, face, 0.4), EAR_DEEP=mix(dark, face, 0.35), EAR_BACK=ear_back)
    out.update(over)
    return out


def axis(nose, scale):
    """HEAD_BACK, HEAD_NOSE, EYE_S and EYE_UP for views.py, which finds the eye along the head's axis."""
    nose = np.array(nose, float)
    return nose + np.array([0.0, 0.0, 172 * scale]), nose, 1 - 62 / 172, 44 * scale


def ear_root(points, nose, scale):
    """The ear bone's joint: the middle of its foot."""
    return np.array(nose, float) + np.mean([points[k] for k in ("a", "b", "root")], axis=0) * scale


def ear_shaped(x=1.0, y=1.0, z=1.0, wide=1.0, tall=1.0, at=(0.0, 0.0, 0.0), base=None):
    """The ear moved with the head (x, y, z) and grown about its own foot (wide, tall)."""
    base = base or EAR
    foot = np.mean([base["a"], base["b"]], axis=0)
    return {k: tuple((foot + (np.array(p, float) - foot) * np.array([wide, tall, 1.0])) * np.array([x, y, z]) + np.array(at, float)) for k, p in base.items()}


def head(m, level, points, colours, nose, scale, eye_kw=None):
    """Adds the head to the model. nose: where the sheet's (0, 0, 0) sits, metres; scale: metres a pixel.
    Returns place(px) -> metres, for the ears, sabres and markings."""
    pts, faces = dict(points), list(F)
    eye(pts, faces, EYE_RIM, ("LID", "IRIS", "PUPIL"), level=level, **(eye_kw or dict(at=(0.08, 0.10), iris=0.74, pupil=0.40)))
    nose = np.array(nose, float)

    def place(q):
        return nose + np.asarray(q, float) * scale

    # the back's cap takes the last face's colour: a coat one, not the pupil's
    faces.append(faces.pop(next(i for i, f in enumerate(faces) if f[0] == "CROWN")))
    V, T, C = mesh(pts, [(colours[f[0]], *f[1:]) for f in faces], place)
    m.add(V, T, C)
    return place


EAR = dict(a=(45, 99, 120), b=(79, 56, 142), t1=(66, 134, 128), t2=(84, 141, 134), t3=(97, 122, 142), o=(95, 92, 146),
           hollow=(76, 98, 150), back=(74, 112, 166), root=(66, 84, 166))


def ear(m, level, side, points, colours, nose, scale):
    """A cupped, rounded ear: the rim, a hollow sunk behind it, a dark back. Its root is inside the skull."""
    p = {k: np.array(v, float) * np.array([side, 1, 1]) for k, v in points.items()}
    order = ["a", "t1", "t2", "t3", "o", "b"] if level == 0 else ["a", "t2", "o", "b"]
    names = order + ["hollow", "back", "root"]
    V = np.array([np.array(nose, float) + p[n] * scale for n in names])
    at = {n: i for i, n in enumerate(names)}
    T, C = [], []
    for q in range(len(order)):
        a, b = order[q], order[(q + 1) % len(order)]
        T.append((at[a], at[b], at["hollow"]))
        C.append(colours["EAR_IN"] if q in (0, 1, len(order) - 1) else colours["EAR_DEEP"])
        if a == "b":  # the open foot, under the skin
            T.append((at[b], at[a], at["root"]))
            C.append(colours["FACE"])
        else:
            T.append((at[b], at[a], at["back"]))
            C.append(colours["EAR_BACK"])
    T += [(at["a"], at["root"], at["back"]), (at["root"], at["b"], at["back"])]
    C += [colours["EAR_BACK"]] * 2
    if side < 0:
        T = [t[::-1] for t in T]
    m.add(V, T, C)
