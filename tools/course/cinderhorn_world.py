"""Writes worlds/cinderhorn_falls/chronicle.json: the world round the Saurischia
Falls kart course (tools/course/maps/cinderhorn.track; the folder keeps its
old name). Run it again after changing the layout below; it rewrites the
whole chronicle.

    python -I tools/course/cinderhorn_world.py

The high country (the .track's plateaus) stands in the middle of the lap: a
table of mossy grey upland rock with open monkey-puzzle forest on top. The
Saur rises in a tarn on it, runs east across the bench and goes over its
front as the Veil, past the windows of the gallery the road runs through.
Round the foot is the fern jungle: the glade in the north, the Fernwood and
its oldest monkey-puzzles in the west, a horsetail marsh at the springs in
the south-west. Stacks of the upland rock that the Steps left behind when
they broke back stand close to the road.
"""

import json
import math
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "course"))
import track_file as tf  # noqa: E402

OUT = ROOT / "worlds" / "cinderhorn_falls" / "chronicle.json"
TRACK = ROOT / "tools" / "course" / "maps" / "cinderhorn.track"

# The high country's outline, as the .track's first plateau.
HIGH = [[300, 205], [380, 195], [460, 200], [515, 228], [548, 265], [560, 305], [556, 350], [548, 420], [520, 440],
        [450, 470], [380, 478], [320, 472], [280, 425], [245, 385], [212, 345], [205, 290], [220, 245], [255, 218]]
VEIL = (669.0, 393.5)          # where the Saur goes over the nose of the bench's front
TARN = (452.0, 360.0)          # where it rises, on the high country


def r1(v):
    return round(v, 1)


ev = []


def add(year, event, cause, **kw):
    ev.append({"year": year, "event": event, **kw, "cause": cause})


r = tf.resolve(tf.parse(TRACK))


def road_at(S, off):
    """A point `off` metres right of the road's line (the high country's side) at lap distance S."""
    n = r["n"]
    i = int(round(S)) % n
    a, b = (i - 2) % n, (i + 2) % n
    dx, dz = r["x"][b] - r["x"][a], r["z"][b] - r["z"][a]
    l = math.hypot(dx, dz)
    return [r1(r["x"][i] - dz / l * off), r1(r["z"][i] + dx / l * off)], (dx / l, dz / l), float(r["y"][i])


add(-1000000, "heightmap", "the land the track is laid over, fitted to the road by tools/course/track_file.py", file="ground.bin")
add(-999999, "terrain", "the old grey upland never lies quite level under the jungle", mode="add", base=0, hills=2.0, ridges=0, rough=1, vary=0.4, warp=30)

# Regions for the biomes.
add(-500000, "region", "the high country over the Steps: open monkey-puzzle forest on the upland rock", name="high_country", poly=HIGH)
add(-500000, "region", "the glade under the high country's north slope, kept open by the long-necks that browse it", name="glade",
    poly=[[250, 150], [270, 125], [320, 112], [380, 110], [440, 112], [500, 125], [530, 150], [500, 175], [440, 160], [380, 158], [300, 162]])
add(-500000, "region", "the glade under the high country's north slope, kept open by the long-necks that browse it", name="glade",
    poly=[[140, 250], [165, 200], [200, 168], [235, 145], [255, 165], [220, 200], [190, 240], [165, 270]])
add(-500000, "region", "spray from the Veil", name="spray", at=[684, 398], radius=36)
add(-500000, "region", "the horsetail marsh round the springs at the foot of the spur", name="marsh",
    poly=[[40, 330], [80, 318], [92, 350], [102, 385], [128, 420], [150, 446], [110, 468], [60, 440], [34, 390]])

# The high country's edges weather like any cliff's.
add(-900, "erode_rims", "rain and frost rounding the lip of the Steps and the high country", depth=1.5, reach=5, gullies=0.3, min_drop=6)

