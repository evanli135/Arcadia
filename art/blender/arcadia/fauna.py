"""Farm animals and mythical creatures. Everything faces -Y."""
import math
from .kit import Model, mix, plus, unit, sub, scaled, dot, cross

DARK, BLUSH = "#1E1230", "#FF8A8A"


# -- shared parts -------------------------------------------------------------
def eyes(m, x, y, z, r, iris="#7A3A1E", look=(.82, -.55, .12), glow=None, pupil=None):
    """Big glossy eyes: dark dome, warm light pooling at the bottom, two sparkles.

    `pupil` (width, height) shows a colored iris around a dark pupil instead.
    `glow` makes the iris shine, for creatures of the night.
    """
    for s in (-1, 1):
        n = unit((s*look[0], look[1], look[2]))
        up = unit(sub((0, 0, 1), scaled(n, n[2])))
        fwd = unit(sub((0, -1, 0), scaled(n, -n[1])))
        def at(k, u=0.0, f=0.0):
            return plus((s*x, y, z), plus(scaled(n, k*r), plus(scaled(up, u*r), scaled(fwd, f*r))))
        dome = [(at(-.6), r*.8, r*.9), (at(0), r, r*1.12), (at(.24), r*.86, r*.98), (at(.38), r*.5, r*.6), (at(.42), 0, 0)]
        if pupil or glow:
            m.loft(dome, 10, glow or iris, None if glow else mix(iris, DARK, .35), glow=bool(glow), vary=0)
            w, h = pupil or (.5, .62)
            m.loft([(at(.2), r*w, r*h), (at(.43), r*w*.9, r*h*.9), (at(.5), 0, 0)], 8, DARK, vary=0)
        else:
            m.loft(dome, 10, iris, DARK, vary=0)
        m.loft([(at(.3, .42, .26), r*.32, r*.34), (at(.52, .42, .26), r*.24, r*.26)], 7, "#FFFFFF", glow=True)
        m.loft([(at(.3, -.4, -.24), r*.15, r*.15), (at(.46, -.4, -.24), r*.11, r*.11)], 6, "#FFFFFF", glow=True)


def blush(m, x, y, z, r, c=BLUSH):
    for s in (-1, 1):
        m.loft([((s*(x-r*.3), y, z), r, r*.7), ((s*(x+r*.12), y, z), r*.8, r*.5)], 7, c, vary=0)


def ear(m, at, to, w, c, t, inner=None):
    for s in (-1, 1):
        a, b = (s*at[0], at[1], at[2]), (s*to[0], to[1], to[2])
        mid = tuple(a[i]+(b[i]-a[i])*.45 for i in range(3))
        m.loft([(a, w*.75, w*.4), (mid, w, w*.42), (b, 0, 0)], 6, c, t)
        if inner:
            fr = (0, -w*.34, 0)
            m.loft([(plus(a, fr), w*.4, w*.12), (plus(mid, fr), w*.62, w*.14), (plus(b, (0, -w*.05, -w*.3)), 0, 0)], 5, inner)


def flop(m, at, length, w, c, t):
    """Soft ears that fold over and hang."""
    for s in (-1, 1):
        x, y, z = s*at[0], at[1], at[2]
        m.loft([((x, y, z), w*.5, w*.3), ((x+s*length*.38, y-.01, z+length*.08), w*.8, w*.36),
                ((x+s*length*.6, y-.02, z-length*.4), w, w*.36), ((x+s*length*.56, y-.02, z-length*.95), w*.25, w*.15)], 6, c, t)


def quad(m, L, leg, w, h, neck, head, c, legc=None, hoof=DARK, legr=.07, neckr=None, muzzle=None, drop=.45,
         belly=1.0, stride=.05, iris="#7A3A1E", eye=1.0, glow=None, pupil=None, cheeks=None, socks=None, snout=1.0):
    """Four-legged body with a big, readable head. Returns attachment points."""
    lo, hi = c
    patch = callable(lo)
    legc = legc or c
    z = leg + h*.5
    m.loft([((0, -L*.55, z+h*.1), w*.16, h*.18), ((0, -L*.48, z+h*.07), w*.4, h*.42), ((0, -L*.3, z+h*.02), w*.52, h*.53),
            ((0, -L*.04, z-h*.05*belly), w*.53*belly, h*.5*belly), ((0, L*.2, z-h*.01), w*.52*(.5+.5*belly), h*.5),
            ((0, L*.4, z+h*.04), w*.47, h*.47), ((0, L*.52, z+h*.1), w*.2, h*.22)], 10, lo, hi, phase=.5, patchy=patch)
    nr = neckr or (w*.34, h*.4)
    base = (0, -L*.36, z+h*.12)
    N = (0, -L*.42-neck[0], z+neck[1])
    hl, hr = head
    mid = tuple((base[i]+N[i])/2 for i in range(3))
    m.loft([(base, nr[0], nr[1]), (plus(mid, (0, -.02*L, 0)), (nr[0]+hr*.7)*.52, (nr[1]+hr*.75)*.52), (N, hr*.72, hr*.76)], 8, lo, hi, patchy=patch)
    tip = (0, N[1]-hl, N[2]-hl*drop)
    j = lambda k: (0, N[1]-hl*k, N[2]-hl*drop*k*k)
    m.loft([((0, N[1]+hr*.95, N[2]+hr*.05), hr*.4, hr*.42), ((0, N[1]+hr*.5, N[2]+hr*.12), hr*.86, hr*.88),
            ((0, N[1]-hr*.1, N[2]+hr*.14), hr*1.02, hr*1.03), ((0, N[1]-hr*.6, N[2]+hr*.02), hr*.86, hr*.86),
            (j(.72), hr*.6*snout, hr*.56), (j(1), hr*.52*snout, hr*.46)], 10, lo, hi, phase=.5, patchy=patch)
    d = unit(sub(j(1), j(.7)))
    m.loft([(plus(tip, scaled(d, -hr*.35)), hr*.59*snout, hr*.53), (plus(tip, scaled(d, hr*.08)), hr*.54*snout, hr*.48),
            (plus(tip, scaled(d, hr*.24)), hr*.34*snout, hr*.28)], 10, muzzle or hoof, phase=.5)
    for s in (-1, 1):
        m.ball(plus(tip, plus(scaled(d, hr*.2), (s*hr*.24*snout, 0, hr*.12))), hr*.07, mix(muzzle or hoof, DARK, .65), sides=5)
    eyes(m, hr*.8, N[1]-hr*.42, N[2]+hr*.3, hr*.33*eye, iris, glow=glow, pupil=pupil)
    if cheeks:
        blush(m, hr*.84, N[1]-hr*.72, N[2]-hr*.22, hr*.2, cheeks)
    for sx in (-1, 1):
        for y, st in ((-L*.35, -stride*sx), (L*.36, stride*sx)):
            x = sx*w*.33
            back = y > 0
            m.limb([(x*.9, y, z+h*.05), (x*1.05, y+(.02 if back else 0), leg*.85), (x, y+st*.4+(.05*leg if back else 0), leg*.48), (x, y+st, leg*.1)],
                   [legr*(2.3 if back else 1.9), legr*(1.9 if back else 1.5), legr*1.02, legr*.86], *legc, sides=7)
            if socks:
                m.tube((x, y+st, leg*.1), (x, y+st*.7+(.025*leg if back else 0), leg*.36), legr*.98, legr*1.04, socks, sides=7)
            m.loft([((x, y+st-.012, 0), legr*1.22, legr*1.3), ((x, y+st, leg*.14), legr*.98, legr*.98)], 7, hoof)
    return {"N": N, "tip": tip, "rump": (0, L*.5, z+h*.17), "back": (0, 0, z+h*.45), "z": z, "hr": hr}


def tail(m, p, length, r, c, t, sides=7):
    m.limb([p, plus(p, (0, length*.28, -length*.08)), plus(p, (0, length*.42, -length*.5)),
            plus(p, (0, length*.36, -length*.85)), plus(p, (0, length*.42, -length*1.05))], [r*.5, r, r*1.3, r*.9, r*.05], c, t, sides=sides)
    for s in (-1, 1):
        m.limb([plus(p, (s*r*.4, length*.35, -length*.35)), plus(p, (s*r*.9, length*.4, -length*.7)), plus(p, (s*r*1.3, length*.5, -length*.95))],
               [r*.5, r*.55, r*.05], c, t, sides=5)


def horns(m, at, curve, r, c, t, glow=False, sides=6):
    for s in (-1, 1):
        pts = [(s*(at[0]+x), at[1]+y, at[2]+z) for x, y, z in curve]
        n = len(pts)
        m.limb(pts, [r*(1-i/(n-.6)) if i < n-1 else r*.15 for i in range(n)], c, t, glow=glow, sides=sides)


