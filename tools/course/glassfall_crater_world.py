"""Writes worlds/glassfall_crater/chronicle.json: the world round the
Glassfall Crater kart course (tools/course/maps/glassfall.track), the east
side of Glassfall. Run it again after changing the layout below; it
rewrites the whole chronicle.

    python -I tools/course/glassfall_crater_world.py
"""

import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "worlds" / "glassfall_crater" / "chronicle.json"

SUMMIT = [400, 390]           # the cone's top (the .track's hills)
CRATER = [622, 452]           # the crater (the .track's rim and floor)
VILLAGE = [585, 655]
WHITE = [818, 212]            # the white patch round the loop
DOWN = (0.707, -0.707)        # the way the skystone was thrown: north-east


def r1(v):
    return round(v, 1)


def downrange(d, off=0.0):
    """A point d metres down the strewn field from the crater, `off` to its south-east side."""
    return [r1(CRATER[0] + DOWN[0] * d - DOWN[1] * off), r1(CRATER[1] + DOWN[1] * d + DOWN[0] * off)]


ev = []


def add(year, event, cause, **kw):
    ev.append({"year": year, "event": event, **kw, "cause": cause})


add(-1000000, "heightmap", "the land the track is laid over, fitted to the road by tools/course/track_file.py", file="ground.bin")
add(-999999, "terrain", "the old lava and ash under the forest never lie quite level", mode="add", base=0, hills=1.5, ridges=0, rough=1, vary=0.4, warp=30)

# The cone's summit: a shallow crater of scree with a cold tarn in it.
add(-12000, "volcano", "the cone that built the island, long quiet: its summit crater", at=SUMMIT, radius=60, height=3, crater_radius=18, crater_depth=7, flows=0)
add(-8500, "lake", "rain and snowmelt filling the cold crater on the summit", name="crater_tarn", at=SUMMIT, radius=11, depth=2.5, bed="ash", bank="black_sand", ragged=0.2)
add(-9000, "ashfall", "the last eruption's ash, now a pale band a metre down", **{"from": SUMMIT}, thickness=0.7, reach=320, depth=1.1, mat="ash")

# The crater: its floor is glass.
add(-600, "region", "the crater's floor: not rock but a sheet of dark glass the thing from the sky left", name="glass_bowl", at=CRATER, radius=24)
add(-599, "place", "where the body itself went in, the glass grew upward", structure="glass_spire", at=CRATER, bearing=0, poi="the glass spire")
# The strangeness: round the crater, and whole in one patch of the strewn
# field where the most skystone lies, round the loop, white through, the
# road too (the .track's `surface`). Everywhere else is ordinary green
# meadow and wood, as on Glassfall itself.
add(-590, "bloom", "the strangeness gathered on the crater and its rim", at=CRATER, radius=60, strength=0.7)
add(-590, "bloom", "the heart of the strewn field, where the skystone lies thickest: the bloom whole, everything gone white", at=WHITE, radius=70, strength=1.0)
add(-590, "bloom", "a large fragment flung wide of the strewn field, and the bloom round where it buried itself", at=[706, 752], radius=18, strength=0.8)

# Meadows: the settlers' hay meadows on the open ground, never ploughed
# again, green as the lowland round the village.
for at, rad in (([530, 560], 70), ([640, 330], 55), ([760, 420], 60), ([840, 330], 55), ([660, 560], 50)):
    add(-150, "region", "the settlers' hay meadows on the open ground, gone back to meadow", name="village", at=at, radius=rad)

# Skystone grown up out of the ground: spires of the glass beside the road.
spires = [
    (576, "left", 22, 3.5, 18, "point"),
    (636, "right", 24, 4, 24, "point"),
    (721, "left", 26, 3, 16, "point"),
    (776, "right", 24, 4.5, 22, "knobs"),
    (1016, "left", 24, 3.5, 20, "point"),
    (1076, "right", 22, 3, 15, "point"),
    (1346, "left", 22, 4, 21, "point"),
    (1416, "right", 21, 3, 17, "point"),
    (1466, "left", 22, 3.5, 19, "point"),
    (1506, "right", 22, 4, 23, "point"),
]
for s, side, off, rad, h, crown in spires:
    add(-580, "tower", "skystone grown up out of the strewn field into a spire, as the glass grows wherever the stuff from the sky is buried",
        at={"along": s, side: off}, radius=rad, height=h, crown=crown, taper=0.55, lean=1.5, bulge=0.1, flute=0.12, joints=0.4, rock="skyglass")

