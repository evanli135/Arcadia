//! The eight regions beyond Onkeion. Each is a scene in art/regions with a
//! settings file beside it, both written by art/blender/export_models.py.
mod build;
mod layout;
use crate::json::Json;
pub use build::build;
use macroquad::prelude::*;
use std::path::PathBuf;

pub const NAMES: [&str; 8] = [
    "silverwood",
    "black_crag",
    "ladon_waters",
    "singing_hills",
    "asphodel_vale",
    "sunless_garden",
    "red_fallow",
    "thelpusa",
];

// The light settings below are read once each region has its own look.
#[allow(dead_code)]
pub struct LampSetting {
    pub at: Vec3,
    pub color: Color,
    pub reach: f32,
    pub strength: f32,
}

/// What a region's model leaves out: where to stand, and its light and air.
#[allow(dead_code)]
pub struct Settings {
    pub name: String,
    pub title: String,
    /// Where the art kit's camera stands and what it looks at.
    pub eye: Vec3,
    pub look: Vec3,
    /// Vertical field of view in radians.
    pub fov: f32,
    /// The ground reaches this far from the middle on x and z.
    pub half_width: f32,
    pub landmark: Vec3,
    /// Sky colors from overhead down to the horizon.
    pub sky: [Color; 3],
    pub stars: f32,
    /// Shaded and lit cloud colors, for regions that have clouds.
    pub cloud: Option<[Color; 2]>,
    /// Direction the light comes from, and where the sun is seen.
    pub sun: Vec3,
    pub sun_at: Vec3,
    /// Angular radius of the visible sun. Zero means none.
    pub sun_disk: f32,
    pub sun_color: Color,
    /// Light in the shade, and light thrown back up by the ground.
    pub ambient: Color,
    pub bounce: Color,
    /// Fog starts and ends at these distances. Mist pools near the ground.
    pub fog: (f32, f32),
    pub mist: f32,
    pub lamps: Vec<LampSetting>,
}

fn color(j: &Json) -> Result<Color, String> {
    let text = j.text()?;
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6);
    let hex = hex.and_then(|h| u32::from_str_radix(h, 16).ok());
    Ok(Color::from_hex(
        hex.ok_or_else(|| format!("{text} is not a color"))?,
    ))
}
fn point(j: &Json) -> Result<Vec3, String> {
    <[f32; 3]>::try_from(j.floats())
        .map(Vec3::from)
        .map_err(|_| "expected three numbers".to_string())
}

fn named<T>(r: Result<T, String>, key: &str) -> Result<T, String> {
    r.map_err(|e| format!("{key}: {e}"))
}

impl Settings {
    pub fn parse(text: &str) -> Result<Self, String> {
        let doc = Json::parse(text)?;
        for key in ["name", "eye", "look", "landmark", "sky", "sun", "fog"] {
            if matches!(doc.get(key), Json::Null) {
                return Err(format!("{key} is missing"));
            }
        }
        let (sky, sun, fog) = (doc.get("sky"), doc.get("sun"), doc.get("fog"));
        let cloud = match sky.get("cloud") {
            Json::Null => None,
            c => Some([
                named(color(c.get("shaded")), "cloud shaded")?,
                named(color(c.get("lit")), "cloud lit")?,
            ]),
        };
        let mut lamps = vec![];
        for l in doc.get("lamps").list() {
            lamps.push(LampSetting {
                at: named(point(l.get("at")), "lamp at")?,
                color: named(color(l.get("color")), "lamp color")?,
                reach: named(l.get("reach").number(), "lamp reach")?,
                strength: named(l.get("strength").number(), "lamp strength")?,
            });
        }
        let direction = |key: &str| -> Result<Vec3, String> {
            let d = named(point(sun.get(key)), key)?;
            d.try_normalize().ok_or(format!("{key} has no length"))
        };
        Ok(Self {
            name: named(doc.get("name").text(), "name")?.into(),
            title: named(doc.get("title").text(), "title")?.into(),
            eye: named(point(doc.get("eye")), "eye")?,
            look: named(point(doc.get("look")), "look")?,
            fov: named(doc.get("fov_degrees").number(), "fov_degrees")?.to_radians(),
            half_width: named(doc.get("half_width").number(), "half_width")?,
            landmark: named(point(doc.get("landmark").get("at")), "landmark")?,
            sky: [
                named(color(sky.get("top")), "sky top")?,
                named(color(sky.get("middle")), "sky middle")?,
                named(color(sky.get("horizon")), "sky horizon")?,
            ],
            stars: named(sky.get("stars").number(), "stars")?,
            cloud,
            sun: direction("direction")?,
            sun_at: direction("seen_at")?,
            sun_disk: named(sun.get("disk_radians").number(), "disk_radians")?,
            sun_color: named(color(sun.get("color")), "sun color")?,
            ambient: named(color(doc.get("ambient")), "ambient")?,
            bounce: named(color(doc.get("bounce")), "bounce")?,
            fog: (
                named(fog.get("start").number(), "fog start")?,
                named(fog.get("end").number(), "fog end")?,
            ),
            mist: named(fog.get("mist").number(), "mist")?,
            lamps,
        })
    }
}

