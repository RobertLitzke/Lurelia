# Architecture

How the code is split and where a new thing goes. GUIDE.md covers what the
game does in detail; this file covers where to change it.

## Layers

Each layer may use only the layers listed for it, never the app or one it
doesn't list. Every layer but the app is a crate in `crates/`, so Cargo stops
two of them from using each other. It can't stop one from adding a crate it
shouldn't use, so `src/layers.rs` lists what each may use, and `cargo test`
fails when a file uses anything else. A new crate or a new file in `src/`
needs adding to `LAYERS` there. `EXCEPTIONS` is empty, and should stay so.

A game without voxels can use the first seven (base to shell). `protos/` has two
small games built on them alone: a city builder (`blocks`) and some musket-age
drill (`line`). They show whether those crates have what another game needs.
From the bottom:

| Layer | Crate | May use | What |
|---|---|---|---|
| base | `lur_base` | nothing | small helpers with no game knowledge: Fx hash, blur, compass bearing, noise, the sun's path, frame pacing and tracing |
| body | `lur_body` | base | bodies with nothing holding them up: rigid parts joined at shared joints, falling, sliding and settling on any ground (`limp`). Bones come in as points in metres, so voxel rigs (lur_play's `anim::limp`) and mesh skeletons (the `line` prototype's soldiers) share it |
| audio | `lur_audio` | base | the output device, the filters and noises that sounds are made from, and `Synth`: a game writes its whole mix as one, and `Device` runs it on the sound thread |
| scene | `lur_scene` | base | plain data that says what to draw, with no GPU code: cameras with and without perspective and the rays for picking, sun and air, lamps, overlay lines, particles, the fonts' measurements, ordinary meshes and their copies |
| UI | `lur_ui` | base, scene | on-screen type: distance-field text (Cinzel and Cormorant Garamond Italic, and Racing Sans One, Russo One and Creepster for juice; all OFL), compiled in (rebake the atlas with `library/fonts/bake_atlas.py`); the list of things a screen draws; menus and the form the LOOK and EDIT pages share, both with each app's own choices; Lurelia's readouts (`readouts.rs`). The app gives it a logo (`font::set_logo`) |
| render | `lur_render` | base, scene, UI | the GPU device, shadow maps, the drawing steps, occlusion culling, ordinary meshes, the HUD's drawing, and `SceneRenderer`, which is all of them together for a game that needs nothing special |
| shell | `lur_app` | base, scene, UI, render | what a small game runs in: a window, input, a fixed-step clock, buttons, runs without a window, and a frame-rate meter. Lurelia has its own (`main.rs`) |
| world | `lur_world` | base, scene | the shared library and the world builder; voxels, meshing and streaming; the clock, weather and seasons; content definitions the layers above share (`defs/`); what can be heard, as data, and the queue it is posted to (`noises/`); what is drawn, as data (`world/drawn.rs`, `look.rs`, `grade.rs`, `plates.rs`, `polish.rs`) |
| voxel render | `lur_voxel_render` | base, scene, UI, render, world | Lurelia's renderer, on the shared one's parts: terrain, creatures, plants, particles, water, daylight, textures, post effects |
| play | `lur_play` | base, scene, world | creatures and how they move and act (`entities.rs` and friends; see `docs/CREATURES.md`); the player, walking, bike, glider, climbing, rope, kayak and four wheels; physics and models; the camera rig every mode hands the renderer; guns, shots, shells, bursts and damage, with no rules about why (`docs/SHOOTER.md`); bots' brains; the models and species of a built world (`worldmodels.rs`); the lifts and portals, stepped through `WorldParts`, which the tournament drives too |
| modes | `lur_modes` | base, scene, UI, world, play | what a mode is (`modes.rs`); the games a world can be played as: the shooter, with its zombie round, and the race; juice (`docs/JUICE.md`) |
| app | `src/` | everything | the session (one world, its player, creatures and saves, a fixed 60 Hz step) and whichever mode is being played (a `Box<dyn Activity>` in `Game`); the window and screens (title, launch, settings, loading, playing, pause menu, help, race setup); the games in `library/games/` (`games.rs`); what a run was launched with, key table, CLI and dev tools; the camera (film, tasks, scrapbook) and screenshot mode; the LOOK page (F7) and the EDIT page (F8), which show a creature or plant in a studio with its library entry beside it, written back to `library/` (`docs/LOOK.md`, `docs/EDITOR.md`); Lurelia's sounds (voices, effects and calls, all synthesised) and what the ear gets from the world; the checks on the library (`libcheck.rs`) |

