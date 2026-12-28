"""The nine regions: terrain, layout, light and camera.

Each function returns a World. Placements refer to models by name, so moving a
house or adding a tree is a one-line change.
"""
import math
import random
from .kit import Model, mix, unit, cross


class World:
    def __init__(self, name, title, height, ground, sky, sun, sun_color, ambient, fog=(45, 190),
                 stars=0.0, sun_disk=0.0, sun_at=None, eye=(0, -24, 2.3), look=(0, 10, 3.2), fov=62, size=66, cell=1.6,
                 bounce="#C8B060", cloud=None, mist=0.0):
        self.name, self.title = name, title
        self.height = height
        self.sky = sky                 # (top, middle, horizon)
        self.sun, self.sun_color, self.ambient = sun, sun_color, ambient
        self.fog, self.stars, self.sun_disk = fog, stars, sun_disk
        self.sun_at = sun_at or sun    # where the visible sun sits; light may come from elsewhere
        self.eye = (eye[0], eye[1], height(eye[0], eye[1]) + eye[2])
        self.look, self.fov = look, fov
        self.bounce = bounce           # color the ground throws back up
        self.lamps = []                # (x, y, z, color, reach, strength)
        self.items = []                # (model, x, y, z, turn, scale)
        self.rng = random.Random(name)
        self.models = [self._terrain(ground, size, cell)]
        self.items.append((self.models[0].name, 0, 0, 0, 0, 1))
        self.cloud = cloud             # (shaded, lit) colors of the painted sky, or None
        self.mist = mist               # how thickly fog pools near the ground
        if sun_disk:
            self._sun(sun_disk)
        self.keep_out = [(eye[0], eye[1], 1.6)]

    def _terrain(self, ground, size, cell):
        m = Model("terrain_" + self.name)
        n = int(2*size/cell)
        jig = random.Random(self.name + "t")
        v = []
        for j in range(n+1):
            for i in range(n+1):
                x, y = -size + i*cell, -size + j*cell
                if 0 < i < n and 0 < j < n:
                    x, y = x + jig.uniform(-.3, .3)*cell, y + jig.uniform(-.3, .3)*cell
                v.append((x, y, self.height(x, y)))
        f = []
        for j in range(n):
            for i in range(n):
                a = j*(n+1) + i
                b, c, d = a+1, a+n+2, a+n+1
                f += [(a, b, c), (a, c, d)] if (i+j) % 2 else [(a, b, d), (b, c, d)]
        m.add(v, f, lambda p: ground(p[0], p[1], p[2]), closed=False, vary=.035)
        return m

    def put(self, name, x, y, turn=0, scale=1.0, dz=0.0, clear=0.0):
        self.items.append((name, x, y, self.height(x, y) + dz, turn, scale))
        if clear:
            self.keep_out.append((x, y, clear))
        return self

    def scatter(self, names, n, area, scale=(.85, 1.2), gap=0.0, where=None, dz=0.0):
        """Random placement inside (x0, x1, y0, y1), away from cleared spots."""
        names = [names] if isinstance(names, str) else names
        done, tries = [], 0
        while len(done) < n and tries < n*30:
            tries += 1
            x, y = self.rng.uniform(*area[:2]), self.rng.uniform(*area[2:])
            if any((x-a)**2 + (y-b)**2 < r*r for a, b, r in self.keep_out):
                continue
            if gap and abs(x - self.eye[0]) < 3.2 and y < 4:   # keep the view open
                continue
            if where and not where(x, y):
                continue
            if gap and any((x-a)**2 + (y-b)**2 < gap*gap for a, b in done):
                continue
            done.append((x, y))
            self.items.append((self.rng.choice(names), x, y, self.height(x, y) + dz,
                               self.rng.uniform(0, 360), self.rng.uniform(*scale)))

    def lamp(self, x, y, z, color, reach=8, strength=1.0):
        self.lamps.append((x, y, self.height(x, y) + z, color, reach, strength))
        return self

    def _sun(self, size):
        """A pale disk with a fine crown of rays, like the one over Demeter's columns."""
        m = Model("sun_" + self.name)
        d = unit(self.sun_at)
        u = unit(cross(d, (0, 0, 1)))
        v = cross(u, d)
        R = 300*math.tan(size)
        at = lambda r, t: tuple(300*d[i] + r*R*(u[i]*math.cos(t) + v[i]*math.sin(t)) for i in range(3))
        n = 48
        for k in range(n):
            t, q = 2*math.pi*k/n, 2*math.pi*(k+1)/n
            m.sheet([at(0, 0), at(1, t), at(1, q)], "#FFFBD4", glow=True)
            m.sheet([at(1.16, t), at(1.2, t), at(1.2, q), at(1.16, q)], "#FFF4AC", glow=True)
        for k in range(32):
            t = 2*math.pi*k/32
            tip = 2.3 if k % 4 == 0 else 1.87 if k % 2 == 0 else 1.55
            m.sheet([at(1.28, t-.022), at(1.28, t+.022), at(tip, t)], "#FFF0A0", glow=True)
        self.models.append(m)
        self.items.append((m.name, 0, 0, 0, 0, 1))

    def motes(self, color, n=130, area=(-14, 14, -19, 14), z=(.4, 5.5), size=.035):
        """Pollen, fireflies, sparks or ash hanging in the air."""
        m = Model("motes_" + self.name)
        for _ in range(n):
            x, y = m.rng.uniform(*area[:2]), m.rng.uniform(*area[2:])
            h, q = self.height(x, y) + m.rng.uniform(*z), size*m.rng.uniform(.5, 1.5)
            m.add([(x, y, h-q*1.5), (x+q, y, h), (x, y+q, h), (x-q, y, h), (x, y-q, h), (x, y, h+q*1.5)],
                  [(0, 2, 1), (0, 3, 2), (0, 4, 3), (0, 1, 4), (5, 1, 2), (5, 2, 3), (5, 3, 4), (5, 4, 1)], color, glow=True)
        self.models.append(m)
        self.items.append((m.name, 0, 0, 0, 0, 1))

    def pool(self, name, points, z, lo, hi):
        """A flat sheet of water inside a rough outline."""
        m = Model("%s_%s" % (name, self.name))
        m.kind = "water"
        for x0, y0, r in points:
            for ring in range(4):
                for k in range(18):
                    v = []
                    for a, b in ((ring, k), (ring+1, k), (ring+1, k+1), (ring, k+1)):
                        t = 2*math.pi*(b % 18)/18
                        q = r*a/4*(1+.13*math.sin(t*3+x0)+.08*math.sin(t*5+y0))
                        v.append((x0+q*math.cos(t), y0+q*math.sin(t), z))
                    m.add(v if ring else v[1:], [(0, 1, 2, 3)] if ring else [(0, 1, 2)], mix(lo, hi, .5+.5*math.sin(k*1.7+ring*2.1)), closed=False, vary=.04)
        self.models.append(m)
        self.items.append((m.name, 0, 0, 0, 0, 1))

    def mountains(self, lo, hi, tall=26, seed=1, sharp=1.0, gap=None, shape="peaks"):
        """Two rings of distant land: peaks, domes, mesas or needles."""
        m = Model("mountains_" + self.name, seed)
        m.kind = "backdrop"
        for ring, (r, k, c) in enumerate(((82, .62, mix(lo, hi, .25)), (112, 1.0, lo))):
            for i in range(24):
                a = 2*math.pi*(i + .5*ring)/24 + m.rng.uniform(-.06, .06)
                if gap and abs(a - math.pi/2 - gap[0]) < gap[1]:
                    continue
                h = tall*k*m.rng.uniform(.55, 1.15)
                w = h*m.rng.uniform(.75, 1.0)/sharp + 5
                x, y = r*math.cos(a), r*math.sin(a)
                j = lambda q: m.rng.uniform(-q, q)
                if shape == "domes":
                    m.ball((x, y, -2), (h*1.7, h*1.5, h*.72), c, hi, sides=12, rough=.05, vary=.05)
                    continue
                if shape == "mesas":
                    t = m.rng.uniform(.62, .8)
                    m.loft([((x, y, -8), w*1.5, w*1.2), ((x, y, h*.3), w*1.05, w*.9), ((x, y, h*.32), w*.9, w*.75), ((x, y, h*t), w*.8, w*.68),
                            ((x, y, h*t+.4), w*.74, w*.62)], 10, c, hi, vary=.08)
                    continue
                if shape == "needles":
                    for q in range(3):
                        a2, b2 = x+j(9), y+j(9)
                        m.loft([((a2, b2, -8), w*.55, w*.5), ((a2+j(2), b2, h*.6), w*.27, w*.24), ((a2+j(3), b2, h*m.rng.uniform(1, 1.5)), 0, 0)], 6, c, hi, vary=.1)
                    continue
                m.loft([((x, y, -8), w*1.25, w*1.1), ((x+j(2), y+j(2), h*.28), w*.86, w*.78), ((x+j(3), y+j(2), h*.58), w*.46, w*.42),
                        ((x+j(3), y, h*.82), w*.2, w*.18), ((x+j(3), y, h), 0, 0)], 9, c, hi, vary=.07)
        self.models.append(m)
        self.items.append((m.name, 0, 0, 0, 0, 1))