# The Saur: rises in a tarn on the high country, runs east across the bench
# and over its front as the Veil, into a pool, and on east out of the map.
add(-800, "lake", "the tarn on the high country where the Saur rises", name="saur_tarn", at=list(TARN), radius=14, depth=1.6, bed="river_cobbles", ragged=0.3, steep=True)
add(-790, "lake", "the plunge pool under the Veil", name="veil_pool", at=[684, 396], radius=11, depth=2.2, bed="river_cobbles", ragged=0.2, steep=True)
add(-780, "river", "the Saur, out of its tarn on the high country, east across the bench and over its front as the Veil",
    name="saur", path=[list(TARN), [488, 372], [520, 384], [552, 391], [590, 393.5], [620, 393.5], [645, 393.5], [VEIL[0], VEIL[1]], [684, 396]],
    width=11, depth=1.4, bed="river_cobbles", bank="river_gravel", meander=1.5)
add(-770, "river", "the Saur below the Veil, out of the pool and east through the jungle",
    name="saur_low", path=[[692, 398], [710, 405], [728, 410], [748, 416], [768, 420]],
    width=7, depth=1.0, bed="river_cobbles", bank="river_gravel", meander=2.0)
# (Narrow, and leaving from the pool's far side: a river cuts its banks back
# three widths from every point, and from the foot of the falls that would
# eat the cliff it comes down.)
add(-760, "moisture", "the Veil keeps the bench's foot wet", at=[684, 396], radius=60, amount=0.5)

# The springs at the foot of the spur, and the marsh they feed.
add(-700, "lake", "the spring pool at the foot of the spur", name="spring_pool", at=[70, 392], radius=9, depth=1.2, bed="river_cobbles", ragged=0.3)
add(-690, "moisture", "the springs keep the marsh wet", at=[80, 392], radius=55, amount=0.5)

# Stacks of the upland rock beside the road: outliers the Steps left standing
# when they broke back, mossy, with ferns on their ledges and trees on top.
STACK = dict(rock="stone_dark", bulge=0.15, flute=0.05, joints=0.8, ledges=10,
             ledge_plants=["tree_fern", "fern", "cycad"], ledge_vine="hanging_vine",
             crown_plants=["araucaria", "tree_fern", "cycad"], crown_count=3)
stacks = [
    (95, 24, 8, 34, "dome"),
    (178, 23, 7, 28, "knobs"),
    (292, 21, 8, 38, "flat"),
    (1179, 20, 7, 26, "dome"),
    (1301, 21, 8, 36, "knobs"),
    (1401, 19, 6, 28, "dome"),
    # Slimmer ones on the left through the Fernwood, so both sides stand up.
    (1259, -17, 4, 24, "knobs"),
    (1341, -17, 4.5, 30, "dome"),
    (1431, -17, 4, 22, "knobs"),
]
# The stacks keep to where the herds don't graze: race/course.rs puts a herd's
# k-th animal on the right for even k, left for odd, in the k-th share of its
# stretch, so check a new stack against the herd lines in the .track.
for s, off, rad, h, crown in stacks:
    at, _, _ = road_at(s, off)
    add(-850, "tower", "a stack of the upland rock, left standing when the Steps broke back", at=at, radius=rad, height=h,
        crown=crown, taper=0.3, **STACK)
# Lower blocks on the outside of the bends.
for s, off, rad, h in ((232, -24, 4.5, 8), (372, -23, 4, 7), (1219, -24, 5, 9), (1469, -23, 4.5, 8)):
    at, _, _ = road_at(s, off)
    add(-200, "tower", "a block fallen from the high country long ago, its top grown over", at=at, radius=rad, height=h,
        crown="flat", taper=0.15, bulge=0.12, flute=0.03, joints=0.8, rock="stone_dark", crown_plants=["tree_fern", "cycad"], crown_count=2)
