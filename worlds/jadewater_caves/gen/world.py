"""Write worlds/jadewater_caves/chronicle.json from the built track."""
import json, math, sys
import numpy as np

ROOT = str(__import__('pathlib').Path(__file__).resolve().parents[3])
W = ROOT + '/worlds/jadewater_caves'
T = json.load(open(W + '/track.json'))
LINE = T['line']
N = len(LINE)
SIZE = 768
G = np.fromfile(W + '/ground.bin', dtype='<f4').reshape(SIZE, SIZE)
SEA = 12.0


def ground(x, z):
    return float(G[int(min(max(z, 0), SIZE - 1)), int(min(max(x, 0), SIZE - 1))])


def at(s):
    k = int(round(s)) % N
    a, b = LINE[(k - 1) % N], LINE[(k + 1) % N]
    dx, dz = b[0] - a[0], b[1] - a[1]
    l = math.hypot(dx, dz) or 1
    return LINE[k], (dx / l, dz / l)


def beside(s, right):
    p, (dx, dz) = at(s)
    return [round(p[0] - dz * right, 1), round(p[1] + dx * right, 1)]


def road_y(s):
    return at(s)[0][2]


def clear(x, z):
    return min(math.hypot(p[0] - x, p[1] - z) - p[4] / 2 - 1 - p[6] for p in LINE)


def mindist(x, z):
    best = 1e9
    for p in LINE[::2]:
        d = math.hypot(p[0] - x, p[1] - z) - p[4] / 2
        best = min(best, d)
    return best


ev = []
Y = -900000


def E(**kw):
    ev.append(kw)
    return kw


E(year=-1000000, event='heightmap', file='ground.bin',
  cause='the land the track is laid over, fitted to the road by tools/course/track_file.py')
E(year=-999999, event='terrain', mode='add', base=0, hills=0.8, ridges=0, rough=0.6, vary=0.4, warp=30,
  cause='limestone country never weathers quite level')

# Regions for the biomes.
E(year=-600000, event='region', name='gorges', along={'from': 150, 'to': 425, 'left': [9, 120]},
  cause='the bamboo holloway: a joint in the limestone the rain opened, full of golden bamboo')
E(year=-600000, event='region', name='gorges', along={'from': 150, 'to': 425, 'right': [9, 120]},
  cause='the bamboo holloway: a joint in the limestone the rain opened, full of golden bamboo')
E(year=-600000, event='region', name='reef_flat', along={'from': 620, 'to': 712, 'left': [15, 80]},
  cause='the reef flat each side of the tide flat, coral heads in water a stride deep')
E(year=-600000, event='region', name='reef_flat', along={'from': 620, 'to': 712, 'right': [15, 80]},
  cause='the reef flat each side of the tide flat, coral heads in water a stride deep')
E(year=-600000, event='region', name='motu', at=beside(716, 0), radius=16,
  cause='Tern Islet: a hump of lime sand and coral rubble with palms on it')
E(year=-600000, event='region', name='motu', at=beside(800, 0), radius=22,
  cause='the causeway islet, where the Order landed their stone')

