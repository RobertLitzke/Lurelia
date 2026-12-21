# Juice

Announcements, effects and feedback over the games, which the player can turn off without
changing how anything plays. The code is `crates/lur_modes/src/juice/`, and what each effect looks like is
`library/juice/`.

## Turning it on and off

`\` turns juice on or off for what you are playing: the arena, racing, zombies or exploring.
Each is remembered. SETTINGS, JUICE has the same four switches and an Off / Low / Full level
for each kind of effect, which apply everywhere:

There are also two On / Off switches, both off until asked for: damage numbers, and slow
motion.

| Level | What it covers |
|---|---|
| Announcements | Words on the screen, HUD parts that move (the place, the countdown), results coming in line by line |
| Hit feedback | The ring on a kart that was hit, the kick of the shooter's hit marker |
| Screen effects | Blur, streaks, colour fringes, colour at the edges, colour drained from them, darkness, warmth, confetti |
| Camera motion | Field of view, roll and shake, with the ride's own shake and a heavy animal's footfall |
| Juice sounds | The sounds in `sound::Chime`, and everything else turned down for a moment |
| Rumble | The controller's rumble from recipes |

The sounds and the crash rumble the games make themselves are outside these.

## How it fits together

```
Activity::moments (one-off)     Ride::feel + Activity::feel (continuous)
              |                         |
              v                         v
        a Director for each way of playing (crates/lur_modes/src/juice/race.rs, arena.rs, zombies.rs)
                          |  Play: recipe, amount, colour, place, words
                          v
   Juice + library/juice/*.json -> words, HUD, camera, post, sound, rumble
```

- **Moments** are facts (`Moment::DriftBoost(3)`), with nothing about how they look. An
  game has its own list of them (`RaceMoment`, `ArenaMoment`, `ZombieMoment`), and games with
  guns share `FightMoment`. An activity keeps them in a `Moments` list, capped so a game nobody draws doesn't pile them
  up. `Game::with_activity` takes them. A new or restarted game starts its list with `Moment::Reset`.
- **Feel** is how things are now: speed, boost, how close a flyer is to something, a
  slipstream's charge, an incoming rocket. The ride fills in its part and the activity adds
  to it. `Juice::ease` turns it into the speed effects every ride has.
- **Directors** decide what is worth showing, and how strongly. The race's keeps a shield's
  flares apart, raises overtakes on the last lap, and beats a rocket's warning faster as it
  closes. The arena's and the zombie round's share `fight.rs` for hits, hurts and blasts.
  Exploring's does nothing: see below.
- **Recipes** hold everything else: size, timing, colour, strength, and the lettering style.

`shooter/feats.rs` keeps what the arena's and the zombie round's moments need (streaks, runs,
who killed the player last, the lead). The match's rules write to it and never read it.

## Each game

- **The race** makes a square hit between two karts heavy and a glancing one light. The game's
  own thud, sparks and drawn hop always play. A smaller slam is only a kick and a thud
  (`race_thump`). For a big one, juice adds a deep drop with everything else turned down round it, the view
  punching in, a ring, words and full rumble. Sending an animal flying is a smaller one.
  Crossing the line within 0.3 s of a rival, ahead or behind, is a photo finish
  (`race_photo_finish`): a white flash, the world all but stopped for 1.3 s, and the margin
  under PHOTO FINISH. The gold burst and glitter off a finished kart are the race's own
  (`finish_burst`, `finish_trail` in `library/fx/`), not juice.
  In a cup with a sky by the lap (the Opal Cup, `race/sky.rs`) each change of weather is
  `RaceMoment::Sky`: its line as a banner and a sound for what is coming, `race_sky_wet` for
  rain, `race_sky_storm` for a storm or thunder (a deep note and a rumble), `race_sky_snow`,
  `race_sky_dark` for fog or a lap after dusk, and `race_sky_clear` for the rest. The last lap's
  lands harder. The results board (`race/board.rs`) comes in as the arena's does and sends
  `RaceMoment::Board` for each step, played on the arena's board recipes: the winner, each row
  from last place up rising in pitch, each award a step higher. A cup's podium sends a row for
  each step and an award for the trophy line.
  The race mutators (GUIDE.md, "Kart racing") have their own moments. ELIMINATION sends
  `RaceMoment::Danger` to a player in last as the point nears (`race_danger`: YOU ARE LAST
  and the metres, a warning chime that rises a step at each of the three warnings),
  `Saved` when the point passes and someone else went (`race_saved`), `Out` for each kart
  out (`race_out`: NAME IS OUT in the kart's colour, or YOU ARE OUT with the place), and
  `FinalTwo` when two are left (`race_final_two`, a fanfare). BOUNTY ON THE LEADER sends
  `BountyOn` when the bounty moves (`race_bounty_on`, gold) and `BountyPaid` to the kart
  that hit it (`race_bounty_paid`: BOUNTY, the boost sound); the holder hears the hit as
  `race_hit_by`. LOW GRAVITY sends `Float` on landing after 1.6 s or more in the air
  (`race_float`, HANG TIME and the seconds), since the jump moments do not scale with
  air time.
  Every landing of the player's kart after 0.5 s or more in the air is `RaceMoment::Landed`
  (air time, impact speed, and whether it came down clean, from `vehicle::Landed`), played
  by `Race::landed` in `juice/race.rs`. A clean one under 0.9 s is only felt
  (`race_touchdown`: a thump sized by the fall, a small view dip, rumble). From 0.9 s it is
  lettered in the race lettering with CLEAN under it: `race_landed` with the air time,
  `race_landed_big` (BIG AIR, gold, a rush at the edges) from 1.6 s and `race_landed_huge`
  (HUGE AIR, a gold tint and confetti) from 2.6 s. A bad landing (not square, striking
  harder than the kart's `clean_impact`, or still bouncing at 0.3 s) is never celebrated:
  from 0.9 s it is `race_landed_flat`, the seconds smaller and plain orange with LANDED FLAT under them and
  a deeper dip, and one that struck at 9 m/s or more (`HARD_HIT`) is `race_landed_hard`
  (HARD LANDING in the alert lettering, a shake and a roll). The kart's clean landing is
  strict (3.5 m/s), so the race's bots, who never pitch the nose to the slope, mostly land
  flat. The view dip is
  the recipe's `view.dip` (metres the eye drops, eased in and back out like the rest of
  `view`, at most `DIP_MOST`). The thump is `Kind::Touchdown(impact)`, through
  `Play::noise`, louder and lower as the fall grows.
  One landing lights one lettering. Landed wins: HANG TIME is held back for 0.5 s
  (`ONE_LANDING_S`) after a lettered landing, both use the say key `air` so one replaces
  the other, and the landing boost (`race_boost_landing`) has no words, only its kick
  sound. The ride's own plain note (CLEAN LANDING and the seconds) is not shown in a race
  (`ride/drive.rs`). An air trick landed clean (`vehicle/trick.rs`, named in `Landed::tricks`)
  is lettered a tier up from its air time, even under 0.9 s: `race_landed_big` under 1.6 s,
  else `race_landed_huge`, with the trick's name (DOUBLE FLIP, FLIP + BARREL ROLL) as the big
  line and the seconds and CLEAN under it. The squash of the kart on its wheels (every kart, by impact) and the
  dust ring at the wheels (`landing_ring`, the colour of what each wheel landed on) are
  the game's own (`vehicle/mod.rs` `squash`, `fx/hooks.rs` `landing`), not juice.
  Every boost the player gets is a short sound from one family (`noises::Kick`: a shared
  air sweep and thump with a top for each source). The drift release, rocket start and
  bounty keep their recipes and swap the chime for the kick through `Play::noise`;
  `RaceMoment::Boost(Kick)` covers the rest: `race_boost_pad`, `race_boost_landing` for a
  clean landing, and `race_boost_item` for the dash. An old build still plays the recipes'
  chimes. Leaving a slipstream that had caught is `RaceMoment::Slingshot`
  (`race_slingshot`: a pop, a view kick and SLINGSHOT in pale blue).
  While the player drifts, `Feel::drift` (tier+1 over 4) and `Feel::drift_dir` give a small
  shake (`DRIFT_SHAKE`), a rumble on the rumble channel (`DRIFT_RUMBLE`) and the camera
  sliding up to `DRIFT_SLIDE_M` toward the outside of the turn, eased at `DRIFT_SLIDE_RATE`
  and scaled by motion; it never slides on foot. A slipstream's charge holds two wind
  voices (`Kind::Wind`, keys `WIND_KEY` and the next), the open one fading and the tight
  one rising and lifting in pitch as it charges, scaled by sound. The squeal, the lean,
  the tier-coloured exhaust, the boost flame and the driver thrown back are the game's own
  (`race/mod.rs` `engines`, `vehicle/mod.rs`, `fx/hooks.rs` `exhaust`, `vehicle/draw.rs`),
  like the drift smoke, and the ribbons and the markers for karts behind are drawn by the
  race (`race/feel.rs` `draw_draft`, `race/behind.rs`).
- **The arena** is crisp. Kills go up with up to two medals (docs/SHOOTER.md, "The dead"), and
  each kill of a streak sounds higher. The map's name over the opening shot, FIGHT, the lead,
  match point, the last minute, flags and the result are banners, and a bot on a run is a
  callout. THE RELIC (docs/SHOOTER.md) sends `ArenaMoment::Relic`: taken, dropped and back
  use the flag's recipe (`arena_flag`), and a step up in its value uses `arena_relic_worth`, a
  gold sweep with a chime. Its last 30 seconds are `ArenaMoment::SecondsLeft` on the last
  minute's recipe. Killing the player's nemesis is `arena_payback`, louder than a medal. The
  kill camera's caption is `ArenaMoment::KilledBy` (`arena_killed_by`), a banner that clears
  the lane. The final board's reveal sends `ArenaMoment::Reveal` a step at a time: the
  winner (`arena_board_winner`), each row from last place up (`arena_board_row`, rising in
  pitch to the top), each award (`arena_board_award`, a step higher each) and each
  head-to-head line (`arena_board_rival`, or `arena_board_turned` where the lead changed
  hands). These are sounds only; the board draws itself (docs/SHOOTER.md, "The final
  board"). They are told after the match is over (`Feats::tell_after`), which nothing else is.
  JUGGERNAUT (docs/SHOOTER.md) sends `ArenaMoment::Juggernaut`: a new juggernaut is
  `arena_juggernaut`, a big banner in acid green and magenta (lettering `arena_giant`) with a
  deep chime and a rumble, louder when it is the player; each step it grows after that is
  `arena_juggernaut_grow`, a callout whose chime rises with the size. Both use the fighter's
  own colour.
  GUN LADDER (docs/SHOOTER.md) sends `ArenaMoment::Ladder`. The player's step up is
  `arena_ladder_up`: the new gun's name as a banner in `arena_hot`, RUNG n OF m under it,
  and a chime that rises a step with each rung. Reaching the last rung is
  `arena_ladder_last`, bigger, gold and with confetti, ONE KILL WINS under the digger's
  name. Anybody else reaching it is `arena_ladder_warn` to everybody: NAME HAS THE DIGGER
  in the alert lettering, a red pulse and the warning chime. Going down a rung (your own
  death) is `arena_ladder_down`, a dull callout. All four share the say key `ladder`.
  The spawn ring, the minigun's tracers and the spent casings are the game's own
  (docs/SHOOTER.md), not juice.
- **The zombie round** keeps quiet so that hordes land. An ordinary kill is only felt. Danger
  (how many are after the player, and how near) darkens the edges quickly and lifts slowly, with
  a heartbeat. Being held closes the view in and pulls it about. A refuge is warmer and quieter.
- **Exploring** is smooth. It has only the eased blur, streaks, field of view and shake that
  follow the ride, and the footfalls of heavy animals. Nothing is ever set off there, which
  `flying_sets_nothing_off` checks. A near-miss effect was tried and removed: `Feel::close`
  falls as the flyer slows as well as when they get away, so it went off at the end of every
  sprint.

## Lettering

The words wear a style from `library/lettering/`, named by the recipe's `say.style`: a face, a
gradient, an outline, a thick shadow, how the letters come in (`slam`, `sweep`, `bounce`,
`creep`, `rise`; they leave the same way) and what they do while they are up (`wave`, `pulse`,
`shake`), a shine that runs across, or the rainbow. The race uses Racing Sans One, the arena
Russo One and the zombie round Creepster (all OFL, `library/fonts/`). A director's colour, such
as a rival's, replaces the gradient. The words never take the recipe's `color`, which is for
the edges and rings and may be nearly black. `crates/lur_modes/src/juice/lettering.rs` works out each letter and
`Hud::fancy` draws it. The race's countdown, place and drift marks and the damage numbers are
lettered too (`Pops::words`). A results screen's headline wears the game's loudest style
(`Pops::headline`: the arena's `arena_win`, the race's `race_gold`), its letters coming in
as the screen does, and `Pops::words_in` letters a line arriving. With announcements off,
all of it is plain type again.

A new face goes in `library/fonts/` with its licence, then in `bake_atlas.py` and `font::Face`.

## Slow motion

With it on, the last kill or capture of a match slows the world for about a second and a half.
A match normally stops dead when it is won. This lets it run on (`Game::held_still`) with its
board waiting, after the result is already settled. The zombie round slows as it ends. A race
only slows for a recipe whose `slow` says `"race": true`, which today is the photo finish: it
slows every kart alike, so nobody gains, and it plays whether or not slow motion is switched on
(it is off with motion turned to nothing). Only the clock changes (`Juice::pass`): every
step is as long as ever.

## Rules

1. **Nothing the player needs is hidden.** A line with `Say::needed` still shows with
   announcements off, as plain text in the same place. The countdown, WRONG WAY, the
   standings and the HUD's other readouts are the game's own and always drawn. So are the arcs
   round the crosshair toward what hurt the player, a horde or a teammate who went down
   (`feats::Pointer`), and a horde's howl. The arcs stay inside the lines of words.
2. **Nothing changes the game.** `Juice` is handed moments, feel and a camera to move, and
   never the game, the world or their random numbers. Pushes, boosts and recoil stay in the
   game; dust, drift smoke and bursts are part of the world and stay in `crates/lur_play/src/fx`.
3. **The aim stays true.** Shots go where the player looks, not where the camera does, so
   on foot the view is rolled, dropped or widened but never turned. What is in
   the hands is placed from the player's eye, so it is drawn apart (`held_instances`) and
   carried along with the view. Sound is heard from the camera before the effects (`Game::plain_camera`).
4. **Effects have limits together** (`FOV_MOST`, `ROLL_MOST` and the rest in `mod.rs`).
   Edge flashes start at least 0.34 s apart, so there are at most three in a second. The
   strongest one held back plays next.
5. **A new go starts clean.** A reset, or another way of playing, drops everything that is
   up. The free camera, the viewfinder, screenshot mode and the EDIT page show no camera or
   screen effects. Screenshot mode and the EDIT page show no words either.

Announcements have two lanes: banners high up (GO, laps, the finish) and callouts under them
(hits, places, warnings). A higher `priority` takes the lane, and what it pushed out comes
back if it was up for under 0.8 s. A line with the same `key` as another replaces it, and one
that waits longer than `expire_s` is dropped.

## Adding to it

- **A new look:** edit the recipe, or its lettering style. All its parts are optional and described in
  `crates/lur_world/src/defs/recipe.rs`.
- **A new effect for something already reported:** a recipe, and a line in the director. A
  test checks that every recipe named exists and every recipe is used.
- **Something new to report:** a `Moment`, pushed where it happens, and the director's line
  for it. Each director's match over its own game's moments is exhaustive, so the compiler asks.
- **A new game:** a `Context`, its director in `director()`, and `moments` and `feel` on its
  `Activity`. A HUD part that moves is a `recipe::Slot` that the activity's `hud` reads
  from `Pops`.

To look at a recipe, play it on its own and take a picture part of the way through (0.1 s
here), with made-up words:

    lurelia --world peregrine --headless --ride race --ride-secs 12 --chase --frames 14 --juice-demo race_hit_by,0.1 --screenshot out.png

`VG_JUICE_LOG=1` prints every moment as it is reported, which shows what a whole headless
match or zombie round would say. `--no-juice` starts with it off everywhere, for comparing,
and `--juice-extras` with damage numbers and slow motion on. Headless matches, zombie rounds
and wingsuit flights (`--ride wing`) repeat exactly, and come out the same with juice on and
off. Headless races differ slightly from run to run either way, so compare several of each.
