"""Crops in three growth stages, wild plants and trees."""
import math
from .kit import Model, mix

G1, G2, G3 = "#0F7A4A", "#3FA34D", "#A6C83A"      # greens, deep to lit
BARK, BARK2 = "#5E2A2A", "#A0503A"


def around(m, n, r, jitter=0.0):
    for k in range(n):
        a = 2*math.pi*k/n + m.rng.uniform(-jitter, jitter)
        yield math.cos(a)*r, math.sin(a)*r, a


def size(g):
    return (0.35, 0.7, 1.0)[g-1]


# -- field crops ------------------------------------------------------------
def grain(name, g, height, stalk, ear, style, glow=None):
    m = Model("%s_%d" % (name, g))
    s = size(g)
    lo, hi = (G1, G3) if g < 3 else stalk
    for ix in range(4):
        for iy in range(4):
            x = -0.375 + ix*0.25 + m.rng.uniform(-.08, .08)
            y = -0.375 + iy*0.25 + m.rng.uniform(-.08, .08)
            h = height*s*m.rng.uniform(.85, 1.12)
            t = (x + m.rng.uniform(-.1, .1), y + m.rng.uniform(-.1, .1), h)
            m.blade((x, y, 0), t, 0.09, lo, hi)
            m.blade((x, y, 0), (x + m.rng.uniform(-.2, .2), y + m.rng.uniform(-.2, .2), h*.6),
                    0.08, lo, hi)
            if g < 3:
                continue
            if style == "wheat":
                for k in range(3):
                    z = h - .12 + k*.1
                    for dx in (-.07, .07):
                        m.leaf((t[0], t[1], z), (t[0]+dx, t[1]+dx*.4, z+.15), .07, ear[0], ear[1])
                if glow:
                    m.ball((t[0], t[1], h+.2), .035, glow, sides=4, glow=True)
            elif style == "barley":
                m.loft([((t[0], t[1], h-.1), .035, .035), ((t[0]+.05, t[1], h+.15), 0, 0)], 4, *ear)
                for dx in (-.08, 0, .1):
                    m.blade((t[0], t[1], h), (t[0]+dx, t[1], h+.38), .015, *ear)
            else:
                for k in range(4):
                    a = k*1.7
                    m.ball((t[0]+.05*math.cos(a), t[1]+.05*math.sin(a), h-.05*k), .045,
                           *ear, sides=4)
    return m


def wheat(g): return grain("wheat", g, .95, ("#B87A22", "#F7E53E"), ("#F59A24", "#FFD25A"), "wheat")
def barley(g): return grain("barley", g, .85, ("#8C7A2C", "#E5D77A"), ("#C99A4A", "#FBE7A8"), "barley")
def millet(g): return grain("millet", g, 1.15, ("#4E7A2C", "#B9C04A"), ("#A8452A", "#F08A3C"), "millet")
def ambrosial_wheat(g):
    return grain("ambrosial_wheat", g, 1.15, ("#7A3FA0", "#FFE27A"), ("#FFB52E", "#FFF3B0"),
                 "wheat", "#FFE98A")


def rows(m, spots=((-.25, -.25), (.25, -.2), (-.2, .25), (.28, .27))):
    for x, y in spots:
        yield x + m.rng.uniform(-.04, .04), y + m.rng.uniform(-.04, .04)


def allium(name, g, bulb, tall, fan=False):
    m = Model("%s_%d" % (name, g))
    s = size(g)
    for x, y in rows(m):
        if g == 3 and bulb:
            m.ball((x, y, .07), (.11, .11, .1), bulb[0], bulb[1], sides=6)
            m.tube((x, y, .15), (x, y, .24), .035, .015, bulb[1], sides=4)
        if fan:
            m.tube((x, y, 0), (x, y, .3*s), .05, .045, "#F4F1DC", "#9CCB6A", sides=6)
        for k in range(5):
            a = k*1.257
            r = .22*s if not fan else .3*s
            z0 = .3*s if fan else .1
            m.leaf((x, y, z0), (x+r*math.cos(a), y+r*math.sin(a), z0+tall*s), .06, G2, "#7FC8A0")
    return m


def onion(g): return allium("onion", g, ("#A8326A", "#F0A6C0"), .4)
def garlic(g):
    """Pale clove-ribbed bulbs under flat leaves and a curling scape."""
    m = Model("garlic_%d" % g)
    s = size(g)
    for x, y in rows(m):
        if g == 3:
            for k in range(6):
                a = k*1.047
                m.ball((x+.05*math.cos(a), y+.05*math.sin(a), .07), (.055, .055, .085), "#D0B0DC", "#FFFFFF", sides=7)
        m.tube((x, y, .1*s), (x, y, .34*s), .03, .022, "#F0E8E0", "#8AC08A", sides=6)
        for k in range(4):
            a = k*1.57+x*5
            m.leaf((x, y, .3*s), (x+.24*s*math.cos(a), y+.24*s*math.sin(a), .42*s), .07, "#5A9A7A", "#C0E0A0", lift=.35)
        if g > 1:
            m.limb([(x, y, .3*s), (x, y, .62*s), (x+.1, y, .7*s), (x+.13, y, .58*s), (x+.05, y, .54*s)], [.012]*4+[.02], "#7AB86A", "#D8F0A0", sides=5)
    return m
def leek(g): return allium("leek", g, None, .35, True)


def cabbage(g):
    m = Model("cabbage_%d" % g)
    s = size(g)
    for n, r, z, c, t in ((7, .42, .12, "#1C7F6B", "#7AD0A0"), (6, .3, .26, "#3FA36B", "#B5E08A")):
        for x, y, a in around(m, n, r*s, .1):
            m.leaf((0, 0, .03), (x, y, z*s), .3*s, c, t, lift=.3)
    if g > 1:
        m.ball((0, 0, .17*s), .19*s, "#8CCB6A", "#E2F2A6", rough=.08)
    return m


def vine(name, g, fruit):
    m = Model("%s_%d" % (name, g))
    s = size(g)
    for k in range(int(5 + 5*s)):
        a, r = k*2.4, .12 + .04*k*s
        x, y = r*math.cos(a), r*math.sin(a)
        m.tube((0, 0, .03), (x, y, .06), .015, .012, G1, sides=3)
        m.leaf((x, y, .06), (x+.22*s*math.cos(a), y+.22*s*math.sin(a), .1), .24*s, G1, G3)
    if g > 1:
        for x, y, a in around(m, 3, .25):
            m.leaf((x, y, .14), (x+.05, y, .2), .08, "#FFC02E", "#FFE97A")
    if g == 3:
        fruit(m)
    return m


def cucumber(g):
    def fruit(m):
        for x, y, a in around(m, 4, .3):
            m.loft([((x-.13, y, .07), 0, 0), ((x-.08, y, .07), .05, .05),
                    ((x+.08, y+.02, .08), .05, .05), ((x+.14, y+.03, .08), 0, 0)],
                   6, "#0F6B3C", "#6FBF4A")
    return vine("cucumber", g, fruit)


def melon(g):
    def fruit(m):
        m.ball((.22, -.1, .18), (.2, .2, .18), "#3E8A3A", "#F2DE6A", sides=10)
        m.ball((-.25, .15, .15), (.17, .17, .15), "#3E8A3A", "#F2DE6A", sides=10)
    return vine("melon", g, fruit)


