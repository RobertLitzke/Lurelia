# VERMILION MESA (`vermilion`)

A figure-eight in red rock country: a broad sweep along a canyon floor, switchbacks up a ravine of aspens, a run through the pines on top of the mesa, a plunge through the boulders and a long tunnel through the mesa's foot.

Source: `tools/course/maps/vermilion.track`, world `worlds/vermilion/`. World size 768.0 m, biomes: red_desert, talus_slope, slickrock, arch_country, mesa_pines, aspen_draw, boulder_fall, canyon_floor, lake_bed.

## Numbers (report.txt)

```
vermilion: 1939 m round, 48 points, road 12.5 to 17 m, open verges
points round the lap: 0, 71, 141, 211, 268, 318, 361, 397, 439, 473, 501, 528, 557, 587, 628, 654, 680, 712, 747, 781, 814, 859, 905, 957, 1014, 1064, 1087, 1115, 1136, 1173, 1213, 1253, 1291, 1328, 1367, 1410, 1457, 1502, 1544, 1586, 1631, 1674, 1710, 1748, 1786, 1826, 1867, 1904
tightest bends: 18 m at 501 m (625,304), 21 m at 656 m (562,427), 28 m at 532 m (600,321), 28 m at 470 m (650,320)
climb 32.8 m, lowest 29.2, highest 62.0; steepest grade 12% down at 1336 m
crossing at 272,340: 30.5 m between the roads
tunnel 1642 to 1838 m, 196 m long, 6 m high; the track's land covers 196 m of it, 1642 to 1837
checkpoints at 646, 1293
shapes 0, structures 2
laps 3, rivals 3, vehicle kart; a race is about 233 s
no problems
```

## Layout (.track, generated runs folded)

```
# Vermilion Mesa: a figure-eight in red rock country (FORMAT.md).
#
# The first loop runs counter-clockwise round the mesa: out of the tunnel
# onto the floor of Vermilion Canyon, east along it on a broad flat arc,
# up the switchbacks in Aspen Draw on the mesa's east face, and west
# across the top through the pines. Over the tunnel the road leaves the
# mesa's west spur on a steep descent through fallen blocks, and the
# second loop runs clockwise round the arch valley north of the spur and
# back south into a long tunnel through the mesa's foot, under the road
# it has just driven.

track vermilion size 768 style redrock
title VERMILION MESA
blurb A figure-eight in red rock country: a broad sweep along a canyon floor, switchbacks up a ravine of aspens, a run through the pines on top of the mesa, a plunge through the boulders and a long tunnel through the mesa's foot.
race laps 3 rivals 3 vehicle kart
road 14.5
materials verge red_sand
land 30 1.5
hour 15.5

# The canyon floor and the arch valley: not quite level.
hill 470 560 90 -1         # a shallow dip in the canyon floor under the Vermilion Cliffs
hill 150 220 70 1.5       # a low rise in the middle of the arch valley
hill 110 470 80 2         # the floor rising toward the west end of the canyon

# The Rockfall: a broad fan of fallen caprock under the west end of the
# spur, 17 m over the floor, which the descent runs down.
plateau 47 45 226,300 228,392 186,402 150,372 120,330 100,290 94,252 112,236 150,250 192,268

# Vermilion Mesa, 32 m over the canyon floor, its cliffs falling over 5 m.
# The main body, a north-east arm that is the north wall of Aspen Draw, and
# the west spur the tunnel goes through, one outline. The draw (east of
# x 545 between z 280 and 440) and the slope west of the spur are left out:
# the road climbs onto the mesa there on ramps.
plateau 62 5 222,305 228,276 244,256 268,244 298,240 318,236 327,206 345,174 380,158 421,150 470,153 514,165 548,182 581,204 621,211 652,225 661,249 641,268 601,273 566,277 541,291 559,321 563,360 548,379 521,385 511,410 501,437 451,446 391,451 341,441 314,426 296,433 272,437 246,429 228,413 219,385 223,361 225,322

# The road, in race order.
point 330 502               # start / finish on the canyon floor, heading east
point 400 510
point 470 514
point 540 510
point 595 495
point 635 465
point 655 428 at 31         # the foot of Aspen Draw: one even climb from here
point 657 392 at 34.2
point 656 350 at 37.9
point 648 317 at 40.9       # hairpin A, turning left
point 625 304 at 43.4
point 602 317 at 45.7
point 594 345 at 48.3
point 594 375 at 51.0
point 586 415 at 54.6       # hairpin B, turning right
point 564 427 at 56.9
point 542 415 at 59.2
point 534 385 at 62         # the top of the draw, onto the mesa
point 533 350 at 62
point 522 318 at 62
point 495 300 at 62         # west across the mesa top through the pines
point 450 298 at 62
point 405 306 at 62
point 355 320 at 62
point 300 336 at 62         # the mesa top ends here
point 250 342 at 60.5       # over the tunnel, easing over the top: one even drop from here
point 228 341 at 58.3       # the edge of the spur
point 200 337 at 55.5       # the descent through the Rockfall
point 180 332 at 53.5
point 148 312 at 49.9
point 122 282 at 46.0
point 106 246 at 42.1
point 99 208 at 38.4
point 104 172 at 34.8
point 126 140 at 31         # the foot of the descent; the arch valley, clockwise round to the tunnel
point 162 118
point 208 110
point 252 120
point 283 148
point 292 188
point 282 232 at 31
point 263 270 at 31         # level from here to past the south portal
point 252 305 at 31         # into the tunnel under the mesa
point 250 342 at 31         # under the mesa road
point 251 380 at 31
point 258 420 at 31         # out onto the canyon floor
point 278 455 at 31
point 300 485

# The climbs onto and off the mesa: the land is built up to the road, so
# neither climb is on a deck.
ramp 345 730 30
ramp 1070 1372 30

# The tunnel through the foot of the mesa, from the north face of the spur
# to its south face, lit and lined in the style's laid red stone, the road
# level at 31 all the way through. The mesa road crosses over its middle.
# The approach cuts eat about 20 m into each end, so the land covers
# about 150 m of it and the rest stands out as lined galleries.
tunnel 1642 1838 6

# Bends that bots took too fast and ran wide: the left turn off the
# canyon floor into the draw, the right-hand curve at the top of the
# descent, the left turn into the valley at its foot, the left turn
# onto the mesa at the top of the climb, and the curve out of the
# tunnel onto the canyon floor. Banked harder.
bank 270 380 2.2
bank 440 530 2.5         # hairpin A
bank 600 690 2.5         # hairpin B
bank 700 800 2
bank 1090 1230 2.2
bank 1330 1470 2.2
bank 1845 1935 2.2

# Two natural arches over the road, turned across it: a broad one spanning
# the canyon floor, and a slender one in the arch valley the second loop
# runs round (natural_arches.py).
structure road_arch_broad along 150 right 0 90
structure road_arch_slender along 1500 right 0 90

# Width: 14.5 m. The canyon floor is wide; the mesa top narrower through
# the pines, from past the corner onto it; the arch valley wide again; the
# tunnel as it was, a little wider than the base.
width 1880 360 17
width 820 1015 12.5
width 1380 1610 16
width 1610 1870 16
```