Short paths in this file and the docs (`world/gen.rs`, `shooter/round.rs`) are
from the `src/` folder of whichever crate has them. Inside a crate,
`crate::world` and the like mean the same as they do in the app: each crate's
`lib.rs` brings in the lower crates' modules under their short names.

World, play and modes have no GPU code and don't depend on `wgpu`. They make
the plain data above, and the renderer draws it without knowing which animal,
car or mode it came from.

`crates/lur_world/src/world/survey/{mod,build,graph}.rs` are part of the key
that says a world's `survey.bin` is up to date. Any change to them but a
comment, even to an import, means every shipped survey has to be made again.

A built world is kept in `cache/worlds/NAME.bin` (`world/cache.rs`, git-ignored)
and read back instead of built when its key matches: lur_world's and lur_base's
source less comments (hashed by `crates/lur_world/build.rs`), the world's own
.json and .bin inputs and those of every neighbour it reaches, and the library
folders a build reads. A hit costs about a second, most of it loading the
library, where a build of a 1536 m world costs 4 to 15 s; a world that names
neighbours no longer builds them when it is cached. A field added to `World`
must be added to `cached_fields!` there, or the build fails. `VG_NO_CACHE=1`
builds without it; worlds wider than 2048 m are not cached. Trees are written
last, after an offset in the header, so a world can be read without them
(`cache::read_opts`) and its trees alone (`cache::read_trees`). `--validate`,
`--gazetteer`, `--seam` and `--survey` always build afresh.

An atlas (`worlds/uberworld/atlas.json`, `world/tiles.rs`) lays linked worlds
out side by side from their `neighbours` links and builds each as a tile against
one shared library, cached as `NAME@ATLAS.bin`. `Generator::atlas` holds a
generator per tile and hands each lookup to the tile holding the point, in that
tile's coordinates; the streamer caps an atlas's quadtree at level 6 so every
column lies in one tile. The atlas origin is the north-west corner of the
whole layout, so any tile, the start tile included, can lie away from it.
`Generator.world` is the start tile. Game code that needs the world where the
player is uses `Game::here()` (the tile and its corner) or
`Generator::worlds()`, not `Generator.world`, and anything read from a tile's
`World` is in that tile's own metres until its corner is added. An atlas save
keeps each tile's edits and herds in `saves/<atlas>/<tile>/`, and the player's
place from the corner of the tile they stood on. `worlds/uberworld` holds all
seven linked worlds. The overhead map (`src/game/map.rs`) is a mosaic of each
tile's `world/atlas.rs` picture, cached beside its build as `NAME@ATLAS.map.bin`.

In an atlas only the start tile keeps its whole trees in its `World`. The
others hold far copies (`world/far.rs`, cached as `NAME@ATLAS.far.bin`), which
draw exactly what the whole trees do at 1 m voxels and coarser, and every tile
draws those levels from them. `Game::follow_rings` reads a tile's whole trees
back from its cache in the background as the player nears it and lets them go
when they leave (notes/UBERWORLD_PLAN.md, "Tiles in memory"). Creatures read
every tile through `creatures/lands.rs`, and each tile keeps its own herd
roster (`Entities::rosters`).

A helper that other crates' tests use is behind
`#[cfg(any(test, feature = "testing"))]`. Only dev-dependencies turn that
feature on.

### Drawing

