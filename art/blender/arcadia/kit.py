"""Shapes and colors shared by every model.

Units are meters, Z is up, and creatures face -Y (Blender's front view).
Colors are sRGB hex strings. Any shape can fade from `color` at its base to
`top` at its highest point, which gives the painted look.
"""
import math
import random


def rgb(c):
    if isinstance(c, str):
        return tuple(int(c[i:i+2], 16) / 255 for i in (1, 3, 5))
    return tuple(c)


def mix(a, b, t):
    a, b, t = rgb(a), rgb(b), max(0.0, min(1.0, t))
    return tuple(a[i] + (b[i] - a[i]) * t for i in range(3))


def sub(a, b): return (a[0]-b[0], a[1]-b[1], a[2]-b[2])
def plus(a, b): return (a[0]+b[0], a[1]+b[1], a[2]+b[2])
def scaled(a, k): return (a[0]*k, a[1]*k, a[2]*k)
def dot(a, b): return a[0]*b[0] + a[1]*b[1] + a[2]*b[2]
def cross(a, b):
    return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
def unit(a):
    n = math.sqrt(dot(a, a)) or 1.0
    return (a[0]/n, a[1]/n, a[2]/n)


class Model:
    def __init__(self, name, seed=1):
        self.name = name
        self.verts, self.faces = [], []
        self.colors = []  # per face: one rgb per corner
        self.kind = None  # "water" or "backdrop" for special materials
        self.thin = []    # per face: True for leaves and cloth, which are shaded lightly
        self.glow = []    # per face: hex string if it emits light, else None
        self.rng = random.Random("%s/%s" % (name, seed))

    # -- core -------------------------------------------------------------
    def add(self, verts, faces, color, top=None, glow=False, vary=0.05, closed=True,
            patchy=False):
        """Add a shape. Closed shapes are turned so faces point outward.

        `color` may be a function of position; `patchy` samples it once per
        face, which gives crisp markings instead of a blend.
        """
        base = len(self.verts)
        if closed:
            vol = 0.0
            for f in faces:
                for i in range(1, len(f) - 1):
                    vol += dot(verts[f[0]], cross(verts[f[i]], verts[f[i+1]]))
            if vol < 0:
                faces = [tuple(reversed(f)) for f in faces]
        lo = min(v[2] for v in verts)
        span = (max(v[2] for v in verts) - lo) or 1.0
        for f in faces:
            k = 1 + self.rng.uniform(-vary, vary)
            cols = []
            mid = tuple(sum(verts[i][j] for i in f) / len(f) for j in range(3))
            for i in f:
                c = color(mid if patchy else verts[i]) if callable(color) else color
                c = mix(c, top, (verts[i][2] - lo) / span) if top else rgb(c)
                cols.append(c if glow else tuple(min(1.0, x * k) for x in c))
            self.faces.append(tuple(base + i for i in f))
            self.colors.append(cols)
            self.glow.append(color if glow else None)
            self.thin.append(not closed)
        self.verts.extend(tuple(v) for v in verts)

    def put(self, other, at=(0, 0, 0), turn=0, scale=1.0, mirror=False):
        """Merge a copy of another model into this one."""
        base, a = len(self.verts), math.radians(turn)
        c, s = math.cos(a), math.sin(a)
        for x, y, z in other.verts:
            x, y, z = (-x if mirror else x) * scale, y * scale, z * scale
            self.verts.append((x*c - y*s + at[0], x*s + y*c + at[1], z + at[2]))
        for f, cols, g, th in zip(other.faces, other.colors, other.glow, other.thin):
            self.thin.append(th)
            f = [base + i for i in f]
            self.faces.append(tuple(reversed(f)) if mirror else tuple(f))
            self.colors.append(list(reversed(cols)) if mirror else cols)
            self.glow.append(g)
        return self

    # -- solids -----------------------------------------------------------
    def box(self, at, size, color, top=None, turn=0, **kw):
        """Box standing on `at` (center of its base)."""
        a = math.radians(turn)
        v = []
        for sz in (0, 1):
            for sx, sy in ((-.5, -.5), (.5, -.5), (.5, .5), (-.5, .5)):
                x, y = sx * size[0], sy * size[1]
                v.append((at[0] + x*math.cos(a) - y*math.sin(a),
                          at[1] + x*math.sin(a) + y*math.cos(a), at[2] + sz*size[2]))
        self.add(v, [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5),
                     (2, 3, 7, 6), (3, 0, 4, 7)], color, top, **kw)

    def loft(self, rings, sides, color, top=None, phase=0.0, **kw):
        """Skin over cross-sections: each ring is (center, side radius, other radius).

        A radius of 0 closes that end to a point.
        """
        v, idx = [], []
        for i, (c, ra, rb) in enumerate(rings):
            if ra == 0:
                idx.append([len(v)])
                v.append(c)
                continue
            t = unit(sub(rings[min(i+1, len(rings)-1)][0], rings[max(i-1, 0)][0]))
            ref = (1, 0, 0) if abs(t[0]) < 0.9 else (0, 1, 0)
            s = unit(sub(ref, scaled(t, dot(ref, t))))
            o = cross(t, s)
            idx.append(list(range(len(v), len(v) + sides)))
            for k in range(sides):
                a = 2*math.pi*(k + phase)/sides
                p = plus(scaled(s, ra*math.cos(a)), scaled(o, rb*math.sin(a)))
                v.append(plus(c, p))
        f = []
        for a, b in zip(idx, idx[1:]):
            for k in range(sides):
                n = (k+1) % sides
                if len(a) == 1 and len(b) == 1:
                    continue
                if len(a) == 1:
                    f.append((a[0], b[n], b[k]))
                elif len(b) == 1:
                    f.append((a[k], a[n], b[0]))
                else:
                    f.append((a[k], a[n], b[n], b[k]))
        if len(idx[0]) > 1:
            f.append(tuple(reversed(idx[0])))
        if len(idx[-1]) > 1:
            f.append(tuple(idx[-1]))
        self.add(v, f, color, top, **kw)

    def pleats(self, rings, n, color, top=None, amp=.08, twist=0.0, **kw):
        """Draped cloth: rings of (center, rx, ry) with alternating folds."""
        v = []
        for i, (c, rx, ry) in enumerate(rings):
            for k in range(n):
                a = 2*math.pi*k/n + twist*i
                q = 1 + (amp if k % 2 else -amp)*(1 - .75*i/(len(rings)-1))
                v.append((c[0] + rx*q*math.cos(a), c[1] + ry*q*math.sin(a), c[2] + (.012 if k % 2 and i == 0 else 0)))
        f = [(i*n+k, i*n+(k+1) % n, (i+1)*n+(k+1) % n, (i+1)*n+k) for i in range(len(rings)-1) for k in range(n)]
        f += [tuple(range(n-1, -1, -1)), tuple(range(len(v)-n, len(v)))]
        self.add(v, f, color, top, **kw)

    def tube(self, a, b, r1, r2, color, top=None, sides=6, **kw):
        self.loft([(a, r1, r1), (b, r2, r2)], sides, color, top, **kw)

    def limb(self, points, radii, color, top=None, sides=5, **kw):
        self.loft([(p, r, r) for p, r in zip(points, radii)], sides, color, top, **kw)

    def ball(self, at, r, color, top=None, sides=7, rough=0.0, **kw):
        """Faceted ellipsoid; `rough` pushes points around for foliage and rock."""
        r = (r, r, r) if isinstance(r, (int, float)) else r
        v = [(at[0], at[1], at[2] - r[2])]
        rows = (-0.5, 0.35) if sides < 7 else (-0.62, 0.05, 0.68)
        for j, h in enumerate(rows):
            w = math.sqrt(1 - h*h)
            for k in range(sides):
                a = 2*math.pi*(k + j*0.5)/sides
                q = 1 + self.rng.uniform(-rough, rough)
                v.append((at[0] + r[0]*w*q*math.cos(a), at[1] + r[1]*w*q*math.sin(a),
                          at[2] + r[2]*h*q))
        v.append((at[0], at[1], at[2] + r[2]))
        f = [(0, 1 + (k+1) % sides, 1 + k) for k in range(sides)]
        for j in range(len(rows) - 1):
            p, q = 1 + j*sides, 1 + (j+1)*sides
            for k in range(sides):
                n = (k+1) % sides
                f += [(p+k, p+n, q+k), (p+n, q+n, q+k)]
        p = 1 + (len(rows)-1)*sides
        f += [(p+k, p+(k+1) % sides, len(v)-1) for k in range(sides)]
        self.add(v, f, color, top, **kw)

    def gable(self, at, size, color, top=None, **kw):
        """Triangular prism, ridge along Y, standing on `at`."""
        x, y, z = at
        w, d, h = size[0]/2, size[1]/2, size[2]
        v = [(x-w, y-d, z), (x+w, y-d, z), (x, y-d, z+h),
             (x-w, y+d, z), (x+w, y+d, z), (x, y+d, z+h)]
        self.add(v, [(0, 1, 2), (5, 4, 3), (1, 0, 3, 4), (2, 1, 4, 5), (0, 2, 5, 3)],
                 color, top, **kw)

    # -- thin shapes, visible from both sides -------------------------------
    def blade(self, a, b, width, color, top=None, turn=None, **kw):
        """One pointed triangle: grass, spikes, feathers."""
        t = self.rng.uniform(0, math.pi) if turn is None else math.radians(turn)
        dx, dy = math.cos(t)*width/2, math.sin(t)*width/2
        self.add([(a[0]-dx, a[1]-dy, a[2]), (a[0]+dx, a[1]+dy, a[2]), b], [(0, 1, 2)],
                 color, top, closed=False, **kw)

    def leaf(self, a, b, width, color, tip=None, lift=0.15, side=None, **kw):
        """Folded diamond leaf from a to b."""
        d = sub(b, a)
        ln = math.sqrt(dot(d, d)) or 1
        s = side or cross(d, (0, 0, 1))
        s = unit(s) if dot(s, s) > 1e-9 else (1, 0, 0)
        mid = plus(plus(a, scaled(d, .45)), (0, 0, lift*ln))
        l, r = plus(mid, scaled(s, width/2)), plus(mid, scaled(s, -width/2))
        low = plus(mid, (0, 0, -0.12*width))
        far = tip or color
        start = rgb(color)
        self.add([a, l, b, low, r], [(0, 3, 1), (3, 2, 1), (0, 4, 3), (4, 2, 3)],
                 color if kw.get("glow") else (lambda p: mix(start, far, dot(sub(p, a), d) / (ln*ln))),
                 closed=False, **kw)

    def sheet(self, points, color, top=None, **kw):
        self.add(points, [tuple(range(len(points)))], color, top, closed=False, **kw)

    def ring(self, at, r, thick, color, sides=10, axis="z", **kw):
        """Hoop made of short tubes."""
        def p(k):
            a = 2*math.pi*k/sides
            u, w = r*math.cos(a), r*math.sin(a)
            return plus(at, {"z": (u, w, 0), "y": (u, 0, w), "x": (0, u, w)}[axis])
        for k in range(sides):
            self.tube(p(k), p(k+1), thick, thick, color, sides=4, **kw)

    def bend(self, a, b, width, color, top=None, droop=.35, turn=None, **kw):
        """Curved blade in two segments: grass, reeds, palm fronds."""
        t = self.rng.uniform(0, math.pi) if turn is None else math.radians(turn)
        dx, dy = math.cos(t)*width/2, math.sin(t)*width/2
        m = tuple(a[i] + (b[i]-a[i])*(.5 - .5*droop if i < 2 else .5 + .35*droop) for i in range(3))
        self.add([(a[0]-dx, a[1]-dy, a[2]), (a[0]+dx, a[1]+dy, a[2]),
                  (m[0]+dx*.75, m[1]+dy*.75, m[2]), (m[0]-dx*.75, m[1]-dy*.75, m[2]), b],
                 [(0, 1, 2, 3), (3, 2, 4)], color, top, closed=False, **kw)

    def bake(self, strength=1.0, ground=True):
        """Paint soft contact shadows into the colors (ambient occlusion).

        Works on a coarse voxel copy of the model. Shadows lean violet rather
        than black, so shaded areas stay colorful. Needs numpy; skipped without it.
        """
        try:
            import numpy as np
        except ImportError:
            return self
        V = np.array(self.verts)
        lo, hi = V.min(0), V.max(0)
        cell = max((hi-lo).max()/44, .008)
        pad = 3
        dims = np.ceil((hi-lo)/cell).astype(int) + 2*pad + 1
        grid = np.zeros(dims, bool)
        pts = []
        for f, g in zip(self.faces, self.glow):
            for i in range(1, len(f)-1):
                a, b, c = V[f[0]], V[f[i]], V[f[i+1]]
                n = int(max(np.abs(b-a).max(), np.abs(c-a).max(), np.abs(c-b).max())/(cell*.8)) + 1
                u, v = np.mgrid[0:n+1, 0:n+1]
                k = (u+v) <= n
                u, v = u[k][:, None]/n, v[k][:, None]/n
                pts.append(a + (b-a)*u + (c-a)*v)
        q = ((np.concatenate(pts)-lo)/cell).astype(int) + pad
        grid[q[:, 0], q[:, 1], q[:, 2]] = True
        P, N, where = [], [], []
        for k, (f, g) in enumerate(zip(self.faces, self.glow)):
            if g:
                continue
            p = V[list(f)]
            n = np.zeros(3)
            for i in range(1, len(f)-1):
                n += np.cross(p[i]-p[0], p[i+1]-p[0])
            n /= np.linalg.norm(n) or 1
            mid = p.mean(0)
            for j in range(len(f)):
                P.append(p[j]*.9 + mid*.1)
                N.append(n)
                where.append((k, j))
        P, N = np.array(P), np.array(N)
        k = np.arange(48) + .5
        z, a = 1 - 2*k/48, k*2.399963
        D = np.stack([np.sqrt(1-z*z)*np.cos(a), np.sqrt(1-z*z)*np.sin(a), z], 1)
        W = np.clip(N @ D.T, 0, None)
        shade = np.zeros_like(W)
        for step, fall in ((2.2, 1), (3.4, .95), (5, .85), (7.5, .7), (11, .5), (16, .3)):
            S = P[:, None] + N[:, None]*cell*1.3 + D[None]*cell*step
            q = np.floor((S-lo)/cell).astype(int) + pad
            inside = ((q >= 0) & (q < dims)).all(2)
            q = np.clip(q, 0, dims-1)
            hit = grid[q[..., 0], q[..., 1], q[..., 2]] & inside
            if ground:
                hit |= S[..., 2] < min(0, lo[2]) - cell*.2
            shade = np.maximum(shade, hit*fall)
        open_ = 1 - (shade*W).sum(1)/W.sum(1)*strength
        tint = np.array([.36, .27, .55])
        mult = tint + (1-tint)*np.clip(open_*1.12, 0, 1)[:, None]**1.15
        for (k, j), m in zip(where, mult.tolist()):
            if self.thin[k]:
                m = [.68 + .32*v for v in m]
            c = self.colors[k][j]
            self.colors[k][j] = (c[0]*m[0], c[1]*m[1], c[2]*m[2])
        return self
