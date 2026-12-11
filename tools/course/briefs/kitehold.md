# KITEHOLD ROCK (`kitehold_rock`)

A blustery spring day on the grass plain: a long straight into the wind, a spiral round the black rock to the kite town on its top, and a kite glide off its edge back down to the plain.

Source: `tools/course/maps/kitehold.track`, world `worlds/kitehold_rock/`. World size 768.0 m, biomes: kh_plain, kh_ribbon, kh_ribbon_orange, kh_ribbon_red, kh_dogtown, kh_copse, kh_cliff, kh_town, kh_sunflower_gold, kh_flax_gold.

## Numbers (report.txt)

```
kitehold_rock: 1875 m round, 52 points, road 13 to 17 m, open verges
points round the lap: 0, 60, 120, 180, 210, 240, 270, 300, 349, 391, 435, 460, 485, 510, 535, 560, 585, 610, 636, 679, 720, 763, 785, 807, 828, 849, 892, 924, 961, 997, 1034, 1071, 1107, 1144, 1180, 1217, 1253, 1274, 1292, 1316, 1344, 1372, 1389, 1419, 1458, 1507, 1562, 1617, 1670, 1721, 1775, 1824
tightest bends: 20 m at 1278 m (356,337), 35 m at 958 m (453,298), 41 m at 772 m (275,247), 46 m at 1219 m (358,393)
climb 42.7 m, lowest 30.0, highest 72.7; steepest grade 14% down at 1477 m (away from the jumps)
crossing at 482,327: 31.8 m between the roads
115 m on decks
jump at 1389 m, 0.7 m over 10 m: lands about 31 m on at full speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 7.5 m/s
pickups at 150, 800, 1600
glide 1385 to 1700 m:  0.3
thermal at 546,398, 26 m across, lift 11
wind 20 to 320 m:  6 toward 180 deg, gusts of 2 s
wind 400 to 720 m:  5 toward 90 deg, gusts of 2.6 s
wind 930 to 1250 m:  7 toward 90 deg, gusts of 1.6 s
smashables: crates at 1276 +4.5
checkpoints at 620, 1300
shapes 0, structures 0
laps 3, rivals 5, vehicle kart; a race is about 225 s
no problems
```

## Layout (.track, generated runs folded)

```
# Kitehold Rock: a lollipop on the windy grass plain. Units in metres:
# x east, z south, from the world's north-west corner.
#
# The stick is a long straight west across the plain into the wind, and
# north up its west side. The head spirals up the outside of the basalt
# plug three quarters of the way round, crosses the kite town on its top,
# and leaves the east edge over a lip, where the kart opens a kite and
# glides out over the plain. A dust devil off the sun-warmed rock south of
# the glide lifts a kart that banks into it: more hang time, a bigger kick
# on landing, against the lower, quicker dive straight down onto the road.
# No pads: the wind, the slope and the glide do their work.
track kitehold_rock size 768 style basalt
title KITEHOLD ROCK
blurb A blustery spring day on the grass plain: a long straight into the wind, a spiral round the black rock to the kite town on its top, and a kite glide off its edge back down to the plain.
race laps 3 rivals 5 vehicle kart
road 15.5 bank 1.3
land 30 2
hour 13

# The plain rolls. Knolls 55 m off the road, on alternate sides, rise as
# grass banks from the edge of its run-off, with mills, cairns and oaks on
# their tops; broader downs stand behind them, highest at the world's
# edges, so there is always a slope beside the road and a skyline behind
# it. Inside the loop they stay low, well under the glide.
# South of the start straight.
hill 470 566 31 8
hill 384 679 32 8
hill 292 566 30 8
hill 540 705 60 16
hill 420 712 45 10
hill 300 702 55 14
hill 190 700 50 13
hill 660 680 45 11
# West of the climb north, and inside it.
hill 118 540 32 9
hill 225 470 28 7
hill 116 410 32 9
hill 228 362 26 7
hill 66 470 60 18
hill 78 330 55 15
hill 60 610 50 14
hill 130 215 60 16
# North of the run east to the rock.
hill 280 192 32 8
hill 344 204 30 7
hill 268 302 24 6
hill 300 130 70 16
hill 430 175 60 14
hill 560 210 70 16
# East of the dive.
hill 730 500 30 9
hill 742 440 50 14
hill 736 570 45 12
hill 700 345 45 12
# The downs at the corners of the world.
hill 40 40 120 24
hill 730 60 110 22
hill 40 740 110 20
hill 740 740 100 20
# Inside the loop, south of the rock.
hill 330 500 50 9
hill 450 545 45 8
hill 565 505 50 9

# The plug: a basalt rock 42 m over the plain, sheer all round, the town on
# its top south of the street and towers on the rim north of it. Its rim
# bays in and out away from the road; the chronicle weathers it further.
plateau 72 4 400,309 409,311 417,308 425,312 431,309 440,309 446,313 450,315 457,324 461,331 463,337 466,345 466,360 463,366 467,371 466,376 459,383 458,389 452,396 433,406 407,406 388,396 374,376 374,344 386,324
# A level top on the Straight Mill's knoll, so the mill stands on it
# without cutting a pad into the slope.
plateau 42.6 14 383,677 397,677 397,689 383,689
# The top steps up in tiers from the street: the town on the street's
# level, a basalt bastion over the spiral on the west rim, and the crown
# over the south rim, 8 m over the street, for the kite tower and the
# flyers' terrace.
plateau 76 4 376,356 390,356 394,370 392,386 386,394 376,378
plateau 80 4 400,392 440,392 449,398 433,406 407,406 393,398

# The plain, west across it into the wind.
point 560 620                  # start / finish
point 500 622
point 440 624
point 380 624
point 350.1 623.2 1.5          # moguls: gentle humps in the plain road
point 320 622
point 290.1 620.9 0.8
point 260 618
point 214 602
point 186 572
point 174 530
point 171.2 504.8 1.7          # moguls up the west side, into the gusts
point 170 480
point 169.6 454.9 1.8
point 170 430
point 170.5 404.9 1.8
point 172 380
point 175.0 355.1 1.4
point 180 330
point 196 290
point 226 262
point 266 248
point 288.1 247.4 1.2          # moguls on the run east to the rock
point 310 250
point 330.2 255.1 0.6
point 350 262
point 390 278 at 30
# The spiral round the plug, climbing.
point 420 290 at 31.4
point 455 299.4 at 35.4
point 480.6 325 at 39.3
point 490 360 at 44
point 480.6 395 at 48.7
point 455 420.6 at 53.3
point 420 430 at 58
point 385 420.6 at 62
point 359.4 395 at 66.3
point 350 360 at 70.2
# Onto the top and through the kite town.
point 354 340 at 71.6
point 368 330 at 72
point 392 328 at 72
point 420 332 at 72
point 446 340 at 72
point 462 346 at 72            # the lip
# The dive: down the plug's tail, over the spiral on a bridge, to the plain.
point 492 352 at 69.4
point 530 356 at 64.4
point 578 368 at 57.6
point 626 394 at 50.6
point 662 436 at 43.6
point 678 486 at 36.6
point 674 536 at 31.6
point 650 584 at 30
point 610 612 at 30

# The spiral is a ramp of earth and rock built up round the plug; the dive
# comes down the plug's tail on the land, but crosses the spiral on a
# bridge.
ramp 924 1253 18
ramp 1450 1790 20

# The lip at the town's east edge, and the glide off it: a kart that leaves
# the ground here floats down at 0.3 of its weight until it lands.
jump 1389 0.7 10
glide 1385 1700 0.3
# The dust devil off the sun-warmed rock, south of the glide.
thermal 546 398 26 11 30

# The wind: across the plain straight, up the west side, and hardest on
# the spiral, in gusts the dust streaks give away a beat early.
wind 20 320 6 180 2.0
wind 400 720 5 90 2.6
wind 930 1250 7 90 1.6

smash 1276 right 4.5 crates
checkpoint 620
checkpoint 1300
items 150
items 800
items 1600

# Width: 15.5 m. Wide on the plain into the wind; the spiral round the
# plug narrower, a cliff on its outside; the kite town narrowest, between
# its houses; the dive back down to the plain wide.
width 0 350 17
width 930 1250 14
width 1274 1385 13
width 1420 1840 17

# Short run-offs where the town's houses line the street, and round the
# spiral, whose inside is the rock they stand on.
verge 930 1253 - 4
verge 1274 1385 - 2.5
```

