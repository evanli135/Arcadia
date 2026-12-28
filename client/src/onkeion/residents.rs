//! Places models from art/models in the hamlet.
use super::life::{Motion, Mover};
use super::*;
use crate::glb;

struct Resident {
    name: &'static str,
    file: &'static [u8],
    x: f32,
    z: f32,
    /// Degrees. Zero faces south, toward the player's starting point.
    turn: f32,
    scale: f32,
}
macro_rules! residents {
    ($($path:literal, $x:expr, $z:expr, $turn:expr, $scale:expr;)*) => {
        &[$(Resident {
            name: $path,
            file: include_bytes!(concat!("../../../art/models/", $path, ".glb")),
            x: $x,
            z: $z,
            turn: $turn,
            scale: $scale,
        }),*]
    };
}

const HAMLET: &[Resident] = residents![
    "gods/god_demeter", 0.9, -11.3, 12., 1.;
    "villagers/villager_elder", -2.7, -0.2, 35., 1.;
    "villagers/villager_child", -0.7, 3.0, 40., 1.;
    "villagers/farmer", 3.1, -0.4, -10., 1.;
    "villagers/villager_shepherd", -3.6, 9.4, 60., 1.;
    "farm_animals/dog", 0.1, 5.3, 25., 1.;
    "farm_animals/chicken", -1.4, 6.2, 50., 1.;
    "farm_animals/chicken", -2.1, 5.5, 160., 0.9;
    "farm_animals/chicken", -1.9, 6.9, -20., 1.05;
    "farm_animals/goose", -1.7, 1.6, 75., 1.;
    "farm_animals/cat", -3.7, -2.3, 20., 1.;
    "farm_animals/sheep", -5.0, 7.6, 70., 1.;
    "farm_animals/sheep", -5.9, 6.2, 20., 0.95;
    "farm_animals/cow", -7.4, 3.6, 65., 1.;
    "farm_animals/goat", 3.4, -4.1, -30., 1.;
    "farm_animals/donkey", 2.6, -6.8, -35., 1.;
    "farm_animals/pig", 9.4, -3.4, -70., 1.;
    "farm_animals/horse", 15.4, 4.6, -80., 1.;
];

/// Everyone else, for a look around with `./hill run -- --pantheon`.
const VISITORS: &[Resident] = residents![
    "gods/god_artemis", -0.4, 7.6, 40., 1.;
    "gods/god_pan", 4.4, 9.6, -60., 1.;
    "gods/god_persephone", -0.2, 9.4, -40., 1.;
    "gods/god_hephaestus", 0.5, -5.0, -20., 1.;
    "gods/god_ares", 1.7, -2.6, -25., 1.;
    "gods/god_unnamed_daughter", -4.6, -8.8, 50., 1.;
    "gods/god_poseidon", -18.3, -2.0, 90., 1.;
    "mythical_creatures/moon_hare", 0.5, 7.0, 35., 1.;
    "mythical_creatures/ceryneian_hind", -6.6, 0.4, 60., 1.;
    "mythical_creatures/winged_horse", 14.6, -4.2, -60., 1.;
    "mythical_creatures/griffin", 4.8, -13.0, -30., 1.;
    "mythical_creatures/bronze_bull", 0.7, -8.9, -25., 1.;
    "mythical_creatures/golden_ram", -4.2, 6.6, 50., 1.;
    "mythical_creatures/two_headed_hound", -6.2, -9.6, 40., 1.;
    "mythical_creatures/ember_salamander", -3.1, -5.2, 60., 1.;
    "mythical_creatures/arion_descendant", -9.8, 6.0, 80., 1.;
];

/// The part of a resident that moves, if any, given where its feet are and
/// which way it is turned. Models face +Z before they are turned.
fn mover(r: &Resident, foot: Vec3, turn: Quat) -> Option<Mover> {
    let at = |p: Vec3| foot + turn * (p * r.scale);
    match r.name {
        "farm_animals/chicken" => Some(Mover::new(at(vec3(0., 0.2, 0.)), turn * X, Motion::Peck)),
        "farm_animals/dog" => Some(Mover::new(at(vec3(0., 0.45, -0.31)), Y, Motion::Wag)),
        n if n.starts_with("villagers/") => {
            Some(Mover::new(foot, Y, Motion::Watch(r.turn.to_radians())))
        }
        _ => None,
    }
}