def mane(m, a, b, n, length, c, t, glow=False):
    """Overlapping locks falling to one side, with a forelock."""
    for i in range(n):
        k = i/(n-1)
        p = tuple(a[j]+(b[j]-a[j])*k for j in range(3))
        ln = length*(.8+.45*math.sin(k*math.pi))
        for q, dx in enumerate((-.4, .15, .75)):
            m.limb([plus(p, (0, 0, -.02)), plus(p, (dx*ln*.5, ln*.22, ln*.2)), plus(p, (dx*ln, ln*(.5+.1*q), -ln*(.15+.35*abs(dx))))],
                   [ln*.17, ln*.18, ln*.015], c, t, sides=5, glow=glow)


def wings(m, root, span, chord, c, t, tip, rise=48, open_=1.0):
    """Raised wings with three layers of overlapping feathers."""
    for s in (-1, 1):
        r = math.radians(rise)
        out = (s*math.cos(r), .22, math.sin(r))
        out = unit(out)
        down = unit((s*.16, .72, -.68))
        nrm = unit(cross(out, down))
        a = (s*root[0], root[1], root[2])
        def edge(k):          # leading edge: rises, then arcs back
            return plus(a, plus(scaled(out, span*.66*math.sin(k*1.45)), scaled(down, chord*(.05-.3*math.sin(k*3.0)))))
        m.limb([edge(k/5) for k in range(6)], [.11, .1, .085, .07, .05, .02], c, t, sides=6)
        for layer, (n, ln, wd, off) in enumerate(((11, 1.0, .25, 0), (10, .62, .22, .025), (9, .34, .2, .05))):
            for i in range(n):
                k = i/(n-1)
                th = math.radians(-8 + 84*k**1.15*open_)
                d = plus(scaled(down, math.cos(th)), scaled(out, math.sin(th)))
                L = chord*ln*(.78+.62*k)
                p = plus(edge(k), scaled(nrm, off*s))
                q = plus(p, scaled(d, L))
                side = cross(d, nrm)
                m.leaf(p, q, wd*chord, (mix(c, t, .15), mix(c, t, .55), t)[layer], (tip, mix(t, tip, .25), t)[layer], lift=.03, side=side)


def feet(m, x, y, z, c):
    for s in (-1, 1):
        m.tube((s*x, y, z), (s*x, y, .03), .024, .017, c, sides=5)
        for dx in (-.05, 0, .05):
            m.tube((s*x, y, .02), (s*x+dx, y-.09, .012), .016, .008, c, sides=4)
        m.tube((s*x, y, .02), (s*x, y+.05, .012), .014, .007, c, sides=4)


# -- farm -------------------------------------------------------------------
def chicken():
    m = Model("chicken")
    feet(m, .075, .02, .2, "#FF9A2E")
    m.loft([((0, -.23, .36), .06, .07), ((0, -.17, .33), .16, .16), ((0, -.03, .31), .2, .19), ((0, .11, .34), .16, .16), ((0, .24, .45), .06, .08)], 10, "#D8602E", "#FFD08A")
    m.loft([((0, -.12, .4), .14, .14), ((0, -.17, .53), .105, .11), ((0, -.18, .63), .105, .11), ((0, -.17, .7), .05, .055)], 9, "#F09A4A", "#FFF0CC")
    m.loft([((0, -.27, .61), .042, .034), ((0, -.33, .6), .03, .024), ((0, -.375, .585), 0, 0)], 6, "#FF8A1E", "#FFC04A")
    for k, h in enumerate((.075, .095, .07)):
        m.ball((0, -.225+.06*k, .72-.008*k), (.022, .038, h*.62), "#D0142E", "#FF5A4A", sides=6)
    for s in (-1, 1):
        m.ball((s*.025, -.275, .535), (.02, .02, .036), "#E0203A", sides=6)
        m.leaf((s*.17, -.14, .4), (s*.2, .17, .37), .22, "#A83A1E", "#FFB05A", lift=.02, side=(0, .3, 1))
        m.leaf((s*.185, -.1, .37), (s*.2, .1, .31), .14, "#FFB05A", "#FFE0A0", lift=.02, side=(0, .3, 1))
    for k in range(7):
        a = (k-3)*.2
        m.limb([(0, .2, .42), (math.sin(a)*.09, .32, .58), (math.sin(a)*.17, .43+.03*abs(k-3), .6-.035*abs(k-3))], [.035, .045, .006], "#0A4F5A", "#4AE0B0", sides=5)
    eyes(m, .088, -.225, .645, .03, look=(.85, -.5, .1))
    blush(m, .092, -.235, .59, .02)
    return m


def goose():
    m = Model("goose")
    feet(m, .09, .03, .2, "#FF8A2E")
    m.loft([((0, -.33, .42), .07, .08), ((0, -.24, .37), .18, .18), ((0, 0, .34), .23, .2), ((0, .22, .38), .17, .15), ((0, .42, .48), .04, .04)], 10, "#A8B4E0", "#FFFFFF")
    m.limb([(0, -.22, .42), (0, -.33, .6), (0, -.3, .8), (0, -.3, .95)], [.14, .075, .062, .08], "#C8D4F0", "#FFFFFF", sides=8)
    m.ball((0, -.32, .99), (.092, .105, .092), "#F0F4FF", "#FFFFFF", sides=9)
    m.loft([((0, -.395, .97), .05, .038), ((0, -.47, .955), .045, .022), ((0, -.525, .95), .03, .012)], 7, "#FF7A1E", "#FFB04A")
    for s in (-1, 1):
        for j, (dz, ln) in enumerate(((.06, .4), (0, .34), (-.05, .26))):
            m.leaf((s*.2, -.17+.04*j, .42+dz), (s*.17, -.15+ln+.12, .46+dz*1.2), .15, "#8A9ADA", "#FFFFFF", lift=.03, side=(s*.35, 0, 1))
    m.box((0, -.315, .72), (.16, .16, .035), "#1FA0B0")
    m.ball((0, -.41, .7), .025, "#FFC83D", sides=6)
    eyes(m, .076, -.365, 1.01, .027, look=(.85, -.5, .1))
    blush(m, .08, -.375, .955, .018)
    return m


def goat():
    m = Model("goat")
    p = quad(m, .85, .38, .4, .4, (.1, .42), (.25, .135), ("#B89078", "#FFF4E0"), ("#5A3A44", "#E8D0B8"), legr=.045, muzzle="#FFD8C8",
             iris="#E0962E", pupil=(.78, .42), cheeks=BLUSH, eye=1.05)
    x, y, z = p["N"]
    horns(m, (.055, y+.03, z+.13), [(0, 0, 0), (.02, .05, .13), (.04, .16, .22), (.06, .29, .22), (.07, .36, .13)], .046, "#5A4458", "#E8C898")
    flop(m, (.115, y+.03, z+.07), .2, .05, "#8A5A4A", "#F0CDB4")
    for k in range(3):
        m.loft([(plus(p["tip"], ((k-1)*.022, .06, -.05)), .025, .025), (plus(p["tip"], ((k-1)*.012, .04, -.2+.03*abs(k-1))), 0, 0)], 5, "#E8D8D0", "#FFFFFF")
    for k in range(3):
        m.loft([((( k-1)*.03, y-.05, z+.13), .03, .03), (((k-1)*.05, y-.13, z+.1), 0, 0)], 5, "#FFFFFF")
    r = p["rump"]
    m.loft([(r, .035, .03), (plus(r, (0, .06, .08)), .045, .03), (plus(r, (0, .07, .19)), 0, 0)], 6, "#E8D0B8", "#FFFFFF")
    return m


