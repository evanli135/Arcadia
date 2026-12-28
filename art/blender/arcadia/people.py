"""Farmer, villagers, gods and tools. Characters face -Y."""
import math
from .kit import Model, mix, plus
from .flora import poppy

GOLD, CYAN, EMBER, MAGENTA, INK = "#FFC83D", "#22E0E6", "#FF6B35", "#FF2E7E", "#1E1230"


# -- tools: the grip is at the origin and the business end points up ----------
def hoe(m=None):
    m = m or Model("hoe")
    m.tube((0, 0, -.7), (0, 0, .8), .022, .02, "#6A3426", "#C07A4A")
    m.loft([((0, .02, .8), .05, .03), ((0, -.2, .7), .1, .012)], 4, "#8A7AA8", "#E8E4F8")
    return m


def sickle(m=None):
    m = m or Model("sickle")
    m.tube((0, 0, -.14), (0, 0, .12), .026, .022, "#6A3426", "#C07A4A")
    pts = [(-.02, 0, .12), (-.16, 0, .22), (-.2, 0, .4), (-.08, 0, .54), (.1, 0, .54)]
    m.limb(pts, [.018, .035, .035, .025, .002], "#C8902E", "#FFF0B0", sides=4)
    return m


def hammer(m=None):
    m = m or Model("hammer")
    m.tube((0, 0, -.35), (0, 0, .55), .032, .028, "#4A2430", "#B0683E")
    m.box((0, 0, .5), (.44, .2, .22), "#3A2A4A", "#B08A9A")
    m.box((.225, 0, .53), (.02, .15, .16), EMBER, glow=True)
    return m


def bow(m=None):
    m = m or Model("bow")
    m.limb([(0, .22, -.75), (0, -.05, -.45), (0, -.12, 0), (0, -.05, .45), (0, .22, .75)],
           [.01, .025, .035, .025, .01], "#8A9AD0", "#FFFFFF")
    m.tube((0, .22, -.75), (0, .22, .75), .006, .006, "#8AF0FF", sides=3, glow=True)
    return m


def spear(m=None):
    m = m or Model("spear")
    m.tube((0, 0, -1), (0, 0, 1.1), .024, .022, "#4A2028", "#A8583A")
    m.loft([((0, 0, 1.08), .03, .02), ((0, 0, 1.2), .08, .02), ((0, 0, 1.5), 0, 0)], 4, "#A83A3A", "#FFE0C0")
    return m


def trident(m=None):
    m = m or Model("trident")
    m.tube((0, 0, -1.1), (0, 0, 1.1), .03, .026, "#0F4A8A", "#5CF0E0")
    for x in (-.18, 0, .18):
        m.limb([(0, 0, 1.0), (x, 0, 1.12), (x*1.05, 0, 1.55+(.12 if x == 0 else 0))], [.03, .03, .003], GOLD, "#FFF6C8", sides=4)
    return m


def panpipes(m=None):
    m = m or Model("panpipes")
    for k in range(7):
        x, h = -.18+k*.06, .42-k*.045
        m.tube((x, 0, .2-h), (x, 0, .2), .028, .028, "#A8602A", "#FFD98A", sides=6)
    m.box((0, 0, .08), (.44, .075, .04), "#C0304A")
    return m


def lantern(m=None):
    m = m or Model("lantern")
    m.box((0, 0, -.36), (.2, .2, .04), "#4A2A5A")
    m.ball((0, 0, -.2), (.07, .07, .1), "#FFE27A", sides=6, glow=True)
    for x in (-.08, .08):
        for y in (-.08, .08):
            m.box((x, y, -.34), (.02, .02, .26), "#4A2A5A")
    m.loft([((0, 0, -.08), .16, .16), ((0, 0, .02), 0, 0)], 4, "#4A2A5A", "#B07AD0", phase=.5)
    m.ring((0, 0, .04), .05, .01, "#B07AD0", 8, "y")
    return m


def watering_can(m=None):
    m = m or Model("watering_can")
    m.tube((0, 0, 0), (0, 0, .28), .16, .13, "#0F6A8A", "#5CD8E0", sides=8)
    m.tube((0, -.12, .08), (0, -.4, .34), .035, .025, "#0F6A8A", "#5CD8E0")
    m.tube((0, -.38, .33), (0, -.44, .37), .03, .07, "#FFB02E", sides=7)
    m.limb([(0, .12, .06), (0, .28, .16), (0, .22, .36), (0, 0, .4), (0, -.08, .28)], [.018]*5, "#FFB02E", "#FFE08A", sides=4)
    return m


def fishing_rod(m=None):
    m = m or Model("fishing_rod")
    m.limb([(0, 0, -.3), (0, -.1, .7), (0, -.5, 1.7)], [.03, .018, .006], "#6A3426", "#E0A050")
    m.tube((0, -.5, 1.7), (0, -.52, .5), .004, .004, "#FFFFFF", sides=3)
    m.ball((0, -.52, .48), .04, MAGENTA, "#FFFFFF", sides=6)
    return m


def plough(m=None):
    m = m or Model("plough")
    m.limb([(0, -1.6, .75), (0, -.5, .5), (0, .2, .15)], [.05, .065, .06], "#6A3426", "#C07A4A")
    m.limb([(0, .1, .15), (0, .6, .5), (0, .9, .95)], [.06, .045, .035], "#6A3426", "#C07A4A")
    m.loft([((0, .3, .1), .1, .06), ((0, -.35, -.04), 0, 0)], 4, "#8A7AA8", "#FFF0E0")
    m.box((0, -1.6, .72), (1.1, .1, .09), "#6A3426", "#C07A4A")
    return m


def basket(m=None):
    m = m or Model("basket")
    m.tube((0, 0, 0), (0, 0, .3), .2, .28, "#8A4A20", "#F0B45A", sides=9)
    for k in range(9):
        a, r = k*2.4, .06*math.sqrt(k)
        m.ball((r*math.cos(a), r*math.sin(a), .33), .075,
               ("#D01A3A", "#FFB02E", "#6A2FA0")[k % 3], ("#FF7A5A", "#FFF08A", "#C08AF0")[k % 3], sides=5)
    m.limb([(-.27, 0, .28), (-.2, 0, .58), (.2, 0, .58), (.27, 0, .28)], [.02]*4, "#8A4A20", "#F0B45A", sides=4)
    return m


def shield(m=None):
    m = m or Model("shield")
    m.loft([((0, .05, 0), .46, .46), ((0, -.02, 0), .44, .44), ((0, -.1, 0), .12, .12)], 12, "#6A1A2A", "#E8683A")
    m.ring((0, .0, 0), .45, .025, GOLD, 12, "y")
    for k in range(3):
        m.loft([((-.2+.2*k, -.09, -.18), .04, .02), ((-.2+.2*k, -.09, .16), .015, .015)], 4, "#FFE0A0")
    return m


