"""A round of kart tuning: headless races with a field of brains, kart specs
and item rules, and a report of who won, in what kart, and what each item
and course effect did.

usage: python tools/kart_brains/tune.py SPEC.json [OUT_DIR]

SPEC is
  {"name": "r1",
   "courses": ["peregrine", "ribstrand"],
   "races": 6,                     # per course, a multiple of 3 x entrants
   "entrants": ["medium", "hard"], # 1 to 3 brain names, two seats or more each
   "brains": {"hard": {...}},      # fields of Brain (race/brain.rs); the
                                   # built-ins need no entry
   "specs": {"kart_heavy": {...}}, # KART_SPECS: laid over library/vehicles
   "rules": {...},                 # KART_RULES: over ItemRules, and "odds"
   "tiers": "NNNNNN",              # or "rotate" for GGNNBB turned round
   "laps": 3}

Seat 0 is the player's kart driven by the autopilot (at the top level, so
it is a Hard rival's equal whatever its brain); seats 1-5 are rivals, slot 0
at the front of the grid. Race r puts kart type (s + r) % 3 in seat s, and
entrant ((s * E) // 6 + r // 3) % E in it, so over 3E races every entrant
drives every kart type from every part of the grid. The races are
close to repeatable, not exact: the same race run twice differs by about
half a second, and two karts close together can swap places.

Items are measured two ways: gain, the metres a use puts on the karts near
it in the 8 s after, and the whole-race fit (`whole_race`), seconds at the
line per pickup, which is the one to trust for the disc, the block and the
ram dash, whose damage lasts the race.

It needs a release build: target/kart/release/lurelia.exe, or KART_EXE.
KART_JOBS races at once (4). Logs, the table and the stats go to OUT_DIR
(default: kart_tune/NAME in the system temp dir).
"""
import json, os, statistics, subprocess, sys, tempfile
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

GAME = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EXE = os.environ.get("KART_EXE", os.path.join(GAME, "target", "kart", "release", "lurelia.exe"))
JOBS = int(os.environ.get("KART_JOBS", "4"))
POINTS = [10, 7, 5, 3, 2, 1]
TYPES = ["kart", "kart_heavy", "kart_quick"]
ITEMS = ["gun", "rocket", "goo", "block", "disc", "boost", "shield", "overdrive", "repair", "well", "ripple", "rail"]
TIER_TURNS = ["GGNNBB", "BBGGNN", "NNBBGG"]