def sheep(name="sheep", wool=("#C4B4E4", "#FFFEF6"), skin=("#4A3040", "#8A6668"), horn=None, sparkle=None):
    m = Model(name)
    p = quad(m, .8, .32, .36, .36, (.16, .22), (.2, .125), skin, legr=.045, muzzle="#C89A98", iris="#8A4A2E", cheeks="#E07A8A", eye=1.1)
    z, n = p["z"]+.03, 46
    for i in range(n):          # fleece: small puffs spread evenly over an egg shape
        u = 1-2*(i+.5)/n
        a = i*2.39996
        q = math.sqrt(1-u*u)
        x, y, zz = .28*q*math.cos(a), .43*u, .25*q*math.sin(a)
        m.ball((x, y+.03, z+zz), .115+.02*((i*7) % 3), mix(wool[0], wool[1], .5+zz*1.6), mix(wool[0], wool[1], .85+zz), sides=7, rough=.05)
    y, h = p["N"][1], p["N"][2]
    for dx, dy, dz, r in ((0, .02, .15, .08), (-.07, .04, .12, .065), (.07, .04, .12, .065), (0, -.05, .135, .055)):
        m.ball((dx, y+dy, h+dz), r, *wool, sides=7, rough=.05)
    flop(m, (.11, y+.02, h+.05), .15, .045, *skin)
    m.ball(plus(p["rump"], (0, .1, .0)), .07, *wool, sides=7)
    if horn:
        for s in (-1, 1):
            pts, rad = [], []
            for k in range(11):
                a = .5+k*.52
                rr = .15*(1-k*.045)
                pts.append((s*(.12+.017*k), y+.08-rr*math.cos(a)*.9, h+.05+rr*math.sin(a)))
                rad.append(.056*(1-k/11.5))
            m.limb(pts, rad, *horn, sides=6, vary=.12)
    if sparkle:
        for k in range(16):
            u, a = 1-2*(k+.5)/16, k*2.4
            q = math.sqrt(1-u*u)
            m.ball((.4*q*math.cos(a), .52*u+.03, z+.05+.35*abs(q*math.sin(a))), .02, sparkle, sides=5, glow=True)
    return m


def pig():
    m = Model("pig")
    p = quad(m, .86, .19, .52, .5, (.08, .05), (.24, .19), ("#E8687E", "#FFC8C0"), hoof="#8A3A50", muzzle="#FF8AA0", legr=.062, drop=.15,
             belly=1.12, iris="#4A2A6A", cheeks="#FF6A8A", snout=1.05)
    x, y, z = p["N"]
    for s in (-1, 1):
        m.loft([((s*.11, y+.03, z+.16), .065, .03), ((s*.17, y-.02, z+.27), .06, .026), ((s*.175, y-.13, z+.23), 0, 0)], 6, "#D8506E", "#FFB0B0")
    r = p["rump"]
    pts = [plus(r, (.045*math.cos(k*1.05), .04+.02*k, .02+.045*math.sin(k*1.05))) for k in range(9)]
    m.limb(pts, [.024-.002*k for k in range(9)], "#E8687E", "#FFB0B0", sides=5)
    return m


def cow():
    m = Model("cow")
    patch = lambda v: "#FFF6EA" if math.sin(v[1]*4.3+1.2)+math.cos(v[0]*6+v[2]*4) > .15 else "#A03E2C"
    p = quad(m, 1.45, .5, .74, .74, (.16, .3), (.42, .24), (patch, None), ("#8A3A2E", "#FFEEDC"), muzzle="#FFB4A8", legr=.09, belly=1.08,
             iris="#5A2A1E", cheeks=BLUSH, socks="#FFF6EA", snout=1.25, drop=.4)
    x, y, z = p["N"]
    horns(m, (.12, y+.08, z+.21), [(0, 0, 0), (.12, 0, .03), (.2, -.03, .13), (.18, -.05, .24)], .05, "#E0B880", "#FFFDF0")
    flop(m, (.22, y+.1, z+.12), .24, .085, "#8A3A2E", "#E89A80")
    for k in range(5):
        m.loft([(((k-2)*.045, y, z+.24), .045, .045), (((k-2)*.075, y-.13, z+.17), 0, 0)], 5, "#FFF6EA")
    m.loft([((0, .36, .62), .13, .13), ((0, .36, .48), .19, .17), ((0, .36, .4), .11, .1)], 9, "#FF8A98", "#FFC0B8")
    r = p["rump"]
    m.limb([r, plus(r, (0, .1, -.12)), plus(r, (0, .09, -.55))], [.04, .032, .024], "#A03E2C", sides=6)
    m.limb([plus(r, (0, .09, -.5)), plus(r, (0, .1, -.63)), plus(r, (0, .08, -.78))], [.035, .06, .005], DARK, "#6A3A4A", sides=6)
    m.ring((0, y+.17, z-.2), .2, .026, "#1FA0B0", 10)          # collar and bell
    m.loft([((0, y-.05, z-.25), .035, .035), ((0, y-.05, z-.33), .075, .075)], 8, "#E09A1E", "#FFE27A")
    return m


def horse(name="horse", c=("#8A3420", "#F09A4A"), hair=("#2E1636", "#8A4058"), size=1.0, legc=None, iris="#5A2A1E",
          glow=None, donkey=False, blaze="#FFF6E8", socks="#FFF6E8"):
    m = Model(name)
    L = 1.38*size
    p = quad(m, L, (.72 if not donkey else .6)*size, .56*size, .58*size, (.3*size, .68*size), (.42*size, .19*size), c,
             legc or (mix(c[0], hair[0], .5), c[1]), legr=.062*size, neckr=(.17*size, .28*size), drop=.7, iris=iris, glow=glow,
             muzzle="#FFF0E0" if donkey else mix(c[0], "#FFC8B0", .45), socks=socks, cheeks=None if glow else mix(BLUSH, c[1], .35))
    x, y, z = p["N"]
    if donkey:
        ear(m, (.1*size, y+.09, z+.15*size), (.2*size, y+.13, z+.66*size), .085*size, *c, "#FFC8B8")
        for i in range(9):
            k = i/8
            q = (0, y+.06+(-L*.3-y)*k, z+.18*size+(p["z"]+.28*size-z-.12*size)*k)
            m.loft([(q, .035, .05), (plus(q, (0, .05, .13)), 0, 0)], 5, *hair)
        r = p["rump"]
        m.limb([r, plus(r, (0, .08, -.08)), plus(r, (0, .08, -.34))], [.03, .024, .018], *c)
        m.limb([plus(r, (0, .08, -.3)), plus(r, (0, .09, -.42)), plus(r, (0, .07, -.54))], [.03, .05, .004], *hair, sides=6)
        m.box((0, -.02, p["z"]+.27*size), (.09, L*.75, .04), hair[0])
        m.loft([((0, -.12*L, p["z"]+.02), .3*size, .315*size), ((0, .16*L, p["z"]+.02), .29*size, .31*size)], 10, "#C03A4A", "#FFB04A", phase=.5)
        for s in (-1, 1):
            m.loft([((s*.27, .02, p["z"]-.22), .1, .13), ((s*.29, .02, p["z"]+.06), .12, .15)], 8, "#8A4A20", "#F0B45A")
        return m, p
    ear(m, (.085*size, y+.09, z+.16*size), (.12*size, y+.09, z+.36*size), .055*size, *c, mix(c[1], "#FFC8B0", .6))
    if blaze:
        m.loft([((0, y-.155*size, z+.15*size), .035*size, .03*size), ((0, y-.3*size, z-.0*size), .045*size, .035*size), ((0, y-.4*size, z-.13*size), .02*size, .02*size)], 6, blaze)
    mane(m, (0, y+.03, z+.2*size), (0, -L*.3, p["z"]+.34*size), 8, .24*size, *hair, glow=bool(glow))
    for dx in (-.05, .02, .07):
        m.limb([(dx*size*.5, y+.02, z+.21*size), (dx*size, y-.13*size, z+.2*size), (dx*size*1.5, y-.22*size, z+.09*size)], [.035*size, .035*size, .003], *hair, glow=bool(glow))
    tail(m, p["rump"], .62*size, .085*size, *hair)
    return m, p


def donkey():
    return horse("donkey", ("#6A6488", "#C8C0D4"), ("#2A2038", "#5A4A62"), .78, donkey=True, socks="#F4ECE4")[0]


def dog():
    m = Model("dog")
    p = quad(m, .62, .27, .29, .3, (.08, .27), (.2, .145), ("#C0662E", "#FFD492"), ("#C0662E", "#FFE8C0"), hoof="#FFF6E8", muzzle="#FFF6E8",
             legr=.045, drop=.28, iris="#6A3A1E", cheeks=BLUSH, eye=1.12, socks="#FFF6E8")
    x, y, z = p["N"]
    m.ball(plus(p["tip"], (0, -.035, .05)), (.04, .035, .03), DARK, "#5A4A6A", sides=7)
    m.loft([(plus(p["tip"], (0, .02, -.055)), .026, .012), (plus(p["tip"], (0, -.045, -.1)), .022, .01)], 6, "#FF6A8A", "#FF9AB0")
    flop(m, (.1, y+.03, z+.13), .19, .062, "#7A3420", "#C8703A")
    m.ring((0, y+.09, z-.13), .125, .02, "#1FA0B0", 9)
    m.ball((0, y-.05, z-.16), .025, "#FFC83D", sides=6)
    r = p["rump"]
    m.limb([r, plus(r, (0, .08, .08)), plus(r, (0, .08, .22)), plus(r, (0, -.02, .28))], [.04, .055, .05, .006], "#C0662E", "#FFF6E8", sides=7)
    return m


