"""Buildings, landmarks and props. Fronts face -Y."""
import math
from .kit import Model, mix
from .people import panpipes, trident, spear, shield, GOLD, CYAN, EMBER, MAGENTA, INK

WOOD = ("#5A2430", "#B0583A")
MARBLE = ("#B8A0D0", "#FFF6EC")
STONE = ("#6A5A8A", "#C8B0C8")


def tile_roof(m, w, d, z, h, over=.5, c=("#D0341E", "#FF7A2E"), rows=7):
    """Low gabled roof, ridge along Y, laid tile by tile."""
    run, drop, y = w/2 + over, h/(w/2), d/2 + over
    n = max(5, int(2*y/.46))
    step = 2*y/n
    for s in (-1, 1):
        a, b, za, zb = run, 0, z+h-drop*run, z+h
        v = [(s*q, t, u+k) for k in (0, .1) for q, t, u in ((a, -y, za), (a, y, za), (b, y, zb), (b, -y, zb))]
        m.add(v, [(0, 1, 2, 3), (7, 6, 5, 4), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0)], mix(c[0], INK, .45))
        for i in range(rows):
            x0, x1 = run*(1-i/rows)+.09, run*(1-(i+1)/rows)
            z0, z1 = z+h-drop*x0+.15, z+h-drop*x1+.1
            for j in range(n):
                y0 = -y+step*j
                y1, ym, hump = y0+step, y0+step/2, step*.34
                lift = m.rng.uniform(0, .02)
                v = [(s*x0, y0, z0), (s*x0, ym, z0+hump+lift), (s*x0, y1, z0), (s*x1, y0, z1), (s*x1, ym, z1+hump), (s*x1, y1, z1), (s*x0, ym, z0-.05)]
                m.add(v, [(0, 1, 4, 3), (1, 2, 5, 4), (0, 6, 1), (6, 2, 1)] if s < 0 else [(3, 4, 1, 0), (4, 5, 2, 1), (1, 6, 0), (1, 2, 6)],
                      mix(c[0], c[1], m.rng.betavariate(1.6, 1.2)), vary=.05, closed=False)
    k = max(4, int(2*y/.6))
    for j in range(k):
        q = -y+2*y*j/k
        m.tube((0, q, z+h+.16), (0, q+2*y/k+.05, z+h+.19), .15, .13, mix(c[0], c[1], m.rng.random()), sides=7)


def plaster(m, x0, x1, y, z0, z1, n, c=("#9A7A9A", "#E8CDB8")):
    """Bare stones showing through a wall that faces -Y."""
    for _ in range(n):
        w, h = m.rng.uniform(.22, .42), m.rng.uniform(.13, .22)
        m.box((m.rng.uniform(x0, x1), y, m.rng.uniform(z0, z1)), (w, .07, h), *c, vary=.12)


def climber(m, pts, spread=.35, flower=("#C01A6A", "#FF8AC0"), n=70):
    """Bougainvillea along a path of points."""
    for a, b in zip(pts, pts[1:]):
        m.tube(a, b, .035, .03, *WOOD, sides=5)
    for k in range(n):
        i = m.rng.randrange(len(pts)-1)
        t = m.rng.random()
        p = tuple(pts[i][j]+(pts[i+1][j]-pts[i][j])*t+m.rng.uniform(-spread, spread)*(.3 if j == 1 else 1) for j in range(3))
        a = m.rng.uniform(0, 6.3)
        e = (p[0]+.17*math.cos(a), p[1]-.12, p[2]+.17*math.sin(a))
        if k % 5 < 3:
            m.leaf(p, e, .13, *flower, lift=.1)
        else:
            m.leaf(p, e, .13, "#1F8A4A", "#A8E05A", lift=.1)


def pot(m, x, y, z=0, r=.22, flower=("#E0203A", "#FF8A5A")):
    m.loft([((x, y, z), r*.65, r*.65), ((x, y, z+r*1.3), r, r), ((x, y, z+r*1.35), r*1.15, r*1.15), ((x, y, z+r*1.6), r*1.15, r*1.15)], 9, "#A8402A", "#FFA05A")
    for k in range(16):
        a, u = k*2.4, r*(.3+.05*k)
        q = (x+u*math.cos(a), y+u*math.sin(a), z+r*(3.2-.09*k))
        m.leaf((x, y, z+r*1.5), q, r*.45, "#1F7A3E", "#8AD04A", lift=.2)
        if k % 2:
            m.ball(q, r*.24, *flower, sides=7)


def window(m, x, y, z, w=.9, h=1.1, shut="#0E6E86", lit="#FFAE34"):
    m.box((x, y-.02, z), (w+.18, .12, h+.18), "#4A1E3A")
    for s in (-1, 1):
        m.box((x+s*w*.245, y-.05, z+.09), (w*.42, .1, h), lit, glow=True)
        m.box((x+s*(w*.5+.33), y-.04, z), (.46, .1, h+.18), shut, mix(shut, "#5CD8E0", .35))
    m.box((x, y-.14, z-.1), (w+.4, .28, .1), *WOOD)


def farmhouse():
    m = Model("farmhouse")
    w, d, h = 7.0, 5.6, 3.0
    m.box((0, 0, 0), (w+.4, d+.4, .3), *STONE)
    m.box((0, 0, .3), (w, d, h), "#F2B070", "#FFEAB0")
    m.gable((0, 0, h+.3), (w, d, 1.5), "#FFDC98", "#FFE8B0")
    tile_roof(m, w, d, h+.3, 1.5)
    f = -d/2
    m.box((.5, f-.03, .3), (1.5, .14, 2.3), "#5A1E2E", "#8A3A2E")
    m.box((.5, f-.08, .3), (1.16, .12, 2.1), "#0A4F6E", "#1F8AA0")
    m.ball((.9, f-.16, 1.3), .06, GOLD, sides=6)
    window(m, -1.9, f, 1.15)
    window(m, 2.6, f, 1.15, .7)
    for x in (-.55, 2.0):                      # striped pergola from the mockup
        m.box((x, f-1.5, 0), (.16, .16, 2.75), *WOOD)
        m.box((x, f-.75, 2.65), (.12, 1.7, .12), *WOOD)
    for k in range(9):
        m.box((.72, f-1.6+k*.2, 2.78), (3.1, .12, .06), "#FF4A2A" if k % 2 else "#FFE2A8")
    plaster(m, -w/2+.3, -w/2+1.0, f-.01, .5, 1.6, 7)
    plaster(m, w/2-.7, w/2-.2, f-.01, .4, 1.0, 4)
    plaster(m, -.6, 1.4, f-.01, h+.35, h+.9, 5)
    for s in (-1, 1):                          # corner stones
        for k in range(6):
            m.box((s*(w/2-.1), f+.1, .3+k*.5), (.42 if k % 2 else .3, .34, .42), *STONE, vary=.12)
        for k in range(5):                     # rafter ends under the eaves
            m.box((s*(w/2+.2), -d/2+.3+k*1.25, h+.02), (.5, .12, .14), *WOOD)
    m.ring((0, f-.02, h+.95), .26, .05, "#C0603A", 10, "y")
    m.leaf((0, f-.06, h+.72), (0, f-.06, h+1.18), .2, "#F59A24", "#FFF08A", lift=0, side=(1, 0, 0))
    climber(m, [(-.5, f-1.45, .1), (-.5, f-1.5, 1.6), (-.4, f-1.5, 2.8), (.6, f-1.45, 2.95), (1.9, f-1.45, 2.95)], .3, n=130)
    pot(m, -2.9, f-.45)
    pot(m, -1.1, f-.5, r=.27, flower=("#7A3AE0", "#D8B0FF"))
    pot(m, 2.75, f-.45, r=.25, flower=("#FFA01E", "#FFF08A"))
    m.box((.5, f-.55, .02), (1.6, .7, .18), *STONE)
    m.box((2.2, 1, h+.9), (.7, .7, 1.6), "#F2B070", "#FFEAB0")
    m.box((2.2, 1, h+2.5), (.85, .85, .14), "#D0341E")
    return m


