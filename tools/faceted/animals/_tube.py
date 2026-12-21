"""Small shared pieces for no-sheet builds laid out in a voxel model's own coordinates
(the eels and the opal squid): rings along a path, thin three-sided rings, closed
pyramids and flat lobed leaves. Points are in whatever units the caller uses; each
caller converts with its own `vox()`."""
import numpy as np


def frames(pts):
    """Tangent, side and up at each point of a path. The side is +x kept square to
    the tangent; up is tangent x side (so a path along +z has +y up)."""
    pts = [np.asarray(p, float) for p in pts]
    out = []
    for k in range(len(pts)):
        a, b = pts[max(k - 1, 0)], pts[min(k + 1, len(pts) - 1)]
        t = (b - a) / np.linalg.norm(b - a)
        s = np.array([1.0, 0.0, 0.0]) - t[0] * t
        s /= np.linalg.norm(s)
        out.append((t, s, np.cross(t, s)))
    return out


def rings_along(pts, sizes, shape):
    """One ring per path point. sizes: (half-width, half-height) per point; shape: the
    ring as (side, up) coefficients from the top point round through +x."""
    out = []
    for p, (t, s, u), (w, h) in zip(pts, frames(pts), sizes):
        p = np.asarray(p, float)
        out.append([p + a * w * s + b * h * u for a, b in shape])
    return out


def tri_ring(c, r, axis):
    """Three points round `c` square to `axis`, one on top."""
    axis = np.asarray(axis, float)
    axis = axis / np.linalg.norm(axis)
    u = np.cross([0.0, 1.0, 0.0], axis)
    if np.linalg.norm(u) < 1e-6:
        u = np.array([1.0, 0.0, 0.0])
    u /= np.linalg.norm(u)
    v = np.cross(axis, u)
    return [np.asarray(c, float) + r * (np.cos(a) * v + np.sin(a) * u) for a in (0.0, 2.0944, 4.1888)]


def pyramid(base_c, r, apex, ref=(0.0, 0.0, 1.0)):
    """A closed three-sided pyramid: its base round `base_c` square to the apex."""
    base_c, apex = np.asarray(base_c, float), np.asarray(apex, float)
    d = (apex - base_c) / np.linalg.norm(apex - base_c)
    u = np.cross(d, ref)
    if np.linalg.norm(u) < 0.3:
        u = np.cross(d, [1.0, 0.0, 0.0])
    u /= np.linalg.norm(u)
    v = np.cross(d, u)
    V = [base_c + r * (np.cos(t) * u + np.sin(t) * v) for t in (0.0, 2.0944, 4.1888)] + [apex]
    return np.array(V), [(0, 1, 2), (0, 3, 1), (1, 3, 2), (2, 0, 3)]


def leaf(base, tip, width, thick, wdir=(0.0, 0.0, 1.0), lobes=(0.32, 0.78, 0.7, 1.0)):
    """A flat lens from `base` to `tip`, lying in the plane of its length and `wdir`:
    six rim points and a point each side of the middle, 12 triangles. Returns V, T and
    for each triangle whether it touches the tip."""
    base, tip = np.asarray(base, float), np.asarray(tip, float)
    d = tip - base
    L = np.linalg.norm(d)
    d = d / L
    wd = np.asarray(wdir, float) - np.dot(wdir, d) * d
    if np.linalg.norm(wd) < 0.3:
        wd = np.array([1.0, 0.0, 0.0]) - d[0] * d
    wd /= np.linalg.norm(wd)
    n = np.cross(d, wd)
    t1, w1, t2, w2 = lobes
    rim = [base, base + t1 * L * d + w1 * width * wd, base + t2 * L * d + w2 * width * wd, tip,
           base + t2 * L * d - w2 * width * wd, base + t1 * L * d - w1 * width * wd]
    mid = base + 0.48 * L * d
    V = rim + [mid + thick * n, mid - thick * n]
    T, at_tip = [], []
    for i in range(6):
        a, b = i, (i + 1) % 6
        T += [(6, a, b), (7, b, a)]
        at_tip += [3 in (a, b)] * 2
    return np.array(V), T, at_tip
