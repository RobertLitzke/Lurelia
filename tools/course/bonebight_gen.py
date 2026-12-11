"""Writes tools/course/maps/bonebight.track: Bonebight Bay, the course up the
ribs. The two spirals round the ribs, the cutters' bridge between them, the
stretches (by the lap distance of named points) and the trestle bents under
the timber decks are worked out here, so the layout can be moved by changing
the numbers at the top. Run it, then build the track:

    python -I tools/course/bonebight_gen.py
    python -I tools/course/track_file.py tools/course/maps/bonebight.track
"""

import math
import sys
import tempfile
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import track_file as tf  # noqa: E402

OUT = HERE / "maps" / "bonebight.track"

# The ribcage (worlds/bonebight_bay/chronicle.json, `skeleton great`), as
# tools/course/bonebight_ribs.py works it out from the engine's own
# arithmetic: its lane runs north-south down x = LANE, six pairs of ribs 64
# m apart, rooted 58 m either side of the lane's middle, 15 to 17 m thick at
# the root. The gantry winds round the pair at RIB_Z, the fourth from the
# south, its centre following the rib's centreline as the bone bows out, so
# the bone stays a few metres inside the inner parapet all the way up.
import bonebight_ribs as ribcage  # noqa: E402

LANE = 300.0
RIB_Z = 306.0
R = 27.5          # the way up round the west rib
R_B = 27.0        # the way down round the east rib
GRADE_B = 0.13    # the way down, a little gentler than the way up
Y0 = 34.0         # where the way up leaves the ground
FLOOR = 30.0      # the lane's floor
TOP = 68.0        # the cutters' bridge
STRAIGHT_X = 300.0
TURN_R = 34.0

HEAD = """\
# Bonebight Bay: the bone-cutters' town in the titan's ribcage, its harbour
# and Vila Azul on the point. Units in metres: x east, z south, from the
# world's north-west corner. Written by tools/course/bonebight_gen.py, which
# works out the spirals, the bridge, the stretches and the trestle bents;
# change it there and run it again.
#
# A figure-eight up the ribs. The lap starts in the lane under the ribs, in
# the middle of Bonebight, and runs north up the lane. It leaves the lane to
# the west between two ribs and climbs the cutters' gantry, a timber trestle
# that winds up round the outside of a rib, past the glass-ears growing on its
# underside, to the scaffolds 38 m up, where the best bone is. The cutters'
# bridge carries it across the lane high over the start straight to the rib
# opposite, and the road winds down round that one and out of the cage east,
# down the harbour road to the bight: along the bone quay, out round the
# plank pier among the boats, and back along the shore past the oyster and
# drift-bell pens. It climbs onto the point into Vila Azul, through its tiled
# lanes under the families' towers, and comes home on the coast road past the
# ermida, back into the lane.
track bonebight_bay size 768 style bonecoast
title BONEBIGHT BAY
blurb Dusk in the bone-cutters' town: up the cutters' gantry round a titan's rib past the glowing glass-ears, over the cutters' bridge high above the start, down round the rib opposite to the bone quay and the plank pier, past the drift-bell pens and through the tiled lanes of Vila Azul.
race laps 3 rivals 5 vehicle kart
road 14.5 bank 1.2
land 34 1.2
hour 18.2
lights 22
shoulder 5
materials verge dune_sand

# The ribcage hollow: the wind scoured the dunes from round the ribs' roots
# and the cutters levelled the floor, so the cage and both spirals stand in a
# trough below the dune tops.
plateau 30 22 200,150 400,150 424,250 426,352 392,420 376,556 250,556 234,420 180,352 178,250
# The sea: the bay east of the shore, the bight cut into it east of the
# quay, and the open water south of the point.
plateau 18 34 520,300 545,318 552,300 600,292 788,292 788,788 260,788 268,744 360,736 470,730 520,690 528,640 520,600 512,560 510,500 508,470
# The quay's head and the pier's root: landings of bone rubble at the
# quay's level, so the bends onto and off the pier are on solid ground and
# the plank deck starts and ends on the straight arms.
plateau 29 3 478,356 500,358 520,370 532,386 532,401 478,401
plateau 29 3 478,443 532,443 532,458 520,474 500,486 478,486
# Vila Azul's point, a bench of old dune sand over the sea.
plateau 38 14 326,588 380,584 432,590 456,606 476,628 486,650 482,690 440,708 360,710 322,690 314,640
# The windmill's knoll on the point.
hill 462 686 16 4
# The spruce hills behind the dunes in the west, and the Plain's edge in
# the north, so there is always a skyline behind the town.
hill 40 300 150 26
hill 60 560 130 20
hill 120 120 120 16
hill 300 -40 170 16
hill 560 120 110 9
hill 150 420 40 6
hill 160 230 40 7
# Dune knolls beside the roads, on alternate sides.
hill 414 248 16 8
hill 380 236 16 6
hill 452 258 13 6
hill 445 345 16 5
hill 268 640 18 6
hill 250 590 20 7
hill 360 680 14 3
hill 210 520 20 5
hill 430 410 18 5
"""