def wave(x, y, a=1.0, f=.08):
    return a*(math.sin(x*f+1.3)*math.cos(y*f*.9) + .5*math.sin(x*f*2.1+y*f*1.7))


def bump(x, y, cx, cy, h, r):
    return h*math.exp(-((x-cx)**2+(y-cy)**2)/(r*r))


def lerp(a, b, x):
    x = max(0.0, min(1.0, (x-a)/(b-a)))
    return x*x*(3-2*x)


def onkeion():
    """Gentle farm valley: the road to Demeter's shrine, with Olympus beyond."""
    path = lambda x, y: abs(x + .6 - 2.4*math.sin((y+4)*.13))
    h = lambda x, y: wave(x, y, .3)*lerp(5, 20, path(x, y)) + 3.0*lerp(30, 62, math.hypot(x, y))
    def ground(x, y, z):
        g = mix("#7FA032", "#C8C24C", .5+.5*math.sin(x*.5+y*.33)*math.cos(y*.21))
        return mix("#FFA462", g, lerp(1.3, 2.5, path(x, y)+.3*math.sin(x*3+y*2)))
    w = World("onkeion", "Onkeion: the hamlet", h, ground, ("#4A6AD8", "#F05AA8", "#FFB45A"), (.56, .8, .72), "#FFF2D6", "#A2A8EE", fog=(60, 230),
              sun_disk=.05, sun_at=(.42, .9, .33), eye=(-.9, -21, 1.75), look=(.5, 6, 3.5), fov=62, bounce="#D8A050", cloud=("#F07AA8", "#FFD27A"))
    w.items.append(("olympus", -12, 128, -6, 0, 1.12))
    w.mountains("#7A4AAE", "#E888C8", 22, gap=(.1, .2))
    w.put("shrine_demeter", -.6, 11, 0, 1.12, clear=6)
    w.put("farmhouse", 11.5, 5, -14, 1, clear=6).put("cottage", -10.5, -1.5, 24, 1.1, clear=4.5).put("cottage", 21, 13, -25, clear=4).put("cottage", -20, 13, 40, clear=4)
    w.put("fig_3", -7.4, -10.4, 30, 1.95, clear=3).put("olive_3", 6.2, 5.2, 200, 1.05, clear=2.2).put("apple_3", -7, 7.5, 0, 1.3, clear=2.5)
    w.put("almond_3", 5.6, 15.5, 0, 1.3, clear=2.5).put("pomegranate_3", -14.6, 4.5, 0, 1.4, clear=2)
    w.put("well", -5.6, 2.4, 10, clear=1.8).put("beehive", -12.8, -7.6, 40, clear=1).put("table_with_empty_chair", -5.4, -3.6, 30, clear=2)
    w.put("amphora", -7.0, -4.9, 0, 1.0).put("amphora", -7.7, -5.2, 40, .75).put("signpost", 2.5, -8.2, -10, 1, clear=.8).put("scarecrow", 9.5, -7, 15, 1.1)
    for x in range(4):
        w.put("fence", 4.8+x*3.1, -2.0, 0)
    for i in range(13):
        for j in range(15):
            x, y = 4.0+i*.95, -17.2+j*1.0
            if path(x, y) > 2.6:
                w.put("wheat_3", x+w.rng.uniform(-.2, .2), y+w.rng.uniform(-.2, .2), w.rng.choice((0, 90, 180, 270)), w.rng.uniform(.95, 1.2))
    w.keep_out += [(8.5, -7, 4), (8.5, -12, 4), (6.5, -16, 3)]
    for i in range(46):
        a = math.pi*(-.06+1.12*i/45)
        if abs(a-math.pi/2-.05) > .1 and not .72 < a < 1.12:
            w.put("cypress", 31*math.cos(a)+w.rng.uniform(-2, 2), 25*math.sin(a)+w.rng.uniform(-1, 5), w.rng.uniform(0, 360), w.rng.uniform(.85, 1.3))
    off = lambda x, y: path(x, y) > 2.1
    w.scatter("grass", 440, (-22, 22, -20.5, 20), (.75, 1.3), where=off)
    w.scatter("clover_patch", 60, (-16, 4, -20, 10), where=off)
    w.scatter(["poppy_3", "crocus_3", "iris_3", "hyacinth_3"], 90, (-16, 6, -19.5, 12), (.7, 1.0), where=off)
    w.scatter("pebbles", 26, (-4, 4, -19, 9), (.5, 1.0), where=lambda x, y: path(x, y) < 1.9)
    w.put("farmer", 1.3, -13.6, -14, 1).put("villager_elder", -4.6, -1.6, 150).put("villager_child", -2.6, -8.6, 40)
    w.put("dog", -.3, -13.9, -25).put("chicken", -3.6, -14.6, 40).put("chicken", -4.3, -13.4, 200).put("goose", -2.9, -11.6, 60).put("cat", 2.9, -15.2, -30).put("goat", -10.5, 4.5, 80)
    w.lamp(-.6, 9.5, 2.9, "#FFC24A", 8, 1.2).lamp(9.6, 1.4, 1.7, "#FFB04A", 5, .7).lamp(14, .6, 1.7, "#FFB04A", 5, .7)
    w.motes("#FFF2A0", 110)
    return w