def race(spec, out, job):
    course, r = job
    ent = spec["entrants"]
    e = len(ent)
    seats = [TYPES[(s + r) % 3] for s in range(6)]
    karts = [ent[((s * e) // 6 + r // 3) % e] for s in range(6)]
    tiers = spec.get("tiers", "NNNNNN")
    if tiers == "rotate":
        tiers = TIER_TURNS[r % 3]
    tag = f"{course}_r{r}"
    lineup = os.path.join(out, f"{tag}.json")
    json.dump({"brains": spec.get("brains", {}), "karts": karts, "tiers": tiers}, open(lineup, "w"))
    env = dict(os.environ, KART_BRAINS=lineup, KART_SEATS=",".join(seats))
    for key, var in (("specs", "KART_SPECS"), ("rules", "KART_RULES")):
        if spec.get(key):
            path = os.path.join(out, f"{key}.json")
            env[var] = path
    cmd = [EXE, "--world", course, "--headless", "--ride", "race", "--ride-secs", "480", "--rivals", "5", "--laps", str(spec.get("laps", 3)), "--chase", "--view", "700", "--full-detail", "700"]
    # A race now and then never finishes loading (seen once in 42 on
    # Gannet, which ran fine again): given up on after 5 minutes and run again.
    log = ""
    for _ in range(2):
        try:
            p = subprocess.run(cmd, cwd=GAME, env=env, capture_output=True, text=True, timeout=300)
            log = p.stdout + p.stderr
            if "RESULT" in log:
                break
        except subprocess.TimeoutExpired as e:
            log = "TIMEOUT " + str(e.stdout or "")

    open(os.path.join(out, f"{tag}.log"), "w").write(log)
    rows, stats = [], {}
    for line in log.splitlines():
        if line.startswith("RESULT"):
            _, place, seat, brain, tier, kart, *t = line.split()
            time = 999.0 if t[0] == "dnf" else float(t[0])
            rows.append(dict(place=int(place), seat=int(seat), brain=brain, tier=tier, kart=kart, time=time))
        elif line.startswith("STATS"):
            _, k, js = line.split(" ", 2)
            stats[int(k)] = json.loads(js)
    for row in rows:
        row["stats"] = stats.get(row["seat"], {})
    errs = [l for l in log.splitlines() if "KART_" in l and ":" in l]
    return dict(course=course, race=tag, rows=rows, errs=errs)


def mean(v):
    return statistics.mean(v) if v else 0.0


def solve(a, b):
    """x with a x = b, and the inverse of a, by Gauss-Jordan; a is square."""
    n = len(a)
    m = [list(row) + [b[i]] + [float(i == j) for j in range(n)] for i, row in enumerate(a)]
    for c in range(n):
        p = max(range(c, n), key=lambda r: abs(m[r][c]))
        m[c], m[p] = m[p], m[c]
        if abs(m[c][c]) < 1e-12:
            return None, None
        d = m[c][c]
        m[c] = [v / d for v in m[c]]
        for r in range(n):
            if r != c and m[r][c] != 0.0:
                f = m[r][c]
                m[r] = [v - f * w for v, w in zip(m[r], m[c])]
    return [row[n] for row in m], [row[n + 1:] for row in m]


def whole_race(rows):
    """Seconds each pickup (and each dash tried) is worth over a whole race.

    The gain measure looks 8 s past a use, so an item whose harm lasts the
    race (the disc and block wear a hull down to the line) scores low there.
    This fits every finisher's time against how many of each item it picked
    up and how many dashes it tried, with its brain, kart type and grid slot
    as controls, by least squares with a little ridge so an item nobody
    picked stays at 0. Times and counts are both taken from their race's
    mean first (a fixed effect per race), so one course being longer than
    another, or a kart's own pickups moving the field it is measured
    against, does not leak into the answer. Negative is faster.
    Returns {name: (seconds, standard error, n)} and the karts used.
    """
    by_race = defaultdict(list)
    for r in rows:
        if r["time"] < 999:
            by_race[r["race"]].append(r)
    names = [f"item {i}" for i in ITEMS] + [f"dash {w}" for w in ("ram", "lunge", "dodge")]
    brains = sorted({r["brain"] for r in rows})[1:]
    karts = TYPES[1:]
    xs, ys = [], []
    picks = [0.0] * len(names)
    for rs in by_race.values():
        if len(rs) < 3:
            continue
        start = len(xs)
        for r in rs:
            st = r["stats"]
            x = [float(v) for v in (st.get("picked", []) + [0] * 12)[:12]] + [float(v) for v in (st.get("dash_tries", []) + [0] * 3)[:3]]
            picks = [p + v for p, v in zip(picks, x)]
            x += [float(r["brain"] == b) for b in brains] + [float(r["kart"] == k) for k in karts]
            x += [float(r["seat"])]
            xs.append(x)
            ys.append(r["time"])
        here = range(start, len(xs))
        my = mean([ys[i] for i in here])
        mx = [mean([xs[i][j] for i in here]) for j in range(len(xs[start]))]
        for i in here:
            ys[i] -= my
            xs[i] = [v - m for v, m in zip(xs[i], mx)]
    k = len(names) + len(brains) + len(karts) + 1
    if len(xs) <= k:
        return {}, len(xs)
    ata = [[sum(x[i] * x[j] for x in xs) + (0.5 if i == j and i < len(names) else 0.0) for j in range(k)] for i in range(k)]
    aty = [sum(x[i] * y for x, y in zip(xs, ys)) for i in range(k)]
    beta, inv = solve(ata, aty)
    if beta is None:
        return {}, len(xs)
    resid = [y - sum(b * v for b, v in zip(beta, x)) for x, y in zip(xs, ys)]
    var = sum(e * e for e in resid) / max(1, len(xs) - k)
    out = {}
    for i, name in enumerate(names):
        if picks[i] > 0:
            out[name] = (beta[i], (var * max(inv[i][i], 0.0)) ** 0.5, picks[i])
    return out, len(xs)


def report(spec, races):
    out = []
    say = out.append
    n_races = len(races)
    bad = [rc["race"] for rc in races if len(rc["rows"]) != 6]
    if bad:
        say(f"races without 6 results: {bad}")
    for rc in races:
        for e in rc["errs"][:3]:
            say(f"{rc['race']}: {e}")
    rows = [row for rc in races for row in rc["rows"]]

    def table(key, title):
        g = defaultdict(list)
        for row in rows:
            g[row[key]].append(row)
        say(f"\n{title} | points | mean place | mean time | wins | dnf")
        for k, rs in sorted(g.items(), key=lambda kv: -sum(POINTS[r["place"] - 1] for r in kv[1])):
            say(f"{k} | {sum(POINTS[r['place'] - 1] for r in rs)} | {mean([r['place'] for r in rs]):.2f} | {mean([r['time'] for r in rs if r['time'] < 999]):.1f} | {sum(r['place'] == 1 for r in rs)} | {sum(r['time'] >= 999 for r in rs)}")

    table("brain", "brain")
    table("kart", "kart")
    # The autopilot (seat 0) against the rivals: its place.
    auto = [r for r in rows if r["seat"] == 0]
    say(f"\nautopilot: mean place {mean([r['place'] for r in auto]):.2f}, wins {sum(r['place'] == 1 for r in auto)} of {len(auto)}")
    # Kart wins by course.
    by_course = defaultdict(lambda: defaultdict(int))
    for rc in races:
        for r in rc["rows"]:
            if r["place"] == 1:
                by_course[rc["course"]][r["kart"]] += 1
    say("\nwins by course: " + "; ".join(f"{c} " + ",".join(f"{k.replace('kart_', '')}{n}" for k, n in sorted(v.items())) for c, v in by_course.items()))

    # Items: per race, summed over karts.
    tot = defaultdict(lambda: [0.0] * 15)
    for rc in races:
        for r in rc["rows"]:
            r["race"] = rc["race"]
    for r in rows:
        st = r["stats"]
        for f in ("picked", "used", "hits", "spins", "dmg", "slow", "gain", "gain_n"):
            for i, x in enumerate(st.get(f, [])):
                tot[f][i] += x
    # gain: metres it put on the karts within 60 m in the 8 s after a use
    # (a gun's burst counts once), the one measure every item shares.
    say("\nitem | picked | used | hits | spins | hull | slow m/s | per pickup: hits spins hull slow | gain m/use (n)")
    for i, name in enumerate(ITEMS):
        p = tot["picked"][i]
        if p == 0 and tot["used"][i] == 0 and tot["gain_n"][i] == 0:
            continue
        pp = max(p, 1)
        say(f"{name} | {p:.0f} | {tot['used'][i]:.0f} | {tot['hits'][i]:.0f} | {tot['spins'][i]:.0f} | {tot['dmg'][i]:.0f} | {tot['slow'][i]:.1f} | {tot['hits'][i] / pp:.2f} {tot['spins'][i] / pp:.2f} {tot['dmg'][i] / pp:.1f} {tot['slow'][i] / pp:.2f} | {tot['gain'][i] / max(1, tot['gain_n'][i]):+.1f} ({tot['gain_n'][i]:.0f})")
    # The ram dash, by what it was for: tries, landed (rams only count
    # those), and gain the same way as the items'.
    tries = [sum(r["stats"].get("dash_tries", [0, 0, 0])[i] for r in rows) for i in range(3)]
    landed = sum(r["stats"].get("dashes", 0) for r in rows)
    say("dash | tries | gain m/use (n): " + "; ".join(f"{w} {tries[i]} {tot['gain'][12 + i] / max(1, tot['gain_n'][12 + i]):+.1f} ({tot['gain_n'][12 + i]:.0f})" for i, w in enumerate(("ram", "lunge", "dodge"))) + f"; landed on a kart {landed}")
    # The same over the whole race: what a pickup or a dash is worth in
    # seconds at the line, and the hull and wrecks each kart dealt and took.
    fit, n_fit = whole_race(rows)
    if fit:
        say(f"\nwhole race, s at the line per pickup or dash tried (- is faster, +- one standard error; {n_fit} finishers, controls brain, kart, slot): "
            + "; ".join(f"{name.split(' ', 1)[1]} {b:+.2f} +-{e:.2f} ({n:.0f})" for name, (b, e, n) in fit.items()))
    karts_n = max(1, len(rows))
    say(f"hull dealt per kart {sum(sum(r['stats'].get('dmg', [])) for r in rows) / karts_n:.0f}, dash hull {mean([r['stats'].get('dash_dmg', 0) for r in rows]):.0f}; "
        f"wrecks per kart {mean([r['stats'].get('wrecks', 0) for r in rows]):.2f}, wrecked {mean([r['stats'].get('wrecked', 0) for r in rows]):.2f}, mends {mean([r['stats'].get('mends', 0) for r in rows]):.2f}")
    # Pickups that never got used.
    unused = [f"{ITEMS[i]} {tot['picked'][i] - (tot['used'][i] if ITEMS[i] not in ('gun', 'block', 'disc') else 0):.0f}" for i in range(12) if ITEMS[i] not in ("gun", "block", "disc", "repair")]
    say("picked less used (one-use items): " + ", ".join(unused))

    # Course effects, per kart per race, by brain.
    g = defaultdict(list)
    for r in rows:
        g[r["brain"]].append(r["stats"])
    say("\nbrain | pads | drifts | tiers/drift | draft s | rail s | off s | put back | taken | spun | turned | dashes | rams | dash r/l/d")
    for b, sts in g.items():
        f = lambda key: mean([s.get(key, 0) for s in sts])
        tiers = sum(s.get("drift_tiers", 0) for s in sts) / max(1, sum(s.get("drifts", 0) for s in sts))
        say(f"{b} | {f('pads'):.1f} | {f('drifts'):.1f} | {tiers:.2f} | {f('draft_s'):.1f} | {f('rail_s'):.1f} | {f('off_s'):.1f} | {f('put_back'):.2f} | {f('taken'):.1f} | {f('spun'):.2f} | {f('turned'):.2f} | {f('dashes'):.1f} | {f('rams'):.2f} | " + "/".join(f"{mean([s.get('dash_tries', [0, 0, 0])[i] for s in sts]):.1f}" for i in range(3)))

    # Where karts ran wide and stalled, by course and spot (50 m bins).
    for what in ("wide", "stalls"):
        spots = defaultdict(list)
        for rc in races:
            for r in rc["rows"]:
                for ev in r["stats"].get(what, []):
                    spots[(rc["course"], int(ev[0] // 50) * 50)].append(ev[1])
        if spots:
            worst = sorted(spots.items(), key=lambda kv: -sum(kv[1]))[:12]
            say(f"\n{what} (course @m: count, seconds): " + "; ".join(f"{c}@{s}: {len(v)}, {sum(v):.0f}s" for (c, s), v in worst))
    # Where karts were put back on the road, and why.
    backs = defaultdict(int)
    for rc in races:
        for r in rc["rows"]:
            for s_, why in r["stats"].get("backs", []):
                backs[(rc["course"], int(s_ // 50) * 50, why)] += 1
    if backs:
        worst = sorted(backs.items(), key=lambda kv: -kv[1])[:12]
        say("\nput back (course @m why: count): " + "; ".join(f"{c}@{s_} {w}: {n}" for (c, s_, w), n in worst))
    return "\n".join(out)


def main():
    spec = json.load(open(sys.argv[1]))
    name = spec.get("name", "round")
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(tempfile.gettempdir(), "kart_tune", name)
    os.makedirs(out, exist_ok=True)
    for key in ("specs", "rules"):
        if spec.get(key):
            json.dump(spec[key], open(os.path.join(out, f"{key}.json"), "w"))
    n = spec.get("races", 3 * len(spec["entrants"]))
    jobs = [(c, r) for c in spec["courses"] for r in range(n)]
    with ThreadPoolExecutor(JOBS) as ex:
        races = list(ex.map(lambda j: race(spec, out, j), jobs))
    text = report(spec, races)
    print(text)
    open(os.path.join(out, "report.txt"), "w").write(text)
    json.dump(dict(spec=spec, races=races), open(os.path.join(out, "races.json"), "w"), indent=1)


if __name__ == "__main__":
    main()