def legume(name, g, pod, flower, tall):
    m = Model("%s_%d" % (name, g))
    s = size(g)
    for x, y in rows(m):
        top = tall*s
        m.tube((x, y, 0), (x, y, top), .02, .012, G1, G2, sides=3)
        n = 2 + g*2
        for k in range(n):
            a, z = k*2.4, top*(k+1)/n
            m.leaf((x, y, z), (x+.16*s*math.cos(a), y+.16*s*math.sin(a), z+.04), .1*s, G2, G3)
            if g == 2 and k % 2:
                m.ball((x+.05*math.cos(a), y+.05*math.sin(a), z), .03, flower, sides=4)
            if g == 3 and k % 2:
                px, py = x+.08*math.cos(a), y+.08*math.sin(a)
                m.loft([((px, py, z), 0, 0), ((px, py, z-pod[1]*.4), pod[2], pod[2]*.6),
                        ((px, py, z-pod[1]), 0, 0)], 5, pod[0], G3)
    return m


def lentil(g):
    """Low and feathery, with tiny flat pods."""
    m = Model("lentil_%d" % g)
    s = size(g)
    for x, y in rows(m):
        for k in range(5):
            a = k*1.257+x*7
            tip = (x+.2*s*math.cos(a), y+.2*s*math.sin(a), (.22+.05*k)*s)
            m.limb([(x, y, 0), (x+.08*s*math.cos(a), y+.08*s*math.sin(a), .2*s), tip], [.012, .01, .005], G2, "#9AD07A", sides=4)
            for j in range(5):
                t = .35+j*.14
                p = (x+(tip[0]-x)*t, y+(tip[1]-y)*t, tip[2]*(t**.7))
                for d in (-1, 1):
                    m.leaf(p, (p[0]-d*.075*s*math.sin(a), p[1]+d*.075*s*math.cos(a), p[2]+.03), .035, "#5AA87A", "#C8F0B0", lift=.03)
            if g == 3:
                m.ball((tip[0], tip[1], tip[2]-.05), (.035, .035, .02), "#C06A2E", "#FFC06A", sides=7)
            elif g == 2 and k % 2:
                m.ball(tip, .025, "#B0A0FF", "#FFFFFF", sides=6)
    return m
def chickpea(g): return legume("chickpea", g, ("#C8B45A", .13, .065), "#F4C6E0", .55)
def broad_bean(g): return legume("broad_bean", g, ("#4FA83E", .22, .035), "#FFF6E8", .95)


def thyme(g):
    """A creeping mat dusted with tiny pink flowers."""
    m = Model("thyme_%d" % g)
    s = size(g)
    for k in range(int(14+26*s)):
        a, r = k*2.39996, .46*s*math.sqrt((k+1)/40)
        x, y, h = r*math.cos(a), r*math.sin(a), (.07+.07*m.rng.random())*(.5+.5*s)
        m.limb([(x*.75, y*.75, 0), (x, y, h)], [.012, .008], "#7A4A3A", G2, sides=3)
        for j in range(4):
            b = a+j*1.57
            m.leaf((x, y, h*(.6+.13*j)), (x+.055*math.cos(b), y+.055*math.sin(b), h*(.75+.13*j)), .04, "#3E7A5A", "#B0D8A0")
        if g == 3:
            m.ball((x, y, h+.03), (.034, .034, .026), "#E04FB0", "#FFC8EC", sides=6)
    return m


def oregano(g):
    """Upright sprigs with rounded leaves and flat pink flower heads."""
    m = Model("oregano_%d" % g)
    s = size(g)
    for k in range(7):
        a, r = k*2.39996, .28*s*math.sqrt(k/6)
        x, y, h = r*math.cos(a), r*math.sin(a), .46*s*m.rng.uniform(.8, 1.1)
        m.tube((x*.5, y*.5, 0), (x, y, h), .013, .01, "#8A3A4A", "#8AC04A", sides=4)
        for j in range(4):
            b, z = a+j*1.57, h*(.25+.2*j)
            for d in (0, math.pi):
                m.leaf((x*.8, y*.8, z), (x*.8+.11*math.cos(b+d), y*.8+.11*math.sin(b+d), z+.03), .085, "#2F8A3E", "#A8E05A")
        if g == 3:
            for j in range(7):
                q, w = j*2.4, .022*math.sqrt(j)*1.6
                m.ball((x+w*math.cos(q), y+w*math.sin(q), h+.03-.004*j), .032, "#D85A98", "#FFE4F0", sides=6)
    return m


def mint(g):
    """Lush stacked pairs of big, bright, toothy leaves."""
    m = Model("mint_%d" % g)
    s = size(g)
    for k in range(6):
        a, r = k*1.257, (.0 if k == 5 else .25)*s
        x, y, h = r*math.cos(a), r*math.sin(a), .46*s*m.rng.uniform(.85, 1.1)
        m.tube((x, y, 0), (x, y, h), .016, .012, "#0A7A5A", "#5AE0A0", sides=4)
        for j in range(5):
            z, w = h*(.2+.19*j), .19*s*(1-.13*j)
            for q in range(2):
                b = a+j*1.57+q*math.pi
                m.leaf((x, y, z), (x+w*math.cos(b), y+w*math.sin(b), z+.02), w*.72, "#0A9A6A", "#8AFFC0", lift=.25)
        if g == 3:
            for j in range(3):
                m.ball((x, y, h+.02+.045*j), .034-.007*j, "#A88AF4", "#F0E8FF", sides=7)
    return m


def sage(g):
    """Long velvety silver leaves under tall indigo spires."""
    m = Model("sage_%d" % g)
    s = size(g)
    for k in range(16):
        a, ln = k*2.39996, (.2+.18*(k % 3)/2)*s
        z = (.05+.012*k)*s
        m.leaf((0, 0, z), (ln*math.cos(a), ln*math.sin(a), z+.13*s), .13*s, "#6A9A94", "#E4F0E0", lift=.3)
    if g > 1:
        for x, y, a in around(m, 5, .15*s):
            h = (.75 if g == 3 else .4)*m.rng.uniform(.85, 1.1)
            m.tube((x, y, .1), (x*1.4, y*1.4, h), .014, .01, "#6A8A8A", "#8A6AC0", sides=4)
            for j in range(7 if g == 3 else 0):
                z = h*(.45+.08*j)
                for q in range(3):
                    b = q*2.09+j
                    m.leaf((x*1.3, y*1.3, z), (x*1.3+.07*math.cos(b), y*1.3+.07*math.sin(b), z+.04), .045, "#3A2AB8", "#A89AFF")
    return m


# -- flowers ----------------------------------------------------------------
def bloom(name, g, tall, head, spots=((-.2, -.2), (.22, -.12), (-.1, .22), (.24, .26))):
    m = Model("%s_%d" % (name, g))
    s = size(g)
    for x, y in rows(m, spots):
        h = tall*s*m.rng.uniform(.85, 1.1)
        m.tube((x, y, 0), (x+.03, y, h), .014, .01, G1, G3, sides=3)
        for k in range(3):
            a = k*2.1 + x*9
            m.leaf((x, y, .02), (x+.14*math.cos(a), y+.14*math.sin(a), h*.55), .05, G1, G3)
        if g == 2:
            m.ball((x+.03, y, h), (.035, .035, .06), G2, "#F0B0C0", sides=5)
        if g == 3:
            head(m, x+.03, y, h)
    return m


def cup(m, x, y, z, n, r, up, c, t, w, heart=None, glow=False):
    for k in range(n):
        a = 2*math.pi*k/n
        m.leaf((x, y, z), (x+r*math.cos(a), y+r*math.sin(a), z+up), w, c, t, lift=.05, glow=False)
    if heart:
        m.ball((x, y, z+.03), .035, heart, sides=5, glow=glow)


