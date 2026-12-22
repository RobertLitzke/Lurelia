---
name: faceted-animal
description: Build a faceted low-poly animal (flat-shaded triangle mesh, no voxels) for the 3D_game engine by tracing the user's reference sheets (front, side, top and isometric views of a painted, faceted animal). Starts from the nearest existing animal module, traces the side and top views to metres, fits the model until its outline overlaps the reference, and compares it with the game's current voxel creature. Use when the user gives a reference sheet or side/top drafts for an animal, or asks for a new or reworked mesh animal.
---

# Faceted animals from reference sheets

The kit is in `tools/faceted/`. The bull elk (`animals/elk.py`, traced from
`refs/elk_side.png`) is the first animal and the template: every new animal
starts as a copy of the nearest one, never from scratch. The coyote
(`animals/coyote.py`) is the first canid and the first with organic facets,
the look the user wants from now on (see below). The cow and calf
(`animals/cow_elk.py`, `animals/elk_juvenile.py`) are the elk's other forms
and the cleanest hoofed templates: their tables are in metres (`SHAPE` all
1, where the bull's head is rescaled after building), and their eyes and
ears use the newer code. All four modules are rigged.

| File | What it does |
|---|---|
| `kit.py` | Shared pieces: `skin` (joins rings of a mirrored half-profile into a closed shell; `organic=` breaks the ring grid into uneven facets), `place`, `full_ring`, `path_frames`, `transport`, `catmull`, `horn`, `surface_hit` (casts a point onto a mesh), `seat_eye` (an eyelid levelled just above the face inside the eye, so no facet ridge pokes through), `write_obj`, colour helpers |
| `animals/NAME.py` | One animal: colours, traced tables (`BODY` rings, `NECK` slices, `HEAD` rows, `FORE`/`HIND` legs), parts, `build(level, head_turn)`, and `REFS` (each reference's pixel landmarks) |
| `trace_ref.py` | Cuts the animal out of a reference and prints its outline in metres (`--bg rows` for a gradient backdrop, `--bg edges` for a lit floor or a bright middle, as on the deer sheet, `--bg sat` for a saturated animal on a grey backdrop, `--edge` for a top view whose shadow joins one side) |
| `overlay.py` | Renders the model at a reference's scale, draws both outlines over each other, prints IoU |
| `views.py` | `four.png` (front, side, top, isometric), `close.png` (side, head 3/4, front 3/4, rear 3/4) and `eye.png` (the eye from three sides) |
| `compare.py` | The game's current creature (smooth-shaded, as drawn in game) beside the new one; `sheet.png`, `hero.png`, and an OBJ |
| `raster.py` | The software renderer all of these use |

Outputs go to `shots/faceted/NAME/` (gitignored). Run everything from the repo
root with `python -I`.

## Getting the reference onto disk

Tracing needs the picture as a file. A picture pasted into chat is sometimes
saved under `C:\Users\<you>\AppData\Local\Temp\claude\<id>\<session>\images\`
(the bull's side view was), so look there first: list it and check the newest
file is the one the user sent. Pictures sent while a turn is running are not saved
there. If it isn't there, ask the user to save the sheet as
`tools/faceted/refs/NAME_sheet.png` before going further; measuring by eye
was tried on the bull and was 20-50% off on belly height and neck shape.
Copy the reference into `tools/faceted/refs/` as `NAME_sheet.jpg` (the
elk sheets came in as `images\1.jpg` and `2.jpg`, in the order sent). A
four-view sheet is used panel by panel with `--crop` (the user's sheets: front
top-left, side top-right, top bottom-left, isometric bottom-right). On the
2000x1125 elk sheets the crops were side `1100,150,1700,600`, top
`240,740,880,940` and front `420,150,720,600`; start there and check the
mask.

## Faceting v2 (2026-12-17)

The user chose this from the variant sheets in `shots/faceted/variants/` (gallimimus, tortoise,
horse; `how_faceting_works.md` there describes the pipeline). It is the default now:

- `kit.skin` refits every ring that crosses the midline to a smooth profile (cosine terms
  up to 3, area matched) and lays cell diagonals in a checkerboard mirrored about x = 0.
  `organic=` still slides and merges points. Rings off the midline are left as traced:
  refit, the horse's shoulder rings stood out of the chest as plates.
  A point the refit misses by more than `kit.FIT_KEEP` (0.12) of the ring's mean radius keeps
  its traced place, so a crest or a flat crown's corners survive (the kinkajou's crown came to
  a peak without it).
- `export.py` smooths each face's colour toward like neighbours and cuts the palette to 24,
  then (`tidy.py`) mirrors every left part from the right one, drops faces never seen in
  posed.py's poses (buried caps, the ends of overlapping shells: 15-20% of the mesh), and
  cuts any far part over 0.75 of its near part by edge collapse. Count triangles after
  export, not after a build. `--legacy` gives the old output.
- Because hidden faces are dropped by the poses tried, a pose posed.py doesn't draw (lying
  down, a big head turn) could show a hole: check new poses with an uncull render.

## Steps

1. Copy the nearest animal (a cow or calf from its adult or sibling, a new
   hoofed species from `cow_elk.py`, a canid from `coyote.py`) to
   `animals/NAME.py`. Copying a rigged module brings the tags, `BONES` and
   rest pose along; its joints are still the source animal's (step 7). Set `NAME`,
   `TITLE`, `GAME_CREATURE` (the library creature it will replace; `compare.py`
   bakes that one) and `HEAD_FOCUS`. Drop parts the animal lacks (a cow elk:
   `build(..., antlers=False)` or remove `antler`). Pass `organic=` to every
   `skin` call of the body, neck, head, legs and tail (copied from the elks,
   they won't have it; the coyote's do).
2. Trace the side view:
   `python -I tools/faceted/trace_ref.py tools/faceted/refs/NAME_sheet.png --view side --crop X0,Y0,X1,Y1 --out shots/faceted/NAME/side`.
   Look at `side_mask.png`. It must be the animal alone. If the cast shadow
   joins the hooves, add `--floor-cut ROW` a few pixels above the hooves'
   soles. Check the printed guesses for the nose, ground and back of the rump
   on the mask (a hind hoof can stick out further back than the rump), then
   choose the length (nose to rump, metres: bull elk 3.35, cow about 2.9) and
   run again with `--nose --rump --ground --length --nose-z` to get the tables
   in metres. The floor cut runs before holes are filled, so the gap between
   two legs whose hooves a shadow joins stays open: check it does on the
   mask. Where the animal's white patches are near the backdrop's colour
   (the pronghorn: the corner mask lost the belly and `--bg edges` took the
   floor in), use `--bg fit` (and `bg="fit"` in `REFS`): it fits the
   backdrop leaving out what stands off it. Crop the panel just under the
   soles so the floor cut has less shadow to remove. A juvenile is traced at its game model's size, which may not be a
   real calf's: the game draws a juvenile at 0.62 of its model
   (docs/CREATURES.md, `juvenile` in the ages table), and the voxel
   `elk_juvenile` is the cow's size, so the calf was traced at 2.9 m too.
3. Trace the top view the same way with `--view top`. It gives half-widths
   along z for the body rings and the head. The user's top panels sit on a
   gradient that the corner colour can't separate from the animal: add
   `--bg rows` (and `bg="rows"` in that view's `REFS` entry). The top
   view's ears and cast shadow widen it; take the skull and leg widths from
   the front panel instead. The sheet's top view may also lay the tail
   straight back where the side view hangs it, so ignore the tail there.
   On both elk sheets the cast shadow joined the body's lower edge: add
   `--edge top`, which measures from the clean edge to the midline through
   the nose and tail tips (check that row on the mask). A midline guessed by
   eye was 8 px off on the cow and took 4 cm off every half-width. The top
   panel is drawn at its own scale, and a raised head shortens the neck in
   it, so take only widths from it and every z from the side view. Check the
   widest point against the front panel, which on the elk sheets is at the
   side panel's scale (ear tips to ground).
4. Write the tables from the printout:
   - `BODY` rings `(z, top, bottom, half-width, keel)`: top and bottom from the
     side columns between the legs (the belly line, not the legs), half-width
     from the top view. Keel under 0.35 makes the V-shaped chest.
   - `NECK` vertical slices `(z, crest, throat, half-width)` from the columns
     between the withers and the back of the head. Run the last slice into
     the head, a little smaller than the head there and ending at the head
     joint: a last slice wider or lower than the head's back shows behind
     the head when it grazes or turns (the user saw it on the bison calf).
   - Head: `HEAD_BACK` and `HEAD_NOSE` (the axis), then `HEAD` rows of
     half-width, height above and below the axis, brow and jaw.
   - Legs from the rows below the belly: each run is one leg or two
     overlapping. The near legs are the lighter ones drawn in front; the far
     legs get a stride (`leg()`).
   - `REFS` with each view's image, crop, landmarks and floor cut.
   - Colours: medians over a patch of each region of the side panel. A
     single pixel lands on one facet's highlight or shadow.
5. Fit: `python -I tools/faceted/overlay.py NAME` and look at every overlay
   picture. Fix where the outlines part, not just the number. The bull
   reached IoU 0.80 on its side view and the cow 0.90; aim for 0.78 or
   better. On the overlay, check the ear tips and hooves. Build the ear axis
   in world terms (out, up and back, from the tips in the side and top
   views): set in the head's frame, the cow's ears came out too upright and
   too far forward. Then look at `views.py` output: `close.png`, and
   `eye.png` for the lid sitting on the face (the user spotted a mangled eye that
   `close.png` was too far out to show). In `four.png`'s top view the
   shoulder and haunch masses may stand 4-5 cm proud of the ribs, no more:
   10 cm read as plates stuck on.
6. Compare: `python -I tools/faceted/compare.py NAME`. Send the user `hero.png`,
   `sheet.png`, the side overlay and `eye.png` with SendUserFile, with the
   IoU and the triangle counts (near and far, against the current
   creature's). The user also compares quads: the faceted mesh is ring-to-ring
   quads split in two, about half its triangles, and the voxel creature's
   near bake has as many triangles as its square model has quads, so the
   triangle counts already compare like with like. Say so, with the voxel
   model's square quad count if he asks.
7. Rig: give the module `BONES`, the bone names, parents and roles of the
   game creature's rig (its library entry's `rig`, or its `like` parent's),
   each with a joint in metres on the rest pose and a blend distance. The
   game draws only the parts whose bone is in the library rig
   (worldmodels.rs); any other part is dropped without a word, as the bison's
   ears were. `export.py` and `posed.py` warn about it. Tag such a piece onto
   a bone the rig has (the bison's ears are `head:rigid`).
   Tag every piece in `build()` with `m.tag` before adding it: one bone
   (`"neck"`), a chain split at its joints (`"leg_fl+leg_fl_low"`), or
   `":rigid"` for a piece that follows its bone outright (antlers, horns).
   `build(level, rest=True)` must give the rest pose: legs square under the
   body, head straight. Joints go where the bend is: the shoulder and hip
   high enough that the muscle shells above them stay with the body, the
   knee and hock at the narrowest rows. A copied module's joints are the
   source animal's: move each to the new tables (the calf, traced at the
   cow's size, kept hers except the hock).
   A rig with no `neck` bone feeds by tipping the head alone, which looks
   wrong on anything that eats off the ground: give the library rig a neck
   bone (role `neck`, the neck segment op's `part`) and the module one too.
   A carnivore feeds at a kill through the same graze motor. A neck that
   slopes forward at rest (a canid) curls its head under its chest with the
   deer's numbers, so the coyote's rig sets `"feed_head": -0.25` (head lifts
   on the neck) and `"feed_crouch": 0.08` (body drops 8% of the hip height,
   legs bend to keep the feet planted; the user wanted the legs bent a little).
   A `like` child (the wolves) inherits both. The graze motor tips the ears
   back against most of the head's drop, so they stay up instead of
   pointing ahead like horns.
   When voxel entries are `like` the animal and share its rig (the bison's
   cow, calf, aurochs and more), put the graze numbers in the module's
   `FEED` dict instead: export.py writes them into the mesh file, and they
   apply to that creature alone. For a head that hangs below its neck (the
   bison), pick the neck joint so the 1.3 rad turn carries the head joint
   to where the head should end (about its own length off the ground, just
   before the chest), then set `feed_head` so the head ends vertical. A long
   neck blend (0.7 m on the bison) lets the mane slope down from the hump
   instead of swinging out like a door.
   **The gap at the back of a grazing neck.** Before 2026-12-13 nearly every
   faceted grazer opened a notch behind the neck when it fed: the neck hung
   from under a rigid wall of shoulder, as though the head lay on the ground.
   The cause is the binding, not the shapes. Skins are separate shells that
   overlap at rest, and each turned only with the bones its own tag named,
   so the body's front over the withers (and the leg's shoulder cap inside
   it, and the neck's last slice inside the head) stayed still while the
   neck skin beside it swung down. export.py now fixes this for every
   animal (`carry()` in export.py): any triangle that moves purely with the
   neck's parent and lies past the neck joint, within the neck's girth and
   ahead of the joint, turns with the neck by the same weight the neck skin
   has there; a shell under the body's skin takes the weight of the skin
   over it; the same goes for the head on the neck. Shells that touch at rest
   then touch in every pose. A mesh file with no module behind it (the
   coyote) gets the same with `retouch.py --carry`, which reads each blend
   back off the file's own weights. So:
   - Don't patch the notch by hand in `build()` (lowering the body's front,
     pushing the neck skin out over the withers, a bigger `feed_head`): the
     export closes it. Those tricks in older notes below predate it.
   - It runs on `neck`, and on `head` when its parent is `neck`. A head with
     no neck bone (rabbit, mammoth) is left alone: its joint is deep in the
     chest and carrying took half the rabbit's body. A module can set
     `CARRY = [bone, ...]` for its own list, or `CARRY = []` to turn it off.
   - export.py prints what each carried bone took ("neck (girth 0.27 m)
     takes 94 of body's, 18 of leg_fl's triangles"). A girth as wide as the
     body is fine on a thick-necked animal (the sheep); a head taking a
     hind leg's triangles means the joints are wrong.
   - Very short neck blends (the deer's 0.16 m) still give a crisp bend at
     the root. If the crest kinks there, lengthen the neck blend first.
8. Export: `python -I tools/faceted/export.py NAME` writes
   `library/meshes/GAME_CREATURE.json`, which the game draws in place of
   that creature's voxels. Check it with
   `python -I tools/faceted/posed.py GAME_CREATURE` (rest, stride, grazing,
   alert, with the engine's posing sums): nothing may tear open or fold
   through at a joint. Its two views are the side and the front three-quarter;
   the notch behind a grazing neck shows best from behind and above, close on
   the withers, so look there as well (render `pose_mesh` yourself with the
   grazing pose, as a scratch script). It drops the faces turned from the eye, as the game
   does: a part that looks hollow there is wound inside-out (until
   `kit.skin` turned its start caps out, the bison calf's head showed only
   a rim over the poll from behind). Then in the game, from the repo root with your own
   target dir:
   `VG_ZOO=NAME target/<dir>/release/lurelia.exe --headless --world zoo --anim-sheet NAME:moves --no-hud --hour 10 --look -90,14 --screenshot moves.png`,
   and the zoo pen itself for the mesh beside the species' voxel forms.

## What the user has asked for so far

These came from his notes on the bull; check every new animal against them.

- Sculpted, not tubular: shoulder and haunch are separate faceted masses
  (the top rows of the leg tables) standing a few cm proud of a body that is
  narrower under them; full ribs between, a crease behind the shoulder and a
  flank hollow before the haunch. Keep body jitter low (about 0.007) so big
  faces read as planes.
- Proportions come from the trace, not taste: the belly must not sag, legs
  are thick enough (forearm about 0.2 m front to back on a bull elk), the neck
  rises into the withers instead of hanging off the chest front.
- Joins: the head tapers into the neck with no flat ring or hard colour edge;
  the tail is rooted inside the rump; ears sit at the back of the skull,
  behind antlers or horns, pointing out, up and back. Start each ear with
  a narrow ring sunk well inside the skull (the coyote's runs 0.34 of the
  ear's length below its base). Its first ring was wide and sat at the
  skull's edge, so its outer corner hung 4 cm out beside the head, and the user
  saw the ears as detached in game, where the head turns toward the camera.
  Check the head from the front and 3/4 with the head turned, not only in
  profile.
- Foreheads flat, not domed (asked on the coyote and again on the wolf).
  The user saw the first wolf head as a bull terrier, and widening its flat top
  made it worse. A canid's face comes from the front and 3/4 views, which
  the side and top IoU don't check: a cheek ruff flaring to the sheet's
  width from the brow to the jaw (`head_half`'s `ruff`), eyes on the stop
  looking forward, a skull broad on top but a muzzle with a narrow bridge
  (`top`), a deep nose pad, broad ears dark inside, and the face's
  markings (white lips and cheeks under the eyes, a grey-tan bridge, a
  dark line back from each eye). Compare the model head-on with the sheet's
  front panel at the side panel's scale, half-widths row by row.
  Then measure the eyes' spacing and the bridge between them, which the user
  picked out as the remaining fault: the wolf's eyes were 8 cm either side
  of the midline on a flat 13 cm bridge, where the sheet has 5.7 cm and a
  ridge about 3 cm across. From the eyes forward the head narrows to the
  muzzle and `head_half`'s `top` goes to 0.3-0.4, so the bridge is tented.
- A painted 3/4 sheet draws the far ear forward of the near one, and its
  base joins the side view's outline over the forehead. The wolf's head
  was raised to that outline and came out a box-headed cub: take the brow
  line from the painted forehead inside the outline, and check it on the
  overlay's left panel, where the model's outline is drawn over the sheet.
- Seat an eye by a ray straight in from the side, then turn it with the
  facing you want. A ray along a forward-facing `look` entered the wolf's
  muzzle 6 cm ahead of the eye's place, and one from behind hit the ruff.
- The head is a sensible length and depth; the jaw shows against the neck
  (face colour on the lower head, throat tucked in under the jaw angle).
- Extra detail around eyes and nose, since those will be painted: a brow
  over an almond lid with a sunk eyeball, nostril slits on the front of a
  separate nose pad, a mouth line. Seat the lid and nostrils on the head
  with `surface_hit`, scaled to the animal (the coyote's lid lifts 1 mm,
  the elk's 10). On an organic head use `seat_eye` (the cow and calf do):
  a lid laid point by point let a facet ridge through the calf's eye. Keep
  a big eye's top edge below the brow row, or the lid levels up to the
  ridge and the eye reads as a slit from 3/4 (the calf's eye sits at 0.40
  of the head's height above the axis, the cow's at 0.46). Keep the eye black: on the coyote an amber iris with a
  pupil and a dark rim looked like googly eyes with eyeliner.
- Antlers and horns simplified (four tines a side on the bull). Check the
  front and top views for crossing: the head frame's `u` points to -x, so a
  burr placed at `u * side` sat on the far side from its beam and both
  racks crossed over the forehead until the user saw it. Burrs go at
  `-u * side`, on the side the beam's `+x * side` offsets go to.
- Comparisons show only the current voxel creature and the latest version.
- Organic facets, not rows of quads. A plain ring grid splits each cell
  into two near-coplanar triangles, which flat shading shows as bands of
  quads; the user's sheets have uneven painted triangles. Use `skin(organic=)` on
  every new animal: 1.0 on body, neck and tail, about 0.6 on the head (its
  small details need the rows) and 0.8 on legs; ears and other parts with
  two or three rings gain little. It slides vertices along the surface,
  randomises the diagonals, merges some ring points into larger triangles
  (a few percent fewer triangles) and widens the per-face tone, all
  mirror-symmetric. Keep a module-level `ORGANIC` so it can be turned down
  in one place. The user liked it on the coyote and asked for it on the cow and
  calf too; only the bull predates it now. It roughens the outline a little
  (the cow's side IoU went from 0.899 to 0.892).
- Size: trace at the real animal's size, then say how it compares with the
  game creature and ask. The voxel coyote is about 1.3x a real one; the user
  chose halfway (`SCALE = 1.15`). The wolves at that scale looked too small
  beside it, and the user asked for 15% more (`1.15 * 1.15`, about the voxel
  wolf's height). `SCALE` multiplies the built model;
  `overlay.py` divides it back out, so `REFS` stay in the traced size.
- On the pronghorn the user first chose the real size, then asked for all
  pronghorns slightly larger, toward the voxel size (`SCALE = 1.15`; the
  voxel buck is 1.27x as tall at the withers). He asked for about 1,100
  triangles, a taller back of the head (the poll stands above the eye
  line), horns with a stronger curve (out then in from the front, up then
  hooked back from the side), and less detail at the tail and the back of
  the neck than the throat bands had brought.
- On the bison the user chose the voxel bison's size (`SCALE = 1.28`, 2.6 m at
  the hump) and sent back the beard and chin. A head that hangs low wants a
  straight axis pitched steeply down to the nose, so the woolly forehead is
  the front of the face and the nose pad only its bottom, with the chin
  under it. An axis bent level at the muzzle made the pad cover the whole
  face front. Hang the beard from the chin in slices that slope up into
  the throat; level slices left a gap under the jaw. He also found the
  bridge between the eyes too rounded: `head_half`'s `flat` squares the
  face rows into a flat plane edged at the brow, with the eyes on its
  corners where the front view shows them.
- Markings narrower than the faces under them run together, since a face
  takes the colour at its centre. On the pronghorn doe the user wanted the throat
  bands more prominent: `kit.split_at` cuts the neck's faces
  along each band edge before colouring, only where the bands show and only
  at the near level (1,020 -> 1,156 triangles near).
- The raccoon (`animals/raccoon.py`, from the fox) paints its mask by
  position on the head (`face_colour`: the band's top and bottom edges
  along z, from the side panel) and cuts the head along those edges with
  `kit.split_at`, each cut limited to the stretch where its edge shows.
  Colouring the head by ring rows put the eye on the line between the white
  brow and the mask. The user allowed a little more face detail for the mask
  (the head went from about 270 to 490 triangles). A ringed tail gets one
  ring of faces per band, its rows placed on the bands' edges; evenly
  spaced rows blurred five rings into two or three smudges. The raccoon rig
  has one bone a leg and no neck bone, as the rabbit's. To feed, its head
  joint sits low at the chest's front (y 0.20, z -0.17 on a 0.6 m body) with
  `FEED` 1.25 and no crouch: further back, the body's front stayed up as a
  stub over the lowered head, and at 1.4 the face tucked back under.
- Juveniles get bigger, rounder eyes than the adults (the user asked on the
  calf: 14 cm across, against the cow's 9, and less pinched).
- The body itself fills the haunch: as wide as the top view there, and the
  rump runs down full between the thighs, with the leg's haunch mass inside
  that outline. On the bison calf a narrow body with the thigh masses
  standing out showed a split under the tail and along the haunch when it
  grazed or looked down. Check grazing and alert from behind and
  above, not only from the side.
- Eyes that the sheet's front panel shows go on the face's corners, cast
  with a forward share in `look`, so they show head-on (the bison calf).
- Tufts of hair (the mammoth's crown and hump) are large flat stars lying
  on the surface, as big as the sheet paints them (half a metre across on
  the mammoth's crown): spikes seated with `surface_hit` and lifted only a
  few cm at the tip. Small ones read as nothing, and upright ones as a
  crest. Cast down from above the whole animal: a ray from inside the head
  seats them on its underside.
- No gap where the neck meets the head. A head whose axis tilts down leans
  its back ring forward at the top, so run the neck's last slice on into
  the head past that ring. The export then turns that slice with the head
  (see the grazing-neck gap in step 7), so the nape stays shut when the
  head drops on the neck.
- No pinch along a part that turns to point down (the mammoth's trunk,
  a hanging tail): `path_frames` flips a frame to keep it upright, which
  turns one ring half round and joins each point to the far side of the
  next, an hourglass. Use `flip_up=False` there, as `leg()` does.
- A part that bends off its parent (the trunk off the head) is two skins
  sharing one ring, the joint a little past that ring. One skin split at
  the joint by the chain tag cracked open when the trunk swung.
- A short-necked animal (the mammoth) bends its head alone when it
  grazes: the graze motor drops any neck bone 1.3 rad, which tucked the
  head under the chest, so its rig drops the neck bone and sets
  `feed_head` (docs/CREATURES.md); tag the neck's skin to the head with a
  long blend from the body.
- A recoloured form (the rime wolf from the wolf) is a module that imports
  the base, swaps its colour constants for the length of `build()` and puts
  them back, and sets its own `SCALE` (the rime wolf is 1.4/1.3 of the wolf,
  as their voxel forms are). Glowing colours: define `glow(rgb)` and
  export.py writes each colour's fourth value. The user asked for the rime wolf
  as "a simple recoloration".
- Raptors and big cats (2026-12-22): heads and bodies for a whole family are in
  `animals/_raptor.py` and `animals/_cat.py`, with shared sculpting in `animals/_sculpt.py`; the
  species modules pass their numbers in. A module's `MAX_TRIS` (near, far) is a ceiling
  `tidy.py` `fit_budget` trims to on export, for a resculpt that must not cost more than the
  mesh it replaces.
- `animals/_form.py` is the helper for a form from a parent module: `swapped(base, names, fn, ...)`
  sets colours, constants or part functions on the base for one call, and `nearest_glow` gives
  each palette colour the glow of the nearest named one. Built on it (2026-12-13, the user asked each
  to be at or under its voxel form's near count): `arctic_fox`, `rime_fox`, `mountain_hare`,
  `rime_hare`, `pale_hare` (recolours at the entries' `scale`), `ice_elk`, `ice_elk_female`,
  `ice_elk_juvenile`, `mallard_female` and `unicorn`. Trims that kept the outline: a part at the
  far level's rows (`fn(m, 1)` in place of `fn(m, 0)`: the ice bull's antlers, the hen's tail
  and neck, the ice cow's neck) and five-sided near leg rings (`LEG_SIDES` in elk.py,
  cow_elk.py, elk_juvenile.py). Count after export.py, not after a posed build: the rest pose
  came out 8 triangles more on the ice cow. The rabbit's `EAR_TIP_FROM` gives the mountain hare
  its dark ear tips, every face past it (darkening only the back faces didn't show from the front). The unicorn is the buck with `antler` swapped for one
  twisted four-sided horn cast onto the forehead.
  Give an accent colour (`ACCENTS`) room: export.py snaps any face within 0.06 of one to it,
  and the unicorn's ivory horn at the entry's colour took half its white coat, glow and all.
  The panda (`animals/panda.py`) paints the bear's mesh by place rather than by colour name:
  build it all white, then black every face whose centroid falls in a region (legs, a band
  over the shoulders leaning back as it rises, ears, an oval round each eye found from the
  eye faces). A posed build splits facets differently from the rest pose, so the regions are
  tested on the posed mesh with the head turned back (`turn_head` by -head_turn), not by
  copying rest-pose colours by index. Leg skins reach up through the body: the hind legs'
  tops showed as black blocks on the rump until they were left white above y 0.74.
  `fae_horse.py` is the horse in lilac with a glowing mane and tail, five-sided legs
  (`horse.LEG_SIDES`) to stay at its voxel count.
- The gull (`animals/gull.py`) is the mallard's bird without a neck or legs (the gull rig has
  neither: the tucked pink feet are tagged `body`). The user's sheet is flight only, so the body is
  traced level from the flying side view and `FEED` sets `fly_tip` 0 (facets.rs reads it), with
  the wings built untilted; tracing a flying bird and keeping the rig's 0.3 would fly it
  nose-down. The top view's mask flooded on the side where the pale underwing met the
  backdrop, so the planform was measured row by row on the clean half of `gull_flying_top.png`
  and mirrored. Span cut to `SPAN_K` 0.825 (1.45 m) as on the mallard. The arctic tern
  (`arctic_tern.py`) is the gull through `_form.swapped` at 0.6: black cap down to the bill,
  red bill and feet, chord at 0.82 about its middle, a fork whose outer feathers run out as
  streamers (`tail_end`, the cube of the distance from the middle).
- The user's grey wolf sheet has a backdrop close to the coat's grey: `--bg edges`
  cut it out where `corner` and `rows` did not, with `--floor-cut` above the
  soft shadow under the belly (row 502 on a 527 ground), not just above the
  soles, or the gap between the legs fills in.
- Where the sheet and the voxel creature disagree on markings (the voxel
  calf has white spots, the sheet none), follow the sheet and tell the user.
- The rabbit (`animals/rabbit.py`) is the first hopper and the template
  for small mammals: one bone a leg, no neck bone, so the neck skin is
  tagged `body+head`. The user asked for it at the voxel rabbit's size
  (`SCALE = 1.45`; the voxel rabbit is chunkier than a real one, so no one
  scale matches every measure: split the difference). He found its first
  ears mangled and then misaligned and small. A long ear wants a spoon
  section (a thick rim round a hollow that opens forward and a rounded
  back, six points, eight rows with a rounded tip), not the coyote's
  four-point sliver, which crumpled when the ear turned. Set the bases
  apart on the sides of the crown and splay the tips as the front panel
  shows them. The front panel also showed the head a fifth wider than the
  top view's skull, where the ears hide its edges. With no neck bone the
  graze motor's 1.1 rad tucked the nose into the chest and laid the ears
  over the eyes; `FEED = {"feed_head": 0.7, "feed_crouch": 0.25}` brings
  the nose to the grass. In the alert pose the ears cast a dark band on
  the back that looks like a tear in posed.py; it is a shadow.
- The jackrabbit (`animals/jackrabbit.py`, from the rabbit) is the template for a hare standing
  tall: the hind leg is a thigh inside the haunch, then a shin down and back to the hock,
  then a separate foot skin whose back rows rise past the shin's end so the two overlap (a
  foot that only touched the shin showed a gap from behind). On the rabbit rig a crouch
  only drops the root, since one-bone legs can't bend, so it sinks the feet: keep
  `feed_crouch` 0 and put the head joint low in the chest with a deep `feed_head` (1.3).
  Don't name a colour and a point alike (`EAR_TIP` was both, and the ear tips came out
  green). A pale lid ring, as the sheet paints round the eye, read as a white sclera.
- The triceratops (`animals/triceratops.py`, from the bison) is the template for a dinosaur and
  for a plate such as a frill: lens sections from inside the skull out to the rim, carried
  round the rim, with the points in a thin band outside it. Points that pushed whole
  sections out made a ridged fan. Don't pass `organic=` to a skin whose rings run round
  a rim rather than across the midline: its mirroring assumes rings that cross x = 0, and
  the frill came out lopsided. Vary its rows by hand, mirrored about the top.
  The user found its first face boxy and the nose horn a thin spike. Compare the head with the
  sheet's side and front panels at one scale, cropped close (`headcmp`-style), not only
  in `close.png`. A beak that the sheet paints as its own horn is a separate skin (upper
  hook and lower wedge) at the snout's front, big enough to be the face's front; built as
  the head skin's last rows it read as a tusk under a blunt snout. A horn that rises from
  the face is a stout cone sunk into it (0.14 m base on an 8 m animal).
- The protoceratops (`animals/protoceratops.py`, from the triceratops) is the template for a
  small frilled dinosaur, on the triceratops rig through `like` (protoceratops ->
  triceratops_juvenile -> triceratops). Its sheet's backdrop is a radial gradient, lighter in
  the middle, and every cut but saturation took the gap between the legs in: `--bg sat`
  (saturation over 0.24; the backdrop and the grey shadow are 0.10-0.18, the animal over
  0.29) cut all three panels cleanly. A beak path turned down stands each ring's depth ahead
  of it: put the path inside the beak, at the front edge less the depth, and end the head
  skin behind the beak so the beak shows as its own part. The user asked for the eye sockets
  deeper: a rim levelled proud of the face round an almond 1.45 times the eye, raised over
  the eye as a brow, then a wall down to an eye 1 cm below the rim. He wanted the frill
  leaning further back than the sheet (the whole plate turned back 12 degrees about its
  base, `lean()`; its colour function turns the point back first) and the nose horn
  squatter. A frill's inner ring above the crown leaves a dark gap from the front: sink it
  into the head.
- The stegosaurus (`animals/stegosaurus.py`, from the triceratops) is the template for plates
  and spikes on the back. The user's budget was under the voxel stegosaurus's 2,248 triangles; it
  came in at 1,262 near. Each plate is one `skin` of a single rim ring capped by a point each
  side of its middle, a thin lens of 14 triangles (10 far); thicker than about 2 cm plus 2% of
  its height it reads as a rounded lump. Seat plates on the neck crest too (`back_top` runs
  through the neck table): seated on the body table, the neck plates floated. The rows splay
  30 degrees out from the spine, as the front panel's wide V shows, with the height divided by
  the cosine. Tag each plate and spike rigid to the bone under it (neck, body, hips, tail_1,
  tail_2). Its rig has a `hips` bone, so the body skin is `body+hips`, as on the bear.
  The sheet is cut with `--bg sat`, as the protoceratops's.
- The bear (`animals/bear.py`) is the template for a heavy carnivore on a
  rig with a `hips` bone: the body skin is tagged `body+hips`, the tail
  hangs from `hips`, and the lower leg bones start at the elbow and knee
  (where a bear folds to sit and lie) rather than the wrist and hock. Its
  front panel paints shaggy flanks a tenth wider than the top view, which
  the body follows (`WIDE`). Shagginess is ring points pushed alternately
  in and out along the belly, neck and mid legs, as the coyote's ruff;
  keep it small on the neck (0.035), where 0.07 spiked along the crest
  when the neck dropped to feed. Claws are painted as pale facets on the
  paw's front, not cones. The user found its feeding awkward and wanted it like
  the coyote's: put the neck joint low in the chest so the neck rises
  steeply from it (the coyote's head joint sits about 40 degrees above
  its neck joint), and the 1.3 rad drop swings the head out ahead of the
  fore paws. A joint high in the hump tucked the head under the chest, and
  a big `feed_head` lift to undo it looked wrong. Then he saw a divot in
  the neck and a weird back and haunch: the body's front rings stood up
  as a stub above the lowered neck (keep the body's front low on top and
  let the neck skin, started inside the hump with a 0.3 m blend, make the
  front of the hump), and the haunch shell stood outside the rump and
  flared when the crouch bent the hind legs (keep it inside, and a small
  crouch, 0.05). Check feeding from the side, behind and above with the
  coat brightened, since a black coat hides all of this. Round ears that
  face only forward are edge-on in profile: turn the hollow out (the
  bear's `face` is 0.6 out).
- The male lion's mane is the neck's skin: big shaggy slices from the
  shoulders forward, narrowing at the front to a forelock over the brow and
  a beard under the chin so the face shows between, with the ears set in
  front of the ruff. The user wants it to stretch when feeding: its back stays
  on the shoulders, its front rides the head, one skin between. Tag it
  `body+neck+head`, and mind how export.py splits a skin: by planes square
  to each bone's axis, the neck's running from the neck joint to the head
  joint. A head joint up in the skull leaned those planes back, so the
  whole crest counted as neck and swung up like a hood (or folded where
  the front rode the head). Set the neck and head joints level (lion: both
  at y 0.95, z -0.30 and -0.84, a 2.2 m body) so the planes stand upright,
  and give the neck a blend over the whole gap (0.5 m) so it stretches
  smoothly. Keep the shag small in the stretch, where big locks spike.
  Splitting the mane into a shoulder cape and a head ruff worked
  mechanically, but the user saw separate parts. The user asked for the lion slightly larger than the
  voxel one (`SCALE = 0.92`, 1.15 m at the back against 1.07). The sheet's
  backdrop was cut cleanly by `--bg rows` on the side view too, where `fit`
  filled in the gap under the belly.
- The lioness (`animals/lion_female.py`) traced within a few cm of the lion
  in body and legs, so she imports `lion` and swaps its tables for the
  length of `build()`, as a recoloured form does, with her own plain neck,
  head and shorter tail. A form is penned with its species: shoot her with
  `VG_ZOO=lion` (`VG_ZOO=lion_female` leaves her model without a rig).
  The user's notes on her: a strong square chin and jaw (the head rows deep
  below the axis right to the nose), a forehead flat across with a corner
  at the brow (`top` 0.86-0.90 back of the eyes, the brow 1.04-1.08), and
  no break where the tail leaves the rump: root it inside the body and
  turn it down over two or three rings, or the first ring reads as a stub.
  Without the mane the lion's shoulder rows stood above her back as
  plates: lower and tuck the top leg rows with the back.
- The vicuna (`animals/vicuna.py`, from the pronghorn) has a neck rising
  at about 63 degrees. Vertical slices make tall thin rings on a neck that
  steep: cut the slices square to its slope instead (a throat point and the
  distance across to the crest, `ACROSS`). The graze motor's fixed 1.3 rad
  neck drop only swings such a neck to level, and the head hung off its
  end at knee height. Its head joint sits at mid-neck and the neck skin is
  tagged `neck+head`, so `feed_head` (0.4) bends the upper neck down with
  the head and the muzzle reaches the grass. At 0.65 the nose tucked back
  under. The sheet is 2720x1530, so panel crops from a scaled preview need
  scaling up; the top panel's crop must leave out the backdrop's radial
  gradient above it.
- The saiga (`animals/saiga.py`, from the pronghorn, 2026-12-13) is on the pronghorn rig through
  `like`. Its side panel cut cleanly with `--bg rows` and `--floor-cut` 515 (ground 527);
  `fit` and `edges` filled the legs in. Traced at 1.25 m nose to rump, `SCALE` 1.15 as the
  pronghorn (the voxel saiga is the voxel pronghorn at 0.9). Its head axis slopes steeply to a
  drooping proboscis, so the rows' heights were cast square to the axis and the nose rows are
  deeper below the axis than above. The horns are one five-sided skin along a catmull path,
  every other ring 16% fatter and darker for the ridges. A short neck on short legs reaches
  the grass with the neck joint low in the chest (y 0.50, z -0.30) and `FEED` -0.3 / 0.06;
  at `feed_head` 0 the face tucked back under.
- The sabretooth (`animals/sabretooth.py`, 2026-12-13) is built on the lion the way the
  lioness is: it imports `lion` and swaps its tables for the length of `build()`. The game's
  sabretooth and lion are both `like: cougar`, so they already share one rig; nothing in the
  library changed. Its sheet is 2720x1530 and the side panel cut cleanly only with `--bg sat`.
  The front panel's outline at the eyes is the cheek ruffs (0.23 m half-width): taken as the
  skull's width it made a round hamster's head. The skull is the lion's width and the ruffs are
  painted on by position after the build. A deep, wide lower face under a short muzzle also
  read as a hamster: narrow the jaw (`jaw` 0.8-0.88) and make the lower face shallower toward
  the muzzle. The sabres are lens-section skins tagged `head:rigid`. To feed, the neck
  joint sits low in the chest (y 0.85 at z -0.44) and `feed_head` is -0.6; with the neck joint
  at the withers the head tucked back under the chest. With the nose on the ground the sabres
  always swing back, so aim for the head about 60 degrees down rather than vertical.
- The marmot (`animals/marmot.py`) is the prairie dog's code at 0.55 m nose to rump, on the
  same bones (the marmot's library rig names the prairie dog's). The user asked for it darker than
  the sheet: `DARKEN` 0.86 on the coat colours. `--bg sat` cut its side panel.
- The boar (`animals/boar.py`, from the aurochs) is on the boar's own rig: neck, head, two ear
  bones and one-bone legs, so `FEED` has no crouch (`feed_head` -0.4 roots with the snout
  near vertical). `--bg sat` cut the side panel with no floor cut. On a rig with a neck bone,
  tag the neck `neck+head`, not `body+neck+head`: export.py takes tags in sorted order, and
  the head's axis came from the crest points past the head joint, leaving the snout weighted
  to the neck. Check the head's mean weight after every export.
- The steppe sheep (`animals/steppe_sheep.py`, from the sheep) is a wild ram after the user's
  sheet, where the voxel one was a white domestic sheep. `--bg sat` cut side, top and front
  panels; the front panel is at the side panel's scale. A curled horn is a catmull path of
  about 12 points from inside the skull, up and back over the ear, down behind it, forward
  under it, the tip flaring out, five sides, every other ring 12% fatter and only a little
  darker (a much darker ridge reads as candy stripes). Close an eyelid band as one skin,
  `[outer, lid]` with `start="flat"` and `end=ball`; a flat end cap hides the eye. views.py's
  eye.png aims at the outermost vertex near the eye, which on a ram is the horn curl.
- The bull (`animals/bull.py`, `GAME_CREATURE` "cow") is cow.py's code with the aurochs's
  blade horns, a plain red-brown after the user's sheet. Traced at 2.6 m, `SCALE` 1.0, about 1.09x
  the faceted cow as the voxel pair is. cow.py's eye closes its lid band with `end="flat"`,
  which covers the eyeball and passes only because the cap is near black; a brown-faced copy
  showed no eye. The cow's poll-high head joint gave the deeper bull neck a crest hood when
  grazing; the head joint at 1.26 (poll 1.38) and the first neck slice starting inside the
  body fixed it. Give `posed.py` an output path when the module's name differs from its
  creature's, or it writes into the creature's folder.
- The cave bear (`animals/cave_bear.py`) is bear.py traced at 2.4 m, `SCALE` 1.2 to match the
  voxel one's 2.9 m. `--bg sat` cut all three panels. Tagged `body+neck+head` as the bear is,
  its tall mane rose as a fin over the lowered head when feeding; `neck+head` (as on the boar)
  rounds it into a hump. export.py gives a NaN head axis, and posed.py crashes, when the neck
  skin has no vertices past the head joint along the neck axis.
- The mammoth calf (`animals/mammoth_juvenile.py`) is traced at the adult's 4.2 m and nose
  position with the adult's `SCALE`, since its library form has no `scale`; the game draws
  juveniles at 0.62. Joints and graze numbers then carry over, and only the head needed
  retracing, square to its own axis: a calf's forehead slopes where the adult's is a wall.
  To view a form in the zoo, pen its species and name the form on the sheet:
  `VG_ZOO=mammoth ... --anim-sheet mammoth_juvenile:moves`.
- The harbour seal (`animals/harbor_seal.py`) is the walrus's code at 1.6 m. Its sheet's
  grey back matches the backdrop, so the side panel is cut with `--bg edges` and
  `--floor-cut`, and the top panel uses its upper half mirrored. The moves sheet has no
  swimming column for it.
- The sea otter (`animals/sea_otter.py`) is the river otter through `_form.swapped` at the
  entry's `scale` of 1.3, with no sheet: a heavier body, a pale grizzled head, a short flat
  tail and big webbed hind feet. A `like` child is penned under its own name and gets its
  parent's rig, so `VG_ZOO=sea_otter` works. A muzzle tip row wider than the rows behind
  it makes a flat front cap that reads as an open mouth from 3/4.
- Rigid parts on the head (sabres, horns, tusks) show a bad head weighting at once: the
  sabretooth's sabres hung at its chest whenever it turned to look, because its neck was
  tagged `body+neck+head` and the muzzle followed the neck (see the boar). Most mammals
  had it, and the bear, cow, sheep, wolf, aurochs, lion_female, bull, steppe sheep and
  sabretooth (with the forms built on them) are now tagged `neck+head`. The lion keeps
  `body+neck+head` for its mane, and its face is fine. After every export, count the head's
  vertices ahead of its joint that have a weight over 0.5; more than a few means the face
  follows the neck.
- `Model.add` turns each part to positive signed volume about the origin.
  That means nothing for an open band (an eyelid skirt from `[outer, lid]`),
  so on the vicuna one side's skirt came out inward and was culled, and
  swapping the ring order changed nothing. Close such bands
  (`start="flat", end="flat"`). Other animals' lid skirts may have the same
  fault on one side; check with an uncull render.
- Check the eyes' winding: the lion's eye domes faced into the skull (its
  `look` pointed backwards), so the game culled them and the face showed
  through as a hole. `posed.py` and `close.png` drop back faces too; also
  count the eye triangles whose normal points out of their side.
- A recoloured form whose markings follow the head's rows (the spectacled
  bear's spectacles) needs a hook in the base module's colour functions
  (`bear.SPECS`), set by the form's module like any other colour.
- The red fox (`animals/fox.py`) is the wolf cut down to a small canid:
  the coyote-v3 rules applied (no claw cones or nostril slits, a six-point
  eye), 1,372 triangles near. The user chose `SCALE = 1.30`, two thirds of the
  way from a real fox to the voxel fox. Its side panel needed `--bg fit` with a floor
  cut, which kept the white chest and brush tip the corner mask lost. Its
  crouch while feeding is 0.03 in `FEED`: at 0.08 the bent fore legs pushed
  the elbows out as shards. Check feeding at `posed.py`'s zoom (copy it with
  a smaller `span`), since its default frame shows a fox too small to see a tear.
- On the horse (`animals/horse.py`, from the Przewalski's) the user found the
  forehead too prominent and the head by the ears odd. The Przewalski's
  head rows, reused, stood 2-4 cm above the sheet's straight face line:
  measure each profile point's height off the head axis (perpendicular to
  it, not vertically) and set the rows from those. A head axis sloping down
  puts the back ring's top well forward of the poll, and the neck's last
  slice stood up between the ears; a head row behind the head joint
  (s -0.15) carries the skull back to the poll. A long mane lying over one
  side of the neck is a thin lens per slice, drawn symmetric with
  `full_ring` and sheared over the neck's side, which keeps the winding.
  The user had it trimmed from 1,600 to about the voxel horse's 1,250 (1,306
  near): two head rows, one neck slice, two body rings, the forearm,
  gaskin and both cannon rows, a six-point eye and fewer mane slices. A
  thinner mane then let the neck's facets show through where it is short;
  keep its lens five points deep and at least 2 cm thick there. Recolour
  each part (`RANGES`) to find what pokes through a covering part.
- The sheep (`animals/sheep.py`, from the deer) is the template for a woolly animal: the body skin is the fleece, a rounded section (keel about 0.6) wide enough to hold the shoulder and haunch masses, which never show, run down to the elbow and stifle, where `leg()` changes from fleece to leg colour. The sheet's front panel paints it a fifth wider than the top view; the body takes the width between. Its rig (the bighorn's) has no ear or tail bones, so the ears are tagged `head` and the tail `body`. To graze, its neck joint sits low behind the shoulder (z -0.22 on a 1.4 m sheep), found by putting the joint where a 1.3 rad turn carries the head joint to just above the grass before the fore hooves.
- The user found the sheep's first forehead much too prominent: head rows guessed by eye stood 3-4 cm above the sheet's straight brow-to-nose line, measured square to the head axis. Measure every head row's above and below by casting along the axis's normal onto the traced outline (as on the horse), and stop a wool cap's colour behind the eyes, or the whole top of the head reads as one block of forehead.
- The aurochs (`animals/aurochs.py`) is the template for cattle: the sheep's code with the bison's `blade` horns and tail. The user's aurochs sheet is 2720x1530, not 2000x1125: check the size before reusing crops. Its top panel's backdrop and shadow gave widths 30% too wide, so widths came from the front panel (drawn about 4% larger than the side) and the top view gave only where the body narrows. Horns that sweep forward to above the nose in the top panel read as 45 degrees forward and up in the side view. Grazing with `feed_head` -0.2 drove the horns into the ground; -0.5 lifts the face enough that they point forward over the grass.
- The foal (`animals/horse_juvenile.py`) is the horse's module with its tables retraced, at the voxel foal model's size (the game draws juveniles at 0.62). Its side panel needed `--bg rows` with a floor cut: the default and `fit` filled the gap between the hind legs. A foal's long legs keep its nose off the grass with the horse's numbers; a neck joint low in the chest (0.15 m above the brisket) plus `feed_crouch` 0.08 brings it down. Its mane is an upright brush (lens slices standing on the crest), not the horse's mane lying over the neck.
- The prairie dog (`animals/prairie_dog.py`) is the template for a small rodent on a quadruped rig with one bone a leg and no neck or ear bones (ears tagged `head`). Its side panel needed `--bg rows` with a floor cut 26 px above the soles: lower cuts let the shadow close the gap under the belly. A sheet of a second pose (the user's alert prairie dog sitting up) is matched by posing, not by a second mesh: the rig's `sit_up` tips the body about the body joint, so put that joint where the animal sits (low at the back of the haunch), and check the pose with `posed.py`, which adds a "sit up (sentinel)" row for a rig with `sit_up`. The game draws a prairie dog small: check its poses at a zoomed `posed.py` (span 0.75) or a `--size 4800x2700` anim sheet cropped.
- Tag a neck skin `neck+head` (see the boar), never `body+neck`: export.py takes a chain's last bone's axis from the bone before it, and the body's axis (from a tag `body` alone) is near zero, so `body+neck` put every neck triangle on the body and the neck vanished from the export (the sheep's did).
- The red squirrel (`animals/red_squirrel.py`, from the prairie dog) is the template for a tree
  squirrel on the grey squirrel's hopper rig (one bone a leg, ear bones, a tail bone, no neck
  bone). Its side panel needed `--bg rows` with a floor cut 22 px above the soles (475 on a
  497 ground): lower, the soft shadow under the belly closed the gap between the legs. The
  top panel's midline guessed from the mask was 15 px low (the shadow); `mid_px` was set by
  sweeping it for the best top IoU. The plume tail is one skin along a path that rises from
  inside the rump, goes over at the top and hangs back down (`flip_up=False`), its rings as
  wide across as they are deep, with points pushed alternately in and out for the locks.
  The user chose `SCALE = 1.5` (the voxel red squirrel is about 1.6x a real one in length).
- The Douglas squirrel (`animals/douglas_squirrel.py`) is a form module over the red squirrel:
  its sheet's side outline matched the red's at IoU 0.98 everywhere but the ears, so it swaps
  the colours plus `body_colour` (olive back, dark flank stripe, orange-buff belly) and `ear`
  (short and round, no tufts) for the length of `build()`, at the voxel entries' ratio
  (`SCALE` x 0.85/0.9). Swapping a module's functions works because `build()` and `leg()`
  look them up as globals when called. The user asked for it a little greyer than the sheet:
  `GREY` moves every coat colour a quarter of the way to its own grey.
- The striped skunk (`animals/skunk.py`) started from the raccoon. The game's skunk is `like`
  badger, whose rig has the raccoon's bones and roles, so "rigged like a raccoon" needed no
  library change. Its white band is coloured by position (a lower edge along the side, and a
  black dorsal line that opens mid-back to split it into two stripes), with `split_at` cutting
  both edges into the body's faces. A blaze only 7 mm wide vanished edge-on from the side and
  3/4 views; it widens toward the crown cap now. The user set a budget of about 900 triangles near:
  the near level uses the head's seven-point profile on six rows, ears of three rings, legs of
  five sides, and drops body rings and a neck slice (910 near, 524 far).
- The river otter (`animals/otter.py`) started from the skunk. The user asked for the skunk's and
  raccoon's rig, so `library/creatures/otter.json` lost its neck bone (the head now hangs off
  the body at the old neck joint, and the voxel `neck` op is tagged `head`; the sea otter
  takes that rig through `like`). Its top panel's lower half is lost in the cast shadow and
  no `--bg` separates it: the ref uses `mask=` with a hand-made mask, the upper half cut by
  saturation and mirrored about the midline. Its side panel cut cleanly with `--bg corner`.
  A long neck rising out of the chest: keep the body's front rings low and let the neck's
  rings carry the height. A tall chest front was left standing as a spike when the neck
  swung down to feed.
- The user wanted the otter's float on its back posed as on its back sheet, so a mesh file can
  carry `back_pose`: per bone (pitch, yaw, roll), from the module's `BACK_POSE`. It replaces
  swim.rs's `back_pose` by role, and float play takes it as its roll turns the body over
  (display `apply`). The angles are in the body's frame, upside down once rolled: a leg
  hangs at the sky, + pitch swings it toward the head, and a raised head is - pitch.
  `posed.py` adds an "on its back (afloat)" row for a `back_float` creature. A one-bone leg
  can't bend: folded flat (pitch 1.0) the otter's fore paw sank 4 cm inside its chest, so
  measure each paw's height against the chest before trusting a render (0.6 shows).
  The hind legs lie back beside the tail with the feet up, as the sheet has them (pitch -0.95,
  2026-12-21); swung toward the head they stuck up in the air. `tidy.py` tries the back pose too
  when it drops hidden faces. otter.json and sea_otter.json predate faceting v2 and were edited by
  hand for this: a re-export refacets them and cuts them to 24 colours.
- Don't tag a neck skin `body+head` when the head joint sits inside it: export.py handles the
  tag `body` first, so the body's axis comes from its own vertices (near zero), and that axis
  picks which neck vertices lie past the head joint and so the head's axis. On the red
  squirrel it pointed up, the whole head was weighted to the body (mean weight 0.89) and
  feeding only laid the ears back. With no neck bone, tag the neck `head` and lengthen the
  head's blend so the neck behind the joint stays with the body. Check the head's mean weight
  in the export (a working head is about 0.15).
- `--anim-sheet` shots tint every mesh animal olive against the sky (the
  coyote too); judge colour in the zoo pen.
- Budget floor (2026-12-15): never under 609 triangles near, whatever the voxel creature's
  count, except fish. The voxel giraffe's 422 gave facet-sized patches, stick legs and a
  flag of an ear; it was rebuilt at about 1,000.
- Goose (2026-12-14): a bird traced with its body level flies level, neck out ahead, not
  tipped nose-down. Set `fly_tip` in `FEED` to the body's own slope (0 for the goose, 0.40 for
  the egret whose spine slopes 0.40) so the rig's value doesn't tip it, and raise `fly_neck`
  until the neck reaches forward (1.35 on the goose). A waterfowl's neck rises from the front
  of the breast, its front edge running straight down into the breast's front: the first goose
  set it 5 cm too far back.

- Stone grown on an animal (the column bear, 2026-12-18) is added after the base build, not traced:
  `animals/column_bear.py` builds the bear through `_form.swapped`, seats closed hexagonal prisms on
  it with `surface_hit` (a hex lattice in arc length and z cast down onto the back for the plates,
  rays in from the side for the shoulder and forearm columns), tags each rigid to the bone under it,
  and paints the glow by place afterwards (the body under the mosaic, which shows only in the gaps,
  and the fur round each column's foot). Write such prisms with `Model.add`, not `skin`: a ring on
  the midline would be refit round. A big rigid add-on makes export.py's hidden-face pass slow
  (tens of minutes on 3,500 triangles); run it in the background.
- An eel that flies (the aurora eel, 2026-12-18) is a ray rig (`plan: ray`) with no wings and a chain
  of `tail` bones; `motors::undulate` runs a rising and weaving wave down a tail chain, so the
  `undulate` mover flies it and `school` swims it. Fins standing on the midline are thin skins of
  four-point rings (under five points `fit_ring` leaves a ring alone); as ring points of the body
  they were smoothed away. A sea form `like` the sky one needs its own mesh file:
  `animals/aurora_eel_sea.py` re-exports the same module under its name. posed.py doesn't pose this
  wave; render it by script (motors::undulate's sums per bone).
  The user found the first wave (pitch and yaw a quarter out of step) corkscrewed in circles and
  asked for it to wind sideways: undulate's chain now bends in yaw only, with a slight in-step
  rise, the wave lagging 0.17 of a cycle a bone so about two waves lie along the body and the head
  holds its line. He also wanted it twice as long (12 m, twelve tail bones, girth tables in `G`
  rather than `L`) and glowing all over: no colour under glow 1.0 but the mouth.
  A mesh part is drawn only where the voxel model has a part for its bone: the six new tail
  bones had none, and the back half of the eel vanished in game. Give every new bone some
  voxel ops tagged with its `part`.
- The moose, Irish elk and polar bear (2026-12-19) are new species, each a `like` child (elk, elk,
  bear) with its own library entry and mesh. All three sheets needed hand-cut side masks
  (`refs/NAME_side_mask.png`): pale legs or a cream coat match the backdrop. The user wanted the
  Irish elk carried upright (poll 0.5 m above the withers, neck rising at about 50 degrees) and a
  little larger than the moose, past what the sheet shows. Such a neck grazes with its joint at
  mid-chest height, a long blend (0.7) and `feed_neck` 1.5: a low joint pulled the neck off the
  shoulders, and a big bend folded the crest into a peak. A moose's dewlap tagged to the neck stood
  out as a blade when grazing; tagged to the head it lies along the throat.

## Birds

The bald eagle (`animals/eagle.py`, from `refs/eagle_perched.jpg` and
`refs/eagle_flying.jpg`) is the first bird and the template. Its rig is the
hawk's: body, head, two-bone wings (inner, then the tip from the wrist), tail,
one-bone legs, posed by `anim/flight.rs`.

- Build the body, head, tail and legs in the perched attitude, traced from
  the perched side view, and the wings level in their own frame, then tilt
  them head-up by the rig's `fly_tip` about the shoulder (`tilt`). Flight
  tips the body forward by `fly_tip` and the head back up by as much, so the
  wings come level in a glide. Feet on y = 0.
- The wing planform comes from the flying top view: per station its
  distance out, leading and trailing edges and thickness, then the slotted
  primaries as separate fingers on the tip bone. Tag the wing
  `wing_l+wing_l_tip` with the joints at the shoulder and the wrist's
  leading edge.
- A bird drawn perched has an upright neck. With no neck bone the head sat
  on top of the chest in flight, and the user saw the eagle as much too fat. The
  eagle's rig adds a neck bone and `fly_neck` (the neck leans out, the head
  turns back level). Tag the body skin `body+neck` and keep the head its own
  part: with `body+neck+head` the throat rode on the head bone and splintered
  when the head turned back. The perched sheet's bird is fluffed up and its
  folded wings add bulk; build the body to the flying sheet's depth (about a
  quarter of beak-to-tail), even though the perched side fits less well.
- Keep the shoulder joint inside the body, so the spread wing grows out of
  the flank. On the back it looked detached.
- A rigid wing can't fold the way feathers stack. flight.rs's own fold left
  the eagle's inner wing as a big square on the flank (feedback: "abysmal").
  Instead the module sets `WING_FOLD` (export.py writes `wing_fold`) to fold
  both pieces inside the body, and `body_colour` paints the folded wing on
  the flanks and back. Only the primaries show, over the tail. The fold
  angles came from a search that kept the most of the wing inside the body.
  Even so, a full-depth wing poked 40% out, so the eagle's wing is 20%
  shallower than the sheet's (`CHORD`, the user's call).
- Check with `build(wings="folded")` and `build(wings="flight")`. The REFS
  entries pass these with `build=`: the perched side view folded, the
  flying top view in a glide. `posed.py` poses a bird as flight.rs does
  (glide, beats, half-folded, perched) and takes a mesh file path, so a
  fold can be checked before export to the library. On the flying sheet
  `segment()` couldn't separate the top view from its backdrop, so its
  REFS entry uses a mask cut by hand (`mask=`).

The grey heron (`animals/heron.py`, from `refs/heron_standing.jpg` and
`refs/heron_flying.jpg`) is the second bird and now the template for birds:

- Feedback: perched birds' wings are much smaller and thinner than our rigid
  wings, and birds look rounder standing than in flight. So a bird gets
  folded twins (`build_folded(level)`, which export.py writes as the mesh
  file's `folded`): a thin shell on each flank tagged with its wing bone,
  cast from the spine onto the round body and lifted 1 cm (the sheet's
  folded wing, from the bend to the primaries over the tail), and the round
  standing body tagged `body`. The game swaps them in as the wings fold:
  each spread wing and its tip shrink into the shoulder while the shell
  grows out of it, and the body switches mid-fold. The mesh's own body is
  the sleek flight one (the heron's is 0.80 of the standing width and 0.84
  of its depth). With twins, no `wing_fold` search is needed to hide the
  wing; it only steers the wing while it shrinks. `build(wings="folded")`
  shows the standing bird as the game draws it, and `posed.py` draws the
  swap.
- Spread wings need depth (2026-12-21: they looked really thin; most outer wings were 2.5
  to 5% of their chord and vanished edge-on). Trace the planform and don't worry about thickness:
  `thicken.py`, which export.py runs on anything with a `wing_l_tip` and folded twins but the bats,
  deepens the arm to about 0.17 of its chord and the hand to 0.11, keeping the outline, joints and
  triangle count. The mesh file records it (`wing_depth`) so it isn't done twice. The hairline
  "seam" at the wrist was the engine's (facets.rs `lap`, scene.wgsl `entity_normal_seam`), not
  the meshes': seams.py reads 0.0 there.
- Its standing side view's toes stand on the floor's shadow: the side mask
  (`refs/heron_side_mask.png`, REFS `mask=`) is the `edges` cut above the
  soles plus the olive toes picked out by saturation.
- The flying top view had the bill up: turn the panel a quarter left and
  save it (`refs/heron_flying_top.png`) so the bill points left. Scale it by
  the span and place it by the wing's root leading edge (`nose_z` from that).
- A long S neck is one skin tagged `body+neck+head`, its frames with
  `flip_up=False` so every ring's front stays ahead of the line. The rig's
  `fly_neck` 1.0 swung it out and hung the head 13 cm below the back; the
  mesh file's `fly_neck` (in `FEED`) overrides it for this body.
- Don't name a colour and a table alike: `WING` was both, again. The
  heron's colour hooks for recoloured forms are `CREST_COL` and `TAIL_COL`.
- Where the folded wing must run past the body (the eagle's primaries over
  the tail), cast the rings that lie on the body, then carry the last ring
  back toward `FOLD_TIP`, narrowing (`BLADE` in `animals/eagle.py`).
- A recoloured bird (`animals/faerie_heron.py`) swaps colours around both
  `build` and `build_folded`, and passes on `FEED` and `WING_FOLD`.
- The mallard (`animals/mallard.py`, from `refs/mallard_swimming.jpg` and
  `refs/mallard_flying.jpg`) is the heron's code with a duck's body, and the template for
  waterfowl. The rest pose is the bird afloat, feet on y = 0, the swimming side view's
  waterline `WATERLINE` (8.5 cm) up, where the voxel mallard's belly is, with a rounded keel
  below it. Its side REFS passes `build=dict(wings="folded", afloat=True)`, which sinks the
  model by the waterline so the panel's waterline is the ground; cut that panel with
  `--bg fit` (`corner` took the pale flanks for backdrop). The flying sheet's span was 1.15 m
  at the body's scale; the wings are built at `SPAN_K` 0.87 (about 1.0 m, the voxel one's).
  The speculum is one face band just ahead of the trailing edge (a fifth upper airfoil
  point at 0.70 of the chord), and on the folded wing it is picked by height over the
  wing's lower edge. The goose rig's `fly_tip` (0.35) tips a bird drawn level nose-down in
  flight, so the head ends up low against the breast; any `fly_neck` above 0 made it
  worse, and below 0 the head sat over the breast. It ships with `fly_neck` 0.
- Check the twins in game with a perched or walking bird in
  `--anim-sheet NAME:moves`. Without twins drawn the body vanishes there.
- The starling (`animals/starling.py`) is the template for a perching songbird on a rig with
  no neck bone: the gull's wings and twins plus the heron's legs, traced from the perched
  side view with the rig's `fly_tip` kept. flight.rs stands a perched bird on its rig's
  `floor`, the voxel model's lowest-voxel height, and the voxel starling's feet are 8 cm up
  its grid, so the mesh is lifted by that (`FLOOR`) or it perches in the ground. Built at
  the voxel span (`SPAN_K` 0.85) with a blunt tip, its wings read as short paddles (the user:
  "weird"). They are now the sheet's full span, measured row by row on the top view's mask,
  with the tip forward by the leading edge and notches between the flight feathers
  (`NOTCH`). The user also wanted it darker than first painted: keep a starling near black, with
  dark grey-brown flight feathers.
- The great horned owl (`animals/great_horned_owl.py`, from the eagle) is upright, so its
  folded wing is a shell laid along the wing's long axis in the side view and cast sideways
  onto the round body; the eagle's constant-z slices fail on a vertical body. It sets
  `fly_tip` 0.9 in `FEED` to fly level, and its tail hangs 38 degrees down at rest or it
  points up in flight. `posed.py` now reads `fly_tip` from the mesh file. The barn and tawny
  owls are forms that read their colours from their creature files by material name. A
  form needs its own `library/meshes/NAME.json`; facets.rs never uses the parent's.
  `FEATHER_BODY` is how much body colour lightens the upper flight feathers: the barn owl
  sets 0, or its white body turns golden wings grey.

- A leg row just above the knee (the gallimimus, 2026-12-17): export.py binds a triangle to the
  furthest bone any corner lies past, so with the thigh's mass row running straight to the knee
  row every thigh face went to the shin bone (82 against 20). A row 0.1-0.15 m above the knee
  keeps them on the thigh. Count each bone's triangles by centroid height after export.
  The same review: export with `--colours 120` (the default 160 left 463 pairs of browns within
  6/255), and the far level should drop head rows and use a 4-point dark diamond for the eye;
  a far level only 20% under the near one isn't doing its job.
- Flight attitude (2026-12-17): flying bodies and especially heads read too upward, and
  the wings thin and short. A perched-traced bird now sets `fly_tip` about 0.12 past its perched
  slope (it flies a little nose-down) and `fly_head` 0.1 in `FEED` (the share of `fly_tip` the head
  turns back up; the rig's default 1 keeps the perched head upright over a level body). The wing
  is grown with `CHORD_K` (1.2-1.5, the trailing edge moved back from the leading edge) and
  `SPAN_K` where the span is under about 1.75x the body length. flight.rs's downstroke also stops
  shorter now (0.8 of the stroke, the tip 0.7), where small birds' wings hung under the belly.
  Judge flight in game with `--anim-sheet NAME:moves --size 4800x2700`, cropped.

- Size (2026-12-17/18): The user found the faceted remodels came in smaller than they should be.
  The coyote is 1.5x, and every mesh under 0.9 of its voxel creature's height was brought up
  to it, capped at 1.25x the voxel's length (38 animals). Final sizes live in
  `tools/faceted/sizes.json`, which export.py and retouch.py apply as they write
  (`size.py`), so a re-export keeps them; each file records its `size`, and a file read back
  in is not scaled twice. Change a size there and re-export, never by hand in the library
  file. Lean toward the voxel creature's size or larger, not a real animal's.

## Props (not creatures)

A faceted mesh with no rig goes in `library/meshes/props/NAME.json` (one part, `body`, joint
at the origin) and is drawn by a world.json platform's `"mesh": "NAME"` over its voxel
`model`, which older builds still draw (platforms.rs, `facets::load_prop`). The drift-bell
(`tools/faceted/props/drift_bell.py`) is the first: built from profiles, not traced, since a
jellyfish is a solid of revolution. Keep props out of `library/meshes/` itself, which the
animal tools (`seams.py --all`) read as creatures.

## Budget

The bull is 1,860 triangles near and 1,102 far, against 1,718 and 858 for the
current smooth-baked voxel elk. Legs and antlers are the largest parts. Keep a
new animal near its game creature's count unless the user says otherwise. The cow
and calf are about 1,240 near and 730 far with organic facets, against 1,164
and 1,238 near for `elk_female` and `elk_juvenile`.

To trim, count triangles per part (`export.py` prints them) and take rows
out where the rows either side already fix the shape: a head row between
the jaw angle and the eye, one at the chin, the mid-forearm and mid-cannon
leg rows, one neck slice. That took the cow from 1,464 to 1,308 and its IoU
went up. Keep the pastern row: `leg()` colours the last two rows as hoof.
After removing rows, fix the far level's row picks (`leg()`'s `keep`,
`head()`'s and `neck()`'s index lists), which index the full tables.

For a deer-sized animal the user set a budget of about 1,000 triangles near
(2026-12-13). The buck went from 1,558 to 974 near (676 far) with the same
silhouette and a higher IoU, mostly by using the old far level's ring
tables at the near level:

- the five-point body section, with fewer rings;
- the seven-point head profile on six rows (this also smooths the jaw);
- eight leg rings of five sides;
- three ear rings.

It also dropped the nostril slits (the dark nose pad reads as the nose),
used a six-point eye, and made the antlers square beams with three-sided
tines and no separate burr. The simpler body section falls away faster
from the spine, so the shoulder-blade and hip rows had to come in and down,
or they stood out as plates on the back. `animals/deer.py` is the
template for a budget animal. The user then had the full body put back (the
seven-point section and all twelve rings, about 110 triangles more):
its muscle planes are worth it. He kept the budget head and asked for an
eye a fifth larger than the cow's, at the same six points. The buck ends at
1,088 near and 676 far.

The doe (`animals/deer_female.py`) and fawn (`animals/deer_juvenile.py`) are the template for a long, upright-necked grazer. The graze motor always turns the neck 1.3 rad, which leaves a neck raised 55-60 degrees pointing only a little below level, with the nose at knee height. Moving the neck joint down into the chest (y 1.00 at z -0.58 on the 2.9 m trace, blend 0.6) lengthens the lever so the head joint lands low, and then a small `feed_head` (0.15) keeps the nose ahead of the fore hooves; a big one tucks the muzzle back toward the legs. A crouch over about 0.05 kinks a deer's knees forward. Search these numbers with a script that sets the joints, exports and prints the posed nose's height, instead of by eye. Spots that are smaller than the body's faces can't be painted by face: the fawn seats small diamond cones on the body with `surface_hit`, each sunk into it and closed, about 8 triangles apiece.

A female from a male's module (`animals/bison_female.py` from `bison.py`): trace her side panel at the male's length and nose position, so the head, legs, rig joints and graze numbers carry over, and set `SCALE` to the male's times the library form's `scale`. Then only the tables that differ need retracing (here the body, neck, head rows, beard, horns and colours). Retrace the head from her own front panel too: the bull's head rows on a cow made a round lump with the pad underneath and the eyes by the crown (feedback: awful). Hers needed a bent `HEAD_AXIS` whose last leg turns the muzzle forward, rows that narrow to a muzzle and flare a little at the pad, the eyes moved onto the face's corners so they show from the front, and the horns' roots on the crown's corners. Check the head with a front, three-quarter and side close-up, not only the side overlay.

### Rules from the coyote-v3 review (2026-12-13)

The user chose v3 for the game, with the eyes larger and the coat smoothed a
little: `retouch.py refs/coyote-v3.json library/meshes/coyote.json --eye 1.5
--smooth 0.4 --carry` writes the library coyote (874 near, 472 far, 128 colours).
`retouch.py` is for a mesh file with no module behind it; `export.py`
refuses to overwrite a library file another tool made unless given
`--force`. `animals/coyote.py` is still the canid template.

The user had another model rework the coyote (`refs/coyote-v3.json`, 874 near and
472 far against our 1,596 and 812, same rig and silhouette) and sent these
notes on our process. Follow them on every animal:

- No separate sub-centimetre meshes. Our coyote's 16 claw cones were 192
  triangles (12% of the model), and its ringed eyes and nostrils 90 near
  and 60 far. Paint claws and nostrils as dark facets of the paw and snout
  shells. An eye is an 8-10 triangle faceted almond near and a 4-triangle
  diamond (or dark skull facets) far. Outside the eyes no facet under about
  0.5 cm²: our coyote had 233 near, v3 has 12.
- Eyes face forward on the orbital slope, never straight out to ±x, where
  they vanish in front and 3/4 views: about 38-45° of yaw off the side for
  a predator, less for prey. Seat them as before (a ray in from the side,
  then turn), a few mm proud so they neither clip nor z-fight.
- `export.py` lifts every vertex below the ground to y = 0 (the coyote's
  paws dipped to -2.2 mm), keeps a module's `ACCENTS` (eye, lid, nose pad,
  dark tips) exact and out of the coat's k-means, and merges palette
  entries that round to the same rgb. Aim for 100-130 colours, not the full
  160: the coyote had 281 pairs of entries within 6/255 of each other.
- Long straight runs (the snout, the torso between shoulder and haunch, the
  lower legs) don't need even rings. Take rows out there first (see
  Budget). A planned decimation pass (BACKLOG) would do this by quadric
  edge collapse, locking the open rings where parts meet, the x = 0 plane,
  the y = 0 soles, and edges across a joint's blend.
- Colour from the reference, when sampled, must come from faces the view
  can see (a z-buffer of triangle ids per view), weighted by the square of
  `max(0, n·view)`, mirrored across x = 0, from a foreground mask eroded 2-3
  px with outline strokes left out. Bellies and inner legs get the sheet's
  clean buff, not the shadow under them. We paint colours by region today,
  so this applies once projection sampling exists (BACKLOG).

### Imported meshes (the cow, 2026-12-13)

The imported cow below has since been replaced: The user sent a calf sheet
(`refs/cow_calf_sheet.jpg`) and asked for one model for the cow and the calf,
the calf only smaller. `animals/cow.py` (from the aurochs, no horns, dewlap or
udder) exports `cow_female`, and `animals/cow_juvenile.py` is the same build
under the calf's name, which the game draws at its 0.62 juvenile scale. It is
traced at the import's 2.35 m nose to rump so the in-game size stays. Its
markings are black ellipses by position (`PATCHES`), the spine left white
behind the withers. On a black cheek the eye vanished: cap the face's black
just above the eye so the white brow outlines it, as the sheet paints it. The
side panel cut cleanly with the default backdrop and `--floor-cut` 455; the
top panel's pale patches match the backdrop, so widths came from its clean
upper edge (`--edge top`) and the front panel. The user found its first grazing neck poor: the
body's front rings stood up as a shelf, the neck crumpled under them and the head hung
against the fore legs. Keeping those rings low with a neck slice started inside the body
fixed the shelf. Lifting the face hard (`feed_head` -0.8) then folded the neck at the poll;
what worked was the head joint at the poll with a 0.22 m blend, the neck joint high in
the chest (y 1.08 on 1.53 m withers) so the neck ends about 40 degrees down, and almost
no lift (-0.12) with a 0.10 crouch, so neck and face run in one line to the grass. Check
grazing zoomed on the head and neck: at posed.py's framing all the tries looked alike.
The import's file is kept in
`shots/faceted/cow/cow_female_import_backup.json` and can be rebuilt from
`refs/cow-import.json` as below.

A mesh file from elsewhere (another model's Holstein, `refs/cow-import.json`)
goes in through two tools, no module:

- `retouch.py SRC OUT --legs 1.6 --ears-to-head --feed=-0.6,0.05 --name cow_female`
  widens the legs about their own centre lines (the import's were half the
  sheet's), puts the ears on the head bone (the bison rig the cow takes has
  no ear bones, and the game drops a part whose bone its rig lacks), writes
  the graze numbers, and names the library entry.
- `project.py OUT refs/cow_sheet.json FINAL --add 0.2` colours every face
  from the sheet: the panel that sees it best, through a z-buffer of
  triangle ids, from the mask shrunk 2 px. It first splits the edges a patch
  edge crosses, at the point the colour changes, so the patches round off
  (the user gave the cow 20% more triangles for that: 853 -> 1,023 near). Down-
  turned body faces take `buff` unless they're in a black patch (the
  painting shades the barrel's underside), and `tones` pulls unsaturated
  faces most of the way to black or cream: the painting's own shading,
  sampled in, read as dusty grey. `refs/cow_sheet.json` maps each panel
  (crop, scale in px/m, nose, ground, midline); check it with `--check DIR`.
- The import's coat was a grid of square cells in muddy greys, from the
  quads of its body rings; the projected colours fixed most of it. Its body
  is still a box of ring quads.
- The sheet's cow has an udder: it is `cow_female` (cows spawn with the
  female form's model), and the bull `cow` stays voxel.
- `posed.py` takes the bone tree from the library rig when no module
  names the creature.

## In the game

Mesh animals replace voxel ones one species at a time, both kinds in the
world meanwhile (docs/CREATURES.md "Faceted animals"). The file applies to
its exact library entry only: a cow, calf or `like` child stays voxel until
it has its own file. Keep each part a separate skin (body, neck, head with
eyes and nose, each ear, each leg, tail, antlers) and don't merge parts into
one surface: the tags bind them to bones.

## Migrating in bulk

Each library entry needs its own sheet and module, forms included: the bull,
cow and calf are `elk`, `elk_female` and `elk_juvenile`. An adult's `forms`
in its library entry names them. `like` children (`ice_elk`) stay voxel
until they get files of their own. Build the adult first, then each form
from it. The cow from the bull and the calf from the cow each took a
fraction of the first animal's time, because only the differences need
tracing: run the side trace and set its columns against the sibling's.

Per species: steps 1-6, the user reviews `hero.png`, `sheet.png`, the overlay and
`eye.png`, then steps 7-8. The user asked to see each animal before it went into
the game.

When several species go at once:

- At most about four subagents, one species each (eight agents plus builds
  crashed the machine). Brief them to run every command in the foreground:
  agents that backgrounded their shoots looped on hand-backs. Each gets its
  own module, sheet and `shots/faceted/NAME/`. Give each this skill, its
  sheet's path, the module to copy, and the library entry it replaces.
- Only the lead edits the shared files (`kit.py`, `trace_ref.py`,
  `overlay.py`, `views.py`, `export.py`, `posed.py`, this skill). After a
  change to one, run `overlay.py` for every animal and check no IoU
  dropped. The floor-cut change moved the bull from 0.80 to 0.81.
- Other sessions edit `tools/faceted/` and this skill at the same time. Make
  small replacements against what is on disk now. Never write a whole shared
  file back from an old read.
- The lead looks at every agent's overlay, `close.png`, `eye.png` and
  `posed.png` before anything goes to the user, and adds the user's notes to "What the user
  has asked for so far".
- Checking in the game needs a release build in its own target dir (see
  CLAUDE.md on disk space). Export several species, then do one build and
  one zoo run for all of them.

### Rules from the 2026-12-14 batch (twenty species and their forms)

- Set `OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1` for every faceted
  tool when agents run in parallel. Without it numpy threads fight over the cores and a
  seconds-long `seams.py` or `posed.py` runs for an hour.
- `export.py` reads every BONES blend as game metres on the scaled model, not traced
  metres. A form at another scale multiplies the base's blends by its SCALE over the
  base's, and must recompute anything the base derives from SCALE at import (`BONES`).
- Run `python -I tools/faceted/seams.py NAME` after every export. It welds vertices by
  rest position, poses stride, grazing, alert, tail swing and wing roll, and flags any gap
  over 2 cm with the bones either side. `export.py` now binds a triangle to the furthest
  chain bone any corner lies past and pins corners shared across a joint; this closed the
  knee and sauropod-neck cracks. Every library mesh but the coyote was re-exported with it
  (2026-12-14). Gaps left over 2 cm: the lion's mane and the mallards' necks, both
  `body+neck+head` skins (a triangle spanning three bones can't be pinned), and the far fore
  leg of the lioness and sabretooth (8 cm stride). To keep a palette when re-exporting, pass
  `--colours` above the current count: the cap comes out a few colours short. It groups at 1 mm, which can merge distinct vertices on a very
  small form; it does not pose the spread-rig flight poses (check flyers with
  `compose_spread` sums).
- Use the same row picks at both levels around a joint. A far leg that skips the
  point-of-shoulder row cracked 4-8 cm at that level only (hyena, lion cub).
- Bound any loop that places markings by rejection (`for _ in range(400)`). An
  unsatisfiable `while` hung every tool that imports the module, `seams.py` included.
- Measure the posed nose's height for a few `feed_head` values with a small script
  (pose_mesh plus the rest nose index) rather than judging posed.png. Borrowed values put
  the badger's nose 2 cm underground and the hyena's head under its chest.
- Patterns: paint a two-tone whale by ring points (a ring at each end of every patch, a
  profile point on each edge, colour by span index), which costs nothing. Spots smaller
  than the faces under them are thin diamonds cast in from the side and lifted 4 mm, each
  one `m.add` with its part's tag. Each `split_at` cut on an organic head costs about 55
  triangles; use a near-linear field (`sqrt(...) - 1`), not a squared distance.
- A form whose sheet matches its sibling's scale: overlay her side, top and front masks on
  his first; only the parts that differ need retracing (the ewe: neck, withers, ears,
  horns). `_form.swapped` can swap part functions and `BONES` as well as tables.
- A bone with role head whose parent is a head gets peck and look twice: bind its geometry
  to the parent (the pteranodon's beak). Two rigid membrane pieces on bones with different
  spreads overlap rather than share an edge. A pterosaur (reworked 2026-12-21) stands with its wings as a folded twin
  (`build_folded`, a slim pleated blade) and its flight pose is given as world directions
  (`FLY_*` in pteranodon.py) that `spreads()` solves into the rig's angles; run the module to
  check the library against it. `posed.spread_pose` poses it as the engine does. A limb that
  bends near a right angle at rest (its elbow) is two overlapping skins, each `:rigid`: split by
  the chain tag, export.py gave the forearm the whole arm.
- On a small animal the top overlay is offset by (1 - model height) x tan 0.5 degrees
  (44 px on the plover); check its position before trusting the top IoU.

### Rules from the 2026-12-15 batch (raven to towhee)

- Never under 609 triangles near, except fish. A voxel count under the floor
  (roadrunner 412, oystercatcher 584, hedgehog 576) loses: aim just over 609.
- Run tools with `python -I -B`. Swapping one number for another of the same length
  leaves the `.pyc` stale and Python reuses it; three of the giraffe's sweeps were void.
- Make a head comparison before calling a head done: side, front and 3/4 close-ups beside
  the sheet's head crops at the same scale. The user rejected cat heads that read as a mouse,
  then as warped. What fixed them: head rings sheared upright so brow to nose is one plane
  (rings square to a tipped head axis lean the face forward and push the eyes onto the
  bridge); eye spacing measured on the front panel as a fraction of head width; no jitter
  on the head (`kit.skin` jitter is not mirrored); every mark mirrored; eye layers 3 mm
  apart so they don't fight in the depth buffer; face markings, which carry most of a
  cat's face.
- A coat net (giraffe): build the skin as the dual of a coarse ring grid, each grid point a
  patch, with a buff band between neighbours. An inset copy of each facet reads as a
  cartoon of triangles. A crisp net costs about 12 triangles a patch.
- A short head on a rig with no neck bone reaches the ground only with the head joint low
  in the chest and the throat and nape in a neck skin tagged `head` (hyrax, roadrunner,
  towhee). The bill's distance from the joint must be at least the joint's height. Set
  `feed_head` so the tip touches at `feed_head + 0.08`, the top of the graze nibble.
- A trunk or drooping bill on a head-tagged skin swings export.py's head axis toward it;
  put the head joint high at the back of the skull (elephant) and check per-bone colours.
- Measure a leaning perched bird's glide length before scaling a flying sheet: levelled
  out the raven was 12% longer. Keep the span about twice the body length.
- A rigless creature (no `rig`, no `like`; the jellies) gets no mesh: worldmodels.rs only
  loads `facets` for rigged creatures, and export.py writes the file without a warning.
- Fish run about 160 triangles (six-point rings, lens fins); tag the body skin `body+tail`
  and everything else `body:rigid`. posed.py and seams.py don't show a swim: render the
  tail yaw at ±0.6 from above. They also don't show a sprawler's walk (yaw ±0.5, roll 0.5)
  or a frog's hop; pose those by script.
- seams.py reads 0.0 on an animal made only of separate closed skins; check those joins
  by eye in zoomed posed renders.
- The jellies got their meshes through a one-bone rig added to their library entries
  (`{"plan": "fish", "bones": [{"name": "body", "role": "root"}]}`). The pulse habit poses nothing, so every part is `body:rigid`.


### Rules from the 2026-12-18 batch (sheets, then no-sheet forms)

- `feed_neck` in a module's `FEED` sets how far the graze motor bends the neck bones (radians,
  default 1.3; motors.rs `graze`, written to the mesh file and read by facets.rs and posed.py).
  The flamingo needs 2.4 with `feed_head` -0.75 to put its bill in the water while its neck
  joint stays at the neck's base for a straight neck in flight.
- Long-necked birds (crane, flamingo, spoonbill, swan) fly with the neck stretched straight out.
  A single `neck+head` skin put the neck's bulge on the head bone and flew a low U; make the neck
  its own skin on the neck bone, joint at the neck's base, then raise `fly_neck`.
- No-sheet animals: start from the nearest module through `_form.swapped`, shaped to the entry's
  notes and the voxel creature. compare.py's hero.png is the before/after the user reviews.
  Lead review caught, before the user saw them: coats sampled too pale, horns copied from a
  sibling, thin probe bills where the species has a spoon, a slim puffin. Look at every hero.png.
- Hand-cut masks go in `refs/` as `NAME_side_mask.png` / `NAME_top_mask.png`, never under
  `shots/` (gitignored).
- Two older meshes graze short: the whitetail buck (`deer`, nose about 54 cm up) and the horse
  (18-20 cm short, plus a flap at the withers). The new bucks and the zebra move the neck joint
  low in the chest; deer.py and horse.py themselves are unchanged.
- Size against compare.py's voxel bake, which is what the game draws. A root entry's `scale` key
  does nothing in the game (only a `like` child's scale multiplies its parent's sizes), so don't
  multiply it in: the cormorant and anhinga came out 3x too big that way. The user asked for
  this batch to match the voxel creatures: sizes.json scales each so the geometric mean of its
  length and height ratios is 1, keeping length at least 0.9 of the voxel's (an upright bird
  stands taller than its voxel). Measure the exported file in its rest pose (posed.pose_mesh).
- Fish (2026-12-18): 100-150 triangles near, tables in units of body length with `SCALE` the
  voxel fish's length (the barracuda 1.35x, as the user asked). Several voxel fish are a parent scaled up and far too deep (gar, barracuda): match the length, not the height. A mola's disc stays rigid on `body`; only the clavus swings on the tail bone. Eyes go on a flat flank face: across a ridge they break up.
- Bugs (2026-12-18): the voxel count where it is under 100, else half. Rigless bugs got rigs:
  bee, dragonfly and firefly a one-bone `{"plan": "fish"}` rig (no code reads plan fish, so
  their movement is unchanged; "bird" would have animated the firefly); glassmoth and morpho
  the butterflies' body/wing_l/wing_r bird rig, their voxel ops tagged with `part`, and a
  `flight`/`wingbeat` (the default is about 12 beats a second). The millipede bends on the
  snakes' chain: one ring between each pair of joints, or a corner shared by a bone and its
  grandchild cracks. hero.png's low camera sees flat wings edge-on; send sheet.png for
  butterflies. Build each bug in the voxel model's own grid frame so it sits where the voxel
  one is drawn. `_butterfly.py` is the shared butterfly builder.

- The rigless and skipped creatures (2026-12-18, the bug rule: the voxel count under 100,
  otherwise half): banana slug (on its snake rig, built like the millipede), frond dragon,
  marsh light, wolf eel, garden eel, opal squid. No sheets: each is built in its voxel
  model's grid frame. The frond dragon, marsh light, garden eel and squid got the jellies'
  one-bone fish rig; the wolf eel a fish's body + tail rig (the herring's), its tail ops
  tagged `part: tail`, so swim.rs sweeps its back half. `_tube.py` holds rings along a
  path, three-sided rings, closed pyramids and flat lobed leaves (fronds, fins). A coat
  (`morphs` with colours) recolours the whole instance (variety.rs `Morph::wear`), mesh
  included, so a coat needs no mesh of its own. export.py's k-means fails when every
  colour is in ACCENTS: leave one out. Rings that turn round a curl (the frond dragon's
  tail) want `kit.RING_FIT` off for that skin. Put a ring on each band edge or the faces
  across it come out zigzagged (the garden eel's spot bands).
- Snakes (2026-12-18, from scratch, no sheets): `animals/_snake.py` builds all six
  on the rattlesnake rig in its voxel frame, each a module calling `install(globals(), ...)` with
  colours, head (viper or colubrid), pattern and girth at its entry's scale. One skin tagged with
  the whole chain, three rings a bone (at 1/6, 1/2, 5/6, none across a joint), so it bends
  smoothly: 612 near, the rattlesnake 655 with its rattle. Paint patterns to the face grid (a
  diamond widest over a joint, a dark line between): drawn as free shapes they came out as
  zigzags. A narrow stripe down the back needs a ring point either side of the spine
  (`spine_pts`, ten-point rings, the garter at 764). The eels may use twice the fish budget
  (wolf eel 322, garden eel 172). The octopus (`giant_octopus.py`, 1,206) has one six-sided skin
  an arm tagged with that arm's chain; seams.py never bends an arm, so check curls by script.
- Deer and coyote, second pass (2026-12-21, both revised at the same triangle count).
  The faces are upright slices whose points are read off the sheet's side and front panels
  (`FACE_ROWS`, z then corner, side, cheek, jaw), skinned with `kit.RING_FIT` off so the corners stay:
  use this for any new head in place of `head_half` rows. The whitetails share `_whitetail.py` (head,
  ears, tail). The old ears opened backwards (a sign on `face`), so no cream showed from the front:
  check an ear's hollow in the front view. The mule deer, mossback, lechwe
  and unicorn take the same face through `_whitetail.py`'s `coat()`. `animals/coyote.py` makes the game's coyote again
  (`export.py coyote --colours 60`); `refs/coyote-v3.json` is history.