A frame is drawn by `Feature`s, each of which draws what it has in fixed,
ordered `Step`s (`lur_render/src/pass.rs`): solid things, marks on them, the
sky, see-through things, and overlays. Shadow maps are drawn first. Lurelia
draws everything as one feature, `Land` in `render/mod.rs`, because its order
matters within a step too. The shaders' bind groups are the same for every
feature:

| Group | Main pass | Shadow pass |
|---|---|---|
| 0 | the frame's numbers (`Frame`), then any of the game's own | the same |
| 1 | the shadow maps | the map's matrix |
| 2 | the game's data: voxels, materials, Lurelia's maps | the same |
| 3 | one feature's own data | the same |

Lurelia's `Globals` starts with the engine's `Frame`, so both sets of shaders
can read one buffer. `FRAME_FIELDS` in `common.wgsl` is filled in from
`lur_render/src/frame.rs`. Meshes are lit by whatever shader text the game
gives as their `Lighting`.

## Engine seams

- **Voxel queries.** `Store::cell(x, y, z)` says how a voxel behaves for
  movement (open, passable, foliage, solid); `Store::solid`, `top_below` and
  `ray` (distance, face normal, material) build on it. The world height comes
  from the world, not a constant.
- **Foliage shapes.** `world/canopy.rs` holds the four shapes a crown is built
  from (ball, filled dome, flat plate, sleeve along a limb) and measures each
  one as a single normalised distance, so `world/stamp.rs` rasterises all four
  through one loop. `world/flora.rs` decides which shapes a growth form reaches
  for; nothing else knows the difference.

- **Stamps.** `world/stamp.rs` holds everything that presses itself into a
  chunk's voxels: a trunk with its branches and leaf blobs, a hanging vine, a
  crust of moss or a shelf of fungus. `world/gen/column.rs` hands each one the
  chunk (`Stamp::press`) and never asks what kind of thing it is, so a new kind
  of feature is a function there and an arm in `Stamp for Tree`, not another
  branch in the generator. The rest of what a world draws into chunks
  (tunnels, placed structures, a city, ribbons, bones) goes the same way
  through `world/gen/layers.rs`: a `ColumnLayer` says what it has near a
  column, how high its chunks must reach and how to draw it, so a new kind is
  a layer in its own file and a line in `LAYERS`.

- **Lines through the world.** `world/route/` turns a polyline and a kit
  (`library/kits/*.json`) into geometry: `cost.rs` finds the line over the
  land, `mod.rs` grades it and cuts it into segments, `ribbon.rs` decides
  each voxel column from the kit's cross-section, and `plan.rs` lays out a
  settlement's streets and the plots on them. Roads, fences, bridges,
  boardwalks and bored passages all go through it, so none of them is a
  structure with a fixed length or a quarter-turn bearing. See
  `docs/ROUTES.md`.

- **Generated land.** `world/chronicle/hydro.rs` routes water over a coarse
  copy of the height field (every cell to the sea, hollows filled to their
  lips), counts what drains through each cell, cuts where a lot does, and
  turns the streams into lines. `terrain` makes the land from a sketch,
  `drainage` cuts it with that water, and `glaciate` puts a `trough` down
  every stream that collects enough ice. None of them draws a line an author
  typed, which is why their maps do not look ruled. What they make is named
  (`EventCtx::seat`), and later events build from those names (`Pos::Rel`,
  the `seat` event), so a village follows its fjord when the land changes.
  Worlds made before this (`landmass` and stamped landforms) are unchanged.