def poppy(g): return bloom("poppy", g, .5, lambda m, x, y, z: cup(m, x, y, z, 5, .15, .09, "#8E1024", "#FF4A2A", .16, "#241030"))
def crocus(g): return bloom("crocus", g, .18, lambda m, x, y, z: cup(m, x, y, z, 6, .07, .16, "#6A2FC0", "#D08AFF", .08, "#FF8A1E"))
def iris(g):
    def head(m, x, y, z):
        cup(m, x, y, z, 3, .16, -.06, "#FFD23E", "#4A2FD0", .13)
        cup(m, x, y, z, 3, .06, .17, "#7A4FF0", "#C0A0FF", .11)
    return bloom("iris", g, .6, head)
def hyacinth(g):
    def head(m, x, y, z):
        for k in range(16):
            a, zz = k*2.4, z-.12+k*.017
            m.leaf((x, y, zz), (x+.08*math.cos(a), y+.08*math.sin(a), zz+.02), .06, "#3A3FD0", "#FF9AE0")
    return bloom("hyacinth", g, .38, head)
def flax(g): return bloom("flax", g, .7, lambda m, x, y, z: cup(m, x, y, z, 5, .09, .03, "#2F6AF0", "#A0D0FF", .09, "#FFF0A0"),
                          tuple((-.35+.23*i, -.35+.23*j) for i in range(4) for j in range(4)))
def madder(g): return bloom("madder", g, .55, lambda m, x, y, z: [m.ball((x+.05*math.cos(k*2.1), y+.05*math.sin(k*2.1), z-.03*k), .04, "#B01030", "#FF5A5A", sides=5) for k in range(5)])
def moonflower(g):
    def head(m, x, y, z):
        cup(m, x, y, z, 6, .2, .1, "#7A6AF0", "#F0F6FF", .15, "#C8F4FF", True)
    return bloom("moonflower", g, .6, head)


# -- trees ------------------------------------------------------------------
# Every species has its own trunk, crown shape, foliage and fruit, so it can be
# told apart by silhouette alone.
def stage(name, g):
    return Model("%s_%d" % (name, g)), (.3, .62, 1.0)[g-1]


def crown(m, clumps, lo, mid, hi, tufts=10, leaf=.2, sides=9, rough=.13, droop=0.0):
    """Leafy clumps shaded as one mass: deep underneath, sunlit on top."""
    z0 = min(c[2]-c[4] for c in clumps)
    z1 = max(c[2]+c[4] for c in clumps)
    def tone(p):
        t = (p[2]-z0)/(z1-z0)
        return mix(lo, mid, t*2) if t < .5 else mix(mid, hi, t*2-1)
    for x, y, z, r, rz in clumps:
        m.ball((x, y, z), (r, r, rz), tone, sides=sides, rough=rough, vary=.07)
        for k in range(tufts):
            u = m.rng.uniform(-.45, .95)
            t = m.rng.uniform(0, 2*math.pi)
            q = math.sqrt(1-u*u)
            p = (x+r*.9*q*math.cos(t), y+r*.9*q*math.sin(t), z+rz*.9*u)
            e = (p[0]+leaf*q*math.cos(t+.5), p[1]+leaf*q*math.sin(t+.5), p[2]+leaf*(u*.7-droop))
            m.leaf(p, e, leaf*.72, mix(tone(p), hi, .15), mix(tone(p), hi, .6), lift=.12)


def branch(m, a, b, r, bark, bow=.15, sides=6):
    mid = tuple((a[i]+b[i])/2 for i in range(3))
    mid = (mid[0]*(1-bow), mid[1]*(1-bow), mid[2]+bow*.6)
    m.limb([a, mid, b], [r, r*.75, r*.45], *bark, sides=sides)


def roots(m, r, spread, bark, n=5):
    for x, y, a in around(m, n, spread, .3):
        m.limb([(x*.1, y*.1, r*1.6), (x*.55, y*.55, r*.5), (x, y, -.06)], [r*.6, r*.42, r*.1], *bark, sides=5)


def hang(m, n, ring, z, fruit):
    """Fruit placed around the lower rim of a crown, where it can be seen."""
    for k in range(n):
        a = k*2.39996
        r = m.rng.uniform(*ring)
        fruit(m, r*math.cos(a), r*math.sin(a), m.rng.uniform(*z))


def stem(m, x, y, z, h=.07):
    m.tube((x, y, z), (x+.01, y, z+h), .012, .009, "#5A3020", sides=4)


def apple(g):
    """Round lollipop crown, red apples."""
    m, s = stage("apple", g)
    bark = ("#5A3028", "#A8684A")
    m.limb([(0, 0, 0), (.03, 0, .5*s), (0, 0, 1.3*s)], [.24*s, .16*s, .14*s], *bark, sides=8)
    roots(m, .16*s, .42*s, bark)
    for x, y, a in around(m, 4, .55*s, .2):
        branch(m, (0, 0, 1.1*s), (x, y, 1.9*s), .1*s, bark)
    cl = [(0, 0, 2.35*s, .95*s, .85*s)] + [(x, y, 2.05*s, .66*s, .56*s) for x, y, a in around(m, 6, .72*s, .15)] + \
         [(x, y, 2.75*s, .52*s, .46*s) for x, y, a in around(m, 4, .45*s, .2)]
    crown(m, cl, "#0E6A3E", "#3FAE3E", "#B8E04A", 9, .2*s)
    def f(m, x, y, z):
        m.loft([((x, y, z-.1), .05, .05), ((x, y, z-.05), .11, .11), ((x, y, z+.04), .125, .125), ((x, y, z+.09), .06, .06)], 9, "#B80E2A", "#FF6A3A")
        stem(m, x, y, z+.08)
        m.leaf((x, y, z+.13), (x+.1, y+.04, z+.17), .06, "#4FB83E", "#B8E04A")
    if g == 2:
        hang(m, 26, (.95*s, 1.3*s), (1.8*s, 2.7*s), lambda m, x, y, z: cup(m, x, y, z, 5, .09, .02, "#FF9AC0", "#FFFFFF", .08, "#FFD23E"))
    if g == 3:
        hang(m, 20, (1.15, 1.4), (1.65, 2.6), f)
    return m


def pear(g):
    """Tall, narrow teardrop."""
    m, s = stage("pear", g)
    bark = ("#4A3A3E", "#9A8478")
    m.limb([(0, 0, 0), (0, 0, .8*s), (.03, 0, 2.6*s), (0, 0, 4.2*s)], [.22*s, .16*s, .1*s, .03*s], *bark, sides=8)
    roots(m, .15*s, .36*s, bark, 4)
    cl = []
    for z, r, n in ((1.45, .62, 5), (2.1, .66, 5), (2.8, .5, 4), (3.45, .32, 3)):
        cl += [(x*s, y*s, (z+m.rng.uniform(-.08, .08))*s, (.24+r*.5)*s, .5*s) for x, y, a in around(m, n, r, .2)]
    cl += [(0, 0, 4.1*s, .3*s, .55*s)]
    crown(m, cl, "#2A7A2E", "#7CBF3A", "#E8F07A", 6, .17*s, rough=.09)
    def f(m, x, y, z):
        m.loft([((x, y, z-.13), .06, .06), ((x, y, z-.06), .125, .125), ((x, y, z+.04), .09, .09), ((x, y, z+.14), .045, .045)], 9, "#B8B02E", "#FFF08A")
        stem(m, x, y, z+.13)
    if g == 2:
        hang(m, 26, (.75*s, 1.0*s), (1.3*s, 3*s), lambda m, x, y, z: cup(m, x, y, z, 5, .09, .02, "#FFFFFF", "#FFFFFF", .08, "#E05A8A"))
    if g == 3:
        hang(m, 16, (.95, 1.1), (1.25, 2.7), f)
    return m


