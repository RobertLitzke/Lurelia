"""The Order's great torii where the causeway leaves the islet, written into
jadewater.track between '# TORII: generated' and '# END TORII'."""
import json, math

ROOT = str(__import__('pathlib').Path(__file__).resolve().parents[3])
TRACK = ROOT + '/tools/course/maps/jadewater.track'
LINE = json.load(open(ROOT + '/worlds/jadewater_caves/track.json'))['line']
N = len(LINE)

out = ['# TORII: generated: the great torii the Order set where the causeway leaves',
       '# the islet, square across the road, its posts outside the run-off.']
for S in (834,):
    p = LINE[S]
    a, b = LINE[S - 3], LINE[S + 3]
    dx, dz = b[0] - a[0], b[1] - a[1]
    l = math.hypot(dx, dz)
    ux, uz = dx / l, dz / l          # along
    rx, rz = -uz, ux                 # right
    y0 = p[2]

    def P(across, along):
        return (p[0] + rx * across + ux * along, p[1] + rz * across + uz * along)

    def rect(a0, a1, l0, l1):
        return ' '.join(f'{q[0]:.2f},{q[1]:.2f}' for q in (P(a0, l0), P(a1, l0), P(a1, l1), P(a0, l1)))

    def octa(c_across, r):
        pts = []
        for k in range(8):
            t = math.pi / 8 + k * math.pi / 4
            pts.append(P(c_across + math.cos(t) * r, math.sin(t) * r))
        return ' '.join(f'{q[0]:.2f},{q[1]:.2f}' for q in pts)

    for side in (-12.2, 12.2):
        out.append(f'add prism {y0 - 1.5:.2f} {y0 + 0.6:.2f} {octa(side, 1.1)} mat temple_stone')
        out.append(f'add prism {y0 + 0.6:.2f} {y0 + 11.4:.2f} {octa(side, 0.75)} mat coral_lacquer')
    # the nuki, the tie beam, through the posts
    out.append(f'add prism {y0 + 8.6:.2f} {y0 + 9.4:.2f} {rect(-13.6, 13.6, -0.4, 0.4)} mat coral_lacquer')
    # the shimaki and the kasagi over it, dark, turned up at the ends
    out.append(f'add prism {y0 + 10.6:.2f} {y0 + 11.4:.2f} {rect(-14.4, 14.4, -0.55, 0.55)} mat coral_lacquer')
    out.append(f'add prism {y0 + 11.4:.2f} {y0 + 12.2:.2f} {rect(-15.4, 15.4, -0.75, 0.75)} mat karst_dark')
    for s in (-1, 1):
        out.append(f'add prism {y0 + 12.2:.2f} {y0 + 12.6:.2f} {rect(s * 13.6, s * 15.6, -0.75, 0.75)} mat karst_dark')
    # the gakuzuka strut between the beams, where the name board hangs
    out.append(f'add prism {y0 + 9.4:.2f} {y0 + 10.6:.2f} {rect(-0.5, 0.5, -0.3, 0.3)} mat coral_lacquer')
out.append('# END TORII')
t = open(TRACK).read()
if '# TORII: generated' in t:
    a = t.index('# TORII: generated')
    b = t.index('# END TORII') + len('# END TORII\n')
    t = t[:a] + '\n'.join(out) + '\n' + t[b:]
else:
    t = t.rstrip('\n') + '\n\n' + '\n'.join(out) + '\n'
open(TRACK, 'w', newline='').write(t)
print(len(out) - 3, 'shapes')
