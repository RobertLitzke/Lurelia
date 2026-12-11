# JADEWATER CAVES (`jadewater_caves`)

The pilgrim way of the Order of the Lantern round a bay of limestone towers: a tunnel of bowed bamboo, a jump over the sill between two glowing cenotes, a tide flat that floods lap by lap, and a causeway through two towers and a gate cut in the Lantern Rock, down a switchback cut in its face to the shore.

Source: `tools/course/maps/jadewater.track`, world `worlds/jadewater_caves/`. World size 768.0 m, biomes: jade_shallows, eelgrass_flats, lime_beach, karst_jungle, karst_pinnacle, bamboo_gorge, bamboo_forest, jungle_temple, glow_cenote, reef_flat, lagoon, motu.

## Numbers (report.txt)

```
jadewater_caves: 1625 m round, 71 points, road 13 to 18 m, walls up to 1 m
points round the lap: 0, 40, 80, 120, 145, 170, 197, 222, 250, 278, 306, 332, 358, 387, 416, 442, 464, 482, 500, 520, 543, 566, 587, 609, 633, 657, 681, 700, 716, 731, 736, 744, 748, 762, 774, 788, 812, 831, 853, 876, 899, 924, 948, 973, 998, 1022, 1044, 1063, 1082, 1100, 1118, 1135, 1154, 1174, 1194, 1214, 1233, 1252, 1271, 1289, 1309, 1332, 1362, 1387, 1417, 1447, 1477, 1512, 1546, 1576, 1602
tightest bends: 17 m at 1251 m (544,630), 17 m at 1290 m (545,665), 21 m at 1618 m (235,596), 22 m at 785 m (584,367)
climb 16.4 m, lowest 11.6, highest 28.0; steepest grade 14% down at 725 m (away from the jumps)
267 m on decks
tunnel 882 to 916 m, 34 m long, 6.5 m high; the track's land covers none of it; the rest stands out of the land as a lined gallery
tunnel 958 to 988 m, 30 m long, 6.5 m high; the track's land covers none of it; the rest stands out of the land as a lined gallery
tunnel 1085 to 1104 m, 19 m long, 7 m high; the track's land covers none of it; the rest stands out of the land as a lined gallery
jump at 462 m, 1.2 m over 12 m: lands about 46 m on at pad speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 8.6 m/s
jump at 716 m, 1.2 m over 12 m: lands about 49 m on at pad speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 10.6 m/s
pickups at 60, 560, 1000, 1470
pads at 430 full, 450 full, 698 full, 706 full
dip 632 to 696 m, 0.8 m deep
flood 632 to 696 m, by lap -9, -0.6, -0.4 m on the road at its ends
checkpoints at 542, 1083
shapes 464, structures 0
laps 3, rivals 5, vehicle kart; a race is about 195 s
no problems
```

## Layout (.track, generated runs folded)