def scythe(m=None):
    """A long mowing scythe: bent snath, two grips and a curved blade low on the swing."""
    m = m or Model("scythe")
    m.limb([(0, 0, -.75), (0, 0, .2), (.03, 0, .7), (.0, 0, 1.0)], [.022, .022, .02, .02], "#6A3426", "#C07A4A")
    for z in (-.05, .42):
        m.tube((.01, 0, z), (.01, -.16, z+.03), .016, .014, "#4A2430", "#B0683E", sides=5)
    # The blade sweeps out to the side and tapers to a point.
    pts = [(0, 0, .98), (-.2, 0, 1.03), (-.45, 0, 1.01), (-.68, 0, .92), (-.85, 0, .78)]
    m.loft([(p, .012, w) for p, w in zip(pts, (.03, .05, .05, .035, .002))], 4, "#8A7AA8", "#F0ECFF")
    m.ring((0, 0, .97), .028, .01, "#C8902E", 6)
    return m


def pickaxe(m=None):
    """A miner's pick for the ore of the Black Crag."""
    m = m or Model("pickaxe")
    m.tube((0, 0, -.4), (0, 0, .5), .026, .03, "#4A2430", "#B0683E")
    m.box((0, 0, .45), (.1, .07, .09), "#3A2A4A", "#B08A9A")
    for s in (-1, 1):
        # One side comes to a point, the other to a chisel edge.
        end = (.003, .003) if s < 0 else (.006, .04)
        m.loft([((s*.04, 0, .5), .04, .03), ((s*.22, 0, .49), .03, .024), ((s*.38, 0, .42), *end)], 4, "#5A6A9A", "#E8F0FF")
    return m


def bucket(m=None):
    """A staved wooden pail with iron hoops, a rope handle and water in it. It stands on the ground."""
    m = m or Model("bucket")
    for k in range(12):
        a, b = 2*math.pi*k/12, 2*math.pi*(k+1)/12
        lo, hi = .13, .17
        v = [(lo*math.cos(a), lo*math.sin(a), 0), (lo*math.cos(b), lo*math.sin(b), 0),
             (hi*math.cos(b), hi*math.sin(b), .3), (hi*math.cos(a), hi*math.sin(a), .3),
             (lo*.86*math.cos(a), lo*.86*math.sin(a), .02), (lo*.86*math.cos(b), lo*.86*math.sin(b), .02),
             (hi*.88*math.cos(b), hi*.88*math.sin(b), .3), (hi*.88*math.cos(a), hi*.88*math.sin(a), .3)]
        m.add(v, [(0, 1, 2, 3), (7, 6, 5, 4), (3, 2, 6, 7), (0, 4, 5, 1)], "#6A3426" if k % 2 else "#7A4430", "#D08A52")
    m.loft([((0, 0, 0), .13, .13), ((0, 0, .02), .13, .13)], 12, "#4A2430", "#8A5236")
    for z, r in ((.06, .142), (.24, .166)):
        m.ring((0, 0, z), r, .009, "#5A6A9A", 12)
    m.sheet([(.14*math.cos(2*math.pi*k/12), .14*math.sin(2*math.pi*k/12), .25) for k in range(12)], "#2FB8D8", "#8AF0F0")
    for s in (-1, 1):
        m.ball((s*.168, 0, .29), .016, "#5A6A9A", sides=5)
    m.limb([(-.168, 0, .29), (-.13, 0, .42), (0, 0, .47), (.13, 0, .42), (.168, 0, .29)], [.009]*5, "#C8A86A", "#F0DCA8", sides=4)
    return m


def axe(m=None):
    """A woodcutter's axe with one broad bit."""
    m = m or Model("axe")
    m.limb([(0, 0, -.38), (.012, 0, 0), (0, 0, .42), (0, 0, .5)], [.026, .024, .026, .03], "#4A2430", "#B0683E")
    v = [(-.05, -.03, .37), (-.05, .03, .37), (-.05, .03, .5), (-.05, -.03, .5),            # the poll, behind the haft
         (.07, -.022, .385), (.07, .022, .385), (.07, .022, .49), (.07, -.022, .49),
         (.2, -.004, .3), (.2, .004, .3), (.22, .004, .55), (.22, -.004, .55)]            # flaring to the edge
    m.add(v, [(0, 1, 2, 3), (0, 4, 5, 1), (1, 5, 6, 2), (2, 6, 7, 3), (3, 7, 4, 0),
              (4, 8, 9, 5), (5, 9, 10, 6), (6, 10, 11, 7), (7, 11, 8, 4), (8, 11, 10, 9)], "#5A6A9A", "#E8F0FF")
    m.sheet([(.19, 0, .29), (.235, 0, .42), (.225, 0, .56)], "#FFFFFF")                     # the bright edge
    return m


TOOLS = [hoe, sickle, hammer, bow, spear, trident, panpipes, lantern, watering_can, fishing_rod, plough, basket, shield,
         scythe, pickaxe, bucket, axe]


# -- equipment: arms and armor --------------------------------------------------
# Weapons follow the tools: grip at the origin, business end up. Armor stands on
# the ground, facing -Y like the people who wear it.
BRONZE, BRASS, IRON, STEEL, LEATHER, HIDE = "#B8702A", "#FFE9A8", "#5A6A9A", "#E8F0FF", "#5A2A22", "#B86A3E"


def plate(m, outline, thick, color, top=None, **kw):
    """A flat plate cut to an outline of (x, z) points, for axe heads and fins."""
    n = len(outline)
    v = [(x, -thick/2, z) for x, z in outline] + [(x, thick/2, z) for x, z in outline]
    f = [tuple(range(n)), tuple(range(2*n-1, n-1, -1))] + [(k, (k+1) % n, n+(k+1) % n, n+k) for k in range(n)]
    m.add(v, f, color, top, **kw)


def hilt(m, grip=.16, guard=.2, wrap=LEATHER, metal=(BRONZE, BRASS), jewel=None):
    """Pommel, wrapped grip and crossguard. The blade starts at z = grip/2 + .03."""
    m.ball((0, 0, -grip/2-.025), .032, *metal, sides=6)
    m.tube((0, 0, -grip/2), (0, 0, grip/2), .02, .022, wrap, HIDE, sides=6)
    m.box((0, 0, grip/2), (guard, .045, .03), *metal)
    if jewel:
        m.ball((0, -.03, grip/2+.015), .018, jewel, sides=5, glow=True)
    return grip/2 + .03


def blade(m, z, length, width, color=(BRONZE, BRASS), leaf=1.0, lean=0.0, thick=.014):
    """A double-edged blade. `leaf` above 1 swells it toward the point; `lean` curves it forward."""
    at = lambda t: (lean*t*t, 0, z + length*t)
    m.loft([(at(0), width*.5, thick), (at(.3), width*.5*(1+(leaf-1)*.4), thick), (at(.62), width*.5*leaf, thick),
            (at(.86), width*.36*leaf, thick*.8), (at(1), 0, 0)], 4, *color)


def sword_xiphos(m=None):
    """The short leaf-bladed sword every hoplite carries."""
    m = m or Model("sword_xiphos")
    blade(m, hilt(m), .56, .07, leaf=1.55)
    return m


def sword_kopis(m=None):
    """A heavy forward-curving chopper, iron with a hooked grip."""
    m = m or Model("sword_kopis")
    z = hilt(m, guard=.1, metal=(IRON, STEEL))
    m.limb([(0, 0, -.1), (.05, 0, -.14), (.09, 0, -.1)], [.024, .022, .012], IRON, STEEL, sides=5)   # hook that keeps it in the hand
    blade(m, z, .6, .075, (IRON, STEEL), leaf=1.9, lean=.16)
    return m


