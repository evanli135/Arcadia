//! Reads the GLB models in art/models. Kept free of dependencies because the
//! format is small: a JSON header that describes one block of binary data.
//! Supports triangle meshes with vertex colors or plain material colors.
//! Textures, skins, animation and compression are not read.
use crate::json::Json;
use macroquad::prelude::*;

pub struct Triangle {
    pub points: [Vec3; 3],
    pub colors: [Color; 3],
    /// Emits light, so it should skip the sun and shade material.
    pub glow: bool,
}

/// The triangles one node draws with one material.
pub struct Part {
    /// Scenes name each placed object after its model, such as `cypress`.
    pub node: String,
    /// `painted`, `water`, `backdrop` or `glow_RRGGBB` in the art kit.
    pub material: String,
    /// Where the node's own origin ended up, which is a model's ground pivot.
    pub origin: Vec3,
    /// How much larger than its model the node is drawn.
    pub scale: f32,
    pub triangles: Vec<Triangle>,
}

/// Every triangle in the file's scene, in meters with positive Y up.
pub fn load(file: &[u8]) -> Result<Vec<Triangle>, String> {
    Ok(parts(file)?.into_iter().flat_map(|p| p.triangles).collect())
}

/// The same triangles grouped by node and material, with their names.
pub fn parts(file: &[u8]) -> Result<Vec<Part>, String> {
    if file.get(..4) != Some(b"glTF") || word(file, 4)? != 2 {
        return Err("not a GLB version 2 file".into());
    }
    let (mut json, mut bin) = (None, &[][..]);
    let mut at = 12;
    while at + 8 <= file.len() {
        let end = (at + 8)
            .checked_add(word(file, at)?)
            .filter(|&end| end <= file.len())
            .ok_or("a chunk runs past the end of the file")?;
        match &file[at + 4..at + 8] {
            b"JSON" => json = Some(&file[at + 8..end]),
            b"BIN\0" => bin = &file[at + 8..end],
            _ => {}
        }
        at = end;
    }
    let text = std::str::from_utf8(json.ok_or("no JSON chunk")?).map_err(|e| e.to_string())?;
    let doc = Json::parse(text)?;
    let mut out = vec![];
    let scene = doc.get("scene").index().unwrap_or(0);
    let reader = Reader { doc: &doc, bin };
    for node in doc.get("scenes").at(scene).get("nodes").list() {
        reader.node(node.index()?, Mat4::IDENTITY, 0, &mut out)?;
    }
    if out.is_empty() {
        return Err("no triangles".into());
    }
    Ok(out)
}

fn word(bytes: &[u8], at: usize) -> Result<usize, String> {
    let four = bytes.get(at..at + 4).ok_or("the file ends early")?;
    Ok(u32::from_le_bytes(four.try_into().unwrap()) as usize)
}

// glTF colors are linear. The paint shader works on sRGB values.
fn srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