## The world round it (chronicle.json digest)

Event types: place x25, region x22, tower x17, area x4, kites x3, flags x2, heightmap x1, terrain x1, erode_rims x1, town x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: rolling over the fitted land: the Plain's long swells, rising to downs at the world's edges
- `erode_rims`: frost and rain on the Rock and the old earth ramp round it: the lips rounded, gullies cut back into the tops along the basalt's joints
- `tower` (x5): a column of the Rock's basalt standing proud of its face, split along its joints
- `tower` (x12): a buttress of basalt columns on the outer face of the spiral, its top under the road
- `region copse` (x8): a copse on the knoll: oaks and rowan in the wildflowers, in the same gold grass as the Plain
- `region ribbon_purple` (x4): an old stream bed buried under the ash, still carrying water under the grass: a wandering band of flowers through the gold
- `region ribbon_red` (x3): an old stream bed buried under the ash, still carrying water under the grass: a wandering band of flowers through the gold
- `region ribbon_orange` (x3): an old stream bed buried under the ash, still carrying water under the grass: a wandering band of flowers through the gold
- `area the Plain`: the Plain
- `area the Rock`: the Rock
- `area Kitehold`: Kitehold
- `area the Glide`: the Glide
- `place basalt_boulder` (x10): a block fallen from the face above
- `place kh_wind_tower`: a wind tower on the north rim, over the spiral
- `place kh_kite_tower`: the kite tower on the north rim, where the flyers launch into the wind off the plain
- `place kh_kite_tower`: the kite tower on the crown over the south rim, the tallest thing on the Rock
- `place kite_terrace`: the flyers' terrace on the crown, launching out over the spiral
- `place kite_memorial_wall`: the wall of kites flown for the dead, on the crown
- `place kh_tower_mill`: the mill on the west bastion, over the spiral
- `town kitehold`: KITEHOLD: the wind town on the Rock, built up the top in tiers from the street to its crown over the south rim: stone and timber houses round a flagged plaza, kite towers and windcatchers over the roofs, mills on the rim
- `flags`: the mast's flag lines, staked out round the plaza
- `flags`: flags strung from roof to roof and tower to tower, up the tiers and across the street to the north rim
- `kites`: kites flown from the town every day there is wind, straining sideways in the gusts
- `kites`: kites flown from the kite towers on the north rim and the crown, and from the bastion mill, out over the spiral
- `kites`: kites flown from the mills on the knolls
- `place kh_tower_mill`: a tower mill on the knoll south of the long straight, grinding the farms' barley
- `place kh_tower_mill`: a tower mill on the knoll north of the road to the Rock
- `place kh_tower_mill`: a tower mill on the down east of the dive
- `region sunflower`: a sunflower field below the Rock, grown for oil, head high by midsummer
- `region flax` (x2): a flax field for the town's linen and kite cloth, sky-blue in flower
- `region sunflower`: a sunflower field along the run east to the Rock
- `place cloth_cairn` (x6): a cairn on the knoll, cloth tied to its pole for the wind
