use crate::geometry::*;
use macroquad::prelude::*;
use std::f32::consts::TAU;
pub fn sky() -> Batch {
    let mut m = Batch::default();
    let sun = SUN.normalize();
    let sample = |i: i32, j: i32| {
        let h = j as f32 * 0.025;
        let d = dir(i as f32 * TAU / 192.) * h.cos() + Vec3::Y * h.sin();
        let cloud = h + 0.025 * (d.x * 9. + d.z * 4.).sin() + 0.012 * (d.x * 22.).cos();
        let dusk = mix(rgb(0xffb352), rgb(0xff719b), (cloud * 4.2).clamp(0., 1.));
        let base = mix(dusk, rgb(0x367fd5), ((cloud - 0.22) * 2.6).clamp(0., 1.));
        let r = d.distance(sun);
        (
            d * 185.,
            mix(base, rgb(0xffdd70), ((-r * 4.8).exp() * 1.32).min(1.)),
        )
    };
    for i in 0..192 {
        for j in -6..64 {
            let (a, b, c, d) = (
                sample(i, j),
                sample(i + 1, j),
                sample(i + 1, j + 1),
                sample(i, j + 1),
            );
            m.face([a.0, b.0, c.0], [a.1, b.1, c.1]);
            m.face([a.0, c.0, d.0], [a.1, c.1, d.1]);
        }
    }
    super::heavens::olympus(&mut m);

    for i in 0..9 {
        let a = i as f32;
        let center = vec3(1. + a * 2.3, 35. + (a * 0.75).cos() * 2., -110.);
        let wing = 0.9 + 0.45 * (a * 2.).sin();
        for sign in [-1., 1.] {
            let tip = center + Vec3::X * sign * wing + Vec3::Y * 0.36;
            m.face([center, tip, center + Vec3::Y * 0.22], [rgb(0x745560); 3]);
        }
    }
    let (u, v) = sun.any_orthonormal_pair();
    let edge = |i: i32| {
        let t = i as f32 * TAU / 48.;
        sun * 160. + 6. * (u * t.cos() + v * t.sin())
    };
    // Fine solar crown, echoing the sun disk over Demeter's columns.
    let radial = |angle: f32| u * angle.cos() + v * angle.sin();
    for i in 0..32 {
        let angle = i as f32 * TAU / 32.;
        let center = sun * 161.;
        let at = |r: f32, t: f32| center + radial(t) * r;
        let ivory = rgb(0xfff4ac);
        m.face(
            [
                at(7.8, angle - 0.025),
                at(7.8, angle + 0.025),
                at(
                    if i % 4 == 0 {
                        13.8
                    } else if i % 2 == 0 {
                        11.2
                    } else {
                        9.3
                    },
                    angle,
                ),
            ],
            [ivory, ivory, rgb(0xffdf85)],
        );
        m.quad(
            at(7.0, angle),
            at(7.18, angle),
            at(7.18, angle + TAU / 32.),
            at(7., angle + TAU / 32.),
            ivory,
        );
    }
    for i in 0..48 {
        m.face([sun * 160., edge(i), edge(i + 1)], [rgb(0xfffbd4); 3]);
    }
    m
}
pub const SUN: Vec3 = vec3(0.35, 0.28, -1.);
pub const MAP_SIZE: usize = 2048;
pub const MAP_WIDTH: f32 = 120.;
pub fn slope() -> Vec2 {
    vec2(SUN.x, SUN.z) / SUN.y
}

// Store the highest surface along each ray. Sample at pixel centers.
pub fn bake(scene: &mut Batch) -> Texture2D {
    const N: usize = MAP_SIZE;
    let ray = slope();
    let mut depth = vec![-8.; N * N];
    let project = |p: Vec3| {
        (vec2(p.x, p.z) - ray * p.y) * (N as f32 / MAP_WIDTH) + Vec2::splat((N as f32 - 1.) * 0.5)
    };
    for m in &scene.0 {
        for t in m.vertices.as_chunks::<3>().0 {
            // Distant scenery and moving grass should not cast static shadows.
            if t.iter().any(|v| v.uv.x != 0.)
                || t.iter().all(|v| {
                    v.position.x.abs() > 32.
                        || !(-55. ..=32.).contains(&v.position.z)
                        || v.position.z <= hill_game::walk::crag_foot(v.position.x) + 0.1
                })
            {
                continue;
            }
            let [a, b, c] = [0, 1, 2].map(|i| project(t[i].position));
            let lo = a.min(b).min(c).floor().max(Vec2::ZERO).as_uvec2();
            let hi = a
                .max(b)
                .max(c)
                .ceil()
                .min(Vec2::splat((N - 1) as f32))
                .as_uvec2();
            let det = (b - a).perp_dot(c - a);
            if det.abs() < 0.01 {
                continue;
            }
            for y in lo.y..=hi.y {
                for x in lo.x..=hi.x {
                    let q = vec2(x as f32, y as f32) - a;
                    let u = q.perp_dot(c - a) / det;
                    let v = (b - a).perp_dot(q) / det;
                    if u.min(v) >= 0. && u + v <= 1. {
                        let h = t[0].position.y * (1. - u - v)
                            + t[1].position.y * u
                            + t[2].position.y * v;
                        let s = &mut depth[y as usize * N + x as usize];
                        *s = h.max(*s);
                    }
                }
            }
        }
    }
    for m in &mut scene.0 {
        for v in &mut m.vertices {
            let mut col = Color::from(v.color);
            let glow = (1. - v.position.distance(vec3(-3., 3., -12.5)) / 5.5).max(0.);
            col = mix(col, rgb(0xffce63), glow * glow * 0.82);
            v.color = mix(
                col,
                rgb(0xffabb8),
                ((v.position.length() - 15.) / 95.).clamp(
                    0.,
                    if v.position.z < -32. && v.position.x.abs() < 55. {
                        0.11
                    } else if v.position.x < -52. {
                        0.22
                    } else {
                        0.72
                    },
                ),
            )
            .into();
        }
    }

    let mut bytes = Vec::with_capacity(N * N * 4);
    for h in depth {
        // Two channels encode height in millimeters, with an 8 m offset.
        let [hi, lo] = (((h + 8.) * 1000.).round() as u16).to_be_bytes();
        bytes.extend_from_slice(&[hi, lo, 0, 255]);
    }
    let map = Texture2D::from_rgba8(N as u16, N as u16, &bytes);
    map.set_filter(FilterMode::Nearest);
    map
}
