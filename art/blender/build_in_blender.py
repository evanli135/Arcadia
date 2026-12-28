"""Builds the whole Arcadia art project inside Blender (4.0 or newer).

    blender --python art/blender/build_in_blender.py
    blender --python art/blender/build_in_blender.py -- onkeion silverwood   (only some regions)
    blender --python art/blender/build_in_blender.py -- --render             (also save pictures)
    blender --python art/blender/build_in_blender.py -- --overwrite          (replace arcadia.blend)

You get one scene per region plus a "Model library" scene with every model in
labelled collections. Switch scenes with the menu at the top right of Blender.
"""
import math
import os
import sys

import bpy
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
if not os.path.isdir(os.path.join(HERE, "arcadia")):
    raise RuntimeError("Run this from the command line so it can find the arcadia folder beside it.")
sys.path.insert(0, HERE)
from arcadia import worlds  # noqa: E402
from arcadia.glb import linear  # noqa: E402
from arcadia.kit import rgb  # noqa: E402

ROOT = os.path.dirname(HERE)
TAG = "arcadia"      # marks what this script made, so a second run can replace only that


def color(c):
    return tuple(linear(x) for x in rgb(c))


def rgba(c):
    return color(c) + (1.0,)


# -- materials ----------------------------------------------------------------
def painted(name, fog=True, water=False, leaf=False):
    """Vertex colors with soft brush streaks, fading into the region's haze."""
    mat = bpy.data.materials.new(name)
    mat[TAG] = True
    mat.use_nodes = True
    t = mat.node_tree
    t.nodes.clear()
    new, link = t.nodes.new, t.links.new
    col = new("ShaderNodeVertexColor")
    col.layer_name = "Color"
    coord = new("ShaderNodeTexCoord")
    stretch = new("ShaderNodeMapping")
    stretch.inputs["Scale"].default_value = (1.1, 1.1, 4.5)
    noise = new("ShaderNodeTexNoise")
    noise.inputs["Scale"].default_value = 1.0
    streak = new("ShaderNodeMapRange")
    streak.inputs["To Min"].default_value = .72
    streak.inputs["To Max"].default_value = 1.2
    tint = new("ShaderNodeVectorMath")
    tint.operation = "MULTIPLY"
    if water:           # glossy, with small ripples
        diffuse = new("ShaderNodeBsdfPrincipled")
        diffuse.inputs["Roughness"].default_value = .12
        ripple, bump = new("ShaderNodeTexNoise"), new("ShaderNodeBump")
        ripple.inputs["Scale"].default_value = 2.2
        bump.inputs["Strength"].default_value = .25
        link(coord.outputs["Object"], ripple.inputs["Vector"])
        link(ripple.outputs[0], bump.inputs["Height"])
        link(bump.outputs["Normal"], diffuse.inputs["Normal"])
    else:
        diffuse = new("ShaderNodeBsdfDiffuse")
    out = new("ShaderNodeOutputMaterial")
    link(coord.outputs["Object"], stretch.inputs["Vector"])
    link(stretch.outputs["Vector"], noise.inputs["Vector"])
    link(noise.outputs[0], streak.inputs["Value"])
    link(col.outputs["Color"], tint.inputs[0])
    link(streak.outputs["Result"], tint.inputs[1])
    link(tint.outputs["Vector"], diffuse.inputs[0])
    shader = diffuse.outputs[0]
    if leaf:            # sunlight glows through leaves, petals and cloth
        through, both = new("ShaderNodeBsdfTranslucent"), new("ShaderNodeMixShader")
        both.inputs[0].default_value = .45
        link(tint.outputs["Vector"], through.inputs["Color"])
        link(shader, both.inputs[1])
        link(through.outputs[0], both.inputs[2])
        shader = both.outputs[0]
    if not fog:
        link(shader, out.inputs["Surface"])
        return mat
    haze, info = new("ShaderNodeEmission"), new("ShaderNodeObjectInfo")   # object color holds the haze color
    depth, amount, blend = new("ShaderNodeCameraData"), new("ShaderNodeMapRange"), new("ShaderNodeMixShader")
    amount.inputs["From Min"].default_value = 30
    amount.inputs["From Max"].default_value = 160
    amount.inputs["To Max"].default_value = .85
    link(info.outputs["Color"], haze.inputs["Color"])
    link(depth.outputs["View Z Depth"], amount.inputs["Value"])
    link(amount.outputs["Result"], blend.inputs[0])
    link(shader, blend.inputs[1])
    link(haze.outputs[0], blend.inputs[2])
    link(blend.outputs[0], out.inputs["Surface"])
    return mat