```
# Jadewater Caves: the Order of the Lantern's pilgrim way round a bay of
# Jadewater, from their landing beach to the temple on the Lantern Rock.
# Units in metres: x east, z south.
#
# The course threads: close walls, shafts of light, in and out of towers.
# Race order: north up the shore road under the shore towers; into the
# bamboo holloway, a joint in the limestone the pilgrims wore down, where
# the bamboo cutters bowed the culms over the way and tied them so they
# meet overhead; east over the sill between two cenotes, the Lantern Eye
# and its twin, a pad-fed jump over the sill with the glowing drops either
# side; down to the shore and out along Tern Flat, a bar of white lime sand
# the tide covers (dry on lap 1, ankle deep by lap 3), with reef either
# side; a jump off Tern Islet over the channel the tide scours; through the
# Order's torii onto the causeway, which the Order carried on stone piers
# through two towers, Lin and Shu, along water passages they widened (the
# film on the bores' roofs glows cyan and lights the shallows at night);
# through the gate cut in the Lantern Rock's western fin onto the terrace of
# lanterns under the temple; down the switchback the Order cut into the
# Rock's south face, round the hairpin onto the shore and back to the line,
# the lagoon and the causeway in view across the water.
#
# The world is written by worlds/jadewater_caves/gen/world.py from the built
# track. The BAMBOO, CUT and TORII blocks below are written by gen/bamboo.py,
# gen/cut.py and gen/torii.py: rebuild, then rerun them if the road moves.
track jadewater_caves size 768 style karst
title JADEWATER CAVES
blurb The pilgrim way of the Order of the Lantern round a bay of limestone towers: a tunnel of bowed bamboo, a jump over the sill between two glowing cenotes, a tide flat that floods lap by lap, and a causeway through two towers and a gate cut in the Lantern Rock, down a switchback cut in its face to the shore.
race laps 3 rivals 5 vehicle kart
road 14 bank 1.2
land 10 1
hour 16
shoulder 6
materials deck temple_stone wall coral_lacquer portal karst_limestone light lantern_film

# The land: the lagoon floor at 10 m, two metres under the sea. The shore
# round the west, north and south at 15.5; the jungle behind it rising.
plateau 15.5 18 -20,-20 788,-20 788,160 440,160 400,235 370,245 330,252 262,275 262,628 400,628 440,650 560,652 575,662 575,788 -20,788
plateau 20.5 40 -20,-20 400,-20 400,190 372,250 330,264 250,264 222,272 210,300 205,420 160,480 -20,480
# The tide flat: a bar of white lime sand out to Tern Islet, and the
# islet the causeway starts from.
plateau 12.7 8 429.5,282.1 442.5,261.9 518.5,310.9 505.5,331.1
plateau 15 6 512,316 534,316 540,342 516,346
plateau 13.8 7 548,346 580,350 616,384 616,420 596,420 578,380
# The terrace under the gate, a ledge of the Lantern Rock the Order levelled.
plateau 28 3 400,582 438,582 448,596 458,604 458,628 428,630 404,614
# The shore hills round the Lantern Eye.
hill 300 165 45 16
hill 322 298 38 12
hill 250 300 30 8
# Limestone benches behind the two cenotes, the hill the Eye opened in.
plateau 28.5 6 255,150 385,158 380,186 340,190 300,184 262,186
plateau 27.5 6 262,278 300,276 340,280 384,268 384,312 262,316

point 232 590 at 15.5             # start / finish on the shore road, heading north
point 232 550 at 15.5
point 232 510 at 15.5
point 232 470 at 15.6
point 228 446 at 16               # into the bamboo
point 213 426 at 16.6
point 194 407 at 17.3
point 185 384 at 17.9             # the green tunnel, due north
point 185 356 at 18.4
point 185 328 at 18.9
point 185 300 at 19.4
point 188 274 at 19.8
point 202 252 at 20.4
point 226 237 at 20.9
point 254 230 at 21.4             # the cenote's rim, heading east
point 280 228 at 21.8
point 302 228 at 22
point 320 228 at 22               # the neck
point 338 228 at 21.9
point 358 230 at 21.2
point 380 237 at 19.4             # down to the shore
point 400 248 at 17
point 418 260 at 14.8
point 436 272 at 13.4
point 456 285 at 12.9             # the tide flat
point 476 298 at 12.9
point 496 311 at 12.9
point 512 321 at 13.6
point 526 330 at 14.2             # Tern Islet, the lip
point 538.6 338.1 at 12.8
point 542.8 340.8 at 12           # the channel
point 549.6 345.1 at 11.6
point 553 347.3 at 11.6
point 564.6 354.8 at 13.1           # the causeway islet
point 574.8 361.4 at 13
point 586.6 368.9 at 12.9
point 600 388 at 13
point 604 407 at 13.8
point 599 428 at 15.6             # the causeway, climbing
point 588 448 at 17.8
point 572 465 at 19.8             # the first bore
point 553 480 at 21.2
point 532 493 at 22.6
point 510 505 at 23.8             # the second bore
point 488 516 at 25
point 466 526 at 26.2
point 446 534 at 27.2
point 430 544 at 27.8
point 420 560 at 28               # the gate, through the temple rock
point 417 578 at 28
point 421 595 at 28
point 432 608 at 27.8             # the terrace
point 450 615 at 27.1
point 470 617 at 25.9             # the switchback, down the face
point 490 618 at 24.8
point 510 619 at 23.8
point 528 623 at 23.0
point 545 631 at 22.3
point 552 648 at 21.7
point 545 665 at 21.1
point 527 672 at 20.4
point 504 671 at 19.5
point 474 667 at 18.7
point 450 663 at 18.3
point 420 660 at 17.2
point 390 656 at 16.2
point 360 652 at 15.6
point 326 646 at 15.5
point 294 636 at 15.5
point 266 624 at 15.5
point 246 608 at 15.5

# The Lantern Eye: two rows of pads on the run-up, the second on the
# ramp, and a lip that puts the karts in the air over the sill between the
# two cenotes, with a low rail along the sill (the drops either side).
pad 430 full 6
pad 450 full 6
jump 462 1.2 12 boost
walls 467 500 1

# Tern Flat: the tide comes in over the bar, dry on lap 1, 0.15 m in the
# dip on lap 2 and 0.4 m on lap 3. Then pads at the far end and on the ramp
# and the jump off Tern Islet over the channel, landing on the far bank as
# it falls away to the causeway islet.
flood 632 696 -9 -0.6 -0.4 dip 0.8
pad 698 full 6
pad 706 full 6
jump 716 1.2 12 boost

# The bores through Lin and Shu and the gate through the Lantern Rock's
# fin, lined with the living film; the causeway is wider through them.
tunnel 882 916 6.5 mat lantern_film portal karst_limestone
tunnel 958 988 6.5 mat lantern_film portal karst_limestone
tunnel 1085 1104 7 mat lantern_film portal temple_stone

# Land built up to the road: off the cenote hill to the shore, and the
# hairpin at the foot of the switchback onto the shore road.
ramp 525 612 20
ramp 1250 1400 12

# Width: 14 m. The start wide; the bamboo tunnel narrow; the causeway's
# bores and gate wide enough to keep karts off their walls; the hairpin wide.
width 1590 50 16
width 222 306 13
width 840 868 13
width 868 1104 15
width 1230 1320 18

# Run-off: white lime sand on the shore, the bar and the islets; narrow in
# the bamboo, where the culms stand close; paved on the terrace, where the
# lanterns stand close.
verge 1440 150 white_sand
verge 170 400 - 3
verge 600 812 white_sand
verge 625 705 white_sand 4
verge 810 842 white_sand 3
verge 1100 1150 temple_stone 3

items 60
items 560
items 1000
items 1470

# BAMBOO: generated by a seeded script from the centreline: clumps of golden
# bamboo either side of the holloway, their culms bowed in over the road so
# they meet overhead, leaf sprays along their tops with gaps for the sun.
# [367 `add section` lines folded here, generated by a script; the first was: add section z 375.67 376.17 173.05,17.65 173.06,18.57 173.13,19.48 173.30,20.38 173.60,21.28 174.09,22.17 174.81,23.07 175.79,23.98 177.08,2]
# END BAMBOO

# CUT: generated by a seeded script: the face the Order cut into the Lantern
# Rock for the switchback, beds of the limestone stepping in and out, from
# the deck's inner parapet back into the tower.
# [86 `add prism` lines folded here, generated by a script; the first was: add prism 9.5 12.8 460.4,606.2 463.3,606.4 463.6,600.8 460.8,600.1 mat karst_limestone]
# END CUT

# TORII: generated: the great torii the Order set where the causeway leaves
# the islet, square across the road, its posts outside the run-off.
add prism 12.48 14.58 614.92,411.16 615.46,411.81 616.30,411.89 616.95,411.36 617.03,410.52 616.49,409.87 615.65,409.79 615.00,410.33 mat temple_stone
add prism 14.58 25.38 615.26,411.06 615.62,411.50 616.19,411.56 616.64,411.19 616.69,410.62 616.33,410.18 615.75,410.12 615.31,410.49 mat coral_lacquer
add prism 12.48 14.58 590.63,408.84 591.17,409.49 592.01,409.57 592.66,409.03 592.74,408.20 592.20,407.55 591.36,407.47 590.71,408.00 mat temple_stone
add prism 14.58 25.38 590.97,408.74 591.33,409.18 591.91,409.24 592.35,408.87 592.40,408.30 592.04,407.86 591.47,407.80 591.02,408.17 mat coral_lacquer
add prism 22.58 23.38 617.41,410.58 590.33,407.99 590.25,408.78 617.33,411.37 mat coral_lacquer
add prism 24.58 25.38 618.22,410.50 589.55,407.76 589.44,408.86 618.11,411.60 mat coral_lacquer
add prism 25.38 26.18 619.23,410.40 588.57,407.47 588.43,408.96 619.09,411.89 mat karst_dark
add prism 26.18 26.58 617.44,410.23 619.43,410.42 619.29,411.91 617.30,411.72 mat karst_dark
add prism 26.18 26.58 590.36,407.64 588.37,407.45 588.23,408.94 590.22,409.13 mat karst_dark
add prism 23.38 24.58 604.36,409.43 603.36,409.33 603.30,409.93 604.30,410.03 mat coral_lacquer
# END TORII

# The steps up from the terrace to the hall, into a cleft in the Rock.
add stairs 437 586 445 592 e 27.9 32.4 mat temple_stone
```