- **Neighbours.** A world that names `neighbours` in its world.json is
  built to meet them (`world/seam.rs`). `worldload::edges_for` builds each
  neighbour first, with its own library, and takes a strip off its edge;
  `build_world_with` then blends the land into the strip after the
  chronicle (all edges at once, the neighbour's small shapes mirrored),
  lays each river crossing onto the neighbour's channel once the water
  settles, leans the coast and river distances toward the neighbour's
  after `Fields::derive`, hands its biomes over mirrored, drops trees that
  would stand in the neighbour's crowns, and keeps the neighbour's rock for
  the cliffs near the edge (`World::seam_rock`). The neighbour is built before the world's own
  library is installed, since building one installs its material table.
  The older world never changes.

- **Seeds.** Everything a world generates is seeded by a key that stays put
  when the world is edited: an event by its kind, its year and which of that
  kind in that year it is (`world/chronicle/mod.rs` `event_keys`), a biome by
  its name and one of its plants, features or collectibles by its own name
  (`world/flora.rs` `name_key`, `use_key`). Keying by a place in a list means
  adding an entry in the middle moves everything after it, which would
  reshuffle land that is already built. A world that says `"seeds": 1` in its
  `world.json` keeps the older list-position keys, which every shipped world
  does so its land stays as built; a new world leaves the field out.

- **Towns.** `world/town/` grows a town from a few inputs and returns a
  plan (streets with ranks, building footprints, squares, walls, fields)
  without touching voxels or the library; it reads the land through its
  `Ground` trait. The `town` event hands the footprints and streets to the
  city code below as if they had been imported, grades the streets, and lays
  the walls and fences as route ribbons. See `docs/TOWNS.md`.

- **Cities.** An imported city (`city.json`) is drawn with a *kit*:
  `library/cities/<name>.json`, named by the `city` event's `"kit"`. The kit
  says what each part of a city is made of by job (road, pavement, deck,
  doors, plinths) rather than by name, and may remap names the import file
  chooses for itself. A theme is a kit with `"like": "modern"`, a remap and a
  little ivy -- the same entry either way, so nothing a world sets there is
  out of another world's reach.

- **Materials.** `world/matlib.rs` holds one table: faces, smoothing,
  rounding, passable, and behaviour flags (`flag::GLINTS`, `WATER`,
  `FOLIAGE`, the tint flags). Library JSON sets them; the shaders read the low
  byte. Ids are u16 (`material::Mat`, 4096 of them, library ones from 17).
  Saves store material names, not ids.
- **Packed quads.** `mesh/quad.rs` defines the 16-byte quad; the shaders get
  the same field positions through the generated prelude. Its material fields
  are bytes that index the chunk's palette (`mesh::Palette`), uploaded just
  before the chunk's quads; the vertex shaders turn them back into ids
  (`chunk_mat` in common.wgsl).
- **Shaders.** `render/shaders.rs` assembles every WGSL module and prepends
  constants generated from Rust (shadow size, fade distances, wind, quad
  layout, material flags). `cargo test` parses and validates every module.
- **Renderer.** `Renderer::new` needs only the device and screen;
  `set_world`, `set_mist`, `set_models` (with the palette), `set_look` and
  `set_grade` give it a world, so switching worlds keeps the device resources.
- **The grade.** `world/grade.rs` holds a style's three gradient strips and
  its nineteen knobs. The strips go to the GPU as one 256x3 texture (row 0 by
  distance for the haze, the low sky and the shadowed light; row 1 the
  luminance tint; row 2 the gradient map) and the knobs as one small uniform.
  The knobs are sent each frame and the strips when they change, so nothing
  about the grade is baked into a shader.
  `lookpage.rs` is the LOOK page (F7) that edits them live, with a colour
  picker for the stops, and writes the result back to the look file;
  `docs/LOOK.md` explains every value.
- **The studio.** The EDIT page (`editor/`, F8) stands one library entry in
  front of the camera to be looked at and tweaked. Two seams carry it:
  `Generator::studio_floor` lays its grey grid platform as generated ground
  (so nothing of it reaches a save, and the plant being previewed is drawn
  after it), and `Generator::studio` is a list of trees `trees_near` appends
  from, which is how a plant preview is drawn by the world's own code. A
  creature subject is appended after everything the world loaded -- models,
  species, palette colours -- so dropping it is a truncate.
  `docs/EDITOR.md` has the rest.
- **The camera rig.** `rig.rs` holds the `Camera` every mode hands the
  renderer and the `Chase` that any of them may have. A first-person view is
  `Camera::looking`; a third-person one is a `Chase`, which keeps the follow
  point that trails the body between steps (`begin_step`, `follow`) and turns
  it into a camera when the frame is drawn, pulled back out of the ground and
  aimed so the screen's centre is where the subject is looking. `Game::camera`
  picks whose camera this frame is. `src/camera/` is a different thing with a
  similar name: the photographic camera (film, tasks, the scrapbook).

- **The body and what it rides.** `Player` is a body that walks; `Ride` is
  what it is riding, and `Game` holds the two side by side. A ride steers the
  body it carries (`Ride::step` takes `&mut Player`), which is why the ride
  cannot live inside the player, and a shooter's bots each own a `Player` that
  would otherwise carry a bike, a wingsuit and a rope they never use. A bot
  steps with `Player::walk`; `Player::update` is the walk with a ride in front
  of it. Both stamp `begin_step` first, so the frame is drawn from where the
  body began even when a ride ends mid-step.

- **Sound.** `sound/` sits beside the renderer and has the same shape:
  `Game` is surveyed into a row of numbers (`Heard`, by `sound/bed.rs`) and
  the window hands it to the device once a frame with the listener's facing,
  the way it hands the renderer a `FrameParams`. One-shots go the other way
  round: anything may post one with `sound::emit(Noise)` -- a kind and a
  world position, no more -- and the window takes them once a frame and
  places them against the listener. That queue is the one place sound
  reaches down the layers, and it is a no-op until a `Sound` (or a
  `--sound-bake`) is listening, so a headless match or a tournament pays a
  relaxed atomic load a shot. Combat posts its gunfire because only the
  trigger knows which fire mode went off; everything a match does besides is
  heard by `sound/watch.rs` comparing the player's and the bots' state from
  one frame to the next, so the shooter's rules know nothing about sound.
  Nothing in the audio callback allocates, locks or blocks: the moment
  crosses over through a `try_lock` and every number glides.

- **The weather.** `world/weather.rs` holds one global kind of day and turns
  it into a row of numbers (`Sky`): cover, overcast, haze, mist, rain, snow,
  heat, wind, and shifts to the grade. It knows nothing of the renderer or the
  creatures; three places read it. `render/daylight.rs` `weather` puts it over
  the hour's light, after `apply`, so it changes only the `Look`, the `Sun`
  and the `Air` the time of day already decided. The shaders get it as the
  `weather` field of the frame's globals (cover, rain, snow, wind) and in the
  post uniform (the falling rain and snow). The spawner multiplies each
  species' quota by `Sky::abroad`, which a `Taste` answers for. Fair weather
  is every multiplier 1 and every addition 0, so a sunny world draws exactly
  as it would with no weather. See GUIDE.md, "Weather".

- **The seasons.** `world/season.rs` holds which part of the year the world
  is in and splits into two halves, because a season is partly voxels. What is
  read every frame is a row of numbers (`Phase`: the green multiply, the
  straw, the grade shifts, the weather it leans toward, how much of each build
  of animal is abroad), and it crossfades over the first half of a season. What
  is baked into the mesh -- leaf colour, bare branches, blossom -- goes through
  `Turn`, which the generator holds in one atomic: every tree asks it which
  season it is wearing and answers from its own seed, so a turn of the year
  walks through a wood instead of crossing it. `flora::dress` is the one place
  a tree is put into those clothes, on its way out of `Generator::trees_near`;
  `Streamer::set_turn` is what has the loaded columns built again. Summer is
  every multiplier 1 and every addition 0, so a summer world draws exactly as
  it would with no seasons. See GUIDE.md, "Seasons".

- **What the weather leaves.** `world/damp.rs` is the weather's history: a
  few world-wide numbers (wet, standing water, frost in shade and in sun,
  fog in the hollows) stepped on the game clock beside the weather and the
  year. The shaders get them as the `damp` field of the frame's globals and
  decide where each shows from what they already know about a point (its
  slope, its hollow below the smoothed ground, its shadow), so there is no
  map of them; the fog goes in as more mist floor. Dry ground is every
  value 0. See GUIDE.md, "What the weather leaves".

- **Marks and senses.** `creatures/sign.rs` reads a ground material for how
  loud a step is and whether it keeps a print (`Tread`, by the material's
  key), and keeps the prints and trampled patches walkers and the player
  leave (`Marks`, worn by the weather). Walkers report footfalls through
  `Entities::steps`; the game lays them. `render/signs.rs` draws the prints
  as multiplied quads after the land; the trampled patches reach the sprite
  shader as a small map round the camera (`render/foliage.rs`). The same
  `Tread` and the weather feed the player's `Threat` (`game.rs`
  `player_threat`), which `creatures/startle.rs` sums by sense: sight,
  noise, closeness, scent. See GUIDE.md, "Stalking, prints and trampled
  grass".