def sword_of_the_sun(m=None):
    """A long gilded blade with a channel of light: a gift, not a purchase."""
    m = m or Model("sword_of_the_sun")
    z = hilt(m, .2, .3, "#3A2A8A", (GOLD, "#FFF6C8"), jewel=EMBER)
    m.ring((0, 0, z-.03), .07, .012, GOLD, 10, "y")
    blade(m, z, .95, .075, (GOLD, "#FFFBE0"), leaf=1.1)
    m.box((0, 0, z+.06), (.016, .022, .62), "#FFF2A0", glow=True)
    return m


def dagger(m=None):
    m = m or Model("dagger")
    blade(m, hilt(m, .11, .11), .24, .05, leaf=1.2)
    return m


def double_axe(m=None):
    """The labrys: two crescent heads on one haft."""
    m = m or Model("double_axe")
    m.tube((0, 0, -.45), (0, 0, .78), .026, .022, "#4A2430", "#B0683E")
    for s in (-1, 1):
        plate(m, [(s*.02, .5), (s*.2, .44), (s*.31, .36), (s*.35, .6), (s*.31, .84), (s*.2, .76), (s*.02, .7)], .03, BRONZE, BRASS)
        plate(m, [(s*.3, .37), (s*.355, .6), (s*.3, .83), (s*.34, .6)], .012, "#FFF6D8")           # the honed edge
    m.ball((0, 0, .8), .04, GOLD, "#FFF6C8", sides=6)
    m.ring((0, 0, .46), .034, .012, GOLD, 6)
    return m


def club(m=None):
    """A knotted olive-wood club, for those who cannot afford bronze."""
    m = m or Model("club")
    m.limb([(0, 0, -.14), (0, 0, .1), (.01, 0, .4), (0, 0, .68), (0, 0, .78)], [.026, .03, .055, .085, .05], "#5A3020", "#C8905A", sides=7)
    for k in range(6):
        a = k*1.9
        m.ball((.07*math.cos(a), .07*math.sin(a), .42+.055*k), .028, "#4A2618", "#A8683A", sides=5)
    m.ring((0, 0, -.1), .03, .01, LEATHER, 6)
    return m


def javelin(m=None):
    """Lighter than a spear and made to be thrown, with a leather throwing loop."""
    m = m or Model("javelin")
    m.tube((0, 0, -.7), (0, 0, .78), .015, .013, "#7A4A2A", "#E0A86A")
    m.loft([((0, 0, .76), .018, .014), ((0, 0, .84), .042, .014), ((0, 0, 1.04), 0, 0)], 4, BRONZE, BRASS)
    m.ring((0, .03, .02), .03, .006, LEATHER, 6, "x")
    return m


def arrow(m=None):
    m = m or Model("arrow")
    m.tube((0, 0, -.36), (0, 0, .36), .007, .007, "#8A5A32", "#E8C08A", sides=4)
    m.loft([((0, 0, .35), .008, .008), ((0, 0, .38), .022, .008), ((0, 0, .46), 0, 0)], 4, IRON, STEEL)
    for k in range(3):
        a = k*2.094
        m.sheet([(0, 0, -.2), (.045*math.cos(a), .045*math.sin(a), -.25), (.045*math.cos(a), .045*math.sin(a), -.35), (0, 0, -.36)], "#C8303A", "#FFB0A0")
    return m


def quiver(m=None):
    """A leather quiver, six arrows showing. It hangs from the origin."""
    m = m or Model("quiver")
    m.loft([((0, 0, -.5), .04, .035), ((0, 0, -.46), .06, .05), ((0, 0, 0), .075, .06), ((0, 0, .02), .068, .054)], 8, LEATHER, HIDE)
    for z in (-.4, -.04):
        m.ring((0, 0, z), .07 if z > -.2 else .06, .01, GOLD, 8)
    for k in range(6):
        a = k*1.047
        x, y = .035*math.cos(a), .03*math.sin(a)
        m.tube((x, y, -.1), (x*1.3, y*1.3, .2), .006, .006, "#8A5A32", "#E8C08A", sides=4)
        for j in range(2):
            b = a + 1.57*j
            m.sheet([(x*1.3, y*1.3, .08), (x*1.3+.035*math.cos(b), y*1.3+.035*math.sin(b), .1), (x*1.3+.035*math.cos(b), y*1.3+.035*math.sin(b), .19), (x*1.3, y*1.3, .2)],
                    ("#C8303A", "#3A8AC8", "#F0F0F0")[k % 3], "#FFFFFF")
    m.limb([(-.07, 0, -.02), (-.16, 0, .16), (-.1, 0, .34)], [.012, .012, .012], LEATHER, HIDE, sides=4)       # shoulder strap
    return m


def helmet(m=None):
    """A Corinthian helmet with a horsehair crest."""
    m = m or Model("helmet")
    m.loft([((0, .01, 0), .125, .15), ((0, .01, .13), .135, .16), ((0, .02, .25), .1, .125), ((0, .02, .31), 0, 0)], 10, BRONZE, BRASS)
    m.box((0, -.148, .1), (.2, .03, .045), INK)                       # the eye slit
    m.box((0, -.16, .02), (.03, .03, .13), BRONZE, BRASS)             # nose guard
    for s in (-1, 1):
        m.box((s*.07, -.14, -.05), (.07, .04, .08), BRONZE, BRASS)    # cheek pieces
    for k in range(10):
        t = k/9
        y = -.13 + .34*t
        z = .245 + .075*math.sin(math.pi*min(1, t*1.25)) - .1*max(0, t-.8)/.2
        m.box((0, y, z), (.036, .042, .12 + .05*math.sin(math.pi*t)), "#A8142E", "#FF7A5A")
    m.box((0, .02, .3), (.024, .3, .03), GOLD)
    return m


def breastplate(m=None):
    """A bronze cuirass shaped to the chest, with a gilded sun."""
    m = m or Model("breastplate")
    m.loft([((0, 0, .02), .15, .1), ((0, 0, 0), .17, .12), ((0, 0, .2), .2, .14), ((0, -.01, .38), .215, .15), ((0, 0, .47), .17, .11), ((0, 0, .5), .1, .08)],
           10, BRONZE, BRASS)
    m.ring((0, 0, .01), .17, .014, GOLD, 10)
    for s in (-1, 1):
        m.ball((s*.2, 0, .45), (.07, .08, .045), BRONZE, BRASS, sides=7)          # shoulder guards
        m.ball((s*.085, -.135, .32), (.07, .03, .06), "#C8862E", BRASS, sides=7)  # the chest, as armorers flatter it
    m.ball((0, -.15, .17), .032, GOLD, sides=6, glow=True)
    for k in range(8):
        a = k*.785
        m.blade((0, -.15, .17), (.075*math.cos(a), -.15, .17+.075*math.sin(a)), .016, GOLD, "#FFF6C8")
    for k in range(7):                                                                # leather strips at the hip
        x = -.15 + .05*k
        m.box((x, -.1+.02*abs(k-3)/3, -.14), (.042, .012, .15), LEATHER, HIDE)
    return m


def greaves(m=None):
    """A pair of shin guards."""
    m = m or Model("greaves")
    for s in (-1, 1):
        x = s*.1
        m.loft([((x, 0, 0), .048, .055), ((x, -.005, .14), .06, .07), ((x, 0, .32), .048, .052), ((x, -.01, .4), .056, .045), ((x, -.015, .44), .03, .02)],
               8, BRONZE, BRASS)
        m.ring((x, 0, .02), .052, .008, GOLD, 8)
        m.ball((x, -.062, .4), .016, GOLD, sides=5)
    return m


