# KALDVIK FJORD (`kaldvik_fjord`)

A blue winter dusk at the head of a fjord: five wide hairpins up the fjord wall under the aurora, a fast run over the fell, and a ski jump that gives the whole climb back in one long flight down to the line.

Source: `tools/course/maps/kaldvik.track`, world `worlds/kaldvik_fjord/`. World size 768.0 m, biomes: kaldvik_spruce, kaldvik_fell, kaldvik_shore, kaldvik_green, kaldvik_fjord, black_sand_beach.

## Numbers (report.txt)

```
kaldvik_fjord: 2293 m round, 70 points, road 13 to 24 m, walls up to 2 m
points round the lap: 0, 50, 105, 160, 215, 255, 270, 297, 324, 351, 379, 406, 428, 461, 493, 512, 531, 549, 568, 603, 638, 657, 676, 695, 713, 748, 783, 802, 821, 840, 859, 894, 929, 947, 966, 985, 1004, 1039, 1074, 1092, 1111, 1130, 1149, 1184, 1219, 1259, 1300, 1341, 1382, 1422, 1492, 1563, 1593, 1633, 1693, 1731, 1759, 1785, 1811, 1841, 1871, 1911, 1957, 1997, 2067, 2142, 2185, 2212, 2236, 2263
tightest bends: 19 m at 821 m (476,338), 19 m at 966 m (594,290), 19 m at 1111 m (476,242), 19 m at 676 m (594,386)
climb 49.8 m, lowest 30.0, highest 79.8; steepest grade 11% up at 1396 m (away from the jumps)
jump at 1957 m, 8 m over 40 m: lands about 102 m on at pad speed; closest a wheel comes to the jump in flight +0.00 m; hardest touchdown 10.0 m/s
jump at 1593 m, 1.2 m over 12 m: lands about 34 m on at full speed; closest a wheel comes to the jump in flight +0.01 m; hardest touchdown 9.0 m/s
landing hill from 1957 m: a kart leaving at 39 m/s lands 112 m on, 22 m down; falls at 0.49 there, level 208 m on
pickups at 60, 743, 1482
pads at 1828 full, 1933 full
smashables: crates at 295 -4, crates at 340 -4
checkpoints at 764, 1529
shapes 215, structures 0
laps 2, rivals 5, vehicle kart; a race is about 183 s
no problems
```

## Layout (.track, generated runs folded)