- **Big bodies.** Walkers are capsules from rump to snout as well as boxes
  at their feet (`creatures/crowd.rs`, sized by `Model::reach`, measured
  from the voxels at load). `crowd::update` pushes apart any two that
  overlap after each step, herd.rs spaces members by the gap between their
  spines, and anything over 1.5 m tall turns at a limited rate (walk.rs
  `turn_rate`). Big walkers report shrubs in their way through
  `Entities::crush` instead of steering round them; `game.rs`
  `trample_shrubs` flattens them through `Streamer::edit_passing` and
  `creatures/trample.rs` stands them back up minutes later. Heavy footfalls
  carry a `Step::weight`, which `game.rs` `feel_steps` turns into a small
  jolt of the camera. See docs/CREATURES.md, "Big bodies in a herd".
  Large animals (`Species::large`) are spawned and kept twice as far out
  (`spawn::LARGE_REACH`), walk the generator's ground past full detail
  (`terrain::far_ground`), and are remembered where they were dropped and
  put back on the player's return (`creatures/tracked.rs`, held by
  `Entities::tracked`).

- **Lamps.** `lur_scene/src/lamps.rs`: point lights a world places (`lamp` event) or
  its glowing materials throw (`casts`, `world/glow.rs`),
  the only light anything with a roof over it gets. `Game::prepare_frame`
  picks the nearest to the camera; `lamp_light` in `common.wgsl` adds them in
  `light()`, unshadowed and untouched by the sky-openness map.
