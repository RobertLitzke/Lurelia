# BONEBIGHT BAY (`bonebight_bay`)

Dusk in the bone-cutters' town: up the cutters' gantry round a titan's rib past the glowing glass-ears, over the cutters' bridge high above the start, down round the rib opposite to the bone quay and the plank pier, past the drift-bell pens and through the tiled lanes of Vila Azul.

Source: `tools/course/maps/bonebight.track`, world `worlds/bonebight_bay/`. World size 768.0 m, biomes: rib_plain, bb_dunes, rib_blowout, rib_wrack, rib_beach, rib_shoals, rib_shelf, bb_town, va_town, bbay_spruce.

## Numbers (report.txt)

```
bonebight_bay: 1681 m round, 143 points, road 11 to 18 m, walls up to 1 m
points round the lap: 0, 40, 60, 83, 91, 99, 108, 116, 125, 134, 143, 152, 161, 169, 177, 184, 192, 200, 207, 215, 223, 230, 237, 244, 252, 259, 266, 273, 280, 287, 294, 301, 308, 316, 323, 330, 338, 345, 353, 360, 367, 375, 382, 390, 397, 404, 411, 419, 426, 433, 440, 448, 455, 462, 471, 479, 487, 496, 504, 513, 521, 530, 538, 546, 555, 563, 572, 580, 589, 597, 604, 611, 619, 626, 633, 640, 647, 655, 662, 669, 676, 684, 691, 698, 706, 713, 720, 728, 735, 742, 749, 756, 763, 770, 777, 785, 794, 804, 828, 853, 880, 910, 925, 939, 951, 965, 979, 992, 1004, 1016, 1028, 1040, 1052, 1063, 1075, 1087, 1099, 1110, 1122, 1134, 1146, 1158, 1172, 1185, 1199, 1211, 1225, 1241, 1265, 1289, 1312, 1337, 1363, 1388, 1413, 1437, 1460, 1484, 1509, 1533, 1557, 1601, 1641
tightest bends: 19 m at 1186 m (489,466), 20 m at 964 m (489,378), 22 m at 771 m (364,280), 23 m at 273 m (225,333)
climb 39.7 m, lowest 28.3, highest 68.0; steepest grade 15% down at 599 m
crossing at 300,334: 38.0 m between the roads
crossing at 286,285: 38.0 m between the roads
crossing at 235,278: 17.9 m between the roads
crossing at 210,322: 18.8 m between the roads
crossing at 336,291: 16.6 m between the roads
crossing at 386,281: 19.0 m between the roads
800 m on decks
pickups at 50, 804, 1185, 1460
pads at 777 centre, 1460 centre
smashables: crates at 1312 +4
checkpoints at 462, 1028
shapes 0, structures 65
laps 3, rivals 5, vehicle kart; a race is about 202 s
no problems
```

## Layout (.track, generated runs folded)

