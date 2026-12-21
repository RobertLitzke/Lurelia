"""Write the licences of everything compiled into the game or shipped with it.

    python -I tools/third_party_notices.py OUT.txt

Reads the crates the Windows build links (`cargo metadata`, normal
dependencies only) and copies the licence files out of each crate's source,
then the fonts' licences from library/fonts. A crate that ships no licence
file is listed with the licence it declares and where its source is.
"""

import glob
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGET = "x86_64-pc-windows-gnu"
NAMES = ("licen", "copying", "notice", "unlicense")


def crates():
    meta = json.loads(subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", TARGET],
        cwd=ROOT, check=True, capture_output=True, encoding="utf-8").stdout)
    packages = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    todo, seen = [meta["resolve"]["root"]], set()
    while todo:
        k = todo.pop()
        if k in seen:
            continue
        seen.add(k)
        for d in nodes[k]["deps"]:
            if any(e["kind"] is None for e in d["dep_kinds"]):
                todo.append(d["pkg"])
    return sorted((packages[k] for k in seen if packages[k]["source"]), key=lambda p: (p["name"], p["version"]))


def texts(folder):
    out = []
    for f in sorted(os.listdir(folder)):
        path = os.path.join(folder, f)
        if f.lower().startswith(NAMES) and os.path.isfile(path):
            out.append(open(path, encoding="utf-8", errors="replace").read().strip())
    return out


def main():
    shared, listing, bare = {}, [], []
    found = crates()
    for p in found:
        label = f"{p['name']} {p['version']}"
        listing.append(f"  {label}: {p['license'] or 'see its licence file'}")
        got = texts(os.path.dirname(p["manifest_path"]))
        if not got:
            bare.append(f"  {label}: {p['license']}, by {', '.join(p['authors']) or 'its authors'}, {p['repository'] or 'crates.io'}")
        for t in got:
            shared.setdefault("\n".join(line.rstrip() for line in t.splitlines()), []).append(label)
    rule = "\n" + "=" * 78 + "\n"
    parts = ["Lurelia is made with the work of others, listed here with their licences.\n\n"
             "Rust crates, and the Rust standard library (MIT OR Apache-2.0,\nhttps://github.com/rust-lang/rust):\n\n" + "\n".join(listing)]
    if bare:
        parts.append("These crates ship no licence file of their own; each is under the licence it\ndeclares:\n\n" + "\n".join(bare))
    parts += [f"{', '.join(who)}\n\n{t}" for t, who in sorted(shared.items(), key=lambda x: x[1])]
    fonts = sorted(glob.glob(os.path.join(ROOT, "library", "fonts", "OFL-*.txt")) + glob.glob(os.path.join(ROOT, "library", "fonts", "LICENSE-*.txt")))
    for f in fonts:
        name = os.path.basename(f)[:-4].split("-", 1)[1]
        parts.append(f"Font: {name}\n\n{open(f, encoding='utf-8', errors='replace').read().strip()}")
    with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as o:
        o.write(rule.join(parts) + "\n")
    print(f"{len(found)} crates ({len(bare)} without a licence file), {len(fonts)} fonts -> {sys.argv[1]}")


if __name__ == "__main__":
    main()