def winged_sandals(m=None):
    """A pair of sandals with small wings at the heel. They do not stay put."""
    m = m or Model("winged_sandals")
    for s in (-1, 1):
        x = s*.09
        m.box((x, 0, 0), (.09, .25, .022), LEATHER, HIDE)
        for y in (-.07, .0, .07):
            m.ring((x, y, .03), .045, .007, GOLD, 6, "y")
        m.tube((x, .1, .02), (x, .1, .16), .008, .008, GOLD, sides=4)
        for k in range(3):
            m.leaf((x+s*.03, .1, .06+.03*k), (x+s*(.17-.03*k), .2+.02*k, .15+.07*k), .07, "#FFFFFF", "#9AE8FF", lift=.3)
        m.ball((x+s*.03, .1, .1), .014, CYAN, sides=5, glow=True)
    return m


EQUIPMENT = [sword_xiphos, sword_kopis, sword_of_the_sun, dagger, double_axe, club, javelin, arrow, quiver,
             helmet, breastplate, greaves, winged_sandals]


def equipment():
    return [e() for e in EQUIPMENT]


# -- characters ---------------------------------------------------------------
CHIN, BIG = 1.46, 1.3      # heads are drawn larger than life, scaled up from the chin


def person(name, skin, hair, cloth, trim=GOLD, h=1.7, w=1.0, short=False, style="bun", cloak=None,
           left=None, right=None, eye="#6A3A1E", eyeglow=False, sash=None, goat=False, trimglow=False, bare=False,
           pose=((.42, -.12, .92), (.42, -.18, .98)), stern=False):
    """Stylised figure in draped Greek dress with a large, expressive head."""
    m = Model(name)
    k = h/1.7
    q = k*BIG

    def P(x, y, z):
        if z > CHIN and abs(x) < .3:
            x, y, z = x*BIG, y*BIG, CHIN + (z-CHIN)*BIG
        return (x*k, y*k, z*k)
    dark, lit = mix(skin, "#7A2A4A", .3), mix(skin, "#FFD9A0", .12)
    leather = ("#6A3426", "#C07A4A")

    # -- legs
    if goat:
        for s in (-1, 1):
            m.limb([P(s*.1, .02, 1.0), P(s*.15, -.05, .78), P(s*.17, -.1, .56), P(s*.15, .1, .3), P(s*.15, .01, .1)],
                   [.15*k, .155*k, .11*k, .065*k, .06*k], *hair, sides=9)
            m.loft([(P(s*.15, -.03, 0), .075*k, .085*k), (P(s*.15, 0, .12), .058*k, .058*k)], 8, INK)
            for j in range(16):          # shaggy fleece
                a, z = j*2.4, .34+.036*j
                r = .1+.05*math.sin((z-.3)*4)
                c = P(s*.155+r*math.cos(a), -.02+r*math.sin(a), z)
                m.leaf(c, plus(c, (.05*k*math.cos(a), .05*k*math.sin(a), -.13*k)), .085*k, *hair, side=(-math.sin(a), math.cos(a), 0), lift=.05)
    elif short:
        for s in (-1, 1):
            m.limb([P(s*.095, 0, .85), P(s*.105, -.015, .62), P(s*.11, -.02, .46), P(s*.112, .025, .32), P(s*.11, .015, .09)],
                   [.1*k*w, .085*k*w, .062*k*w, .07*k*w, .042*k*w], dark, lit, sides=9)
            m.loft([(P(s*.11, .07, .035), .045*k, .035*k), (P(s*.11, 0, .045), .055*k, .045*k), (P(s*.115, -.11, .03), .055*k, .028*k), (P(s*.115, -.16, .025), .03*k, .02*k)], 8, *leather)
            for z in (.13, .2, .27):     # sandal straps
                m.ring(P(s*.11, .02, z), (.05+.02*(z > .2))*k*w*1.12, .008*k, leather[1], 9)

    # -- robe
    if not goat:
        hem, r = (.5, .27) if short else (.03, .36)
        n = 26 if not short else 22
        m.pleats([(P(0, .025, hem), r*k*w, r*.88*k*w), (P(0, .015, hem+(.98-hem)*.45), (r*.72+.02)*k*w, (r*.62)*k*w), (P(0, 0, 1.0), .165*k*w, .13*k*w)],
                 n, *cloth, amp=.075, vary=.05)
        m.pleats([(P(0, .025, hem-.004), (r+.008)*k*w, (r*.88+.008)*k*w), (P(0, .025, hem+.045), (r*.975+.004)*k*w, (r*.86+.004)*k*w)],
                 n, trim, amp=.075, glow=trimglow, vary=.03)
        over = (mix(cloth[0], cloth[1], .55), mix(cloth[1], "#FFFFFF", .16))
        m.pleats([(P(0, .01, .76 if not short else .82), .245*k*w, .205*k*w), (P(0, 0, 1.03), .17*k*w, .135*k*w)], 20, *over, amp=.09, vary=.05)
    top = (dark, lit) if bare or goat else (mix(cloth[0], cloth[1], .5), mix(cloth[1], "#FFFFFF", .12))
    broad = 1.12 if bare or goat or w > 1.2 else 1.0
    m.loft([(P(0, 0, .97), .162*k*w, .125*k*w), (P(0, -.005, 1.08), .175*k*w, .13*k*w), (P(0, -.015, 1.22), .205*k*w*broad, .15*k*w),
            (P(0, -.005, 1.33), .215*k*w*broad, .135*k*w), (P(0, .005, 1.405), .15*k*w*broad, .1*k*w), (P(0, .01, 1.44), .075*k*w, .065*k*w)], 12, *top)
    if bare or goat:
        for s in (-1, 1):                # chest
            m.ball(P(s*.085*w, -.1*w, 1.27), (.09*k*w, .06*k*w, .06*k*w), dark, lit, sides=8)
    else:                                # gathered neckline
        m.limb([P(-.17*w, -.03, 1.4), P(-.07, -.125*w, 1.335), P(0, -.145*w, 1.31), P(.07, -.125*w, 1.335), P(.17*w, -.03, 1.4)], [.012*k]*5, trim, sides=5, glow=trimglow)
    m.loft([(P(0, 0, .985), .182*k*w, .146*k*w), (P(0, 0, 1.045), .18*k*w, .142*k*w)], 14, sash or trim, glow=trimglow and not sash)
    m.ball(P(0, -.145*w, 1.015), (.035*k, .02*k, .035*k), GOLD, "#FFF3C0", sides=9)

    # -- head
    m.tube(P(0, .012, 1.4), P(0, .0, 1.5), .05*k*max(1, w*.85), .046*k*max(1, w*.85), dark, lit, sides=9)
    m.loft([(P(0, -.056, 1.462), .034*q, .036*q), (P(0, -.045, 1.488), .07*q, .072*q), (P(0, -.02, 1.54), .1*q, .108*q), (P(0, -.005, 1.61), .115*q, .125*q),
            (P(0, 0, 1.68), .112*q, .12*q), (P(0, 0, 1.735), .075*q, .08*q), (P(0, 0, 1.755), 0, 0)], 14, dark, lit, phase=.5, vary=.02)
    m.loft([(P(0, -.122, 1.6), .008*q, .007*q), (P(0, -.142, 1.562), .017*q, .013*q), (P(0, -.123, 1.55), .013*q, .006*q)], 6, mix(lit, "#FF9A7A", .18))
    lips = mix(dark, "#C0304A", .5)
    bend = -.004 if stern else .006
    m.limb([P(-.03, -.119, 1.519+bend), P(-.012, -.13, 1.516), P(.012, -.13, 1.516), P(.03, -.119, 1.519+bend)], [.002*q, .0065*q, .0065*q, .002*q], lips, sides=5)
    for s in (-1, 1):
        n = (s*.36, -.93, 0)
        ex, ey, ez = s*.049, -.112, 1.594
        def E(u, z, out):                # a point on the face around this eye
            return P(ex + s*u*.93, ey + u*.36 - out, ez + z)
        rim = [(-.03, -.002), (-.018, .017), (.004, .022), (.026, .013), (.034, .002), (.022, -.014), (.0, -.019), (-.019, -.014)]
        m.add([E(0, .001, .012)] + [E(u, z, .004) for u, z in rim], [(0, i+1, (i+1) % 8+1) for i in range(8)], "#FFF9F0", closed=False, vary=0)
        def disc(r, out, c, t=None, dz=0.0, du=0.0, glow=False, tall=1.12):
            m.add([E(du, dz, out)] + [E(du + r*math.cos(a*.6283), dz + r*tall*math.sin(a*.6283), out-.001) for a in range(10)],
                  [(0, i+1, (i+1) % 10+1) for i in range(10)], c, t, closed=False, vary=0, glow=glow)
        disc(.0168, .0145, mix(eye, INK, .1) if not eyeglow else eye, None if eyeglow else mix(eye, INK, .6), glow=eyeglow)
        disc(.0082, .016, INK)
        disc(.0055, .0175, "#FFFFFF", dz=.0075, du=-s*.0055, glow=True)
        disc(.0028, .0175, "#FFFFFF", dz=-.008, du=s*.006, glow=True)
        m.limb([E(-.031, -.001, .009), E(-.016, .019, .013), E(.006, .0245, .013), E(.028, .0145, .011), E(.042, .006, .004)], [.002*q, .0045*q, .0055*q, .005*q, .001*q], INK, sides=5)
        tilt = .012 if stern else -.002
        m.limb([E(-.032, .034-tilt, .012), E(.002, .044, .013), E(.04, .034, .004)], [.004*q, .0068*q, .0018*q], mix(hair[0], INK, .25), sides=5)
        m.ball(P(s*.07, -.079, 1.55), (.018*q, .011*q, .0095*q), mix(lit, "#FF6A5A", .3), sides=9, vary=0)
        m.loft([(P(s*.108, .005, 1.585), .012*q, .024*q), (P(s*.128, .012, 1.592), .014*q, .028*q), (P(s*.132, .016, 1.6), .006*q, .014*q)], 7, dark, lit)

    # -- hair: a cap, a swept fringe, then the style
    def lock(points, r, tip=.12, sides=6):
        n = len(points)
        m.limb([P(*p) for p in points], [r*q*(.75 if i == 0 else 1-(1-tip)*(i/(n-1))**1.6) for i in range(n)], *hair, sides=sides, vary=.09)
    if style != "none":
        m.loft([(P(0, .06, 1.515), .075*q, .05*q), (P(0, .042, 1.57), .118*q, .092*q), (P(0, .032, 1.65), .131*q, .112*q), (P(0, .012, 1.725), .118*q, .122*q),
                (P(0, .008, 1.775), .07*q, .078*q), (P(0, .008, 1.79), 0, 0)], 14, *hair, phase=.5, vary=.07)
        for j in range(8):               # side-parted fringe
            t = j/7
            x0 = .035
            x1 = -.118 + .236*t
            lock([(x0+(x1-x0)*.25, -.055, 1.778), (x0+(x1-x0)*.75, -.118+.05*abs(t-.5), 1.735), (x1*1.02, -.125+.2*abs(t-.5)**1.6, 1.672-.03*abs(t-.5))], .034, .08)
        for s in (-1, 1):
            lock([(s*.1, -.05, 1.72), (s*.128, -.058, 1.62), (s*.122, -.075, 1.52)], .022, .06)
    if style == "bun":
        m.ball(P(0, .15, 1.72), .068*q, *hair, sides=9)
        m.ring(P(0, .115, 1.71), .055*q, .012*q, trim, 10, "y", glow=trimglow)
        for j in range(5):
            a = j*1.257
            lock([(.03*math.cos(a), .15, 1.72+.03*math.sin(a)), (.07*math.cos(a), .17, 1.72+.07*math.sin(a))], .02)
    elif style == "long":
        for j in range(13):
            x = (j-6)*.021
            sway = .05*math.sin(j*1.7)
            z1 = 1.02+.09*abs(j-6)/6+.05*(j % 2)
            pts = [P(x, .085, 1.7), P(x*1.25, .125, 1.56)]
            pts += [(k*(x*2.3), k*.2, k*1.4), (k*(x*2.8+sway*.5), k*.25, k*1.24), (k*(x*3.1+sway), k*.22, k*z1)]
            m.limb(pts, [.035*q, .04*q, .042*k, .036*k, .003], *hair, sides=6, vary=.09)
        for s in (-1, 1):                # locks falling over the shoulders
            m.limb([P(s*.115, .0, 1.6), (s*k*.17, -.03*k, k*1.42), (s*k*.19*w**.5, -.13*k*w, k*1.28), (s*k*.15, -.17*k*w, k*1.12)], [.028*q, .034*k, .032*k, .004], *hair, sides=6)
    elif style == "wild":
        for j in range(34):
            a = j*2.39996
            u = (j+.5)/34
            z = 1.56+.215*u
            r = .115*math.sqrt(max(.05, 1-((z-1.62)/.17)**2)) if z > 1.62 else .115
            c, d = math.cos(a), math.sin(a)
            if d < -.45 and z < 1.7:
                continue
            lock([(r*.8*c, .02+r*.8*d, z), (r*1.22*c, .03+r*1.22*d, z+.03), (r*1.55*c+.02, .045+r*1.5*d, z+.045+.035*(j % 3))], .034, .05, 5)
    elif style == "braid":
        for j in range(9):
            t = j/8
            c = P(0, .12, 1.62) if j == 0 else (k*(.1+.1*math.sin(t*2.6)), k*(.15-.29*t**1.4*w), k*(1.56-.5*t))
            m.ball(c, (.047*k*(1.15-.5*t), .04*k*(1.15-.5*t), .05*k*(1.1-.4*t)), *hair, sides=7)
        m.ring((c[0], c[1], c[2]+.03*k), .024*k, .01*k, trim, 8, glow=trimglow)

    # -- arms and hands
    for s, held, hand in ((-1, left, pose[0]), (1, right, pose[1])):
        wide = max(1, w*.9)
        sh, el, hd = P(s*.215*w*broad, 0, 1.355), P(s*(.29*w*broad+.02), .035, 1.135), P(s*hand[0]*wide, hand[1], hand[2])
        big = w**1.25 if bare else w
        m.ball(sh, (.085*k*big, .08*k*big, .08*k*big), *((dark, lit) if bare or goat else top), sides=9)
        up = tuple(sh[i]*.5+el[i]*.5 for i in range(3))
        fore = tuple(el[i]*.65+hd[i]*.35 for i in range(3))
        m.limb([sh, up, el, fore, hd], [.062*k*big, .066*k*big, .048*k*big, .055*k*big, .034*k*w], dark, lit, sides=9)
        if not (bare or goat):           # short draped sleeve pinned at the shoulder
            low = tuple(sh[i]*.35+el[i]*.65 for i in range(3))
            m.loft([(low, .092*k*w, .098*k*w), (up, .084*k*w, .088*k*w), (plus(sh, (0, 0, .02*k)), .07*k*w, .075*k*w)], 12, *top, vary=.09)
            m.ball(plus(sh, (-s*.02*k, -.07*k*w, .035*k)), .023*k, GOLD, "#FFF3C0", sides=8)
        cuff = [tuple(hd[i]+(el[i]-hd[i])*t for i in range(3)) for t in (.22, .42)]
        m.tube(cuff[0], cuff[1], .044*k*w, .056*k*big, trim, sides=10, glow=trimglow)
        g = max(1, w*.9)*k
        m.ball(hd, (.036*g, .04*g, .044*g), dark, lit, sides=8)
        for j in range(4):
            y = -.028+.019*j
            if held:                     # fingers wrap the grip
                m.limb([plus(hd, (s*.03*g, .01*g, y*g)), plus(hd, (s*.012*g, -.042*g, y*g)), plus(hd, (-s*.03*g, -.03*g, y*g))], [.0125*g, .0125*g, .009*g], dark, lit, sides=5)
            else:
                m.limb([plus(hd, (s*.004*g, y*g, -.025*g)), plus(hd, (s*.012*g, y*1.1*g, -.065*g)), plus(hd, (-s*.004*g, y*1.05*g, -.096*g))], [.013*g, .0115*g, .007*g], dark, lit, sides=5)
        m.limb([plus(hd, (-s*.02*g, -.025*g, .0)), plus(hd, (-s*.034*g, -.05*g, -.03*g))], [.014*g, .009*g], dark, lit, sides=5)
        if held:
            m.put(held(), hd, scale=k)

    # -- cloak: hangs from the shoulders in deep folds and catches the wind
    if cloak:
        n, lv = 17, (1.41, 1.2, .9, .5, .1)
        grid = []
        for i, z in enumerate(lv):
            t = i/(len(lv)-1)
            row = []
            for j in range(n):
                u = 2*j/(n-1)-1
                fold = (.022+.05*t)*(1 if j % 2 else -1)
                half = (.2+.27*t**.8)*w
                x = half*u + .06*t*t
                y = .115*w + .24*t**1.2 + fold - .1*u*u*(1-.55*t)
                row.append((k*x, k*y, k*(z + .07*t*math.sin(u*3+1))))
            grid.append(row)
        v = [p for row in grid for p in row]
        inner, outer = cloak[0], cloak[1]
        for i in range(len(lv)-1):
            f = [(i*n+j, i*n+j+1, (i+1)*n+j+1, (i+1)*n+j) for j in range(n-1)]
            ca, cb = mix(outer, inner, (i+1)/len(lv)), mix(outer, inner, i/len(lv))
            ids = sorted({a for q4 in f for a in q4})
            lut = {a: b for b, a in enumerate(ids)}
            m.add([v[a] for a in ids], [tuple(lut[a] for a in q4) for q4 in f], ca, cb, closed=False, vary=.06)
        edge = grid[-1]
        for a, b in zip(edge, edge[1:]):
            m.sheet([a, b, plus(b, (0, .004, .045*k)), plus(a, (0, .004, .045*k))], trim, glow=trimglow)
        for s in (-1, 1):
            m.limb([P(s*.2*w, .09, 1.4), P(s*.2*w, -.03, 1.425), P(s*.17*w, -.1*w, 1.37)], [.03*k, .045*k, .03*k], inner, outer, sides=7)
            m.ball(P(s*.175*w, -.105*w, 1.375), .03*k, trim, sides=9, glow=trimglow)
    return m, P, k