struct Reader<'a> {
    doc: &'a Json,
    bin: &'a [u8],
}
impl Reader<'_> {
    fn node(&self, id: usize, parent: Mat4, depth: u32, out: &mut Vec<Part>) -> Result<(), String> {
        if depth > 32 {
            return Err("nodes are nested too deeply".into());
        }
        let node = self.doc.get("nodes").at(id);
        let matrix = node.get("matrix").floats();
        let local = if let Ok(m) = <[f32; 16]>::try_from(matrix) {
            Mat4::from_cols_array(&m)
        } else {
            let triple =
                |key, other| <[f32; 3]>::try_from(node.get(key).floats()).map_or(other, Vec3::from);
            let turn = <[f32; 4]>::try_from(node.get("rotation").floats())
                .map_or(Quat::IDENTITY, Quat::from_array);
            Mat4::from_scale_rotation_translation(
                triple("scale", Vec3::ONE),
                turn,
                triple("translation", Vec3::ZERO),
            )
        };
        let place = parent * local;
        if let Ok(mesh) = node.get("mesh").index() {
            for part in self.doc.get("meshes").at(mesh).get("primitives").list() {
                let material = match part.get("material").index() {
                    Ok(id) => self.doc.get("materials").at(id),
                    Err(_) => &Json::Null,
                };
                let name = |j: &Json| j.get("name").text().unwrap_or("").to_string();
                let triangles = self.primitive(part, material, place)?;
                if !triangles.is_empty() {
                    out.push(Part {
                        node: name(node),
                        material: name(material),
                        origin: place.transform_point3(Vec3::ZERO),
                        scale: place.transform_vector3(Vec3::Y).length(),
                        triangles,
                    });
                }
            }
        }
        for child in node.get("children").list() {
            self.node(child.index()?, place, depth + 1, out)?;
        }
        Ok(())
    }

    fn primitive(
        &self,
        part: &Json,
        material: &Json,
        place: Mat4,
    ) -> Result<Vec<Triangle>, String> {
        if part.get("mode").index().unwrap_or(4) != 4 {
            return Err("only triangle lists are supported".into());
        }
        let attributes = part.get("attributes");
        let points: Vec<Vec3> = self
            .accessor(attributes.get("POSITION").index()?)?
            .iter()
            .map(|p| match p[..] {
                [x, y, z] => Ok(place.transform_point3(vec3(x, y, z))),
                _ => Err("positions need three components".to_string()),
            })
            .collect::<Result<_, _>>()?;

        let light = material.get("emissiveFactor").floats();
        let glow = light.iter().any(|&c| c > 0.);
        let base = material
            .get("pbrMetallicRoughness")
            .get("baseColorFactor")
            .floats();
        let base = if glow { light } else { base };
        let base = |i: usize| base.get(i).copied().unwrap_or(1.);
        let color = |c: &[f32]| {
            let part = |i: usize| srgb(c.get(i).copied().unwrap_or(1.) * base(i));
            Color::new(part(0), part(1), part(2), 1.)
        };
        let colors: Vec<Color> = match attributes.get("COLOR_0").index() {
            Ok(id) if !glow => self.accessor(id)?.iter().map(|c| color(c)).collect(),
            _ => vec![color(&[]); points.len()],
        };
        let order: Vec<usize> = match part.get("indices").index() {
            Ok(id) => self.accessor(id)?.iter().map(|i| i[0] as usize).collect(),
            Err(_) => (0..points.len()).collect(),
        };
        let mut out = Vec::with_capacity(order.len() / 3);
        for &[a, b, c] in order.as_chunks::<3>().0 {
            let point = |i: usize| points.get(i).copied().ok_or("an index is out of range");
            let pigment = |i: usize| colors.get(i).copied().ok_or("a color is missing");
            out.push(Triangle {
                points: [point(a)?, point(b)?, point(c)?],
                colors: [pigment(a)?, pigment(b)?, pigment(c)?],
                glow,
            });
        }
        Ok(out)
    }

    fn accessor(&self, id: usize) -> Result<Vec<Vec<f32>>, String> {
        let a = self.doc.get("accessors").at(id);
        if !matches!(a.get("sparse"), Json::Null) {
            return Err("sparse accessors are not supported".into());
        }
        let view = self.doc.get("bufferViews").at(a.get("bufferView").index()?);
        let count = a.get("count").index()?;
        let width = match a.get("type") {
            Json::Text(t) if t == "SCALAR" => 1,
            Json::Text(t) if t == "VEC2" => 2,
            Json::Text(t) if t == "VEC3" => 3,
            Json::Text(t) if t == "VEC4" => 4,
            _ => return Err("unknown accessor type".into()),
        };
        // Component size, value reader and the scale for normalized integers.
        type Read = fn(&[u8]) -> f32;
        let (size, read, full): (usize, Read, f32) = match a.get("componentType").index()? {
            5121 => (1, |b| b[0] as f32, 255.),
            5123 => (2, |b| u16::from_le_bytes([b[0], b[1]]) as f32, 65535.),
            // Exact up to 16.7 million vertices, far above any model here.
            5125 => (
                4,
                |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f32,
                1.,
            ),
            5126 => (4, |b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]), 1.),
            other => return Err(format!("component type {other} is not supported")),
        };
        let scale = if matches!(a.get("normalized"), Json::Bool(true)) {
            1. / full
        } else {
            1.
        };
        let start =
            view.get("byteOffset").index().unwrap_or(0) + a.get("byteOffset").index().unwrap_or(0);
        let stride = view.get("byteStride").index().unwrap_or(size * width);
        let mut out = vec![];
        for i in 0..count {
            let item = start + i * stride;
            let bytes = self
                .bin
                .get(item..item + size * width)
                .ok_or("an accessor runs past the end of the data")?;
            out.push(bytes.chunks_exact(size).map(|b| read(b) * scale).collect());
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_model_in_the_art_folder() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../art/models");
        let mut count = 0;
        for group in std::fs::read_dir(root).unwrap() {
            for file in std::fs::read_dir(group.unwrap().path()).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_some_and(|e| e == "glb") {
                    let model = load(&std::fs::read(&path).unwrap());
                    let model = model.unwrap_or_else(|e| panic!("{}: {e}", path.display()));
                    assert!(model.iter().all(|t| t.points.iter().all(|p| p.is_finite())));
                    count += 1;
                }
            }
        }
        assert!(count > 200);
    }

    #[test]
    fn keeps_size_and_color() {
        let hen = load(include_bytes!("../../art/models/farm_animals/chicken.glb")).unwrap();
        let top = hen
            .iter()
            .flat_map(|t| t.points)
            .fold(0f32, |h, p| h.max(p.y));
        assert!((0.7..0.9).contains(&top), "a hen {top} m tall");
        // Pale neck feathers end up brighter than they are stored.
        assert!(
            hen.iter()
                .any(|t| !t.glow && t.colors[0].r > 0.95 && t.colors[0].b > 0.6)
        );
        assert!(hen.iter().any(|t| t.glow), "eyes should sparkle");
    }

    #[test]
    fn keeps_node_and_material_names() {
        let hen = parts(include_bytes!("../../art/models/farm_animals/chicken.glb")).unwrap();
        assert!(
            hen.iter()
                .all(|p| p.node == "chicken" && p.origin == Vec3::ZERO)
        );
        assert!(hen.iter().any(|p| p.material == "painted"));
        let glow = hen
            .iter()
            .find(|p| p.material.starts_with("glow_"))
            .unwrap();
        assert!(glow.triangles.iter().all(|t| t.glow));

        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../art/regions/thelpusa.glb");
        let city = parts(&std::fs::read(path).unwrap()).unwrap();
        let named = |n: &str| city.iter().filter(|p| p.node == n).collect::<Vec<_>>();
        assert!(!named("terrain_thelpusa").is_empty());
        assert!(named("canal").iter().all(|p| p.material == "water"));
        assert!(
            named("mountains_thelpusa")
                .iter()
                .all(|p| p.material == "backdrop")
        );
        // The great arch stands where worlds.py puts it: 2.6 m west, 9 m north.
        let arch = named("great_arch")[0].origin;
        assert!(arch.distance(vec3(-2.6, 0., -9.)) < 0.01, "arch at {arch}");
    }

    #[test]
    fn damaged_files_are_errors_not_crashes() {
        let good = include_bytes!("../../art/models/farm_animals/bee.glb");
        assert!(load(b"").is_err());
        assert!(load(b"not a model at all").is_err());
        for cut in (0..good.len()).step_by(997) {
            assert!(load(&good[..cut]).is_err(), "cut at {cut}");
        }
    }
}
