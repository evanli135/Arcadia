//! Which places border which, and where a road leaves each of them.
//!
//! Onkeion sits in the middle, as Evan laid it out: the Black Crag to the
//! north, the Ladon to the west, the way down to the Sunless Garden to the
//! south and the gate to the east. Past the gate lies Asphodel Vale, the great
//! field, with the town, the woods and the hills beyond it.
use crate::{
    ladon,
    walk::{Field, Walker},
};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    North,
    East,
    South,
    West,
}
use Side::*;

impl Side {
    pub fn opposite(self) -> Self {
        match self {
            North => South,
            East => West,
            South => North,
            West => East,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            North => "north",
            East => "east",
            South => "south",
            West => "west",
        }
    }
    /// A step this way on the map: east is +x and north is -z.
    pub fn step(self) -> (f32, f32) {
        match self {
            North => (0., -1.),
            East => (1., 0.),
            South => (0., 1.),
            West => (-1., 0.),
        }
    }
}

pub const HOME: &str = "onkeion";

/// Each pair of neighbors once: leave the first by this side to reach the second.
const LINKS: [(&str, Side, &str); 8] = [
    (HOME, North, "black_crag"),
    (HOME, West, "ladon_waters"),
    (HOME, South, "sunless_garden"),
    (HOME, East, "asphodel_vale"),
    ("asphodel_vale", East, "thelpusa"),
    ("asphodel_vale", North, "silverwood"),
    ("asphodel_vale", South, "singing_hills"),
    // The war god's country lies beyond the river.
    ("ladon_waters", West, "red_fallow"),
];

/// The name shown to the player. The art's spellings, until Hannah and Evan settle them.
pub fn title(place: &str) -> &'static str {
    match place {
        "onkeion" => "Onkeion",
        "black_crag" => "the Black Crag",
        "ladon_waters" => "the Ladon",
        "sunless_garden" => "the Sunless Garden",
        "asphodel_vale" => "Asphodel Vale",
        "thelpusa" => "Thelpusa",
        "silverwood" => "Silverwood",
        "singing_hills" => "the Singing Hills",
        "red_fallow" => "the Red Fallow",
        _ => "parts unknown",
    }
}

/// The roads out of a place: the side each leaves by and where it leads.
pub fn roads(place: &str) -> Vec<(Side, &'static str)> {
    let mut out = vec![];
    for (a, side, b) in LINKS {
        if a == place {
            out.push((side, b));
        } else if b == place {
            out.push((side.opposite(), a));
        }
    }
    out
}

const CELL: f32 = 0.5;
const HALF: i32 = 160;

/// Where a walker can stand without drowning. Onkeion's river looks open to
/// the collision check, because walking into it is how a walker drowns.
fn safe(field: &Field, x: f32, z: f32) -> bool {
    field.land.is_some() || x >= ladon::BANK + 0.3 || ladon::on_dock(x, z)
}

/// The point a walker can reach from the spawn that lies farthest toward
/// `side`. Among equals it prefers the one most nearly straight ahead.
pub fn exit(field: &Field, side: Side) -> (f32, f32) {
    let spawn = field.spawn();
    let at = |i: i32, j: i32| (spawn.0 + i as f32 * CELL, spawn.1 + j as f32 * CELL);
    let slot = |i: i32, j: i32| ((i + HALF) * (2 * HALF + 1) + j + HALF) as usize;
    let mut seen = vec![false; ((2 * HALF + 1) * (2 * HALF + 1)) as usize];
    let mut queue = VecDeque::from([(0, 0)]);
    seen[slot(0, 0)] = true;
    let (dx, dz) = side.step();
    let mut best = ((0, 0), 0.);
    while let Some((i, j)) = queue.pop_front() {
        let here = at(i, j);
        let (along, across) = (i as f32 * dx + j as f32 * dz, i as f32 * dz + j as f32 * dx);
        let score = along - across.abs() * 0.01;
        if score > best.1 {
            best = ((i, j), score);
        }
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (i, j) = (i + a, j + b);
            let there = at(i, j);
            if i.abs() <= HALF
                && j.abs() <= HALF
                && !seen[slot(i, j)]
                && field.open(here, there)
                && safe(field, there.0, there.1)
            {
                seen[slot(i, j)] = true;
                queue.push_back((i, j));
            }
        }
    }
    at(best.0.0, best.0.1)
}