- **Under the land.** `under_land` in `scene.wgsl`, folded into
  `far_shadow`: the sun is stopped at the land's height field, because rock
  casts no shadow. The mesher only makes a face where a voxel meets air, so
  the inside of a hill is in no shadow map, and without this a slanting ray
  that travels through it would light the walls of anything buried (a cave,
  a cellar) in patches that crawl as the sun moves. A point below the field is inside the hill, unless the land
  within a few metres along the sun lies lower than the point itself, which
  is how a mesa's face or a canyon wall (carved under the plateau the field
  remembers) keeps its sun. VOXEL_SUNK_SHADOW=0 for comparisons.
- **Overlay.** `lur_scene/src/overlay.rs`: lines a mode pushes each frame
  (`Game::overlay`, or `Activity::overlay`), drawn as ribbons in the world,
  depth-tested or on top.

- **Juice.** `juice/`: announcements, effects and feedback the player can
  turn off. Activities report `Moment`s and `Feel`; a director for each way
  of playing picks recipes from `library/juice/`, whose words wear a style
  from `library/lettering/`. `Game::camera` is
  `plain_camera` with its effects on, and the post pass gets a `ScreenFx`.
  It never touches the game. See `docs/JUICE.md`.

## Adding things

- **A material, plant, structure, creature with existing verbs, biome or
  collectible:** JSON in `library/` (see `library/README.md`).
- **A city kit or theme:** JSON in `library/cities/`, named by a world's
  `city` event. `"like": "modern"` starts from the plain one.
- **A kind of weather:** a `weather::Kind` variant with its `sky` row, how
  long a spell of it lasts, what may follow it and how common it is. Every
  match on it is exhaustive, so the compiler lists the places to fill in.
- **A season** (a monsoon, a dry season under its own name): a `season::Season`
  variant with its `phase` row and what the trees wear in it (`leaf`). The
  year goes round the variants in order, visiting the ones a world has, and
  every match is exhaustive. Nothing else needs touching: the renderer, the
  generator and the spawner all read the row.
