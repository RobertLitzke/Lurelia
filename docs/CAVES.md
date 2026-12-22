# Caves

A cave is a set of tubes the chronicle carves out of the rock (`lava_tube`, `passage`, a
`network` with a `height`). A tube that names a cave kind is shaped, dressed, lit and
populated by that kind; one that names none is carved as the plain round bore it always was,
so worlds that don't opt in are unchanged.

The kinds live in `library/caves/`, one file each, read as `library::CaveDef`
(`crates/lur_world/src/library/cave.rs`). The generator side is
`crates/lur_world/src/world/cave.rs`, the light `src/game/cave_light.rs` and the
`cave_share` block in `scene.wgsl`.

## Naming a kind

```json
{"event": "lava_tube", "path": [...], "radius": 4.5, "depth": 9, "cave": "lava_tube_cave"}
{"event": "passage", "path": [...], "height": 23.5, "radius": 6.5, "cave": "limestone_cave"}
{"event": "network", "height": 20, "nodes": {...}, "links": [...], "cave": "limestone_cave", "radius": 2.2}
```

A `network` with a `height` and a `cave` carves its links as tubes of that kind, `radius` m
round, instead of boring them with the link's kit. Its floor stays at `height`, and where three
or more links meet it opens into a chamber half as wide again with the floor level with theirs.

The floor of every cave tube lies `shape.floor * radius` below the centre line and does not move
as the passage swells, so a `place`, `lamp` or `find` set on the floor before the kind was
named still sits on it while `floor` is 0.55, the old bore's.

A `passage` takes `heights`, one per path point, in place of its one `height`, for a stair or a
ramp down.

## A whole system from one event

```json
{"event": "cave_system", "at": [1430, 620], "cave": "limestone_cave", "depth": 26, "levels": 2, "poi": "the Undercroft"}
```

`cave_system` lays a cave from the world seed (`world/cave_plan.rs`): halls joined into at
least one loop by passages that pinch to 0.72 of their width before each hall, rooms at the
ends of ways, two or more ways in, one of them coming out on a balcony high in a hall's wall,
and with `levels` over 1 a shaft and a walkable ramp between each two. Every room can be
reached on foot without the shafts. Floors climb at most 0.42 m a metre and the roof keeps
2.5 m of rock over it up to the last 18 m before a mouth.

| Key | Default | |
|---|---|---|
| `at`, `cave` | | where the first hall lies, and the kind |
| `reach` | 80 | how far from `at` the halls may lie, metres |
| `height`, `depth` | 26 deep | the upper floor above the sea, or its depth under the land at `at` |
| `levels`, `drop` | 1, 12 | how many floors and the metres between them |
| `halls`, `ends`, `entrances` | 4, 2, 2 | how many of each; a lower level has one hall fewer |
| `balcony` | true | one way in comes out high in a hall |
| `radius`, `hall` | 2.2, 3 times that | a passage's and a hall's radius |
| `lining` | | a material over the roofs of the end rooms |
| `poi` | | names the first end room and the mouths |

It tries up to 400 layouts and fails with the reason when the ground has no room for one:
it wants a hill or a scarp with 35 m or so of rock over `at`. The build report lists every
room with its floor, for the `place`, `lamp` and `find` that go in it. Its tubes are `laid`:
their size is what the plan says, with no pacing of the kind's own on top. An exe older than
the event can't load a world that uses it.

## Which caves have a kind

Lava tubes: Kitehold (the tubes and the glowing gallery), Glassfall and Redrock. Limestone:
Hemlow's network and its three glow-worm rooms, and Windbarrow's chalk passages under the
Flint Down (chalk is a limestone; the passages keep their own `cave_chalk` wall). Sea caves
(`sea_cave`, wide and low, cool light thrown up off the water): Gannet's sea cave and grotto,
Jadewater's four cenote waterline notches and its blue hole. Ice (`ice_cave`, blue ice lit
through, icicles): Jokulgil's mine, as a cave network at its old floor height. The `crypt` is
under the chancel of Hemlow Abbey, and the `glow_worm_grotto` is the Glimmer, a `cave_system`
in the west of Hemlow Edge.