# The cenote at the neck.
CEN = []
for name, s, side, r, depth in [('the_lantern_eye', 482, 24, 15, 22), ('the_little_eye', 482, -21, 10, 16)]:
    c = beside(s, side)
    g = ground(*c)
    hill = 1.5
    level = g + hill - 7
    CEN.append((name, c, r, level))
    E(year=-500000, event='cenote', name=name, at=c, radius=r, hill=hill, hill_radius=r + 12, below_rim=7,
      depth=depth, bell=5, bed='white_sand', poi=name.replace('_', ' ').replace('the ', 'The ', 1).title().replace('The ', 'the ', 0),
      cause=('a cave roof under the shore hills that fell in; the sea came up into it from below. A narrow sill of rock '
             'is all that parts it from its smaller twin, and the shore road crosses the sill') if r > 10 else
            'the smaller twin of the Lantern Eye, across the sill from it')
    E(year=-490000, event='region', name='cenotes', at=c, radius=r + 3,
      cause='the rim of the cenote, where the film has spread over the ground and glows')
    ring = [[round(c[0] + math.cos(a) * (r + 1.2), 1), round(c[1] + math.sin(a) * (r + 1.2), 1)]
            for a in np.linspace(0, 2 * math.pi, 17)]
    E(year=-400000, event='passage', path=ring, height=round(level + 1.3, 1), radius=2.4, lining='lantern_film',
      cause="the overhang round the cenote, undercut at the waterline and lit by the film")
    E(year=-400000, event='lamp', at=c, level=round(level + 0.6, 1),
      points=[[round(math.cos(a) * (r - 1.5), 1), round(math.sin(a) * (r - 1.5), 1), 0] for a in np.linspace(0, 2 * math.pi, 5)[:-1]] + [[0, 0, -3]],
      colour=[90, 225, 205], strength=1.5, reach=14, cause="the film's light on the cenote's water")

# Towers.
TOWERS = []


def tower(at_, r, cause, top=None, height=None, check=True, **kw):
    x, z = at_
    if check:
        d = mindist(x, z)
        if d < r * 1.25 + 9:
            print('TOO CLOSE', cause[:40], at_, r, round(d, 1), file=sys.stderr)
    e = dict(year=-800000, event='tower', at=[round(x, 1), round(z, 1)], radius=r)
    if top is not None:
        e['top'] = top
    else:
        e['height'] = height
    e.update(kw)
    if not check or len(TOWERS) % 2:
        e.pop('ledge_vine', None)
    e['cause'] = cause
    TOWERS.append(e)
    return e


ledge = {'ledge_plants': ['karst_pine', 'cliff_banyan', 'small_fig', 'fern'], 'ledge_vine': 'karst_vine', 'crown_plants': ['karst_pine', 'banyan', 'small_fig'], 'crown_count': 4}
# The three towers the causeway goes through.
LIN = beside(899, 0)
tower(LIN, 20, 'Lin, the first of the causeway towers: the Order widened a water passage through it to carry the causeway',
      top=70, bulge=0.15, flute=0.07, taper=0.3, crown='dome', apron='white_sand', ledges=14, check=False, poi='Lin', **ledge)
SHU = beside(973, 0)
tower(SHU, 18, 'Shu, the second causeway tower, holed through by the causeway the same way',
      top=60, bulge=0.15, flute=0.07, taper=0.3, crown='knobs', apron='white_sand', ledges=14, check=False, poi='Shu', **ledge)
TEMPLE = [466, 583]
tower(TEMPLE, 22, 'the Lantern Rock: the last tower of the causeway, its top levelled by the Order for their temple',
      top=56, bulge=0.2, flute=0.05, taper=0.06, crown='flat', apron='white_sand', ledges=6, biome='jungle_temple',
      check=False, poi='the Lantern Rock', **dict(ledge, crown_count=0))
tower([418, 574], 13, "the Lantern Rock's western fin, which the Order cut their gate through", top=44, bulge=0.2,
      flute=0.05, taper=0.1, crown='flat', stretch=[90, 1.9], check=False, ledges=4, **ledge)

near = 'a tower of the shore, cut from the plateau along its joints by the rain'
for s, side, r, h in [(170, -34, 10, 38), (232, -31, 9, 46), (292, -36, 12, 52), (362, -33, 9, 40),
                      (200, 32, 10, 44), (262, 29, 8, 34), (330, 34, 11, 50), (398, 31, 9, 36),
                      (24, -44, 11, 50), (62, -35, 14, 62), (112, -29, 10, 44),
                      (425, -30, 9, 36), (520, -38, 11, 48), (565, 30, 9, 30), (586, -31, 10, 40),
                      (1340, -30, 10, 44), (1420, -33, 12, 54), (1495, -30, 9, 38), (1560, -36, 13, 60), (1268, -34, 9, 40)]:
    tower(beside(s, side), r, near, height=h, bulge=0.22, flute=0.1, ledges=16, **ledge)
