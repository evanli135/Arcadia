mod crag;
pub mod heavens;
pub mod life;
pub mod light;
mod residents;
mod village;
use crate::geometry::*;
use crate::look::Look;
use crate::scene::Scene;
use hill_game::walk::{Field, ground, path};
use macroquad::prelude::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
fn base(x: f32, z: f32) -> Vec3 {
    vec3(x, ground(x, z), z)
}
fn road(x: f32, z: f32) -> f32 {
    (x - path(z)).abs().min((z + 2. + 0.22 * x).abs() * 1.23) + (-z - 40.).max(0.) * 0.24
}
fn beach(x: f32, z: f32) -> f32 {
    let edge = -14.8 + 0.65 * (z * 0.62).sin() + 0.42 * (z * 1.26).cos();
    (edge - x + 0.5).clamp(0., 1.)
}
fn land(m: &mut Batch) {
    let point = |i: i32, j: i32| {
        let x = if i == -48 {
            hill_game::ladon::BANK
        } else {
            i as f32 * 0.4
        };
        let z = j as f32 * 0.4;
        let p = base(x, z);
        let t = (road(x, z) - 1.05 + 0.11 * (x * 4. + z * 2.).sin()).clamp(0., 1.);
        let grass = mix(
            rgb(0x829847),
            rgb(0xc5bf56),
            0.5 + 0.5 * (x * 0.7 + z * 0.6).sin(),
        );
        let sand = mix(
            rgb(0xbf8759),
            rgb(0xffdb93),
            ((x + 19.) * 0.8).clamp(0., 1.),
        );
        (p, mix(mix(rgb(0xe9a46d), grass, t), sand, beach(x, z)))
    };
    for i in -48..80 {
        let rows = if i < -22 { -275..275 } else { -150..110 };
        for j in rows {
            let (a, b, c, d) = (
                point(i, j),
                point(i + 1, j),
                point(i + 1, j + 1),
                point(i, j + 1),
            );
            m.face([a.0, b.0, c.0], [a.1, b.1, c.1]);
            m.face([a.0, c.0, d.0], [a.1, c.1, d.1]);
        }
    }
    for i in 0..48 {
        let a = dir(i as f32 * 0.131);
        let offset = if a.x < -0.30 {
            X * 60.
        } else {
            X * a.x.min(0.) * 75.
        } + Z * (-a.z - 0.45).max(0.) * 103.;
        m.crown(
            a * (if a.x < -0.31 { 83. } else { 55. } + rnd() * 12.) - offset - Y * 3.,
            vec3(19., 9. + rnd() * 15., 18.),
            if i % 2 == 0 { 0x985caf } else { 0x624198 },
        );
        m.crown(
            a * (if a.x < -0.31 { 72. } else { 39. }) - offset - Y * 3.,
            vec3(13., 6. + rnd() * 6., 11.),
            0x41675d,
        );
    }
    // Leave the channel open between two rocky headlands.
    for sign in [-1., 1.] {
        for i in 0..9 {
            let x = -18. - i as f32 * 5.;
            m.crown(
                vec3(x, 0., sign * (94. + rnd() * 6.)),
                vec3(7., 5. + rnd() * 7., 9.),
                0x655777,
            );
        }
    }
    m.block(vec3(-65., -2., 0.), vec3(21., 3., 220.), 0x827261);
    m.block(vec3(-64., -0.52, 0.), vec3(17., 0.38, 220.), 0x89a94a);
    for i in 0..245 {
        let z = i as f32 * 0.86 - 105.;
        let a = vec3(-56. - rnd() * 6., -0.5, z);
        m.crown(a + Z * 0.3, vec3(1.5, 0.6 + rnd(), 1.3), 0x857c82);
        let h = 3. + rnd() * 5.;
        m.rod(a, a + Y * h, 0.24, 0.11, 0x733e34);
        m.crown(
            a + Y * h,
            vec3(1.6, h * 0.76, 1.5),
            if i % 3 == 0 { 0x437e70 } else { 0x285f60 },
        );
    }
}
fn tree(m: &mut Batch, f: &mut Field, x: f32, z: f32, pine: bool) {
    let p = base(x, z);
    f.add(x, z, 0.6, 0.6);
    let h = 2.2 + rnd() * 1.4;
    m.rod(p - Y * 0.4, p + Y * h, 0.32, 0.15, 0x72412a);
    if pine {
        m.crown(p + Y * (h + 0.9), vec3(0.98, h + 1.4, 0.98), 0x207260);
    } else {
        for i in 0..6 {
            let q = p + dir(i as f32 * 1.05) * (1. + rnd()) + Y * (h + rnd());
            m.rod(p + Y * h * 0.52, q, 0.16, 0.05, 0x673a32);
            m.crown(
                q,
                vec3(1.6, 1.1, 1.5),
                if i % 2 == 0 { 0x67a440 } else { 0x39905b },
            );
            for _ in 0..6 {
                m.crown(
                    q + dir(rnd() * std::f32::consts::TAU) * 1.18 + Y * (rnd() - 0.45),
                    vec3(0.62, 0.56, 0.63),
                    0x849941,
                );
            }
        }
    }
}
fn meadow(m: &mut Batch, count: usize, south: f32, depth: f32) {
    for _ in 0..count {
        let x = rnd() * 42. - 18.;
        let z = rnd() * depth + south - depth;
        let p = base(x, z);
        if beach(x, z) > rnd() {
            if rnd() < 0.06 {
                m.crown(p, vec3(0.115, 0.055, 0.09), 0xe0ad7c);
            }
            continue;
        }
        if road(x, z) < 1.2 + rnd() * 0.55 {
            if rnd() < 0.09 {
                m.crown(p, vec3(0.085, 0.033, 0.062), 0xdca775);
            }
            continue;
        }
        let wheat = x > 3.5 && x < 13. && z > 1. && z < 8.;
        let h = if wheat {
            0.52 + rnd() * 0.28
        } else {
            0.11 + 0.35 * rnd()
        };
        let tip = vec2(h, x * 0.91 + z * 0.54);
        let rooted = [Vec2::ZERO, Vec2::ZERO, tip];
        let c = if wheat {
            rgb(0xffca56)
        } else {
            mix(rgb(0x2d9557), rgb(0xbabb40), rnd())
        };
        for i in 0..3 {
            let v = dir(i as f32 * 2.1 + x);
            let a = p + v * 0.057 - Y * 0.035;
            m.moving_face(
                [a - v * 0.037, a + v * 0.037, a + Y * h + v * 0.13],
                [tint(c, 0.53), tint(c, 0.75), tint(c, 1.25)],
                rooted,
            );
        }
        if wheat || rnd() < 0.11 {
            let q = p + Y * h + X * (0.13 * (x * 3. + z).sin());
            for v in [X, Z] {
                m.moving_face(
                    [p - Y * 0.03 - v * 0.013, p - Y * 0.03 + v * 0.013, q],
                    [c; 3],
                    rooted,
                );
            }
            if wheat {
                for i in 0..5 {
                    let a = q + Y * (i as f32 * 0.028 - 0.05);
                    let v = dir(i as f32 * 2.4 + x) * 0.038;
                    m.moving_face(
                        [a - v * 0.4, a + v, a + Y * 0.086 + v * 1.25],
                        [rgb(0xe89929), rgb(0xffcb51), rgb(0xfff39d)],
                        [tip; 3],
                    );
                }
            } else {
                let col = rgb([0xfff6ca, 0xffae22, 0xef4728, 0xab6dda][rand::gen_range(0, 4)]);
                for i in 0..5 {
                    let v = dir(i as f32 * 1.257 + x) * 0.065 + Y * 0.038;
                    let w = v.cross(Y) * 0.55;
                    m.moving_face(
                        [q, q + v - w, q + v + w],
                        [rgb(0xffaf39), col, col],
                        [tip; 3],
                    );
                }
            }
        }
    }
}
/// Olympus on the northern horizon and a skein of birds.
fn sky(look: &Look) -> Batch {
    let mut m = Batch::default();
    light::dome(&mut m, look);
    heavens::olympus(&mut m);
    for i in 0..9 {
        let a = i as f32;
        let center = vec3(1. + a * 2.3, 35. + (a * 0.75).cos() * 2., -110.);
        let wing = 0.9 + 0.45 * (a * 2.).sin();
        for sign in [-1., 1.] {
            let tip = center + Vec3::X * sign * wing + Vec3::Y * 0.36;
            m.face([center, tip, center + Vec3::Y * 0.22], [rgb(0x745560); 3]);
        }
    }
    light::sun_disk(&mut m, look);
    m
}
pub fn build(pantheon: bool) -> Scene {
    let look = Look::default();
    rand::srand(82);
    let mut f = Field::default();
    let mut m = Batch::default();
    land(&mut m);
    solids(&mut m, &mut f);
    let (glow, mut movers) = residents::place(&mut m, &mut f, pantheon);
    wall(&mut m, &f);
    // Those who move cast their shadows from where they stand at rest.
    let mut casters = vec![&mut m];
    casters.extend(movers.iter_mut().map(|v| &mut v.lit));
    let shadows = light::bake_all(&mut casters, &look);
    Scene {
        field: f,
        mesh: m,
        backdrop: Batch::default(),
        tiles: Tiles::default(),
        glow_tiles: Tiles::default(),
        detail: 0.,
        motes: vec![],
        people: vec![],
        movers,
        glow,
        sky: sky(&look),
        shadows,
        look,
        facing: (-0.18, -0.045),
        home: true,
        name: "onkeion".into(),
    }
}
/// Buildings, trees, crops and vessels.
/// The wall along the east side, just past where a walker can go, with its
/// gateway where the road to Asphodel Vale leaves. The doors are drawn by the
/// story, since they open and shut.
fn wall(m: &mut Batch, f: &Field) {
    use gate::EAST;
    let (_, gate) = hill_game::atlas::exit(f, hill_game::atlas::Side::East);
    let (stone, dark) = (0xc9b8a8, 0xa8968c);
    let foot = |z: f32| base(EAST, z);
    // Courses of stone in 2 m lengths, with a merlon on every other one.
    let mut z = -38.;
    let mut course = 0;
    while z < 24. {
        course += 1;
        let mid = z + 1.;
        z += 2.;
        if (mid - gate).abs() < 2.6 {
            continue;
        }
        let at = foot(mid);
        let tall = 3.3 + 0.12 * (mid * 0.9).sin();
        let color = if course % 3 == 0 { dark } else { stone };
        m.block(
            at + Y * (tall * 0.5 - 0.4),
            vec3(0.9, tall + 0.8, 2.02),
            color,
        );
        if course % 2 == 0 {
            m.block(at + Y * (tall + 0.3), vec3(0.9, 0.6, 1.0), stone);
        }
    }
    // Two towers and a lintel frame the gate. The doors stand open, outward.
    let at = foot(gate);
    for side in [-1., 1.] {
        let tower = at + Z * side * 2.5;
        m.block(tower + Y * 2.3, vec3(1.7, 5.6, 1.7), stone);
        m.block(tower + Y * 5.3, vec3(2.0, 0.5, 2.0), dark);
        m.block(tower + Y * 5.8, vec3(0.7, 0.6, 0.7), 0xffc83d);
    }
    m.block(at + Y * 3.9, vec3(1.1, 0.9, 3.4), dark);
    m.block(at + Y * 4.5, vec3(0.5, 0.35, 1.2), 0xffc83d);
}

