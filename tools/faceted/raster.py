"""A small software renderer for triangle meshes, written for the elk study.

Perspective camera, z-buffer, flat or smooth normals, a warm sun with a
shadow map (so the animal shadows itself and the ground), sky and ground-bounce
ambient, a cool rim light, and a ground plane fading into a backdrop.
Units are metres, y up.
"""
import math
import numpy as np


def unit(v):
    return v / max(np.linalg.norm(v), 1e-12)


SUN = unit(np.array([-0.45, 0.70, -0.55]))
SUN_COL = np.array([1.00, 0.88, 0.72]) * 2.1
SKY_COL = np.array([0.52, 0.58, 0.64]) * 0.55
BOUNCE_COL = np.array([0.50, 0.44, 0.36]) * 0.35
RIM_DIR = unit(np.array([0.6, 0.35, 0.9]))
RIM_COL = np.array([0.55, 0.62, 0.75]) * 0.5
GROUND = np.array([0.62, 0.58, 0.52])
BG_TOP, BG_BOT = np.array([0.27, 0.30, 0.29]), np.array([0.50, 0.49, 0.43])


class Mesh:
    """Triangles as P (n,3,3), linear-ish albedo C (n,3) in 0..1 sRGB,
    corner normals N (n,3,3)."""

    def __init__(self, P, C, N):
        self.P, self.C, self.N = P, C, N


def flat(V, T, C):
    P = V[T]
    n = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    return Mesh(P, np.asarray(C, float), np.repeat(n[:, None], 3, 1))


def smooth(V, T, C, crease_deg=60):
    """Angle-weighted corner normals across faces that bend less than the crease."""
    P = V[T]
    fn = np.cross(P[:, 1] - P[:, 0], P[:, 2] - P[:, 0])
    fu = fn / np.maximum(np.linalg.norm(fn, axis=1, keepdims=True), 1e-12)
    ang = np.zeros((len(T), 3))
    for k in range(3):
        u = P[:, (k + 1) % 3] - P[:, k]
        w = P[:, (k + 2) % 3] - P[:, k]
        cs = (u * w).sum(1) / np.maximum(np.linalg.norm(u, axis=1) * np.linalg.norm(w, axis=1), 1e-12)
        ang[:, k] = np.arccos(np.clip(cs, -1, 1))
    vf = [[] for _ in range(len(V))]
    for i, t in enumerate(T):
        for k, v in enumerate(t):
            vf[v].append((i, k))
    c = math.cos(math.radians(crease_deg))
    N = np.zeros(P.shape)
    for i, t in enumerate(T):
        for k, v in enumerate(t):
            s = np.zeros(3)
            for f, kk in vf[v]:
                if fu[f] @ fu[i] > c:
                    s += fu[f] * ang[f, kk]
            N[i, k] = unit(s)
    return Mesh(P, np.asarray(C, float), N)


def _raster(sx, sy, sz, W, H, want_bary):
    """Yields (i, ys, xs, w0, w1, w2) for covered pixels of each triangle with
    depth test against an internal buffer; returns the buffers."""
    zbuf = np.full((H, W), np.inf)
    tri = np.full((H, W), -1, int)
    bary = np.zeros((H, W, 3)) if want_bary else None
    for i in range(len(sx)):
        x, y, z = sx[i], sy[i], sz[i]
        if np.any(z <= 0):
            continue
        x0, x1 = max(int(math.floor(x.min())), 0), min(int(math.ceil(x.max())), W - 1)
        y0, y1 = max(int(math.floor(y.min())), 0), min(int(math.ceil(y.max())), H - 1)
        if x1 < x0 or y1 < y0:
            continue
        area = (x[1] - x[0]) * (y[2] - y[0]) - (x[2] - x[0]) * (y[1] - y[0])
        if abs(area) < 1e-12:
            continue
        px, py = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        w0 = ((x[1] - px) * (y[2] - py) - (x[2] - px) * (y[1] - py)) / area
        w1 = ((x[2] - px) * (y[0] - py) - (x[0] - px) * (y[2] - py)) / area
        w2 = 1 - w0 - w1
        inside = (w0 >= -1e-7) & (w1 >= -1e-7) & (w2 >= -1e-7)
        if not inside.any():
            continue
        # depth: 1/z is affine in screen space
        iz = w0 / z[0] + w1 / z[1] + w2 / z[2]
        zz = 1 / np.maximum(iz, 1e-12)
        sub = zbuf[y0:y1 + 1, x0:x1 + 1]
        m = inside & (zz < sub)
        if not m.any():
            continue
        sub[m] = zz[m]
        tri[y0:y1 + 1, x0:x1 + 1][m] = i
        if want_bary:
            pw = np.stack([w0 / z[0], w1 / z[1], w2 / z[2]], -1) / iz[..., None]
            bary[y0:y1 + 1, x0:x1 + 1][m] = pw[m]
    return zbuf, tri, bary


