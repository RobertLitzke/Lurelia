# RIBSTRAND (`ribstrand`)

A fast lap of a grey northern coast: half a kilometre of wet beach at the water's edge under the sea stacks, a tangle of small bends through the dunes past the bones of a giant's calf, three jumps over the dune crests, and back down the beach through the middle of a titan's ribcage to the line.

Source: `tools/course/maps/ribstrand.track`, world `worlds/ribstrand/`. World size 768.0 m, biomes: rib_plain, rib_dunes, rib_blowout, rib_wrack, rib_beach, rib_shoals, rib_kelp, rib_shelf.

## Numbers (report.txt)

```
ribstrand: 1647 m round, 42 points, road 12 to 18 m, open verges
points round the lap: 0, 50, 100, 151, 201, 252, 312, 362, 404, 442, 482, 517, 547, 578, 606, 633, 662, 689, 717, 745, 773, 802, 838, 870, 910, 934, 976, 1001, 1044, 1070, 1104, 1137, 1189, 1238, 1289, 1339, 1382, 1418, 1450, 1482, 1527, 1587
tightest bends: 20 m at 549 m (340,679), 23 m at 607 m (349,623), 25 m at 691 m (423,588), 27 m at 659 m (397,607)
climb 11.0 m, lowest 27.3, highest 38.3; steepest grade 9% down at 950 m (away from the jumps)
jump at 872 m, 1.2 m over 17 m, slanted 35 deg: lands about 31 m on at full speed; closest a wheel comes to the jump in flight +0.00 m; hardest touchdown 10.1 m/s
jump at 934 m, 1.3 m over 18 m, slanted 35 deg: lands about 32 m on at full speed; closest a wheel comes to the jump in flight +0.00 m; hardest touchdown 10.0 m/s
jump at 1001 m, 1.5 m over 20 m, slanted 35 deg: lands about 31 m on at full speed; closest a wheel comes to the jump in flight +0.00 m; hardest touchdown 9.4 m/s
jump at 1070 m, 2.1 m over 24 m, slanted 35 deg: lands about 32 m on at full speed; closest a wheel comes to the jump in flight +0.00 m; hardest touchdown 10.5 m/s
pickups at 200, 820, 1330
pads at 455 centre, 1265 centre
checkpoints at 549, 1098
shapes 0, structures 0
laps 3, rivals 5, vehicle kart; a race is about 198 s
no problems
```

## Layout (.track, generated runs folded)