/// The next half-meter step on the shortest walk from `from` to within `near`
/// of `to`, or `None` if there is no way. People stand inside solid
/// footprints, which is why arriving near them has to be enough.
pub fn toward(field: &Field, from: (f32, f32), to: (f32, f32), near: f32) -> Option<(f32, f32)> {
    let at = |i: i32, j: i32| (from.0 + i as f32 * CELL, from.1 + j as f32 * CELL);
    let slot = |i: i32, j: i32| ((i + HALF) * (2 * HALF + 1) + j + HALF) as usize;
    let close = |p: (f32, f32)| (p.0 - to.0).hypot(p.1 - to.1) <= near;
    if close(from) {
        return Some(from);
    }
    // Each cell remembers the first step that led to it.
    let mut first = vec![None; ((2 * HALF + 1) * (2 * HALF + 1)) as usize];
    first[slot(0, 0)] = Some((0, 0));
    let mut queue = VecDeque::from([(0, 0)]);
    while let Some((i, j)) = queue.pop_front() {
        let here = at(i, j);
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (i2, j2) = (i + a, j + b);
            let there = at(i2, j2);
            if i2.abs() > HALF
                || j2.abs() > HALF
                || first[slot(i2, j2)].is_some()
                || !field.open(here, there)
                || !safe(field, there.0, there.1)
            {
                continue;
            }
            let step = if (i, j) == (0, 0) {
                (a, b)
            } else {
                first[slot(i, j)]?
            };
            first[slot(i2, j2)] = Some(step);
            if close(there) {
                return Some(at(step.0, step.1));
            }
            queue.push_back((i2, j2));
        }
    }
    None
}

/// How near an exit a walker must be to take the road.
pub const NEAR: f32 = 2.5;

/// The road a walker at this spot could take, if any.
pub fn road_at(
    exits: &[(Side, &'static str, (f32, f32))],
    p: &Walker,
) -> Option<(Side, &'static str)> {
    exits
        .iter()
        .find(|(_, _, at)| (p.x - at.0).hypot(p.z - at.1) <= NEAR)
        .map(|&(side, to, _)| (side, to))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_place_can_be_reached_from_home_and_every_road_runs_both_ways() {
        let mut reached = BTreeSet::from([HOME]);
        let mut queue = vec![HOME];
        while let Some(place) = queue.pop() {
            for (side, to) in roads(place) {
                assert!(
                    roads(to).contains(&(side.opposite(), place)),
                    "{place} to {to}"
                );
                if reached.insert(to) {
                    queue.push(to);
                }
            }
        }
        assert_eq!(reached.len(), 9);
        for place in reached {
            assert_ne!(title(place), "parts unknown");
            // No place has two roads leaving by the same side.
            let sides: BTreeSet<_> = roads(place).iter().map(|r| r.0.name()).collect();
            assert_eq!(sides.len(), roads(place).len(), "{place}");
        }
    }

    #[test]
    fn onkeion_has_four_roads_as_evan_drew_them() {
        let mut r = roads(HOME);
        r.sort_by_key(|r| r.0.name());
        assert_eq!(
            r,
            [
                (East, "asphodel_vale"),
                (North, "black_crag"),
                (South, "sunless_garden"),
                (West, "ladon_waters")
            ]
        );
    }

    #[test]
    fn onkeion_exits_are_at_its_edges_and_on_dry_footing() {
        let field = Field::default();
        let east = exit(&field, East);
        assert!(east.0 > 18., "{east:?}");
        let south = exit(&field, South);
        assert!(south.1 > 20., "{south:?}");
        // West is the end of the dock, not the riverbed.
        let west = exit(&field, West);
        assert!(
            ladon::on_dock(west.0, west.1) && west.0 < ladon::BANK - 3.,
            "{west:?}"
        );
        let north = exit(&field, North);
        assert!(north.1 < -30., "{north:?}");
        for side in [North, East, South, West] {
            let (x, z) = exit(&field, side);
            assert!(field.clear(x, z) && safe(&field, x, z));
        }
    }

    #[test]
    fn a_walker_at_an_exit_is_offered_its_road() {
        let exits = [(East, "asphodel_vale", (19., 10.))];
        let near = Walker::at((17.5, 11.));
        let far = Walker::at((10., 10.));
        assert_eq!(road_at(&exits, &near), Some((East, "asphodel_vale")));
        assert_eq!(road_at(&exits, &far), None);
    }
}