Jadewater's passages through its lagoon towers stay plain bores. The towers are drawn on their
own, not in the height field, so neither the carve nor the cave light knows they are roofed;
a kind there would change only the wall. Tunnels people dug (Jadewater's doorway and bridge
tunnels) stay plain.

## What a kind holds

- `shape`: the cross-section as multiples of the radius. `wide` and `tall` (an ellipse), `floor`
  (where the flat floor cuts it), `tilt` (metres sideways per metre up: the strata's dip, one
  wall overhanging, the other stepping back), `rough` and `grain` (how far and how finely the
  wall wanders), `bench` and `bench_at` (ledges along both walls below that share of the
  height, as a lava tube leaves).
- `pacing`: pinch and release along the passage. Its size swings between `squeeze` and
  `swell` times the radius, `every` metres apart on average; `rooms` toward 1 keeps it mostly
  tight with sudden rooms. A cave of a kind meets the sky only at its mouths (the open ends
  of its tubes, `World::cave_mouths`, and 24 m back from them), at its skylights and shafts,
  and where its line runs in the open air. Everywhere else it keeps 1.2 m of rock under the
  ground, even where the plain bore would have broken through (`cave::may_open`). A shaft
  stops at the passage it opens into. A `lava_tube` of a kind also sinks its line so its biggest room keeps 2.5 m of rock
  over it away from the mouths (`Cave::rise`): a roof a metre under the grass reads as open
  air.
- `wall`, `floor`: the rock round the hollow and a skin on the floor. An event's own `wall`
  wins over the kind's; its `lining` still covers the roof.
- `formations`: what grows, generated as the chunk is carved. `drip` is a stalactite with a
  blunter stalagmite under it (`stand` of its length), joined into a column where they would
  nearly meet; `hang` is thin drips from the roof only (lavacicles, straws, icicles); `boulder`
  is fallen roof lying toward the walls. Each has `spacing` (a jittered grid, metres),
  `chance`, `length` and `radius` ([low, high]). Nothing stands in the middle `walk` share of
  the passage, and what hangs there leaves `headroom` m. Formations grow only under rock, never
  under a skylight or out of a mouth, and only into air.
- `lining`: a material over the roof where the event names none.
- `bays`: masonry in place of worn rock, repeating every `every` metres along the passage
  (`world/cave_bays.rs`): an `arch` across it in `mat`, two rows of pillars (`pillar`, their
  radius) where it is over `aisled` m wide, and `rows` of `niche`s in both walls, the `closed`
  share of them behind a slab and `lies` in some of the rest. It goes with `shape.vault`,
  straight walls under a vault with flat ends. Niches are left off a sloping passage, and arches off one with no roof over
  it. The `crypt` uses it.
- `light`: how the cave is lit when nothing else lights it (below).
- `creatures`: what lives there, wanted in place of the biome overhead's lists while the player
  is in a cave of this kind (`creatures/spawn.rs`). In a cave it is always night, so nocturnal
  animals are out at any hour. Walkers and circlers can be placed in a cave: a circler (a bat)
  gets a circle fitted to the hollow (`cave_circle`), keeps to it, and takes no part in
  displays. Flocks and the other movers steer by the land overhead and are never put there.

Kinds inherit: `"like": "limestone_cave"` takes the parent whole, and `shape`, `pacing` and
`light` merge key by key, so a new kind can be a few lines.

## Darkness by kind

While the camera is under the land in a cave of a kind, everything well under the land takes
that kind's light instead of the sky's: `fill` (a hue; only its colour counts) times `level`
(a share of the open sky's shade light, so it doesn't follow the hour), brighter on floors
than roofs by `floor_lift`, with the creases darker. `fog` and `fog_density` replace the open
air's haze, and `wet` darkens and glosses the rock in streaks down the walls, less on the
floor, since wetting turns a dark floor black. `exposure` is the most the eye opens up in
there. The eye adapts to what it sees (render/adapt.rs): each frame the log of the scene's
mean brightness, weighted to the middle of the view, is eased toward, in about half a second
when the view brightens and two when it darkens, and the tone map opens the exposure by
(0.18 / that) ^ 0.6, never under 1 and never past the cap. The cap is the kind's `exposure` as
far as the camera is in a cave of a kind, 1.3 at night outside and 1 by day outside, so the
daylight grades are untouched. A camera that jumps more than 12 m in a frame takes the new
view at once. All of it eases in over about a second as the camera
goes in through a mouth and out again as it comes back to the day.

