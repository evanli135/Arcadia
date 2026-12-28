# Arcadia art kit

293 low poly models and nine region layouts, styled to match the painted look of the game's opening view: honey sun, indigo shade, lapis and gold.

![Onkeion](previews/onkeion.jpg)

The game loads these through `client/src/glb.rs`. To add someone to the hamlet, add a line to `client/src/onkeion/residents.rs`: model, x, z, turn in degrees, scale.

## Models

`models/` has one `.glb` per model. Each crop comes as `_seeds`, a clay dish heaped with what is sown, and in growth stages `_1`, `_2` and `_3`. Seeds are drawn several times life size so they read in the hand. Garlic is cloves, crocus is corms, hyacinth is bulbs, and olive is pits.

- One meter per unit, Y up, pivot at ground level. Hand tools and weapons pivot at the grip.
- Creatures and characters face +Z.
- Colors are vertex colors, stored linear as glTF requires. There are no textures.
- Soft contact shadows are already painted into the colors.
- Parts that glow use their own `glow_RRGGBB` material.
- No skeletons, animations or tool sockets yet.

## Regions

Layouts live in `blender/arcadia/worlds.py`. A built `.glb` of each one is in `regions/` (about 37 MB in all; each repeats the models it uses). Beside it is a `.json` with what the model leaves out: camera, sky, sun, fog, lamps and the landmark to walk toward, already converted to the game's axes. To rebuild both:

    python3 art/blender/export_models.py

It needs Python 3 and numpy.

Some working names differ from `docs/arcadia.md`:

| Here | In the design doc |
|---|---|
| Ladon Waters | Ladon River |
| Singing Hills | Singing Hills |
| Thelpusa | Thelpusa |
| Red Fallow | closest to Broken Marches |
| not modeled yet | The Hollow, and the wall and east gate |

## Blender

Needs Blender 4.0 or newer. From the repo folder:

    /Applications/Blender.app/Contents/MacOS/Blender --python art/blender/build_in_blender.py

This builds a scene per region and a library of every model, then saves `art/arcadia.blend`. Add `-- onkeion silverwood` for only some regions, `-- --render` to save pictures, or `-- --overwrite` to replace an existing file. The script has not been run in Blender yet, so expect a fix or two.

## Editing

| File in `blender/arcadia/` | Holds |
|---|---|
| `flora.py` | Crops, trees, wild plants |
| `fauna.py` | Farm animals and mythical creatures |
| `people.py` | Farmer, villagers, gods, tools, arms and armor |
| `places.py` | Buildings, landmarks, props |
| `worlds.py` | Region terrain, layout, light, camera |
| `kit.py` | Basic shapes and baked shading |

Pictures in `previews/` come from a separate preview renderer. The game and Blender will light these models a little differently.