```
# Kaldvik Fjord: a lap that is nearly all climb, given back in one jump.
# Units in metres: x east, z south, from the world's north-west corner.
#
# From the fjord-head flat the road runs east through the hamlet's market
# street, on ice, and round the foot of the fjord wall onto six short legs
# and five wide hairpins. The last leg opens into a broad sweep up onto the
# fell. The road runs back west across the fell, over a low hump, and
# turns onto a long level run-up to the edge, where a kart flies off a
# kicker and comes down a landing hill onto the flat and the line.
track kaldvik_fjord size 768 style fjord
title KALDVIK FJORD
blurb A blue winter dusk at the head of a fjord: five wide hairpins up the fjord wall under the aurora, a fast run over the fell, and a ski jump that gives the whole climb back in one long flight down to the line.
race laps 2 rivals 5 vehicle kart
road 14.5 bank 1.3
land 30 1.5
hour 16
lights 25
materials verge packed_snow

# The fjord: deep water west of the head.
plateau -6 30 -20,-20 130,-20 120,300 140,520 150,788 -20,788
# The fell above the wall, 42 m over the head.
plateau 72 150 -20,-20 788,-20 788,215 -20,215

# The flat at the head of the fjord, east toward the hamlet, then round the
# foot of the wall, up it, over the fell and down to the flat again.
point 290 562                  # start / finish
point 340 562                  
point 395 561                  # the market street
point 450 561                  
point 505 562                  
point 545 562                  
point 560 562                  # round the foot of the wall
point 586 555                  
point 605 536                  
point 612 510                  
point 605 484                  
point 586 465                  
point 565 458 at 31            # the climb begins
point 532.5 458 at 33.6        # leg 1
point 500 458 at 36.2          
point 483 451 at 36.45         
point 476 434 at 36.7          # hairpin 1
point 483 417 at 36.95         
point 500 410 at 37.2          
point 535 410 at 39.8          # leg 2
point 570 410 at 42.4          
point 587 403 at 42.65         
point 594 386 at 42.9          # hairpin 2
point 587 369 at 43.15         
point 570 362 at 43.4          
point 535 362 at 46            # leg 3
point 500 362 at 48.6          
point 483 355 at 48.85         
point 476 338 at 49.1          # hairpin 3
point 483 321 at 49.35         
point 500 314 at 49.6          
point 535 314 at 52.2          # leg 4
point 570 314 at 54.8          
point 587 307 at 55.05         
point 594 290 at 55.3          # hairpin 4
point 587 273 at 55.55         
point 570 266 at 55.8          
point 535 266 at 58.4          # leg 5
point 500 266 at 61            
point 483 259 at 61.25         
point 476 242 at 61.5          # hairpin 5
point 483 225 at 61.75         
point 500 218 at 62            
point 535 218 at 64.6          # leg 6
point 570 218 at 67.2          
point 608.2 205.6 at 67.6      
point 631.8 173.1 at 68        # the sweep over the fell edge
point 631.8 132.9 at 68.4      
point 608.2 100.4 at 68.8      
point 570 88 at 72             # over the fell
point 500 84 at 72             
point 430 88 at 73.2           # a rise across the fell to a hump
point 400 89.71 at 74          # the hump's lip
point 360 92 at 72.6           # the landing, going down off the rise
point 300 88 at 72             
point 262 88 at 72             # round onto the run-up
point 235 97 at 72             
point 217 115 at 72            
point 210 140 at 72            # the run-up: level, and dead straight to the lip
point 210 170 at 72            
point 210 200 at 72            
point 210 240 at 72            
point 210 286 at 72            # the lip
point 210 326 at 58            
point 210 396 at 44            # the landing hill (the `landing` line shapes it)
point 210 471 at 33            
point 210 514 at 30            # the flat again
point 217 540                  
point 234 556                  
point 260 562                  

# The ski jump. The run-up is level and straight for 150 m. The road then
# kicks up 8 m and a kart leaves it with its nose up, as off Lowmouth's
# breach but two to three times as far, two to three seconds in the air.
# The landing hill is shaped so that every kart meets it about as hard
# whatever its speed, and a faster one only flies further. A row of
# pads lies right across the run-up, and another across the kicker just as
# the first kick runs out, so every kart arrives at the lip on both.
jump 1957 8 40 boost
landing 1957 2183 39 10 80
pad 1828 full 8
pad 1933 full 8
ramp 1691 2191 24

# A low hump on the fell, as at Lowmouth's breach: a straight run-up rising
# gently to a lip with a short kick, and the road falling away past it so a
# kart lands going downhill about a second later.
jump 1593 1.2 12

# The switchbacks are cut into the wall and built up on it, never on decks.
ramp 403 1449 22
bank 485 577 2
bank 630 722 2
bank 775 867 2
bank 920 1012 2
bank 1065 1157 2

# Walls high enough to hold a kart that runs wide against the hillside:
# where the fjord wall falls away. The flat, the street and the fell are
# open.
walls 413 1229 2.0
# But none on the insides of the hairpins: flat run-off level with the
# road, room to slide or brake round. Their outsides keep a 2 m wall at the
# kerb (the OUTER WALLS block at the end, from
# tools/course/kaldvik_outer_walls.py: `walls` can't wall one side only).
walls 488 573 0
walls 633 718 0
walls 778 863 0
walls 924 1009 0
walls 1069 1154 0
# And low ones up the kicker, whose sides drop away: karts side by side
# there must not rub each other off it.
walls 1877 1956 1.2
# The market street: a narrow run-off, the fair's stalls close either side.
verge 80 275 - 3

# The market street: on ice between the stalls.
surface 90 245 black_ice

# Smashables: market stalls' crates on the inside of the bend off the
# flat.
smash 295 left 4 crates
smash 340 left 4 crates

items 60
items 743
items 1482

# Width: 14.5 m. The market street is narrower, on ice between the
# stalls; the hairpins are wide and the legs between them less; the fell
# is open, and the kicker and the landing hill are one width, so a kart
# that comes down crooked still has road under it. The hump on the fell is
# 16 m, lip and landing alike.
width 80 250 13
width 398 1219 15
width 485 577 24
width 630 722 24
width 775 867 24
width 920 1012 24
width 1065 1157 24
width 1550 1650 16
width 1791 2245 20

# OUTER WALLS: generated by tools/course/kaldvik_outer_walls.py, a wall on the outside of each hairpin only
# [215 `add prism` lines folded here, generated by a script; the first was: add prism 35.01 38.10 504.64,470.16 502.26,470.62 502.18,471.81 504.59,471.36 mat basalt]
# END OUTER WALLS
```

## The world round it (chronicle.json digest)

Event types: place x16, area x4, heightmap x1, terrain x1, lamp x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: rolling over the fitted land
- `place stall_green` (x5): a market stall for the winter fair
- `place stall_red` (x5): a market stall for the winter fair
- `place market_spruce`: the fair's spruce, hung with lights
- `place white_church`: the hamlet's white church
- `place rorbu` (x3): a fisherman's cabin at the head of the fjord
- `place aframe_cabin`: a hut on the fell
- `lamp`: the fair's lights strung over the market street
- `area the Market`: the Market
- `area the Switchbacks`: the Switchbacks
- `area the Fell`: the Fell
- `area the Jump`: the Jump
