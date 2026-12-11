# THORNPAN DELTA (`thornpan_delta`)

A red sandstone gorge above the delta: down the floor past the falls, one and a half turns up a timber ramp round the Lamp, a trestle bridge high over the gorge, a jump off the step and back down a timber gallery on the gorge wall, under the bridge again. The flood comes down the gorge as the race goes on.

Source: `tools/course/maps/thornpan.track`, world `worlds/thornpan_delta/`. World size 768.0 m, biomes: thorn_veld, lamp_terrace, thorn_gorge_floor, flood_meadow, gallery_forest, pan_floor, delta_shallows.

## Numbers (report.txt)

```
thornpan_delta: 1711 m round, 60 points, road 13 to 18 m, walls up to 1.2 m
points round the lap: 0, 40, 80, 116, 147, 174, 201, 236, 257, 278, 300, 321, 343, 364, 386, 407, 429, 450, 471, 493, 514, 536, 557, 579, 600, 622, 654, 688, 722, 756, 790, 826, 862, 898, 934, 970, 998, 1026, 1055, 1086, 1124, 1165, 1210, 1252, 1286, 1323, 1358, 1394, 1430, 1466, 1502, 1532, 1550, 1567, 1583, 1599, 1616, 1632, 1649, 1679
tightest bends: 24 m at 1565 m (464,206), 26 m at 1637 m (407,208), 29 m at 1599 m (436,189), 31 m at 254 m (302,450)
climb 42.6 m, lowest 20.4, highest 63.0; steepest grade 15% down at 917 m (away from the jumps)
crossing at 405,346: 40.2 m between the roads
crossing at 374,451: 23.0 m between the roads
crossing at 324,455: 24.6 m between the roads
crossing at 281,427: 25.0 m between the roads
crossing at 297,379: 25.0 m between the roads
crossing at 347,382: 24.5 m between the roads
crossing at 448,371: 19.0 m between the roads
885 m on decks
jump at 898 m, 1 m over 12 m: lands about 59 m on at pad speed; closest a wheel comes to the jump in flight +0.02 m; hardest touchdown 11.6 m/s
pickups at 40, 700, 1060, 1400
pads at 790 full, 880 full
dip 100 to 140 m, 0.7 m deep
flood 100 to 140 m, by lap -9, -0.35, -0.55 m on the road at its ends
herd 10 to 150 m: zebra 8
herd 175 to 255 m: giraffe 4
herd 1010 to 1220 m: elephant 3
checkpoints at 570, 1140
shapes 0, structures 51
laps 3, rivals 5, vehicle kart; a race is about 205 s
no problems
```

## Layout (.track, generated runs folded)