def beard(m, P, k, c, length, n, width=.1):
    """Wavy locks from the jaw, with a moustache that leaves the mouth clear."""
    for j in range(n):
        t = 2*j/(n-1)-1
        x, side = width*t, abs(t)
        ln = length*(1-.55*side)
        m.limb([P(x, -.112+.075*side**2, 1.503+.06*side**2), P(x*1.12, -.145+.06*side**2, 1.503-.35*ln), P(x*.95+.012*math.sin(j*2), -.15+.04*side, 1.503-.8*ln), P(x*.6, -.135, 1.5-ln)],
               [.026*k, .034*k, .024*k, .003], *c, sides=6, vary=.09)
    if n > 5:
        for s in (-1, 1):
            m.limb([P(0, -.136, 1.543), P(s*.035, -.136, 1.538), P(s*.07, -.112, 1.512)], [.009*k, .017*k, .003], *c, sides=6)


def circlet(m, P, k, color, n=8, tall=.12, glow=False):
    for j in range(n):
        a = math.pi*2*j/n
        x, y = .13*math.cos(a), .13*math.sin(a)
        m.loft([(P(x, y, 1.7), .025*k, .02*k), (P(x*1.35, y*1.35, 1.7+tall*(1+.4*(j % 2))), 0, 0)], 4, color, glow=glow)


