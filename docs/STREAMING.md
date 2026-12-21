# Streaming to a TV

The game runs on the PC. Sunshine captures the PC's screen and sound and sends
them to Moonlight on the TV, and Moonlight sends the controller back.

## Set up the PC

1. Install Sunshine. Its installer starts it as a service and adds its
   firewall rules. Set a username and password at <https://localhost:47990>.
2. Install ViGEmBus. The controller is paired with the TV, and this driver is
   how Sunshine gives the game a virtual Xbox controller on the PC. In
   Sunshine's input settings, set Windows Gamepad Drivers to ViGEmBus. It
   still works but is no longer developed; Sunshine's other choice, the
   Virtual HID Driver, needs a paid licence. Restart Sunshine afterwards.

   ```powershell
   winget install --id ViGEm.ViGEmBus -e
   ```

3. Package the game. Quit the streamed copy first. Run this again whenever the
   TV should get a newer version:

   ```powershell
   powershell -ExecutionPolicy Bypass -File tools\package_stream.ps1
   ```

4. In Sunshine, go to Applications, Add New, and fill in the name, the command
   and the working directory. The script prints the last two. The command is
   `dist\stream\lurelia.exe` with its full path in quotes, then `--stream`.
   The working directory must be the full path of `dist\stream`, because that
   is how the game finds its own library, worlds and saves. Leave the exit
   timeout at 5 seconds or more, so the game has time to save when the stream
   is ended from Moonlight.

## Set up the TV

1. Install Moonlight and pair the controller with the TV.
2. Pick the PC in Moonlight. It shows a PIN; enter it on Sunshine's PIN page.
3. Start with 1080p at 60 fps, which matches the PC's monitors, then start the
   game from Moonlight's list.

Both need to be on the same network. A network cable to the PC, the TV or
both gives a steadier picture than Wi-Fi. If the PC's game sound plays but the
TV is silent, check the output device Windows is using.

## The packaged copy

Sunshine captures whatever is on the screen, so any build can be streamed. The
copy in `dist/stream` is separate because other builds read `library/` and
`worlds/` live and get rebuilt while work goes on. It contains whatever was in
the working tree when it was packaged, committed or not. Git ignores it.
It also takes the git-ignored library entries and `local/worlds/`, which may
hold material that can't be redistributed, so don't share it or release it.
`tools\package_release.ps1` makes the copy to release (GUIDE.md, "Build and run").

Its saves, in `dist/stream/saves`, start as a copy of `saves/` and are separate
from then on. Progress made on the TV does not appear in the main game, or the
other way round. Packaging again keeps them. Sharing one folder with `--save`
risks an older build dropping newer data, or two running copies overwriting
each other.

## What `--stream` does

- Opens borderless fullscreen on the primary monitor, which is the one
  Sunshine captures by default.
- Sets VSYNC to Fast (mailbox): no tearing, and less lag than On. Like
  fullscreen, this does not change the saved settings, and changing either
  in SETTINGS still works for that run.
- Starts with PERFORMANCE STATS off. SETTINGS turns them back on.
- Draws a dot for the crosshair and leaves out the outline on the voxel being
  aimed at.
- Shows only the controller's controls on the help screen (Back), and B
  closes it.
- Brings the window to the front at the start. If something else takes focus
  later, any controller button brings the game back (Windows can refuse).

A panic during play closes the world instead of the game: it saves if it
still can, goes back to the title and says so at the bottom, and the stream
carries on. Every panic's message, file and line go to `crash.log` in the save
folder, `dist/stream/saves/crash.log` for the packaged copy, since the game has
no console under Sunshine. A second panic within 10 s, or one outside a frame,
still ends the game; Sunshine's log then shows exit code 101 and the stream
ends. Moonlight can hang on the last frame after that: Back or Home on the TV
remote gets out, and Settings, Apps, Moonlight, Force stop if it won't.
`LUR_PANIC_AFTER=N` forces a panic N seconds into play, to try the recovery.

With or without `--stream`, the sound moves to the new device when Windows'
default output changes, because Sunshine can switch it after the game starts.

The game reads the first controller it finds, so leave others unplugged from
the PC while streaming. A pad plugged into the PC takes XInput slot 0, ahead
of Sunshine's virtual one, and the game then ignores the TV's controller. In the menus, A picks and B goes back; Start opens the
pause menu, where EXIT GAME saves and quits. Some actions still need a
keyboard.

Clicking both sticks in together is F2, screenshot mode: the world pauses and
the camera comes free. The left stick flies it, A and B raise and lower it, LB
is faster, the right stick looks, the d-pad zooms (up and down) and tilts the
horizon (left and right), and RT takes the shot, which is saved on the PC in
`screenshots/` as F2's are. Start, or both sticks again, goes back to the
game.