```
# Thornpan Delta: the gorge above the delta, where the Thorn comes off the
# Kaalveld. Units in metres: x east, z south.
#
# The Thorn has cut a gorge 42 m deep into red sandstone on its way down to
# the delta. Halfway down, an old meander of the river looped round a block
# of harder rock; when the river cut through the neck of the loop it left
# the block standing on its own in the dry loop, a tower 68 m high: the
# Lamp, where the delta's herders lit the fire that warned them a flood was
# coming. The ox-wagon road to the Kaalveld used it as its pier: a timber
# ramp winds up round it from the gorge floor, and a trestle bridge carries
# the road from its top across the gorge to Lamp Block, the high ground
# east of the river. From there the road drops off the step onto the lower
# bench and comes back down the gorge's east wall on a timber gallery, under
# its own bridge, to the foot of the falls.
#
# Race order: south down the gorge floor from the foot of the falls (start),
# under the bridge and the gallery; right into the dry loop and one and a
# half turns up round the Lamp, clockwise, over the foot of the ramp; off
# the top onto the trestle bridge, east over the gorge and over the gallery,
# straight across Lamp Block and off the step over a kicker (pads right
# across the run-up and the ramp) down a landing hill to the lower bench;
# round the bench under the step, onto the gallery and down it north, under
# the bridge a second time, round the hairpin past the falls and onto the
# floor. The flood comes down the gorge during the race: the dip where the
# floor road crosses the river's overflow is dry on lap 1, a ford on lap 2
# and deeper on lap 3.
track thornpan_delta size 768 style savanna
title THORNPAN DELTA
blurb A red sandstone gorge above the delta: down the floor past the falls, one and a half turns up a timber ramp round the Lamp, a trestle bridge high over the gorge, a jump off the step and back down a timber gallery on the gorge wall, under the bridge again. The flood comes down the gorge as the race goes on.
race laps 3 rivals 5 vehicle kart
road 14 bank 1.3
land 20 1.5
hour 16.5
shoulder 6
materials verge red_sand deck timber_frame wall timber_frame

# The land. The lower bench, east of the gorge, 30 m over the floor.
plateau 50 2.5 485,-20 788,-20 788,640 485,640
# The Kaalveld's own edge: a wall 38 m over the bench along its east side,
# and the tableland rising north of the falls, so the gorge country is
# closed in on every side the road looks toward.
plateau 88 4 728,-20 788,-20 788,660 728,660
plateau 80 6 -20,-20 788,-20 788,40 -20,40
# The west side and the north rim in four terraces, 32, 42, 52 and 62 m, each
# stepped back from the gorge's west wall and from the dry loop round the
# Lamp (the old meander, a circle 70, 79, 88 and 98 m round the Lamp's centre,
# 320,413). The gorge head is the north rim at about z 140, where the Thorn
# comes over.
plateau 32 2.5 -20,-20 600,-20 600,144 486,146 470,150 437,154 404,152 386,160 386,389.7 379.5,376.1 370.2,364.2 358.6,354.6 345.2,347.7 330.7,343.8 315.7,343.1 300.8,345.7 286.9,351.3 274.4,359.9 264.1,370.8 256.4,383.8 251.6,398 250,413 251.6,428 256.4,442.2 264.1,455.2 274.4,466.1 286.9,474.7 300.8,480.3 315.7,482.9 330.7,482.2 345.2,478.3 358.6,471.4 370.2,461.8 379.5,449.9 386,436.3 386,640 -20,640
plateau 42 2.5 -20,-20 600,-20 600,139 486,141 470,145 437,149 404,147 381,155 381,362.8 369,351 354.8,342.1 339,336.3 322.3,334 305.5,335.3 289.4,340.2 274.7,348.3 262,359.3 252,372.8 245,388.2 241.4,404.6 241.4,421.4 245,437.8 252,453.2 262,466.7 274.7,477.7 289.4,485.8 305.5,490.7 322.3,492 339,489.7 354.8,483.9 369,475 381,463.2 381,640 -20,640
plateau 52 2.5 -20,-20 600,-20 600,134 486,136 470,140 437,144 404,142 376,150 376,345.1 360.2,334.7 342.6,327.9 323.9,325.1 305,326.3 286.8,331.5 270.2,340.5 255.8,352.8 244.4,367.9 236.5,385.1 232.5,403.5 232.5,422.5 236.5,440.9 244.4,458.1 255.8,473.2 270.2,485.5 286.8,494.5 305,499.7 323.9,500.9 342.6,498.1 360.2,491.3 376,480.9 376,640 -20,640
plateau 62 2.5 -20,-20 600,-20 600,129 486,131 470,135 437,139 404,137 371,145 371,329.3 352.3,320.5 332.1,315.7 311.4,315.4 291,319.4 272,327.6 255.1,339.6 241.1,354.8 230.7,372.7 224.2,392.4 222,413 224.2,433.6 230.7,453.3 241.1,471.2 255.1,486.4 272,498.4 291,506.6 311.4,510.6 332.1,510.3 352.3,505.5 371,496.7 371,640 -20,640
# Lamp Block, east of the gorge, level with the top of the Lamp; its east
# edge is the step down to the lower bench. A side gully cuts back into its
# west face where the bridge lands, down to the bench's level, so the
# bridge's abutment stands back from the gallery passing under it.
plateau 62 2.5 485,-20 600,-20 600,470 485,470 485,414 514,402 516,340 485,328

# The road, in race order.
point 405 282 at 22.4             # start / finish on the gorge floor, heading south
point 405 322 at 22
point 405 362 at 21.6             # under the trestle bridge and the gallery
point 404 398 at 21.3
point 397 428 at 21               # right, into the old meander round the Lamp
point 380 448 at 20.6
point 354 457 at 20.4
point 320 454 at 20.4             # the foot of the spiral, round the Lamp clockwise
point 299.5 448.5 at 22.7
point 284.5 433.5 at 25
point 279 413 at 27.3
point 284.5 392.5 at 29.6
point 299.5 377.5 at 32
point 320 372 at 34.3
point 340.5 377.5 at 36.6
point 355.5 392.5 at 38.9
point 361 413 at 41.2
point 355.5 433.5 at 43.5
point 340.5 448.5 at 45.8
point 320 454 at 48.1             # over the foot of the spiral, a lap of the Lamp up
point 299.5 448.5 at 50.4
point 284.5 433.5 at 52.8
point 279 413 at 55.1
point 284.5 392.5 at 57.4
point 299.5 377.5 at 59.7
point 320 372 at 62               # the top: off the Lamp onto the trestle bridge
point 352 371 at 62               # the bridge over the gorge
point 386 371 at 62
point 420 371 at 62
point 454 371 at 62
point 488 371 at 62               # the run-up across Lamp Block
point 524 371 at 62
point 560 371 at 62
point 596 371 at 62               # the lip
point 632 371 at 58               # falling 12% under the flight
point 668 371 at 54
point 694 382 at 51               # the lower bench, under the step
point 707 406 at 50
point 703 434 at 50
point 684 458 at 50
point 652 478 at 50
point 612 490 at 50
point 568 494 at 50
point 526 490 at 50
point 496 474 at 49.8             # onto the gallery along the gorge's east wall
point 472 446 at 47.5
point 467 412 at 45
point 467 376 at 42               # under the bridge again
point 467 340 at 39
point 467 304 at 36
point 467 268 at 33
point 467.5 238 at 30.6
point 467.5 220 at 29.2           # the hairpin round the foot of the falls
point 463.3 204.2 at 28.4
point 451.8 192.7 at 27.6
point 436 188.5 at 26.8
point 420.2 192.7 at 26
point 408.7 204.2 at 25.2
point 404.5 220 at 24.4
point 405 250 at 23.4

# The jump off the step. A straight 280 m run-up from the top of the Lamp
# over the bridge and across Lamp Block; a row of pads across the road on
# the block and another on the ramp, so every kart reaches the lip on both;
# the road falling away 14% under the flight down onto the lower bench. The land
# is built up and cut down to the road from the ramp to the bench, so the
# step's cliff stands either side of the landing.
pad 790 full 8
pad 880 full 8
jump 898 1.0 12 boost
ramp 870 1010 10
# Off the hairpin onto the floor: the road on built-up land, not a deck,
# once it is past the river.
ramp 1620 20 8

# The flood: where the floor road crosses the river's overflow channel. Dry
# on lap 1, a ford on lap 2, deeper on lap 3.
flood 100 140 -9 -0.35 -0.55 dip 0.7

# Timber: the ramp round the Lamp, the bridge and the gallery are planked.
surface 260 790 pier_planks
surface 1288 1540 pier_planks

# The herds come down to the river at the end of the rains: zebra beside the
# gorge floor, off the road (on it, they stood in a pile past the start line); giraffe in the dry
# loop under the ramp; elephants on the lower bench.
herd 10 150 zebra 4 18 16 -1
herd 175 255 giraffe 3 26 26 26
herd 1010 1220 elephant 2 24 24 24

# Low walls where the road comes off the bench onto the gallery, before
# the gallery's own parapets start: the bench edge drops 30 m to the floor.
walls 1270 1330 1.2

# No banking: every point has an `at` height, which leaves the road flat
# across (and decks are laid level across anyway). The spiral's 41 m radius
# and the hairpin's 31 m are taken without it.

items 40
items 700
items 1060
items 1400

# Width: 14 m. The start straight and the hairpin wide; the bridge and the
# gallery narrower, timber decks between parapets; the run-up, kicker and
# landing one width.
width 1649 60 16
width 1532 1649 18
width 622 790 13
width 830 1010 16
width 1290 1532 13

# BENTS: generated, one under each deck pillar station
# [51 `structure lamp_bent_*` lines folded here, generated by a script; the first was: structure lamp_bent_45 293.8 444.4 90 at 22.72]
# END BENTS
```

