"""Rebuild every .glb without opening Blender:  python3 blender/export_models.py"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from arcadia import glb, worlds  # noqa: E402

out = os.path.dirname(HERE)
flat, count = {}, 0
for group, models in worlds.library().items():
    folder = os.path.join(out, "models", group)
    os.makedirs(folder, exist_ok=True)
    for m in models:
        glb.save_model(m, os.path.join(folder, m.name + ".glb"))
        flat[m.name] = m
        count += 1
os.makedirs(os.path.join(out, "regions"), exist_ok=True)
for build in worlds.ALL:
    w = build()
    glb.save_world(w, flat, os.path.join(out, "regions", w.name + ".glb"))
    with open(os.path.join(out, "regions", w.name + ".json"), "w") as f:
        json.dump(worlds.settings(w), f, indent=1)
        f.write("\n")
print("Saved %d models and %d regions in %s" % (count, len(worlds.ALL), out))
