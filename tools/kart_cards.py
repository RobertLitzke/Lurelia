"""Draw the kart screens' card pictures into library/kart_cards/.

Each driver close up in the plain kart (driver_<build>.png), and each kart
with each driver in it (kart_<kart>_<build>.png), shot from a headless time
trial on a sunny course with the showcase camera (--kart-look, headless.rs).
The menus read them through the thumbnail sheet (thumbs.rs), which shrinks
them to 384x216, and the driver cards show the middle of theirs, so keep the
driver in the middle of the frame.

Run it from the repo root after changing a driver's or a kart's model:

    python tools/kart_cards.py [--exe target/release/lurelia.exe] [--only bot_racer]
    python tools/kart_cards.py --shrink-only    (shrink what is there)

The drivers are the `driver` list of library/bot_roles.json and the karts
match launch.rs `KARTS`; racemenu.rs has a test that every picture is there.
"""

import argparse
import json
import os
import subprocess
import sys

ROLES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "library", "bot_roles.json")
with open(ROLES, encoding="utf-8") as f:
    DRIVERS = [d["build"] for d in json.load(f)["driver"]]
KARTS = ["kart", "kart_heavy", "kart_quick"]

WORLD = "peregrine"
# Degrees round from the kart's front, metres out, metres up from the point
# aimed at, and how far over the kart that point is.
DRIVER_LOOK = "38,1.5,0.25,0.95"
KART_LOOK = "40,3.2,1.1,0.3"
SIZE = "768x432"


def shoot(exe, driver, kart, look, out):
    cmd = [
        exe, "--headless", "--kart-look", look, "--world", WORLD, "--mode", "time_trial",
        "--driver", driver, "--kart", kart,
        "--hour", "10", "--weather", "sun",
        "--ride", "race", "--ride-secs", "0.3", "--chase",
        "--no-hud", "--size", SIZE, "--screenshot", out,
    ]
    r = subprocess.run(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    if r.returncode != 0 or not os.path.isfile(out):
        sys.exit(f"{out}: failed\n{r.stderr[-2000:]}")
    shrink(out)
    print(out)


def shrink(path):
    """Down to the thumbnail cell's size (hud.rs THUMB_W x THUMB_H), which is
    all the menus show, so the files stay small. Shot larger first for the
    smoother edges. Left as shot without Pillow."""
    try:
        from PIL import Image
    except ImportError:
        return
    with Image.open(path) as im:
        small = im.convert("RGB").resize((384, 216), Image.LANCZOS)
    small.save(path, optimize=True)


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--exe", default=os.path.join("target", "release", "lurelia.exe"))
    ap.add_argument("--only", help="one driver build")
    ap.add_argument("--shrink-only", action="store_true", help="only shrink the pictures already drawn")
    a = ap.parse_args()
    a.exe = os.path.abspath(a.exe)
    out_dir = os.path.join("library", "kart_cards")
    os.makedirs(out_dir, exist_ok=True)
    if a.shrink_only:
        for f in sorted(os.listdir(out_dir)):
            if f.endswith(".png"):
                shrink(os.path.join(out_dir, f))
        return
    for d in DRIVERS:
        if a.only and d != a.only:
            continue
        shoot(a.exe, d, "kart", DRIVER_LOOK, os.path.join(out_dir, f"driver_{d}.png"))
        for k in KARTS:
            shoot(a.exe, d, k, KART_LOOK, os.path.join(out_dir, f"kart_{k}_{d}.png"))


if __name__ == "__main__":
    main()