def fig(g):
    """Low and wide on several trunks, with big open leaves."""
    m, s = stage("fig", g)
    bark = ("#7A6A74", "#D0C0B8")
    tips = []
    for x, y, a in around(m, 5, 1.15*s, .25):
        m.limb([(x*.1, y*.1, 0), (x*.35, y*.35, .55*s), (x*.7, y*.7, 1.0*s), (x, y, 1.6*s)], [.17*s, .13*s, .1*s, .05*s], *bark, sides=7)
        tips.append((x, y))
    cl = [(x*1.05, y*1.05, 1.75*s, .72*s, .42*s) for x, y in tips] + [(0, 0, 2.15*s, .85*s, .45*s)]
    crown(m, cl, "#0F5A34", "#2F8F3E", "#8FD04A", 0)
    for x, y, z, r, rz in cl:       # hand-shaped leaves, five fingers each
        for k in range(8):
            t, u = k*.785+x, m.rng.uniform(-.2, .8)
            q = math.sqrt(1-u*u)
            c = (x+r*q*math.cos(t), y+r*q*math.sin(t), z+rz*u)
            col = mix("#1F7A3A", "#A8E05A", .5+.5*u)
            for j in range(5):
                b, ln = t+(j-2)*.55, .36*s*(1-.13*abs(j-2))
                m.leaf(c, (c[0]+ln*math.cos(b), c[1]+ln*math.sin(b), c[2]+.02*s), .12*s, col, mix(col, "#D8F07A", .4), lift=.05)
    def f(m, x, y, z):
        m.loft([((x, y, z-.12), .05, .05), ((x, y, z-.05), .125, .125), ((x, y, z+.04), .085, .085), ((x, y, z+.13), .025, .025)], 9, "#3A1258", "#B86AD0")
    if g == 3:
        hang(m, 20, (1.4, 1.9), (1.2, 1.65), f)
    return m


def pomegranate(g):
    """Bushy vase shape with fiery new growth and crowned fruit."""
    m, s = stage("pomegranate", g)
    bark = ("#6A3428", "#C8845A")
    cl = []
    for x, y, a in around(m, 7, .75*s, .2):
        m.limb([(x*.15, y*.15, 0), (x*.4, y*.4, .8*s), (x, y, 1.75*s)], [.09*s, .07*s, .035*s], *bark, sides=5)
        cl.append((x*1.05, y*1.05, (1.5+.45*m.rng.random())*s, .5*s, .5*s))
    cl += [(0, 0, 2.2*s, .62*s, .6*s), (.2*s, .1*s, 1.55*s, .6*s, .5*s)]
    crown(m, cl, "#0F5A3E", "#3F9A3A", "#FF9A4A", 13, .2*s, sides=8)
    def flower(m, x, y, z):
        m.loft([((x, y, z-.08), .03, .03), ((x, y, z), .05, .05)], 6, "#C8281E")
        cup(m, x, y, z, 6, .1, .07, "#FF3A1E", "#FF9A4A", .09, "#FFD23E")
    def f(m, x, y, z):
        m.ball((x, y, z), (.16, .16, .15), "#A80E34", "#FF6A4A", sides=10)
        for k in range(5):
            a = k*1.257
            m.loft([((x+.03*math.cos(a), y+.03*math.sin(a), z-.12), .022, .022), ((x+.07*math.cos(a), y+.07*math.sin(a), z-.22), 0, 0)], 4, "#D8502E", "#A80E34")
    if g == 2:
        hang(m, 20, (.95*s, 1.2*s), (1.3*s, 2.5*s), flower)
    if g == 3:
        hang(m, 13, (1.1, 1.3), (1.1, 2.0), f)
        hang(m, 6, (.9, 1.1), (2.1, 2.5), flower)
    return m


def olive(g):
    """Ancient, twisted and hollow, under silver-green clouds of small leaves."""
    m, s = stage("olive", g)
    bark = ("#5A4A5A", "#C8B09A")
    for k in range(5):              # strands wound around each other
        a = k*1.257
        pts = [((.34-.05*j)*s*math.cos(a+j*.62), (.34-.05*j)*s*math.sin(a+j*.62), j*.34*s) for j in range(5)]
        m.limb(pts, [.24*s, .17*s, .15*s, .14*s, .12*s], *bark, sides=6, vary=.1)
    roots(m, .22*s, .75*s, bark, 6)
    cl = []
    for i, (x, y, a) in enumerate(around(m, 5, 1.25*s, .25)):
        z = (2.15+.35*(i % 2))*s
        m.limb([(x*.1, y*.1, 1.2*s), (x*.5, y*.35, 1.65*s), (x*.95, y*.95, z)], [.15*s, .1*s, .05*s], *bark, sides=6)
        cl += [(x, y, z+.15*s, .58*s, .4*s), (x*.7+.25*s, y*.75-.2*s, z+.42*s, .44*s, .32*s)]
    cl.append((0, 0, 2.75*s, .62*s, .42*s))
    crown(m, cl, "#3E6A62", "#86A88A", "#E0EAC0", 26, .17*s, sides=8, rough=.17)
    def f(m, x, y, z):
        for d in (-.05, .05):
            m.ball((x+d, y, z-.03*abs(d)*10), (.045, .045, .065), "#2A1838", "#7A6AA0", sides=7)
    if g == 3:
        hang(m, 24, (1.35, 1.75), (1.9, 2.4), f)
    return m


def almond(g):
    """Airy dark branches wrapped in pink blossom."""
    m, s = stage("almond", g)
    bark = ("#3A2430", "#7A4A50")
    m.limb([(0, 0, 0), (.08*s, 0, .6*s), (-.02, .03, 1.1*s)], [.2*s, .15*s, .13*s], *bark, sides=7)
    cl = []
    pink = ("#E0609A", "#FFA8C8", "#FFF0F4") if g > 1 else ("#2F8A4A", "#7AC05A", "#D8F08A")
    for i, (x, y, a) in enumerate(around(m, 6, 1.25*s, .25)):
        z = (2.0+.4*(i % 3))*s
        m.limb([(0, 0, 1.0*s), (x*.45, y*.45, 1.55*s), (x, y, z)], [.1*s, .07*s, .03*s], *bark, sides=5)
        m.limb([(x*.45, y*.45, 1.55*s), (x*.4, y*.7, z+.35*s)], [.05*s, .02*s], *bark, sides=4)
        cl += [(x, y, z+.1*s, .42*s, .34*s), (x*.45, y*.75, z+.4*s, .36*s, .3*s)]
    crown(m, cl, *pink, 4, .15*s, rough=.16)
    if g > 1:
        for x, y, z, r, rz in cl:       # single blossoms catch the light
            for k in range(5):
                a, u = k*1.3+x*5, m.rng.uniform(-.3, .9)
                q = math.sqrt(1-u*u)
                cup(m, x+r*q*math.cos(a), y+r*q*math.sin(a), z+rz*u, 5, .085*s, .03, "#FF6AA0", "#FFFFFF", .08*s, "#FFD23E")
        for k in range(26):             # fallen petals
            a, r = k*2.4, m.rng.uniform(.3, 1.7)*s
            m.leaf((r*math.cos(a), r*math.sin(a), .03), (r*math.cos(a)+.08, r*math.sin(a)+.04, .035), .07, "#FFB0CC", "#FFF0F4")
    if g == 3:
        hang(m, 12, (1.1, 1.5), (1.7, 2.2), lambda m, x, y, z: m.loft([((x, y, z-.11), 0, 0), ((x, y, z-.03), .07, .05), ((x, y, z+.06), .04, .035)], 7, "#8A9A4A", "#E0E89A"))
    return m