TAIL = """
# The stretches, by lap distance (from the points' S above).
# Width: 14.5 m. The start straight wide; the timber decks of the gantry and
# the bridge between their parapets; the way down round the east rib and the
# pier head wider, the two tight railed bends karts reach fast; Vila Azul's
# lanes narrowest, between its houses.
width {lane} {turn} 17
width {turn} {toA} 18
width {toA} {bridge} 14
width {bridge} {down} 16
width {down} {out} 14
width {out} {harbour} 16
width {harbour} {quay} 15
width {quay} {pier} 15
width {pier} {head} 15
width {head} {headout} 18
width {headout} {shore} 16
width {shore} {vila} 15
width {vila} {coast} 11
width {coast} {lane} 15

# Run-off: short where the town's houses line the lane and Vila Azul's lanes;
# grey sand on the harbour road and the coast road; wet sand along the shore;
# a narrow strip on the quay, whose bone wall drops into the bight.
verge {lane} {turn} - 3
# The cutters' timber rail starts in the lane, where karts are still on the
# straight, and runs on unbroken into the gantry's parapets.
walls {turn} {bridge} 1.0
verge {harbour} {quay} - 5
verge {quay} {pier} bone_block 3
verge {shore} {vila} wet_sand 5
verge {vila} {coast} - 2.5
verge {coast} {lane} dune_sand 6

# The plank pier, and the planked timber decks of the cutters' trestles.
surface {pier} {shore} pier_planks
surface {gantry} {out} pier_planks

items 50
items {harbour}
items {shore}
items {coast}
# Pads where a kart comes out of a slow stretch: off the spiral onto the
# harbour road, and out of Vila Azul's lanes onto the coast road. No pickups
# on the bridge: karts that took one there dropped it on the way down.
pad {out} centre 8
pad {coast} centre 8
# Crates on the inside: a market stall's crates at the corner into Vila
# Azul.
smash {vila} right 4 crates
checkpoint {bridge}
checkpoint {head}
"""

KEYS = {}
NO_BRACKETS = bool(__import__("os").environ.get("BB_NO_BRACKETS"))


def hug(rib, r, b0, b1, y0, y1, step=15.0):
    """Points round the rib from compass bearing b0 to b1 (degrees round its
    centreline, 0 north, 90 east), evenly about `step` degrees apart, heights
    linear in the angle, each `r` m from where the rib's centreline stands at
    that height."""
    n = max(1, round(abs(b1 - b0) / step))
    out = []
    for k in range(n + 1):
        t = k / n
        b = b0 + (b1 - b0) * t
        y = y0 + (y1 - y0) * t
        cx, cz, _ = ribcage.centre_at(rib, y)
        out.append((cx + r * math.sin(math.radians(b)), cz - r * math.cos(math.radians(b)), y))
    return out


def the_ribs():
    rs = [q for q in ribcage.ribs() if not q["missing"] and abs(q["z"] - RIB_Z) < 1]
    return next(q for q in rs if q["row"] == "w"), next(q for q in rs if q["row"] == "e")