- **A look:** `library/looks/<style>.json`, or tune it in the game on the
  LOOK page (F7) and EXPORT, which writes that same file. A new style (a third
  set of shader paths) is a code change in `render/` and the shaders.
- **A chronicle event:** one file in `world/chronicle/events/` and one line in
  its registry (".claude/skills/worldgen/reference.md", "Adding an event").
- **A creature behaviour:** see `docs/CREATURES.md`.
- **A movement mode:** a `ride::Mode` variant. Its camera, HUD name and
  per-mode tables are exhaustive matches, so the compiler lists every place
  to fill in. Add a `ModeId` so worlds can allow or forbid it, and check its
  entry with `Ride::can`.
- **A vehicle:** a file in `library/vehicles/`. A subtype says
  `"like": "sand_rail"` and the numbers it changes (`beach_buggy.json` is the
  example); every key is in `vehicle/spec.rs`, with its default. A new body
  shape is a builder in `vehicle/draw.rs` named by the spec's `model`. A new
  way of handling (karts) is a `spec::Handling` variant and its tyre function
  beside `grip::slip`. A world lists what it has in `"vehicles"`, and one that
  lists none has the ATV (`fields::default_vehicles`). Nothing in
  `vehicle/` reads keys: `ride/drive.rs` turns them into `vehicle::Controls`,
  and a bot or a race would fill the same struct. `vehicle/bot.rs` is one:
  a `Driver` that follows a `Track` (a closed centreline and a width), aiming
  at a point ahead and planning its speed from the bends; its `Style` is what
  a race would vary per opponent.
- **A race:** a `.track` file built by `tools/course/track_file.py`
  (`tools/course/FORMAT.md`) into the world's `track.json`, the road frozen a
  sample a metre with its race furniture, which `chronicle/race_track.rs`
  stamps after the chronicle so the world round it can't move it;
  world.json's `race` block names it
  (`worlds/peregrine`, `worlds/vermilion`). The older `circuit` event lays a road over the land
  without that guarantee. `race/` is the activity; it reaches the
  seats' cars through `ActivityCtx` (seat 0's `ride`, the guests' in their
  `Seat`) in `Activity::after_bodies`, which `Game` calls once the bodies
  have moved, and writes its own records and ghosts to `ActivityCtx::saves`.
- **An activity** (a race, another kind of shooter): implement
  `modes::Activity` (tick, camera, HUD, overlay lines, which actions it
  takes) and add a `ModeId`. `Game` holds it as a `Box<dyn Activity>` and
  starts it from `Game::start_activity`, which calls the mode's own `start`
  in `lur_modes` (`race::start`, `shooter::start`). What `Game` needs from a
  mode is a hook on `Activity` with an empty default (its combat cues, its
  flashes, the cars it drives, its juice context, whether it is kept while
  parked, `outcome`). The sound and the headless tools, which are about one
  game, downcast with `lur_modes/src/active.rs`. Screenshot mode is the small example and `shooter/` the full one, which also shows how
  `Game::park_activity` keeps an activity aside while another borrows the
  slot.
- **More than one person at the screen** (`--seats N`, 1 to 4): seat 0 is
  `Game.player`, `ride` and `juice`; each other seat is a `modes::Seat` in
  `Game.guests` with its own body, ride, input, juice and message.
  `Game::swap_seat(i)` swaps a guest into those fields, so the camera, the
  frame, the HUD and the juice run unchanged for that seat, and a second call
  swaps it back. Every `Activity` hook that draws or tells a person something
  (`camera`, `hud`, `instances`, `held_instances`, `moments`, `note`, `zoom`,
  `feel`) takes the seat, and `ActivityCtx::guests` hands the activity the
  guests' seats. The renderer keeps one `ViewSlot` per seat and
  `render_view(i, rect, ..)` draws each into its part of the window
  (`Game::seat_views`: halves for two, quarters for three or four), each with
  its own HUD. In a race seats 0..N are karts 0..N and the rivals follow;
  in the arena each guest plays one of the match's bots (`shooter/seats.rs`)
  and the activity moves its body (`Activity::drives_guests`). Guests have
  no controls yet: a race's autopilot or the bot's brain drives them, and
  the world streams, and sound is heard, round seat 0 only.