# The old flow's bench over the tube: frost rounds its edge.
add(-11000, "erode_rims", "rain and frost rounding the edge of the old flow's bench", depth=1.2, reach=4, gullies=0.3, min_drop=5)
# Fire on the cone's western slopes forty years ago.
add(-40, "fire", "a summer fire on the western slopes, carried north-east by the wind", at=[300, 470], radius=130, wind_bearing=40, stretch=0.6, char="charcoal", seed=61)

# Skystone Village, abandoned.
add(-150, "region", "the settlers' fields and yards round the village, gone to meadow", name="village", at=VILLAGE, radius=62)
add(-150, "town", "the settlers came for the skystone and built on the flat ground beside the river: houses round a green with the well, the mill by the water",
    name="village", at=VILLAGE, radius=48, core="village", core_frac=0, districts=["village"], gates=["quarry"], churches=0, parks=0, jetties=False, fields=0,
    footprints=False, green=True, waterfront=0, houses=["settler_house", "settler_house", "settler_longhouse", "settler_house"],
    landmarks=[{"structure": "well", "near": "market"}, {"structure": "settler_store", "near": "market"}, {"structure": "settler_smithy", "near": "anywhere"},
               {"structure": "settler_barn", "near": "edge"}, {"structure": "chapel", "near": "edge", "poi": "the chapel"}],
    kit="settler_village", region="village", late=True)
add(-90, "deposit", "the flood's silt across the village", at=VILLAGE, radius=70, thickness=0.4, mat="silt", seed=53)
add(-88, "abandon", "with the river gone the mill stood dry and the fields failed", settlement="village", seed=54)
add(-148, "sign", "the name they gave their village, on a board by the track", at={"along": 1576, "left": 20}, text=["SKYSTONE", "1796"], style="timber_sign", age=45, seed=45)
add(-143, "place", "the furnace house where the settlers tried to smelt the metal out of skystone", structure="skystone_furnace", at={"along": 40, "right": 26}, age=85, poi="the furnace house", seed=72)

# The workings on the crater rim.
add(-140, "place", "the diggers' tool shed on the crater rim", structure="quarry_hut", at=[572, 470], face=CRATER, age=88, poi="quarry shed", seed=47)
add(-139, "place", "the diggers' derrick over the shaft they sank beside the workings", structure="crater_derrick", at=[594, 512], bearing=0, age=100, poi="the diggers' derrick", seed=66)
add(-140, "sign", "a warning at the workings: the crater floor is glass", at={"along": 1166, "left": 20}, text=["WORKINGS", "KEEP OFF"], style="timber_sign", age=60, seed=48)
add(-70, "place", "the collectors' shed in the strewn field, where they sorted what they dug", structure="quarry_hut", at={"along": 896, "left": 24}, age=40, poi="the collectors' shed", seed=55)
add(-69, "place", "the open sorting shed beside it", structure="sorting_trestle", at={"along": 921, "left": 22}, age=40, seed=67)
add(-70, "place", "a barrow cart left by the sheds", structure="ore_cart", at={"along": 941, "left": 26}, age=70, seed=56)

# Names.
for name, kind, along in (
    ("Skystone Village", "village", {"from": 1556, "to": 60, "left": [-10, 120]}),
    ("The East Flank", "slope", {"from": 100, "to": 416, "left": [-20, 80]}),
    ("The Tube", "cave", {"from": 456, "to": 561, "left": [-12, 12]}),
    ("The Strewn Field", "heath", {"from": 576, "to": 1116, "right": [-60, 120]}),
    ("The Crater", "crater", {"from": 1176, "to": 1306, "left": [-10, 40]}),
    ("The Old Cart Track", "track", {"from": 1316, "to": 1556, "left": [-20, 40]}),
):
    add(1, "area", name, name=name, kind=kind, along=along)
add(1, "area", "Ash Summit", name="Ash Summit", kind="summit", at=SUMMIT, radius=90)

ev.sort(key=lambda e: e["year"])
places = {"quarry": [588, 484], "village": VILLAGE}
OUT.write_text("{\n  \"places\": " + json.dumps(places) + ",\n  \"events\": [\n" + ",\n".join("    " + json.dumps(e) for e in ev) + "\n  ]\n}\n", encoding="utf-8", newline="")
print(f"wrote {OUT.relative_to(ROOT)}: {len(ev)} events")