def silverwood():
    """Enclosed old forest: a sunken lane under giants, drowned in moon mist."""
    path = lambda x, y: abs(x - 3.0*math.sin(y*.17))
    h = lambda x, y: 2.3*lerp(1.8, 7, path(x, y)) + wave(x, y, .7, .15)*lerp(4, 10, path(x, y)) + 5*lerp(18, 45, abs(x))
    ground = lambda x, y, z: mix("#B8E8E8", mix("#175A70", "#4FB0A0", .5+.5*math.sin(x*.6+y*.4)), lerp(.9, 2.2, path(x, y)))
    w = World("silverwood", "Silverwood: Artemis", h, ground, ("#0E1450", "#2A4AA8", "#7AD0E0"), (-.45, .6, .85), "#E4F8FF", "#7C94E0", fog=(12, 62), stars=1, mist=.75,
              eye=(.8, -22, 1.8), look=(-.2, 4, 4.6), fov=64, bounce="#3A9AA8")
    w.put("moon_altar", 1.6, 13, 0, 1.6, clear=6)
    w.put("god_artemis", 1.5, -1.5, -4, 1.2, clear=2).put("ceryneian_hind", -2.6, -4.5, 35, 1.2, clear=2.2).put("moon_hare", -.9, -15.2, 15, 1.25, clear=1).put("moon_hare", 1.5, -9.6, -30, 1.1, clear=1)
    w.put("hunter_turned_tree", 7.5, -5.5, -25, 1.5, clear=2.5).put("hunter_turned_tree", -8.2, 3, 30, 1.4, clear=2.5)
    w.put("fallen_log", -6.4, -9.5, 62, 1.1, -.35, clear=2.8).put("fallen_log", 8.5, 5, -60, 1.3, clear=3)
    for x, y, q in ((-5.8, -16.5, 1.7), (6.4, -14.6, 1.9), (-7.4, -6.5, 1.6), (6.2, .8, 1.7), (-6, 8.5, 1.9)):
        w.put("silver_tree_%d" % w.rng.choice((1, 2, 3)), x, y, w.rng.uniform(0, 360), q, -.2, clear=2.2)
    w.scatter(["silver_tree_1", "silver_tree_2", "silver_tree_3"], 85, (-34, 34, -16, 40), (1.1, 1.9), 3.6, lambda x, y: path(x, y) > 7)
    w.scatter("fern", 150, (-15, 15, -21, 20), (.8, 1.8), 1.0, lambda x, y: path(x, y) > 2.6)
    w.scatter("grass_silver", 200, (-14, 14, -21, 18), (.8, 1.4), where=lambda x, y: path(x, y) > 1.8)
    w.scatter("boulder_silver", 18, (-16, 16, -9, 22), (.5, 1.0), 3, lambda x, y: path(x, y) > 3.6)
    w.scatter(["moonflower_3", "sage_3", "mint_3"], 60, (-11, 11, -20, 14), (1, 1.5), where=lambda x, y: path(x, y) > 1.9)
    w.scatter("pebbles", 26, (-6, 6, -20, 12), (.7, 1.3), where=lambda x, y: path(x, y) < 2.4)
    w.lamp(1.6, 11.5, 5, "#B8ECFF", 19, 1.2).lamp(-2.4, -5.5, 2.6, "#FFC83D", 6, .8)
    w.motes("#C8FFF0", 170, z=(.3, 7), size=.04)
    return w


