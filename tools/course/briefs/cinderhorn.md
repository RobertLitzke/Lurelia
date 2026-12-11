# CINDERHORN FALLS (`cinderhorn_falls`)

Round Saurischia's young volcano: through a lava tube behind Ember Falls, up across the cone's shoulder under a glowing vent, a jump off the young lava's levee, past the hot springs and back through the fern forest, where the long-necks wander onto the road.

Source: `tools/course/maps/cinderhorn.track`, world `worlds/cinderhorn_falls/`. World size 768.0 m, biomes: sau_fernwood, sau_brake, sau_glade, sau_titan, sau_ash, sau_lava, sau_cinder, basalt_crater, sau_spray, seabed.

## Numbers (report.txt)

```
cinderhorn_falls: 1550 m round, 40 points, road 10 to 17 m, walls up to 1.2 m
points round the lap: 0, 50, 100, 148, 198, 245, 294, 335, 375, 418, 456, 484, 510, 532, 557, 581, 604, 625, 652, 686, 725, 763, 803, 841, 875, 908, 958, 1008, 1058, 1093, 1124, 1157, 1194, 1232, 1272, 1313, 1358, 1407, 1456, 1505
tightest bends: 38 m at 556 m (630,419), 45 m at 607 m (591,450), 46 m at 1156 m (115,367), 50 m at 872 m (345,529)
climb 32.4 m, lowest 43.6, highest 76.0; steepest grade 15% up at 1212 m (away from the jumps)
tunnel 486 to 609 m, 123 m long, 6.5 m high; the track's land covers 115 m of it, 487 to 601; the rest stands out of the land as a lined gallery
jump at 1005 m, 1.2 m over 12 m: lands about 64 m on at pad speed; closest a wheel comes to the jump in flight +0.03 m; hardest touchdown 11.8 m/s
pickups at 60, 330, 770, 1300
pads at 945 full, 975 full
herd 1380 to 1500 m: brachiosaurus 1
herd 200 to 330 m: diplodocus 1
loop at 92 m, 16 m radius, coming down 11 m to the right: ridden 70 to 142 m, 176 m of ribbon, from -0.2 to 32.3 m on the line where it starts
loop at 826 m, 14 m radius, coming down 10 m to the right: ridden 806 to 874 m, 159 m of ribbon, from -0.0 to 28.3 m on the line where it starts
checkpoints at 517, 1033
shapes 145, structures 0
laps 3, rivals 5, vehicle kart; a race is about 186 s
no problems
```

## Layout (.track, generated runs folded)

