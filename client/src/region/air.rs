//! What hangs in a region's air: drifting motes and the glow around lamps.
use crate::geometry::Batch;
use crate::glb::Part;
use crate::look::Lamp;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// A spark, firefly or fleck of ash.
pub struct Mote {
    pub at: Vec3,
    pub size: f32,
    pub color: Color,
}

/// The art kit draws each mote as a small gem of eight faces.
pub fn motes(parts: &[Part]) -> Vec<Mote> {
    let mut out = vec![];
    for part in parts.iter().filter(|p| p.node.starts_with("motes_")) {
        for gem in part.triangles.as_chunks::<8>().0 {
            let points = gem.iter().flat_map(|t| t.points);
            let (lo, hi) = points.fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p), hi.max(p))
            });
            out.push(Mote {
                at: (lo + hi) * 0.5,
                size: (hi.y - lo.y) * 0.5,
                color: gem[0].colors[0],
            });
        }
    }
    out
}

fn faded(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// Motes near the walker, drifting and twinkling, each with a faint glow.
pub fn drift(motes: &[Mote], time: f32, eye: Vec3, view: Vec3) -> Batch {
    let mut batch = Batch::default();
    let right = view.cross(Vec3::Y).normalize();
    let up = right.cross(view);
    for (i, m) in motes.iter().enumerate() {
        let seed = i as f32 * 1.618;
        let sway = vec3(
            (time * 0.31 + seed).sin(),
            (time * 0.43 + seed * 2.3).sin() * 0.6,
            (time * 0.27 + seed * 4.1).cos(),
        );
        let p = m.at + sway * 0.35;
        let away = p.distance(eye);
        // Every third mote, and only the near ones: a few read as air, many as noise.
        if i % 3 != 0 || away > 34. || (p - eye).dot(view) < 0. {
            continue;
        }
        let pulse = 0.55 + 0.45 * (time * 1.7 + seed * 5.).sin();
        let size = m.size * (0.7 + 0.5 * pulse);
        let (u, v) = (right * size * 0.7, up * size * 1.5);
        for sign in [-1., 1.] {
            batch.face([p - u, p + u, p + sign * v], [faded(m.color, 0.9); 3]);
        }
        // A wider, fainter glow so each one reads from a distance.
        let halo = size * 4.5;
        let rim = |k: usize| {
            let a = k as f32 * TAU / 6.;
            p + (right * a.cos() + up * a.sin()) * halo
        };
        for k in 0..6 {
            batch.face(
                [p, rim(k), rim(k + 1)],
                [
                    faded(m.color, 0.22 * pulse),
                    faded(m.color, 0.),
                    faded(m.color, 0.),
                ],
            );
        }
    }
    batch
}

/// A soft disk of light around each lamp, facing the walker.
pub fn halos(lamps: &[Lamp], eye: Vec3, view: Vec3) -> Batch {
    let mut batch = Batch::default();
    let right = view.cross(Vec3::Y).normalize();
    let up = right.cross(view);
    for lamp in lamps {
        if (lamp.at - eye).dot(view) < -lamp.far {
            continue;
        }
        let c = Color::new(lamp.color.x, lamp.color.y, lamp.color.z, 1.);
        let r = (lamp.far * 0.2).clamp(0.6, 2.4);
        let rim = |k: usize, r: f32| {
            let a = k as f32 * TAU / 14.;
            lamp.at + (right * a.cos() + up * a.sin()) * r
        };
        let core = 0.3 * lamp.strength.min(1.2);
        for k in 0..14 {
            // Bright in the middle, falling away fast, then a long faint skirt.
            let (a, b, c0, c1) = (
                rim(k, r * 0.3),
                rim(k + 1, r * 0.3),
                rim(k, r),
                rim(k + 1, r),
            );
            batch.face(
                [lamp.at, a, b],
                [faded(c, core), faded(c, core * 0.35), faded(c, core * 0.35)],
            );
            batch.face(
                [a, c0, c1],
                [faded(c, core * 0.35), faded(c, 0.), faded(c, 0.)],
            );
            batch.face(
                [a, c1, b],
                [faded(c, core * 0.35), faded(c, 0.), faded(c, core * 0.35)],
            );
        }
    }
    batch
}