def cottage():
    m = Model("cottage")
    m.box((0, 0, 0), (4.6, 4.2, 2.6), "#C08AB0", "#FFE8C8")
    m.gable((0, 0, 2.6), (4.6, 4.2, 1.3), "#FFE0B8")
    tile_roof(m, 4.6, 4.2, 2.6, 1.3, .4, rows=5)
    m.box((-.8, -2.13, 0), (1.05, .14, 2.0), "#A8302E", "#E8683A")
    window(m, .95, -2.1, 1.0, .7, .8, "#7A2F9A")
    plaster(m, -2.1, -1.5, -2.11, .1, 1.5, 6)
    climber(m, [(2.2, -2.2, .1), (2.15, -2.2, 1.6), (1.6, -2.2, 2.4)], .3, ("#E0701E", "#FFE08A"), 60)
    pot(m, .1, -2.5)
    return m


def fence():
    m = Model("fence")
    m.box((-1.5, 0, -.2), (.2, .2, 1.45), *WOOD)
    m.box((1.5, 0, -.2), (.2, .2, 1.4), *WOOD)
    for z in (.42, .86):
        m.box((0, -.13, z), (3.2, .07, .16), *WOOD)
    return m


def amphora():
    m = Model("amphora")
    m.loft([((0, 0, 0), .12, .12), ((0, 0, .3), .3, .3), ((0, 0, .5), .32, .32), ((0, 0, .72), .15, .15), ((0, 0, .85), .12, .12), ((0, 0, .92), .19, .19)],
           10, "#A8281E", "#FF8A3A")
    m.loft([((0, 0, .4), .325, .325), ((0, 0, .47), .33, .33)], 10, INK)
    for s in (-1, 1):
        m.limb([(s*.12, 0, .84), (s*.3, 0, .8), (s*.27, 0, .58)], [.025]*3, "#A8281E", "#FF8A3A", sides=4)
    return m


def beehive():
    m = Model("beehive")
    for x in (-.25, .25):
        m.box((x, 0, 0), (.1, .5, .4), *WOOD)
    m.box((0, 0, .4), (.85, .75, .08), *WOOD)
    for k in range(6):
        r = (.36, .4, .38, .33, .25, .13)[k]
        m.loft([((0, 0, .48+k*.12), r, r), ((0, 0, .54+k*.12), r+.03, r+.03), ((0, 0, .6+k*.12), r, r)], 9, "#D88A2E" if k % 2 else "#FFC85A")
    m.ball((0, -.37, .62), .07, INK, sides=6)
    return m


def well():
    m = Model("well")
    for k in range(10):
        a = 2*math.pi*k/10
        for j in range(2):
            m.box((.85*math.cos(a+j*.3), .85*math.sin(a+j*.3), j*.4), (.36, .52, .38), *STONE, turn=math.degrees(a+j*.3), vary=.12)
    m.tube((0, 0, .1), (0, 0, .5), .72, .72, "#1FA8C8", sides=10)
    for x in (-.95, .95):
        m.box((x, 0, 0), (.16, .16, 2.3), *WOOD)
    m.tube((-.95, 0, 1.75), (.95, 0, 1.75), .08, .08, *WOOD)
    tile_roof(m, 1.9, 1.2, 2.2, .7, .25, rows=3)
    m.tube((0, 0, 1.75), (0, 0, 1.05), .015, .015, "#FFE2A8", sides=3)
    m.tube((0, 0, .8), (0, 0, 1.05), .13, .17, *WOOD, sides=7)
    return m


def hay_bale():
    m = Model("hay_bale")
    m.tube((-.55, 0, .6), (.55, 0, .6), .6, .6, "#C0802A", "#FFE06A", sides=12, vary=.1)
    for x in (-.3, .3):
        m.tube((x-.03, 0, .6), (x+.03, 0, .6), .615, .615, "#A8432E", sides=12)
    return m


def scarecrow():
    m = Model("scarecrow")
    m.box((0, 0, 0), (.1, .1, 1.9), *WOOD)
    m.tube((-.8, 0, 1.35), (.8, 0, 1.35), .04, .04, *WOOD)
    m.loft([((0, 0, .7), .36, .22), ((0, 0, 1.45), .24, .15)], 7, "#7A1F5A", "#FF6A5A")
    m.ball((0, 0, 1.75), .2, "#E0A050", "#FFE0A0")
    for s in (-1, 1):
        m.ball((s*.08, -.18, 1.78), .03, INK, sides=5)
        for k in range(4):
            m.blade((s*.78, 0, 1.35), (s*(.95+.03*k), (k-1.5)*.08, 1.25-.05*k), .06, "#C0802A", "#FFE06A")
    m.loft([((0, 0, 1.86), .38, .38), ((0, 0, 1.92), .17, .17), ((.06, 0, 2.3), 0, 0)], 8, "#3A2A6A", "#8A6AD0")
    return m


def empty_chair():
    """The place Onkeion sets at every table and never explains."""
    m = Model("table_with_empty_chair")
    m.box((0, 0, .72), (2.4, 1.1, .1), *WOOD)
    for x in (-1.05, 1.05):
        for y in (-.4, .4):
            m.box((x, y, 0), (.12, .12, .72), *WOOD)
    def chair(x, y, turn, c):
        q = Model("c")
        q.box((0, 0, .42), (.48, .48, .07), *c)
        for a in (-.2, .2):
            for b in (-.2, .2):
                q.box((a, b, 0), (.06, .06, .42), *c)
        q.box((0, .22, .49), (.48, .06, .62), *c)
        m.put(q, (x, y, 0), turn)
    for x in (-.7, .1):
        chair(x, .85, 0, WOOD)
        m.tube((x, .25, .82), (x, .25, .85), .16, .18, "#FFE8C8", sides=8)
    chair(.75, -.9, 180, ("#2A1A5A", "#8A7AF0"))
    m.tube((.75, -.25, .82), (.75, -.25, .85), .16, .18, GOLD, sides=8, glow=True)
    m.leaf((.75, -.35, .87), (.75, -.12, .9), .08, "#7A6AF0", "#FFFFFF")
    m.put(amphora(), (-.3, -.1, .82), 0, .45)
    return m


def column(m, x, y, z, h, r=.28, c=MARBLE, broken=None):
    top = h*(broken or 1)
    m.box((x, y, z), (r*2.7, r*2.7, .16), *c)
    m.tube((x, y, z+.16), (x+(.05 if broken else 0), y, z+top-(.0 if broken else .28)), r, r*.82, *c, sides=8, vary=.1)
    if not broken:
        m.loft([((x, y, z+h-.28), r*.85, r*.85), ((x, y, z+h-.12), r*1.25, r*1.25)], 8, *c)
        m.box((x, y, z+h-.12), (r*2.7, r*2.7, .12), *c)


def temple(name="temple", w=9.0, d=12.0, h=4.6, cols=(4, 5), roof=("#5A2A9A", "#B06AF0"), neon=(MAGENTA, CYAN), stone=MARBLE):
    m = Model(name)
    for k in range(3):
        m.box((0, 0, k*.28), (w+1.8-k*.6, d+1.8-k*.6, .28), *stone)
    z = .84
    m.box((0, .5, z), (w-2.6, d-3, h), mix(stone[0], "#5A2A7A", .3), stone[1])
    m.box((0, -d/2+2-.05, z), (1.7, .16, 3.1), INK)
    m.box((0, -d/2+2-.1, z), (1.35, .16, 2.85), GOLD, glow=True)
    nx, ny = cols
    for i in range(nx):
        x = -w/2+.5+(w-1)*i/(nx-1)
        for y in (-d/2+.5, d/2-.5):
            column(m, x, y, z, h, c=stone)
    for j in range(1, ny-1):
        for x in (-w/2+.5, w/2-.5):
            column(m, x, -d/2+.5+(d-1)*j/(ny-1), z, h, c=stone)
    m.box((0, 0, z+h), (w, d, .7), *stone)
    m.gable((0, 0, z+h+.7), (w, d, 1.7), stone[1])
    tile_roof(m, w, d, z+h+.7, 1.7, .35, roof, 6)
    if neon:
        m.box((0, -d/2-.03, z+h+.28), (w*.94, .08, .09), neon[0], glow=True)
        for s in (-1, 1):
            m.tube((s*(w/2-.9), -d/2-.06, z+h+.86), (0, -d/2-.06, z+h+2.1), .05, .05, neon[1], glow=True)
        m.ring((0, -d/2-.06, z+h+1.25), .32, .045, GOLD, 10, "y", glow=True)
    return m


