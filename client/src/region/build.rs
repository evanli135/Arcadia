//! Turns a region's model and settings into a scene to draw and walk in.
use super::layout::{self, Kind};
use super::{Settings, read};
use crate::geometry::*;
use crate::look::Look;
use crate::onkeion::light;
use crate::scene::Scene;
use macroquad::prelude::*;

fn look(s: &Settings) -> Look {
    let mut look = Look {
        sun: s.sun,
        sun_at: s.sun_at,
        lamps: vec![],
        warmth: None,
        fov: s.fov,
        clear: 0,
        haze: None,
        casts: |p| p.x.abs().max(p.z.abs()) <= 42.,
        shadow_width: 88.,
        ..Look::default()
    };
    look.sky.top = hex(s.sky[0]);
    look.sky.middle = hex(s.sky[1]);
    look.sky.horizon = hex(s.sky[2]);
    look.sky.disk = s.sun_disk;
    look.sky.lyra = false;
    look.sky.stars = s.stars;
    look.clear = look.sky.horizon;
    look
}
fn hex(c: Color) -> u32 {
    let [r, g, b, _]: [u8; 4] = c.into();
    u32::from_be_bytes([0, r, g, b])
}

pub fn build(name: &str) -> Result<Scene, String> {
    let (settings, parts) = read(name)?;
    let field = layout::field(&settings, &parts);
    let mut look = look(&settings);
    let sun = look.sun.normalize();
    let (mut mesh, mut backdrop, mut glow) = (Batch::default(), Batch::default(), Batch::default());
    let (mut water, mut wet) = (Vec3::ZERO, 0.);
    for part in &parts {
        let kind = layout::kind(part);
        for t in &part.triangles {
            match kind {
                Kind::Sun => {}
                _ if t.glow => glow.face(t.points, t.colors),
                Kind::Backdrop => backdrop.lit(t.points, t.colors, sun),
                Kind::Water => {
                    // The breeze shader shimmers faces whose first UV is negative.
                    let phase = t.points.map(|p| vec2(-1., p.x * 3. + p.z * 4.));
                    mesh.moving_face(t.points, t.colors, phase);
                    water += t.colors[0].to_vec().truncate();
                    wet += 1.;
                }
                _ => mesh.lit(t.points, t.colors, sun),
            }
        }
    }
    if wet > 0. {
        let deep = water / wet;
        look.water = [deep, deep.lerp(Vec3::ONE, 0.6)];
    }
    let shadows = light::bake(&mut mesh, &look);
    let mut sky = Batch::default();
    light::dome(&mut sky, &look);
    light::sun_disk(&mut sky, &look);

    let aim = settings.look - settings.eye;
    let facing = (aim.x.atan2(-aim.z), aim.y.atan2(aim.x.hypot(aim.z)));
    Ok(Scene {
        field,
        mesh,
        backdrop,
        glow,
        sky,
        shadows,
        look,
        facing,
        home: false,
        name: settings.name,
    })
}