/// Whether a triangle of the model, before it is placed, belongs to the part
/// that moves: a chicken above its legs, a dog's tail, all of a villager.
fn moves(motion: &Motion, t: [Vec3; 3]) -> bool {
    let mid = (t[0] + t[1] + t[2]) / 3.;
    match motion {
        Motion::Peck => t.iter().all(|p| p.y >= 0.19),
        Motion::Wag => mid.z < -0.335 && mid.y > 0.42,
        Motion::Watch(_) => true,
    }
}

/// Adds bodies and shadows to the scene. Returns the parts that shine, which
/// are drawn without the sun and shade material, and the parts that move.
pub fn place(m: &mut Batch, f: &mut Field, pantheon: bool) -> (Batch, Vec<Mover>) {
    let mut glow = Batch::default();
    let mut movers = vec![];
    for r in HAMLET.iter().chain(if pantheon { VISITORS } else { &[] }) {
        let model = glb::load(r.file).unwrap_or_else(|e| panic!("art/models/{}.glb: {e}", r.name));
        let turn = Quat::from_rotation_y(r.turn.to_radians());
        let foot = base(r.x, r.z) - Y * 0.02;
        let (mut lo, mut hi) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        let mut mover = mover(r, foot, turn);
        for t in model {
            let part = mover.as_mut().filter(|v| moves(&v.motion, t.points));
            let (lit, shine) = match part {
                Some(v) => (&mut v.lit, &mut v.glow),
                None => (&mut *m, &mut glow),
            };
            let p = t.points.map(|p| foot + turn * (p * r.scale));
            for q in p {
                // Only parts within reach block the way, not wings or horns.
                if q.y < foot.y + 1.2 {
                    lo = lo.min(q);
                    hi = hi.max(q);
                }
            }
            if t.glow {
                shine.face(p, t.colors);
            } else {
                lit.shaded(p, t.colors);
            }
        }
        movers.extend(mover);
        f.add(
            (lo.x + hi.x) * 0.5,
            (lo.z + hi.z) * 0.5,
            hi.x - lo.x,
            hi.z - lo.z,
        );
    }
    (glow, movers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use hill_game::walk::Walker;

    #[test]
    fn residents_leave_the_road_open() {
        for pantheon in [false, true] {
            let mut f = Field::default();
            place(&mut Batch::default(), &mut f, pantheon);
            let mut p = Walker::default();
            for _ in 0..1200 {
                // Aim for the road a little way ahead, as a player would.
                let to = vec2(path(p.z - 0.7) - p.x, -0.7).normalize();
                p.step(&f, to.x, to.y, false, 1. / 60.);
                if p.z < -10. {
                    break;
                }
            }
            assert!(p.z < -10., "stuck at {:.1}, {:.1}", p.x, p.z);
        }
    }

    #[test]
    fn nobody_stands_in_a_wall() {
        // Buildings and trees only, then everyone who was added after them.
        let mut f = Field::default();
        solids(&mut Batch::default(), &mut f);
        let fixed = f.solids.len();
        place(&mut Batch::default(), &mut f, true);
        let mut stuck = vec![];
        let all: Vec<_> = HAMLET.iter().chain(VISITORS).collect();
        for (r, &[x, z, w, d]) in all.iter().zip(&f.solids[fixed..]) {
            for &[a, b, v, e] in &f.solids[..fixed] {
                // Both boxes include the player's 0.28 m margin.
                let clear = (x - a).abs() >= w + v - 0.56 || (z - b).abs() >= d + e - 0.56;
                if !clear {
                    stuck.push(format!("{} ({}, {}) with {a:.1}, {b:.1}", r.name, r.x, r.z));
                }
            }
        }
        assert!(stuck.is_empty(), "overlaps:\n{}", stuck.join("\n"));
    }
}
