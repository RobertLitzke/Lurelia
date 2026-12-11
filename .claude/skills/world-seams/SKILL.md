---
name: world-seams
description: Join a 3D_game world to the worlds beside it so their edges line up, and add it to the uberworld atlas. Covers naming neighbours in world.json, writing the chronicle to meet the neighbour's edge, the build-time seam stage, the --seam check and its targets, adding the tile to worlds/uberworld/atlas.json, and the shots that find straight lines along a seam. Use when building a world that borders an existing one, adding a tile to the atlas, or when a seam shows a step, a straight biome edge or a change of light.
---

# Joining worlds at their edges

Worlds in the atlas are 1536 m tiles that meet edge to edge. The older world is
authoritative and never changes; the newer one is built to meet it. Most of the
work is done by the engine at build time and at run time. What it can't do is
move a coastline, a river or a forest edge: the chronicle has to put those where
the neighbour has them. Background and measurements are in
`notes/UBERWORLD_PLAN.md`; the code is `crates/lur_world/src/world/seam.rs`.

Run everything from PowerShell (`cargo` fails from Git Bash). `$BIN` below is
`target\<dir>\release\lurelia.exe`.

## What the engine does on its own

At build time, for each neighbour named in `world.json` (`seam.rs`):

- `blend_all`: heights across a 160 m band, carrying the neighbour's broad edge
  profile and slope, all edges at once so both edges at a corner meet exactly.
  The neighbour's small shapes, wetness, cliffiness and regions are laid in
  mirrored (each cell takes the neighbour's cell as far behind the edge), so
  fields, lava edges and marsh channels carry on instead of running as bars;
  surface overrides hand over only 16 m.
- `fix_distances`: coast and river distance cross the edge and lean toward the
  neighbour's numbers, so biome rules agree where they meet.
- `stitch`, straight after the water settles: the last 24 m of every river
  crossing is laid onto the neighbour's bed and water level, since rivers are
  carved after the blend.
- `hand_over_biomes`: the neighbour's biomes, mirrored, carry 20 to 90 m into
  this world with a wandering, frayed end that thins out, before plants are
  placed. A world's
  library holds its neighbours' biomes for this (`worldload::held_biomes`); they
  don't compete for cells anywhere else.
- `clear_trees`: this world's trees that would stand in a neighbour's crown go.
- `World::seam_rock`: the neighbour's rock and strata, drawn in patches 20 to
  60 m into this world (`World::rock_near`), so a cliff keeps its beds across.

At run time in the atlas (`Renderer::set_tiles`, `Generator::water_grid`,
`mist_grid`): look, grade, underwater, tide range and surf blend over 200 m
either side of a seam (`SEAM_BAND`); a tile whose water colour differs gets a
water alternate that leans across the seam; biome mist eases into a wide blur
near a seam. Each tile rolls its own weather and shows its own season; the sky,
the trees' seasons, lying snow and the snow on upward faces all cross the band
by share.

## Steps for a new neighbouring world

1. **Agree on the shared numbers.** Same sea level after `up` (all current
   worlds use 34 m), `height_m`, tide range, surf height, and sun latitude
   within a degree or two. A mismatch here shows as a step in the sea.

2. **Name the neighbours** in the new world's `world.json`:

   ```json
   "neighbours": {"west": {"world": "gannet", "offset": 0}}
   ```

   `offset` slides the edges along each other, in metres. Name every existing
   world it touches. Never add the new world to the older world's file.

3. **Read the neighbour's edge before writing the chronicle.** Draw its map
   (`$BIN --world <neighbour> --map n.png`) and note along the shared edge:
   coast and sea, river mouths that cross it, dune and ridge lines, which biomes
   meet the edge and where they change. Write the story and chronicle so the new
   world's land carries those on: the coast where theirs reaches the edge, a
   forest where theirs is a forest, open ground where theirs is open. List the
   neighbour's edge biomes in your own `biomes` only if you want them to grow
   inside your world too; the handover doesn't need it.

4. **Build and check** (first build of a world with neighbours builds them too):

   ```powershell
   & $BIN --world <name> --seam seam.png
   ```

   It prints, per edge, how far the chronicle's land missed the neighbour before
   blending, the step left after it, land/sea disagreements, biome runs that
   still differ, the neighbour's edge height against this world's 160 m in
   (every 128 m: what the band has to climb), and each river on the
   neighbour's edge with the run of this world's river that meets it.
   Targets:

   - miss before blending: about 20 m worst or less (Gannet 16 m, Kitehold 31 m).
     Much more means the chronicle's land is in the wrong place.
   - step after blending: under about 1.5 m worst, under 0.1 m mean.
   - coast disagreements: 0. The blend must never move a coastline; fix the
     chronicle instead.
   - biome differences: only where a biome can't carry over (water against
     land, a pinned cell). A long run means the handover was refused; check the
     build log line "N cells take X's biomes over the E edge".
   - rivers on the edge: route your own river to meet each one, its run
     within a few metres of theirs. The stitch evens out the bed and level.
   - the climb: under about 20 m. A world much higher than its neighbour
     along the edge gets a long ramp that reads as a ridge parallel to the
     seam; bring the land down in the chronicle (Jokulgil's paramo).

   Fix the chronicle and rebuild until these hold.

5. **Corners.** A world with two older neighbours (Kitehold, Bonebight) meets
   both near the corner they share. Check both edges' reports near that end,
   and both four-way corners once the atlas holds all four tiles.

6. **Add it to the atlas.** In `worlds/uberworld/atlas.json` take the world out
   of `leave_out`. Then:

   ```powershell
   & $BIN --world uberworld --map atlas.png
   ```

   prints every seam's height step and each four-way corner's spread, and draws
   the whole atlas. A tile can go on any side, north and west of the start
   tile too: the layout moves so the atlas origin stays its north-west corner,
   and saves, collectibles, doors and the eco map measure from each tile's own
   corner (`notes/UBERWORLD_PLAN.md`, "The start tile anywhere").

7. **Shoot the seams.** Headless shots in the atlas, with `--weather sun` so the
   weather doesn't hide the grade and `--no-hud`:

   - from about 100 m up, 35 degrees down, looking along each seam
     (`--pos <x on the seam>,160,<z> --look "180,-35"` for a north-south seam);
   - from the ground on each side, facing across;
   - deep inside the new tile, against the same spot in the world alone
     (`--world <name>`, local coordinates): they should match closely.

   Look for anything that runs straight along the seam: a biome or tree line,
   a haze edge, a change of water colour, light or fog, a step in the land.
   Each one is a fault in the list above, not a matter of taste.

8. **Record it.** Add the seam numbers and anything left over to
   `notes/UBERWORLD_PLAN.md`, and update the atlas `notes` in `atlas.json`.

## Known causes of straight lines

| What shows | Cause | Fix |
|---|---|---|
| Forest meets open ground on the seam line | the chronicle put different land on each side | the chronicle; the handover only frays the line |
| Biome line on the seam, report shows a long run | handover refused: water against land, or the biome's ground not in the library | check the log line; check the neighbour lists its biomes in `world.json` |
| Haze or fog edge on the seam | weather or mist differs by tile | mist is eased (`mist_grid`), the sky blends by the camera's shares (`Game::sky`) |
| Snow or autumn colour stops on the seam | a tile's season or snow not blended | `Generator::lying_snow`, `trees_near`, `Renderer::set_tile_snow` |
| Water colour jumps | water alternates full (two at most, shared with biome water colours) | `water_grid` drops the extra ones; give the tiles the same colour |
| Step in the sea | sea level, tide range or surf differ | step 1 |
| Step in the land over 1.5 m | the chronicle missed by a lot | step 4 |
| A cliff changes colour on the seam | each world draws its own rock strata (`strata`, `rock` in world.json) | the newer world draws the neighbour's rock 20 to 60 m in (`rock_near`); if the change shows further in, keep long cliffs off the seam. Needs every material of the neighbour's rock in this world's library |
| Step where a river crosses | each side carved its own channel | route the river to the neighbour's (`--seam` "met by"); `stitch` does the last 24 m |
| A ridge or ramp along the seam | this world's land is far above or below the neighbour's edge | the `--seam` climb line; lower or raise the land in the chronicle. If raising relief changes nothing, a later event is setting the height there: a `subside` sinks land to sea level across its whole stretched footprint, an `earthwork` fills up to its crest (and half its width past each end) |
| A cliff ending on the seam in a wall or notch | an `escarpment` taken onto the edge at a shallow angle: its noses and bays cross the seam | end it inside the map, short of the edge, and raise the land beyond with relief |