def cat():
    m = Model("cat")
    stripe = lambda v: "#C0501E" if math.sin(v[1]*36) > .35 else "#FFA644"
    p = quad(m, .36, .135, .175, .18, (.035, .13), (.09, .105), (stripe, None), ("#F08A2E", "#FFC070"), hoof="#FFF6E8", muzzle="#FFF6E8",
             legr=.027, drop=.35, stride=.015, iris="#5AE07A", pupil=(.42, .85), cheeks=BLUSH, eye=1.18, snout=1.15)
    x, y, z = p["N"]
    ear(m, (.062, y+.01, z+.08), (.088, y+.01, z+.2), .05, "#D8662A", "#FFB05A", "#FFA0A0")
    m.ball(plus(p["tip"], (0, -.022, .03)), (.014, .012, .01), "#FF6A8A", sides=6)
    for s in (-1, 1):
        for k in (-1, 0, 1):
            m.tube(plus(p["tip"], (s*.035, .0, .005)), plus(p["tip"], (s*.15, .02, .012+.025*k)), .0025, .001, "#FFFFFF", sides=3)
    r = p["rump"]
    m.limb([r, plus(r, (0, .08, .02)), plus(r, (.0, .15, .1)), plus(r, (.02, .13, .22)), plus(r, (.05, .07, .27)), plus(r, (.07, .08, .22))],
           [.026, .028, .03, .03, .026, .01], "#E8782A", "#FFD08A", sides=7)
    return m


def bee():
    m = Model("bee")
    stripe = lambda v: "#3A2038" if int((v[1]+.2)/.062) % 2 else "#FFBE2E"
    m.loft([((0, -.17+.062*k, .32), r, r*.98) for k, r in enumerate((.09, .135, .15, .145, .12, .075, 0))], 11, stripe, patchy=True, vary=.06)
    m.ball((0, -.2, .335), .115, "#FFC84A", "#FFE99A", sides=10)
    for k in range(9):
        a = k*.7
        m.ball((.1*math.cos(a), -.115, .325+.1*math.sin(a)), .034, "#FFE9B0", "#FFFFFF", sides=6)
    eyes(m, .085, -.255, .35, .042, look=(.62, -.75, .1))
    blush(m, .082, -.27, .295, .022)
    for s in (-1, 1):
        m.leaf((s*.05, -.04, .45), (s*.3, .05, .6), .2, "#9AE8F8", "#FFFFFF")
        m.leaf((s*.05, .03, .44), (s*.22, .19, .52), .14, "#9AE8F8", "#FFFFFF")
        m.limb([(s*.04, -.25, .43), (s*.06, -.3, .52), (s*.09, -.36, .54)], [.009, .008, .007], DARK, sides=4)
        m.ball((s*.092, -.365, .545), .02, "#FFBE2E", sides=6)
    return m


# -- myth -------------------------------------------------------------------
def winged_horse():
    m, p = horse("winged_horse", ("#B8A4F0", "#FFFFFF"), ("#FF6AA0", "#FFD88A"), legc=("#A494EA", "#FFFFFF"), iris="#6A3AE0", blaze="#FFE0A0", socks="#FFE0A0")
    wings(m, (.2, -.24, p["z"]+.2), 2.1, 1.05, "#8A7AF4", "#FFFFFF", "#FF9AC8")
    return m


def arion_descendant():
    """Dark storm-blue, with a mane of light: Demeter's gold in Poseidon's sea."""
    m, p = horse("arion_descendant", ("#10144A", "#3A70DA"), ("#22E0E6", "#22E0E6"), 1.08, ("#0A0A2E", "#2A4AA8"), glow="#FFC83D", blaze=None, socks=None)
    for sx in (-1, 1):       # wheat-gold bands above each hoof
        for y0 in (-.55, .56):
            m.ring((sx*.2, y0-.02*sx*(1 if y0 < 0 else -1), .2), .085, .018, "#FFC83D", 8, glow=True)
        for k in range(5):   # an ear of wheat on the shoulder
            m.leaf((sx*.31, -.36+.012*k, p["z"]-.1+.06*k), (sx*.33, -.42 if k % 2 else -.27, p["z"]-.02+.06*k), .05, "#FFC83D", glow=True, side=(0, 1, .3))
    return m


def hippocampus():
    m = Model("hippocampus")
    c = ("#0F6AA0", "#6AF4D4")
    m.loft([((0, -.58, .98), .14, .18), ((0, -.45, .92), .28, .33), ((0, -.1, .82), .32, .35), ((0, .3, .68), .27, .28), ((0, .7, .5), .2, .2),
            ((0, 1.08, .42), .14, .14), ((0, 1.38, .58), .1, .1), ((0, 1.52, .86), .07, .07), ((0, 1.48, 1.12), .035, .035)], 10, *c)
    m.loft([((0, -.45, 1.0), .19, .27), ((0, -.62, 1.28), .15, .19), ((0, -.72, 1.55), .13, .15)], 9, *c)
    m.loft([((0, -.58, 1.62), .08, .09), ((0, -.7, 1.66), .175, .18), ((0, -.84, 1.66), .19, .185), ((0, -.98, 1.54), .135, .13), ((0, -1.12, 1.4), .1, .085), ((0, -1.17, 1.36), .06, .05)],
           10, *c, phase=.5)
    eyes(m, .158, -.88, 1.68, .066, "#2E6AE0")
    blush(m, .15, -.95, 1.57, .035, "#FF8AA0")
    for s in (-1, 1):        # fin ears
        for k in range(3):
            m.leaf((s*.12, -.7, 1.76), (s*(.3+.06*k), -.55+.04*k, 1.98-.12*k), .11, "#FF6A8A", "#FFD27A")
    for k in range(9):       # sail along the neck
        t = k/8
        a = (0, -.6+t*.42, 1.8-t*.62)
        m.leaf(a, plus(a, (0, .3, .22-.06*t)), .18, "#FF5A7A", "#FFD98A", side=(0, -.6, .8))
    for s in (-1, 1):
        m.limb([(s*.17, -.42, .85), (s*.23, -.78, .74), (s*.21, -.93, .46)], [.12, .08, .045], *c, sides=7)
        for k in range(5):
            m.leaf((s*.21, -.93, .47), (s*(.12+.1*k), -1.14+.06*k, .2), .12, "#FF6A8A", "#FFD98A")
        for k in range(6):
            m.leaf((0, 1.49, 1.08), (s*(.12+.16*k), 1.6-.04*k, 1.82-.17*k), .22, "#1F9AC0", "#FF9AB0", side=(s*.5, 0, .5))
        for k in range(4):
            m.leaf((s*.28, -.05+.06*k, .85), (s*(.8-.07*k), .25+.17*k, 1.08-.1*k), .2, "#1F9AC0", "#FFC0A8")
        for k in range(10):  # scales catching the light
            m.ball((s*(.31-.012*k), -.2+.1*k, .74-.03*k+.09*(k % 2)), (.02, .05, .045), "#A8FFF0", sides=6)
    return m


def golden_ram():
    return sheep("golden_ram", ("#D8801E", "#FFF08A"), ("#6A2E3E", "#C07A5A"), ("#5A2A7A", "#FFB8D0"), "#FFF0A0")