def walnut(g):
    """The giant: pale straight trunk and a deep green dome."""
    m, s = stage("walnut", g)
    bark = ("#6A6478", "#D8D0CC")
    m.limb([(0, 0, 0), (0, 0, .7*s), (.05, 0, 2.2*s), (0, 0, 3.2*s)], [.44*s, .3*s, .24*s, .18*s], *bark, sides=9)
    roots(m, .3*s, .85*s, bark, 6)
    for x, y, a in around(m, 6, 1.4*s, .2):
        branch(m, (0, 0, 2.3*s), (x, y, 3.3*s), .15*s, bark)
    cl = [(x, y, 3.3*s, .95*s, .72*s) for x, y, a in around(m, 7, 1.45*s, .12)] + \
         [(x, y, 4.15*s, .85*s, .7*s) for x, y, a in around(m, 5, .85*s, .15)] + [(0, 0, 4.85*s, .85*s, .62*s)]
    crown(m, cl, "#083E34", "#1C7A44", "#6CC04A", 11, .3*s)
    if g == 3:
        hang(m, 20, (2.1, 2.45), (2.75, 3.4), lambda m, x, y, z: [m.ball((x+d, y, z), .115, "#4A8A2A", "#C8E87A", sides=8) for d in (-.09, .09)])
    return m


def golden_apple(g):
    """Two trunks in a spiral, carrying lanterns of fruit."""
    m, s = stage("golden_apple", g)
    bark = ("#4A2A6A", "#E0A8D8")
    for q in (0, math.pi):
        pts = [((.36-.02*j)*s*math.cos(q+j*.75), (.36-.02*j)*s*math.sin(q+j*.75), j*.33*s) for j in range(8)]
        m.limb(pts, [(.17-.012*j)*s for j in range(8)], *bark, sides=7)
    roots(m, .16*s, .8*s, bark, 6)
    cl = []
    for i, (x, y, a) in enumerate(around(m, 6, 1.2*s, .1)):
        branch(m, (0, 0, 2.1*s), (x, y, (2.6+.25*(i % 2))*s), .1*s, bark)
        cl.append((x, y, (2.75+.25*(i % 2))*s, .62*s, .36*s))
    cl += [(0, 0, 3.3*s, .8*s, .42*s), (0, 0, 3.75*s, .42*s, .3*s)]
    crown(m, cl, "#0A4A74", "#1FA8A0", "#A8FFD0", 14, .22*s)
    if g == 2:
        hang(m, 18, (1.4*s, 1.7*s), (2.4*s, 3.1*s), lambda m, x, y, z: cup(m, x, y, z, 6, .11, .05, "#FFC83D", "#FFF6C8", .09, "#FFE98A", True))
    if g == 3:
        def f(m, x, y, z):
            m.tube((x, y, z), (x, y, z+.32), .012, .012, "#E0A8D8", sides=4)
            m.loft([((x, y, z-.12), .06, .06), ((x, y, z-.05), .14, .14), ((x, y, z+.04), .15, .15), ((x, y, z+.1), .06, .06)], 9, "#FFC83D", glow=True)
            m.leaf((x, y, z+.1), (x+.15, y, z+.18), .08, "#FFE98A", "#FFFFFF")
        hang(m, 15, (1.35, 1.7), (2.05, 2.5), f)
    return m


def grape(g):
    m = Model("grape_%d" % g)
    s = size(g)
    for x in (-.8, .8):
        m.box((x, 0, 0), (.09, .09, 1.35), BARK, BARK2)
    for z in (.75, 1.25):
        m.tube((-.85, 0, z), (.85, 0, z), .02, .02, "#E0B070", sides=4)
    m.limb([(0, 0, 0), (.08, .02, .4*s), (-.05, 0, 1.2*s)], [.07, .05, .04], BARK, BARK2)
    for k in range(int(60*s*s)):
        x = m.rng.uniform(-.85, .85)*s
        z = m.rng.uniform(.5, 1.4)*s
        dy = m.rng.choice((-1, 1))*.2
        m.leaf((x, 0, z), (x+m.rng.uniform(-.1, .1), dy, z-.06), .26, G1, G3)
    if g == 3:
        for x in (-.6, -.25, .15, .5):
            for k in range(9):
                r = .075*(1-k/11)
                m.ball((x+r*math.cos(k*2.4), -.16+r*math.sin(k*2.4), .85-k*.032), .042,
                       "#4A1A8A", "#C06AF0", sides=5)
    return m


# -- wild plants --------------------------------------------------------------
def grass(name="grass", lo=G1, hi=G3, tufts=11, h=.36, spread=1.0, blades=7):
    """Curved blades in natural clumps. `lo` should match the ground."""
    m = Model(name)
    for _ in range(tufts):
        cx, cy = m.rng.uniform(-spread, spread), m.rng.uniform(-spread, spread)
        big, t = m.rng.uniform(.6, 1.35), m.rng.random()
        for k in range(blades):
            a = 2*math.pi*k/blades + m.rng.uniform(-.4, .4)
            r, z = m.rng.uniform(.08, .3)*big, h*big*m.rng.uniform(.6, 1.2)
            m.bend((cx+.03*math.cos(a), cy+.03*math.sin(a), -.03), (cx+r*math.cos(a), cy+r*math.sin(a), z), .06, lo,
                   mix(lo, hi, .55+.45*(t*.6+.4*m.rng.random())), turn=math.degrees(a)+90)
    return m


def fern():
    m = Model("fern")
    for k in range(9):
        a = k*.7+m.rng.uniform(-.1, .1)
        c, d = math.cos(a), math.sin(a)
        pt = lambda t: (.95*t*c, .95*t*d, .75*math.sin(t*2.3))
        m.limb([pt(t/4) for t in range(5)], [.016, .013, .01, .007, .002], "#1F6A7A", "#9AF0D0", sides=4)
        for j in range(1, 9):
            t = j/9
            p, w = pt(t), .27*math.sin(math.pi*(.15+t*.8))
            for s2 in (-1, 1):
                m.leaf(p, (p[0]-s2*d*w+.05*c, p[1]+s2*c*w+.05*d, p[2]-.03), .075, "#1F7A80", "#A8FFE0")
    return m


def clover():
    m = Model("clover_patch")
    for k in range(26):
        x, y, z = m.rng.uniform(-.8, .8), m.rng.uniform(-.8, .8), m.rng.uniform(.05, .13)
        for j in range(3):
            a = j*2.1+k
            m.leaf((x, y, z), (x+.09*math.cos(a), y+.09*math.sin(a), z+.01), .09, "#2F9A3E", "#A0E05A", lift=.05)
        if k % 4 == 0:
            m.ball((x, y, z+.06), .035, "#FFD0E0", "#FFFFFF", sides=7)
    return m


def pebbles(name="pebbles", lo="#8A7A9A", hi="#F0DCD0"):
    m = Model(name)
    for k in range(13):
        r = m.rng.uniform(.03, .11)
        m.ball((m.rng.uniform(-.8, .8), m.rng.uniform(-.8, .8), r*.3), (r*1.25, r, r*.65), lo, hi, sides=7, rough=.12)
    return m