def glowing(c, strength=1.6):
    name = "glow_" + c[1:]
    if name in MATS:
        return MATS[name]
    mat = bpy.data.materials.new(name)
    mat[TAG] = True
    mat.use_nodes = True
    t = mat.node_tree
    t.nodes.clear()
    e, out = t.nodes.new("ShaderNodeEmission"), t.nodes.new("ShaderNodeOutputMaterial")
    e.inputs["Color"].default_value = rgba(c)
    e.inputs["Strength"].default_value = strength
    t.links.new(e.outputs[0], out.inputs["Surface"])
    MATS[name] = mat
    return mat


MATS = {}


def to_mesh(model):
    mesh = bpy.data.meshes.new(model.name)
    mesh[TAG] = True
    mesh.from_pydata(model.verts, [], model.faces)
    mats = {None: 0}
    mesh.materials.append(MATS[model.kind or "painted"])
    slots, values = [], []
    for cols, g, thin in zip(model.colors, model.glow, model.thin):
        key = g or ("leaf" if thin and not model.kind and not model.name.startswith("terrain") else None)
        if key not in mats:
            mats[key] = len(mats)
            mesh.materials.append(MATS["leaf"] if key == "leaf" else glowing(key))
        slots.append(mats[key])
        for c in cols:
            values += [linear(x) for x in c] + [1.0]
    mesh.polygons.foreach_set("material_index", slots)
    layer = mesh.color_attributes.new(name="Color", type="FLOAT_COLOR", domain="CORNER")
    layer.data.foreach_set("color", values)
    mesh.update()
    return mesh


# -- scenes -------------------------------------------------------------------
def new_scene(name):
    s = bpy.data.scenes.new(name)
    s[TAG] = True
    s.view_settings.view_transform = "Standard"
    s.render.resolution_x, s.render.resolution_y = 1920, 1200
    for engine in ("BLENDER_EEVEE_NEXT", "BLENDER_EEVEE"):   # the name depends on the version
        try:
            s.render.engine = engine
            break
        except TypeError:
            pass
    # Contact shadows and reflections. The setting has a different name in older versions.
    for option in ("use_raytracing", "use_gtao", "use_ssr", "use_bloom"):
        if hasattr(s.eevee, option):
            setattr(s.eevee, option, True)
    return s


def lamps(scene, region):
    """Local lights: windows, lava, lanterns, glowing plants."""
    c = collection(scene, region.name + " lights")
    for i, (x, y, z, col, reach, strength) in enumerate(region.lamps):
        data = bpy.data.lights.new("%s lamp %d" % (region.name, i+1), "POINT")
        data.color, data.energy = color(col), 5*reach*reach*strength
        data.shadow_soft_size = .3
        add(c, data.name, data, (x, y, z))


def add(collection, name, data, at=(0, 0, 0)):
    obj = bpy.data.objects.new(name, data)
    obj[TAG] = True
    obj.location = at
    collection.objects.link(obj)
    return obj


def collection(scene, name):
    c = bpy.data.collections.new(name)
    c[TAG] = True
    scene.collection.children.link(c)
    return c