```
# Ribstrand: a kart circuit on a grey northern coast, after Ribshore.
# Units in metres: x east, z south, from the world's north-west corner.
# The sea is to the west. The lap runs south down the wet beach, turns
# inland through winding dunes, comes back north over a run of jumps across
# the dune crests, and drops back onto the beach, where the last straight
# runs south down the middle of a giant's ribcage to the line.
track ribstrand size 768 style shore
title RIBSTRAND
blurb A fast lap of a grey northern coast: half a kilometre of wet beach at the water's edge under the sea stacks, a tangle of small bends through the dunes past the bones of a giant's calf, three jumps over the dune crests, and back down the beach through the middle of a titan's ribcage to the line.
race laps 3 rivals 5 vehicle kart
road 14.5 bank 1.25
land 30 1.5
hour 11
lights 25

# The beach: a bench just over high water, rising to the dunes over 45 m.
plateau 27 45 -10,-10 240,-10 232,150 236,250 244,400 238,500 228,600 230,700 240,778 -10,778
# The sea floor, falling away past the waterline (sea level 26).
plateau 13 75 -10,-10 112,-10 104,150 108,250 116,400 110,500 100,600 102,700 112,778 -10,778
# The dunes rise inland toward the east.
hill 470 470 170 7
hill 520 150 120 4

# Centreline in race order. The first point is the start / finish line,
# just out of the ribcage, heading south down the beach.
point 200 300 at 27.3          # start / finish
point 202 350 at 27.3          # the Strand, bowing out with the bay
point 208 400 at 27.3
point 211 450 at 27.3
point 205 500 at 27.3
point 196 550 at 27.3
point 191 610 at 27.3
point 195 660 at 27.3          # Strand End: left, up off the beach
point 212 698 at 27.6
point 245 714 at 28.4
point 285 712
point 318 702                  # the Dune Tangle: small bends over the ridges
point 339 680 1.0
point 340 650
point 349 623 0.8
point 372 610 1.0
point 400 606
point 422 590 0.8
point 431 564
point 441 538 0.6
point 461 518
point 480 497
point 489 462                  # the Jumps: north over the dune crests
point 488 430 0.6              # crest: lip 1
point 488 390 -0.9             # down the back of it, where karts land
point 487 366 0.6              # crest: lip 2
point 488 324 -0.9
point 487 299 0.7              # crest: lip 3
point 487 256 -0.9
point 486 230 0.8              # crest: lip 4, the big one
point 486 196 -0.2
point 478 164                  # Tail Bend: left, back toward the sea
point 452 120
point 414 88
point 366 72
point 316 70
point 274 74
point 240 86 at 28.6           # Shore Bend: left, down onto the beach
point 215 106 at 27.6
point 203 135 at 27.3          # into the ribcage
point 200 180 at 27.3
point 200 240 at 27.3

# The beach is wet sand from Shore Bend through the ribs and down to
# Strand End, its run-off too.
surface 1440 420 wet_sand
verge 1440 420 wet_sand 8
materials verge dune_sand

# The Jumps: four lips on the dune crests, each curving up from level and
# falling away down a slip face behind, turned 35 degrees to lie along
# them (the dunes' wind blows toward 145), the road dipping between.
jump 872 1.2 17 35
jump 934 1.3 18 35
jump 1001 1.5 20 35
jump 1070 2.1 24 35       # the big one, half as high again

items 200
items 820
items 1330
# Pads where a kart is slow enough to feel them: out of Strand End and
# out of Tail Bend.
pad 455 centre 8
pad 1265 centre 8

# Width: 14.5 m. The Strand is wide wet beach; the Dune Tangle narrow
# between the ridges, and the jumps as they were (wider, a kart off the
# outside of a lip comes down off the road); Tail Bend at the base; the
# ribcage straight between the giant's ribs as it was.
width 0 360 18
width 510 1110 12
width 1480 1600 12
```

## The world round it (chronicle.json digest)

Event types: tower x6, place x6, area x6, dunes x2, skeleton x2, heightmap x1, terrain x1, region x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: the dune slacks and the beach were never quite level
- `region kelp`: the kelp beds round the stacks
- `dunes dunes`: the southern dunes: sand blown off the beach by the north-west wind and heaped into ridges
- `dunes dunes`: the northern dunes, behind the giant's bones, broader and lower
- `tower`: a sea stack, the last of a headland the waves cut back: a blade of black basalt, split along its joints, its top sloping off
- `tower`: a sea stack, the last of a headland the waves cut back: a broad block, flat on top, its walls cracked into slabs and its foot strewn with what fell off them
- `tower`: a sea stack, the last of a headland the waves cut back: a needle, all that is left of a stack that fell, leaning off the swell
- `tower`: a sea stack, the last of a headland the waves cut back: two horns of rock with a sea arch between them, where the swell found a soft bed and went through
- `tower`: a sea stack, the last of a headland the waves cut back: a fin, thin as a wall end on and long side on
- `tower`: a sea stack, the last of a headland the waves cut back: the broken stump of one, a few metres of rock in a skirt of boulders
- `skeleton titan`: THE RIBS: all that is left of a titan that came ashore here, lying along the top of the beach; the sea and the storms took its skull, spine and tail, and its ribs still stand in two rows seventy metres high, curling in over the sand between them
- `skeleton calf`: THE CALF: one of the giants' own young, fifty metres long, curled in the dunes the way it died
- `place bone_shard` (x2): a bone carried into the dunes by some storm nobody remembers
- `area the Calf`: the calf
- `area the Stacks`: the sea stacks
- `place titan_tooth` (x4): TEETH: a tooth from the titan's jaw, rolled up and down the beach by storms and left standing in the sand
- `area the Ribs`: the titan's ribcage, the last straight down the middle of it
- `area the Strand`: the wet beach the race runs down
- `area the Dune Tangle`: the bends through the dunes
- `area the Jumps`: the run north over the dune crests
