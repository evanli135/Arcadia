//! Where a walker can go in a region, worked out from its model alone so the
//! same layout serves the game and headless tests.
use super::Settings;
use crate::glb::Part;
use hill_game::walk::{Field, Grid, Land};
use macroquad::prelude::*;

/// What a node is, as far as drawing and walking are concerned.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Terrain,
    Water,
    /// Distant mountains and the cavern shell. Never blocks or casts shadows.
    Backdrop,
    /// The art kit's sun disk, which sits beyond the far plane.
    Sun,
    /// Sparks, pollen and anything else too slight to bump into.
    Slight,
    /// Blocks only around its trunk.
    Tree,
    /// Blocks wherever it has a surface at body height.
    Solid,
}

const SLIGHT: &[&str] = &[
    "motes_",
    "grass",
    "pebbles",
    "clover",
    "fern",
    "reeds",
    "water_lily",
    "asphodel",
    "lantern_string",
    "underworld_moth",
    "canal_curb",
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
/// Trees, with the width of the trunk for a tree drawn at its model's size.
const TREES: &[(&str, f32)] = &[
    ("silver_tree_", 0.7),
    ("stone_pine", 0.6),
    ("willow", 0.7),
    ("date_palm", 0.5),
    ("glow_tree", 0.6),
    ("ember_tree", 0.5),
    ("dead_tree", 0.5),
    ("hunter_turned_tree", 0.6),
    // Foliage reaches the ground on these two.
    ("cypress", 1.1),
    ("white_poplar", 1.0),
    ("fig_", 0.5),
    ("olive_", 0.5),
    ("apple_", 0.5),
    ("almond_", 0.5),
    ("pomegranate_", 0.5),
    ("pear_", 0.5),
    ("golden_apple_", 0.5),
];

pub fn kind(part: &Part) -> Kind {
    let node = part.node.as_str();
    if node.starts_with("sun_") {
        Kind::Sun
    } else if part.material == "backdrop"
        || node == "cavern"
        || node == "olympus"
        || node.starts_with("mountains_")
    {
        Kind::Backdrop
    } else if part.material == "water" {
        Kind::Water
    } else if node.starts_with("terrain_") {
        Kind::Terrain
    } else if SLIGHT.iter().any(|s| node.starts_with(s)) {
        Kind::Slight
    } else if TREES.iter().any(|(t, _)| node.starts_with(t)) {
        Kind::Tree
    } else {
        Kind::Solid
    }
}

/// A walker wades no deeper than this.
const WADE: f32 = 0.9;
/// Surfaces between these heights above the ground are in the way.
const BODY: std::ops::Range<f32> = 0.35..1.5;

pub fn field(settings: &Settings, parts: &[Part]) -> Field {
    let half = settings.half_width;
    let mut heights = Grid::new(half, 0.5, f32::MIN);
    let flat = |t: &crate::glb::Triangle| t.points.map(|p| p.to_array());
    let of = |k: Kind| parts.iter().filter(move |p| kind(p) == k);
    for t in of(Kind::Terrain).flat_map(|p| &p.triangles) {
        heights.cover(flat(t), |h, y| *h = h.max(y));
    }
    for t in of(Kind::Water).flat_map(|p| &p.triangles) {
        heights.cover(flat(t), |h, y| *h = h.max(y - WADE));
    }

    let mut blocked = Grid::new(half, 0.25, false);
    for part in of(Kind::Solid) {
        for t in &part.triangles {
            let [a, b, c] = t.points;
            // Sample the face closely enough that no 0.25 m cell is skipped.
            let n = ((b - a).length().max((c - a).length()) / 0.12)
                .ceil()
                .max(1.) as u32;
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    let p = a + (b - a) * u + (c - a) * v;
                    if BODY.contains(&(p.y - heights.height(p.x, p.z))) {
                        blocked.mark(p.x, p.z, 0.13);
                    }
                }
            }
        }
    }
    // A tree is one node drawn with several materials. Mark it once.
    let mut trunks: Vec<(Vec3, f32)> = vec![];
    for part in of(Kind::Tree) {
        let width = TREES.iter().find(|(t, _)| part.node.starts_with(t));
        let r = width.map_or(0.5, |w| w.1) * part.scale * 0.5;
        if !trunks.iter().any(|(at, _)| *at == part.origin) {
            trunks.push((part.origin, r));
            blocked.mark(part.origin.x, part.origin.z, r.max(0.18));
        }
    }

    // Walk as far as things were placed, short of the map's rising rim.
    let limit = (half - 8.).min(40.);
    let spawn = vec2(settings.eye.x, settings.eye.z);
    let (mut lo, mut hi) = (spawn - 1.5, spawn + 1.5);
    for p in parts {
        let placed = matches!(kind(p), Kind::Slight | Kind::Tree | Kind::Solid);
        if placed && p.origin != Vec3::ZERO {
            let at = vec2(p.origin.x, p.origin.z);
            lo = lo.min(at - 1.);
            hi = hi.max(at + 1.);
        }
    }
    let (lo, hi) = (lo.max(Vec2::splat(-limit)), hi.min(Vec2::splat(limit)));
    let mut field = Field {
        solids: vec![],
        land: Some(Land {
            heights,
            blocked,
            bounds: [lo.x, hi.x, lo.y, hi.y],
            steepest: 2.2,
            spawn: spawn.into(),
        }),
    };
    // The art camera may stand where a model was put later. Step aside.
    let free = (0..400).find_map(|i| {
        let turn = i as f32 * 2.4;
        let at = spawn + Vec2::from_angle(turn) * (0.15 * i as f32).sqrt();
        field.clear(at.x, at.y).then_some(at)
    });
    if let (Some(at), Some(land)) = (free, &mut field.land) {
        land.spawn = at.into();
    }
    field
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::{NAMES, read};
    use hill_game::walk::Walker;
    use std::collections::VecDeque;

    /// Steps of 0.5 m from the spawn point to within `reach` of the landmark.
    fn route(f: &Field, goal: Vec2, reach: f32) -> Result<Vec<Vec2>, f32> {
        const STEP: f32 = 0.5;
        let start = Vec2::from(f.spawn());
        let at = |(i, j): (i32, i32)| start + vec2(i as f32, j as f32) * STEP;
        let mut from = std::collections::HashMap::from([((0, 0), (0, 0))]);
        let mut queue = VecDeque::from([(0, 0)]);
        let mut nearest = f32::MAX;
        while let Some(cell) = queue.pop_front() {
            let here = at(cell);
            nearest = nearest.min(here.distance(goal));
            if here.distance(goal) <= reach {
                let mut path = vec![here];
                let mut c = cell;
                while c != (0, 0) {
                    c = from[&c];
                    path.push(at(c));
                }
                path.reverse();
                return Ok(path);
            }
            for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (cell.0 + d.0, cell.1 + d.1);
                let there = at(next);
                // Check the way in small steps, as the walker takes it.
                let open = (0..5).all(|k| {
                    let (a, b) = (k as f32 / 5., (k + 1) as f32 / 5.);
                    f.open(here.lerp(there, a).into(), here.lerp(there, b).into())
                });
                if open && !from.contains_key(&next) {
                    from.insert(next, cell);
                    queue.push_back(next);
                }
            }
        }
        Err(nearest)
    }

    #[test]
    fn a_walker_reaches_every_landmark() {
        for name in NAMES {
            let (settings, parts) = read(name).unwrap();
            let f = field(&settings, &parts);
            let goal = vec2(settings.landmark.x, settings.landmark.z);
            let path = route(&f, goal, 6.)
                .unwrap_or_else(|d| panic!("{name}: no way to the landmark, {d:.1} m short"));
            // Then walk it with the real controller, running half the time.
            let mut p = Walker::at(f.spawn());
            let mut next = 1;
            let mut ticks = 0;
            while next < path.len() {
                let to = path[next] - vec2(p.x, p.z);
                if to.length() < 0.12 {
                    next += 1;
                    continue;
                }
                let d = to.normalize();
                p.step(&f, d.x, d.y, ticks % 600 < 300, 1. / 60.);
                ticks += 1;
                assert!(
                    ticks < 60 * 120,
                    "{name}: stuck at {:.1}, {:.1} on the way to {}",
                    p.x,
                    p.z,
                    path[next]
                );
            }
            assert!(vec2(p.x, p.z).distance(goal) < 6.5, "{name}");
            assert!(p.distance > 15., "{name} landmark is too near to test");
        }
    }

    #[test]
    fn spawn_points_are_free_and_on_the_ground() {
        for name in NAMES {
            let (settings, parts) = read(name).unwrap();
            let f = field(&settings, &parts);
            let (x, z) = f.spawn();
            assert!(f.clear(x, z), "{name} spawn is blocked");
            assert!(vec2(x, z).distance(vec2(settings.eye.x, settings.eye.z)) < 3.);
            // The art camera stands 1.7 to 2.6 m above the ground it was placed on.
            let lift = settings.eye.y - f.ground(x, z);
            assert!((1.2..3.6).contains(&lift), "{name} eye is {lift} m up");
            let land = f.land.as_ref().unwrap();
            let [w, e, n, s] = land.bounds;
            assert!(
                e - w > 20. && s - n > 30.,
                "{name} bounds {:?}",
                land.bounds
            );
        }
    }

    #[test]
    fn every_road_leaves_from_a_spot_a_walker_can_reach() {
        use hill_game::atlas;
        for name in NAMES {
            let (settings, parts) = read(name).unwrap();
            let f = field(&settings, &parts);
            let (sx, sz) = f.spawn();
            let roads = atlas::roads(name);
            assert!(!roads.is_empty(), "{name} has no road");
            for (side, to) in roads {
                let (x, z) = atlas::exit(&f, side);
                assert!(f.clear(x, z), "{name} {side:?}");
                // The road leaves from well toward its own side of the place.
                let (dx, dz) = side.step();
                let gone = (x - sx) * dx + (z - sz) * dz;
                println!("{name} {side:?} to {to}: {x:.1}, {z:.1}, {gone:.0} m out");
                // Each art camera stands at its region's south edge, so only the
                // other roads need to lead away from it.
                let least = if side == atlas::Side::South { 0. } else { 6. };
                assert!(gone >= least, "{name} {side:?} is only {gone} m out");
            }
        }
    }

    #[test]
    fn sorts_nodes_into_kinds() {
        let (_, parts) = read("sunless_garden").unwrap();
        let kinds = |node: &str| {
            let mut k: Vec<Kind> = parts.iter().filter(|p| p.node == node).map(kind).collect();
            k.dedup();
            k
        };
        assert_eq!(kinds("terrain_sunless_garden"), [Kind::Terrain]);
        assert_eq!(kinds("cavern"), [Kind::Backdrop]);
        assert_eq!(kinds("glowpool_sunless_garden"), [Kind::Water]);
        assert_eq!(kinds("motes_sunless_garden"), [Kind::Slight]);
        assert_eq!(kinds("grass_night"), [Kind::Slight]);
        assert_eq!(kinds("glow_tree"), [Kind::Tree]);
        assert_eq!(kinds("veiled_throne"), [Kind::Solid]);
        let (_, parts) = read("red_fallow").unwrap();
        assert!(parts.iter().any(|p| kind(p) == Kind::Sun));
    }
}