# Needles close to the road where it comes out of the bamboo to the cenote.
for s, side, r, h in [(408, -26, 6, 26), (446, 27, 7, 30), (458, -26, 6, 24), (548, -26, 6, 22), (585, 27, 6, 20)]:
    tower(beside(s, side), r, 'a needle of the limestone, the last of a tower the rain has nearly finished',
          height=h, crown='point', taper=0.45, bulge=0.15, flute=0.06, lean=2.5, ledges=16, **ledge)
# Second rank, behind the first.
for s, side, r, h in [(40, -72, 22, 80), (128, -78, 20, 70), (250, -80, 20, 75), (330, 78, 18, 66), (470, -70, 18, 70),
                      (1380, -75, 20, 72), (1530, -80, 22, 84)]:
    tower(beside(s, side), r, 'a bigger block of the plateau behind the shore towers', height=h, bulge=0.22,
          flute=0.08, ledges=16, **ledge)
# In the lagoon, near the tide flat and the causeway.
lag = 'a tower standing in the lagoon on a floor of white lime sand'
for s, side, r, top in [(30, 62, 10, 52), (100, 86, 12, 64), (650, -44, 9, 50), (676, 40, 8, 44), (716, -25, 6, 30),
                        (800, 28, 8, 40), (860, -32, 9, 54), (940, 31, 10, 60), (1010, -29, 9, 50), (1050, 32, 8, 56)]:
    tower(beside(s, side), r, lag, top=top, bulge=0.22, flute=0.08, crown='any', apron='white_sand', ledges=14, **ledge)
for at_, r, top in [([360, 350], 12, 62), ([418, 428], 14, 72), ([330, 480], 11, 55), ([392, 520], 9, 46),
                    ([470, 382], 10, 52), ([300, 400], 8, 40)]:
    tower(at_, r, lag, top=top, bulge=0.22, flute=0.08, apron='white_sand', ledges=14, **ledge)
# The skyline: the big towers round the edge of the bay.
for at_, r, top in [([60, 60], 30, 112), ([300, 40], 26, 100), ([520, 60], 24, 96), ([700, 110], 28, 106),
                    ([722, 300], 22, 92), ([722, 520], 26, 100), ([660, 700], 24, 94), ([400, 735], 26, 96),
                    ([140, 728], 28, 104), ([40, 400], 25, 100), ([40, 600], 22, 90), ([620, 250], 14, 70),
                    ([606, 612], 13, 64), ([646, 566], 12, 58), ([618, 716], 16, 76), ([706, 640], 20, 88),
                    ([690, 430], 16, 72), ([650, 490], 11, 56), ([590, 560], 9, 48), ([660, 360], 12, 62)]:
    tower(at_, r, 'one of the big towers round the bay', top=top, bulge=0.22, flute=0.1, ledges=16, **ledge)
ev.extend(TOWERS)

# Glowing passages through the causeway towers at other heights: windows of cyan light on their faces.
for c, h, a in [(LIN, 34, 30), (LIN, 47, 110), (SHU, 33, 160), (TEMPLE, 38, 20)]:
    ang = math.radians(a)
    L = 40
    E(year=-300000, event='passage', path=[[round(c[0] - math.cos(ang) * L / 2, 1), round(c[1] - math.sin(ang) * L / 2, 1)],
                                            [round(c[0] + math.cos(ang) * L / 2, 1), round(c[1] + math.sin(ang) * L / 2, 1)]],
      height=h, radius=2.2, lining='lantern_film', shafts=1,
      cause='a water passage through the tower from when the sea stood higher, its ceiling thick with the film')