def sky(name, colors, ambient, cloud=None):
    """The camera sees a painted sky; shade is filled by one ambient color."""
    w = bpy.data.worlds.new(name)
    w[TAG] = True
    w.use_nodes = True
    t = w.node_tree
    t.nodes.clear()
    new, link = t.nodes.new, t.links.new
    coord, split, ramp = new("ShaderNodeTexCoord"), new("ShaderNodeSeparateXYZ"), new("ShaderNodeValToRGB")
    seen, light, ray, blend, out = (new("ShaderNodeBackground"), new("ShaderNodeBackground"), new("ShaderNodeLightPath"),
                                    new("ShaderNodeMixShader"), new("ShaderNodeOutputWorld"))
    top, mid, horizon = colors
    e = ramp.color_ramp.elements
    e[0].position, e[0].color = 0.0, rgba(horizon)
    e[1].position, e[1].color = .55, rgba(top)
    e.new(.2).color = rgba(mid)
    light.inputs["Color"].default_value = rgba(ambient)
    light.inputs["Strength"].default_value = .8
    link(coord.outputs["Generated"], split.inputs[0])
    link(split.outputs["Z"], ramp.inputs[0])
    result = ramp.outputs["Color"]
    if cloud:           # swirls of warped noise with a bright rim
        flat, warp, noise = new("ShaderNodeMapping"), new("ShaderNodeTexNoise"), new("ShaderNodeTexNoise")
        push, tone, mask = new("ShaderNodeVectorMath"), new("ShaderNodeValToRGB"), new("ShaderNodeValToRGB")
        over = new("ShaderNodeVectorMath"), new("ShaderNodeVectorMath"), new("ShaderNodeVectorMath")
        flat.inputs["Scale"].default_value = (1.6, 1.6, 4.5)
        warp.inputs["Scale"].default_value, noise.inputs["Scale"].default_value = 1.4, 1.5
        push.operation, over[0].operation, over[1].operation, over[2].operation = "MULTIPLY_ADD", "SUBTRACT", "MULTIPLY", "ADD"
        push.inputs[1].default_value = (1.7, 1.7, 1.7)
        link(coord.outputs["Generated"], flat.inputs["Vector"])
        link(flat.outputs["Vector"], warp.inputs["Vector"])
        link(warp.outputs["Color"], push.inputs[0])
        link(flat.outputs["Vector"], push.inputs[2])
        link(push.outputs["Vector"], noise.inputs["Vector"])
        link(noise.outputs[0], tone.inputs[0])
        link(noise.outputs[0], mask.inputs[0])
        t2 = tone.color_ramp.elements
        t2[0].position, t2[0].color = .485, rgba(cloud[1])
        t2[1].position, t2[1].color = .62, rgba(cloud[1])
        t2.new(.52).color = rgba(cloud[0])
        t2.new(.59).color = rgba(cloud[0])
        t3 = mask.color_ramp.elements
        t3[0].position, t3[0].color = .48, (0, 0, 0, 1)
        t3[1].position, t3[1].color = .505, (.8, .8, .8, 1)
        # sky + (cloud - sky) * mask
        link(tone.outputs["Color"], over[0].inputs[0])
        link(result, over[0].inputs[1])
        link(over[0].outputs["Vector"], over[1].inputs[0])
        link(mask.outputs["Color"], over[1].inputs[1])
        link(over[1].outputs["Vector"], over[2].inputs[0])
        link(result, over[2].inputs[1])
        result = over[2].outputs["Vector"]
    link(result, seen.inputs["Color"])
    link(ray.outputs["Is Camera Ray"], blend.inputs[0])
    link(light.outputs[0], blend.inputs[1])
    link(seen.outputs[0], blend.inputs[2])
    link(blend.outputs[0], out.inputs["Surface"])
    return w


def sun(scene, direction, c, energy=4.2):
    data = bpy.data.lights.new("sun", "SUN")
    data.color, data.energy, data.angle = color(c), energy, .045
    d = Vector(direction).normalized()
    obj = add(scene.collection, "sun", data, d*60)
    obj.rotation_euler = d.to_track_quat("Z", "Y").to_euler()


def camera(scene, eye, look, fov):
    data = bpy.data.cameras.new("camera")
    data.angle, data.clip_end = math.radians(fov), 600
    cam = add(scene.collection, "camera", data, eye)
    cam.rotation_euler = (Vector(look) - Vector(eye)).to_track_quat("-Z", "Y").to_euler()
    scene.camera = cam


