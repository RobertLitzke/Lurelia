# HEMLOW LANES (`hemlow_lanes`)

Under the oaks in the Deepway, a drove road worn ten metres into the honey stone, under the turnpike's Hollow Bridge, along the Wellingtonia avenue, through the ford at Hem Mill and back up through the Nose cutting and over the bridge.

Source: `tools/course/maps/hemlow.track`, world `worlds/hemlow_lanes/`. World size 512.0 m, biomes: hemlow_pasture, hemlow_meadow, hemlow_green, hem_banks, edge_hanger, wold_wood, vale_wood, wold_deepway, wold_avenue, seabed.

## Numbers (report.txt)

```
hemlow_lanes: 1411 m round, 36 points, road 11 to 16 m, open verges
points round the lap: 0, 45, 95, 140, 179, 211, 241, 274, 307, 334, 377, 421, 456, 494, 532, 570, 619, 669, 715, 749, 780, 808, 838, 864, 899, 941, 996, 1046, 1083, 1128, 1175, 1218, 1256, 1290, 1325, 1366
tightest bends: 19 m at 211 m (422,132), 22 m at 243 m (411,161), 32 m at 752 m (451,387), 34 m at 1291 m (112,122)
climb 17.1 m, lowest 31.6, highest 48.8; steepest grade 10% up at 841 m
crossing at 306,231: 9.2 m between the roads
32 m on decks
pickups at 60, 570, 960, 1185
pads at 668 centre
ford 612 to 652 m, 0.35 m deep
herd 320 to 480 m: deer 4
smashables: gate at 205 +4, bale at 535 -4, bale at 715 -4
arch at 402 m: 5.3 m clear over the kerbs
checkpoints at 470, 941
shapes 457, structures 0
laps 3, rivals 5, vehicle kart; a race is about 169 s
no problems
```

## Layout (.track, generated runs folded)

```
# Hemlow Lanes: a kart course on Hemlow Wold, in the honey-stone country.
# Units in metres: x east, z south, from the world's north-west corner.
#
# A figure-eight. The start is on the green at Wold Cross, on the flat top
# of the Wold. The lap runs east through the village, swings round the
# pound corner and drops into the Deepway, the old drove road worn ten
# metres down into the oolite by eight hundred years of sheep and carts,
# under the oaks. Halfway down, the turnpike crosses over it on the Hollow
# Bridge. The Deepway comes out in the vale, runs east along the Wellingtonia
# avenue to the mill, fords the Hem, and climbs back up the turnpike: an
# S-bend through the Nose cutting, where the trust's men cut through the
# spur and built the bridge from what they took out of it. The turnpike runs
# west along the hillside, over the Hollow Bridge with the Deepway below,
# and back up onto the Wold.
track hemlow_lanes size 512 style oolite
title HEMLOW LANES
blurb Under the oaks in the Deepway, a drove road worn ten metres into the honey stone, under the turnpike's Hollow Bridge, along the Wellingtonia avenue, through the ford at Hem Mill and back up through the Nose cutting and over the bridge.
race laps 3 rivals 5 vehicle kart
road 13 bank 1.3
land 32 1.2
hour 18
materials verge lawn_grass

# Hemlow Wold: the upland north of the scarp, 16 m over the vale.
plateau 48 70 -20,-20 532,-20 532,250 440,250 385,245 340,300 250,300 200,250 140,240 -20,240
# The Nose: a spur of harder stone standing out of the scarp in the east,
# which the turnpike cuts through.
plateau 52 6 428,262 532,252 532,362 486,362 448,334 432,300
# The far side of the vale: Hem Down, rising to the south edge.
plateau 46 45 -20,492 532,488 532,532 -20,532
# The foot of the Nose, where the turnpike starts to climb.
hill 452 378 30 6
# Under the Hollow Bridge the Deepway is cut right down to its floor.
plateau 38.2 3 306.8,267.9 285.0,260.7 293.2,236.1 315.0,243.3

# The green at Wold Cross, heading east.
point 225 97 at 47            # start / finish
point 270 96 at 47
point 320 96 at 47
point 365 98 at 47
# Pound corner: right, and back west to the head of the Deepway.
point 402 108 at 47
point 422 132 at 46.5
point 412 160 at 45.6
point 382 172 at 44.4
point 350 178 at 43.2
# The Deepway, down under the Hollow Bridge to the vale.
point 328 193 at 42
point 306 230 at 39.6
point 292 272 at 37.2
point 280 305 at 35.8
point 266 340 at 34.2
point 263 378 at 33
# The vale: east along the avenue, the ford at Hem Mill.
point 284 408 at 32.2
point 330 423 at 32
point 380 424 at 32
point 424 411 at 32.4
# The Nose cutting: an S-bend up through the spur.
point 450 389 at 33.4
point 460 360 at 35
point 470 334 at 37.4
point 468 304 at 40.2
point 452 284 at 42.6
# The turnpike, west along the hillside and over the Hollow Bridge.
point 420 270 at 45
point 380 261 at 47
point 325 254 at 48.6
point 275 248 at 48.8
point 240 238 at 48.3
# West through Wold Wood and round onto the green.
point 195 232 at 48
point 150 218 at 47.8
point 118 190 at 47.5
point 105 155 at 47.2
point 112 122 at 47
point 140 102 at 47
point 180 96 at 47

# The Deepway is a sunk lane: a narrow run-off of turf, then its banks
# going straight up to the fields. The Nose cutting is steeper still, cut
# in the rock. The foot of the Nose is built up to the climb.
ramp 250 490 10
ramp 715 792 20
ramp 792 898 4
verge 250 490 - 3
verge 792 898 river_gravel 3.5
surface 255 495 fae_cobbles

# The Hollow Bridge: one stone arch carrying the turnpike over the Deepway,
# the deck on its back.
arch 402 22 6.6 16 mat cotswold_stone

# The ford at Hem Mill, and a pad on the far bank to win the time back.
ford 612 652 0.35
verge 540 600 - 5
verge 600 664 river_gravel 6
verge 664 720 - 5
pad 668 centre 8

# Smashables on the insides: hurdles at the pound corner, a gate at the
# foot of the Deepway, bales at the mill corner.
smash 205 right 4 gate
smash 535 left 4 bale
smash 715 left 4 bale

items 60
items 570
items 960
items 1185

# Width: 13 m lanes. The green is wide for the start; the Deepway narrow
# between its banks; the vale and the ford wider; the cutting and the
# bridge a little narrow.
width 1340 120 16
width 270 500 11
width 560 700 14.5
width 800 900 12.5


# Deer on the Deepway's lips, a different few each lap.
herd 320 480 deer 3 24 26 22

# The Nose cutting: the trust cut the spur down and the faces have
# weathered back since, bed by bed, the harder cream beds standing proud,
# blocks fallen at the foot, ivy down from the lip (generated from the
# centreline by a seeded script; the faces are built over the eased ground,
# since the engine eases a cut back to a slope).
# [457 `add prism` lines folded here, generated by a script; the first was: add prism 36.4 38.5 457.0,336.1 457.7,333.5 436.4,329.1 436.2,329.5 mat oolite]
```