fn solids(m: &mut Batch, f: &mut Field) {
    for (x, z) in [(-7., -5.), (7., -8.), (12., -15.), (-9., 11.), (10., 15.)] {
        village::house(m, f, x, z);
    }
    village::shrine(m, f);
    for (x, z) in [
        (-3.4, 4.),
        (6.8, 9.),
        (-12., -8.),
        (15., 0.),
        (-8., 18.),
        (4., -16.),
        (-10., 4.),
        (13., 8.),
    ] {
        tree(m, f, x, z, false);
    }
    for i in 0..68 {
        let p = dir(i as f32 * 0.093) * (23. + rnd() * 5.);
        if p.x > -14. {
            if p.z < -18. && p.x.abs() < 14. {
                // Frame the pasture without closing the northern trail.
                let x = p.x.signum() * (11. + 2. * (p.x * 1.4).sin());
                tree(m, f, x, -32. + p.x.abs() * 0.85, true);
            } else {
                tree(m, f, p.x, p.z, true);
            }
        }
    }
    for i in 0..18 {
        let x = -14.4 + rnd() * 1.5;
        let z = i as f32 * 2.6 - 22.;
        if (z - 1.45).abs() > 1.5 && (z - 5.6).abs() > 1.7 {
            tree(m, f, x, z, i % 5 != 0);
        }
    }
    for i in 0..9 {
        let a = base(3.5 + i as f32 * 1.15, 0.9);
        m.rod(a - Y * 0.2, a + Y * 0.88, 0.075, 0.06, 0x915430);
        if i < 8 {
            let b = base(a.x + 1.15, 0.9);
            for h in [0.34, 0.68] {
                m.rod(a + Y * h, b + Y * h, 0.05, 0.05, 0xaf7540);
            }
        }
    }
    f.add(8.1, 0.9, 9.35, 0.15);
    meadow(m, 24000, 24., 48.);
    // Clay vessels beside the cottage.
    for (x, z, h) in [(-4.5, -2.1, 0.72), (-5.2, -1.96, 0.48), (5.1, -5.1, 0.82)] {
        let p = base(x, z);
        for (a, b, r, s, c) in [
            (0., 0.5, 0.21, 0.39, 0xb44729),
            (0.5, 0.58, 0.39, 0.39, 0x4c3030),
            (0.58, 0.83, 0.39, 0.19, 0xe57c3b),
            (0.83, 1., 0.19, 0.21, 0x9e4329),
        ] {
            m.rod(p + Y * a * h, p + Y * b * h, r * h, s * h, c);
        }
        f.add(x, z, h * 0.6, h * 0.6);
    }
    meadow(m, 15700, -24., 34.);
    crag::build(m, f);
    crate::river::dock(m);
    // Continue the near treeline beyond the playable southern meadow.
    for i in 0..42 {
        tree(m, f, -13. + rnd() * 3., 25. + i as f32 * 1.7, i % 4 != 0);
    }
}
pub use village::offering;