def cypress(name="cypress", lo="#083F44", hi="#2FB89A"):
    """Tall flame of overlapping sprays."""
    m = Model(name)
    m.tube((0, 0, 0), (0, 0, 1.0), .26, .2, BARK, BARK2, sides=7)
    prof = ((.55, .45), (1.3, .86), (2.4, 1.05), (3.7, 1.08), (5.0, .92), (6.3, .66), (7.5, .34), (8.7, 0))
    m.loft([((.05*math.sin(z), 0, z), r, r) for z, r in prof], 11, lo, hi, vary=.1)
    for k in range(120):
        t = (k+.5)/120
        z = .9+6.9*t
        i = max(j for j in range(len(prof)-1) if prof[j][0] <= z)
        (z0, r0), (z1, r1) = prof[i], prof[i+1]
        r = r0+(r1-r0)*(z-z0)/(z1-z0)
        a = k*2.39996
        x, y = r*math.cos(a), r*math.sin(a)
        c = mix(lo, hi, t*.8+m.rng.uniform(0, .2))
        m.leaf((x*.97, y*.97, z), (x*1.0+.16*math.cos(a), y*1.0+.16*math.sin(a), z+.8), .36, c, mix(c, "#9AF0C0", .4), lift=-.03, side=(-math.sin(a), math.cos(a), 0))
    return m


def stone_pine():
    """Umbrella pine: a bare red trunk under a flat parasol."""
    m = Model("stone_pine")
    bark = ("#6A2E2A", "#E08A5A")
    m.limb([(0, 0, 0), (.15, 0, 1.8), (-.05, .05, 3.8), (.1, 0, 5.0)], [.34, .25, .2, .15], *bark, sides=8)
    cl = []
    for i, (x, y, a) in enumerate(around(m, 8, 1.9, .12)):
        branch(m, (0, 0, 4.3), (x, y, 5.6), .12, bark, .0)
        cl.append((x*1.05, y*1.05, 5.85+.1*(i % 2), .92, .42))
    cl += [(x, y, 6.2, .9, .45) for x, y, a in around(m, 5, .95, .1)] + [(0, 0, 6.4, .9, .4)]
    crown(m, cl, "#0B5A44", "#3E9A3A", "#D0E85A", 14, .26)
    return m


def willow():
    """Curtains of leaves trailing over the water."""
    m = Model("willow")
    bark = ("#4A3A3E", "#A88A6A")
    m.limb([(0, 0, 0), (.2, 0, 1.2), (.05, .05, 2.6)], [.46, .33, .26], *bark, sides=8)
    roots(m, .3, .9, bark)
    cl = []
    for x, y, a in around(m, 7, 1.3, .2):
        branch(m, (0, 0, 2.3), (x, y, 3.8), .15, bark, -.1)
        cl.append((x, y, 3.95, .8, .55))
    cl.append((0, 0, 4.5, 1.1, .65))
    crown(m, cl, "#3E8A3A", "#8AC84A", "#F0F48A", 5, .25)
    for k in range(64):
        a, r = k*2.39996, m.rng.uniform(1.35, 2.15)
        x, y, z, d = r*math.cos(a), r*math.sin(a), 3.9+m.rng.uniform(-.2, .35), m.rng.uniform(1.9, 3.3)
        side = (-math.sin(a), math.cos(a), 0)
        c = mix("#5AA83A", "#E0F07A", m.rng.random())
        m.leaf((x*.85, y*.85, z), (x*1.12, y*1.12, z-d*.45), .2, c, c, lift=.0, side=side)
        m.leaf((x*1.08, y*1.08, z-d*.33), (x*1.16, y*1.16, z-d), .17, c, mix(c, "#4A9A3A", .5), lift=.0, side=side)
    return m


def white_poplar():
    """Persephone's tree: a pale column whose leaves turn white in the wind."""
    m = Model("white_poplar")
    bark = ("#8A84B0", "#FFFFFF")
    m.limb([(0, 0, 0), (0, 0, .7), (.06, 0, 4), (0, 0, 8.4)], [.32, .2, .15, .04], *bark, sides=8)
    roots(m, .2, .55, bark)
    for z in (.9, 1.5, 2.2, 3.0):
        m.loft([((-.1, -.165, z), 0, 0), ((0, -.19, z), .03, .035), ((.1, -.165, z), 0, 0)], 5, "#3A2F5A")
    cl = []
    for j in range(7):
        z = 2.7+j*.88
        r = (.62, .74, .78, .72, .6, .44, .26)[j]
        cl += [(x, y, z+.2*(i % 2), r*.78, .62) for i, (x, y, a) in enumerate(around(m, 3, r*.62, .3))]
    crown(m, cl, "#6A62A8", "#B4A8DC", "#FFFFFF", 9, .22, sides=8)
    return m


def date_palm():
    m = Model("date_palm")
    bark = ("#6A3A2E", "#E0A060")
    pts = [(.5*(j/8)**2, 0, j*.72) for j in range(9)]
    for a, b in zip(pts, pts[1:]):
        m.tube(a, (b[0], b[1], b[2]+.05), .17, .25, *bark, sides=8, vary=.1)
    t = (.5, 0, 5.8)
    for k in range(13):
        a = k*2.39996
        up, ln = .95-.1*(k % 5)*1.2, 2.3
        d = (math.cos(a), math.sin(a))
        pt = lambda u: (t[0]+d[0]*ln*u, t[1]+d[1]*ln*u, t[2]+up*1.4*u-1.9*u*u)
        m.limb([pt(u/5) for u in range(6)], [.05, .04, .03, .025, .02, .005], "#5A8A2E", "#C8D85A", sides=4)
        for j in range(1, 11):
            u = j/10.5
            p, q = pt(u), pt(min(1.1, u+.12))
            for s in (-1, 1):
                w = .62*math.sin(math.pi*(.12+u*.8))
                m.leaf(p, (q[0]-s*d[1]*w, q[1]+s*d[0]*w, q[2]-.18), .1, "#1F8A4A", "#A8E05A", lift=.05)
    for k in range(24):
        a = k*2.4
        m.ball((t[0]+.28*math.cos(a), t[1]+.28*math.sin(a), t[2]-.18-.025*k), .07, "#B8501E", "#FFB04A", sides=6)
    return m


def silver_tree(k=1):
    """Silver birch with watchful knots: the trees remember."""
    m = Model("silver_tree_%d" % k, k)
    lean = (.5, -.4, .1)[k-1]
    bark = ("#8A98C8", "#FFFFFF")
    m.limb([(0, 0, 0), (0, 0, .5), (lean*.35, .06, 2.6), (lean*.6, .1, 5), (lean, 0, 8)], [.42, .25, .21, .16, .05], *bark, sides=9, vary=.05)
    roots(m, .26, .75, bark, 6)
    for j in range(13):
        z, a = .7+j*.36, j*2.4
        r = .25-.018*z
        x0 = lean*.12*z
        m.loft([((x0+r*math.cos(a-.45), r*math.sin(a-.45), z), 0, 0), ((x0+(r+.012)*math.cos(a), (r+.012)*math.sin(a), z), .035, .03), ((x0+r*math.cos(a+.45), r*math.sin(a+.45), z), 0, 0)], 4, "#3A4070")
    for z in (1.7, 3.0):
        x0, y0 = lean*.12*z, -.225+.012*z
        m.loft([((x0-.13, y0+.02, z), 0, 0), ((x0, y0-.03, z), .07, .08), ((x0+.13, y0+.02, z), 0, 0)], 6, "#2A2F5A")
        m.ball((x0, y0-.075, z), .035, "#7AF0F0", sides=7, glow=True)
    cl = []
    for j in range(8):
        a, z = j*2.4+k, 3.9+j*.52
        r = 1.65*(1-j*.085)
        x, y = lean*z/8+r*math.cos(a), r*math.sin(a)
        m.limb([(lean*(z-.8)/8, 0, z-.8), (x*.6, y*.6, z-.15), (x, y, z+.2)], [.085, .055, .025], *bark, sides=5)
        cl += [(x, y, z+.35, .72, .42), (x*.62, y*.62+.25, z+.62, .58, .36)]
    cl.append((lean, 0, 8.1, .75, .55))
    crown(m, cl, "#2A6A9A", "#6AC8D0", "#F4FFFF", 12, .24, sides=8)
    return m