def demeter():
    m, P, k = person("god_demeter", "#C87A52", ("#D98A1E", "#FFE06A"), ("#1F5A3A", "#E8B83A"), h=2.2, style="long",
                     cloak=("#24123A", "#5A2F7A"), right=sickle, trimglow=True, pose=((.36, -.26, 1.06), (.42, -.18, .98)))
    for j in range(11):
        a = math.pi*2*j/11
        m.leaf(P(.12*math.cos(a), .12*math.sin(a), 1.71), P(.2*math.cos(a), .2*math.sin(a), 1.93), .06*k, "#E08A1E", "#FFF08A")
    for j in range(9):
        a = j*2.4
        x, y = -.36+.05*math.cos(a), -.27+.05*math.sin(a)
        m.tube(P(-.36, -.26, .85), P(x*1.02, y, 1.38), .01*k, .008*k, "#B87A22", "#F7E53E", sides=3)
        m.loft([(P(x*1.02, y, 1.36), .025*k, .025*k), (P(x*1.05, y*1.05, 1.55), 0, 0)], 4, "#F59A24", "#FFE98A")
    return m


def hephaestus():
    m, P, k = person("god_hephaestus", "#8A4A38", ("#5A1A2A", "#FF7A2E"), ("#3A1E2E", "#8A4A2E"), EMBER, 2.15, 1.4, short=True, stern=True,
                     style="none", right=hammer, bare=True, trimglow=True, eye="#FFC83D", eyeglow=True, sash="#C0702E")
    beard(m, P, k, ("#B82A1E", "#FF8A3A"), .22, 11)
    m.loft([(P(0, -.17, .5), .2*k, .02*k), (P(0, -.17, 1.3), .15*k, .02*k)], 4, "#4A2430", "#A8602E", phase=.5)
    for z in (.2, .42, .6):      # bronze leg brace
        m.ring(P(.11, 0, z), .12*k, .018*k, "#FFB04A", 8)
    for x in (.0, .23):
        m.tube(P(x, 0, .12), P(x, 0, .68), .016*k, .016*k, "#FFB04A", sides=4)
    m.box(P(0, -.03, 1.7), (.27*k, .3*k, .035*k), "#6A3426")
    for s in (-1, 1):
        m.ball(P(s*.055, -.15, 1.72), .036*k, "#FFC83D", sides=6, glow=True)
    return m