- **An announcement or effect:** a recipe in `library/juice/` and a line in
  a director (`docs/JUICE.md`, "Adding to it").
- **A weapon:** JSON in `library/weapons/`; its shape in the hand is a
  `build` function in `combat/real/` and a row in `combat/real::REAL` (its
  name in `NAMES` too).
- **A light indoors:** a `lamp` event in the world's chronicle.
- **A different set of shooter rules** (one life, no respawn): a type with
  the `Rules` trait (`shooter/rules.rs`) in a file of its own beside
  `shooter/teams.rs`, `ctf.rs` and `zombies.rs`. `Shooter` is the one
  `Activity`: an `Arena` that runs the fighters, bots, guns, pads, seats and
  HUD, and the rules it calls wherever the games differ (scoring, respawns,
  what ends the round, bot orders, what is drawn and told). Every hook has
  the deathmatch's answer as its default. `rules::for_def` picks the rules
  from the map's shooter block; rules that need more than that are handed
  over by a constructor, as `Shooter::zombies` does.
- The camera is not an activity: its film, tasks and scrapbook outlive
  putting it away, so `Game` keeps it (`Game::camera`, `camera_actions`).
- **A photo task need:** a `camera::tasks::Need` variant with its `line`,
  how it is checked (`check` for the whole photo, `holds_for` for the
  subject) and where `make` may offer it. If it needs something the photo
  doesn't measure, add it to `camera::scene::Seen` or `Shot`.
- **A key:** a row in `input.rs` `BINDINGS`, and a `HELP` row if players
  should see it; the help screen is built from the table.
- **A world's allowed modes:** `"modes"` in its `world.json`.
- **The games a world offers:** `"games"` in its `world.json`, its own first
  (`launch::games`). The launch screen offers those and no others.
- **A game, or a variant of one:** a file in `library/games/` and its name in
  a world's `"games"`. A variant says `"like": "deathmatch"` and the rules it
  changes (`instagib.json`). `games.rs` holds every key and is the one place
  the map's rules, the game's and the launch screen's choices are put
  together (`GameDef::shooter_rules`, `race_rules`); `Game` starts the
  activity from the result without knowing which game it is. A new kind of
  game is a `launch::Mode` variant, an `Activity` with a `start` beside it, and
  its arm in `games.rs`.
- **Content that more than one layer reads** (a race's items, a vehicle's
  groups): its definition goes in `defs/` in `lur_world`, and the code that
  acts on it stays in its own layer.
- **Something new to draw:** plain data in `lur_scene` if any game could use
  it, or in `world/drawn.rs` if only voxel games could, filled in by play or a
  mode and drawn in `render/`.
- **A dev tool or CLI flag:** `cli.rs` for the flag, `tools/` for the code.

`docs/API.md` is the working guide to these seams: the signatures, the units
and the traps.

## Checks

```bash
cargo test --release
```

runs the unit tests, validates every shader, checks the library (unknown keys
included) and builds every world up to 2 km. It covers the game and the
crates. Add `--workspace` for the prototypes too, or `-p lur_play` (say) for
one crate on its own. A crate's tests find the library and worlds through
`data_root()`, since Cargo runs them from the crate's own folder.

Two switches run a slower path, to prove the faster one draws the same world:

```bash
VOXEL_COLUMN_CULL=0   # walk every loaded chunk instead of testing columns first
VOXEL_BUILD_THREADS=1 # run the world build's per-cell stages as one pass
```

The draw counts in `--stats` and a `--map` image should not move by a byte
when either is flipped. Build with `--locked`: three crates in `Cargo.lock`
are pinned for the GNU toolchain (GUIDE.md, "Build and run"), and
`cargo update` breaks the build.