# The bores' own light: the film over the road, and its glow on the water under the deck.
for s0, s1 in [(882, 916), (958, 988), (1085, 1104)]:
    mid = (s0 + s1) / 2
    p = beside(mid, 0)
    pts = []
    for s in np.arange(s0 - 6, s1 + 7, 6):
        q = beside(s, 0)
        pts.append([round(q[0] - p[0], 1), round(q[1] - p[1], 1), 5.0])
    E(year=-300, event='lamp', at=p, level=round(road_y(mid), 1), points=pts, colour=[90, 225, 205], strength=1.6,
      reach=13, cause="the film on the bore's roof")
for s in (880, 920, 955, 992, 1075):
    for side in (-9, 9):
        q = beside(s, side)
        E(year=-300, event='lamp', at=q, level=SEA + 0.4, points=[[0, 0, 0]], colour=[90, 225, 205], strength=1.2, reach=11,
          after_dark=True, cause="the bore's light falling on the shallows under the causeway")

# The temple on the Lantern Rock.
E(year=-400, event='place', structure='temple_hall', at=[474, 589], bearing=270, height=56, age=120,
  cause='the hall of the Order on the top of the Lantern Rock, at the end of the causeway', poi='the Lantern Hall')
E(year=-400, event='place', structure='pagoda', at=[456, 573], bearing=180, height=56, age=120,
  cause='the pagoda by the hall, seen from the whole bay')
E(year=-400, event='place', structure='bell_house', at=[456, 601], bearing=90, height=56, age=120,
  cause="the bell the Order rang for boats on the lagoon")
for s in (1104, 1112, 1120, 1128, 1136, 1144):
    for side in (-13, 13):
        if clear(*beside(s, side)) < 1.4:
            continue
        E(year=-390, event='place', structure='stone_lantern', at=beside(s, side), age=150,
          cause='the stone lanterns of the terrace under the gate; the film has grown into their fire boxes')
for s in (814, 822):
    for side in (-12.5, 12.5):
        if clear(*beside(s, side)) < 1.5:
            continue
        E(year=-390, event='place', structure='stone_lantern', at=beside(s, side), age=150,
          cause='lanterns where the causeway leaves the islet')
for s in range(1104, 1146, 4):
    q = beside(s, 15)
    if clear(*q) > 2:
        E(year=-380, event='place', structure='jizo_statue', at=q, age=150,
          cause='a row of the little stone figures along the terrace edge, red bibs faded to pink')
E(year=-390, event='place', structure='torii', at=[434.5, 589], bearing=90, age=120,
  cause='the small gate at the foot of the steps up to the hall')
E(year=-380, event='flags', lines=[{'from': beside(s, -11.5), 'from_up': 8.5, 'to': beside(s, 11.5), 'to_up': 8.5} for s in (1106, 1116, 1126, 1136)]
  + [{'from': [441, 589], 'from_up': 6, 'to': [452, 590], 'to_up': 26}],
  cause='prayer flags strung across the terrace from the lantern posts and up the steps to the hall')
E(year=-380, event='flags', link=['stone_lantern'], near=beside(1124, 0), radius=40, within=16, per=2, below=0.3,
  cause='prayer flags strung lantern to lantern along the terrace, renewed by nobody for a hundred and twenty years')
E(year=-380, event='flags', link=['stone_lantern'], near=beside(824, 0), radius=20, within=16, per=2, below=0.3,
  cause='prayer flags on the lanterns at the causeway foot')

# Areas the HUD names.
for name, a, b in [('The Shore Road', 1500, 150), ('The Bamboo Holloway', 150, 420), ('The Lantern Eye', 420, 540),
                   ('Tern Flat', 610, 760), ("The Pilgrims' Causeway", 760, 1080), ('The Lantern Rock', 1080, 1300)]:
    E(year=0, event='area', name=name, kind='stretch', along={'from': a, 'to': b, 'left': [-30, 30]},
      cause='the name the Order gave this stretch of the pilgrim way')

json.dump({'events': ev}, open(W + '/chronicle.json', 'w', newline='\n'), indent=1)
print(len(ev), 'events;', len(TOWERS), 'towers;', 'cenotes', [(c[0], c[1], round(c[3], 1)) for c in CEN])