def black_crag():
    """A volcanic canyon climbing in steps to the forge."""
    flow = lambda x, y: abs(x + 5.4 - 1.6*math.sin(y*.2))
    def h(x, y):
        climb = 1.5*sum(lerp(0, 1.3, y-q) for q in (-9, -2, 5))
        wall = 13*lerp(11.5, 17, abs(x-.5)) + 6*lerp(20, 40, abs(x))
        return climb*lerp(1.6, 2.6, flow(x, y)) + climb*(1-lerp(1.6, 2.6, flow(x, y)))*.9 - .6*(1-lerp(1.1, 2.0, flow(x, y))) + wall + wave(x, y, .16, .5) + 10*lerp(24, 40, y)
    def ground(x, y, z):
        f = flow(x, y)
        if f < 1.4 and y < 22:
            return mix("#FFE88A", "#FF5A1E", f/1.4)
        band = mix("#5A2E4A", "#2E1830", .5+.5*math.sin(z*1.7+x*.1))
        return mix("#9A3424", band, lerp(1.4, 3.6, f))
    w = World("black_crag", "Black Crag: Hephaestus", h, ground, ("#120820", "#5A1636", "#FF6A2E"), (.6, -.55, .75), "#FFD0A8", "#A878B8", fog=(35, 130),
              eye=(1.8, -21.5, 2.0), look=(.4, 6, 7.2), fov=66, bounce="#FF6A2E", cloud=("#3A0F2A", "#FF7A3A"))
    w.mountains("#1E0C26", "#7A2A38", 42, shape="needles")
    w.put("great_forge", 3.4, 13.5, -4, 1.3, clear=7.5)
    w.put("lava_fall", -5.6, 20, 0, 1.35, -.6, clear=4)
    w.put("god_hephaestus", 2.6, -5.2, -8, 1.25, clear=1.6).put("anvil", 4.8, -6.2, 20, 1.3, clear=1.2).put("bronze_bull", 7.8, -1.2, -38, 1.25, clear=2.5)
    w.put("villager_smith", 6.4, 6.4, 30, clear=1).put("demeters_black_cloak", -1.2, 1.2, 14, 1.25, clear=1.6)
    w.put("ember_salamander", -1.6, -15.6, 40, 1.6, clear=1.4).put("ember_salamander", 4.6, -13.4, -50, 1.2, clear=1.2)
    for x, y, k, q in ((-10.8, -13, 1, 1.0), (10.8, -14, 3, 1.0), (-11, -5, 3, 1.1), (11.6, -6, 1, 1.2), (-11.5, 5, 1, 1.4), (12, 4, 3, 1.4), (-1.5, 7, 2, .7), (10, 11, 2, 1.3)):
        w.put("basalt_%d" % k, x, y, w.rng.uniform(0, 60), q, clear=2.6)
    w.scatter(["basalt_1", "basalt_2", "basalt_3"], 26, (-26, 26, -16, 34), (1.2, 2.2), 4, lambda x, y: abs(x-.5) > 14)
    w.scatter("ore_crystals", 26, (-10, 11, -19, 14), (.5, 1.3), 2.2, lambda x, y: flow(x, y) > 2.8)
    w.scatter("ember_tree", 9, (-11, 11, -15, 18), (.8, 1.25), 4, lambda x, y: flow(x, y) > 3.4 and abs(x) > 6)
    w.scatter("grass_red", 60, (-10, 11, -20, 14), (.6, 1.1), where=lambda x, y: flow(x, y) > 2.6)
    w.scatter("pebbles_ember", 36, (-9, 10, -20, 14), (.9, 2.0), where=lambda x, y: flow(x, y) > 2.2)
    for y in range(-19, 20, 5):
        w.lamp(-5.4+1.6*math.sin(y*.2), y, 1.5, "#FF6A1E", 9.5, .95)
    w.lamp(1.4, -8.4, 2.6, "#FFB070", 7, .55).lamp(2.9, 6.2, 3, "#FF8A2E", 12, 1.0).lamp(4.8, -6.4, 2, "#FFA03E", 5, .8).lamp(-5.6, 16, 6, "#FF7A2E", 14, 1.0)
    w.motes("#FF9A3E", 170, z=(.3, 9), size=.04)
    return w


def ladon_waters():
    """Broad river under white cliffs and waterfalls."""
    river = lambda x, y: abs(x - 4*math.sin(y*.09) - 1)
    h = lambda x, y: -1.4 + 2.0*lerp(7, 11.5, river(x, y)) + wave(x, y, .5)*lerp(10, 20, river(x, y)) + 4*lerp(24, 50, abs(x)) - 1.2*lerp(26, 34, y)*(1-lerp(18, 30, abs(x)))
    ground = lambda x, y, z: mix(mix("#0F7A90", "#FFE2A0", lerp(-1.3, .05, z)), mix("#3F9A4A", "#A8D050", .5+.5*math.sin(x*.4+y*.3)), lerp(.3, .75, z))
    w = World("ladon_waters", "Ladon Waters: Poseidon", h, ground, ("#1660C8", "#58C0F0", "#E8F4E0"), (-.75, -.5, .8), "#FFF8E0", "#8CA8EC", fog=(70, 260), sun_disk=0,
              eye=(-3.4, -22, 2.6), look=(1.5, 6, 3.6), bounce="#6AE0D8", cloud=("#B8D8F8", "#FFFFFF"))
    m = Model("river_ladon")
    m.kind = "water"
    rows, cols = 90, 24
    v = [(1+4*math.sin((-50+1.1*j)*.09)+(-13+1.1*i), -50+1.1*j, .05*math.sin(i*1.9+j*2.3)) for j in range(rows+1) for i in range(cols+1)]
    m.add(v, [t for j in range(rows) for i in range(cols) for a in [j*(cols+1)+i] for t in ((a, a+1, a+cols+2), (a, a+cols+2, a+cols+1))],
          lambda p: mix("#0A8AB8", "#5CF0DC", .5+.5*math.sin(p[0]*.8+p[1]*1.1)), closed=False, vary=.09)
    w.models.append(m)
    w.items.append((m.name, 0, 0, 0, 0, 1))
    w.items.append(("waterfall_cliff", 2, 38, 0, 0, 1.0))
    w.mountains("#4A72C8", "#D8D0F8", 34, gap=(0, .1))
    w.items += [("stone_bridge", 1.5, 20, -.2, 4, 2.3), ("hippocampus", -1.8, -12.5, -.15, 48, 1.3), ("hippocampus", 6.2, .5, -.35, -55, 1.3), ("river_boat", -3.6, -2.5, -.1, 30, 1.15)]
    w.items += [("god_poseidon", 3.6, -7, -.3, -20, 1.4), ("trident_monument", -1.6, 10, -.8, 0, 1.25)]
    w.put("unfinished_pool", -14.6, 1, 20, 1.1, clear=5).put("villager_child", -9.4, -13.2, 50, clear=1)
    for _ in range(26):
        y = w.rng.uniform(-20, 18)
        w.items.append(("water_lily", 1+4*math.sin(y*.09)+w.rng.choice((-1, 1))*w.rng.uniform(4.5, 7.4), y, .06, w.rng.uniform(0, 360), w.rng.uniform(.9, 1.6)))
    w.scatter("reeds", 90, (-16, 18, -21, 26), (.8, 1.2), where=lambda x, y: 7.6 < river(x, y) < 9.2)
    w.scatter("willow", 11, (-22, 24, -13, 28), (.95, 1.4), 6.5, lambda x, y: 11 < river(x, y) < 14)
    w.scatter(["date_palm", "date_palm", "pear_3"], 18, (-30, 32, -10, 30), (1.0, 1.4), 5, lambda x, y: river(x, y) > 14.5)
    w.scatter("grass", 260, (-24, 26, -21, 24), (.9, 1.5), where=lambda x, y: river(x, y) > 10.2)
    w.scatter(["iris_3", "poppy_3"], 50, (-20, 22, -20, 14), where=lambda x, y: 10 < river(x, y) < 15)
    w.scatter("boulder", 20, (-18, 20, -18, 26), (.5, 1.2), 3, lambda x, y: 8 < river(x, y) < 11.5)
    w.motes("#FFFFFF", 90, z=(.1, 3), size=.03)
    return w


