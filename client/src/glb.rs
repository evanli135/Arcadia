//! Reads the GLB models in art/models. Kept free of dependencies because the
//! format is small: a JSON header that describes one block of binary data.
//! Supports triangle meshes with vertex colors or plain material colors.
//! Textures, skins, animation and compression are not read.
use macroquad::prelude::*;

pub struct Triangle {
    pub points: [Vec3; 3],
    pub colors: [Color; 3],
    /// Emits light, so it should skip the sun and shade material.
    pub glow: bool,
}

/// Every triangle in the file's scene, in meters with positive Y up.
pub fn load(file: &[u8]) -> Result<Vec<Triangle>, String> {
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
    fn node(
        &self,
        id: usize,
        parent: Mat4,
        depth: u32,
        out: &mut Vec<Triangle>,
    ) -> Result<(), String> {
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
                self.primitive(part, place, out)?;
            }
        }
        for child in node.get("children").list() {
            self.node(child.index()?, place, depth + 1, out)?;
        }
        Ok(())
    }

    fn primitive(&self, part: &Json, place: Mat4, out: &mut Vec<Triangle>) -> Result<(), String> {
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

        let material = match part.get("material").index() {
            Ok(id) => self.doc.get("materials").at(id),
            Err(_) => &Json::Null,
        };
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
        for &[a, b, c] in order.as_chunks::<3>().0 {
            let point = |i: usize| points.get(i).copied().ok_or("an index is out of range");
            let pigment = |i: usize| colors.get(i).copied().ok_or("a color is missing");
            out.push(Triangle {
                points: [point(a)?, point(b)?, point(c)?],
                colors: [pigment(a)?, pigment(b)?, pigment(c)?],
                glow,
            });
        }
        Ok(())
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

enum Json {
    Null,
    Bool(bool),
    Number(f64),
    Text(String),
    List(Vec<Json>),
    Map(Vec<(String, Json)>),
}
impl Json {
    fn parse(text: &str) -> Result<Json, String> {
        let mut p = Parser { text, at: 0 };
        let value = p.value(0)?;
        // The chunk is padded with spaces.
        if p.peek().is_some() {
            return Err(p.error());
        }
        Ok(value)
    }
    fn get(&self, key: &str) -> &Json {
        match self {
            Json::Map(m) => m
                .iter()
                .find(|(k, _)| k == key)
                .map_or(&Json::Null, |(_, v)| v),
            _ => &Json::Null,
        }
    }
    fn list(&self) -> &[Json] {
        match self {
            Json::List(v) => v,
            _ => &[],
        }
    }
    fn at(&self, i: usize) -> &Json {
        self.list().get(i).unwrap_or(&Json::Null)
    }
    fn index(&self) -> Result<usize, String> {
        match self {
            Json::Number(n) if *n >= 0. && n.fract() == 0. && *n < 4e9 => Ok(*n as usize),
            _ => Err("expected a whole number".into()),
        }
    }
    fn floats(&self) -> Vec<f32> {
        self.list()
            .iter()
            .filter_map(|v| match v {
                Json::Number(n) => Some(*n as f32),
                _ => None,
            })
            .collect()
    }
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}
impl Parser<'_> {
    fn error(&self) -> String {
        format!("bad JSON near byte {}", self.at)
    }
    fn peek(&mut self) -> Option<u8> {
        let rest = &self.text.as_bytes()[self.at..];
        self.at += rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
        self.text.as_bytes().get(self.at).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == Some(c);
        self.at += usize::from(found);
        found
    }
    fn expect(&mut self, c: u8) -> Result<(), String> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(self.error())
        }
    }
    fn value(&mut self, depth: u32) -> Result<Json, String> {
        if depth > 64 {
            return Err("JSON is nested too deeply".into());
        }
        match self.peek().ok_or("the JSON ends early")? {
            b'{' => {
                self.at += 1;
                let mut map = vec![];
                while !self.eat(b'}') {
                    if !map.is_empty() {
                        self.expect(b',')?;
                    }
                    let key = self.string()?;
                    self.expect(b':')?;
                    map.push((key, self.value(depth + 1)?));
                }
                Ok(Json::Map(map))
            }
            b'[' => {
                self.at += 1;
                let mut list = vec![];
                while !self.eat(b']') {
                    if !list.is_empty() {
                        self.expect(b',')?;
                    }
                    list.push(self.value(depth + 1)?);
                }
                Ok(Json::List(list))
            }
            b'"' => Ok(Json::Text(self.string()?)),
            _ => {
                let rest = &self.text[self.at..];
                let end = rest
                    .find(|c: char| c == ',' || c == ']' || c == '}' || c.is_whitespace())
                    .unwrap_or(rest.len());
                let value = match &rest[..end] {
                    "null" => Json::Null,
                    "true" => Json::Bool(true),
                    "false" => Json::Bool(false),
                    number => Json::Number(number.parse().map_err(|_| self.error())?),
                };
                self.at += end;
                Ok(value)
            }
        }
    }
    /// Names are only compared with known keys, so escapes stay as written.
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let start = self.at;
        let bytes = self.text.as_bytes();
        while let Some(&c) = bytes.get(self.at) {
            if c == b'"' {
                self.at += 1;
                return Ok(self.text[start..self.at - 1].into());
            }
            self.at += if c == b'\\' { 2 } else { 1 };
        }
        Err("a string never ends".into())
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
    fn damaged_files_are_errors_not_crashes() {
        let good = include_bytes!("../../art/models/farm_animals/bee.glb");
        assert!(load(b"").is_err());
        assert!(load(b"not a model at all").is_err());
        for cut in (0..good.len()).step_by(997) {
            assert!(load(&good[..cut]).is_err(), "cut at {cut}");
        }
    }
}
