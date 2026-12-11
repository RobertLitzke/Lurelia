"""Ribbons: road that leaves the ground and goes round in three dimensions,
for track_file.py (tools/course/FORMAT.md, `loop` and `corkscrew`).

A ribbon starts on the line at one lap distance and comes back onto it at
another. The line runs straight on under it, and a kart that reaches its
start is held to it and carried round (crates/lur_play/src/vehicle/rail.rs).
Each ribbon is written to track.json as its surface's middle and its up, a
point every STEP metres:

    {"from": S0, "to": S1, "half": W/2, "step": STEP, "pts": [[x, y, z, ux, uy, uz], ...]}

A loop rises from the road, goes over on its back and comes down again
beside where it went up, `jog` metres to one side; the ribbon runs on along
the road under the loop and eases back to the middle. A corkscrew rolls the
road once round a line `R` metres over it as it runs on.

Two more leave the line altogether, and the line is not laid where they
fly (`flown`, below): a skylight dives over a lip into a hole, twists half
round on the way down, curls under onto the roof of a hollow below and runs
along it upside down, then comes back up out of a second hole onto the line
again; a roll is the line itself tipped onto its side, up to a wall.
"""

from __future__ import annotations

import math

import numpy as np

STEP = 0.5
# Fine steps the curve is built at before it is cut into STEP pieces.
FINE = 0.05
# The straight run onto a loop past its foot, and the run on under it past
# its far side, metres.
LOOP_LEAD = 6.0
LOOP_RUN = 4.0
# The S back to the middle of the road after a loop, metres.
LOOP_BACK = 30.0
# The straight runs on and off a corkscrew, metres.
SCREW_LEAD = 8.0
# How far the road under a ribbon may stray from straight, and climb or
# fall, before the report calls it a problem, metres.
STRAY = 1.0
CLIMB = 1.0


def ease(t):
    """0 to 1 with no slope at either end."""
    t = min(max(t, 0.0), 1.0)
    return t * t * (3.0 - 2.0 * t)


def frame(r, S):
    """The road's middle at lap distance S as (x, z, y), and the way round (dx, dz)."""
    L, n = r["L"], r["n"]
    f = (S % L) / L * n
    i = int(f) % n
    j = (i + 1) % n
    t = f - int(f)
    x = r["x"][i] + (r["x"][j] - r["x"][i]) * t
    z = r["z"][i] + (r["z"][j] - r["z"][i]) * t
    y = r["y"][i] + (r["y"][j] - r["y"][i]) * t
    dx, dz = r["x"][(i + 2) % n] - r["x"][i - 2], r["z"][(i + 2) % n] - r["z"][i - 2]
    d = math.hypot(dx, dz) or 1.0
    return (float(x), float(z), float(y)), (float(dx / d), float(dz / d))


def place(r, S, local):
    """World points and ups from local ones. `local` is a list of
    (a, l, h, up_a, up_l, up_h): metres along the road from lap distance S,
    right of its middle, and up from its surface there."""
    (x0, z0, y0), (dx, dz) = frame(r, S)
    rx, rz = -dz, dx
    out = []
    for a, l, h, ua, ul, uh in local:
        x = x0 + dx * a + rx * l
        z = z0 + dz * a + rz * l
        out.append((x, y0 + h, z, dx * ua + rx * ul, uh, dz * ua + rz * ul))
    return out


def resample(pts):
    """The curve cut into pieces STEP long, by distance along it."""
    P = np.array([p[:3] for p in pts])
    U = np.array([p[3:] for p in pts])
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    keep = np.concatenate([[True], seg > 1e-6])
    P, U = P[keep], U[keep]
    cum = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    total = cum[-1]
    k = max(2, int(round(total / STEP)) + 1)
    at = np.linspace(0.0, total, k)
    out = []
    for u in at:
        i = min(int(np.searchsorted(cum, u, side="right")) - 1, len(cum) - 2)
        t = (u - cum[i]) / max(cum[i + 1] - cum[i], 1e-9)
        p = P[i] + (P[i + 1] - P[i]) * t
        up = U[i] + (U[i + 1] - U[i]) * t
        up = up / (np.linalg.norm(up) or 1.0)
        out.append([round(float(v), 3) for v in (*p, *up)])
    return out, float(total / (k - 1))


def ground_y(r, S0, a):
    """The road's height `a` metres on from lap distance S0, over its height there."""
    return frame(r, S0 + a)[0][2] - frame(r, S0)[0][2]