def ceryneian_hind():
    m = Model("ceryneian_hind")
    p = quad(m, 1.05, .68, .37, .4, (.16, .56), (.27, .15), ("#C8623C", "#FFDCAA"), ("#A04A3A", "#FFE8D0"), hoof="#E0A62E", legr=.042,
             muzzle="#FFF0E0", iris="#7A2E4A", cheeks=BLUSH, eye=1.15, socks="#FFF0E0")
    x, y, z = p["N"]
    ear(m, (.11, y+.06, z+.1), (.32, y+.1, z+.22), .07, "#C8623C", "#FFDCAA", "#FFB8B0")
    gold = "#FFC83D"
    at = (.06, y+.04, z+.15)
    horns(m, at, [(0, 0, 0), (.1, .1, .2), (.25, .12, .4), (.33, .04, .62), (.27, -.05, .8)], .032, gold, None, glow=True)
    for a, b in (((.1, .1, .2), (.06, -.08, .4)), ((.19, .11, .33), (.42, .14, .4)), ((.29, .08, .5), (.5, .06, .62)), ((.33, .04, .62), (.44, -.04, .82))):
        horns(m, at, [a, b], .023, gold, None, glow=True)
    m.ball(plus(p["tip"], (0, -.03, .05)), (.035, .03, .026), DARK, "#5A4A6A", sides=7)
    for k in range(18):
        s = (-1)**k
        yy = -.34+(k//2)*.09
        m.ball((s*(.1+.06*(k//2 % 2)), yy, p["z"]+.17-.05*(k//2 % 2)), (.026, .026, .014), "#FFF8E0", sides=6)
    r = p["rump"]
    m.loft([(r, .05, .04), (plus(r, (0, .07, .06)), .065, .04), (plus(r, (0, .1, .17)), 0, 0)], 7, "#FFFFFF")
    return m


def griffin():
    m = Model("griffin")
    c = ("#C06A2A", "#FFCE6A")
    p = quad(m, 1.18, .5, .5, .52, (.12, .52), (.12, .22), c, hoof="#FFA01E", muzzle="#FFF4E0", legr=.08, eye=.02)
    x, y, z = p["N"]
    for ring, (rz, rr, ln) in enumerate(((-.34, .24, .3), (-.24, .22, .27), (-.14, .2, .24))):      # ruff
        for k in range(12):
            a = 2*math.pi*(k+.5*ring)/12
            q = (rr*.8*math.cos(a), y+.12+rr*.8*math.sin(a), z+rz+.14)
            m.leaf(q, (rr*1.35*math.cos(a), y+.12+rr*1.35*math.sin(a), z+rz+.14-ln), .15, "#FFFFFF", mix("#FFE8C0", "#E8A05A", ring/3), side=(-math.sin(a), math.cos(a), 0))
    m.loft([((0, y+.2, z+.02), .13, .13), ((0, y+.08, z+.06), .225, .22), ((0, y-.08, z+.07), .235, .225), ((0, y-.2, z+.04), .16, .15)], 10, "#FFE8C8", "#FFFFFF", phase=.5)
    m.loft([((0, y-.17, z+.04), .11, .1), ((0, y-.3, z+.05), .075, .075), ((0, y-.39, z-.01), .035, .045), ((0, y-.39, z-.12), 0, 0)], 7, "#E87A1E", "#FFD04A")
    eyes(m, .195, y-.13, z+.1, .072, "#FF9A2E", pupil=(.6, .66), look=(.78, -.62, .08))
    for s in (-1, 1):        # tufted ears
        m.loft([((s*.13, y+.05, z+.2), .06, .04), ((s*.2, y+.1, z+.35), .05, .03), ((s*.24, y+.17, z+.52), 0, 0)], 6, "#C06A2A", "#FFE8B0")
    wings(m, (.2, -.2, p["z"]+.2), 2.0, 1.1, "#9A3440", "#FFC060", "#1FB0A8")
    r = p["rump"]
    m.limb([r, plus(r, (0, .25, -.12)), plus(r, (0, .48, .0)), plus(r, (0, .55, .25))], [.05, .042, .035, .03], *c, sides=6)
    for k in range(5):
        a = k*1.257
        m.leaf(plus(r, (0, .55, .22)), plus(r, (.13*math.cos(a), .58+.13*math.sin(a), .46)), .11, "#9A3440", "#FFC060")
    return m


def bronze_bull():
    m = Model("bronze_bull")
    p = quad(m, 1.55, .56, .86, .9, (.16, .2), (.42, .29), ("#6A2E2A", "#F0A044"), ("#3E1C2C", "#D07A36"), hoof="#2A1230", muzzle="#FFD07A",
             legr=.13, glow="#FF7A2E", snout=1.2, drop=.35, eye=.95)
    x, y, z = p["N"]
    horns(m, (.18, y+.08, z+.24), [(0, 0, 0), (.2, 0, .02), (.36, -.06, .16), (.4, -.14, .36), (.33, -.2, .52)], .085, "#FFC040", "#FFF6CC", sides=8)
    flop(m, (.27, y+.1, z+.14), .22, .08, "#8A3E2A", "#F0A044")
    for y0 in (-.42, 0, .42):     # riveted seams with furnace light between the plates
        m.loft([((0, y0-.022, p["z"]-.02), .47, .485), ((0, y0+.022, p["z"]-.02), .47, .485)], 10, "#FF6B35", phase=.5, glow=True)
        for a in range(-2, 3):
            m.ball((.44*math.sin(a*.55), y0+.1, p["z"]+.45*math.cos(a*.55)), .03, "#FFF0B0", sides=6)
    m.ring((0, p["tip"][1]-.09, p["tip"][2]-.13), .1, .02, "#FFD04A", 10, "y")
    tail(m, p["rump"], .6, .05, "#6A2E2A", "#F0A044")
    for s in (-1, 1):
        m.tube((s*.2, .28, p["z"]+.35), (s*.24, .38, p["z"]+.74), .06, .07, "#4A2430", "#D07A36", sides=8)
        m.ring((s*.24, .38, p["z"]+.74), .07, .018, "#FFD04A", 8)
        m.ball((s*.24, .38, p["z"]+.75), .05, "#FF6B35", sides=6, glow=True)
    return m


def moon_hare():
    m = Model("moon_hare")
    c = ("#7A86E0", "#F6FAFF")
    m.loft([((0, -.2, .28), .07, .09), ((0, -.13, .24), .14, .16), ((0, .02, .24), .185, .19), ((0, .16, .22), .18, .18), ((0, .27, .19), .09, .1)], 10, *c)
    m.loft([((0, -.09, .47), .08, .08), ((0, -.16, .48), .145, .14), ((0, -.26, .47), .15, .14), ((0, -.35, .44), .1, .09), ((0, -.39, .43), .05, .04)], 10, *c, phase=.5)
    ear(m, (.06, -.17, .56), (.15, -.02, .98), .07, *c, "#FFB8D8")
    eyes(m, .118, -.285, .495, .052, "#3A8AF0", look=(.75, -.65, .1))
    blush(m, .11, -.325, .425, .025, "#FF9AC0")
    m.ball((0, -.4, .455), (.018, .014, .013), "#FF7AA8", sides=6)
    m.ball((0, -.2, .27), (.1, .07, .1), "#FFFFFF", sides=8, rough=.1)
    for s in (-1, 1):
        m.limb([(s*.08, -.16, .22), (s*.085, -.2, .1), (s*.085, -.24, .025)], [.05, .036, .034], *c, sides=6)
        m.ball((s*.14, .12, .14), (.085, .14, .13), *c, sides=8)
        m.loft([((s*.15, .18, .035), .045, .035), ((s*.15, 0, .035), .05, .035), ((s*.15, -.08, .03), .03, .025)], 7, *c)
    m.ball((0, .31, .24), .075, "#E8F0FF", "#FFFFFF", sides=8, rough=.12)
    for k in range(9):          # crescent on the flank
        a = math.pi*(.5+k/8)
        for s in (-1, 1):
            m.ball((s*(.2-.02*abs(k-4)/4), .08+.075*math.cos(a), .28+.075*math.sin(a)), .012+.008*(1-abs(k-4)/4), "#C8F4FF", sides=5, glow=True)
    return m


def ember_salamander():
    m = Model("ember_salamander")
    c = ("#3A1428", "#C0443A")
    path = [((.1, -.6, .16), .05, .035), ((.09, -.55, .17), .13, .08), ((.07, -.43, .19), .165, .115), ((.03, -.3, .17), .11, .085), ((-.02, -.14, .17), .145, .11),
            ((-.01, .08, .17), .15, .115), ((.04, .3, .14), .105, .08), ((.15, .55, .1), .072, .055), ((.13, .8, .08), .045, .038), ((.0, 1.0, .09), .025, .02), ((-.1, 1.06, .11), 0, 0)]
    m.loft(path, 10, *c)
    for i, ((x, y, z), a, b) in enumerate(path[2:-2]):
        m.limb([(x, y-.03, z+b*.8), (x, y+.02, z+b+.09), (x, y+.09, z+b+.15*(1-i*.08))], [.05, .04, .004], "#FF7A1E", glow=True, sides=5)
        for s in (-1, 1):
            m.ball((x+s*a*.72, y+.05, z+b*.62), .024, "#FFC83D", sides=6, glow=True)
    for s in (-1, 1):
        for y in (-.18, .2):
            m.limb([(s*.1, y, .15), (s*.26, y-.05, .15), (s*.3, y-.09, .03)], [.055, .044, .036], *c, sides=6)
            for t in (-.05, 0, .05):
                m.tube((s*.3, y-.09, .025), (s*.32+t, y-.18, .015), .017, .013, "#FF9A3A", sides=5)
        n = unit((s*.7, -.4, .6))
        q = (.07+s*.115, -.47, .27)
        m.ball(q, .062, *c, sides=8)
    big = Model("e")
    eyes(big, .135, -.49, .29, .052, "#FFB02E", look=(.72, -.5, .42), pupil=(.5, .72))
    m.put(big, (.07, 0, 0))
    ch = Model("c")
    blush(ch, .145, -.53, .19, .024, "#FF8A5A")
    m.put(ch, (.08, 0, 0))
    return m


def two_headed_hound():
    m = Model("two_headed_hound")
    c = ("#3A1A4E", "#A83A62")
    z = .62
    body = Model("t")
    p = quad(body, 1.0, .46, .5, .5, (-.2, .05), (.08, .1), c, legr=.075, eye=.01, hoof="#1E1230")
    m.put(body)
    z = p["z"]
    for turn, dx in ((30, .15), (-30, -.15)):
        hd = Model("n%d" % turn)
        hd.loft([((0, .12, -.12), .2, .22), ((0, -.08, .1), .165, .18), ((0, -.2, .3), .14, .15)], 9, *c)
        hd.loft([((0, -.06, .36), .09, .1), ((0, -.14, .38), .19, .19), ((0, -.28, .37), .195, .185), ((0, -.4, .3), .13, .115), ((0, -.54, .26), .1, .085), ((0, -.59, .26), .06, .05)], 10, *c, phase=.5)
        hd.ball((0, -.6, .31), (.045, .035, .032), DARK, "#6A4A7A", sides=7)
        eyes(hd, .165, -.33, .43, .06, glow="#FF4A8E")
        if turn > 0:         # one head alert, one soppy
            ear(hd, (.11, -.13, .52), (.15, -.08, .76), .075, c[0], c[1], "#FF7AA0")
        else:
            flop(hd, (.13, -.14, .51), .2, .07, c[0], c[1])
            hd.loft([((0, -.55, .2), .035, .014), ((0, -.62, .1), .03, .012)], 6, "#FF6A8A", "#FFA0B8")
        for s in (-1, 1):
            hd.loft([((s*.055, -.55, .215), .016, .016), ((s*.055, -.56, .14), 0, 0)], 5, "#FFF6E0")
        hd.ring((0, -.07, .14), .175, .024, "#FFC83D", 9)
        m.put(hd, (dx, -.36, z+.1), turn)
    for k in range(6):
        q = (0, -.25+k*.13, z+.22)
        m.limb([q, plus(q, (0, .03, .12)), plus(q, (0, .1, .19))], [.055, .04, .004], "#1E1230", "#FF4A8E", sides=5)
    r = p["rump"]
    m.limb([r, plus(r, (0, .14, .06)), plus(r, (0, .2, .24)), plus(r, (0, .13, .38))], [.05, .06, .05, .006], *c, sides=7)
    return m


def underworld_moth():
    m = Model("underworld_moth")
    m.loft([((0, -.02, .5), .07, .07), ((0, .07, .49), .085, .08), ((0, .2, .46), .06, .055), ((0, .34, .42), 0, 0)], 9, "#6A5AB4", "#E8DCFF")
    m.ball((0, -.1, .53), (.1, .09, .09), "#C8B8F0", "#FFFFFF", sides=9)
    for k in range(10):
        a = k*.63
        m.ball((.075*math.cos(a), -.03, .52+.07*math.sin(a)), .034, "#E8DCFF", "#FFFFFF", sides=6)
    eyes(m, .072, -.15, .55, .04, "#8A3AE0", look=(.62, -.75, .12))
    blush(m, .068, -.17, .5, .018, "#FF9AC0")
    for s in (-1, 1):
        for k, (x, y, zz, w) in enumerate(((.62, -.26, .86, .3), (.66, -.06, .8, .3), (.56, .1, .7, .26))):
            m.leaf((s*.05, -.01, .54), (s*x, y, zz), w, "#5A36B0", "#E8B8FF", lift=.04)
        for k, (x, y, zz, w) in enumerate(((.42, .22, .64, .22), (.34, .36, .58, .2), (.2, .5, .5, .13))):
            m.leaf((s*.04, .05, .52), (s*x, y, zz), w, "#3A2A90", "#5CF0E0", lift=.04)
        m.ball((s*.42, -.1, .765), (.055, .055, .03), "#5CF0E0", sides=8, glow=True)
        m.ball((s*.27, .2, .625), (.035, .035, .02), "#FFC83D", sides=8, glow=True)
        m.limb([(s*.03, -.14, .6), (s*.08, -.23, .72), (s*.17, -.28, .75)], [.01, .009, .005], "#FFFFFF", sides=4)
        for k in range(4):
            m.leaf((s*(.06+.025*k), -.19-.025*k, .67+.025*k), (s*(.14+.02*k), -.18-.02*k, .66+.03*k), .025, "#E8DCFF", "#FFFFFF")
    return m


def glare(m, x, y, z, r, color, stalk=None, c=None):
    """Narrow burning eyes under a dark brow, for things that mean harm."""
    for s in (-1, 1):
        if stalk:
            m.tube((s*stalk[0], stalk[1], stalk[2]), (s*x, y+.03, z-.02), r*.6, r*.7, *c)
        m.ball((s*x, y, z), (r, r*.7, r*.62), color, sides=8, glow=True)
        m.ball((s*x*.96, y-r*.62, z), (r*.2, r*.16, r*.5), DARK, sides=6)                       # slit pupil
        brow = [(s*(x-r*1.2), y-r*.75, z+r*.25), (s*(x+r*1.25), y-r*.55, z+r*1.0), (s*(x+r*1.25), y+r*.5, z+r*1.05), (s*(x-r*1.2), y+r*.5, z+r*.45)]
        m.sheet(brow if s > 0 else brow[::-1], DARK, "#3A1428")


def stymphalian_bird():
    """One of the man-eating birds of Lake Stymphalos in Arcadia: bronze beak, and feathers it can throw."""
    m = Model("stymphalian_bird")
    c, bronze = ("#1E2A4A", "#5A7AA8"), ("#8A4A1E", "#FFC86A")
    m.loft([((0, .34, .62), .06, .08), ((0, .2, .66), .2, .2), ((0, -.02, .72), .25, .24), ((0, -.2, .82), .17, .17)], 9, *c)
    m.limb([(0, -.18, .84), (0, -.3, 1.08), (0, -.4, 1.3)], [.13, .09, .1], *c, sides=8)                       # long neck, stooped
    m.loft([((0, -.34, 1.3), .1, .1), ((0, -.44, 1.32), .12, .11), ((0, -.54, 1.3), .08, .07)], 8, *c)
    m.loft([((0, -.52, 1.3), .07, .06), ((0, -.72, 1.25), .05, .05), ((0, -.9, 1.12), .012, .02), ((0, -.9, 1.02), 0, 0)], 6, *bronze)   # hooked bronze beak
    glare(m, .085, -.5, 1.35, .04, "#FF3A1E")
    for k in range(5):                                                                                           # crest of bronze quills
        m.loft([((0, -.44+.05*k, 1.4), .02, .03), ((0, -.36+.09*k, 1.6-.03*k), 0, 0)], 4, *bronze)
    for s in (-1, 1):
        # Wings half raised, each feather a bronze blade.
        for k in range(7):
            a = .25 + .2*k
            root = (s*.2, .0+.03*k, .82)
            tip = (s*(.25+1.05*math.sin(a)), .1+.1*k, .8+.9*math.cos(a)*.8)
            m.loft([(root, .07, .02), (mix3(root, tip, .6), .085, .012), (tip, 0, 0)], 4, "#2A3A6A" if k % 2 else "#8A4A1E", "#FFD88A")
        m.limb([(s*.1, .05, .55), (s*.12, .0, .28), (s*.12, .02, .04)], [.05, .03, .028], "#C8902E", "#FFE0A0", sides=5)
        for a in (-.5, 0, .5):
            m.loft([((s*.12, .0, .03), .022, .02), ((s*.12+.16*math.sin(a), -.16*math.cos(a), .02), .014, .014), ((s*.12+.21*math.sin(a), -.21*math.cos(a), 0), 0, 0)], 4, "#2A0A1E", "#FFE0A0")
    for k in range(5):
        a = (k-2)*.3
        m.loft([((0, .3, .62), .05, .015), ((.3*math.sin(a), .62, .5), .06, .01), ((.45*math.sin(a), .85, .42), 0, 0)], 4, "#2A3A6A", "#FFD88A")
    return m


def mix3(a, b, t):
    return tuple(a[i] + (b[i]-a[i])*t for i in range(3))


def erymanthian_boar():
    """The great boar of Mount Erymanthos in Arcadia: a wall of bristle with tusks like scythes."""
    m = Model("erymanthian_boar")
    c = ("#2A1A2E", "#7A4A4A")
    m.loft([((0, .95, .9), .12, .2), ((0, .75, .95), .4, .48), ((0, .2, 1.05), .52, .6), ((0, -.35, 1.12), .56, .66), ((0, -.75, 1.0), .4, .5), ((0, -.95, .9), .22, .3)], 10, *c)
    m.loft([((0, -.85, .9), .3, .34), ((0, -1.15, .8), .27, .3), ((0, -1.45, .66), .17, .17), ((0, -1.6, .62), .13, .12)], 9, *c)      # low heavy head
    m.loft([((0, -1.58, .62), .135, .125), ((0, -1.64, .62), .12, .11)], 8, "#C87A7A", "#FFB0A0")
    for s in (-1, 1):
        m.ball((s*.05, -1.65, .63), (.025, .012, .035), DARK, sides=5)
        m.limb([(s*.14, -1.4, .56), (s*.3, -1.5, .62), (s*.34, -1.52, .86), (s*.24, -1.42, 1.02)], [.06, .055, .04, .004], "#E8DCC0", "#FFFFFF", sides=6)   # tusks
        m.loft([((s*.26, -.95, 1.12), .09, .03), ((s*.36, -.9, 1.34), 0, 0)], 5, *c)                                                     # ears
        for y, lz in ((-.6, 1.0), (.6, .95)):
            m.limb([(s*.3, y, lz-.3), (s*.33, y-.05, .36), (s*.31, y+.02, .08)], [.17, .1, .07], *c, sides=7)
            m.loft([((s*.31, y+.02, .09), .085, .09), ((s*.31, y, 0), .09, .1)], 6, DARK, "#4A3A4A")
    glare(m, .2, -1.2, .9, .05, "#FF5A1E")
    for k in range(14):                                                                                                                    # ridge of bristles
        y = -.95 + .14*k
        m.loft([((0, y, 1.5-.035*abs(k-4)), .05, .07), ((0, y+.1, 1.9-.05*abs(k-4)), 0, 0)], 4, "#1A0E1E", "#C85A3A")
    m.limb([(0, .95, .95), (0, 1.1, 1.0), (.05, 1.18, .8)], [.03, .02, .02], *c, sides=5)
    m.ball((.05, 1.18, .76), .05, "#1A0E1E", sides=6)
    return m


def lycaon_wolf():
    """King Lycaon of Arcadia as Zeus left him: a gaunt wolf that still stands like a man."""
    m = Model("lycaon_wolf")
    c, pale = ("#2A2438", "#8A86A8"), ("#6A6480", "#D8D4E8")
    m.loft([((0, .12, .78), .17, .14), ((0, .1, .95), .2, .17), ((0, .0, 1.25), .3, .23), ((0, -.12, 1.5), .34, .24), ((0, -.2, 1.66), .2, .16)], 10, *c)   # hunched chest
    m.ball((0, -.3, 1.36), (.2, .1, .26), *pale, sides=8)
    m.loft([((0, -.22, 1.66), .15, .15), ((0, -.34, 1.76), .2, .19), ((0, -.5, 1.74), .15, .14), ((0, -.7, 1.66), .08, .075), ((0, -.82, 1.63), .05, .045)], 9, *c)
    m.ball((0, -.84, 1.65), .04, DARK, sides=6)
    m.loft([((0, -.5, 1.64), .12, .03), ((0, -.76, 1.58), .06, .02)], 6, "#5A0E1E")                                # open jaw
    for s in (-1, 1):
        for k in range(3):
            m.loft([((s*(.09-.02*k), -.56-.08*k, 1.63), .016, .016), ((s*(.09-.02*k), -.56-.08*k, 1.56), 0, 0)], 4, "#FFFFFF")
        m.loft([((s*.13, -.3, 1.9), .07, .04), ((s*.17, -.26, 2.16), 0, 0)], 5, *c)                                 # ears
        # Long arms that reach the knee, ending in claws.
        m.limb([(s*.32, -.1, 1.52), (s*.46, -.06, 1.16), (s*.42, -.3, .86)], [.11, .08, .07], *c, sides=7)
        for a in (-.4, 0, .4):
            m.loft([((s*.42+.06*a, -.32, .86), .028, .028), ((s*.42+.16*a, -.46, .72), 0, 0)], 4, "#E8DCC0", "#FFFFFF")
        # Dog-legged hind legs.
        m.limb([(s*.14, .1, .82), (s*.2, -.14, .52), (s*.18, .1, .26), (s*.18, -.02, .06)], [.14, .1, .06, .05], *c, sides=7)
        m.loft([((s*.18, .02, .05), .06, .05), ((s*.18, -.24, .04), .05, .035)], 6, *c)
    glare(m, .11, -.5, 1.8, .042, "#C8F03A")
    for k in range(9):                                                                                              # hackles down the spine
        z = 1.72 - .1*k
        y = .0 + .06*math.sin(k*.5) + .1
        m.loft([((0, y, z), .08, .05), ((0, y+.2, z+.12), 0, 0)], 4, "#1A1428", "#8A86A8")
    m.limb([(0, .14, .82), (0, .4, .6), (0, .5, .3)], [.07, .09, .01], *c, sides=6)
    m.ring((0, -.2, 1.64), .16, .02, "#FFC83D", 9)                                                                  # what is left of a king's collar
    return m


def giant_crab():
    """A crab the size of an ox cart, like the one Hera sent against Heracles. Not a friendly one."""
    m = Model("giant_crab")
    c, belly, claw = ("#4A0E2A", "#C8343A"), ("#8A5A5A", "#E8C0A0"), ("#6A1230", "#E8503A")
    # Shell: broad, low, and domed, with a pale underside.
    m.loft([((0, .05, .52), .5, .36), ((0, .05, .6), .86, .56), ((0, .06, .78), .92, .6), ((0, .08, .94), .7, .46), ((0, .1, 1.02), .3, .2), ((0, .1, 1.04), 0, 0)], 12, *c)
    m.loft([((0, .05, .44), .3, .22), ((0, .05, .52), .5, .36)], 12, *belly)
    for s in (-1, 1):                                   # spines along the rim, and spots on the back
        for k in range(4):
            a = math.radians(18 + 34*k)
            x, y = s*.9*math.cos(a), .06 - .58*math.sin(a) + .5*k*.08
            m.loft([((x, y, .72), .08, .08), ((x*1.3, y-.1, .86), 0, 0)], 5, "#2A0A1E", "#FFD0A0")
        for x, y, r in ((.3, .0, .1), (.52, .2, .075), (.2, .3, .06)):
            m.loft([((s*x, y+.05, .95-.25*x), r, r), ((s*x, y+.09, 1.2-.3*x), 0, 0)], 5, "#2A0A1E", "#E8503A")      # horns down the back
    # Eight walking legs, four a side, each bent like a bow and ending in a point.
    for s in (-1, 1):
        for k in range(4):
            y = -.12 + .2*k
            out = 1.5 - .1*abs(k-1.5)
            pts = [(s*.6, y, .6), (s*1.02, y+.08*(k-1.5), .98), (s*out, y+.16*(k-1.5), .5), (s*(out+.08), y+.2*(k-1.5), 0)]
            m.limb(pts, [.1, .085, .06, .012], *c, sides=6)
            m.loft([(pts[1], .1, .1), (plus(pts[1], (s*.1, 0, .22)), 0, 0)], 5, "#2A0A1E", "#E8503A")
    # Claws held out in front: the right one is the big crusher.
    for s, big in ((-1, 1.7), (1, 1.2)):
        arm = [(s*.62, -.38, .62), (s*.98, -.72, .74), (s*.78, -1.06, .66)]
        m.limb(arm, [.12, .11*big, .1*big], *c, sides=7)
        hand = (s*.7, -1.3, .68)
        m.ball(hand, (.2*big, .26*big, .17*big), *claw, sides=9)
        tip = (s*.52, -1.3-.5*big, .7)
        m.limb([plus(hand, (s*.06, -.12*big, .07*big)), (s*.72, -1.3-.34*big, .8+.04*big), tip], [.12*big, .09*big, .01], *claw, sides=6)   # fixed finger
        m.limb([plus(hand, (-s*.06, -.14*big, -.08*big)), (s*.5, -1.3-.3*big, .52), plus(tip, (0, .02, -.08))], [.09*big, .07*big, .01], "#FFE0A0", "#FFFFFF", sides=6)  # thumb
    # Teeth along the inside of each claw.
    for s, big in ((-1, 1.7), (1, 1.2)):
        for k in range(4):
            t = .25 + .2*k
            y = -1.3 - (.12 + .36*t)*big
            m.loft([((s*(.7-.17*t), y, .7), .035*big, .03*big), ((s*(.7-.17*t), y-.02, .6), 0, 0)], 4, "#FFF6E0")
    # Burning eyes on short stalks under a heavy brow, and working jaws.
    glare(m, .22, -.5, 1.0, .075, "#FFD21E", stalk=(.2, -.42, .84), c=c)
    for s in (-1, 1):
        m.limb([(s*.05, -.5, .7), (s*.12, -.62, .62), (s*.03, -.66, .52)], [.05, .04, .008], "#2A0A1E", "#E8503A", sides=5)
    m.loft([((0, -.5, .64), .13, .07), ((0, -.56, .63), .09, .045)], 6, DARK)
    return m


def frog_warrior():
    """A frog armed as the Battle of Frogs and Mice tells it: mallow-leaf greaves,
    a cabbage-leaf shield, a sharp rush for a spear and a snail shell for a helmet."""
    m = Model("frog_warrior")
    c, pale = ("#2E8A3A", "#B8F06A"), ("#E8E8A0", "#FFFFE0")
    # Squat body standing upright, pale belly, wide head with the eyes on top.
    m.loft([((0, .02, .2), .14, .12), ((0, .02, .32), .26, .22), ((0, .0, .52), .25, .21), ((0, -.02, .68), .2, .17)], 10, *c)
    m.ball((0, -.13, .45), (.17, .1, .2), *pale, sides=8)
    m.loft([((0, -.03, .66), .2, .17), ((0, -.07, .78), .29, .22), ((0, -.07, .9), .26, .2), ((0, -.04, .98), .12, .1)], 10, *c)
    m.loft([((0, -.25, .76), .2, .03), ((0, -.29, .755), .15, .012)], 6, "#1E4A2A")            # wide mouth
    for s in (-1, 1):
        m.ball((s*.15, -.08, .99), .085, *c, sides=8)
        # Folded hind legs with broad webbed feet.
        m.limb([(s*.16, .02, .3), (s*.3, -.1, .24), (s*.2, .0, .06), (s*.22, -.16, .03)], [.1, .085, .06, .05], *c, sides=7)
        for a in (-.5, 0, .5):
            m.leaf((s*.22, -.14, .03), (s*.22+.14*math.sin(a)*1.2, -.36+.04*abs(a), .02), .09, "#3AA04A", "#D8F08A", lift=.02)
        m.leaf((s*.2, -.14, .08), (s*.21, -.13, .3), .16, "#6ABF3A", "#D8FF9A", lift=.05, side=(0, -1, 0))     # greaves of mallow leaf
        m.ball((s*.2, -.16, .86), .03, BLUSH, sides=6)
    eyes(m, .15, -.13, 1.0, .07, "#FFC83D", look=(.45, -.85, .25), pupil=(.5, .7))
    # Right arm holds the rush upright; left arm carries the cabbage leaf.
    m.limb([(-.24, -.02, .6), (-.36, -.14, .5), (-.38, -.24, .56)], [.06, .05, .05], *c, sides=6)
    m.tube((-.38, -.25, .02), (-.38, -.25, 1.42), .014, .01, "#8AA84A", "#E8F0A0", sides=5)
    m.loft([((-.38, -.25, 1.42), .02, .02), ((-.38, -.25, 1.5), .03, .012), ((-.38, -.25, 1.68), 0, 0)], 4, "#C8B06A", "#FFF6C8")
    m.limb([(.24, -.02, .6), (.34, -.16, .52), (.3, -.26, .52)], [.06, .05, .05], *c, sides=6)
    m.loft([((.3, -.29, .5), .27, .3), ((.3, -.33, .5), .2, .22), ((.3, -.35, .5), 0, 0)], 9, "#4AA83A", "#C8F08A")
    for k in range(5):                                                                              # the leaf's veins
        a = math.radians(-60 + 30*k)
        m.tube((.3, -.345, .3), (.3+.2*math.sin(a), -.33, .3+.4*math.cos(a)*.9), .008, .004, "#E8FFC0", sides=3)
    # Snail-shell helmet, coiled, worn between the eyes.
    m.loft([((0, .0, .96), .13, .13), ((0, .02, 1.06), .12, .12), ((0, .05, 1.14), .08, .08), ((0, .07, 1.19), .04, .04), ((0, .08, 1.22), 0, 0)], 8, "#C89A6A", "#FFF0D0")
    for k, z in enumerate((1.0, 1.08, 1.15)):
        m.ring((0, .01+.02*k, z), .128-.035*k, .012, "#8A5A3A", 8)
    return m


def mouse_warrior():
    """A mouse armed as the same poem tells it: bean-pod greaves, a breastplate of
    stretched hide, a lamp's boss for a shield, a bronze needle for a spear and a
    chickpea shell for a helmet."""
    m = Model("mouse_warrior")
    c, pale = ("#8A6A5A", "#F0D8C0"), ("#F0DCC8", "#FFFFFF")
    m.loft([((0, .03, .14), .1, .1), ((0, .03, .28), .2, .18), ((0, .0, .46), .18, .16), ((0, -.02, .58), .13, .12)], 10, *c)
    m.loft([((0, -.01, .26), .205, .185), ((0, -.02, .44), .19, .17), ((0, -.03, .54), .15, .135)], 10, "#B8703A", "#F0B87A")   # hide breastplate
    m.ring((0, -.01, .27), .2, .014, "#FFC83D", 10)
    # Head with a long snout, round ears and whiskers.
    m.loft([((0, .0, .56), .12, .11), ((0, -.04, .68), .17, .16), ((0, -.12, .7), .13, .12), ((0, -.24, .66), .05, .045), ((0, -.28, .655), 0, 0)], 10, *c)
    m.ball((0, -.285, .66), .022, "#FF7AA8", sides=6)
    for s in (-1, 1):
        m.ball((s*.15, .02, .82), (.1, .025, .1), *c, sides=9)
        m.ball((s*.15, .0, .82), (.07, .012, .07), "#FFB0C0", sides=8)
        for z in (.64, .67):
            m.tube((s*.03, -.25, .655), (s*.2, -.27, z), .004, .002, "#FFFFFF", sides=3)
        m.limb([(s*.09, .03, .18), (s*.11, -.02, .08), (s*.11, -.12, .025)], [.06, .045, .035], *c, sides=6)
        m.loft([((s*.11, -.07, .05), .045, .03), ((s*.11, -.09, .17), .04, .03), ((s*.11, -.08, .2), .02, .02)], 6, "#7AB83A", "#E0F09A")  # bean-pod greaves
        m.ball((s*.105, -.2, .64), .022, BLUSH, sides=6)
    eyes(m, .1, -.14, .72, .04, "#3A2030", look=(.7, -.7, .15))
    m.limb([(0, .16, .22), (.14, .34, .12), (.3, .36, .2), (.36, .26, .36)], [.03, .024, .018, .006], "#D89A9A", "#FFD0D0", sides=5)  # tail
    # Needle spear in the right hand, lamp-boss shield on the left arm.
    m.limb([(-.17, -.02, .48), (-.27, -.12, .4), (-.29, -.2, .45)], [.045, .038, .036], *c, sides=6)
    m.tube((-.29, -.21, .02), (-.29, -.21, 1.2), .008, .004, "#C8902E", "#FFF0B0", sides=4)
    m.ring((-.29, -.21, .06), .02, .006, "#FFF0B0", 6, "y")
    m.limb([(.17, -.02, .48), (.26, -.13, .42), (.23, -.21, .42)], [.045, .038, .036], *c, sides=6)
    m.loft([((.23, -.23, .42), .2, .2), ((.23, -.26, .42), .17, .17), ((.23, -.3, .42), .06, .06), ((.23, -.33, .42), 0, 0)], 10, "#B8702A", "#FFE9A8")
    # Chickpea-shell helmet with a seam and a small crest.
    m.loft([((0, -.04, .78), .15, .15), ((0, -.04, .86), .13, .13), ((0, -.04, .92), .07, .07), ((0, -.04, .94), 0, 0)], 8, "#D8B86A", "#FFF2C0")
    m.box((0, -.04, .93), (.02, .2, .07), "#C8303A", "#FF8A6A")
    return m


def farm():
    return [chicken(), goose(), goat(), sheep(), pig(), cow(), donkey(), horse()[0], dog(), cat(), bee()]


def myth():
    return [winged_horse(), hippocampus(), golden_ram(), ceryneian_hind(), griffin(), bronze_bull(),
            moon_hare(), ember_salamander(), two_headed_hound(), underworld_moth(), arion_descendant(), giant_crab(), frog_warrior(), mouse_warrior(),
            stymphalian_bird(), erymanthian_boar(), lycaon_wolf()]
