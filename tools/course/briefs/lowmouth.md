# LOWMOUTH BAYOU (`lowmouth_bayou`)

A humid summer morning in the delta, fog on the water: the levee top with the river below, a jump across the breach, blind bends through the cane, railless boardwalks over the cypress swamp and a jump where they have fallen in.

Source: `tools/course/maps/lowmouth.track`, world `worlds/lowmouth_bayou/`. World size 768.0 m, biomes: bottomland, levee, cane_field, cypress_swamp, backwater_flats, lowmouth_village, sawgrass, hammock.

## Numbers (report.txt)

```
lowmouth_bayou: 1242 m round, 42 points, road 12 to 17 m, open verges
points round the lap: 0, 50, 100, 146, 185, 223, 269, 305, 334, 349, 365, 383, 393, 414, 449, 500, 550, 593, 633, 672, 708, 743, 778, 813, 844, 877, 919, 952, 983, 1008, 1031, 1041, 1053, 1074, 1095, 1126, 1150, 1167, 1181, 1196, 1211, 1227
tightest bends: 21 m at 1167 m (178,699), 22 m at 811 m (476,527), 23 m at 1198 m (153,684), 23 m at 846 m (442,531)
climb 4.9 m, lowest 28.6, highest 33.5; steepest grade 12% down at 352 m (away from the jumps)
79 m on decks
jump at 346 m, 1.2 m over 12 m: lands about 35 m on at full speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 10.6 m/s
jump at 1039 m, 1.1 m over 12 m: lands about 31 m on at full speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 10.2 m/s
pickups at 60, 520, 1000
pads at 312 centre
smashables: cane at 640 +8.5, cane at 700 +8.5, cane at 815 -8.5, cane at 840 -8.5
checkpoints at 414, 828
shapes 1, structures 0
laps 3, rivals 5, vehicle kart; a race is about 149 s
no problems
```

## Layout (.track, generated runs folded)

```
# Lowmouth Bayou: a serpentine through the delta, folding back on itself
# the way the old channel does. Units in metres: x east, z south.
#
# North up the parish street by St. Anne's, between its houses; east along
# the top of the levee with the river below; down the levee's slumped end
# and over the breach, where the Marrow broke through; south into the cane,
# every corner blind; west through the back swamp on cypress boardwalks with
# no rails over shallow water, and over the gap where they have fallen in;
# and through the mud and round past the Belle Marrow and the tombs to the
# line.
#
# The water in both gaps is the world's own, 0.35 m deep over a bed a kart
# drives across and out of: coming down short costs a splash and a little
# speed, never a stop.
track lowmouth_bayou size 768 style bayou
title LOWMOUTH BAYOU
blurb A humid summer morning in the delta, fog on the water: the levee top with the river below, a jump across the breach, blind bends through the cane, railless boardwalks over the cypress swamp and a jump where they have fallen in.
race laps 3 rivals 5 vehicle kart
road 14.5 bank 1.2
land 30 0.8
hour 8

# The Marrow, deep, south of the levee; the back swamp, shallow, in the
# south-west; the breach channel cutting north through the levee.
plateau 20 20 160,300 700,300 700,420 560,400 420,396 300,398 160,404
plateau 28.7 14 210,600 460,600 470,720 210,720
plateau 21 6 356,380 394,380 394,510 356,510

# The parish street, north.
point 150 640                  # start / finish
point 150 590
point 152 540
point 160 495
# Up onto the levee and east along its top.
point 180 462 at 31.5
point 214 446 at 33.5
point 260 440 at 33.5
point 296 440 at 32            # the levee slumps toward the breach
point 325 440 at 30.4
point 340 440 at 30.2          # just past the lip
point 356 440 at 28.65         # the bed, under the river
point 374 440 at 28.65
point 384 440 at 29.4          # out of the water
point 405 440 at 29.5
point 440 441 at 31.2
point 490 444 at 33
point 540 452 at 33.5
# Down off the levee into the cane.
point 576 474 at 32
point 592 510
point 586 548
point 560 572
point 526 572
point 500 548
point 474 526
point 444 530
point 424 556
# West into the back swamp on the boardwalks.
point 400 590 at 31
point 372 608 at 31.4
point 344 622 at 31.4
point 322 632.6 at 31.2
point 301 642.8 at 30.2
point 292 647.2 at 30.1        # just past the lip
point 281 652.5 at 28.65       # the swamp's bed, under the water
point 262 661.7 at 29.35       # out of the water
point 243.2 670.8 at 29.55
point 216 684 at 30.2
# Round past the Belle Marrow to the line.
point 194 694.5 at 30
point 178 699.3 at 30
point 164 695.5 at 30
point 153.8 685.3 at 30
point 150 671 at 30
point 150 655 at 30

# The levee: built up on its own bank, the river below on the right.
ramp 160 610 20
# The breach: a kart off the pad lands dry on the far side, and one
# without it comes down in the last of the shallows.
pad 312 centre 8
jump 346 1.2 12

# The cane: on the inside of the blind bends, a wall of cane a kart can
# slice through, a little slower, and see round next lap.
smash 640 right 8.5 cane 7
smash 700 right 8.5 cane 7
smash 815 left 8.5 cane 7
smash 840 left 8.5 cane 7

# The boardwalks: cypress planks with no rail, over shallow water. Fall
# off and drive out up a log.
walls 905 1140 -1
add ramp 322 638.6 340 642.6 w 28.6 31.1 mat weathered_planks drive
# Where they have fallen in: full speed clears the gap.
jump 1039 1.1 12

# Mud, where the road comes off the swamp: short of the last bend and the
# grid, which want their grip.
surface 1102 1134 delta_mud

items 60
items 520
items 1000

# Width: 14.5 m on the parish street. The levee and the breach are 12 m:
# the river is below the levee, and the lip and landing are laid for that
# width. The cane and the boardwalks keep their 12 m: the cane's corners
# are blind, and a kart that comes onto a railless deck off a wider road
# runs off its edge. The last bend is wide.
width 150 420 12
width 590 1140 12
width 1145 1245 17
# Short run-offs, so the parish's houses stand close to the street and the
# tombs inside the last bend.
verge 1150 140 - 4
```

## The world round it (chronicle.json digest)

Event types: place x27, area x6, heightmap x1, terrain x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: rolling over the fitted land
- `place drowned_church`: St. Anne of the Marrow, its square tower over the parish street
- `place raised_tombs`: the whitewashed tombs above the ground
- `place raised_tombs`: more of the tombs
- `place cane_store`: the parish store, at the line
- `place mire_chapel`: the parish hall, across from the store
- `place shotgun_double` (x2): a house on the parish street
- `place creole_cottage` (x3): a house on the parish street
- `place cane_cottage` (x4): a house on the parish street
- `place cane_cottage_b` (x2): a house on the parish street
- `place juke_joint`: the juke joint, lamplit early
- `place mire_school`: the parish school
- `place bait_shop`: the bait shop, on the way to the river
- `place cane_cottage_b`: a house by the line
- `place cane_cottage`: a house by the last bend
- `place shotgun_double`: a house by the last bend
- `place sugar_mill_ruin`: the sugar house on the high ground behind the levee
- `place ghost_steamboat`: the Belle Marrow, lying where the flood left her on the old channel's bank
- `place cypress_knees` (x3): cypress knees out of the black water
- `area the Parish`: the Parish
- `area the Levee`: the Levee
- `area the Breach`: the Breach
- `area the Cane`: the Cane
- `area the Back Swamp`: the Back Swamp
- `area the Belle Marrow`: the Belle Marrow