def shrine():
    """Demeter's shrine, following the design in the game's village.rs."""
    m = Model("shrine_demeter")
    cream, lapis, gold = ("#D8B898", "#FFF3D2"), "#1D4C94", "#FFC83D"
    for i in range(3):
        m.box((0, 0, i*.21), (7-i*.5, 5-i*.5, .22), *cream)
    z = .63
    for i in range(4):
        for s in (-1, 1):
            x, y = i*1.65-2.475, s*1.45
            m.loft([((x, y, z), .28, .28), ((x, y, z+3.6), .21, .21)], 12, *cream, vary=.09)
            m.loft([((x, y, z), .36, .36), ((x, y, z+.12), .33, .33)], 12, *cream)
            for h in (.6, 3.3):
                m.tube((x, y, z+h), (x, y, z+h+.1), .3-.02*h, .3-.02*h, lapis, sides=12)
                m.tube((x, y, z+h+.1), (x, y, z+h+.16), .305-.02*h, .305-.02*h, gold, sides=12)
            m.loft([((x, y, z+3.5), .22, .22), ((x, y, z+3.64), .36, .36)], 12, *cream)
            m.box((x, y, z+3.62), (.74, .74, .16), *cream)
    t = z+3.78
    m.box((0, 0, t), (6.4, 4.35, .5), lapis, "#2F6AC0")
    m.box((0, 0, t+.48), (6.7, 4.65, .1), gold, "#FFE89A")
    m.box((0, 0, t-.04), (6.5, 4.45, .07), gold, "#FFE89A")
    key = [(0, 4), (0, 0), (5, 0), (5, 3), (2, 3), (2, 2), (3, 2)]
    for s in (-1, 1):                          # gold meander on the frieze
        for i in range(13):
            pts = [(i*.48-3.05+a*.08, s*2.19, t+.1+b*.072) for a, b in key]
            for a, b in zip(pts, pts[1:]):
                m.tube(a, b, .022, .022, "#FFDC64", sides=4)
    m.gable((0, 0, t+.58), (6.3, 4.4, 1.25), lapis, "#2F6AC0")
    tile_roof(m, 6.3, 4.4, t+.58, 1.25, .4, ("#D8502E", "#FF9A4A"), 6)
    for s in (-1, 1):
        y = s*2.24
        m.tube((0, y, t+1.08), (0, y+s*.08, t+1.08), .28, .28, "#FFBD20", sides=16)
        for i in range(12):
            a = i*math.pi/6
            u = (math.cos(a), math.sin(a))
            m.sheet([(u[0]*.31-u[1]*.05, y+s*.05, t+1.08+u[1]*.31+u[0]*.05), (u[0]*.31+u[1]*.05, y+s*.05, t+1.08+u[1]*.31-u[0]*.05), (u[0]*.5, y+s*.05, t+1.08+u[1]*.5)], "#FFBD30")
    g = 1.75                                   # the floating golden sheaf
    m.tube((0, 0, g), (0, 0, g+1.5), .035, .015, gold, glow=True)
    for i in range(5):
        for q in range(4):
            a = q*math.pi/2
            m.leaf((0, 0, g+.3+i*.21), ((.34-.03*i)*math.cos(a), (.34-.03*i)*math.sin(a), g+.69+i*.21), .16, "#FFC02E", glow=True)
    pts = [(-1.2, -2.51, .02), (-1.0, -2.51, .2), (-1.15, -2.26, .24), (-.9, -2.26, .42), (-1.0, -2.01, .46), (-.7, -2.01, .63)]
    for a, b in zip(pts, pts[1:]):             # the crack nobody mentions
        m.tube(a, b, .02, .02, CYAN, sides=4, glow=True)
    return m


def olympus():
    """The mountain of the gods, seen across the valley."""
    m = Model("olympus")
    m.kind = "backdrop"
    rock, light = "#A85AB8", "#FFB8D0"
    n, prof = 30, ((0, 34), (12, 27), (24, 20.5), (35, 15.5), (43, 12.5))
    v = []
    for i, (z, r) in enumerate(prof):
        for k in range(n):
            q = 1+m.rng.uniform(-.09, .09)*(i < 4)+(.05 if k % 2 else -.05)
            v.append((r*q*1.15*math.cos(2*math.pi*k/n), r*q*math.sin(2*math.pi*k/n), z))
    f = [(i*n+k, i*n+(k+1) % n, (i+1)*n+(k+1) % n, (i+1)*n+k) for i in range(len(prof)-1) for k in range(n)]
    m.add(v, f+[tuple(range(n-1, -1, -1)), tuple(range(len(v)-n, len(v)))], rock, light, vary=.08)
    cream = ("#F0B890", "#FFF6D8")

    def fane(x, y, z, w, h):
        m.box((x, y, z), (w*1.25, w*.8, h*.14), *cream)
        for i in range(6):
            m.tube((x-w/2+w*i/5, y-w*.28, z+h*.14), (x-w/2+w*i/5, y-w*.28, z+h*.75), w*.042, w*.034, *cream, sides=8)
        m.box((x, y, z+h*.14), (w*.86, w*.42, h*.6), "#9A5AA0", "#D88AB0")
        m.box((x, y, z+h*.75), (w*1.14, w*.72, h*.13), *cream)
        m.gable((x, y, z+h*.88), (w*1.2, w*.74, h*.32), *cream)
    fane(0, -4, 43, 15, 13)
    m.ball((-14, -13, 27), (6, 5, 5), rock, light, sides=9, rough=.12)
    m.ball((15, -13, 29), (6, 5, 5), rock, light, sides=9, rough=.12)
    fane(-14, -14, 31, 7, 6)
    fane(15, -14, 33, 7.5, 6.5)
    for x, y, z in ((-8.6, -8, 42), (-10, -7, 41), (9, -8, 42), (10.4, -7, 41), (-18.6, -14, 30), (20, -14, 32), (10.6, -14.5, 32.4)):
        m.loft([((x, y, z), .4, .4), ((x, y, z+2.4), 1.0, 1.0), ((x, y, z+7), 0, 0)], 7, "#4A3A8A", "#7A5AB8")
    for x, w, z0, z1 in ((-5.5, 1.5, 9, 43), (5, 1.0, 14, 43)):
        for i in range(5):
            a, b = z1-(z1-z0)*i/5, z1-(z1-z0)*(i+1)/5
            ya, yb = (-(12.4+(43-q)*.42) for q in (a, b))
            m.sheet([(x-w, ya-1, a), (x+w, ya-1, a), (x+w*1.1, yb-1, b), (x-w*1.1, yb-1, b)], "#F4C8F0", "#FFFFFF")
    return m


def basalt(k=1):
    """Six-sided columns stepping down like organ pipes."""
    m = Model("basalt_%d" % k, k)
    for i in range(-3, 4):
        for j in range(-2, 3):
            x, y = i*.98+(j % 2)*.49, j*.85
            d = math.hypot(x*.8, y)
            h = (5.6-1.25*d)*(.8+.4*m.rng.random())*(1, .72, 1.3)[k-1]
            if h < .25:
                continue
            c = mix("#4A2A46", "#8A5068", m.rng.random())
            m.loft([((x, y, -1.5), .56, .56), ((x, y, h), .54, .54)], 6, "#1E1024", c, phase=.5, vary=.12)
            if m.rng.random() < .18:
                m.loft([((x, y, h-.02), .4, .4), ((x, y, h+.02), .38, .38)], 6, EMBER, phase=.5, glow=True)
    return m


