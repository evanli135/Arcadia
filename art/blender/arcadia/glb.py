"""Writes .glb files directly, so models can be exported without Blender."""
import json
import math
import struct
from array import array
from .kit import rgb, sub, plus, cross, unit


def linear(c):
    return c/12.92 if c <= .04045 else ((c+.055)/1.055)**2.4


class Writer:
    def __init__(self):
        self.bin = bytearray()
        self.views, self.access, self.mats, self.meshes, self.nodes = [], [], [], [], []
        self.mat_ids = {}

    def buffer(self, data, target):
        while len(self.bin) % 4:
            self.bin.append(0)
        self.views.append({"buffer": 0, "byteOffset": len(self.bin), "byteLength": len(data), "target": target})
        self.bin += data
        return len(self.views) - 1

    def accessor(self, rows, kind):
        flat = array("f", [x for r in rows for x in r])
        a = {"bufferView": self.buffer(flat.tobytes(), 34962), "componentType": 5126, "count": len(rows), "type": kind}
        if kind == "VEC3":
            cols = [flat[i::3] for i in range(3)]
            a["min"], a["max"] = [min(c) for c in cols], [max(c) for c in cols]
        self.access.append(a)
        return len(self.access) - 1

    def color_accessor(self, rows):
        """16-bit colors: half the size of floats with no visible banding."""
        flat = array("H", [min(65535, max(0, int(x*65535+.5))) for r in rows for x in r])
        self.access.append({"bufferView": self.buffer(flat.tobytes(), 34962), "componentType": 5123, "normalized": True,
                            "count": len(rows), "type": "VEC4"})
        return len(self.access) - 1

    def material(self, glow, kind=None):
        key = glow or kind
        if key not in self.mat_ids:
            m = {"name": "glow_" + glow[1:] if glow else kind or "painted", "doubleSided": True,
                 "pbrMetallicRoughness": {"metallicFactor": 0, "roughnessFactor": .12 if kind == "water" else .95}}
            if glow:
                c = [linear(x) for x in rgb(glow)]
                m["emissiveFactor"] = c
                m["pbrMetallicRoughness"]["baseColorFactor"] = c + [1]
            self.mat_ids[key] = len(self.mats)
            self.mats.append(m)
        return self.mat_ids[key]

    def mesh(self, model):
        groups = {}
        for f, cols, g in zip(model.faces, model.colors, model.glow):
            pos, nor, col, idx, seen = groups.setdefault(g, ([], [], [], [], {}))
            p = [model.verts[i] for i in f]
            n = (0, 0, 0)                      # average normal, safe for bent faces
            for i in range(1, len(p) - 1):
                n = plus(n, cross(sub(p[i], p[0]), sub(p[i+1], p[0])))
            n = unit(n)
            if n == (0, 0, 0):
                continue
            ids = []
            for q, c in zip(p, cols):
                key = (q, n, tuple(c))
                if key not in seen:
                    seen[key] = len(pos)
                    pos.append((q[0], q[2], -q[1]))          # Z-up to Y-up
                    nor.append((n[0], n[2], -n[1]))
                    col.append([linear(x) for x in c] + [1])
                ids.append(seen[key])
            for i in range(1, len(ids) - 1):
                idx += [ids[0], ids[i], ids[i+1]]
        prims = []
        for g, (pos, nor, col, idx, _) in groups.items():
            at = {"POSITION": self.accessor(pos, "VEC3"), "NORMAL": self.accessor(nor, "VEC3")}
            if not g:
                at["COLOR_0"] = self.color_accessor(col)
            self.access.append({"bufferView": self.buffer(array("I" if len(pos) > 65535 else "H", idx).tobytes(), 34963),
                                "componentType": 5125 if len(pos) > 65535 else 5123, "count": len(idx), "type": "SCALAR"})
            prims.append({"attributes": at, "indices": len(self.access) - 1, "material": self.material(g, model.kind)})
        self.meshes.append({"name": model.name, "primitives": prims})
        return len(self.meshes) - 1

    def node(self, name, mesh, x=0, y=0, z=0, turn=0, scale=1):
        a = math.radians(turn) / 2
        self.nodes.append({"name": name, "mesh": mesh, "translation": [x, z, -y],
                           "rotation": [0, math.sin(a), 0, math.cos(a)], "scale": [scale]*3})

    def save(self, path):
        while len(self.bin) % 4:
            self.bin.append(0)
        doc = {"asset": {"version": "2.0", "generator": "Arcadia art kit"}, "scene": 0,
               "scenes": [{"nodes": list(range(len(self.nodes)))}], "nodes": self.nodes, "meshes": self.meshes,
               "materials": self.mats, "accessors": self.access, "bufferViews": self.views,
               "buffers": [{"byteLength": len(self.bin)}]}
        js = json.dumps(doc, separators=(",", ":")).encode()
        js += b" " * (-len(js) % 4)
        with open(path, "wb") as f:
            f.write(struct.pack("<4sII", b"glTF", 2, 28 + len(js) + len(self.bin)))
            f.write(struct.pack("<I4s", len(js), b"JSON") + js)
            f.write(struct.pack("<I4s", len(self.bin), b"BIN\0") + self.bin)


def save_model(model, path):
    w = Writer()
    w.node(model.name, w.mesh(model))
    w.save(path)


def save_world(world, library, path):
    w, ids = Writer(), {}
    models = dict(library)
    models.update({m.name: m for m in world.models})
    for name, x, y, z, turn, scale in world.items:
        if name not in ids:
            ids[name] = w.mesh(models[name])
        w.node(name, ids[name], x, y, z, turn, scale)
    w.save(path)