```
# Cinderhorn Falls: a lap round Cinderhorn, the young volcano in Saurischia's
# south-west. Units in metres: x east, z south.
#
# Cinderhorn's cone stands out of the Fernwood, 215 m at its summit, 185 m
# over the forest round it; the necks of older vents stand beside the road. Long before its last eruption an
# old flow ran east off the cone and set as a bench of black rock 25 m high,
# its front a cliff. Inside it the lava drained out of its own crust and
# left a tube, open at the front and in the flow's south side, and a spring
# off the cone's cinders runs down the flow's top and goes over the front as
# Ember Falls, right in front of the tube's mouth. Three hundred years ago a
# vent opened high on the cone's south-west shoulder and sent a tongue of
# lava down the flank toward the west edge; it is still not cold, and its
# cracks glow. The cone road goes round the whole of it: the carters cut it
# through the tube because the bench is too steep to go round on the cone's
# side, and the scoria for its surface comes from the little cinder cones on
# the lower slopes.
#
# Race order: east along the glade under the north side of the cone (start),
# round the loop, over the spur of the north-east shoulder and down toward the flow's front;
# into the tube's north mouth and along the gallery behind Ember Falls, the
# water coming down past its windows; round in the tube and up out of its
# south mouth; climbing across the cone's south shoulder, the highest road
# on the lap, under the vent; down the long straight across the young lava,
# over the jump off its far levee; past the hot springs at the foot and back
# north through the Fernwood to the glade. The cone is always on the right.
track cinderhorn_falls size 768 style cinderhorn
title CINDERHORN FALLS
blurb Round Saurischia's young volcano: round a loop in the glade, through a lava tube behind Ember Falls, up across the cone's shoulder under a glowing vent, a jump off the young lava's levee, past the hot springs and back through the fern forest, where the long-necks wander onto the road.
race laps 3 rivals 5 vehicle kart
road 14 bank 1.3
land 30 2
hour 16.5
shoulder 6
lights 25
materials verge cinders

# The cone, four bells one on another so its sides steepen toward the top:
# 215 m at the summit, about 100 at 100 m out, 75 at 150, 60 at 200 and 47
# at 270, where the lap runs round its foot. Its crater is the world's.
hill 384 384 300 30
hill 384 384 170 40
hill 384 384 95 45
hill 384 384 52 70
# Small cinder cones on the lower slopes, where the scoria is dug.
hill 420 140 26 20
hill 150 300 24 16
hill 214 214 22 12
# The Fernwood's own rolling, west and north of the cone.
hill 86 258 70 13
hill 176 172 55 10
hill 250 60 60 6
hill 565 150 80 12

# The old flow: a bench of basalt 72 m high running east off the cone, its
# front a cliff over the forest. Ember Falls goes over the front at z 395.
# A spur of it runs north beside the tube's north mouth.
plateau 72 3 548,360 572,352 600,355 628,350 651,353 651.5,330 659,322 665,346 659,372 650,392 653,410 648,428 636,442 610,446 586,446 562,448 548,440

# The road, in race order.
point 330 92                     # start / finish in the glade, heading east
point 380 90
point 430 91
point 478 92
point 522 114                    # over the spur of the north-east shoulder
point 562 140
point 598 172
point 626 202
point 640 240
point 642 282 at 46               # down toward the flow's front, the falls ahead
point 642 320 at 47.2
point 640 348 at 47.7              # into the tube's north mouth
point 638.5 374 at 48            # the gallery behind Ember Falls
point 637 396 at 48.4
point 630 420 at 49.8
point 614 438 at 52            # round in the tube and up
point 594 449 at 54.4
point 574 455 at 56.4            # out of the south mouth
point 550 467 at 59.8
point 522 486 at 64              # climbing across the cone's south shoulder
point 488 505 at 69
point 452 518 at 72.5
point 414 529.5 at 75.6
point 376 529.5 at 76            # the highest road on the lap, straight and level for the loop
point 342 529 at 76
point 312 516 at 74.5            # the top of the straight down the young lava
point 271 487 at 70.5
point 230 458 at 66            # the jump off the far levee
point 189 430 at 61
point 160 410 at 56.5
point 135 391 at 52.5
point 114 366 at 49.5            # the foot, by the hot springs
point 106 330
point 106 292                    # over the Fernwood's rises
point 116 254
point 136 218
point 166 184
point 202 152
point 242 124
point 286 102

# The tube: bored through the old flow from its north mouth to its south
# mouth, lined in basalt, glow-worms on its roof.
tunnel 486 609 6.5 mat cave_rock portal lava_crust
materials light glowworm_ceiling
width 400 500 17
# Wing walls the carters built either side of the north mouth, so a cart
# coming down the slope runs into the tube and not into the rock beside it.
walls 400 487 1.2
width 500 630 15

# TUBE: generated by tools/course/cinderhorn_tube.py; edit that, not these lines.
# The vault: the lining's roof carved away into the old flow's own rock.
# [136 `carve prism` lines folded here, generated by a script; the first was: carve prism 51.88 52.95 629.7,363.7 629.3,370.7 648.6,371.8 648.9,364.8]
# Glow-worms on the vault.
add box 636.3 367.6 639.5 370.8 57.04 58.24 mat glowworm_ceiling
add box 636.2 381.6 639.4 384.8 57.23 58.43 mat glowworm_ceiling
add box 635.3 395.6 638.5 398.8 57.53 58.73 mat glowworm_ceiling
add box 632.4 409.3 635.6 412.5 58.22 59.42 mat glowworm_ceiling
add box 626.3 421.8 629.5 425.0 59.20 60.40 mat glowworm_ceiling
add box 616.7 432.0 619.9 435.2 60.51 61.71 mat glowworm_ceiling
add box 605.5 439.9 608.7 443.1 61.92 63.12 mat glowworm_ceiling
# Openings in the east wall, behind Ember Falls.
carve section x 643.5 658 401.0,51.92 400.7,52.77 397.3,53.36 395.0,54.17 389.9,54.07 385.8,53.92 381.1,53.99 378.9,53.26 375.1,52.75 373.2,51.92 376.5,51.18 377.6,50.38 381.7,50.03 385.9,49.98 390.2,49.62 394.2,49.92 397.8,50.39 401.3,51.03
carve section x 643.5 658 410.1,51.94 410.6,52.53 409.9,52.97 409.2,53.37 408.3,53.72 407.3,53.34 406.4,53.26 405.6,52.96 405.4,52.43 404.7,51.94 405.0,51.35 405.7,50.95 406.3,50.45 407.3,50.56 408.2,50.49 409.2,50.44 409.8,50.95 410.6,51.33
# END TUBE

# The jump: the far levee of the young lava, where the flow's edge set as a
# ridge. A straight run down from the shoulder, a row of pads right across
# the road twice on the way, the road falling away under the flight.
# The loop in the glade: the carters' joke, a ring of the old flow's rock
# stood on end, that the road goes round inside. The long-necks walk under it.
loop 92 16 jog 11 width 9
# The road narrows to the loop's own width onto it.
width 50 92 10
# The second loop, on the shoulder's summit: the highest road on the lap
# goes over on its back against the sky, the young lava below it.
loop 826 14 jog 10 width 9
width 788 826 10
pad 945 full 8
pad 975 full 8
jump 1005 1.2 12 boost

items 60
items 330
items 770
items 1300

# The long-necks: one brachiosaurus that browses the glade by the start,
# one diplodocus on the north-east shoulder. Each walks out across the road
# on one lap of the three.
herd 1380 1500 brachiosaurus 1 30 0 34
herd 200 330 diplodocus 1 30 34 0
```