def loop(r, S, R, half, jog):
    """A loop whose foot is at lap distance S: R its radius, `jog` how far
    right (negative: left) it comes down from where it went up."""
    pts = []
    a = -(R + LOOP_LEAD)
    while a < 0.0:
        pts.append((a, 0.0, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    k = max(8, int(math.ceil(2 * math.pi * R / FINE)))
    for i in range(k + 1):
        th = 2 * math.pi * i / k
        u = i / k
        side = jog * (u - math.sin(2 * math.pi * u) / (2 * math.pi))
        pts.append((R * math.sin(th), side, R * (1 - math.cos(th)), -math.sin(th), 0.0, math.cos(th)))
    run = R + LOOP_RUN
    a = 0.0
    while a < run + LOOP_BACK:
        side = jog if a < run else jog * (1 - ease((a - run) / LOOP_BACK))
        pts.append((a, side, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    return place(r, S, pts), S - (R + LOOP_LEAD), S + run + LOOP_BACK


def corkscrew(r, S, LEN, R, half, side):
    """A corkscrew from lap distance S, LEN metres long: the road rolls once
    round a line R metres over its middle, to the right first if `side` is
    1 and to the left if -1."""
    pts = []
    a = -SCREW_LEAD
    while a < 0.0:
        pts.append((a, 0.0, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    k = max(8, int(math.ceil(LEN / FINE)))
    for i in range(k + 1):
        t = i / k
        th = math.pi * (1 - math.cos(math.pi * t))
        a = LEN * t
        # Round the line, which follows the road's own rise and fall.
        pts.append((a, side * R * math.sin(th), ground_y(r, S, a) + R * (1 - math.cos(th)), 0.0, -side * math.sin(th), math.cos(th)))
    a = LEN
    while a < LEN + SCREW_LEAD:
        pts.append((a, 0.0, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    return place(r, S, pts), S - SCREW_LEAD, S + LEN + SCREW_LEAD


# A skylight's curls over the lips, at the top and the bottom of each
# hole, metres of radius; and its shortest twist down the hole between them.
CURL = 6.0
TWIST = 4.0
# The runs on and off a skylight and a roll, metres.
FLY_LEAD = 6.0


def skylight(r, S, gap, depth, side):
    """A skylight: the lip of the first hole at lap distance S and of the
    second `gap` metres on, the roof the ribbon runs along `depth` metres
    under the line. Down the first hole the road twists half round, to the
    right first if `side` is 1, so that the curl at its foot takes it on
    under the roof facing the way it came in; the second hole is the same
    backwards."""
    twist = max(depth - 2 * CURL, TWIST)
    depth = 2 * CURL + twist
    pts = []
    a = -FLY_LEAD
    while a < 0.0:
        pts.append((a, 0.0, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    # Down one hole: over the lip, the twist, the curl under onto the roof.
    down = []
    k = int(math.ceil(CURL * math.pi / 2 / FINE))
    for i in range(k + 1):
        f = (math.pi / 2) * i / k
        down.append((CURL * math.sin(f), 0.0, -CURL * (1 - math.cos(f)), math.sin(f), 0.0, math.cos(f)))
    k = int(math.ceil(twist / FINE))
    for i in range(1, k + 1):
        t = i / k
        q = math.pi * ease(t)
        down.append((CURL, 0.0, -CURL - twist * t, math.cos(q), side * math.sin(q), 0.0))
    k = int(math.ceil(CURL * math.pi / 2 / FINE))
    ca, ch = 2 * CURL, -CURL - twist
    for i in range(1, k + 1):
        f = (math.pi / 2) * i / k
        down.append((ca - CURL * math.cos(f), 0.0, ch - CURL * math.sin(f), -math.cos(f), 0.0, -math.sin(f)))
    pts += down
    # Along the roof upside down.
    a = 2 * CURL + FINE
    while a < gap - 2 * CURL:
        pts.append((a, 0.0, -depth, 0.0, 0.0, -1.0))
        a += FINE
    # Up the other: the same backwards, mirrored about the middle.
    pts += [(gap - pa, pl, ph, -ua, ul, uh) for pa, pl, ph, ua, ul, uh in reversed(down)]
    a = gap + FINE
    while a < gap + FLY_LEAD:
        pts.append((a, 0.0, ground_y(r, S, a), 0.0, 0.0, 1.0))
        a += FINE
    return place(r, S, pts), S - FLY_LEAD, S + gap + FLY_LEAD, depth


def roll(r, A, B, deg, ease_len):
    """The line itself from lap distance A to B, tipped DEG degrees toward
    the inside of its bend: tipping over from A and back from B, each over
    `ease_len` metres. Returns the world points, the stretch ridden, and
    which way it tipped (1 the right side down)."""
    L = r["L"]
    span = (B - A) % L
    raw = []
    S = A - FLY_LEAD
    while S <= A + span + FLY_LEAD + 1e-6:
        (x, z, y), _ = frame(r, S)
        raw.append((S, np.array([x, y, z])))
        S += FINE
    P = np.array([p for _, p in raw])
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    right = np.cross(T, [0.0, 1.0, 0.0])
    right /= np.maximum(np.linalg.norm(right, axis=1, keepdims=True), 1e-9)
    up0 = np.cross(right, T)
    # Which way it bends: toward the right if the way round turns right.
    turn = float(np.sum(np.einsum("ij,ij->i", np.diff(T, axis=0), right[:-1])))
    side = 1.0 if turn > 0 else -1.0
    out = []
    for (S, p), u0, rt in zip(raw, up0, right):
        d = S - A
        tip = min(ease(d / ease_len), ease((span - d) / ease_len)) if 0.0 <= d <= span else 0.0
        q = math.radians(deg) * tip
        u = u0 * math.cos(q) + rt * side * math.sin(q)
        out.append((p[0], p[1], p[2], u[0], u[1], u[2]))
    return out, A - FLY_LEAD, A + span + FLY_LEAD, side


def flown(c, L):
    """The stretches of the line under ribbons that leave it altogether,
    where the line is not laid: (from, to) lap distances."""
    out = []
    for spec in c.get("ribbons", []):
        if spec["kind"] == "skylight":
            out.append((spec["s"] % L, (spec["s"] + spec["gap"]) % L))
        elif spec["kind"] == "roll":
            out.append((spec["from"] % L, spec["to"] % L))
    return out


def straight_enough(r, S0, S1):
    """How far the road strays from the straight line between lap distances
    S0 and S1 (m), and how far it climbs or falls."""
    (x0, z0, y0), _ = frame(r, S0)
    (x1, z1, y1), _ = frame(r, S1)
    dx, dz = x1 - x0, z1 - z0
    d = math.hypot(dx, dz) or 1.0
    stray, rise = 0.0, 0.0
    S = S0
    while S <= S1:
        (x, z, y), _ = frame(r, S)
        stray = max(stray, abs((x - x0) * dz - (z - z0) * dx) / d)
        rise = max(rise, abs(y - y0))
        S += 1.0
    return stray, rise


def build(c, r):
    """The ribbons for track.json, the report's lines and its problems."""
    L = r["L"]
    out, lines, problems = [], [], []
    for spec in c.get("ribbons", []):
        kind = spec["kind"]
        half = spec["width"] / 2
        if kind == "loop":
            pts, a, b = loop(r, spec["s"], spec["r"], half, spec["jog"])
            what = f"loop at {spec['s'] % L:.0f} m, {spec['r']:g} m radius, coming down {abs(spec['jog']):g} m to the {'right' if spec['jog'] > 0 else 'left'}"
        elif kind == "skylight":
            pts, a, b, depth = skylight(r, spec["s"], spec["gap"], spec["depth"], spec["side"])
            what = f"skylight at {spec['s'] % L:.0f} m, holes {spec['gap']:g} m apart, the roof run {depth:g} m under the line"
        elif kind == "roll":
            pts, a, b, side = roll(r, spec["from"], spec["to"], spec["deg"], spec["ease"])
            what = f"roll {spec['from'] % L:.0f} to {spec['to'] % L:.0f} m, tipped {spec['deg']:g} degrees, its {'right' if side > 0 else 'left'} side down"
        else:
            pts, a, b = corkscrew(r, spec["s"], spec["len"], spec["r"], half, spec["side"])
            what = f"corkscrew at {spec['s'] % L:.0f} m, {spec['len']:g} m long round a line {spec['r']:g} m up"
        pts, step = resample(pts)
        base = frame(r, a)[0][2]
        top, low = max(p[1] for p in pts) - base, min(p[1] for p in pts) - base
        length = step * (len(pts) - 1)
        lines.append(f"{what}: ridden {a % L:.0f} to {b % L:.0f} m, {length:.0f} m of ribbon, from {low:.1f} to {top:.1f} m on the line where it starts")
        if kind == "roll":
            out.append({"from": round(a % L, 1), "to": round(b % L, 1), "half": half, "step": round(step, 4), "pts": pts})
            continue
        stray, rise = straight_enough(r, a, b)
        if stray > STRAY:
            problems.append(f"line {spec['line']}: the road under the {kind} at {spec['s'] % L:.0f} m bends {stray:.1f} m off straight: put it on a straight")
        if rise > CLIMB:
            problems.append(f"line {spec['line']}: the road under the {kind} at {spec['s'] % L:.0f} m climbs or falls {rise:.1f} m: put it on the level")
        if kind == "loop" and abs(spec["jog"]) < spec["width"] + 1.0:
            problems.append(f"line {spec['line']}: the loop at {spec['s'] % L:.0f} m comes down only {abs(spec['jog']):g} m aside, on top of itself: make jog at least {spec['width'] + 1:g}")
        out.append({"from": round(a % L, 1), "to": round(b % L, 1), "half": half, "step": round(step, 4), "pts": pts})
    return out, lines, problems