class ShadowMap:
    def __init__(self, meshes, res=1400, extent=None):
        P = np.concatenate([m.P for m in meshes])
        f = -SUN
        self.r = unit(np.cross(f, [0, 1, 0]))
        self.u = np.cross(self.r, f)
        self.f = f
        flat = P.reshape(-1, 3)
        a, b = flat @ self.r, flat @ self.u
        pad = 0.3
        self.a0, self.b0 = a.min() - pad, b.min() - pad
        span = max(a.max() - a.min(), b.max() - b.min()) + 2 * pad
        self.k = res / span
        self.res = res
        sx = (P @ self.r - self.a0) * self.k
        sy = (P @ self.u - self.b0) * self.k
        sz = P @ f + 1000.0  # keep positive for the rasteriser
        self.depth, _, _ = _raster(sx, sy, sz, res, res, False)

    def lit(self, pts, bias=0.03):
        """Fraction of a 3x3 PCF kernel that sees the sun, per point."""
        sx = (pts @ self.r - self.a0) * self.k
        sy = (pts @ self.u - self.b0) * self.k
        d = pts @ self.f + 1000.0 - bias
        out = np.zeros(len(pts))
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                ix = np.clip((sx + dx).astype(int), 0, self.res - 1)
                iy = np.clip((sy + dy).astype(int), 0, self.res - 1)
                out += self.depth[iy, ix] >= d
        return out / 9


def camera(eye, target, W, H, fov_deg):
    eye, target = np.array(eye, float), np.array(target, float)
    f = unit(target - eye)
    r = unit(np.cross(f, [0, 1, 0]))
    u = np.cross(r, f)
    F = (H / 2) / math.tan(math.radians(fov_deg) / 2)
    return eye, r, u, f, F


def render(meshes, eye, target, W=640, H=560, fov=24.0, ss=2, ground=True):
    if isinstance(meshes, Mesh):
        meshes = [meshes]
    P = np.concatenate([m.P for m in meshes])
    C = np.concatenate([m.C for m in meshes])
    N = np.concatenate([m.N for m in meshes])
    w, h = W * ss, H * ss
    e, r, u, f, F = camera(eye, target, w, h, fov)
    rel = P - e
    cz = rel @ f
    sx = w / 2 + (rel @ r) / cz * F
    sy = h / 2 - (rel @ u) / cz * F
    zbuf, tri, bary = _raster(sx, sy, cz, w, h, True)
    sm = ShadowMap(meshes)

    # view rays for every pixel
    px, py = np.meshgrid(np.arange(w) + 0.5, np.arange(h) + 0.5)
    dirs = (f[None, None] + ((px - w / 2) / F)[..., None] * r + (-(py - h / 2) / F)[..., None] * u)
    dirs /= np.linalg.norm(dirs, axis=-1, keepdims=True)
    gy = (py / h)[..., None]
    img = (1 - gy) * BG_TOP + gy * BG_BOT

    if ground:
        t = np.where(dirs[..., 1] < -1e-6, -e[1] / np.minimum(dirs[..., 1], -1e-6), np.inf)
        gm = np.isfinite(t) & (tri < 0)
        gp = e + dirs[gm] * t[gm][:, None]
        lit = sm.lit(gp, bias=0.01)
        dist = np.linalg.norm(gp[:, [0, 2]] - np.array(target)[[0, 2]], axis=1)
        fade = np.clip((dist - 3.0) / 6.0, 0, 1)[:, None]
        gcol = GROUND ** 2.2 * (SUN_COL * SUN[1] * lit[:, None] * 0.55 + SKY_COL * 0.9)
        gcol = np.clip(gcol, 0, None) ** (1 / 2.2)
        img[gm] = gcol * (1 - fade) + img[gm] * fade

    hit = tri >= 0
    ti = tri[hit]
    b = bary[hit]
    n = (N[ti] * b[..., None]).sum(1)
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    view = -dirs[hit]
    n = np.where(((n * view).sum(1) < 0)[:, None], -n, n)  # back faces of thin parts
    pos = (P[ti] * b[..., None]).sum(1)
    alb = (C[ti]) ** 2.2
    lit = sm.lit(pos + n * 0.01)
    diff = np.clip(n @ SUN, 0, 1) * lit
    sky = SKY_COL * (0.55 + 0.45 * n[:, 1:2])
    bounce = BOUNCE_COL * (0.5 - 0.5 * n[:, 1:2])
    rim = RIM_COL * np.clip(n @ RIM_DIR, 0, 1)[:, None] ** 2
    col = alb * (SUN_COL * diff[:, None] + sky + bounce + rim)
    col = col / (1 + col * 0.25)  # soft shoulder
    img[hit] = np.clip(col, 0, 1) ** (1 / 2.2)
    img = img.reshape(H, ss, W, ss, 3).mean((1, 3))
    return (np.clip(img, 0, 1) * 255).astype(np.uint8)
