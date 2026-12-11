"""Writes worlds/bonebight_bay/chronicle.json, the world round the Bonebight
Bay kart course. The towns' bounds are worked out from the track's corridor
(track.json), so no house stands on the road or its run-off, and the
cutters' bank under the foot of the gantry from the fitted land (ground.bin).
Run it after building the track:

    python -I tools/course/bonebight_gen.py
    python -I tools/course/track_file.py tools/course/maps/bonebight.track
    python -I tools/course/bonebight_world.py

world.json's own settings (sea, tide, the drift-bells over the pens) are kept
by hand in world.json.
"""
import json, math, sys
from pathlib import Path
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
W = ROOT / "worlds" / "bonebight_bay"
T = json.loads((W / "track.json").read_text(encoding="utf-8"))
line = np.array(T["line"])
N = 768

# --- corridor distance field (1 m grid) -----------------------------------
yy, xx = np.mgrid[0:N, 0:N] + 0.5


def corridor_clear(skip=()):
    """Metres outside the corridor (negative inside), leaving out the line
    points in `skip`: the stretches a town takes as its high street."""
    out = np.full((N, N), np.inf)
    for i, (x, z, y, bank, w, wall, run, flags) in enumerate(line):
        if i in skip:
            continue
        reach = w / 2 + 1 + run
        x0, x1 = int(max(0, x - reach - 8)), int(min(N, x + reach + 9))
        z0, z1 = int(max(0, z - reach - 8)), int(min(N, z + reach + 9))
        d = np.hypot(xx[z0:z1, x0:x1] - x, yy[z0:z1, x0:x1] - z) - reach
        out[z0:z1, x0:x1] = np.minimum(out[z0:z1, x0:x1], d)
    return out


clear = corridor_clear()


def street(keep):
    """The race road where `keep(x, z)` holds, as a town's fixed high
    street: its centreline every 4 m and a width taking in the road, its
    kerbs and run-off on both sides and half a metre more. Also returns
    the line points it covers."""
    idx = [i for i, p in enumerate(line) if keep(p[0], p[1])]
    # In order along the road, even where the stretch runs over the start.
    gaps = [(idx[(k + 1) % len(idx)] - idx[k]) % len(line) for k in range(len(idx))]
    k0 = (int(np.argmax(gaps)) + 1) % len(idx)
    idx = idx[k0:] + idx[:k0]
    pts = [[round(float(line[i][0]), 2), round(float(line[i][1]), 2)] for i in idx[::4]]
    if idx[-1] != idx[::4][-1]:
        pts.append([round(float(line[idx[-1]][0]), 2), round(float(line[idx[-1]][1]), 2)])
    width = max(line[i][4] / 2 + 1 + line[i][6] for i in idx) * 2 + 1.0
    return {"line": pts, "width": round(float(width), 1)}, set(idx)


def poly_mask(poly):
    from matplotlib.path import Path as MP
    p = MP(poly)
    pts = np.stack([xx.ravel(), yy.ravel()], axis=1)
    return p.contains_points(pts).reshape(N, N)


def neck(mask, a, b, half=0.6):
    ax, az = a
    bx, bz = b
    ex, ez = bx - ax, bz - az
    L2 = ex * ex + ez * ez
    t = np.clip(((xx - ax) * ex + (yy - az) * ez) / L2, 0, 1)
    d = np.hypot(xx - (ax + ex * t), yy - (az + ez * t))
    return mask | (d <= half)


def trace(mask, step=1):
    """Outer boundary of the mask's component, as a polygon."""
    import contourpy
    g = contourpy.contour_generator(x=np.arange(N) + 0.5, y=np.arange(N) + 0.5, z=np.pad(mask, 0).astype(float))
    lines = g.lines(0.5)
    best = max(lines, key=len)
    return [(float(x), float(z)) for x, z in best]


def simplify(pts, tol):
    pts = np.array(pts)
    def rdp(a, b):
        if b <= a + 1:
            return [a]
        p, q = pts[a], pts[b]
        seg = q - p
        L = np.hypot(*seg)
        sub = pts[a + 1:b]
        if L < 1e-9:
            d = np.hypot(*(sub - p).T)
        else:
            d = np.abs(seg[0] * (sub[:, 1] - p[1]) - seg[1] * (sub[:, 0] - p[0])) / L
        i = int(np.argmax(d))
        if d[i] > tol:
            return rdp(a, a + 1 + i) + rdp(a + 1 + i, b)
        return [a]
    idx = rdp(0, len(pts) - 1) + [len(pts) - 1]
    return [(round(float(pts[i][0]), 1), round(float(pts[i][1]), 1)) for i in idx]