def singing_hills():
    """Open downland seen from a height: big terraced domes and wide sky."""
    path = lambda x, y: abs(x - 1 - 6*math.sin((y+18)*.1))
    def h(x, y):
        z = bump(x, y, 0, -25, 6.5, 11) + bump(x, y, 2, 20, 9, 15) + bump(x, y, -24, 6, 11, 14) + bump(x, y, 26, 2, 10, 13) + bump(x, y, -14, 40, 13, 16) + bump(x, y, 24, 38, 14, 17)
        z += wave(x, y, .7, .11)
        step = math.floor(z/1.25)*1.25 + 1.25*lerp(.62, 1, (z/1.25) % 1)      # sheep-worn terraces
        return z*.35 + step*.65
    def ground(x, y, z):
        g = mix("#4FA83E", "#F0DC4E", .5+.5*math.sin(z*1.4+x*.07))
        return mix("#FFD08A", g, lerp(.8, 2.0, path(x, y)))
    w = World("singing_hills", "Singing Hills: Pan", h, ground, ("#3A7AE8", "#7AB8F8", "#FFE8B0"), (.85, -.3, .62), "#FFF6D0", "#8CA4EC", fog=(80, 280), cell=1.5,
              eye=(1, -23.5, 2.2), look=(1.2, 8, 3.4), fov=64, bounce="#D8D05A", cloud=("#C8D8FA", "#FFFFFF"))
    w.mountains("#5AA04A", "#E8E078", 26, shape="domes")
    w.put("pans_stone_pipes", 2, 20, 0, 1.15, -.2, clear=6)
    w.put("singing_stone_1", -7, -4, 25, 1.4, -.3, clear=2.5).put("singing_stone_2", 10.5, -6, -30, 1.4, -.3, clear=2.2).put("singing_stone_3", -14, 10, 35, 1.5, -.3, clear=3).put("singing_stone_1", 16, 10, -30, 1.5, -.3, clear=3)
    w.put("god_pan", 3.6, -13.6, -14, 1.25, clear=1.4).put("villager_shepherd", -4.4, -11, 30, clear=1.2).put("golden_ram", -1.6, -15.2, 40, 1.3, clear=1.6)
    w.put("wind_chimes", 6.6, -14.2, -25, 1.0, clear=1.2).put("wind_chimes", -9.5, -12, 30, 1.1, clear=1.2)
    for x, y, t in ((-6.5, -9, 60), (-3.6, -5.6, 20), (1.2, -7.5, 110), (7.8, -10, -50), (5.5, -1, 200), (0, 1, 150), (-4.4, 5, 80), (9, 5, 40), (-9, 2, 10), (5, 9, 120), (-2, 11, 30)):
        w.put("sheep", x, y, t, 1.15, clear=.9)
    w.put("goat", 11.5, -.5, -40, 1.1, clear=1).put("cottage", -20, -2, 60, clear=4.5)
    w.scatter("stone_pine", 20, (-36, 38, -6, 48), (1.0, 1.6), 7, lambda x, y: path(x, y) > 5)
    w.scatter(["grass_gold", "grass"], 380, (-22, 24, -21.5, 22), (.8, 1.4), where=lambda x, y: path(x, y) > 1.5)
    w.scatter(["thyme_3", "oregano_3", "poppy_3", "clover_patch"], 130, (-18, 20, -21, 18), (.9, 1.4), where=lambda x, y: path(x, y) > 1.5)
    w.motes("#FFFFE0", 100, area=(-12, 14, -20, 4))
    return w