def glow_tree():
    """Mangrove-rooted giants hung with fairy-light seeds."""
    m = Model("glow_tree")
    bark = ("#1E1650", "#8A58C8")
    m.limb([(0, 0, .9), (.28, 0, 1.8), (-.18, .1, 3), (.2, 0, 4.4)], [.42, .32, .25, .16], *bark, sides=8)
    for x, y, a in around(m, 7, 1.25, .15):
        m.limb([(0, 0, 1.3), (x*.5, y*.5, 1.0), (x*.95, y*.95, .4), (x, y, -.1)], [.2, .14, .1, .05], *bark, sides=6)
    cl = []
    for i, (x, y, a) in enumerate(around(m, 7, 1.9, .15)):
        z = 4.1+.35*(i % 3)
        m.limb([(0, 0, 3.1), (x*.55, y*.55, z-.2), (x, y, z)], [.15, .1, .05], *bark, sides=6)
        cl.append((x, y, z+.25, .95, .34))
        for j in range(4):
            q = a+(j-1.5)*.32
            px, py, dz = 2.1*math.cos(q)*(.8+.1*(j % 2)), 2.1*math.sin(q)*(.8+.1*(j % 2)), .5+.38*((j*3+i) % 4)
            m.tube((px, py, z+.1), (px, py, z-dz), .01, .01, "#7A8AF0", sides=3)
            c = "#FFD968" if (i+j) % 3 == 0 else "#5CF0E0"
            m.loft([((px, py, z-dz+.08), 0, 0), ((px, py, z-dz-.02), .075, .075), ((px, py, z-dz-.12), 0, 0)], 7, c, glow=True)
    cl.append((0, 0, 5.1, 1.5, .45))
    crown(m, cl, "#241F78", "#2F7AC0", "#6AFFE0", 12, .28, rough=.1)
    return m


def ember_tree():
    """Black Crag's own: charred wood, molten cracks and leaves like sparks."""
    m = Model("ember_tree")
    c = ("#1A0F1C", "#6A3240")
    m.limb([(0, 0, 0), (.2, 0, 1.5), (-.1, .1, 3), (.3, 0, 4.2)], [.42, .28, .18, .05], *c, sides=7)
    roots(m, .28, .95, c, 6)
    m.limb([(.02, -.36, .1), (.2, -.31, .8), (.16, -.26, 1.5), (.05, -.17, 2.3)], [.05, .045, .035, .004], "#FF6B35", glow=True, sides=5)
    for z, x, y in ((1.7, 1.4, .3), (2.3, -1.3, -.4), (3, 1.0, -.7), (2.7, -.7, 1.0), (3.4, .4, .9)):
        m.limb([(0, 0, z), (x*.6, y*.6, z+.45), (x, y, z+1.2)], [.13, .08, .02], *c, sides=5)
        for k in range(12):
            q = (x*(.55+.045*k)+m.rng.uniform(-.35, .35), y*(.55+.045*k)+m.rng.uniform(-.35, .35), z+.5+.07*k+m.rng.uniform(-.2, .3))
            e = (q[0]+m.rng.uniform(-.2, .2), q[1]+m.rng.uniform(-.2, .2), q[2]+.16)
            if k % 4 == 0:
                m.leaf(q, e, .13, "#FFB03E", glow=True)
            else:
                m.leaf(q, e, .15, "#B8281E", "#FF9A3E")
    return m


def dead_tree():
    m = Model("dead_tree")
    c = ("#2A1626", "#9A6058")
    m.limb([(0, 0, 0), (.2, 0, 1.5), (-.1, .1, 3), (.4, 0, 4.4)], [.4, .26, .16, .02], *c, sides=8, vary=.1)
    roots(m, .26, .9, c, 6)
    m.ball((.12, -.24, 1.3), (.1, .06, .16), "#120A18", sides=8)
    for z, x, y in ((1.7, 1.4, .3), (2.3, -1.3, -.4), (3, 1.0, -.7), (2.7, -.7, 1.0)):
        m.limb([(0, 0, z), (x*.6, y*.6, z+.5), (x, y, z+1.3)], [.13, .08, .01], *c, sides=6)
        m.limb([(x*.6, y*.6, z+.5), (x*1.05, y*.9-.2, z+.7)], [.055, .008], *c, sides=5)
        m.limb([(x*.8, y*.8, z+.9), (x*.6, y*.6+.25, z+1.5)], [.045, .006], *c, sides=5)
    return m


def asphodel():
    m = Model("asphodel")
    for x, y in rows(m):
        h = m.rng.uniform(.8, 1.2)
        m.tube((x, y, 0), (x, y, h), .016, .01, "#4A6A7A", "#B0C0C8", sides=3)
        for k in range(4):
            a = k*1.6
            m.blade((x, y, 0), (x+.25*math.cos(a), y+.25*math.sin(a), .4), .06, "#3A6A6A", "#9AC0B0")
        for k in range(6):
            a, z = k*2.4, h-.3+k*.06
            cup(m, x+.05*math.cos(a), y+.05*math.sin(a), z, 5, .07, .03, "#C8A0E0", "#FFFFFF", .06)
    return m


def reeds():
    m = Model("reeds")
    for k in range(18):
        x, y = m.rng.uniform(-.6, .6), m.rng.uniform(-.4, .4)
        h = m.rng.uniform(1.1, 2.3)
        m.blade((x, y, -.2), (x+m.rng.uniform(-.25, .25), y, h), .08, "#0F6A5A", "#C8D85A")
        if k % 3 == 0:
            m.tube((x, y, -.2), (x, y, h), .015, .012, G1, G3, sides=3)
            m.tube((x, y, h-.1), (x, y, h+.22), .045, .04, "#7A3A2A", "#C0703A", sides=5)
    return m


def lily():
    m = Model("water_lily")
    for x, y, r in ((0, 0, .5), (.8, .3, .38), (-.5, .7, .32)):
        m.add([(x, y, .03)] + [(x+r*math.cos(a*.68+.3), y+r*math.sin(a*.68+.3), .04) for a in range(9)],
              [(0, k, k+1) for k in range(1, 9)], "#0F8A6A", closed=False, vary=.12)
    cup(m, 0, 0, .06, 8, .26, .15, "#FF6AA0", "#FFF0F4", .15, "#FFC83D")
    cup(m, 0, 0, .08, 6, .14, .2, "#FF9AC0", "#FFFFFF", .11)
    return m