def bounds(regions, necks, margin, keep_out=(), skip=()):
    m = np.zeros((N, N), bool)
    for poly in regions:
        m |= poly_mask(poly)
    m &= (corridor_clear(skip) if skip else clear) > margin
    for (cx, cz, r) in keep_out:
        m &= np.hypot(xx - cx, yy - cz) > r
    for a, b in necks:
        m = neck(m, a, b)
    # keep only the largest component
    from scipy import ndimage
    lab, n = ndimage.label(m)
    sizes = ndimage.sum(m, lab, range(1, n + 1))
    if n > 1:
        print("components", sorted(sizes.astype(int))[::-1][:6], file=sys.stderr)
    big = 1 + int(np.argmax(sizes))
    m = lab == big
    m = ndimage.binary_fill_holes(m)
    poly = simplify(trace(m), 1.2)
    return poly, m


def along(S, off, need):
    """A point off metres right of the road at S (negative: left), moved out
    until it is `need` m clear of the corridor."""
    L = len(line)
    i = int(round(S)) % L
    dx, dz = line[(i + 1) % L][0] - line[i - 1][0], line[(i + 1) % L][1] - line[i - 1][1]
    d = math.hypot(dx, dz)
    dx, dz = dx / d, dz / d
    sgn = 1 if off > 0 else -1
    o = abs(off)
    while True:
        x, z = line[i][0] - dz * o * sgn, line[i][1] + dx * o * sgn
        xi, zi = int(x), int(z)
        if clear[zi, xi] > need or o > 80:
            break
        o += 1.0
    # face the road: bearing toward the centreline, in quarter turns of 90
    b = (math.degrees(math.atan2(line[i][0] - x, -(line[i][1] - z))) + 360) % 360
    return round(float(x), 1), round(float(z), 1), int(round(b / 90.0) * 90) % 360


RIBS_Z = [498, 434, 370, 306, 242, 178]
ROOTS = [(300 + s * 52, z, 24.0) for z in RIBS_Z for s in (-1, 1)]