def artemis():
    m, P, k = person("god_artemis", "#A86A5A", ("#C8D8F8", "#FFFFFF"), ("#0F5A6A", "#5CE0D0"), "#C8F4FF", 2.05, .92, short=True,
                     style="braid", left=bow, cloak=("#1F7A7A", "#A8F0E0"), trimglow=True, eye="#0F5A6A")
    for j in range(9):
        a = math.pi*(.1+.8*j/8)+math.pi
        m.ball(P(.15*math.cos(a), -.06, 1.93+.13*math.sin(a)), .024*k*(1.3-abs(j-4)*.18), "#C8F4FF", sides=5, glow=True)
    m.tube(P(.12, .16, .95), P(-.1, .2, 1.45), .06*k, .07*k, "#6A3426", "#C07A4A")
    for j in range(4):
        m.blade(P(-.1+.03*j, .2, 1.42), P(-.13+.035*j, .21, 1.66), .05*k, "#FFFFFF", CYAN)
    return m


def pan():
    m, P, k = person("god_pan", "#C8704A", ("#5A2A1E", "#C8803A"), ("#2F7A3A", "#A8D04A"), "#C0304A", 1.8, 1.05, goat=True,
                     style="wild", right=panpipes, pose=((.42, -.12, .92), (.24, -.34, 1.38)), eye="#FFC83D", eyeglow=True)
    for s in (-1, 1):
        m.limb([P(s*.07, -.05, 1.75), P(s*.15, .02, 1.92), P(s*.24, .12, 1.95), P(s*.28, .1, 1.82)], [.04*k, .033*k, .025*k, .003], "#6A3A4A", "#FFE0A0")
    beard(m, P, k, ("#5A2A1E", "#C8803A"), .12, 5, .045)
    for j in range(9):
        a = j*.7
        m.leaf(P(.12*math.cos(a), .12*math.sin(a), 1.76), P(.21*math.cos(a), .21*math.sin(a), 1.82), .09*k, "#1F8A4A", "#B8E04A")
    return m


def poseidon():
    m, P, k = person("god_poseidon", "#4A7A9A", ("#D0F0FF", "#FFFFFF"), ("#0A1F5A", "#1F9AC0"), CYAN, 2.45, 1.25, style="long", bare=True, stern=True,
                     cloak=("#0F3A8A", "#3FE0D0"), right=trident, trimglow=True, eye=CYAN, eyeglow=True)
    beard(m, P, k, ("#7AC8F0", "#FFFFFF"), .3, 13)
    circlet(m, P, k, "#FF7A8A", 9, .13)
    return m


def persephone():
    m, P, k = person("god_persephone", "#D89A8A", ("#3A0F2A", "#A82A4A"), ("#2A1450", "#FF7AAA"), GOLD, 2.05, .95,
                     style="long", cloak=("#1E0F3A", "#8A3FA0"), trimglow=True, eye="#A00A3A", pose=((.42, -.12, .92), (.3, -.32, 1.12)))
    circlet(m, P, k, GOLD, 8, .1, True)
    m.ball(P(.3, -.33, 1.2), .075*k, "#A00A3A", "#FF5A4A", sides=7)
    for j in range(10):
        a = j*.63
        c = ("#FF5A7A", "#FFFFFF", "#C08AFF")[j % 3]
        for q in range(5):
            b = q*1.257
            x, y, z = .37*math.cos(a), .02+.32*math.sin(a), .14+.05*(j % 2)
            m.leaf(P(x, y, z), P(x+.06*math.cos(b), y+.02, z+.06*math.sin(b)), .045*k, "#FFE27A", c, lift=.0)
    return m


def ares():
    m, P, k = person("god_ares", "#A84A3A", ("#2A0F1E", "#6A1A2A"), ("#2A0F1E", "#A81E2E"), "#FF9A3A", 2.3, 1.3, short=True, stern=True,
                     style="none", cloak=("#5A0F1E", "#FF3A3A"), right=spear, left=shield, eye=MAGENTA, eyeglow=True, pose=((.46, -.2, 1.0), (.46, -.16, .98)))
    m.loft([(P(0, 0, 1.0), .19*k*1.35, .15*k*1.35), (P(0, -.01, 1.2), .245*k*1.35, .165*k*1.35), (P(0, 0, 1.38), .225*k*1.35, .14*k*1.35)], 8, "#5A1A2A", "#E8803A")
    bronze = ("#7A2E2A", "#FFC05A")
    m.loft([(P(0, .008, 1.643), .172*k, .186*k), (P(0, .008, 1.7), .17*k, .182*k), (P(0, .01, 1.765), .135*k, .15*k), (P(0, .01, 1.81), .06*k, .07*k), (P(0, .01, 1.82), 0, 0)], 14, *bronze, phase=.5)
    m.ring(P(0, .008, 1.648), .175*k, .012*k, "#FFD98A", 14)
    m.limb([P(0, -.147, 1.66), P(0, -.158, 1.6), P(0, -.15, 1.55)], [.022*k, .017*k, .008*k], *bronze, sides=5)
    for s in (-1, 1):                    # cheek guards
        m.limb([P(s*.125, -.03, 1.66), P(s*.128, -.05, 1.56), P(s*.095, -.1, 1.475)], [.05*k, .045*k, .015*k], *bronze, sides=6)
    for j in range(9):
        a = -.5+j*.32
        m.loft([(P(0, -.13*math.cos(a), 1.72+.12*math.sin(a+.3)), .03*k, .05*k), (P(0, -.3*math.cos(a), 1.82+.26*math.sin(a+.3)), 0, 0)], 4, "#A00F2A", "#FF4A3A")
    for s in (-1, 1):
        for j in range(3):
            m.loft([(P(s*.3, 0, 1.44-.05*j), .1*k, .1*k), (P(s*(.46+.03*j), 0, 1.5-.09*j), 0, 0)], 5, "#6A2A2A", "#FFB04A")
    return m


def unnamed_daughter():
    """Face hidden behind a veil of light; the horse ears are her mother's secret."""
    m, P, k = person("god_unnamed_daughter", "#8A7AC0", ("#1A1450", "#5A4AD0"), ("#120E3A", "#4A5AD0"), "#9AF0FF", 2.0, .9, style="long",
                     cloak=("#0F0A2E", "#2FC0B0"), right=lantern, trimglow=True, pose=((.36, -.2, .98), (.34, -.34, 1.16)))
    m.loft([(P(0, -.1, 1.44), .1*k, .06*k), (P(0, -.1, 1.6), .115*k, .07*k), (P(0, -.08, 1.72), .1*k, .06*k)], 8, "#E8F8FF", "#8AD0F0")
    for s in (-1, 1):
        m.loft([(P(s*.07, .02, 1.76), .04*k, .025*k), (P(s*.1, .04, 1.98), 0, 0)], 4, "#1A1450", "#8A7AF0")
    for j in range(9):
        a = math.pi*2*j/9
        m.ball(P(.24*math.cos(a), .06+.05*math.sin(a), 1.8+.24*math.sin(a)), .02*k, GOLD, sides=5, glow=True)
    for j in range(14):
        a = j*2.4
        m.ball(P(.34*math.cos(a)*(1-j*.03), .02+.29*math.sin(a)*(1-j*.03), .1+.05*j), .013*k, "#9AF0FF", sides=4, glow=True)
    return m


