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
- **The arena** is crisp. Kills go up with up to two medals (docs/SHOOTER.md, "The dead"), and
  each kill of a streak sounds higher. The map's name over the opening shot, FIGHT, the lead,
  match point, the last minute, flags and the result are banners, and a bot on a run is a
  callout.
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
lettered too (`Pops::words`). With announcements off, all of it is plain type again.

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