def mushrooms():
    m = Model("glow_mushrooms")
    for x, y, h, r, c in ((0, 0, 1.0, .5, "#48E8E0"), (.6, .2, .6, .32, "#FF5AC0"), (-.45, .35, .42, .26, "#FFD968")):
        m.limb([(x, y, 0), (x+.06, y, h)], [.1*r*2, .07*r*2], "#5A4A9A", "#D8D0FF")
        m.loft([((x+.06, y, h-.06), r*.7, r*.7), ((x+.06, y, h), r, r), ((x+.06, y, h+r*.35), r*.6, r*.6),
                ((x+.06, y, h+r*.55), 0, 0)], 8, "#3A2A8A", c)
        for k in range(5):
            a = k*1.257
            m.ball((x+.06+r*.68*math.cos(a), y+r*.68*math.sin(a), h+r*.24), r*.1, c, sides=4, glow=True)
    return m


CROPS = [wheat, barley, millet, onion, leek, garlic, cabbage, cucumber, lentil, chickpea,
         broad_bean, fig, apple, pear, pomegranate, grape, melon, olive, almond, walnut,
         thyme, oregano, mint, sage, poppy, crocus, iris, hyacinth, flax, madder,
         ambrosial_wheat, moonflower, golden_apple]


# -- seeds ------------------------------------------------------------------
# What goes into the ground for each crop: (dark, light, (length, width, height) in meters, how many, glow).
# Real seeds are specks, so these are drawn several times life size to read in the hand.
SEEDS = {
    "wheat": ("#C8862A", "#FFD86A", (.05, .022, .02), 26, None),
    "barley": ("#B8964A", "#FBE7A8", (.055, .02, .018), 26, None),
    "millet": ("#D8742A", "#FFC05A", (.02, .02, .018), 44, None),
    "onion": ("#1A1420", "#4A3A5A", (.02, .017, .014), 40, None),
    "leek": ("#20182A", "#5A4A6A", (.022, .016, .013), 40, None),
    "garlic": ("#D0B0DC", "#FFFFFF", (.06, .035, .035), 9, None),             # planted as cloves
    "cabbage": ("#5A2E22", "#A0563A", (.019, .019, .019), 40, None),
    "cucumber": ("#E0C890", "#FFF6D8", (.05, .024, .009), 20, None),
    "lentil": ("#B8582A", "#F0A060", (.034, .034, .011), 30, None),
    "chickpea": ("#C8A45A", "#F8E0A8", (.042, .038, .038), 18, None),
    "broad_bean": ("#8A9A4A", "#E0D890", (.075, .05, .022), 10, None),
    "fig": ("#B8903A", "#F0D080", (.016, .016, .014), 48, None),
    "apple": ("#3A1A14", "#8A4A2A", (.045, .026, .014), 14, None),
    "pear": ("#2A1410", "#6A3A22", (.05, .024, .014), 14, None),
    "pomegranate": ("#A00A2A", "#FF5A6A", (.04, .03, .028), 22, None),       # arils, the seed in its jewel
    "grape": ("#4A2A1A", "#A06A3A", (.036, .022, .02), 18, None),
    "melon": ("#D8B878", "#FFF0C8", (.055, .028, .009), 18, None),
    "olive": ("#5A3A2A", "#B08A5A", (.065, .032, .03), 10, None),            # pits
    "almond": ("#9A5A2A", "#E8B070", (.085, .05, .026), 8, None),
    "walnut": ("#7A4A2A", "#D09A5A", (.075, .068, .066), 6, None),
    "thyme": ("#2A2018", "#6A5A40", (.014, .014, .012), 54, None),
    "oregano": ("#3A2A18", "#8A6A40", (.014, .014, .012), 54, None),
    "mint": ("#241A14", "#5A4630", (.015, .013, .012), 54, None),
    "sage": ("#2A1E2A", "#6A5070", (.026, .022, .02), 30, None),
    "poppy": ("#4A5A7A", "#A8B8D8", (.014, .014, .012), 60, None),
    "crocus": ("#8A4A1E", "#F0A04A", (.06, .06, .045), 7, None),              # corms
    "iris": ("#7A3A1A", "#D08040", (.04, .04, .014), 16, None),
    "hyacinth": ("#5A2A8A", "#C08AE8", (.06, .06, .055), 7, None),            # bulbs
    "flax": ("#6A3A14", "#D08A3A", (.04, .022, .008), 30, None),
    "madder": ("#1A1018", "#5A2A3A", (.028, .026, .024), 26, None),
    "ambrosial_wheat": ("#FFB52E", "#FFF3B0", (.055, .024, .022), 22, "#FFE98A"),
    "moonflower": ("#B8C8F0", "#FFFFFF", (.036, .03, .026), 18, "#E8F4FF"),
    "golden_apple": ("#C88A1E", "#FFE27A", (.05, .028, .016), 10, "#FFD84A"),
}


def seeds(name):
    """A shallow clay dish heaped with one crop's seeds, about a hand across."""
    lo, hi, (length, width, height), n, glow = SEEDS[name]
    m = Model(name + "_seeds")
    m.loft([((0, 0, 0), .1, .1), ((0, 0, .012), .135, .135), ((0, 0, .05), .17, .17), ((0, 0, .056), .158, .158), ((0, 0, .03), .125, .125)],
           10, "#8A3A24", "#F0905A")
    # Specks would vanish at arm's length, so nothing is drawn smaller than a pea.
    k = max(1.0, .03/max(length, width))
    length, width, height = length*k, width*k, max(height*k, .016)
    big = max(length, width)
    n = max(5, min(n, int(.04/(length*width))))
    reach = .125 - big*.5
    for i in range(n):
        r = reach*math.sqrt((i + .5)/n)                    # even spread over a disk, heaped in the middle
        a = i*2.39996
        turn = m.rng.uniform(0, math.pi)
        ca, sa = abs(math.cos(turn)), abs(math.sin(turn))
        at = (r*math.cos(a), r*math.sin(a), .03 + .05*(1 - (r/reach)**2) + height*.35 + m.rng.uniform(0, .006))
        shape = (length*.5*ca + width*.5*sa, length*.5*sa + width*.5*ca, height*.5)
        if glow and i % 3 == 0:
            m.ball(at, shape, glow, sides=5, glow=True)
        else:
            m.ball(at, shape, mix(lo, hi, m.rng.uniform(0, .4)), hi, sides=5)
    # A dark heap under the seeds, so the gaps between them read as shadow, not as clay.
    m.loft([((0, 0, .028), .125, .125), ((0, 0, .055), .09, .09), ((0, 0, .074), .04, .04), ((0, 0, .078), 0, 0)], 10, mix(lo, "#2A1420", .55), lo)
    return m


def crops():
    """Every crop as seeds, then its three growth stages."""
    return [m for f in CROPS for m in [seeds(f(1).name[:-2])] + [f(g) for g in (1, 2, 3)]]


def wild():
    return [grass("grass", "#5A962E", "#BEEC54"), grass("grass_gold", "#B8A038", "#FFF08A"), grass("grass_silver", "#2F8A96", "#D8FFF0"),
            grass("grass_pale", "#7A80B4", "#F0E8FF"), grass("grass_night", "#1C2F78", "#4AF0D8"),
            grass("grass_red", "#8A2A30", "#FFA04A", 7, .32), clover(), fern(), pebbles(), pebbles("pebbles_ember", "#2A1626", "#7A4A5A"),
            pebbles("pebbles_red", "#6A2430", "#D88058"), pebbles("pebbles_pale", "#6A6AA0", "#C8C0E8"),
            cypress(), stone_pine(), willow(), white_poplar(), date_palm(), silver_tree(1), silver_tree(2), silver_tree(3),
            glow_tree(), ember_tree(), dead_tree(), asphodel(), reeds(), lily(), mushrooms()]