def asphodel_vale():
    """Dead-flat, silent plain: a white avenue between mirror pools."""
    pools = [(-8.2, -12, 3.8), (8.4, -11, 4.0), (-9.5, 1, 4.2), (9.5, 4, 3.6), (-17, -8, 4), (18, -3, 4.5), (-18, 9, 5), (19, 13, 5)]
    inside = lambda x, y: min((math.hypot(x-a, y-b)/r for a, b, r in pools))
    h = lambda x, y: -.5*(1-lerp(.85, 1.25, inside(x, y))) + .05*math.sin(x*.7+y*.5)*lerp(2, 5, abs(x))
    ground = lambda x, y, z: mix("#F4E6F0", mix("#6A6AA8", "#B8A8D0", .5+.5*math.sin(x*.4+y*.3)), lerp(1.7, 2.3, abs(x)))
    w = World("asphodel_vale", "Asphodel Vale: Persephone", h, ground, ("#8A8AC8", "#D8B8DC", "#FFE8E4"), (-.5, .7, .75), "#FFF0EC", "#B0ACE8", fog=(16, 78), sun_disk=.036, sun_at=(-.3, .9, .3), mist=.6,
              eye=(.3, -22, 1.75), look=(0, 6, 3.4), fov=60, bounce="#D0C0F0")
    w.pool("mirror", [(a, b, r*1.05) for a, b, r in pools], -.1, "#8A8ACC", "#D8C8F0")
    w.put("persephones_gate", 0, 15, 0, 1.6, clear=6)
    w.put("god_persephone", 1.0, -1.5, -6, 1.2, clear=1.6)
    for y in range(-17, 13, 5):           # everything here keeps its rows
        for s in (-1, 1):
            if y % 10 == 3:
                w.put("white_poplar", s*5.0, y+1.5, w.rng.uniform(0, 360), .85, clear=1)
            w.put("memory_stele", s*2.9, y-1, s*-14, .95, clear=.8)
    for y in range(-14, 40, 6):
        for x in (-22, -14.5, 14.5, 22, 30, -30):
            if inside(x, y) > 1.3:
                w.put("white_poplar", x, y, 0, 1.15)
    for x, y, t in ((-1.2, -8, 20), (-6.2, -5.5, -20), (6.4, -2.6, 200), (-6, 5, 60), (6.4, 9, 160), (12.4, -10.5, 100)):
        w.put("shade", x, y, t, 1.1, .12, clear=.9)
    for x, y, z, t in ((-2.2, -13.6, 1.3, 25), (1.9, -11, 2.2, -30), (-2.4, -3, 2.9, 60), (2.6, 3, 3.2, 10)):
        w.put("underworld_moth", x, y, t, 1.5, z)
    dry = lambda x, y: abs(x) > 2.4 and inside(x, y) > 1.12
    w.scatter("asphodel", 330, (-20, 20, -21, 22), (.8, 1.3), where=dry)
    w.scatter("grass_pale", 160, (-20, 20, -21, 22), (.7, 1.1), where=dry)
    w.scatter("pebbles_pale", 24, (-2.6, 2.6, -20, 12), (.4, .8))
    w.lamp(0, 13, 4.5, "#B08AFF", 14, 1.2)
    w.motes("#FFFFFF", 150, z=(.2, 5))
    return w


def sunless_garden():
    """Under the earth: a cavern lit only by what grows there."""
    path = lambda x, y: abs(x - 2.4*math.sin(y*.16))
    pools = [(-6.5, -7.5, 3.2), (-10, 5, 4)]
    wet = lambda x, y: min(math.hypot(x-a, y-b)/r for a, b, r in pools)
    h = lambda x, y: (1.2*lerp(2.5, 8, path(x, y)) + wave(x, y, .7, .16)*lerp(3, 9, path(x, y)))*lerp(1.1, 1.7, wet(x, y)) - .6*(1-lerp(.8, 1.2, wet(x, y))) + 9*lerp(24, 46, math.hypot(x, y))
    ground = lambda x, y, z: mix("#58D8D8", mix("#1A1A5C", "#3A4AA0", .5+.5*math.sin(x*.5+y*.4)), lerp(.4, 1.7, path(x, y)))
    w = World("sunless_garden", "Sunless Garden: the unnamed daughter", h, ground, ("#080418", "#100A30", "#1E1A58"), (.12, .3, 1), "#A8C4FF", "#6468CC", fog=(22, 85),
              eye=(.4, -20.5, 1.8), look=(0, 5, 5.0), fov=66, bounce="#3ACAD0")
    w.items.append(("cavern", 0, 0, 0, 0, 1))
    w.pool("glowpool", [(a, b, r*1.06) for a, b, r in pools], -.12, "#0FA8C0", "#7AFFE8")
    w.put("veiled_throne", 0, 11, 0, 1.45, clear=4.5)
    w.put("god_unnamed_daughter", .8, 0, -5, 1.25, clear=1.5).put("arion_descendant", -3.2, -2, -28, 1.15, clear=2).put("two_headed_hound", 4.4, -5.5, -28, 1.2, clear=2.4)
    w.put("golden_apple_3", -11.4, -2.4, 0, 1.4, clear=2.6).put("golden_apple_3", 8.6, 2, 40, 1.5, clear=2.6)
    for i in range(6):
        for j in range(4):
            w.put("ambrosial_wheat_3", 5.2+i*1.0, -10.2-j*1.0, 90*((i+j) % 4), 1.05)
    w.keep_out.append((7.8, -11.7, 3.6))
    for x, y, z, t in ((-4.6, -11.5, 2.0, 25), (3, -8, 3.2, -20), (-8.5, -8, 3.2, 50)):
        w.put("underworld_moth", x, y, t, 1.5, z)
    for x, y, q in ((-6.2, -14.4, 3.4), (8, -7, 4.2), (-8, .8, 4.4), (6.4, 6.6, 5), (-13, -10, 5), (14, -2, 6), (-14, 10, 6.5), (12, 13, 6)):
        w.put("glow_mushrooms", x, y, w.rng.uniform(0, 360), q, clear=1.8)        # mushrooms the size of trees
    w.scatter("glow_tree", 16, (-28, 28, -8, 34), (1.0, 1.6), 6, lambda x, y: path(x, y) > 9 and wet(x, y) > 1.5)
    w.scatter("glow_mushrooms", 70, (-16, 16, -19, 20), (.4, 1.3), 1.3, lambda x, y: path(x, y) > 1.9 and wet(x, y) > 1.15)
    w.scatter("moonflower_3", 100, (-14, 14, -19.5, 14), (1, 1.6), where=lambda x, y: path(x, y) > 1.4 and wet(x, y) > 1.15)
    w.scatter("night_crystals", 34, (-22, 22, -17, 24), (.7, 2.4), 2.5, lambda x, y: path(x, y) > 3.6 and wet(x, y) > 1.2)
    w.scatter("grass_night", 260, (-18, 18, -20, 20), (.8, 1.4), where=lambda x, y: path(x, y) > 1.4 and wet(x, y) > 1.15)
    for i in range(12):
        a = i*2.4
        w.lamp(1.5+(3.5+1.2*i)*math.cos(a), -7+(3+1.3*i)*math.sin(a), 2.4, ("#48E8E0", "#FF6AC8", "#FFD968")[i % 3], 8.5, .85)
    w.lamp(-11.4, -2.4, 2.8, "#FFC83D", 9, 1.2).lamp(8.6, 2, 3, "#FFC83D", 9, 1.2).lamp(0, 9.4, 4.4, "#8AE8FF", 12, 1.3).lamp(.8, -1.4, 2.1, "#FFE09A", 5, 1.0).lamp(-6.5, -7.5, 1.4, "#3AF0E0", 7, .9)
    w.motes("#8AFFE8", 220, z=(.3, 8), size=.04)
    return w