```
# Bonebight Bay: the bone-cutters' town in the titan's ribcage, its harbour
# and Vila Azul on the point. Units in metres: x east, z south, from the
# world's north-west corner. Written by tools/course/bonebight_gen.py, which
# works out the spirals, the bridge, the stretches and the trestle bents;
# change it there and run it again.
#
# A figure-eight up the ribs. The lap starts in the lane under the ribs, in
# the middle of Bonebight, and runs north up the lane. It leaves the lane to
# the west between two ribs and climbs the cutters' gantry, a timber trestle
# that winds up round the outside of a rib, past the glass-ears growing on its
# underside, to the scaffolds 38 m up, where the best bone is. The cutters'
# bridge carries it across the lane high over the start straight to the rib
# opposite, and the road winds down round that one and out of the cage east,
# down the harbour road to the bight: along the bone quay, out round the
# plank pier among the boats, and back along the shore past the oyster and
# drift-bell pens. It climbs onto the point into Vila Azul, through its tiled
# lanes under the families' towers, and comes home on the coast road past the
# ermida, back into the lane.
track bonebight_bay size 768 style bonecoast
title BONEBIGHT BAY
blurb Dusk in the bone-cutters' town: up the cutters' gantry round a titan's rib past the glowing glass-ears, over the cutters' bridge high above the start, down round the rib opposite to the bone quay and the plank pier, past the drift-bell pens and through the tiled lanes of Vila Azul.
race laps 3 rivals 5 vehicle kart
road 14.5 bank 1.2
land 34 1.2
hour 18.2
lights 22
shoulder 5
materials verge dune_sand

# The ribcage hollow: the wind scoured the dunes from round the ribs' roots
# and the cutters levelled the floor, so the cage and both spirals stand in a
# trough below the dune tops.
plateau 30 22 200,150 400,150 424,250 426,352 392,420 376,556 250,556 234,420 180,352 178,250
# The sea: the bay east of the shore, the bight cut into it east of the
# quay, and the open water south of the point.
plateau 18 34 520,300 545,318 552,300 600,292 788,292 788,788 260,788 268,744 360,736 470,730 520,690 528,640 520,600 512,560 510,500 508,470
# The quay's head and the pier's root: landings of bone rubble at the
# quay's level, so the bends onto and off the pier are on solid ground and
# the plank deck starts and ends on the straight arms.
plateau 29 3 478,356 500,358 520,370 532,386 532,401 478,401
plateau 29 3 478,443 532,443 532,458 520,474 500,486 478,486
# Vila Azul's point, a bench of old dune sand over the sea.
plateau 38 14 326,588 380,584 432,590 456,606 476,628 486,650 482,690 440,708 360,710 322,690 314,640
# The windmill's knoll on the point.
hill 462 686 16 4
# The spruce hills behind the dunes in the west, and the Plain's edge in
# the north, so there is always a skyline behind the town.
hill 40 300 150 26
hill 60 560 130 20
hill 120 120 120 16
hill 300 -40 170 16
hill 560 120 110 9
hill 150 420 40 6
hill 160 230 40 7
# Dune knolls beside the roads, on alternate sides.
hill 414 248 16 8
hill 380 236 16 6
hill 452 258 13 6
hill 445 345 16 5
hill 268 640 18 6
hill 250 590 20 7
hill 360 680 14 3
hill 210 520 20 5
hill 430 410 18 5

# The road, in race order.
point 300.0 420.0 at 30.00   # start / finish, in the lane under the ribs, heading north
point 300.0 380.0 at 30.00
point 300.0 360.0 at 30.00   # under the cutters' bridge
point 300.0 337.4 at 30.00
point 300.0 329.2 at 30.00
point 300.0 320.8 at 30.00
point 300.0 312.4 at 30.00   # left, out of the lane between the ribs
point 298.8 303.6 at 30.00
point 295.4 295.4 at 30.00
point 290.0 288.4 at 30.00
point 283.0 283.0 at 30.00
point 274.8 279.6 at 30.00
point 266.0 278.4 at 30.00
point 258.2 278.4 at 31.00
point 250.4 278.4 at 32.00
point 242.5 278.4 at 33.00
point 234.7 278.4 at 34.00   # onto the gantry: up round the west rib
point 227.2 279.4 at 34.92
point 220.1 282.2 at 35.84
point 214.0 286.7 at 36.76
point 209.3 292.5 at 37.68
point 206.3 299.2 at 38.59
point 205.2 306.5 at 39.51
point 206.0 313.6 at 40.43
point 208.7 320.3 at 41.35
point 213.0 325.9 at 42.27
point 218.6 330.1 at 43.19
point 225.2 332.7 at 44.11
point 232.2 333.3 at 45.03
point 239.1 332.1 at 45.95
point 245.5 329.0 at 46.86
point 250.8 324.3 at 47.78
point 254.7 318.3 at 48.70
point 257.0 311.4 at 49.62
point 257.3 304.1 at 50.54
point 255.7 297.0 at 51.46
point 252.4 290.4 at 52.38
point 247.4 285.0 at 53.30
point 241.2 280.9 at 54.22
point 234.1 278.6 at 55.14
point 226.7 278.2 at 56.05   # over the way in, a turn up
point 219.5 279.7 at 56.97
point 212.9 283.0 at 57.89
point 207.5 287.9 at 58.81
point 203.5 294.0 at 59.73
point 201.3 301.0 at 60.65
point 200.9 308.2 at 61.57
point 202.5 315.2 at 62.49
point 205.9 321.6 at 63.41
point 210.9 326.8 at 64.32
point 217.0 330.5 at 65.24
point 223.9 332.5 at 66.16
point 231.2 332.5 at 67.08
point 238.2 330.7 at 68.00   # the cutters' bridge, over the lane and the start straight
point 246.0 327.5 at 68.00
point 253.8 324.4 at 68.00
point 261.7 321.2 at 68.00
point 269.5 318.1 at 68.00
point 277.3 314.9 at 68.00
point 285.1 311.8 at 68.00
point 293.0 308.6 at 68.00
point 300.8 305.5 at 68.00
point 308.6 302.3 at 68.00
point 316.4 299.2 at 68.00
point 324.3 296.0 at 68.00
point 332.1 292.8 at 68.00
point 339.9 289.7 at 68.00
point 347.7 286.5 at 68.00
point 355.6 283.4 at 68.00
point 363.4 280.2 at 68.00   # down round the east rib, clockwise
point 370.3 278.5 at 67.06
point 377.5 278.7 at 66.13
point 384.3 280.7 at 65.19
point 390.4 284.5 at 64.26
point 395.3 289.8 at 63.32
point 398.6 296.2 at 62.38
point 400.1 303.2 at 61.45
point 399.7 310.4 at 60.51
point 397.4 317.3 at 59.58
point 393.4 323.3 at 58.64
point 387.9 328.1 at 57.70
point 381.3 331.3 at 56.77
point 374.2 332.7 at 55.83
point 366.9 332.2 at 54.89
point 360.0 329.8 at 53.96
point 353.9 325.8 at 53.02
point 349.2 320.3 at 52.09
point 346.0 313.8 at 51.15
point 344.7 306.7 at 50.21
point 345.3 299.6 at 49.28
point 347.7 292.9 at 48.34
point 351.7 287.2 at 47.41
point 357.2 282.7 at 46.47
point 363.6 279.9 at 45.53
point 370.4 279.0 at 44.60   # out of the cage east
point 378.8 279.0 at 43.67
point 387.2 279.0 at 42.74
point 397.4 278.4 at 41.61   # the harbour road, east down off the ribs
point 421.7 277.5 at 38.92
point 446.0 281.0 at 36.20
point 466.0 299.0 at 33.22
point 479.0 326.0 at 29.90   # down onto the bone quay
point 484.0 340.0 at 29.30
point 486.0 354.0 at 29.00
point 486.0 366.0 at 29.00
point 489.5 379.0 at 29.00   # left, out onto the plank pier
point 499.0 388.5 at 29.00
point 512.0 392.0 at 29.00
point 524.0 392.0 at 29.00
point 536.0 392.0 at 29.00
point 548.0 392.0 at 29.00   # round the pier head
point 559.5 394.3 at 29.00
point 569.2 400.8 at 29.00
point 575.7 410.5 at 29.00
point 578.0 422.0 at 29.00
point 575.7 433.5 at 29.00
point 569.2 443.2 at 29.00
point 559.5 449.7 at 29.00
point 548.0 452.0 at 29.00
point 536.0 452.0 at 29.00   # back in along the pier's south arm
point 524.0 452.0 at 29.00
point 512.0 452.0 at 29.00
point 499.0 455.5 at 28.87
point 489.5 465.0 at 28.73   # onto the shore
point 486.0 478.0 at 28.60
point 485.5 490.0 at 28.50
point 484.0 504.0 at 28.30   # south along the shore past the pens
point 481.0 520.0 at 28.30
point 481.0 544.0 at 28.30
point 477.0 567.0 at 28.90
point 467.0 588.0 at 30.60   # up onto the point and into Vila Azul
point 450.0 606.0 at 33.60
point 428.0 620.0 at 36.40
point 404.0 628.0 at 38.00   # through Vila Azul's tiled lanes
point 380.0 633.0 at 38.30
point 356.0 636.0 at 38.30
point 334.0 630.0 at 37.60   # out the west gate onto the coast road
point 316.0 614.0 at 36.00
point 306.0 592.0 at 33.80   # past the ermida
point 304.0 568.0 at 31.40
point 301.0 544.0 at 30.20   # back into the lane under the ribs
point 300.0 500.0 at 30.00
point 300.0 460.0 at 30.00

# The stretches, by lap distance (from the points' S above).
# Width: 14.5 m. The start straight wide; the timber decks of the gantry and
# the bridge between their parapets; the way down round the east rib and the
# pier head wider, the two tight railed bends karts reach fast; Vila Azul's
# lanes narrowest, between its houses.
width 1557 108 17
width 108 161 18
width 161 462 14
width 462 597 16
width 597 777 14
width 777 804 16
width 804 910 15
width 910 965 15
width 965 1028 15
width 1028 1122 18
width 1122 1185 16
width 1185 1312 15
width 1312 1460 11
width 1460 1557 15

# Run-off: short where the town's houses line the lane and Vila Azul's lanes;
# grey sand on the harbour road and the coast road; wet sand along the shore;
# a narrow strip on the quay, whose bone wall drops into the bight.
verge 1557 108 - 3
# The cutters' timber rail starts in the lane, where karts are still on the
# straight, and runs on unbroken into the gantry's parapets.
walls 108 462 1.0
verge 804 910 - 5
verge 910 965 bone_block 3
verge 1185 1312 wet_sand 5
verge 1312 1460 - 2.5
verge 1460 1557 dune_sand 6

# The plank pier, and the planked timber decks of the cutters' trestles.
surface 965 1185 pier_planks
surface 192 777 pier_planks

items 50
items 804
items 1185
items 1460
# Pads where a kart comes out of a slow stretch: off the spiral onto the
# harbour road, and out of Vila Azul's lanes onto the coast road. No pickups
# on the bridge: karts that took one there dropped it on the way down.
pad 777 centre 8
pad 1460 centre 8
# Crates on the inside: a market stall's crates at the corner into Vila
# Azul.
smash 1312 right 4 crates
checkpoint 462
checkpoint 1028

# SUPPORTS: generated, under the decks every 10 m where no road is below: round the
# ribs a bracket bolted into the bone, elsewhere and where the deck is low a trestle bent
structure lamp_bent_00 234.9 278.4 270 at 32.20
structure lamp_bent_67 225.1 280.0 180 at 33.43
structure lamp_bent_45 216.3 284.7 180 at 34.51
structure lamp_bent_22 209.6 292.0 180 at 35.51
structure lamp_bent_22 205.8 301.2 180 at 36.88
# [21 `structure bb_gantry_bracket` lines folded here, generated by a script; the first was: structure bb_gantry_bracket 232.7 305.9 180 at 36.81]
structure lamp_bent_67 272.4 316.9 0 at 67.20
structure lamp_bent_67 316.0 299.3 0 at 67.20
# [17 `structure bb_gantry_bracket` lines folded here, generated by a script; the first was: structure bb_gantry_bracket 373.5 305.3 270 at 64.06]
# [20 `structure lamp_bent_*` lines folded here, generated by a script; the first was: structure lamp_bent_00 370.3 279.0 90 at 42.87]
# END SUPPORTS
```