def points():
    ribA, ribB = the_ribs()
    A = ribcage.centre_at(ribA, TOP)[:2]
    B = ribcage.centre_at(ribB, TOP)[:2]
    D = math.dist(A, B)
    th = math.asin((R + R_B) / D) + math.atan2(B[1] - A[1], B[0] - A[0])
    # The bridge leaves A's spiral south-east of its centre and meets B's
    # north-west of its centre: the inner tangent between the two circles.
    ba = 180 - math.degrees(th)          # bearing of the take-off point from A
    bb = 360 - math.degrees(th)          # bearing of the landing point from B
    tA = (A[0] + R * math.sin(math.radians(ba)), A[1] - R * math.cos(math.radians(ba)))
    tB = (B[0] + R_B * math.sin(math.radians(bb)), B[1] - R_B * math.cos(math.radians(bb)))
    sweepA = 360 + (360 - ba)            # anticlockwise from north to the take-off
    sweepB = 360 + (360 - bb)            # clockwise from the landing round to north
    lenA = math.radians(sweepA) * R
    lenB = math.radians(sweepB) * R_B
    grade = (TOP - Y0) / lenA
    exit_y = TOP - GRADE_B * lenB
    A0 = ribcage.centre_at(ribA, Y0)[:2]

    P = []

    def pt(x, z, y=None, note="", key=None):
        P.append((x, z, y, note))
        if key:
            KEYS[key] = len(P) - 1

    # The lane: the start straight north under the ribs.
    pt(STRAIGHT_X, 420, FLOOR, "start / finish, in the lane under the ribs, heading north", "start")
    pt(STRAIGHT_X, 380, FLOOR)
    pt(STRAIGHT_X, 360, FLOOR, "under the cutters' bridge")
    # Left between the ribs, out of the lane toward the west rib, rising a
    # little onto the cutters' landing at its foot.
    zN = A0[1] - R
    tc = (STRAIGHT_X - TURN_R, zN + TURN_R)
    for d in (25.0, 16.8, 8.4):
        pt(STRAIGHT_X, tc[1] + d, FLOOR)
    pt(STRAIGHT_X, tc[1], FLOOR, "left, out of the lane between the ribs", "turn")
    for a in (15, 30, 45, 60, 75, 90):
        pt(tc[0] + TURN_R * math.cos(math.radians(a)), tc[1] - TURN_R * math.sin(math.radians(a)), FLOOR,
           "", "toA" if a == 90 else None)
    run = tc[0] - A0[0]
    nrun = max(1, round(run / 8.4))
    for j in range(1, nrun):
        d = run * j / nrun
        pt(tc[0] - d, zN, FLOOR + (Y0 - FLOOR) * d / run)
    # The west rib: anticlockwise up round the bone.
    hA = hug(ribA, R, 0, -sweepA, Y0, TOP)
    for k, (x, z, y) in enumerate(hA[:-1]):
        if k == 0:
            pt(x, z, y, "onto the gantry: up round the west rib", "gantry")
        elif k == 24:
            pt(x, z, y, "over the way in, a turn up")
        else:
            pt(x, z, y)
    pt(*tA, TOP, "the cutters' bridge, over the lane and the start straight", "bridge")
    span = math.dist(tA, tB)
    nb = max(2, round(span / 8.4))
    for d in [span * j / nb for j in range(1, nb)]:
        u = d / span
        pt(tA[0] + (tB[0] - tA[0]) * u, tA[1] + (tB[1] - tA[1]) * u, TOP)
    hB = hug(ribB, R_B, bb - 360, 360, TOP, exit_y)
    for k, (x, z, y) in enumerate(hB):
        if k == 0:
            pt(x, z, y, "down round the east rib, clockwise", "down")
        elif k == len(hB) - 1:
            pt(x, z, y, "out of the cage east", "out")
        else:
            pt(x, z, y)
    # Out of the cage east, down the harbour road to the bight, at an even
    # grade from the spiral's foot to the quay.
    ex = P[-1]
    road = [(ex[0] + 8.4, ex[1], None, "", None), (ex[0] + 16.8, ex[1], None, "", None),
            (ex[0] + 27, ex[1] - 0.6, None, "the harbour road, east down off the ribs", "harbour"),
            (ex[0] + 27 + (446 - ex[0] - 27) / 2, ex[1] - 1.5, None, "", None), (446, 281, None, "", None), (466, 299, None, "", None)]
    quay = (479.0, 326.0)
    dist, prev = [], (ex[0], ex[1])
    for x, z, *_ in road:
        dist.append((dist[-1] if dist else 0.0) + math.dist(prev, (x, z)))
        prev = (x, z)
    total = dist[-1] + math.dist(prev, quay)
    for (x, z, _, note, key), d in zip(road, dist):
        pt(x, z, ex[2] + (29.9 - ex[2]) * d / total, note, key)
    pt(479, 326, 29.9, "down onto the bone quay", "quay")
    pt(484, 340, 29.3)
    # Left round the quay's end onto the pier, and at the pier's root left
    # again onto the shore: 26 m bends, the points about as far apart as
    # the bends' own.
    QR = 26.0
    pt(486, 392 - QR - 12, 29.0)
    qc = (486 + QR, 392 - QR)
    for a in (0, 30, 60, 90):
        pt(qc[0] - QR * math.cos(math.radians(a)), qc[1] + QR * math.sin(math.radians(a)), 29.0,
           "left, out onto the plank pier" if a == 30 else "", "pier" if a == 30 else None)
    pt(qc[0] + 12, 392, 29.0)
    pt(qc[0] + 24, 392, 29.0)
    pc = (548.0, 422.0)
    for b in (0, 22.5, 45, 67.5, 90, 112.5, 135, 157.5, 180):
        x_ = pc[0] + 30 * math.sin(math.radians(b))
        z_ = pc[1] - 30 * math.cos(math.radians(b))
        if b == 0:
            pt(x_, z_, 29.0, "round the pier head", "head")
        elif b == 180:
            pt(x_, z_, 29.0, "", "headout")
        else:
            pt(x_, z_, 29.0)
    sc = (486 + QR, 452 + QR)
    pt(sc[0] + 24, 452, 29.0, "back in along the pier's south arm")
    pt(sc[0] + 12, 452, 29.0)
    for a in (0, 30, 60, 90):
        pt(sc[0] - QR * math.sin(math.radians(a)), sc[1] - QR * math.cos(math.radians(a)), 29.0 - 0.4 * a / 90,
           "onto the shore" if a == 60 else "", "shore" if a == 60 else None)
    pt(485.5, 452 + QR + 12, 28.5)
    pt(484, 504, 28.3, "south along the shore past the pens")
    pt(481, 520, 28.3)
    pt(481, 544, 28.3)
    pt(477, 567, 28.9)
    pt(467, 588, 30.6, "up onto the point and into Vila Azul", "vila")
    pt(450, 606, 33.6)
    pt(428, 620, 36.4)
    pt(404, 628, 38.0, "through Vila Azul's tiled lanes", "lanes")
    pt(380, 633, 38.3)
    pt(356, 636, 38.3)
    pt(334, 630, 37.6, "out the west gate onto the coast road", "coast")
    pt(316, 614, 36.0)
    pt(306, 592, 33.8, "past the ermida", "ermida")
    pt(304, 568, 31.4)
    pt(301, 544, 30.2, "back into the lane under the ribs", "lane")
    pt(STRAIGHT_X, 500, FLOOR)
    pt(STRAIGHT_X, 460, FLOOR)
    info = {"A": A, "B": B, "tA": tA, "tB": tB, "lenA": lenA, "lenB": lenB, "grade": grade, "exit_y": exit_y,
            "ribA": ribA, "ribB": ribB}
    return P, info