def red_fallow():
    """Badlands: mesas, craters and trenches under a swollen sun."""
    path = lambda x, y: abs(x + 1.6*math.sin(y*.16))
    craters = [(-8, -9, 2.8), (9, -11, 2.4), (-11, 5, 3.6), (12.5, 3, 3.2), (3.4, 2.4, 1.9)]
    def h(x, y):
        z = wave(x, y, .3, .2)*lerp(2, 6, path(x, y))
        for a, b, r in craters:
            d = math.hypot(x-a, y-b)/r
            z += .5*math.exp(-((d-1.05)/.22)**2) - 1.1*(1-lerp(.35, 1, d))
        trench = abs(y - 7.4 - 1.4*math.sin(x*.45))
        return z - 1.3*(1-lerp(.7, 1.3, trench))*lerp(2.2, 3.4, path(x, y)) + 3*lerp(26, 50, math.hypot(x, y))
    def ground(x, y, z):
        crack = min(abs(math.sin(x*.9+math.sin(y*.7)*1.6)), abs(math.sin(y*.8+math.sin(x*.6)*1.8)))
        g = mix("#4A1428", mix("#A8382E", "#E8703A", .5+.5*math.sin(x*.24+y*.31)), lerp(.02, .2, crack))
        return mix("#FFB468", g, lerp(1.0, 2.0, path(x, y)))
    w = World("red_fallow", "Red Fallow: Ares", h, ground, ("#4A1640", "#C82E3A", "#FFAE4A"), (.5, .72, .78), "#FFE6BC", "#C080B0", fog=(45, 190), sun_disk=.1, sun_at=(.2, .95, .2),
              eye=(-.4, -22.5, 1.8), look=(.8, 6, 3.9), fov=62, bounce="#F0703A", cloud=("#7A1F3A", "#FF9A4A"), cell=1.2)
    w.mountains("#5A1838", "#E8604A", 24, shape="mesas")
    for x, y, k, q in ((-19, 14, 1, 1.1), (21, 18, 3, 1.0), (-26, -2, 2, 1.3), (27, 0, 1, 1.0), (-9, 33, 3, 1.1), (13, 36, 2, 1.4)):
        w.put("mesa_%d" % k, x, y, w.rng.uniform(0, 360), q, clear=9)
    w.put("fallen_colossus", -6.5, 11.5, 24, 1.6, clear=6)
    w.put("god_ares", -3.0, -4, 16, 1.25, clear=1.6).put("two_headed_hound", -5.4, -3.2, 28, 1.2, clear=1.6).put("griffin", 6.8, -5, -35, 1.25, clear=2.8)
    w.put("farmer", 2.2, -13.4, 25, clear=1).put("poppy_3", -1.6, -15.5, 0, 1.2).put("watering_can", 1.4, -14.2, 60, 1.2)
    for i in range(3):
        for j in range(3):
            w.put("wheat_1", 2.6+i*1.1, -17+j*1.1, 0, 1.1)       # the first planting
    w.keep_out.append((3.8, -16, 2.6))
    w.scatter("war_wreck", 9, (-18, 18, -13, 20), (.9, 1.3), 6, lambda x, y: path(x, y) > 5)
    w.scatter("war_banner", 12, (-16, 18, -10, 24), (.9, 1.3), 5, lambda x, y: path(x, y) > 3.4)
    w.scatter("spear", 60, (-20, 20, -18, 24), (1.0, 1.4), 1.5, lambda x, y: path(x, y) > 2.4, .8)
    w.scatter("dead_tree", 12, (-24, 24, -8, 28), (1, 1.5), 7, lambda x, y: path(x, y) > 6)
    w.scatter("boulder_red", 26, (-20, 20, -17, 24), (.4, 1.2), 3.4, lambda x, y: path(x, y) > 3)
    w.scatter("grass_red", 90, (-18, 18, -21, 20), (.6, 1.0), where=lambda x, y: path(x, y) > 1.8)
    w.scatter("pebbles_red", 50, (-14, 14, -21, 14), (.8, 1.9))
    w.motes("#FFC86A", 130, z=(.2, 7), size=.03)
    return w


