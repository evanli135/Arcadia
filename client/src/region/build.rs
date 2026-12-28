//! Turns a region's model and settings into a scene to draw and walk in.
use super::layout::{self, Kind};
use super::{Settings, air, read};
use crate::geometry::*;
use crate::look::{Clouds, Fog, Lamp, Look, Tone};
use crate::onkeion::light;
use crate::scene::Scene;
use macroquad::prelude::*;

fn paint(c: Color) -> Vec3 {
    vec3(c.r, c.g, c.b)
}
fn hex(c: Vec3) -> u32 {
    let [r, g, b] = (c.clamp(Vec3::ZERO, Vec3::ONE) * 255.).round().to_array();
    u32::from_be_bytes([0, r as u8, g as u8, b as u8])
}

/// A region's light, built from the few colors its settings give.
fn look(s: &Settings) -> Look {
    let [top, middle, horizon] = s.sky.map(paint);
    let (sun, ambient, bounce) = (paint(s.sun_color), paint(s.ambient), paint(s.bounce));
    // Distant ground should melt into the sky just above the horizon.
    let air = horizon.lerp(middle, 0.2);
    let mut look = Look {
        sun: s.sun,
        sun_at: s.sun_at,
        // Sunlight in the sun's own color, shade in the color of the sky's
        // light with a little thrown back up by the ground. Never grey.
        lit: Tone {
            scale: sun * 1.06,
            lift: bounce * 0.03,
        },
        half: Tone {
            scale: sun.lerp(ambient, 0.55),
            lift: ambient * 0.04 + bounce * 0.02,
        },
        shade: Tone {
            scale: ambient,
            lift: ambient * 0.05 + bounce * 0.03,
        },
        shade_fill: bounce * 0.07,
        lamps: s
            .lamps
            .iter()
            .map(|l| Lamp {
                at: l.at,
                color: paint(l.color),
                near: l.reach * 0.06,
                far: l.reach,
                strength: l.strength * 0.62,
                tight: true,
            })
            .collect(),
        lamp_paint: 0.75,
        warmth: None,
        haze: None,
        fog: Some(Fog {
            color: air,
            start: s.fog.0,
            end: s.fog.1,
            most: 0.86,
            mist: s.mist * 0.6,
            mist_top: 3.2,
        }),
        fov: s.fov,
        clear: hex(air),
        casts: |p| p.x.abs().max(p.z.abs()) <= 42.,
        shadow_width: 88.,
        ..Look::default()
    };
    look.sky.top = hex(top);
    look.sky.middle = hex(middle);
    look.sky.horizon = hex(horizon);
    look.sky.zenith = top * 0.72;
    look.sky.halo = hex(sun.lerp(horizon, 0.3));
    look.sky.halo_most = if s.sun_disk > 0. { 1.1 } else { 0.4 };
    look.sky.disk = s.sun_disk;
    look.sky.lyra = false;
    look.sky.stars = s.stars;
    look.sky.clouds = s.cloud.map(|[shaded, lit]| {
        let (shaded, lit) = (paint(shaded), paint(lit));
        Clouds {
            low: shaded.lerp(lit, 0.45),
            high: shaded,
            edge: shaded.lerp(lit, 0.8),
            rim: lit,
        }
    });
    look
}

/// Plants light enough to move in the wind.
const SWAYS: &[&str] = &[
    "grass",
    "fern",
    "reeds",
    "asphodel",
    "clover",
    "poppy_",
    "crocus_",
    "iris_",
    "hyacinth_",
    "moonflower_",
    "sage_",
    "mint_",
    "thyme_",
    "oregano_",
    "wheat_",
    "ambrosial_wheat_",
];

pub fn build(name: &str) -> Result<Scene, String> {
    let (settings, parts) = read(name)?;
    let field = layout::field(&settings, &parts);
    let mut look = look(&settings);
    let sun = look.sun.normalize();
    let (mut mesh, mut backdrop, mut glow) = (Batch::default(), Batch::default(), Batch::default());
    // Small plants go in their own batches so they can be left out far away.
    let (mut plants, mut plant_glow) = (Batch::default(), Batch::default());
    let (mut water, mut wet) = (Vec3::ZERO, 0.);
    let mut people: Vec<(String, Vec3)> = vec![];
    for part in &parts {
        if part.node.starts_with("god_") && !people.iter().any(|p| p.1 == part.origin) {
            people.push((part.node.clone(), part.origin));
        }
        let kind = layout::kind(part);
        // The breeze shader bends a point by its first UV and times it by the
        // second, so a whole plant leans together and its tip moves most.
        let sways = SWAYS.iter().any(|s| part.node.starts_with(s));
        let phase = part.origin.x * 0.91 + part.origin.z * 0.54;
        let bend = |p: Vec3| {
            let lift = ((p.y - part.origin.y) * 0.8).clamp(0., 1.1);
            vec2(if sways { lift } else { 0. }, phase)
        };
        if part.node.starts_with("motes_") {
            continue;
        }
        for t in &part.triangles {
            match kind {
                Kind::Sun => {}
                _ if t.glow && sways => {
                    plant_glow.moving_face(t.points, t.colors, t.points.map(bend))
                }
                _ if t.glow => glow.face(t.points, t.colors),
                Kind::Backdrop => backdrop.lit(t.points, t.colors, sun),
                Kind::Water => {
                    // A negative first UV makes a face shimmer instead.
                    // Long, slow bands of light rather than a glitter.
                    let phase = t.points.map(|p| vec2(-1., p.x * 0.85 + p.z * 1.3));
                    mesh.moving_face(t.points, t.colors, phase);
                    water += paint(t.colors[0]);
                    wet += 1.;
                }
                _ if sways => plants.lit_moving(t.points, t.colors, sun, t.points.map(bend)),
                _ => mesh.lit(t.points, t.colors, sun),
            }
        }
    }
    if wet > 0. {
        let deep = water / wet;
        look.water = [deep * 0.82, deep.lerp(Vec3::ONE, 0.5)];
    }
    let shadows = light::bake(&mut mesh, &look);
    let mut sky = Batch::default();
    light::dome(&mut sky, &look);
    light::sun_disk(&mut sky, &look);

    let aim = settings.look - settings.eye;
    let facing = (aim.x.atan2(-aim.z), aim.y.atan2(aim.x.hypot(aim.z)));
    // Squares of 16 m keep each one small against a view some 100 m deep.
    let (mut tiles, mut glow_tiles) = (Tiles::default(), Tiles::default());
    tiles.add(mesh, 16., false);
    tiles.add(plants, 16., true);
    glow_tiles.add(glow, 16., false);
    glow_tiles.add(plant_glow, 16., true);
    // Past most of the fog a tuft of grass no longer shows.
    let detail = (settings.fog.1 * 0.7).clamp(42., 80.);
    Ok(Scene {
        field,
        mesh: Batch::default(),
        tiles,
        glow_tiles,
        detail,
        backdrop,
        glow: Batch::default(),
        motes: air::motes(&parts),
        people,
        movers: vec![],
        sky,
        shadows,
        look,
        facing,
        home: false,
        name: settings.name,
    })
}