# The rock rib the road jumps: its ends stand either side of the lip.
for off in (-18.5, 18.5):
    at, _, _ = road_at(1014, off)
    add(-850, "tower", "the rock rib that crosses the foot of the spur, cut through for the road", at=at, radius=6.5, height=15,
        crown="slope", taper=0.2, bulge=0.1, flute=0.04, joints=1.0, rock="stone_dark", ledges=6,
        ledge_plants=["fern", "cycad"], crown_plants=["cycad", "tree_fern"], crown_count=2)

# The oldest monkey-puzzles, standing over the road through the Fernwood.
for s0, s1, side in ((1224, 1309, "left"), (1339, 1439, "left"), (1224, 1439, "right")):
    add(-4000, "region", "the oldest monkey-puzzles in the Fernwood, left standing when the carters cut the road under them",
        name="titan", along={"from": s0, "to": s1, side: [12, 40]})
# Tree ferns and horsetails crowd the road down the spur.
add(-4000, "region", "the brake of tree ferns and horsetails down the spur, fed by seeps off the high country",
    name="marsh", along={"from": 1049, "to": 1129, "left": [14, 40]})

# Pteranodons nest on the face of the Steps over the trestle. The offsets put
# each nest's back edge half a metre into the face at its own height (read off
# a VG_PROBE of the built land), 7 m over the trestle. A place event's height
# is over the sea, which is 10 m.
SEA = 10.0
for s, off, top in ((650, 10.5, 65.5), (672, 11.25, 68.3), (694, 12.25, 71.0)):
    at, d, y = road_at(s, off)
    bearing = round(math.degrees(math.atan2(d[1], d[0])) % 360)   # facing out, to the left of travel
    add(-5, "place", "a pteranodon nest on a ledge in the face of the Steps, over the trestle", structure="cliff_nest",
        at=at, bearing=bearing, height=round(top - SEA, 1))
# A long-neck's mound nest in the glade.
add(-5, "place", "a long-neck's mound nest in the glade, where the herd comes back each year", structure="dino_nest", at=road_at(120, 34)[0])

# Bones.
add(-250, "skeleton", "a tyrannosaur that died on the spur, left where it fell as the country leaves its great ones",
    name="old_jaw", kind="theropod", pose="side", belly="left", skull=0.15,
    path=[[566, 205], [565, 209], [568, 212], [573, 213], [579, 212], [584, 209.5]], sink=0.3, skull_sink=0.1, broken=0.45,
    bone="old_bone", marrow="titan_marrow", pits="marrow_pit", teeth="titan_tooth", poi="Old Jaw")

# Names.
for name, kind, along in (
    ("The Glade", "meadow", {"from": 1449, "to": 150, "right": [-20, 120]}),
    ("The Spur", "slope", {"from": 150, "to": 400, "right": [-60, 90]}),
    ("The Veil", "falls", {"from": 430, "to": 500, "left": [-40, 50]}),
    ("The Gallery", "cave", {"from": 486, "to": 618, "left": [-12, 12]}),
    ("The Steps", "cliff", {"from": 629, "to": 799, "right": [-30, 40]}),
    ("The Top", "slope", {"from": 799, "to": 909, "right": [-40, 60]}),
    ("The Rib", "rock", {"from": 969, "to": 1069, "left": [-50, 50]}),
    ("The Springs", "springs", {"from": 1119, "to": 1209, "left": [-10, 70]}),
    ("The Fernwood", "forest", {"from": 1209, "to": 1449, "left": [-20, 120]}),
):
    add(1, "area", name, name=name, kind=kind, along=along)
add(1, "area", "The High Country", name="The High Country", kind="upland", at=[380, 320], radius=120)

ev.sort(key=lambda e: e["year"])
OUT.write_text("{\n  \"events\": [\n" + ",\n".join("    " + json.dumps(e) for e in ev) + "\n  ]\n}\n", encoding="utf-8", newline="")
print(f"wrote {OUT.relative_to(ROOT)}: {len(ev)} events")