## The world round it (chronicle.json digest)

Event types: path x25, tower x21, region x10, area x9, lake x3, volcano x2, earthwork x2, vent x2, heightmap x1, terrain x1, erode_rims x1, river x1, moisture x1, pahoehoe x1, spring x1, skeleton x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: old lava and cinders never lie quite level under the forest
- `region cinder`: the cone's bare cinders, too loose and too young for the forest to hold
- `region ash`: ash from the last eruption, blown north-east over the forest and still grey three centuries on
- `region glade` (x2): the glade under the cone's north side, kept open by the long-necks that browse it
- `region spray`: spray from Ember Falls
- `region titan` (x3): the oldest monkey-puzzles in the Fernwood, left standing when the carters cleared the road under them
- `volcano`: Cinderhorn's crater, and the gullies the rain has cut in the cinders below its rim
- `region crater`: Cinderhorn's crater
- `erode_rims`: rain and frost rounding the edge of the old flow's front
- `tower` (x8): the neck of an old vent: the basalt that set in its throat, left standing when the cinder cone round it washed away
- `lake ember_pool`: the plunge pool under Ember Falls
- `lake ember_pond`: Ember Pond, where the stream from the falls spreads out in the forest
- `river ember`: the Ember, a spring where the rain that soaks into the cone's cinders comes out on the old flow's top, over its front at Ember Falls and out into the forest
- `moisture`: the falls keep the foot of the old flow wet
- `volcano`: the vent of the last eruption, a spatter cone high on the south-west shoulder
- `region lava`: the young lava, run off the vent toward the west edge three hundred years ago
- `pahoehoe lava`: the young lava's skin: ropes, lobes and pressure ridges, cracked where it cooled
- `earthwork` (x2): the young lava's far levee, where the flow's edge set while the middle ran on
- `path` (x25): lava still running in a channel down the middle of the flow, three hundred years on
- `vent`: steam and fumes off the crater floor
- `vent`: fumes from the vent of the last eruption
- `lake steam_pool`: the hot pool at the head of the springs
- `tower` (x4): a hornito: a chimney of spatter built where gas burst up through the young lava's crust
- `spring`: hot springs at the cone's western foot, where the rain that soaks into the cone comes back up warm
- `skeleton cinderjaw`: a tyrannosaur caught by the ash of the last eruption, uncovered by the rain since
- `tower` (x3): a block of the old flow's crust, rafted out onto the ash
- `tower` (x2): a block fallen from the old flow's front
- `tower` (x4): a spatter rampart from a vent that opened on the shoulder and closed again
- `area The Glade`: The Glade
- `area Ashfall`: Ashfall
- `area Ember Falls`: Ember Falls
- `area The Tube`: The Tube
- `area Cinderhorn Shoulder`: Cinderhorn Shoulder
- `area The Young Lava`: The Young Lava
- `area Steamwells`: Steamwells
- `area The Fernwood`: The Fernwood
- `area Cinderhorn`: Cinderhorn