def straw_hat(m, P, k):
    m.loft([(P(0, 0, 1.73), .33*k, .33*k), (P(0, 0, 1.76), .15*k, .16*k), (P(0, 0, 1.87), .11*k, .12*k)], 10, "#C8802E", "#FFE27A", vary=.1)
    m.loft([(P(0, 0, 1.765), .155*k, .165*k), (P(0, 0, 1.8), .145*k, .152*k)], 10, "#C0304A")


def farmer():
    m, P, k = person("farmer", "#B8704A", ("#3A1A2A", "#8A3A2E"), ("#0F5A7A", "#3FC0C0"), "#FFB02E", 1.7, short=True, style="braid", right=hoe, sash="#C0304A")
    straw_hat(m, P, k)
    m.box(P(-.2, .1, .82), (.16*k, .1*k, .2*k), "#8A4A20", "#F0B45A")
    return m


def villagers():
    elder, P, k = person("villager_elder", "#A8684A", ("#C8C0D8", "#FFFFFF"), ("#4A2A6A", "#A87AC0"), "#FFD27A", 1.58, style="bun", cloak=("#6A3A7A", "#D8A0D0"))
    elder.tube(P(.42, -.2, 0), P(.42, -.18, 1.15), .02, .025, "#5A2A2A", "#C07A4A")
    shep, P, k = person("villager_shepherd", "#C88A5A", ("#6A2A1E", "#D07A3A"), ("#6A5A2A", "#D8C86A"), "#A8432E", 1.75, short=True, style="wild", cloak=("#B8A8C8", "#FFF8EC"))
    shep.limb([P(.42, -.18, 0), P(.42, -.18, 1.7), P(.5, -.18, 1.88), P(.6, -.18, 1.78), P(.56, -.18, 1.66)], [.022]*5, "#5A2A2A", "#C07A4A")
    merch, P, k = person("villager_merchant", "#8A4A3A", ("#1E1230", "#4A2A5A"), ("#8A0F4A", "#FF7A5A"), GOLD, 1.72, 1.25, style="bun", left=basket, cloak=("#4A1A7A", "#C05AE0"))
    appr, P, k = person("villager_smith", "#9A5A42", ("#1E1230", "#5A2A3A"), ("#3A2A4A", "#8A6A8A"), EMBER, 1.74, 1.15, short=True, style="wild", right=hammer, sash="#C0702E")
    child, P, k = person("villager_child", "#D89A6A", ("#8A4A1E", "#FFB84A"), ("#C0502E", "#FFC04A"), "#3FC0C0", 1.15, 1.1, short=True, style="wild")
    child.put(poppy(3), (-.3, -.09, .5), 0, .5)
    return [elder, shep, merch, appr, child]


def shade():
    """A gentle ghost still holding its hoe."""
    m = Model("shade")
    c = ("#5A6AC8", "#EEF4FF")
    m.pleats([((0, .16, .1), .1, .09), ((.05, .1, .35), .22, .18), ((.0, .03, .75), .24, .19), ((0, 0, 1.05), .17, .13)], 16, *c, amp=.13, twist=.06)
    m.loft([((0, 0, 1.0), .175, .13), ((0, 0, 1.28), .2, .13), ((0, 0, 1.4), .12, .09), ((0, 0, 1.47), .05, .05)], 12, "#A8B4F0", "#F4F8FF")
    m.loft([((0, -.03, 1.46), .06, .06), ((0, -.02, 1.54), .125, .135), ((0, 0, 1.66), .15, .16), ((0, .01, 1.77), .1, .11), ((0, .03, 1.83), 0, 0)], 12, "#C8D4FA", "#FFFFFF")
    m.loft([((0, .06, 1.44), .1, .07), ((0, .05, 1.6), .17, .15), ((0, .04, 1.76), .13, .14), ((.02, .1, 1.9), 0, 0)], 11, "#6A78D0", "#C8D4FA")
    for s in (-1, 1):
        m.ball((s*.055, -.14, 1.62), (.024, .014, .032), "#4AE8F0", sides=9, glow=True)
        m.limb([(s*.19, 0, 1.33), (s*.3, .02, 1.14), (s*.33, -.22, 1.0)], [.065, .055, .03], "#8A9AE4", "#EEF4FF", sides=8)
    m.limb([(-.025, -.158, 1.55), (0, -.165, 1.545), (.025, -.158, 1.55)], [.003, .006, .003], "#5A6AC8", sides=5)
    m.put(hoe(), (.33, -.24, 1.0))
    return m


def horn_of_plenty(m=None):
    """A goat's horn spilling grain and fruit. Held by its narrow end."""
    m = m or Model("horn_of_plenty")
    m.limb([(0, .06, -.12), (0, .02, .0), (0, -.06, .14), (0, -.2, .26)], [.012, .04, .075, .115], "#C8862E", "#FFE9A8", sides=8)
    m.ring((0, -.2, .26), .115, .014, GOLD, 9, "y")
    for k, c in enumerate(("#C8303A", "#FFC83D", "#7A2A8A", "#FF8A3A", "#8AC83A", "#FFE08A")):
        a = k*1.05
        m.ball((.055*math.cos(a), -.25-.02*(k % 2), .27+.055*math.sin(a)), .045, c, sides=6)
    for k in range(3):
        m.loft([((-.04+.04*k, -.26, .3), .016, .016), ((-.07+.07*k, -.34, .46), .02, .012), ((-.08+.08*k, -.36, .52), 0, 0)], 4, "#E8B02E", "#FFF0A0")
    return m


def ploutos():
    """Demeter's son by Iasion: a boy who carries the wealth of the harvest.
    The comic poets made him blind, so that he rewards without choosing; his eyes are closed."""
    m, P, k = person("god_ploutos", "#E0A070", ("#E8A82E", "#FFF0A0"), ("#F0E0B0", "#FFFFFF"), GOLD, 1.2, 1.1, short=True, style="wild",
                     left=horn_of_plenty, sash="#C8862E", trimglow=True)
    for j in range(7):                                    # a wreath of barley ears
        a = math.pi*2*j/7
        m.loft([(P(.17*math.cos(a), .02+.15*math.sin(a), 1.8), .028*k, .02*k), (P(.21*math.cos(a), .02+.19*math.sin(a), 1.9), 0, 0)], 4, "#E8B02E", "#FFF0A0")
    for sgn in (-1, 1):                                   # closed eyelids over the eyes
        m.ball(P(sgn*.075, -.185, 1.62), (.05*k, .02*k, .034*k), "#E0A070", "#F0B888", sides=7)
        m.box(P(sgn*.075, -.2, 1.6), (.07*k, .01, .008), "#6A3A1E")
    return m


def gods():
    return [demeter(), hephaestus(), artemis(), pan(), poseidon(), persephone(), ares(), unnamed_daughter(), ploutos()]


def folk():
    return [farmer()] + villagers() + [shade()]


def tools():
    return [t() for t in TOOLS]