def main():
    bb_poly, bb_m = bounds(
        regions=[[(215, 135), (395, 135), (395, 262), (215, 262)]],
        necks=[], margin=8.0, keep_out=ROOTS)
    # The lane: the start straight is the town's high street, the houses
    # lining it close to the run-off on both sides between the rib roots.
    lane_st, lane_idx = street(lambda x, z: abs(x - 300.5) < 2.0 and 312.0 <= z <= 536.0)
    bw_poly, bw_m = bounds(
        regions=[[(262, 300), (340, 300), (340, 556), (262, 556)]],
        necks=[], margin=4.0, keep_out=ROOTS, skip=lane_idx)
    # Vila Azul: the race road through the point is its high street.
    va_st, va_idx = street(lambda x, z: z >= 585.0 and 338.0 <= x <= 455.0)
    be_poly, be_m = bounds(
        regions=[[(370, 290), (446, 296), (446, 470), (450, 585), (370, 585)]],
        necks=[], margin=5.0, keep_out=ROOTS)
    va_poly, va_m = bounds(
        regions=[[(326, 588), (380, 584), (432, 592), (452, 606), (488, 650), (484, 700), (440, 712), (330, 712), (312, 660)]],
        necks=[],
        margin=4.0, keep_out=[(462, 686, 11)], skip=va_idx)
    print("bonebight bounds", len(bb_poly), "pts; vila", len(va_poly), file=sys.stderr)

    ev = []
    E = ev.append
    E({"year": -1000000, "event": "heightmap", "file": "ground.bin",
       "cause": "the land the track is laid over, fitted to the road by tools/course/track_file.py"})
    E({"year": -999999, "event": "terrain", "mode": "add", "base": 0, "hills": 1.0, "ridges": 0, "rough": 0.8, "vary": 0.4, "warp": 30,
       "cause": "the dune slacks and the old beach under them were never quite level"})
    E({"year": -9000, "event": "dunes", "name": "dunes", "at": [150, 130], "radius": 150, "spacing": 42, "height": 6, "wind_bearing": 125,
       "cause": "the northern dunes, where the last of the Plain comes down into the sand: ridges combed by the north-west wind"})
    E({"year": -9000, "event": "dunes", "name": "dunes", "at": [190, 660], "radius": 120, "spacing": 40, "height": 5, "wind_bearing": 125,
       "cause": "the dunes behind the coast road, sand thrown up off the south shore"})
    E({"year": -9000, "event": "dunes", "name": "dunes", "at": [440, 160], "radius": 110, "spacing": 40, "height": 5, "wind_bearing": 125,
       "cause": "the dunes north of the harbour road, between the ribcage and the bay"})
    E({"year": -8000, "event": "region", "name": "bbay_spruce",
       "poly": [[-10, -10], [110, -10], [140, 110], [128, 300], [146, 460], [118, 640], [140, 778], [-10, 778]],
       "cause": "the Sitka spruce on the hills behind the dunes, the same forest as Ribshore's"})
    E({"year": -5000, "event": "skeleton", "name": "great", "kind": "ribcage",
       "cause": "THE RIBS: the largest titan of all came ashore on what was then the beach; the sea took its skull, spine and tail, and its ribs still stand, six pairs here a hundred metres and more high, curling in over a lane wide enough for a town",
       "path": [[300, 530], [300, 146]], "ribs": 6, "rib_height": 140, "rib_span": 34, "gap": 58, "rib_radius": 16.5, "broken": 0.0, "seed": 7020,
       "poi": "the great ribcage", "bone": "titan_bone", "marrow": "titan_marrow", "pits": "marrow_pit", "lichen": "bone_lichen", "lichen_share": 0.1,
       "wet": "bone_barnacles", "wet_depth": 5.0, "deep": "drowned_bone",
       "colony": ["bb_glass_ear_s", "bb_glass_ear", "bb_glass_ear_l"], "colony_slots": [{"glow": "glass_ear_amber"}, {"glow": "glass_ear_teal"}],
       "hang_share": 0.95, "open_under": True})
    # The cutters' bank: the track's fitted land leaves a slot where its bank
    # under the foot of the gantry meets the land left under the deck; fill
    # it, so the bank reads as one heap of sand and rubble.
    from scipy import ndimage
    gb = np.fromfile(W / "ground.bin", dtype="<f4").reshape(N, N)
    mx = ndimage.maximum_filter(gb, size=3)
    seam = (mx - gb > 2.0)
    seam[:, :180] = False; seam[:, 300:] = False; seam[:250, :] = False; seam[370:, :] = False
    zs, xs = np.nonzero(seam)
    parts = [{"from": [int(x) + 0.5, int(z) + 0.5], "to": [int(x) + 0.5, int(z) + 0.5], "width": 2.5,
              "top": round(float(mx[z, x]) - 26.0 - 0.1, 2)} for z, x in zip(zs, xs)]
    if parts:
        E({"year": 1796, "event": "earthwork", "_generated_by": "tools/course/bonebight_world.py, from ground.bin",
           "cause": "the cutters' bank: sand and bone rubble heaped round the west rib's root to carry the foot of the gantry",
           "parts": parts, "slope": 1.2})
    # The harbour, before the town so the town builds round it.
    E({"year": 1788, "event": "earthwork",
       "cause": "the quay: a wall of cut titan-bone blocks along the inner shore of the bight, its top a broad landing three metres over high water",
       "parts": [{"from": [498, 318], "to": [501, 352], "width": 5, "top": 3.0}, {"from": [501, 352], "to": [503, 386], "width": 5, "top": 3.0}],
       "slope": 0.4, "mat": "bone_block", "poi": "the bone quay"})
    E({"year": 1789, "event": "earthwork",
       "cause": "the breakwater: bone blocks heaped out from the north point of the bight to break the swell",
       "parts": [{"from": [506, 312], "to": [540, 322], "width": 6, "top": 3.4}, {"from": [540, 322], "to": [566, 346], "width": 6, "top": 3.4}],
       "slope": 0.8, "mat": "bone_block", "poi": "the breakwater"})
    harbour = [
        ("fish_house", [516, 338], 0, "the fish house on piles over the bight, off the quay"),
        ("net_shed", [510, 367], 0, "a net shed on the landing at the pier's root"),
        ("bb_bone_shed", [458, 342], 90, "the bone shed at the head of the quay, where the cut blocks wait for the boats"),
        ("bb_bone_gantry", [460, 366], 90, "a timber gantry over the bone yard at the head of the quay, lifting the cut blocks down to the boats"),
        ("bb_boat_shed", [455, 392], 90, "a boat shed on the bank above the quay, its doors to the water"),
        ("bb_boat_shed", [457, 440], 90, "a boat shed on the bank above the pier"),
        ("stockfish_rack", [452, 418], 90, "drying racks for fish and nets on the bank above the bight"),
        ("stockfish_rack", [456, 470], 90, "fish racks above the shore"),
        ("bb_tide_staff", [503, 316], 90, "the tide staff at the north end of the quay, read by the cutters before they load the boats"),
        ("whaleboat", [540, 422], 90, "a boat tied up between the pier's arms"),
        ("whaleboat", [521, 414], 80, "a boat at the pier"),
        ("whaleboat", [526, 430], 100, "a boat at the pier"),
        ("sloop", [590, 378], 60, "a fishing sloop at anchor in the bight"),
        ("whaleboat", [600, 410], 120, "a boat on its mooring off the pier head"),
        ("sloop", [566, 362], 90, "a sloop tied up along the outside of the pier's north arm"),
        ("pinky", [548, 474], 270, "a pinky bought from the Gannet Harbor fleet, alongside the pier's south arm"),
        ("whaleboat", [592, 446], 60, "a boat on its mooring off the pier head"),
        ("bb_pen", [523, 490], 90, "oyster racks and drift-bell pens in the lee of the bight"),
        ("bb_pen", [525, 520], 90, "more pens along the shore"),
        ("bb_pen", [523, 551], 100, "the last pens, toward the point"),
    ]
    for name, at, b, cause in harbour:
        E({"year": 1791, "event": "place", "structure": name, "at": at, "bearing": b, "cause": cause})
    E({"year": 1832, "event": "ribbon", "path": [[500, 505], [512, 505], [520, 512]], "kit": "oyster_walk", "height": 1.4,
       "cause": "the plank catwalk from the beach out to the pens"})
    E({"year": 1832, "event": "ribbon", "path": [[500, 536], [514, 536]], "kit": "oyster_walk", "height": 1.4,
       "cause": "a catwalk out to the southern pens"})
    E({"year": 1795, "event": "town", "name": "bonebight",
       "cause": "BONEBIGHT: the bone-cutters' camp in the shelter of the ribcage, grown into a town of cedar shingle down the lane between the rib rows: houses, bone yards and sheds, the cutters' hall at the head of the lane",
       "at": [292, 205], "radius": 220, "core": "maze", "core_frac": 0.5, "districts": ["maze", "village", "maze", "maze"],
       "gates": [[300, 132], [262, 262]], "gaps": 0.8, "gradient": False, "squares": 0, "churches": 0, "parks": 0,
       "jetties": False, "waterfront": 0, "fields": 0, "market": True, "footprints": False, "wall": False,
       "_generated_by": "tools/course/bonebight_world.py (bounds)",
       "bounds": [list(p) for p in bb_poly], "kit": "bonebight", "region": "bonebight",
       "houses": ["bb_shingle_house", "bb_shingle_cottage"], "infill": 60,
       "landmarks": [{"structure": "bb_cutters_hall", "near": "market", "poi": "the cutters' hall"},
                     {"structure": "bb_vertebra_well", "near": "market", "poi": "the vertebra well"},
                     {"structure": "bb_bone_shed", "near": "anywhere", "poi": "the bone yards"},
                     {"structure": "bb_bone_shed", "near": "edge"},
                     {"structure": "bb_crystal_hut", "near": "anywhere"},
                     {"structure": "bb_bone_shed", "near": "edge"}]})
    E({"year": 1812, "event": "town", "name": "cutters_row",
       "cause": "the Lane: Bonebight's high street, packed with the cutters' houses on both sides down between the rib rows from the cutters' bridge to the coast road, the gaps between them where the rib roots come down",
       "at": [300, 430], "radius": 130, "core": "village", "core_frac": 0.0, "districts": ["village"],
       "streets": [lane_st], "gates": [], "paths": True, "gaps": 0.4, "gradient": False, "squares": 0, "churches": 0, "parks": 0,
       "jetties": False, "waterfront": 0, "fields": 0, "market": False, "footprints": True, "wall": False,
       "_generated_by": "tools/course/bonebight_world.py (bounds)",
       "bounds": [list(p) for p in bw_poly], "kit": "bonebight", "region": "bonebight",
       "houses": ["bb_shingle_house", "bb_shingle_cottage"], "infill": 30,
       "landmarks": []})
    E({"year": 1830, "event": "town", "name": "bonebight_harbourside",
       "cause": "Bonebight outgrown the lane: cedar-shingle houses, bone yards and boat sheds spilling out of the ribcage east, round the ribs' feet and down toward the harbour",
       "at": [392, 452], "radius": 120, "core": "maze", "core_frac": 0.45, "districts": ["maze", "village", "maze"],
       "gates": [[380, 540], [420, 380], [430, 520]], "gaps": 0.5, "gradient": False, "squares": 0, "churches": 0, "parks": 0,
       "jetties": False, "waterfront": 0, "fields": 0, "market": True, "footprints": False, "wall": False,
       "_generated_by": "tools/course/bonebight_world.py (bounds)",
       "bounds": [list(p) for p in be_poly], "kit": "bonebight", "region": "bonebight",
       "houses": ["bb_shingle_house", "bb_shingle_cottage", "bb_shingle_house"], "infill": 90, "paths": True,
       "landmarks": [{"structure": "bb_bone_shed", "near": "market", "poi": "the harbourside bone yard"},
                     {"structure": "bb_boat_shed", "near": "edge", "poi": "the boat sheds"},
                     {"structure": "bb_boat_shed", "near": "edge"},
                     {"structure": "bb_bone_shed", "near": "anywhere"},
                     {"structure": "bb_bone_kiln", "near": "edge", "poi": "the bone kiln"}]})
    E({"year": 1866, "event": "town", "name": "vila_azul",
       "cause": "VILA AZUL: the Azorean families' town on the point, packed tight along its lanes, white walls covered in glazed tile, and the towers each family put up to outdo the last",
       "at": [400, 672], "radius": 90, "core": "maze", "core_frac": 0.7, "districts": ["maze"],
       "streets": [va_st], "gates": [], "gaps": 0.6, "gradient": False, "squares": 0, "churches": 0, "parks": 0,
       "jetties": False, "waterfront": 1, "fields": 0, "market": True, "footprints": True, "wall": False,
       "_generated_by": "tools/course/bonebight_world.py (bounds)",
       "bounds": [list(p) for p in va_poly], "kit": "vila_azul", "region": "vila_azul",
       "houses": ["va_house"], "infill": 60, "paths": True,
       "landmarks": [{"structure": "va_church", "near": "market", "poi": "the church of Vila Azul"},
                     {"structure": "va_market", "near": "edge", "poi": "the fish market"},
                     {"structure": "va_tower_stepped", "near": "high", "poi": "the tallest tower"},
                     {"structure": "va_tower_tall", "near": "anywhere"},
                     {"structure": "va_tower_clock", "near": "square", "poi": "the clock tower"},
                     {"structure": "va_tower", "near": "anywhere"},
                     {"structure": "va_tower_slim", "near": "anywhere"},
                     {"structure": "va_tower_twin", "near": "anywhere"},
                     {"structure": "va_tower_squat", "near": "edge"},
                     {"structure": "va_tower", "near": "edge"},
                     {"structure": "va_tower_slim", "near": "high"},
                     {"structure": "lamp_post", "near": "market"},
                     {"structure": "lamp_post", "near": "square"},
                     {"structure": "lamp_post", "near": "anywhere"},
                     {"structure": "lamp_post", "near": "anywhere"}]})
    E({"year": 1870, "event": "place", "structure": "va_windmill", "at": [462, 686], "bearing": 120, "poi": "the windmill", "age": 8,
       "cause": "the windmill on the point: a white stone tower mill with triangular canvas sails, where the town's grain is ground"})
    E({"year": 1881, "event": "place", "structure": "va_ermida", "at": {"along": 1497, "left": 21}, "poi": "the ermida",
       "cause": "the ermida: a small white wayside chapel the Azoreans built on the coast road, where travellers stop"})
    E({"year": 1990, "event": "kites", "around": [400, 668], "radius": 40, "count": 5, "height": [24, 55], "size": [1.6, 2.0],
       "cause": "a kite or two flown from the tower tops whenever there is wind"})
    # Bones and driftwood beside the roads.
    dressing = [
        ("bb_vertebra", 1457, "right", 20, "a titan vertebra weathered out of the dunes behind the coast road"),
        ("titan_tooth", 1513, "left", 23, "a tooth from the titan's jaw, rolled up the shore by some storm and left standing in the dune"),
        ("drift_pile", 1444, "left", 24, "driftwood piled where a storm left it at the foot of the dunes"),
        ("bb_drift_giant", 797, "left", 24, "a storm-thrown cedar trunk across the dune north of the harbour road"),
        ("titan_tooth", 834, "left", 27, "a tooth from the titan's jaw on the dune above the harbour road"),
        ("bb_vertebra_b", 867, "left", 19, "a smaller vertebra tipped on its side in the sand"),
        ("bb_drift_wall", 1219, "right", 27, "THE DRIFTWOOD: storm-thrown trunks heaped into a wall along the top of the shore"),
        ("bb_drift_giant", 1254, "right", 23, "a cedar trunk the storms left along the shore"),
        ("drift_log", 1179, "right", 21, "a storm-thrown spruce at the top of the beach"),
        ("bb_bone_kiln", 814, "left", 22, "the bone kiln, out on the dune edge clear of the town: offcuts of titan bone burned to ash and lime for the town's mortar"),
        ("bone_shard", 779, "right", 16, "a length of broken rib half sunk in the sand beside the harbour road"),
        ("bb_vertebra", 1424, "left", 20, "a vertebra the storms left in the dunes west of Vila Azul"),
    ]
    lib = ROOT / "library" / "structures"
    for name, S, side, off, cause in dressing:
        size = json.loads((lib / f"{name}.json").read_text(encoding="utf-8"))["size"]
        rad = math.hypot(size[0], size[2]) * 0.25 / 2
        x, z, b = along(S, off if side == "right" else -off, rad + 2.5)
        E({"year": 1900, "event": "place", "structure": name, "at": [x, z], "bearing": b, "cause": cause})
    areas = [("the Lane", 1579, 94, "the lane under the ribs, Bonebight's main street"),
             ("the Cutters' Gantry", 94, 451, "the cutters' trestle up round the west rib"),
             ("the Cutters' Bridge", 451, 581, "the bridge across the lane to the east rib"),
             ("the Harbour Road", 758, 894, "the road down off the ribs to the bight"),
             ("the Bone Quay", 894, 956, "the quay of cut bone in the bight"),
             ("the Pier", 956, 1154, "the plank pier"),
             ("the Pens", 1154, 1286, "the shore past the oyster and drift-bell pens"),
             ("Vila Azul", 1286, 1435, "the Azoreans' tiled town on the point"),
             ("the Coast Road", 1435, 1579, "the coast road north to Bonebight")]
    for name, a, b, cause in areas:
        E({"year": 1, "event": "area", "name": name, "kind": "stretch", "along": {"from": a, "to": b, "left": [-30, 30]}, "cause": cause})
    ev.sort(key=lambda e: e["year"])
    (W / "chronicle.json").write_text(json.dumps({"events": ev}, indent=1) + "\n", encoding="utf-8", newline="\n")
    print("wrote chronicle", len(ev), file=sys.stderr)
    check_road()


def check_road():
    """Build the world with the engine and stop on anything standing on the
    race road or its run-off: a town's footprint house (the track event
    reports these), or a structure the track had to take out. Needs an exe
    built after 2026-12-04, which knows the town's `streets` and makes this
    check; set BB_EXE to it (default target/release/lurelia.exe)."""
    import os, subprocess
    exe = os.environ.get("BB_EXE", str(ROOT / "target" / "release" / "lurelia.exe"))
    out = subprocess.run([exe, "--world", "bonebight_bay", "--validate"], cwd=ROOT, capture_output=True, text=True,
                         encoding="utf-8", errors="replace")
    text = out.stdout + out.stderr
    bad = [l for l in text.splitlines() if "stands on the road or its run-off" in l or "stood on the track" in l]
    for l in bad[:20]:
        print(" ", l.strip(), file=sys.stderr)
    if bad:
        sys.exit(f"{len(bad)} buildings or structures on the race road or its run-off")
    print("nothing on the race road or its run-off", file=sys.stderr)


if __name__ == "__main__":
    main()