/// The east gate's doors: open, shut or broken.
pub mod gate {
    use super::*;
    /// How far east the wall stands.
    pub const EAST: f32 = 20.1;
    const WOOD: u32 = 0x6a3c2c;
    const IRON: u32 = 0x3a2a4a;

    /// One door, hinged at `hinge` and reaching along `along`.
    fn door(m: &mut Batch, hinge: Vec3, along: Vec3) {
        let thick = along.cross(Y) * 0.16;
        let size = |tall: f32, extra: f32| {
            (along * (1.6 + extra) + Y * tall + thick * (1. + extra * 6.)).abs()
        };
        m.block(hinge + along * 0.8 + Y * 1.6, size(3.2, 0.), WOOD);
        for y in [0.6, 1.6, 2.6] {
            m.block(hinge + along * 0.8 + Y * y, size(0.14, 0.04), IRON);
        }
    }

    /// The doors with the gateway at `z`: standing open, barred, and broken.
    pub fn doors(z: f32) -> [Batch; 3] {
        let at = base(EAST, z);
        let mut out = [Batch::default(), Batch::default(), Batch::default()];
        for side in [-1., 1.] {
            let hinge = at + Z * side * 1.6;
            door(&mut out[0], hinge + X * 0.5, X);
            door(&mut out[1], hinge, -Z * side);
        }
        // Barred: a beam across the shut doors.
        out[1].block(at - X * 0.14 + Y * 1.5, vec3(0.16, 0.22, 3.0), 0xc9a26a);
        // Broken: one door hangs open, the other lies in the road.
        door(&mut out[2], at - Z * 1.6 + X * 0.5, X);
        out[2].block(at - X * 1.3 + Z * 0.7 + Y * 0.1, vec3(3.2, 0.16, 1.6), WOOD);
        out[2].block(
            at - X * 2.4 + Z * 1.9 + Y * 0.08,
            vec3(0.22, 0.16, 2.2),
            0xc9a26a,
        );
        out
    }
}