/// The folder with the region files: beside the program when it ships with
/// one, otherwise the checkout this was built from.
pub fn folder() -> PathBuf {
    let near = PathBuf::from("art/regions");
    if near.is_dir() {
        near
    } else {
        PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../art/regions"))
    }
}

/// A region's settings and the parts of its model.
pub fn read(name: &str) -> Result<(Settings, Vec<crate::glb::Part>), String> {
    let settings = settings(name)?;
    let path = folder().join(format!("{name}.glb"));
    let file = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let parts = crate::glb::parts(&file).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((settings, parts))
}

pub fn settings(name: &str) -> Result<Settings, String> {
    if !NAMES.contains(&name) {
        return Err(format!(
            "there is no region called {name}. Try one of: {}",
            NAMES.join(", ")
        ));
    }
    let path = folder().join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Settings::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_settings_load() {
        for name in NAMES {
            let s = settings(name).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(s.name, name);
            assert!(!s.title.is_empty());
            assert!((0.8..1.4).contains(&s.fov), "{name} fov {}", s.fov);
            assert!(s.fog.0 < s.fog.1);
            assert!(s.half_width >= 40.);
            // The light comes from above, and the art camera faces north.
            assert!(s.sun.y > 0.1, "{name} sun {}", s.sun);
            assert!(s.look.z < s.eye.z);
            for p in [s.eye, s.landmark] {
                assert!(p.x.abs().max(p.z.abs()) < s.half_width, "{name} {p}");
            }
            assert!(s.lamps.len() <= crate::look::LAMPS, "{name} lamps");
            assert!(s.lamps.iter().all(|l| l.reach > 0. && l.strength > 0.));
        }
    }

    #[test]
    fn silverwood_keeps_its_values() {
        let s = settings("silverwood").unwrap();
        assert_eq!(s.eye, vec3(0.8, 1.8, 22.));
        assert_eq!(s.landmark, vec3(1.6, 0., -13.));
        assert_eq!(s.fog, (12., 62.));
        assert_eq!(s.mist, 0.75);
        assert!(s.cloud.is_none() && s.sun_disk == 0.);
        assert_eq!(s.lamps.len(), 2);
        assert_eq!(s.sky[2], Color::from_hex(0x7ad0e0));
    }

    #[test]
    fn bad_settings_are_errors() {
        assert!(Settings::parse("").is_err());
        assert!(Settings::parse("{}").is_err());
        assert!(settings("atlantis").is_err());
        let good = std::fs::read_to_string(folder().join("thelpusa.json")).unwrap();
        assert!(Settings::parse(&good.replace("#FF8A7A", "pink")).is_err());
    }
}