## The world round it (chronicle.json digest)

Event types: ribbon x12, place x10, region x9, area x8, moisture x6, river x2, sign x2, heightmap x1, terrain x1, lake x1, town x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: rolling over the fitted land
- `lake hem_pond`: Hem Mill's pond, dammed below the springs at the foot of the Wold
- `river hem_head`: the Hem, rising at the spring line under the Nose where the oolite sits on the clay, down into the mill pond
- `river hem`: the Hem, out of the mill pond past the mill, across the vale road at the ford and away south
- `place mill`: Hem Mill, on the outlet of its pond, where the vale road comes to the ford
- `town wold_cross`: WOLD CROSS: the wool village on the top of the Wold, where the drove road down the Deepway left the ridgeway; stone cottages round a green, the church and the inn on it
- `region deepway` (x2): the Deepway's banks and lips, where the old hedge oaks were left to grow
- `region wellingtonias` (x2): the Wellingtonia avenue the mill's owner planted along the vale road in the 1860s
- `region woldwood`: Wold Wood, the old beech and oak wood over the top of the Wold
- `region woldwood`: the hanger on Hem Down, the far side of the vale
- `region woldwood`: the yews and beeches on top of the Nose
- `moisture` (x5): springs seeping out of the Deepway's banks
- `moisture`: the clay cap on the Wold holds the rain
- `region woldwood`: the spinney at the foot of the Nose
- `region valewood`: the wooded vale of the Hem, copses and overgrown hedged fields from the foot of the Wold to Hem Down
- `ribbon` (x4): the hedges along the vale road
- `ribbon` (x4): the field walls along the lips of the Deepway, built from the stone the lane wore out
- `ribbon` (x4): the turnpike's hedges
- `place deepway_lantern` (x8): the drovers' lanterns, kept lit in the Deepway because it is dark under the oaks at noon
- `place deepway_footbridge`: the footbridge the parish slung over the Deepway where the path from Wold Cross to Hem Mill crosses it
- `sign`: the finger post at the head of the Deepway
- `sign`: the trust's stone on the Hollow Bridge
- `area Wold Cross`: a name on the lap
- `area the Deepway`: a name on the lap
- `area the Avenue`: a name on the lap
- `area Hem Ford`: a name on the lap
- `area the Nose Cutting`: a name on the lap
- `area the Turnpike`: a name on the lap
- `area Hollow Bridge`: a name on the lap
- `area Wold Wood`: a name on the lap
