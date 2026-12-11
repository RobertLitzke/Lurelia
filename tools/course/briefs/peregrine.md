# PEREGRINE RIDGE (`peregrine`)

A fast, flowing circuit across the chalk downs: a long drafting straight, a banked climb up Falcon Crest, a tight ridge hairpin, a plunge into the Chalk Bowl, and technical S-bends over West Knoll.

Source: `tools/course/maps/peregrine.track`, world `worlds/peregrine/`. World size 512.0 m, biomes: chalk_down, feathergrass_sea, seabed.

## Numbers (report.txt)

```
peregrine: 1404 m round, 27 points, road 13 to 18 m, open verges
points round the lap: 0, 58, 118, 178, 237, 295, 354, 412, 469, 522, 564, 604, 646, 700, 748, 799, 855, 911, 961, 1010, 1060, 1113, 1172, 1230, 1289, 1334, 1371
tightest bends: 18 m at 605 m (383,148), 26 m at 1335 m (64,413), 26 m at 562 m (419,168), 26 m at 961 m (138,96)
climb 31.1 m, lowest 32.1, highest 63.2; steepest grade 13% up at 231 m
checkpoints at 468, 936
shapes 0, structures 0
laps 3, rivals 3, vehicle kart; a race is about 169 s
no problems
```

## Layout (.track, generated runs folded)

```
# Peregrine Ridge: a fast, undulating kart circuit across the chalk downs.
# Units in metres: x east, z south, from the world's north-west corner.
track peregrine size 512 style downs
title PEREGRINE RIDGE
blurb A fast, flowing circuit across the chalk downs: a long drafting straight, a banked climb up Falcon Crest, a tight ridge hairpin, a plunge into the Chalk Bowl, and technical S-bends over West Knoll.
race laps 3 rivals 3 vehicle kart
road 14.5 bank 1.25
land 32 10
hour 16.5

hill 410 315 150 36     # Falcon Crest: +36 m eastern ridge climbed after Turn 1
hill 280 230 95 -12     # The Chalk Bowl: -12 m hollow in the central valley
hill 125 135 110 20     # West Knoll: +20 m hill feeding the downhill S-bends

# Centreline in race order; first point is the start/finish line heading east.
# Third value is RISE (metres above/below smoothed terrain). The road cuts up to
# 5 m into Falcon Crest (the `at` points) so it is down off the ridge before the
# hairpin: a hairpin that falls steeply has a steep, lumpy inside edge.

# Sector 1: Main Straight & Skyline Sweeper
point 118 448           # start / finish line, heading east
point 176 450 -1        # subtle compression mid-straight
point 236 450 -0.7      # high-speed drafting zone
point 296 448 1.3       # braking and turn-in zone
point 354 438 2.1       # Skyline Sweeper entry
point 406 412 1.6       # long banked left-hander to charge drift boost
point 444 368 1.1       # climbing the flank of Falcon Crest
point 458 312 at 59     # cresting the eastern ridge
point 448 256 at 53.5   # fast ridge run

# Sector 2: Ridge Hairpin & The Chalk Bowl Plunge
point 430 206 at 47.5   # leveling out before braking so karts hold the apex
point 418 166           # Ridge Hairpin entry
point 384 148 2.2       # Ridge Hairpin apex (~17 m radius)
point 352 174 1.9       # hairpin exit diving toward the valley
point 322 218 -0.6      # steep descent into the Chalk Bowl
point 280 240 -1        # bottom of the hollow (high-G compression curve)
point 232 224 2.1       # slingshot climb out of the bowl (built up to ease the grade)
point 198 180 1.3       # transition toward West Knoll (embankment under the climb)

# Sector 3: The Feather Esses & Final Chicane
point 174 130 -2.1      # S-bend entry climbing West Knoll
point 138 96 0.8        # crest at the top of the Esses
point 92 108 0.8        # alternating mid-S switchback
point 68 150            # lower S-bend exit
point 84 200 -0.5       # downhill acceleration zone
point 102 256           # western back-straight
point 96 314 0.6        # mid-straight crest before braking
point 74 368            # Quarry Chicane entry (left)
point 64 412            # final corner apex (right)
point 86 440            # exit onto the main straight

# The Ridge Hairpin banks a little less than the rest, so its inside edge
# (where karts clip the apex) isn't steep and lumpy.
bank 520 680 0.8

# Width: 14.5 m. The main straight is wide for the start and for passing,
# and so is the Ridge Hairpin; the Chalk Bowl a little wide; the Feather
# Esses and the Quarry Chicane are narrow and technical.
width 1390 200 17
width 545 700 18
width 700 800 16
width 900 1075 13.5
width 1270 1365 13
```

## The world round it (chronicle.json digest)

Event types: heightmap x1, terrain x1.

- `heightmap`: the land the track is laid over, fitted to the road by tools/course/track_file.py
- `terrain`: rolling over the fitted land