## The world round it (chronicle.json digest)

Event types: place x34, area x9, town x4, dunes x3, earthwork x3, ribbon x2, heightmap x1, terrain x1, region x1, skeleton x1, kites x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: the dune slacks and the old beach under them were never quite level
- `dunes dunes`: the northern dunes, where the last of the Plain comes down into the sand: ridges combed by the north-west wind
- `dunes dunes`: the dunes behind the coast road, sand thrown up off the south shore
- `dunes dunes`: the dunes north of the harbour road, between the ribcage and the bay
- `region bbay_spruce`: the Sitka spruce on the hills behind the dunes, the same forest as Ribshore's
- `skeleton great`: THE RIBS: the largest titan of all came ashore on what was then the beach; the sea took its skull, spine and tail, and its ribs still stand, six pairs here a hundred metres and more high, curling in over a lane wide enough for a town
- `area the Lane`: the lane under the ribs, Bonebight's main street
- `area the Cutters' Gantry`: the cutters' trestle up round the west rib
- `area the Cutters' Bridge`: the bridge across the lane to the east rib
- `area the Harbour Road`: the road down off the ribs to the bight
- `area the Bone Quay`: the quay of cut bone in the bight
- `area the Pier`: the plank pier
- `area the Pens`: the shore past the oyster and drift-bell pens
- `area Vila Azul`: the Azoreans' tiled town on the point
- `area the Coast Road`: the coast road north to Bonebight
- `earthwork`: the quay: a wall of cut titan-bone blocks along the inner shore of the bight, its top a broad landing three metres over high water
- `earthwork`: the breakwater: bone blocks heaped out from the north point of the bight to break the swell
- `place fish_house`: the fish house on piles over the bight, off the quay
- `place net_shed`: a net shed on the landing at the pier's root
- `place bb_bone_shed`: the bone shed at the head of the quay, where the cut blocks wait for the boats
- `place bb_bone_gantry`: a timber gantry over the bone yard at the head of the quay, lifting the cut blocks down to the boats
- `place bb_boat_shed`: a boat shed on the bank above the quay, its doors to the water
- `place bb_boat_shed`: a boat shed on the bank above the pier
- `place stockfish_rack`: drying racks for fish and nets on the bank above the bight
- `place stockfish_rack`: fish racks above the shore
- `place bb_tide_staff`: the tide staff at the north end of the quay, read by the cutters before they load the boats
- `place whaleboat`: a boat tied up between the pier's arms
- `place whaleboat` (x2): a boat at the pier
- `place sloop`: a fishing sloop at anchor in the bight
- `place whaleboat` (x2): a boat on its mooring off the pier head
- `place sloop`: a sloop tied up along the outside of the pier's north arm
- `place pinky`: a pinky bought from the Gannet Harbor fleet, alongside the pier's south arm
- `place bb_pen`: oyster racks and drift-bell pens in the lee of the bight
- `place bb_pen`: more pens along the shore
- `place bb_pen`: the last pens, toward the point
- `town bonebight`: BONEBIGHT: the bone-cutters' camp in the shelter of the ribcage, grown into a town of cedar shingle down the lane between the rib rows: houses, bone yards and sheds, the cutters' hall at the head of the lane
- `earthwork`: the cutters' bank: sand and bone rubble heaped round the west rib's root to carry the foot of the gantry
- `town cutters_row`: the Lane: Bonebight's high street, packed with the cutters' houses on both sides down between the rib rows from the cutters' bridge to the coast road, the gaps between them where the rib roots come down
- `town bonebight_harbourside`: Bonebight outgrown the lane: cedar-shingle houses, bone yards and boat sheds spilling out of the ribcage east, round the ribs' feet and down toward the harbour
- `ribbon`: the plank catwalk from the beach out to the pens
- `ribbon`: a catwalk out to the southern pens
- `town vila_azul`: VILA AZUL: the Azorean families' town on the point, packed tight along its lanes, white walls covered in glazed tile, and the towers each family put up to outdo the last
- `place va_windmill`: the windmill on the point: a white stone tower mill with triangular canvas sails, where the town's grain is ground
- `place va_ermida`: the ermida: a small white wayside chapel the Azoreans built on the coast road, where travellers stop
- `place bb_vertebra`: a titan vertebra weathered out of the dunes behind the coast road
- `place titan_tooth`: a tooth from the titan's jaw, rolled up the shore by some storm and left standing in the dune
- `place drift_pile`: driftwood piled where a storm left it at the foot of the dunes
- `place bb_drift_giant`: a storm-thrown cedar trunk across the dune north of the harbour road
- `place titan_tooth`: a tooth from the titan's jaw on the dune above the harbour road
- `place bb_vertebra_b`: a smaller vertebra tipped on its side in the sand
- `place bb_drift_wall`: THE DRIFTWOOD: storm-thrown trunks heaped into a wall along the top of the shore
- `place bb_drift_giant`: a cedar trunk the storms left along the shore
- `place drift_log`: a storm-thrown spruce at the top of the beach
- `place bb_bone_kiln`: the bone kiln, out on the dune edge clear of the town: offcuts of titan bone burned to ash and lime for the town's mortar
- `place bone_shard`: a length of broken rib half sunk in the sand beside the harbour road
- `place bb_vertebra`: a vertebra the storms left in the dunes west of Vila Azul
- `kites`: a kite or two flown from the tower tops whenever there is wind