def thelpusa():
    """Dense canal city at blue hour, strung with lanterns."""
    h = lambda x, y: -1.6*(1-lerp(2.9, 3.0, abs(x-6.5))) + 2*lerp(40, 62, math.hypot(x, y))
    def ground(x, y, z):
        t = (math.floor(x/1.6)+math.floor(y/1.6)) % 2
        c = mix("#8468C0" if t else "#B090D8", "#FFD0D8", .12)
        return mix(c, "#FFC87A", 1-lerp(.0, .25, abs(abs(x+2.6)-4.4)))
    w = World("thelpusa", "Thelpusa: the city", h, ground, ("#140E50", "#7A2A9E", "#FF8A7A"), (-.62, .45, .62), "#FFD8D0", "#8A78DC", fog=(50, 190), stars=.6, cell=.8, size=50,
              eye=(-1.6, -24, 1.9), look=(-.4, 6, 6.2), fov=66, bounce="#F0A0C8", cloud=("#5A2090", "#FF8AA8"))
    m = Model("canal")
    m.kind = "water"
    v = [(3.6+.58*i, -50+1.2*j, -.45+.04*math.sin(i*2.1+j*1.7)) for j in range(85) for i in range(11)]
    m.add(v, [t for j in range(84) for i in range(10) for a in [j*11+i] for t in ((a, a+1, a+12), (a, a+12, a+11))],
          lambda p: mix("#1F3AB0", "#E86AC0", .5+.5*math.sin(p[0]*1.3+p[1]*.7)), closed=False, vary=.1)
    w.models.append(m)
    w.items.append((m.name, 0, 0, 0, 0, 1))
    m = Model("canal_curb")
    for x in (3.45, 9.55):
        m.box((x, 0, -.6), (.35, 100, .85), "#C8A8E0", "#FFF0E8")
        m.box((x, 0, .25), (.12, 100, .05), "#22E0E6", glow=True)
    w.models.append(m)
    w.items.append((m.name, 0, 0, 0, 0, 1))
    w.mountains("#3A2088", "#C85AA8", 24)
    w.items += [("great_arch", -2.6, 9, 0, 0, .92), ("canal_tram", 6.5, -7, -.35, 0, 1.0), ("canal_tram", 6.5, 18, -.35, 0, 1.0), ("river_boat", 6.6, -16.6, -.55, 15, 1.0)]
    w.put("temple", -2.6, 31, 0, 1.45)
    for i, y in enumerate((-19.6, -13, -6.4, .4, 15, 22)):
        w.put("townhouse_%d" % ((2, 1, 3, 2, 1, 2)[i]), -12.6, y, 90, 1.12)
    for i, y in enumerate((-17, -10, -3, 4, 11, 18, 25)):
        w.put("townhouse_%d" % ((3, 2, 1, 3, 2, 1, 3)[i]), 15.2, y, -90, 1.12)
    for x in (-22, 25):
        for y in range(-10, 40, 8):
            w.put("townhouse_%d" % w.rng.choice((1, 2)), x, y, 90 if x < 0 else -90, 1.5)
    for y in range(-11, 30, 6):
        w.items.append(("lantern_string", -2.7, y, 0, 0, 1.0))
        w.lamp(-2.7, y, 5.2, ("#FFC07A", "#FF8AC0", "#7AE8F0")[(y+17)//6 % 3], 10, .75)
    for y in range(-17, 26, 7):
        w.put("street_lamp", 2.7, y, 0)
        w.lamp(2.7, y, 3.6, "#FFC890", 8, .7).lamp(9, y, 2.2, "#3AE8F0", 7, .5)
    w.put("market_stall", -6.6, -12.4, 60, 1.05).put("market_stall", -6.8, -5.4, 75, 1.05).put("market_stall", -6.8, 1.6, 80, 1.05)
    for x, y, t, n in ((-3.8, -12.2, -40, "villager_merchant"), (-1.4, -6.5, 20, "villager_elder"), (.8, -9.5, 100, "villager_shepherd"), (-4.8, -3.4, 40, "farmer"), (-.6, 1.5, 0, "villager_smith"), (-2.6, -15.6, 150, "villager_child")):
        w.put(n, x, y, t)
    w.put("winged_horse", .8, -14.4, -35, 1.0).put("cat", -5.0, -17, 30, 1.2).put("griffin", 6, 8, 20, 1.3, 14)
    for x, y in ((-5.6, 4), (.8, 4), (-6.8, 20), (1.8, 20)):
        w.put("cypress", x, y, 0, .62)
    for x, y in ((11.2, -12.5), (11.2, 1), (11.2, 14), (-8.6, 7)):
        w.put("date_palm", x, y, w.rng.uniform(0, 360), .95)
    w.put("amphora", -8.6, -9, 0, 1.2).put("amphora", -8.7, -1.5, 0, 1.2)
    w.motes("#FFD8A0", 90, z=(1, 9))
    return w


ALL = [onkeion, silverwood, black_crag, ladon_waters, singing_hills, asphodel_vale, sunless_garden, red_fallow, thelpusa]

# The place a visitor walks toward in each region.
LANDMARKS = {"onkeion": "shrine_demeter", "silverwood": "moon_altar", "black_crag": "great_forge", "ladon_waters": "stone_bridge",
             "singing_hills": "pans_stone_pipes", "asphodel_vale": "persephones_gate", "sunless_garden": "veiled_throne",
             "red_fallow": "fallen_colossus", "thelpusa": "great_arch"}


def settings(w):
    """Everything about a World that its .glb leaves out, for the game to read.

    Positions and directions are converted to the game's axes, Y up, like the .glb.
    """
    up = lambda p: [round(p[0], 4), round(p[2], 4), round(-p[1], 4)]
    mark = next(i for i in w.items if i[0] == LANDMARKS[w.name])
    return {
        "name": w.name, "title": w.title, "axes": "x east, y up, z south, in meters",
        "eye": up(w.eye), "look": up(w.look), "fov_degrees": w.fov,
        "half_width": max(abs(c) for v in w.models[0].verts for c in v[:2]),
        "landmark": {"model": mark[0], "at": up(mark[1:4])},
        "sky": {"top": w.sky[0], "middle": w.sky[1], "horizon": w.sky[2], "stars": w.stars,
                "cloud": {"shaded": w.cloud[0], "lit": w.cloud[1]} if w.cloud else None},
        "sun": {"direction": up(unit(w.sun)), "seen_at": up(unit(w.sun_at)), "disk_radians": w.sun_disk, "color": w.sun_color},
        "ambient": w.ambient, "bounce": w.bounce,
        "fog": {"start": w.fog[0], "end": w.fog[1], "mist": w.mist},
        "lamps": [{"at": up((x, y, z)), "color": c, "reach": reach, "strength": strength} for x, y, z, c, reach, strength in w.lamps],
    }


_library = {}


def library():
    """Every reusable model, softly shaded and grouped as it is saved on disk."""
    if not _library:
        from . import flora, fauna, people, places
        _library.update({"crops": flora.crops(), "wild_plants": flora.wild(), "farm_animals": fauna.farm(), "mythical_creatures": fauna.myth(),
                         "gods": people.gods(), "villagers": people.folk(), "tools": people.tools(), "equipment": people.equipment(), "buildings_and_props": places.places()})
        for models in _library.values():
            for m in models:
                if m.kind != "backdrop":
                    m.bake()
    return _library