## The world round it (chronicle.json digest)

Event types: place x24, tower x19, mesa x9, canyon x6, region x5, area x5, escarpment x2, spires x2, heightmap x1, terrain x1, erode_rims x1, lake x1, river x1, moisture x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: the canyon floor and the mesa top were never quite level
- `escarpment`: the Vermilion Cliffs: the wall of the old bench, which the creek cut back as it wound round the foot of the mesa
- `escarpment`: the north rim of the basin, lower than the Vermilion Cliffs
- `mesa`: a butte on the east side of Aspen Draw, cut off from the mesa by the creek's old course
- `mesa`: the broken end of the west spur, south of the descent
- `mesa`: the broken end of the west spur, north of the descent
- `canyon` (x6): a side canyon cut back into the rim by flash floods off the bench
- `erode_rims`: frost and flash floods rounding every cliff top
- `region mesa_top`: the soil that gathered on the mesa top, where the pines took hold
- `region draw`: Aspen Draw, kept damp by the spring under its north wall
- `region boulders`: the rockfall under the west end of the spur, where the road comes down
- `region arches`: the arch valley: fins of pale sandstone north of the spur, worn through
- `region arches`: the open floor west of the spur, where the canyon meets the arch valley
- `mesa`: a fin of pale sandstone left between two joints
- `place window_twin`: two windows worn through the fin
- `mesa`: a fin west of the tunnel
- `place window_span`: a window worn through the fin
- `mesa`: a fin at the west end of the valley
- `place window_tall`: a tall slot worn through the fin
- `mesa`: a bench of bare slickrock in the valley
- `mesa`: slickrock on the floor west of the spur
- `mesa`: a ledge of slickrock on the canyon floor
- `lake pond`: the pool the spring's creek has scoured at the mouth of the draw
- `river aspen_creek`: Aspen Creek: water that sank through the mesa top comes out under the north arm of the draw and runs down to the pool
- `place boulder`: blocks fallen from the cliff over the spring
- `place red_boulder`: blocks fallen from the cliff over the spring
- `moisture`: the spring keeps the draw damp
- `spires`: hoodoos worn out of a soft bed at the foot of the Vermilion Cliffs
- `spires`: hoodoos at the west end of the valley, under the rockfall
- `place free_arch`: a free-standing arch in the middle of the valley, the fin round it long gone
- `place arch_span`: a broad arch north of the valley road
- `place arch_double`: a fin pierced twice
- `place arch_ribbon`: a ribbon of an arch, the next to fall
- `place arch_young`: a young arch, the hole just through
- `place arch_pothole`: a dome with a pothole worn through it
- `place free_arch`: an arch on the floor west of the spur, seen from the tunnel mouth
- `place arch_high_window`: a tall fin under the Vermilion Cliffs with a window high in it
- `place slickrock_dome`: a dome of slickrock between the road and the mesa
- `place slickrock_dome`: a dome of slickrock on the canyon floor
- `place slickrock_dome`: a dome of slickrock in the valley
- `tower` (x11): a block of the spur's caprock, fallen and rolled
- `tower` (x8): a block of the spur's caprock that came to rest beside the line the road now takes
- `place red_boulder` (x6): rockfall
- `place rock_outcrop` (x2): rockfall
- `area Vermilion Canyon`: the canyon floor
- `area Aspen Draw`: the switchbacks
- `area Vermilion Mesa`: the mesa top
- `area The Rockfall`: the descent
- `area Arch Valley`: the arch valley