def build_region(w, meshes):
    s = new_scene(w.title)
    local = dict(meshes)
    local.update({m.name: to_mesh(m) for m in w.models})
    haze = rgba(w.sky[2])
    folders = {}
    for name, x, y, z, turn, scale in w.items:
        key = "Terrain" if name not in meshes else "Plants" if name in PLANTS else "Cast" if name in CAST else "Places"
        if key not in folders:
            folders[key] = collection(s, w.name + " " + key.lower())
        obj = add(folders[key], name, local[name], (x, y, z))
        obj.rotation_euler[2] = math.radians(turn)
        obj.scale = (scale,)*3
        obj.color = haze
        if local[name].name.startswith(("sun_", "motes_", "mountains_", "cavern", "olympus")):
            for flag in ("visible_shadow", "visible_diffuse"):      # distant scenery must not block the light
                if hasattr(obj, flag):
                    setattr(obj, flag, False)
    s.world = sky(w.title, w.sky, w.ambient, w.cloud)
    sun(s, w.sun, w.sun_color)
    lamps(s, w)
    camera(s, w.eye, w.look, w.fov*1.1)
    return s


def build_library(groups, meshes):
    s = new_scene("Model library")
    y = 0.0
    for group, models in groups.items():
        c = collection(s, group)
        x = row = 0.0
        for m in models:
            xs, ys = [v[0] for v in m.verts], [v[1] for v in m.verts]
            wide, deep = max(xs) - min(xs), max(ys) - min(ys)
            if x + wide > 70:
                x, y, row = 0.0, y + row + 1.5, 0.0
            obj = add(c, m.name, meshes[m.name], (x - min(xs), y - min(ys), 0))
            obj.color = rgba("#E9DCEB")
            if hasattr(obj, "asset_mark"):
                obj.asset_mark()            # drag models in from the Asset Browser
            x, row = x + wide + 1.2, max(row, deep)
        y += row + 5
    s.world = sky("Model library", ("#C8B8E8", "#E9DCEB", "#F6EDF2"), "#B4A4C4")
    sun(s, (-.7, -.8, 1), "#FFE6B8")
    camera(s, (35, -45, 45), (35, y*.4, 0), 60)
    return s


def clear_previous():
    """Remove only what an earlier run of this script made."""
    for store in (bpy.data.objects, bpy.data.meshes, bpy.data.materials, bpy.data.collections, bpy.data.worlds):
        for item in [i for i in store if i.get(TAG)]:
            store.remove(item)
    for s in [i for i in bpy.data.scenes if i.get(TAG)]:
        if len(bpy.data.scenes) > 1:
            bpy.data.scenes.remove(s)


args = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
wanted = [a for a in args if not a.startswith("--")]
known = [f.__name__ for f in worlds.ALL]
if [a for a in wanted if a not in known]:
    raise SystemExit("Regions are: " + ", ".join(known))

clear_previous()
MATS["painted"], MATS["backdrop"] = painted("painted"), painted("painted_backdrop", fog=False)
MATS["water"], MATS["leaf"] = painted("painted_water", water=True), painted("painted_leaf", leaf=True)
GROUPS = worlds.library()
PLANTS = {m.name for g in ("crops", "wild_plants") for m in GROUPS[g]}
CAST = {m.name for g in ("farm_animals", "mythical_creatures", "gods", "villagers") for m in GROUPS[g]}
MESHES = {m.name: to_mesh(m) for g in GROUPS.values() for m in g}
SCENES = [build_region(f(), MESHES) for f in worlds.ALL if not wanted or f.__name__ in wanted]
build_library(GROUPS, MESHES)

# Drop Blender's untouched default scene, but nothing you made yourself.
first = bpy.data.scenes.get("Scene")
if bpy.context.window:
    bpy.context.window.scene = SCENES[0]
if first and {o.name for o in first.objects} == {"Cube", "Light", "Camera"}:
    bpy.data.scenes.remove(first)
if bpy.context.window:
    for area in bpy.context.window.screen.areas:
        if area.type == "VIEW_3D":
            view = area.spaces.active
            view.shading.type = "RENDERED"
            view.region_3d.view_perspective = "CAMERA"

blend = os.path.join(ROOT, "arcadia.blend")
if os.path.exists(blend) and "--overwrite" not in args:
    print("arcadia.blend already exists, so it was left alone. Use File > Save As, or add --overwrite.")
else:
    bpy.ops.wm.save_as_mainfile(filepath=blend)

if "--render" in args:
    for s in SCENES:
        s.render.filepath = os.path.join(ROOT, "renders", s.name.split(":")[0].lower().replace(" ", "_") + ".png")
        bpy.ops.render.render(write_still=True, scene=s.name)
print("Arcadia is ready: %d regions and %d models." % (len(SCENES), len(MESHES)))