def lava_fall():
    m = Model("lava_fall")
    for x in (-3.4, 3.4):
        for j in range(4):
            m.loft([((x+m.rng.uniform(-1, 1), .8+j*.4, -1), 1.7, 1.3), ((x*.85, 1, 5+j*1.4), 1.2, 1.0), ((x*.6, 1.2, 8+j*1.2), .3, .3)], 7, "#1E1024", "#7A3E50", vary=.13)
    for i in range(9):
        x = -1.75+i*.39
        for j in range(6):
            z0, z1 = 10-j*1.7, 10-(j+1)*1.7
            y0, y1 = -.1-.09*j*j, -.1-.09*(j+1)**2
            c = ("#FFE27A", "#FF9A2E", "#FF5A1E")[(i*2+j) % 3]
            m.sheet([(x, y0+.08*(i % 2), z0), (x+.39, y0+.08*((i+1) % 2), z0), (x+.39, y1+.08*((i+1) % 2), z1), (x, y1+.08*(i % 2), z1)], c, glow=True)
    return m


def cavern():
    """The shell of the Hollow: walls, hanging stone and crystals for stars."""
    m = Model("cavern")
    m.kind = "backdrop"
    n, prof = 36, ((-4, 58), (6, 61), (16, 57), (25, 46), (32, 31), (36, 15))
    v = []
    for i, (z, r) in enumerate(prof):
        for k in range(n):
            q = 1+m.rng.uniform(-.07, .07)
            v.append((r*q*math.cos(2*math.pi*k/n), r*q*math.sin(2*math.pi*k/n), z+m.rng.uniform(-1.6, 1.6)))
    f = [(i*n+k, i*n+(k+1) % n, (i+1)*n+(k+1) % n, (i+1)*n+k) for i in range(len(prof)-1) for k in range(n)]
    m.add(v, f+[tuple(range(len(v)-n, len(v)))], "#2A3A8A", "#120C38", closed=False, vary=.16)
    for k in range(110):
        a, r = k*2.39996, 54*math.sqrt((k+.5)/110)
        if r < 9:
            continue
        x, y = r*math.cos(a), r*math.sin(a)
        z = 37-17*(r/54)**2.4
        ln = m.rng.uniform(3, 12)
        m.loft([((x, y, z+3), ln*.2, ln*.2), ((x+.2, y, z-ln*.45), ln*.1, ln*.1), ((x, y, z-ln), 0, 0)], 7, "#3A3A9A", "#1A1248", vary=.14)
        if k % 3 == 0:
            m.loft([((x, y, z-ln+.1), 0, 0), ((x, y, z-ln-.25), .16, .16), ((x, y, z-ln-.7), 0, 0)], 6, ("#5CF0E0", "#FFD968", "#C88AFF")[k % 9//3], glow=True)
    for k in range(150):
        a, u = k*2.39996, m.rng.uniform(.1, 1)
        r = 55*math.sqrt(u)*.96
        z = 34-15*(r/54)**2.4
        m.loft([((r*math.cos(a), r*math.sin(a), z-.2), 0, 0), ((r*math.cos(a), r*math.sin(a), z), .13, .13), ((r*math.cos(a), r*math.sin(a), z+.2), 0, 0)], 5, ("#BFF6FF", "#8AD0FF", "#E8C8FF")[k % 3], glow=True)
    return m


def mesa(k=1):
    """Layered badland butte."""
    m = Model("mesa_%d" % k, k)
    r, z = (7, 5, 9)[k-1], -1.0
    layers = (("#7A1F2E", 2.4), ("#C8482E", 1.6), ("#8A2A34", 2.0), ("#E8743E", 1.2), ("#A83A34", 2.2), ("#F0944E", .9))
    base = [1+m.rng.uniform(-.17, .17) for _ in range(13)]
    for i, (c, h) in enumerate(layers):
        r1 = r*(.93 if i % 2 else .8)
        ring = lambda rr, zz: [(rr*base[j]*1.25*math.cos(j*2*math.pi/13), rr*base[j]*math.sin(j*2*math.pi/13), zz) for j in range(13)]
        v = ring(r, z)+ring(r1, z+h)
        m.add(v, [(j, (j+1) % 13, 13+(j+1) % 13, 13+j) for j in range(13)]+[tuple(range(12, -1, -1)), tuple(range(13, 26))], mix(c, INK, .18), c, vary=.09)
        z, r = z+h, r1*(1.04 if i % 2 else 1.0)
    return m


def waterfall_cliff():
    """Pale limestone wall with three falls, closing the head of the river."""
    m = Model("waterfall_cliff")
    c = ("#7A6AB0", "#F4E0E8")
    for i in range(24):
        x = -34+i*3
        gap = min(abs(x-q) for q in (-11, 2, 15)) < 2
        h = (13 if gap else 16.5)+m.rng.uniform(-1.5, 2.5)
        y = m.rng.uniform(-1.2, 1.2)+(1.6 if gap else 0)
        m.loft([((x, y, -3), 3.2, 3.4), ((x+m.rng.uniform(-.5, .5), y+.5, h*.55), 2.6, 2.8), ((x+m.rng.uniform(-.6, .6), y+1.2, h), 2.1, 2.3)], 7, *c, vary=.1)
        if not gap:
            m.ball((x, y+1, h+.2), (2.2, 2.2, .8), "#2F8A4A", "#B8E05A", sides=8, rough=.12)
            for j in range(5):
                m.leaf((x-1.6+j*.8, y-1.6, h+.1), (x-1.6+j*.8, y-2.7, h-2.2-(j % 3)), .7, "#1F7A4A", "#8AD04A")
    for x in (-11, 2, 15):
        for i in range(10):
            u = x-1.9+i*.38
            for j in range(6):
                z0, z1 = 13-j*2.35, 13-(j+1)*2.35
                y0, y1 = -1.4-.09*j*j, -1.4-.09*(j+1)**2
                k = (i*3+j*2) % 5
                m.sheet([(u, y0+.1*(i % 2), z0), (u+.38, y0+.1*((i+1) % 2), z0), (u+.38, y1+.1*((i+1) % 2), z1), (u, y1+.1*(i % 2), z1)], ("#FFFFFF", "#C8F4FF", "#8ADCF4", "#E8FCFF", "#A8E8F8")[k], vary=.03)
        for k in range(16):
            a = k*2.4
            m.ball((x+2.4*math.cos(a), -5+1.1*math.sin(a), -.2), m.rng.uniform(.5, 1.1), "#C8F0FA", "#FFFFFF", sides=7, rough=.1)
    return m


def fallen_log():
    m = Model("fallen_log")
    m.limb([(-3, 0, .55), (0, .1, .6), (3.2, -.1, .5)], [.62, .55, .42], "#4A4A7A", "#C0C8E8", sides=10, vary=.1)
    m.tube((-3.02, 0, .55), (-3.06, 0, .55), .5, .48, "#E8D8C8", sides=10)
    for k in range(34):
        x, a = m.rng.uniform(-2.8, 3), m.rng.uniform(.3, 2.8)
        p = (x, .55*math.cos(a), .58+.52*math.sin(a))
        m.leaf(p, (x+m.rng.uniform(-.25, .25), p[1]*1.3, p[2]+.12), .22, "#1F8A7A", "#8AF0C0")
    for x in (-1.6, .4, 1.9):
        m.tube((x, -.5, .6), (x, -.62, .82), .05, .04, "#F0F4FF", sides=6)
        m.loft([((x, -.62, .78), .2, .2), ((x, -.62, .9), .13, .13), ((x, -.62, .95), 0, 0)], 9, "#5A8AF0", "#D0F0FF")
    return m


def lantern_string():
    """Strung over a street, 14 m from hook to hook."""
    m = Model("lantern_string")
    pts = [(-7+i, 0, 7.4-1.9*(1-((i-7)/7)**2)) for i in range(15)]
    m.limb(pts, [.025]*15, "#3A1F6A", sides=4)
    for i in range(1, 14):
        x, y, z = pts[i]
        c = ("#FFB84A", "#FF5AA0", "#4AE8F0")[i % 3]
        m.loft([((x, 0, z-.12), .08, .08), ((x, 0, z-.3), .22, .22), ((x, 0, z-.48), .18, .18), ((x, 0, z-.6), .07, .07)], 9, c, glow=True)
        m.tube((x, 0, z), (x, 0, z-.14), .1, .1, "#3A1F6A", sides=7)
        if i % 2:
            m.sheet([(x+.5-.16, 0, pts[i][2]*.5+pts[i+1][2]*.5), (x+.5+.16, 0, pts[i][2]*.5+pts[i+1][2]*.5), (x+.5, 0, pts[i][2]*.5+pts[i+1][2]*.5-.5)], ("#FFE2A8", "#C0306A")[i//2 % 2])
    return m


def wind_chimes():
    """Shepherds hang these where the wind needs a voice."""
    m = Model("wind_chimes")
    for x in (-.9, .9):
        m.limb([(x*1.15, 0, -.2), (x, 0, 2.4)], [.09, .06], *WOOD)
    m.tube((-1.2, 0, 2.3), (1.2, 0, 2.3), .06, .06, *WOOD)
    for i in range(7):
        x, ln = -.72+i*.24, .55+.12*i
        m.tube((x, 0, 2.3), (x, 0, 2.05), .008, .008, "#FFE2A8", sides=3)
        m.tube((x, 0, 2.05), (x+.02*math.sin(i*2), 0, 2.05-ln), .045, .045, "#C87A2E", "#FFE27A", sides=8)
    for i in range(3):
        m.sheet([(1.05, 0, 2.25-.1*i), (1.05, 0, 2.05-.1*i), (2.0+.2*i, .25, 1.95-.14*i)], ("#FF5A7A", "#4AC8D8", "#FFC83D")[i])
    return m


def signpost():
    m = Model("signpost")
    m.box((0, 0, 0), (.15, .15, 2.4), *WOOD)
    for z, s, c in ((2.0, 1, "#0E6E86"), (1.62, -1, "#C0304A"), (1.24, 1, "#6A3FA0")):
        x0, x1 = (-.2, .9) if s > 0 else (.2, -.9)
        v = [(x0, -.12, z), (x1, -.12, z), (x1+s*.2, -.12, z+.13), (x1, -.12, z+.26), (x0, -.12, z+.26)]
        m.add(v+[(a, -.05, b) for a, _, b in v], [(0, 1, 2, 3, 4), (9, 8, 7, 6, 5)]+[(i, i+5, (i+1) % 5+5, (i+1) % 5) for i in range(5)], c, mix(c, "#FFFFFF", .35))
    return m


# -- rock and crystal ---------------------------------------------------------
def boulder(name="boulder", c=("#5A4A8A", "#D0A8C0")):
    m = Model(name)
    m.ball((0, 0, .5), (1.1, .9, .8), *c, rough=.2, vary=.1)
    m.ball((.9, -.3, .25), (.55, .5, .45), *c, rough=.2, vary=.1)
    return m


def crag_spire(k=1):
    m = Model("crag_spire_%d" % k, k)
    for j in range(6):
        a, r = j*2.4+k, .55*j
        h = (9-j*1.15)*m.rng.uniform(.85, 1.15)
        x, y = r*math.cos(a), r*math.sin(a)
        lx, ly = m.rng.uniform(-.9, .9), m.rng.uniform(-.6, .6)
        m.loft([((x, y, -.5), 1.5, 1.3), ((x+lx*.3, y+ly*.3, h*.45), 1.0, .9), ((x+lx, y+ly, h), 0, 0)], 5, "#1A0F24", "#6A3A5A", vary=.16)
    m.limb([(.9, -1.35, 0), (.5, -1.35, 1.1), (.75, -1.1, 2.0), (.4, -.95, 3.1)], [.13, .09, .07, .01], EMBER, glow=True, sides=4)
    return m


def crystals(name="ore_crystals", c=("#6A1A3A", "#FF8A4A"), glow=EMBER):
    m = Model(name)
    for k in range(7):
        a, r, h = k*2.4, .12*k, 1.5-.16*k
        x, y = r*math.cos(a), r*math.sin(a)
        t = (x*1.9, y*1.9, h)
        m.loft([((x, y, -.1), .14, .14), ((x*1.6, y*1.6, h*.75), .17, .17), (t, 0, 0)], 6, *c, vary=.15)
    m.ball((0, 0, .12), .2, glow, sides=6, glow=True)
    return m


# -- Black Crag -----------------------------------------------------------------
def forge():
    m = Model("great_forge")
    b = ("#2A1230", "#8A3A3A")
    m.box((0, 0, 0), (9, 6, .5), *b)
    m.loft([((0, 1, .5), 3.1, 2.4), ((0, 1, 4.2), 2.6, 2.0), ((0, 1, 6.2), 1.2, 1.1)], 8, *b, phase=.5, vary=.12)
    m.tube((0, 1, 6), (0, 1, 10.5), .85, .65, "#3A1A2A", "#C0683A", sides=8)
    for z in (6.4, 8, 9.6):
        m.ring((0, 1, z), .88-.04*(z-6), .08, "#FFB04A", 8)
    m.ball((0, 1, 10.5), .55, EMBER, sides=7, glow=True)
    pts = [(-1.0, .5), (-1.0, 2.0), (-.55, 2.8), (.55, 2.8), (1.0, 2.0), (1.0, .5)]     # furnace mouth
    m.add([(x*1.25, -1.62, .5+(z-.5)*1.14) for x, z in pts]+[(x*1.25, -.9, .5+(z-.5)*1.14) for x, z in pts],
          [tuple(range(6)), tuple(range(11, 5, -1))]+[(i, i+6, (i+1) % 6+6, (i+1) % 6) for i in range(6)], "#C0683A", "#FFB04A")
    m.sheet([(x, -1.66, z) for x, z in pts], "#FF8A2E", glow=True)
    for s in (-1, 1):
        m.limb([(s*2, .8, 3.4), (s*3.4, .4, 3.8), (s*3.7, 0, 2.4), (s*3.7, 0, .5)], [.3, .28, .28, .34], "#5A2A2A", "#E8963A", sides=7)
        m.ball((s*3.4, .4, 3.8), .4, "#5A2A2A", "#E8963A")
        g = Model("gear")
        g.tube((0, -.12, 0), (0, .12, 0), .8, .8, "#8A3A2E", "#FFB04A", sides=10)
        for k in range(10):
            a = math.pi*2*k/10
            g.box((.9*math.cos(a), 0, .9*math.sin(a)-.13), (.26, .22, .26), "#8A3A2E", "#FFB04A")
        g.ball((0, -.15, 0), .2, EMBER, sides=6, glow=True)
        m.put(g, (s*2.5, -1.75, 1.6), 0, .8)
    return m


def anvil():
    m = Model("anvil")
    m.tube((0, 0, 0), (0, 0, .5), .4, .36, *WOOD, sides=8)
    m.box((0, 0, .5), (.42, .3, .14), "#2A1A4A", "#8A7AA8")
    m.box((0, 0, .64), (.26, .2, .14), "#2A1A4A", "#8A7AA8")
    m.box((0, 0, .78), (.8, .32, .2), "#4A3A6A", "#D0C0E0")
    m.loft([((.4, 0, .89), .13, .08), ((.82, 0, .94), 0, 0)], 5, "#4A3A6A", "#D0C0E0")
    m.box((-.1, 0, .98), (.5, .08, .05), "#FF8A2E", glow=True)
    return m


def black_cloak():
    """Demeter's grieving cloak, kept safe by Hephaestus."""
    m = Model("demeters_black_cloak")
    m.box((0, 0, 0), (1.1, .9, .35), "#3A1A3A", "#8A4A5A")
    m.box((0, 0, .35), (.1, .1, 1.8), *WOOD)
    m.tube((-.45, 0, 1.95), (.45, 0, 1.95), .05, .05, *WOOD)
    for k in range(8):
        x0, x1 = -.5+k*.125, -.375+k*.125
        y0, y1 = -.12*(k % 2)-.05, -.12*((k+1) % 2)-.05
        m.sheet([(x0*1.35, y0*2, .45), (x1*1.35, y1*2, .45), (x1, y1, 2.0), (x0, y0, 2.0)], "#0F0820", "#4A2A6A", vary=.15)
    m.ball((0, -.2, 1.85), .08, GOLD, sides=6, glow=True)
    return m


# -- Silverwood -------------------------------------------------------------------
def moon_altar():
    m = Model("moon_altar")
    for k in range(3):
        m.tube((0, 0, k*.2), (0, 0, k*.2+.2), 2.6-k*.55, 2.5-k*.55, "#7A8AC0", "#F0F8FF", sides=12)
    m.box((0, 0, .6), (1.4, .7, .8), "#7A8AC0", "#F0F8FF")
    for k in range(23):                       # a great crescent
        a = math.radians(-60+300*k/22)
        r = .05+.22*math.sin(math.pi*k/22)
        b = math.radians(-60+300*(k+1)/22)
        r2 = .05+.22*math.sin(math.pi*(k+1)/22)
        if k < 22:
            m.tube((1.7*math.sin(a+2.6), .5, 3.1+1.7*math.cos(a+2.6)), (1.7*math.sin(b+2.6), .5, 3.1+1.7*math.cos(b+2.6)), r, r2, "#D8F6FF", sides=8, glow=True)
    return m


def hunter_tree():
    """A hunter who took too much."""
    m = Model("hunter_turned_tree")
    c = ("#4A5A8A", "#E0F0FF")
    m.limb([(0, 0, 0), (0, 0, .9), (0, -.05, 1.5), (.05, 0, 1.85)], [.38, .19, .27, .1], *c, sides=7)
    for k in range(6):
        a = k*1.05
        m.limb([(0, 0, .25), (.5*math.cos(a), .5*math.sin(a), .08), (.95*math.cos(a), .95*math.sin(a), -.05)], [.13, .08, .02], *c)
    m.ball((.05, -.02, 2.0), (.15, .17, .2), *c)
    for s in (-1, 1):
        m.ball((.05+s*.06, -.17, 2.03), .025, "#5CF0E0", sides=5, glow=True)
        m.limb([(s*.22, 0, 1.55), (s*.75, -.2, 1.8), (s*.95, -.3, 2.6), (s*1.35, -.1, 3.2)], [.1, .075, .05, .015], *c)
        m.limb([(s*.95, -.3, 2.6), (s*.7, -.2, 3.3)], [.045, .01], *c)
        m.ball((s*1.2, -.15, 3.2), (.55, .5, .3), "#2F8FA0", "#C8F7EC", rough=.2)
    m.put(Model("x").put(spear()), (-.95, -.32, 1.4), 0, .9)
    return m


# -- Ladon Waters -------------------------------------------------------------------
def bridge():
    m = Model("stone_bridge")
    n, L = 12, 11.0
    z = lambda t: 1.9*math.sin(math.pi*t)+.1
    for k in range(n):
        a, b = k/n, (k+1)/n
        x0, x1 = -L/2+L*a, -L/2+L*b
        for y, t, w in ((0, .4, 2.6), (-1.3, .95, .3), (1.3, .95, .3)):
            base = -.35 if y == 0 else 0
            v = [(x, y+s*w/2, zz) for x, zq in ((x0, z(a)), (x1, z(b))) for s in (-1, 1) for zz in (zq+base, zq+t+(0 if y == 0 else 0)-(.0 if y else .2))]
            m.add(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (1, 5, 7, 3), (0, 2, 6, 4)], *MARBLE, vary=.1)
    for s in (-1, 1):
        for x in (-L/2, L/2):
            m.box((x, s*1.3, -.6), (.6, .6, 2.0), *MARBLE)
            m.ball((x, s*1.3, 1.65), .22, CYAN, sides=6, glow=True)
    return m


def boat():
    m = Model("river_boat")
    m.loft([((0, -2.1, .75), 0, 0), ((0, -1.5, .38), .4, .3), ((0, 0, .28), .68, .34), ((0, 1.4, .38), .42, .3), ((0, 1.9, .7), 0, 0)], 8, "#7A1F3A", "#FF7A4A")
    m.loft([((0, -1.4, .56), .3, .06), ((0, 0, .54), .54, .06), ((0, 1.3, .56), .32, .06)], 6, "#3A1A3A")
    for y in (-.7, .5):
        m.box((0, y, .56), (1.1, .25, .07), *WOOD)
    for s in (-1, 1):
        m.ball((s*.3, -1.72, .55), (.03, .09, .09), "#FFFFFF", sides=6)
        m.ball((s*.33, -1.74, .55), (.03, .04, .04), INK, sides=5)
    m.tube((.5, .1, .7), (1.7, -.4, .1), .03, .03, *WOOD)
    m.leaf((1.6, -.36, .14), (2.1, -.57, -.04), .25, "#C07A4A")
    return m


def unfinished_pool():
    """Where Demeter stopped washing her anger away."""
    m = Model("unfinished_pool")
    m.tube((0, 0, .02), (0, 0, .28), 2.5, 2.5, "#0F8AB0", "#5CF0E0", sides=14)
    for k in range(14):
        a = 2*math.pi*k/14
        m.box((2.75*math.cos(a), 2.75*math.sin(a), 0), (.7, 1.15, .5+.2*(k % 3 == 0)), *MARBLE, turn=math.degrees(a), vary=.12)
    for k in range(3):
        m.ring((0, 0, .29), .6+k*.6, .025, GOLD, 14, glow=True)
    for k in range(5):
        a = -.9+k*.45
        column(m, 3.6*math.sin(a), 3.6*math.cos(a), 0, 3.4, .22, broken=(None, .55, None, .3, None)[k])
    for a, b in ((-.9, -.9), (0, 0), (.9, .9)):
        m.box((3.6*math.sin(a), 3.6*math.cos(a), 3.4), (.9, .9, .25), *MARBLE)
    return m


def poseidon_statue():
    m = Model("trident_monument")
    m.ball((0, 0, .5), (2, 1.8, 1.0), "#2A4A8A", "#8AB0D0", rough=.2, vary=.1)
    m.put(trident(), (0, 0, 4.2), 0, 3.2)
    for k in range(6):
        a = k*1.05
        m.limb([(1.1*math.cos(a), 1.1*math.sin(a), 1.0), (.55*math.cos(a+.9), .55*math.sin(a+.9), 2.0), (.2*math.cos(a+2), .2*math.sin(a+2), 3.1)], [.3, .2, .02], "#1F8AC0", "#E8FFFF")
    return m


# -- Singing Hills --------------------------------------------------------------------
def singing_stone(k=1):
    m = Model("singing_stone_%d" % k, k)
    h = (4.2, 3.2, 5.2)[k-1]
    c = ("#7A5AA0", "#FFD8B0")
    r = h*.2
    n, k = 16, 7                        # a stone with a wind-worn eye
    v = []
    for j in range(n):
        t = 2*math.pi*j/n
        thick = r*(.5 + .1*math.sin(t*3+k) + m.rng.uniform(-.04, .04))
        for i in range(k):
            q = 2*math.pi*i/k
            e = r*1.22 + thick*math.cos(q)
            v.append((e*math.cos(t), thick*1.15*math.sin(q), h*.68 + e*1.12*math.sin(t)))
    f = [(j*k+i, j*k+(i+1) % k, ((j+1) % n)*k+(i+1) % k, ((j+1) % n)*k+i) for j in range(n) for i in range(k)]
    m.add(v, f, *c, vary=.09)
    m.loft([((0, 0, -.3), r*1.5, r*.95), ((0, 0, h*.2), r*1.2, r*.75), ((0, 0, h*.42), r*.95, r*.6)], 9, *c, vary=.1)
    for j in range(3):
        m.ring((0, -r*.1, h*.68), r*(.62-.17*j), .02, GOLD, 10, "y", glow=True)
    return m


def giant_pipes():
    m = Model("pans_stone_pipes")
    m.box((0, 0, 0), (7, 2.4, .5), *STONE)
    for k in range(7):
        x, h = -2.7+k*.9, 7.4-k*.75
        c = mix("#C8602E", "#FFC04A", k/6)
        m.tube((x, 0, .5), (x, 0, h), .43, .43, mix(c, "#5A1A4A", .45), c, sides=8)
        m.tube((x, 0, h-.02), (x, 0, h+.03), .3, .3, INK, sides=8)
        m.ring((x, 0, h), .4, .05, "#FFE27A", 8, glow=True)
    m.box((0, -.42, 1.9), (6.5, .2, .4), "#A01E4A", "#FF5A6A")
    for k in range(16):
        m.leaf((-3.2+k*.42, -.5, 2.2), (-3.1+k*.42, -.75, 1.75-.3*(k % 3)), .4, "#0F7A4A", "#A8D83A")
    return m


# -- Asphodel Vale --------------------------------------------------------------------
def underworld_gate():
    m = Model("persephones_gate")
    c = ("#3A2A6A", "#D0C0E8")
    for s in (-1, 1):
        m.box((s*2.6, 0, 0), (1.5, 1.5, .5), *c)
        m.tube((s*2.6, 0, .5), (s*2.5, 0, 6), .55, .42, *c, sides=8, vary=.1)
        m.box((s*2.5, 0, 6), (1.3, 1.3, .4), *c)
        for k in range(9):     # half in bloom, half bare
            a, z = k*1.3, .7+k*.6
            x, y = s*2.6+.52*math.cos(a), .52*math.sin(a)
            if s > 0:
                m.leaf((x, y, z), (x+.35*math.cos(a), y+.35*math.sin(a), z+.15), .3, "#C02A6A", "#FFC0D8")
            else:
                m.blade((x, y, z), (x+.4*math.cos(a), y+.4*math.sin(a), z+.35), .1, INK, "#6A4AA0")
    m.box((0, 0, 6.4), (7.2, 1.5, .7), *c)
    m.gable((0, 0, 7.1), (7.6, 1.6, 1.6), *c)
    m.ball((0, -.85, 7.65), .38, "#C01A4A", "#FF6A5A")
    m.ring((0, -.82, 7.65), .55, .05, GOLD, 12, "y", glow=True)
    m.sheet([(-2, .1, .05), (2, .1, .05), (2, .1, 6.35), (-2, .1, 6.35)], "#6A4AE0", glow=True)
    for k in range(4):
        m.ring((0, 0, 3.2), 1.7-k*.4, .03, "#B8F0FF", 14, "y", glow=True)
    return m


def stele():
    m = Model("memory_stele")
    m.box((0, 0, 0), (1.0, .5, .2), "#5A5A9A", "#C8C0E0")
    v = [(-.38, .2), (.38, .2), (.38, 1.3), (.2, 1.55), (-.2, 1.55), (-.38, 1.3)]
    m.add([(x, -.1, z) for x, z in v]+[(x, .1, z) for x, z in v], [tuple(range(6)), tuple(range(11, 5, -1))]+[(i, i+6, (i+1) % 6+6, (i+1) % 6) for i in range(6)], "#6A6AA8", "#E8E0F8")
    m.leaf((0, -.13, .55), (0, -.13, 1.15), .2, "#5CF0E0", lift=0)
    m.ball((.32, -.3, .28), .06, "#FFC83D", sides=5, glow=True)
    return m


# -- Sunless Garden ---------------------------------------------------------------------
def veiled_throne():
    m = Model("veiled_throne")
    c = ("#1A1450", "#5A5AD0")
    for k in range(3):
        m.tube((0, 0, k*.22), (0, 0, k*.22+.22), 2.6-k*.5, 2.5-k*.5, *c, sides=10)
    m.box((0, .2, .66), (1.3, 1.1, .6), *c)
    for k in range(9):
        a = (k-4)*.24
        m.loft([((math.sin(a)*.5, .65, 1.1), .1, .1), ((math.sin(a)*1.3, .75, 2.2+math.cos(a)*1.4), 0, 0)], 5, "#2A2A8A", "#5CF0E0")
        m.ball((math.sin(a)*1.32, .75, 2.28+math.cos(a)*1.4), .06, GOLD, sides=5, glow=True)
    for s in (-1, 1):
        column(m, s*2.6, 1.0, 0, 4.4, .24, ("#1F1A5A", "#7A8AE8"))
    m.tube((-2.6, 1, 4.4), (2.6, 1, 4.4), .1, .1, "#7A8AE8")
    for k in range(16):
        x = -2.5+k*.333
        m.sheet([(x, 1+.1*(k % 2), 4.4), (x+.3, 1+.1*((k+1) % 2), 4.4), (x+.28, 1.1, 1.6+.5*abs(k-7.5)/3), (x+.05, 1.1, 1.5+.5*abs(k-7.5)/3)], "#2F6AB0", "#C8F4FF", vary=.12)
    return m


# -- Red Fallow ---------------------------------------------------------------------------
def fallen_colossus():
    """A half-buried war god, helmet cracked open to the sky."""
    m = Model("fallen_colossus")
    c = ("#5A1F2A", "#E8804A")
    m.loft([((0, 0, -.8), 2.0, 2.0), ((0, .1, 1.2), 2.1, 2.2), ((0, .2, 2.8), 1.8, 2.0), ((0, .3, 3.7), .8, .9)], 8, *c, phase=.5, vary=.1)
    for s in (-1, 1):
        m.add([(s*.25, -1.96, 1.75), (s*1.15, -1.55, 1.95), (s*1.1, -1.6, 1.35), (s*.3, -2.0, 1.25)], [(0, 1, 2, 3)], INK, closed=False)
        m.ball((s*.68, -1.72, 1.6), .13, MAGENTA, sides=6, glow=True)
        m.loft([((s*1.2, -1.5, -.6), .55, .3), ((s*1.05, -1.6, 1.2), .6, .25)], 5, *c)
    m.box((0, -2.05, .6), (.35, .3, 1.9), "#FFB04A")
    for k in range(9):
        a = -.3+k*.3
        m.loft([((0, -1.8*math.cos(a), 2.4+1.5*math.sin(a)), .2, .4), ((.2, -2.7*math.cos(a), 2.7+2.7*math.sin(a)), 0, 0)], 4, "#7A0F2A", "#FF4A3A")
    m.limb([(4.0, 1.0, -.5), (3.7, .4, 2.2), (3.9, -.4, 4.2)], [.75, .6, .5], *c, sides=7)
    for k in range(4):
        m.limb([(3.55+k*.24, -.5, 4.3), (3.5+k*.27, -.8, 5.1), (3.55+k*.26, -1.2, 5.3)], [.15, .13, .08], *c)
    return m


def war_wreck():
    m = Model("war_wreck")
    m.ring((0, 0, .75), .8, .07, *WOOD[:1], sides=12, axis="x")
    for k in range(4):
        a = k*math.pi/4
        m.tube((0, -.75*math.cos(a), .75-.75*math.sin(a)), (0, .75*math.cos(a), .75+.75*math.sin(a)), .04, .04, *WOOD)
    m.box((.75, 0, .4), (1.1, 1.3, .12), *WOOD, turn=8)
    m.box((.75, -.6, .5), (1.1, .1, .7), "#8A1F2A", "#FF7A3A", turn=8)
    m.put(shield(), (-.7, -.7, .46), 25)
    for x, y, t in ((1.9, .3, .3), (-1.3, .5, -.35), (2.3, -.6, -.2)):
        m.tube((x, y, -.2), (x+t, y+.1, 2.2), .03, .028, "#4A2028", "#A8583A")
        m.loft([((x+t, y+.1, 2.18), .08, .02), ((x+t*1.2, y+.12, 2.6), 0, 0)], 4, "#A83A3A", "#FFE0C0")
    return m


def war_banner():
    m = Model("war_banner")
    m.tube((0, 0, 0), (.1, 0, 4.6), .05, .04, *WOOD)
    m.tube((-.1, 0, 4.2), (1.7, 0, 4.2), .04, .04, *WOOD)
    for k in range(6):
        x, y, y2 = .2+k*.24, .08*(k % 2), .08*((k+1) % 2)
        m.sheet([(x, y, 4.2), (x+.24, y2, 4.2), (x+.24, y2, 1.9+.35*((k*7+3) % 5)/2), (x, y, 1.9+.35*((k*7) % 5)/2)], "#6A0F2A", "#FF4A3A", vary=.1)
    return m


# -- Thelpusa -------------------------------------------------------------------------------
def townhouse(k=1):
    m = Model("townhouse_%d" % k, k)
    w, d, floors = (5, 5, 3) if k == 1 else (4.4, 5, 4) if k == 2 else (6, 5, 2)
    c = (("#8A5AB0", "#FFF0E8"), ("#C05A8A", "#FFE0D0"), ("#3A6AA0", "#E0F4FF"))[k-1]
    neon = (CYAN, MAGENTA, GOLD)[k-1]
    fh = 3.0
    for i in range(floors):
        s = 1-.07*i
        m.box((0, 0, i*fh), (w*s, d*s, fh), *c)
        m.box((0, 0, (i+1)*fh-.12), (w*s+.35, d*s+.35, .2), *MARBLE)
        for x in (-w*.27*s, w*.27*s):
            if i == 0:
                continue
            m.box((x, -d*s/2-.02, i*fh+.8), (1.0, .1, 1.5), INK)
            m.box((x, -d*s/2-.06, i*fh+.9), (.8, .08, 1.3), "#FFC45A" if (i+k) % 2 else neon, glow=True)
            m.box((x, -d*s/2-.3, i*fh+.62), (1.25, .55, .14), *WOOD)
            for j in range(5):
                m.leaf((x-.5+j*.25, -d*s/2-.45, i*fh+.8), (x-.5+j*.25, -d*s/2-.72, i*fh+.6-.25*(j % 2)), .28, "#0F8A5A", "#FF6AA0" if j % 2 else "#A8E04A")
    m.box((0, -d/2-.04, 0), (1.3, .14, 2.3), INK)
    m.box((0, -d/2-.09, 0), (1.05, .12, 2.1), "#1F8AA0")
    for j in range(8):     # shop awning
        x = -w/2+w*j/8
        m.sheet([(x, -d/2, 2.75), (x+w/8, -d/2, 2.75), (x+w/8, -d/2-1.2, 2.3), (x, -d/2-1.2, 2.3)], "#FFF0E0" if j % 2 else neon, vary=0)
    top = floors*fh
    if k == 3:
        tile_roof(m, w, d, top, 1.4, .3, ("#4A1F8A", "#A85AF0"), 5)
        m.gable((0, 0, top), (w*.93, d*.93, 1.3), c[1])
    else:
        for a in range(5):
            m.ball((-w*.3+a*w*.15, 0, top+.4), (.5, .6, .45), "#0F7A5A", "#A8E04A", rough=.2)
        m.tube((w*.25, d*.2, top), (w*.25, d*.2, top+2.6), .04, .03, WOOD[1])
        m.ring((w*.25, d*.2-.05, top+2.2), .7, .06, neon, 12, "y", glow=True)
        m.leaf((w*.25, d*.2-.05, top+1.7), (w*.25, d*.2-.05, top+2.7), .4, neon, lift=0, glow=True)
    return m


def tram():
    m = Model("canal_tram")
    m.loft([((0, -4.4, 1.35), .9, .75), ((0, -3.6, 1.45), 1.2, 1.05), ((0, 3.6, 1.45), 1.2, 1.05), ((0, 4.4, 1.35), .9, .75)], 8, "#5A1A8A", "#FF8AB0", phase=.5)
    for s in (-1, 1):
        for y in (-2.7, -1.35, 0, 1.35, 2.7):
            m.box((s*1.1, y, 1.25), (.08, .95, .7), "#FFD98A", glow=True)
        m.box((s*1.12, 0, .85), (.06, 7.2, .1), CYAN, glow=True)
        m.ball((s*.45, -4.42, 1.2), .13, "#FFF3C0", sides=6, glow=True)
    m.box((0, -4.25, 1.5), (1.1, .2, .45), "#9AF0FF", "#FFFFFF")
    m.box((0, 0, 2.38), (.8, 6.4, .16), GOLD)
    m.box((0, 0, .1), (1.3, 6.8, .4), INK)
    return m


def street_lamp():
    m = Model("street_lamp")
    m.tube((0, 0, 0), (0, 0, .3), .22, .15, "#3A1F6A", "#C08AF0", sides=8)
    m.tube((0, 0, .3), (0, 0, 3.2), .07, .05, "#3A1F6A", "#C08AF0")
    m.ring((0, 0, 3.6), .36, .045, "#C08AF0", 10, "y")
    m.ball((0, 0, 3.6), .22, "#FFE09A", sides=7, glow=True)
    return m


def market_stall():
    m = Model("market_stall")
    for x in (-1.3, 1.3):
        for y, h in ((-.7, 2.1), (.7, 2.6)):
            m.box((x, y, 0), (.1, .1, h), *WOOD)
    m.box((0, -.3, 0), (2.7, .9, .95), "#7A2F6A", "#D87AA0")
    for j in range(9):
        x = -1.5+j/3
        m.sheet([(x, -1.05, 1.95), (x+1/3, -1.05, 1.95), (x+1/3, .85, 2.7), (x, .85, 2.7)], "#FFE8C8" if j % 2 else "#0FA0A8", vary=0)
    for k in range(27):
        x, y = -1.1+(k % 9)*.27, -.55+(k//9)*.25
        c = (("#D01A3A", "#FF8A5A"), ("#FFA01E", "#FFF08A"), ("#5A2FA0", "#C08AF0"))[(k % 9)//3]
        m.ball((x, y, 1.03), .12, *c, sides=5)
    m.put(amphora(), (1.7, -.5, 0), 0, .9)
    return m


def great_arch():
    m = Model("great_arch")
    for s in (-1, 1):
        m.box((s*4.2, 0, 0), (2.6, 2.6, 7), *MARBLE)
        m.box((s*4.2, 0, 7), (3.0, 3.0, .5), *MARBLE)
        m.box((s*4.2, -1.34, 1.2), (1.5, .08, 4.6), "#4A1F8A", "#FF6AA0")      # murals
        for k in range(5):
            m.leaf((s*4.2, -1.42, 1.5), (s*4.2+(k-2)*.28, -1.42, 5.2-.5*abs(k-2)), .3, "#FF8A2E", "#FFF08A", lift=0)
    n = 10
    for k in range(n):
        a, b = math.pi*k/n, math.pi*(k+1)/n
        v = [(r*math.cos(t), y, 7+r*math.sin(t)*.95) for t in (a, b) for r in (2.9, 4.6) for y in (-1.2, 1.2)]
        m.add(v, [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)], *MARBLE, vary=.08)
        m.tube((3.0*math.cos(a), -1.25, 7+2.85*math.sin(a)), (3.0*math.cos(b), -1.25, 7+2.85*math.sin(b)), .07, .07, MAGENTA, glow=True)
        m.tube((4.5*math.cos(a), -1.25, 7+4.3*math.sin(a)), (4.5*math.cos(b), -1.25, 7+4.3*math.sin(b)), .06, .06, CYAN, glow=True)
    return m


def places():
    return [olympus(), cavern(), farmhouse(), cottage(), fence(), amphora(), beehive(), well(), hay_bale(), scarecrow(), empty_chair(), shrine(), signpost(), boulder(),
            boulder("boulder_silver", ("#5A7AA0", "#E8F8FF")), boulder("boulder_red", ("#4A1A2A", "#D0683A")), boulder("boulder_night", ("#141040", "#4A5AB0")),
            crag_spire(1), crag_spire(2), crag_spire(3), crystals(), crystals("night_crystals", ("#2A2A9A", "#8AF0FF"), CYAN),
            basalt(1), basalt(2), basalt(3), lava_fall(), forge(), anvil(), black_cloak(), moon_altar(), fallen_log(), hunter_tree(), bridge(), boat(), unfinished_pool(), waterfall_cliff(), poseidon_statue(),
            singing_stone(1), singing_stone(2), singing_stone(3), giant_pipes(), wind_chimes(), underworld_gate(), stele(), veiled_throne(),
            fallen_colossus(), war_wreck(), mesa(1), mesa(2), mesa(3), war_banner(), temple(), townhouse(1), townhouse(2), townhouse(3), lantern_string(), tram(), street_lamp(), market_stall(), great_arch()]