def quarter(angle):
    """An angle (degrees from +x toward +z) as one of four 22.5-degree
    variants and a quarter-turn bearing."""
    angle %= 360
    q = int(angle // 90)
    rem = angle - 90 * q
    steps = [0, 22.5, 45, 67.5, 90]
    k = min(range(5), key=lambda j: abs(steps[j] - rem))
    if k == 4:
        q, k = q + 1, 0
    return ["00", "22", "45", "67"][k], 90 * (q % 4)


def supports(r, spans, step=10.0):
    """What carries the timber decks, every `step` m: round the ribs, a
    bracket bolted into the bone, its beams out under the deck along the line
    from the rib's centreline; where the deck is low, and off the ribs, a
    trestle bent square across the road. Nothing where another stretch of
    road is below or beside the legs."""
    out = []
    n, L = r["n"], r["L"]
    x, z, y, s = r["x"], r["z"], r["y"], r["s"]
    gnd = r["ground"]
    last = -1e9
    brackets = bents = 0
    for i in range(n):
        if not r["deck"][i] or r["tunnel"][i]:
            continue
        if s[i] - last < step:
            continue
        above = y[i] - gnd[i]
        if above < 4.0 or above > 46.0:
            continue
        rib = next((rb for a, b_, rb in spans if a <= s[i] <= b_), None)
        d = np.hypot(x - x[i], z - z[i])
        ds = np.abs((s - s[i] + L / 2) % L - L / 2)
        if rib is not None and above > 9.0 and not NO_BRACKETS:
            # The bracket's beams reach 35 m out from the centreline and its
            # struts 14 m down: nothing of the road there, lower down.
            cx, cz, _ = ribcage.centre_at(rib, y[i] - 0.75)
            ux, uz = x[i] - cx, z[i] - cz
            l2 = ux * ux + uz * uz
            tt = np.clip(((x - cx) * ux + (z - cz) * uz) / l2 * math.sqrt(l2) / 35.0, 0.0, 1.0) * 35.0 / math.sqrt(l2)
            dl = np.hypot(x - (cx + ux * tt), z - (cz + uz * tt))
            if ((ds > 25) & (dl < 4.0 + r["width"] / 2) & (y < y[i] - 1.0) & (y > y[i] - 17.0)).any():
                continue
            last = s[i]
            # One bracket, turned only in quarter turns: a structure's box
            # takes the place of any deck it overlaps, so the box is kept
            # to a thin strip along the beams and never turned diagonally.
            # The beams run along the quarter nearest the station, and hang
            # under the lowest of the deck they cross.
            bearing = int(round(math.degrees(math.atan2(z[i] - cz, x[i] - cx)) / 90.0)) % 4 * 90
            phi = math.radians(bearing)
            bx, bz = math.cos(phi), math.sin(phi)
            along = (x - cx) * bx + (z - cz) * bz
            off = np.abs(-(x - cx) * bz + (z - cz) * bx)
            under = (along > 0.0) & (along < 36.0) & (off < 2.0 + r["width"] / 2 + 1.5) & (np.abs(y - y[i]) < 12.0)
            top = min(float(y[under].min()) if under.any() else y[i], y[i]) - 1.25
            if y[i] - top > 5.0:
                continue
            # Its box, 12 m deep, clear of the space over any road below.
            box_road = (along > -2.0) & (along < 35.0) & (off < 2.0 + r["width"] / 2 + 1.5)
            if (box_road & (y - 0.75 < top) & (y + 4.5 > top - 12.0)).any():
                continue
            out.append(f"structure bb_gantry_bracket {cx:.1f} {cz:.1f} {bearing} at {top:.2f}")
            brackets += 1
            continue
        # The bent's legs stand 6.2 m either side of the road's line and
        # reach the ground: nothing of a lower road there, run-off included.
        if ((ds > 25) & (d < 7.5 + r["width"] / 2 + 1.0 + r["runoff"]) & (y < y[i] - 1.0)).any():
            continue
        last = s[i]
        dx, dz = x[(i + 1) % n] - x[i - 1], z[(i + 1) % n] - z[i - 1]
        v, bearing = quarter(math.degrees(math.atan2(dz, dx)) + 90)
        # The bent's box (12.5 m across) takes the place of any deck it
        # overlaps: its top goes under the lowest deck over it.
        box = (np.abs(x - x[i]) < 8.5) & (np.abs(z - z[i]) < 8.5) & (np.abs(y - y[i]) < 6.0)
        top = float(y[box].min()) - 0.8
        out.append(f"structure lamp_bent_{v} {x[i]:.1f} {z[i]:.1f} {bearing} at {top:.2f}")
        bents += 1
    return out, brackets, bents


def clearance(r, spans):
    """How far the deck's inner parapet stands off the bone round each rib:
    (closest, median, where), from the bone the engine lays."""
    caps = []
    for q in ribcage.ribs():
        if not q["missing"] and abs(q["z"] - RIB_Z) < 70:
            caps += ribcage.capsules(q)
    x, z, y, s, w = r["x"], r["z"], r["y"], r["s"], r["width"]
    res = []
    for a, b_, rib in spans:
        gaps = []
        for i in range(len(s)):
            if not (a <= s[i] <= b_):
                continue
            cx, cz, _ = ribcage.centre_at(rib, y[i])
            ux, uz = cx - x[i], cz - z[i]
            dd = math.hypot(ux, uz)
            ux, uz = ux / dd, uz / dd
            edge = w[i] / 2 + 1.5
            near = min(ribcage.dist_to_bone(caps, (x[i] + ux * edge, y[i] + h, z[i] + uz * edge)) for h in (-1.0, 0.5, 2.0))
            gaps.append((near, float(s[i])))
        gaps.sort()
        res.append((gaps[0][0], gaps[len(gaps) // 2][0], gaps[0][1]))
    return res


def support_clash(r, lines):
    """Every timber and iron piece of the supports (`structure` lines) against
    the space a kart can drive or fly through: over every stretch of road,
    across its width, kerbs and run-off, from the surface to 4.5 m up.
    Returns the clashes: (structure line, lap distance of the road, metres
    over the surface)."""
    import json
    from scipy.spatial import cKDTree
    V = 0.25
    lib = HERE.parent.parent / "library" / "structures"
    defs = {}
    xs, zs, ys, s = r["x"], r["z"], r["y"], r["s"]
    n = len(s)
    dx = np.roll(xs, -1) - np.roll(xs, 1)
    dz = np.roll(zs, -1) - np.roll(zs, 1)
    dl = np.hypot(dx, dz)
    dx, dz = dx / dl, dz / dl
    reach = r["width"] / 2 + 1.0 + r["runoff"]
    tree = cKDTree(np.stack([xs, zs], axis=1))
    out = []
    for line in lines:
        w = line.split()
        name, X, Z, bearing, Y = w[1], float(w[2]), float(w[3]), float(w[4]), float(w[6])
        if name not in defs:
            defs[name] = json.loads((lib / f"{name}.json").read_text(encoding="utf-8"))
        d = defs[name]
        ax, ay, az = d["anchor"]
        rot = int(((bearing % 360) + 45) // 90) % 4
        # The structure's whole box takes the place of a deck it overlaps:
        # no deck, kerbs or parapets inside it.
        sx, sy, sz = d["size"]
        corners = []
        for cx_, cz_ in ((0, 0), (sx, 0), (0, sz), (sx, sz)):
            vx, vz = cx_ - ax, cz_ - az
            for _ in range(rot):
                vx, vz = -vz, vx
            corners.append((X + vx * V, Z + vz * V))
        x0, x1 = min(c[0] for c in corners), max(c[0] for c in corners)
        z0, z1 = min(c[1] for c in corners), max(c[1] for c in corners)
        ytop, ybot = Y + (sy - ay) * V, Y - ay * V
        # The engine's gravity pass (flora.rs reseat_features) drops a
        # structure with no `base` whose foot is above the ground until it
        # sits on the ground, which would lay a bracket across the road
        # under it. Hanging pieces need a base; a trestle's foot must be
        # below the sea (26 m), so below any ground here.
        if d.get("base") is None and not d.get("level") and ybot > 25.0:
            out.append((line + " (gravity would drop it onto the ground)", 0.0, ybot))
        for i in tree.query_ball_point(((x0 + x1) / 2, (z0 + z1) / 2), math.hypot(x1 - x0, z1 - z0) / 2 + 12.0):
            e = r["width"][i] / 2 + 1.5
            for off_ in np.arange(-e, e + 0.01, 1.0):
                qx, qz = xs[i] - dz[i] * off_, zs[i] + dx[i] * off_
                if x0 <= qx <= x1 and z0 <= qz <= z1 and ys[i] - 0.75 < ytop and ys[i] + 4.5 > ybot:
                    out.append((line + " (its box)", float(s[i]), ys[i] - ytop))
                    break
        for op in d["ops"]:
            if op.get("op") != "segment":
                continue
            pts = op["points"]
            rad = op.get("radius", 1.0) * V
            for (p0, p1) in zip(pts, pts[1:]):
                L = max(1, int(math.dist(p0, p1) * V / 0.5))
                for k in range(L + 1):
                    u = k / L
                    lx, ly, lz = (p0[j] + (p1[j] - p0[j]) * u for j in range(3))
                    vx, vz = lx - ax, lz - az
                    for _ in range(rot):
                        vx, vz = -vz, vx
                    px, pz, py = X + vx * V, Z + vz * V, Y + (ly - ay) * V
                    for i in tree.query_ball_point((px, pz), float(reach.max()) + rad + 1.0):
                        along = (px - xs[i]) * dx[i] + (pz - zs[i]) * dz[i]
                        if abs(along) > 0.6:
                            continue
                        across = abs(-(px - xs[i]) * dz[i] + (pz - zs[i]) * dx[i])
                        over = py - ys[i]
                        if across < reach[i] + rad and -rad < over < 4.5 + rad:
                            out.append((line, float(s[i]), over))
    return out


def resolve(text):
    with tempfile.NamedTemporaryFile("w", suffix=".track", delete=False, encoding="utf-8") as fh:
        fh.write(text)
        tmp = fh.name
    try:
        c = tf.parse(tmp)
        return c, tf.resolve(c)
    finally:
        Path(tmp).unlink()


def main():
    P, info = points()
    lines = [HEAD.rstrip("\n"), "", "# The road, in race order."]
    for x, z, y, note in P:
        t = f"point {x:.1f} {z:.1f}" + (f" at {y:.2f}" if y is not None else "")
        lines.append(t + (f"   # {note}" if note else ""))
    base = "\n".join(lines) + "\n"
    _, r = resolve(base)
    S = [float(r["s"][i]) for i in r["at"]]
    print(f"lap {r['L']:.0f} m; spiral A {info['lenA']:.0f} m, B {info['lenB']:.0f} m at {info['grade'] * 100:.1f}%, exit {info['exit_y']:.1f}")
    for k, ((x, z, y, note), s_) in enumerate(zip(P, S)):
        if note:
            print(f"  {k:2d} S {s_:6.0f}  {x:.0f},{z:.0f}  {note}")
    at = {k_: f"{S[i_]:.0f}" for k_, i_ in KEYS.items()}
    body = base + TAIL.format(**at)
    _, r2 = resolve(body)
    spans = [(float(at["gantry"]), float(at["bridge"]), info["ribA"]), (float(at["down"]), float(at["out"]), info["ribB"])]
    b, nb, nt = supports(r2, spans)
    for (lo, med, where), name in zip(clearance(r2, spans), ("up round the west rib", "down round the east rib")):
        print(f"  {name}: inner parapet {lo:.1f} m off the bone at its closest ({where:.0f} m round), {med:.1f} m typically")
    body += ("\n# SUPPORTS: generated, under the decks every 10 m where no road is below: round the\n"
             "# ribs a bracket bolted into the bone, elsewhere and where the deck is low a trestle bent\n"
             + "\n".join(b) + "\n# END SUPPORTS\n")
    clash = support_clash(r2, b)
    print(f"  supports in the road's clear space (4.5 m over it, run-off included): {len(clash)}")
    for line, s_, over in clash[:10]:
        print(f"    {line}: {over:.1f} m over the road {s_:.0f} m round")
    if clash:
        sys.exit("a support stands in the road's clear space")
    OUT.write_text(body, encoding="utf-8", newline="\n")
    print(f"wrote {OUT.relative_to(HERE.parent.parent)} with {nb} brackets and {nt} bents")


if __name__ == "__main__":
    main()