## The world round it (chronicle.json digest)

Event types: tower x72, place x25, lamp x15, region x8, passage x6, area x6, flags x3, cenote x2, heightmap x1, terrain x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: limestone country never weathers quite level
- `region gorges` (x2): the bamboo holloway: a joint in the limestone the rain opened, full of golden bamboo
- `region reef_flat` (x2): the reef flat each side of the tide flat, coral heads in water a stride deep
- `region motu`: Tern Islet: a hump of lime sand and coral rubble with palms on it
- `region motu`: the causeway islet, where the Order landed their stone
- `cenote the_lantern_eye`: a cave roof under the shore hills that fell in; the sea came up into it from below. A narrow sill of rock is all that parts it from its smaller twin, and the shore road crosses the sill
- `region cenotes` (x2): the rim of the cenote, where the film has spread over the ground and glows
- `passage` (x2): the overhang round the cenote, undercut at the waterline and lit by the film
- `lamp` (x2): the film's light on the cenote's water
- `cenote the_little_eye`: the smaller twin of the Lantern Eye, across the sill from it
- `tower`: Lin, the first of the causeway towers: the Order widened a water passage through it to carry the causeway
- `tower`: Shu, the second causeway tower, holed through by the causeway the same way
- `tower jungle_temple`: the Lantern Rock: the last tower of the causeway, its top levelled by the Order for their temple
- `tower`: the Lantern Rock's western fin, which the Order cut their gate through
- `tower` (x20): a tower of the shore, cut from the plateau along its joints by the rain
- `tower` (x5): a needle of the limestone, the last of a tower the rain has nearly finished
- `tower` (x7): a bigger block of the plateau behind the shore towers
- `tower` (x16): a tower standing in the lagoon on a floor of white lime sand
- `tower` (x20): one of the big towers round the bay
- `passage` (x4): a water passage through the tower from when the sea stood higher, its ceiling thick with the film
- `lamp` (x3): the film on the bore's roof
- `lamp` (x10): the bore's light falling on the shallows under the causeway
- `place temple_hall`: the hall of the Order on the top of the Lantern Rock, at the end of the causeway
- `place pagoda`: the pagoda by the hall, seen from the whole bay
- `place bell_house`: the bell the Order rang for boats on the lagoon
- `place stone_lantern` (x10): the stone lanterns of the terrace under the gate; the film has grown into their fire boxes
- `place stone_lantern`: lanterns where the causeway leaves the islet
- `place jizo_statue` (x10): a row of the little stone figures along the terrace edge, red bibs faded to pink
- `place torii`: the small gate at the foot of the steps up to the hall
- `flags`: prayer flags strung across the terrace from the lantern posts and up the steps to the hall
- `flags`: prayer flags strung lantern to lantern along the terrace, renewed by nobody for a hundred and twenty years
- `flags`: prayer flags on the lanterns at the causeway foot
- `area The Shore Road`: the name the Order gave this stretch of the pilgrim way
- `area The Bamboo Holloway`: the name the Order gave this stretch of the pilgrim way
- `area The Lantern Eye`: the name the Order gave this stretch of the pilgrim way
- `area Tern Flat`: the name the Order gave this stretch of the pilgrim way
- `area The Pilgrims' Causeway`: the name the Order gave this stretch of the pilgrim way
- `area The Lantern Rock`: the name the Order gave this stretch of the pilgrim way