## The world round it (chronicle.json digest)

Event types: tower x23, region x6, area x6, lake x5, river x4, place x3, moisture x2, heightmap x1, terrain x1, erode_rims x1, path x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: sandstone never weathers quite level
- `region tp_terraces` (x4): the terraces round the dry loop, along the gorge's west wall and under its head
- `region tp_floor`: the gorge floor, scoured by the floods
- `region tp_floor`: the floor of the dry meander loop round the Lamp
- `tower lamp_terrace`: the core of the old meander: a block of harder sandstone the Thorn looped round, left standing when the river cut through the neck of the loop
- `tower` (x13): a pinnacle of the caprock, left standing where the joints round it weathered out
- `tower` (x3): a pillar of the old meander's outer bank, left standing on the terrace
- `tower` (x6): a block fallen from the gorge wall
- `erode_rims`: flash floods rounding the rim of the gorge
- `lake thorn_pool`: the plunge pool under Thorn Falls
- `river thorn`: the Thorn, coming off the Kaalveld into its gorge, and on down the floor to the delta
- `lake first_pan`: the first pan of the delta, where the Thorn spreads out and sinks into the sand
- `lake loop_pool`: the pool the bay falls have worn into the floor of the dry loop
- `river kwena`: the Kwena stream, off the west tableland and down the terraces into the dry loop in three falls
- `lake step_pool`: the pool under the step falls on the lower bench
- `river step_spring`: a spring under Lamp Block's caprock, spilling over the step
- `lake wall_pool`: the pool under the Kaalveld wall
- `river wall_fall`: a stream off the Kaalveld, over the wall above the lower bench
- `path`: the overflow channel the flood takes across the floor
- `moisture`: the falls keep the gorge head damp
- `moisture`: spray from the loop falls
- `place termite_mound` (x3): a termite mound
- `area Thorn Gorge`: Thorn Gorge
- `area The Lamp`: The Lamp
- `area Lamp Block`: Lamp Block
- `area The Lower Bench`: The Lower Bench
- `area The Gallery`: The Gallery
- `area Thorn Falls`: Thorn Falls