/// Onkeion's ground and everything solid on it, without the drawing.
#[cfg(test)]
pub fn field_for_tests() -> Field {
    let mut field = Field::default();
    let mut mesh = Batch::default();
    rand::srand(82);
    land(&mut mesh);
    solids(&mut mesh, &mut field);
    let _ = residents::place(&mut mesh, &mut field, false);
    field
}

#[cfg(test)]
mod tests {
    use super::*;
    use hill_game::{
        ladon::STEP,
        walk::{RESPAWN_TICKS, Walker},
    };
    #[test]
    fn walk_from_spawn_to_ladon_and_respawn() {
        let mut field = Field::default();
        let mut mesh = Batch::default();
        rand::srand(82);
        land(&mut mesh);
        solids(&mut mesh, &mut field);
        let _ = residents::place(&mut mesh, &mut field, false);
        let mut player = Walker::default();
        let spawn = (player.x, player.z);
        for _ in 0..180 {
            if player.z <= 1.45 {
                break;
            }
            player.step(&field, 0., -1., true, STEP);
        }
        for _ in 0..300 {
            player.step(&field, -1., 0., true, STEP);
            if player.dead_ticks > 0 {
                break;
            }
        }
        assert_eq!(player.dead_ticks, RESPAWN_TICKS);
        for _ in 0..RESPAWN_TICKS {
            player.step(&field, -1., 0., true, STEP);
        }
        assert_eq!((player.x, player.z), spawn);
        assert_eq!(player.dead_ticks, 0);
    }
}