`level` acts on the floor's own colour, so a dark floor material needs a higher level: a
lava tube's crust at 80 or so in sRGB reads at 0.4, and went black under 0.2.

The aim is that shapes read, not that the cave is bright: no walkable floor goes to black, an
edge or a drop reads 4 to 6 m ahead without a lamp, and the cave stays dark enough that
skylights, glow-worms and lamps stand out.

| Kind | Level | Mood |
|---|---|---|
| `limestone_cave` | 0.45 | warm, wet, readable |
| `lava_tube_cave` | 0.4 | dark basalt, faint ember warmth, skylights stand out |
| `glow_worm_grotto` | 0.32 | cool and dim under a roof of lights |
| `crypt` | 0.26 | dry stone, dark past the lantern |

Planned kinds, as a share of these two: ice cave brighter than limestone, ruin hall about
the same, cenote or sunken river a little darker, fungal or crystal half. The
grotto was tried at 0.2 and its floors went black.

## Skylights

The land's height field stops the sun over a whole cave (scene.wgsl `under_land`), so each
frame the game tells the shader of the eight skylights and shafts nearest the camera
(game/cave_light.rs `openings`): every tube that runs up and down and comes out at the land,
as its mouth on the land and its foot where it comes through the roof of the passage under
it. Under the land a point takes the sun when its ray toward the sun passes through both
(`through_opening`), which puts a patch of sun on the floor or the wall when the sun is high
enough to reach down; the cave's air scatters it into a shaft, brighter looking toward the
sun (`haze_at`, `SHAFT_GAIN`); and the rock round the foot takes some of the sky's light and
of the sun bounced off the floor, most on the faces turned toward it (`opening_glow`). A
deep, narrow shaft lets the sun down only near midday, as a real one does.

## The lantern

The player carries a warm lantern (' turns it on or off; it starts on). It is one light of
its own in the frame's uniforms (`FrameParams::lantern`, common.wgsl `lantern_light`), not one
of the 1024 placed lamps, and it lights whether or not the lamps are on. It shows only where it
is dark: as far into a cave of a kind as the camera is, or as far as the sun is under the
horizon, so it never washes a sunlit field. It reaches 8 m, with the brightest of it in the
first two or three (game/cave_light.rs `lantern`). Nothing draws the lantern itself yet.

## Adding a kind

1. Write `library/caves/NAME.json`, starting from the nearest kind with `like` where one fits.
2. Name it from a carving event in a test world and shoot it from the floor at eye height
   (`--pos X,FLOOR+1.7,Z`) and from a room's edge, at midday and at night: the cave's own
   light should make the two look the same.
3. `--validate` checks its materials and creatures.

## Sky inside a hall

Sky or gaps in a cave wall in a headless shot mean the land there had not loaded when `--wait`
ran out, and the run prints how many columns were missing. A big hall costs more to generate
than open ground: about 135 ms a column at full detail in Xtabentun's Hall under the Ceiba.

## Glowing linings

A tube whose lining `casts` light (glow-worm roofs, lumen moss, lantern film) gets a light
every 6 m or more along it, under the roof, lit at every hour (world/glow.rs
`lining_lights`, kept in `World::cave_lights`). Each is 0.4 of the material's own `casts`
strength, since along a cave they overlap. The game sends those within 60 m of their reach
from the camera, and they come from a share of their own: 128 of the 1024 lamps are kept for
cave lights (lur_scene lamps.rs `CAVE_MAX`), so a town at night beside a cave can't put it out.

## Not built yet

Water under rock, formations as meshes rather than
voxels, and the other kinds in the table. The eye doesn't blow out on the way out of a cave:
the cap drops to 1 as the camera leaves, and nothing closes the exposure down under 1.
