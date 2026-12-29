//! Monsters come down the roads to eat the villagers, and are driven off.
//!
//! One beast at a time. It walks to the nearest villager, takes a moment over
//! them and carries them off unless the player strikes it enough times first.
//! A struck beast is knocked back. A beast that touches the player knocks
//! them back. Nobody dies: a beast that loses runs, and the villagers it took
//! come back once it is gone.
use crate::{
    atlas::{self, Side},
    walk::{Field, Walker},
};

const HZ: u32 = hill_engine::PHYSICS_HZ;
const DT: f32 = hill_engine::PHYSICS_STEP;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Wolf,
    Boar,
    Crab,
    /// A Stymphalian bird. It does not raid Onkeion; it is met in the Red Fallow.
    Bird,
}

impl Kind {
    /// Blows it takes, meters a second it walks, drachmae for driving it off.
    pub fn nature(self) -> (u32, f32, u32) {
        match self {
            Kind::Wolf => (3, 2.9, 6),
            Kind::Boar => (5, 2.4, 10),
            Kind::Crab => (7, 1.7, 15),
            Kind::Bird => (4, 3.3, 0),
        }
    }
    /// The crab comes out of the river. The others come through the gate.
    pub fn road(self) -> Side {
        match self {
            Kind::Crab => Side::West,
            _ => Side::East,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood {
    Hunting,
    /// Standing over a villager, with the ticks left before it takes them.
    Feeding(u32),
    /// Running for the road it came by.
    Leaving,
    /// Outside the shut gate, with the ticks left before it gives way.
    Battering(u32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beast {
    pub kind: Kind,
    pub x: f32,
    pub z: f32,
    /// Direction it faces, as an angle from +z toward +x.
    pub facing: f32,
    pub blows_left: u32,
    pub mood: Mood,
    /// Ticks since it was last struck, for a flinch.
    pub stung: u32,
    home: (f32, f32),
    vx: f32,
    vz: f32,
    /// The step it is walking to, and ticks until it thinks again.
    step: (f32, f32),
    think: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Event {
    Came(Kind),
    Took(usize),
    Driven(Kind),
    Fed,
    /// It has started on the shut gate, and it has broken through.
    Battering,
    Broke,
}

/// Seconds between raids, how long a beast stands over a villager, how far a
/// blow reaches and how near a beast must be to touch.
pub const LULL: u32 = 75 * HZ;
const FEED: u32 = 4 * HZ;
/// How long a shut gate holds.
pub const BATTER: u32 = 20 * HZ;
pub const REACH: f32 = 2.4;
const TOUCH: f32 = 1.1;

#[derive(Clone, Default)]
pub struct Raid {
    pub beast: Option<Beast>,
    /// Which villagers are gone until the beast is.
    pub taken: Vec<bool>,
    /// True on a tick when the beast is on the player.
    pub touching: bool,
    /// Set where a shrine stands: the wait between raids is twice as long.
    pub calm: bool,
    waited: u32,
    raids: u32,
}

impl Raid {
    /// One physics tick in Onkeion. `villagers` are where they stand.
    /// `gate_shut` holds up whatever comes by the east road until it breaks in.
    pub fn tick(
        &mut self,
        field: &Field,
        villagers: &[(f32, f32)],
        player: &mut Walker,
        gate_shut: bool,
    ) -> Option<Event> {
        self.touching = false;
        self.taken.resize(villagers.len(), false);
        let Some(beast) = &mut self.beast else {
            self.waited += 1;
            if self.waited < LULL * if self.calm { 2 } else { 1 } || villagers.is_empty() {
                return None;
            }
            self.waited = 0;
            let kind = [Kind::Wolf, Kind::Boar, Kind::Crab][self.raids as usize % 3];
            self.raids += 1;
            let home = atlas::exit(field, kind.road());
            let barred = gate_shut && kind.road() == Side::East;
            self.beast = Some(Beast {
                kind,
                x: home.0,
                z: home.1,
                facing: 0.,
                blows_left: kind.nature().0,
                mood: if barred {
                    Mood::Battering(BATTER)
                } else {
                    Mood::Hunting
                },
                stung: 999,
                home,
                vx: 0.,
                vz: 0.,
                step: home,
                think: 0,
            });
            return Some(if barred {
                Event::Battering
            } else {
                Event::Came(kind)
            });
        };
        beast.stung = beast.stung.saturating_add(1);
        let here = (beast.x, beast.z);
        let away = |p: (f32, f32)| (p.0 - here.0).hypot(p.1 - here.1);
        // Nearest villager still at home.
        let prey = villagers
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.taken[*i])
            .min_by(|a, b| away(*a.1).total_cmp(&away(*b.1)));
        let mut event = None;
        let goal = match beast.mood {
            Mood::Battering(left) => {
                // Opening the gate lets it straight in.
                if left == 0 || !gate_shut {
                    beast.mood = Mood::Hunting;
                    if left == 0 {
                        event = Some(Event::Broke);
                    }
                } else {
                    beast.mood = Mood::Battering(left - 1);
                    // It throws itself at the bars about once a second.
                    if left % HZ == 0 {
                        beast.stung = 0;
                    }
                }
                None
            }
            Mood::Leaving => {
                if away(beast.home) < 1.5 {
                    self.beast = None;
                    self.taken.fill(false);
                    return None;
                }
                Some((beast.home, 1.))
            }
            Mood::Feeding(left) => {
                if left == 0 {
                    let i = prey.map(|p| p.0);
                    if let Some(i) = i {
                        self.taken[i] = true;
                        event = Some(Event::Took(i));
                    }
                    // One is enough for a wolf. The others stay for a second.
                    let full =
                        beast.kind == Kind::Wolf || self.taken.iter().filter(|t| **t).count() >= 2;
                    beast.mood = if full { Mood::Leaving } else { Mood::Hunting };
                    if full && event.is_some() {
                        // Report the loss first. The leaving shows on its own.
                    }
                } else {
                    beast.mood = Mood::Feeding(left - 1);
                }
                None
            }
            Mood::Hunting => match prey {
                Some((_, &at)) if away(at) <= 1.6 => {
                    beast.mood = Mood::Feeding(FEED);
                    None
                }
                Some((_, &at)) => Some((at, 1.5)),
                None => {
                    beast.mood = Mood::Leaving;
                    event = Some(Event::Fed);
                    None
                }
            },
        };
        // Walk: think again twice a second, or on reaching the step.
        let (_, speed, _) = beast.kind.nature();
        let mut want = (0., 0.);
        if let Some((to, near)) = goal {
            // Each step is planned from the end of the last, so the way round an
            // obstacle cannot flip back and forth. It starts afresh from where it
            // stands after a blow, or two seconds without arriving.
            let arrived = (beast.step.0 - here.0).hypot(beast.step.1 - here.1) < 0.15;
            if beast.think == 0 || arrived {
                let from = if arrived { beast.step } else { here };
                beast.step = atlas::toward(field, from, to, near).unwrap_or(here);
                beast.think = 2 * HZ;
            }
            beast.think -= 1;
            let (dx, dz) = (beast.step.0 - here.0, beast.step.1 - here.1);
            let far = dx.hypot(dz);
            if far > 0.05 {
                let hurry = if beast.mood == Mood::Leaving { 1.6 } else { 1. };
                want = (dx / far * speed * hurry, dz / far * speed * hurry);
                beast.facing = dx.atan2(dz);
            }
        }
        // A blow's push dies away in a third of a second.
        let k = 1. - (-9. * DT).exp();
        beast.vx += (want.0 - beast.vx) * k;
        beast.vz += (want.1 - beast.vz) * k;
        if field.open(here, (here.0 + beast.vx * DT, here.1)) {
            beast.x += beast.vx * DT;
        } else {
            beast.vx = 0.;
        }
        if field.open((beast.x, here.1), (beast.x, here.1 + beast.vz * DT)) {
            beast.z += beast.vz * DT;
        } else {
            beast.vz = 0.;
        }
        // Touching the player knocks them back.
        let (px, pz) = (player.x - beast.x, player.z - beast.z);
        let gap = px.hypot(pz);
        let touching =
            gap < TOUCH && gap > 0.01 && beast.mood != Mood::Leaving && player.dead_ticks == 0;
        if touching {
            player.shove(px / gap * 1.2, pz / gap * 1.2);
        }
        self.touching = touching;
        event
    }

    /// The player swings. Lands if the beast is within reach and in front of
    /// them; `facing` is the direction they look along the ground.
    /// A sword makes one swing count for two `blows`.
    /// `far` is how far an arrow carries, or `REACH` with no bow. Past arm's
    /// reach the aim must be truer and the hit counts for one blow.
    pub fn strike(
        &mut self,
        player: &Walker,
        facing: (f32, f32),
        blows: u32,
        far: f32,
    ) -> Option<Event> {
        let beast = self.beast.as_mut().filter(|b| b.mood != Mood::Leaving)?;
        let (dx, dz) = (beast.x - player.x, beast.z - player.z);
        let gap = dx.hypot(dz);
        let aim = if gap > 0.5 {
            (dx * facing.0 + dz * facing.1) / gap
        } else {
            1.
        };
        let shot = gap > REACH;
        if gap > far.max(REACH) || aim < if shot { 0.9 } else { 0.3 } {
            return None;
        }
        let (blows, push) = if shot { (1, 3.) } else { (blows, 9.) };
        let gap = gap.max(0.01);
        beast.vx = dx / gap * push;
        beast.vz = dz / gap * push;
        beast.stung = 0;
        beast.think = 0;
        // A blow interrupts its meal, but not its work on the gate.
        if let Mood::Feeding(_) = beast.mood {
            beast.mood = Mood::Hunting;
        }
        beast.blows_left = beast.blows_left.saturating_sub(blows);
        if beast.blows_left > 0 {
            return None;
        }
        beast.mood = Mood::Leaving;
        Some(Event::Driven(beast.kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VILLAGERS: [(f32, f32); 2] = [(3., 2.), (-4., 8.)];

    fn until(
        raid: &mut Raid,
        field: &Field,
        player: &mut Walker,
        limit: u32,
        stop: impl Fn(&Raid, Option<Event>) -> bool,
    ) -> u32 {
        for tick in 0..limit {
            let event = raid.tick(field, &VILLAGERS, player, false);
            if stop(raid, event) {
                return tick;
            }
        }
        panic!("did not happen within {limit} ticks: {:?}", raid.beast);
    }

    #[test]
    fn a_wolf_comes_by_the_gate_takes_a_villager_and_leaves() {
        let field = Field::default();
        let mut raid = Raid::default();
        let mut player = Walker::at((-10., 15.));
        let waited = until(&mut raid, &field, &mut player, LULL + 1, |_, e| {
            e == Some(Event::Came(Kind::Wolf))
        });
        assert_eq!(waited, LULL - 1);
        assert!(raid.beast.unwrap().x > 18.);
        until(&mut raid, &field, &mut player, 40 * HZ, |_, e| {
            e == Some(Event::Took(0))
        });
        assert_eq!(raid.taken, [true, false]);
        // It goes back the way it came, and the villager returns.
        until(&mut raid, &field, &mut player, 40 * HZ, |r, _| {
            r.beast.is_none()
        });
        assert_eq!(raid.taken, [false, false]);
    }

    #[test]
    fn three_blows_drive_the_wolf_off_and_each_knocks_it_back() {
        let field = Field::default();
        let mut raid = Raid::default();
        let mut player = Walker::at((14., 9.));
        until(&mut raid, &field, &mut player, LULL + 1, |r, _| {
            r.beast.is_some()
        });
        // Wait for it to come within reach, facing east toward the gate.
        until(&mut raid, &field, &mut player, 30 * HZ, |r, _| {
            let b = r.beast.unwrap();
            (b.x - 14.).hypot(b.z - 9.) < REACH - 0.3
        });
        assert_eq!(
            raid.strike(&player, (-1., 0.), 1, REACH),
            None,
            "a blow facing away misses"
        );
        assert_eq!(raid.beast.unwrap().blows_left, 3);
        let aim = |r: &Raid| {
            let b = r.beast.unwrap();
            let far = (b.x - 14.).hypot(b.z - 9.);
            ((b.x - 14.) / far, (b.z - 9.) / far, far)
        };
        let (ax, az, before) = aim(&raid);
        assert_eq!(raid.strike(&player, (ax, az), 1, REACH), None);
        for _ in 0..10 {
            raid.tick(&field, &VILLAGERS, &mut player, false);
        }
        let (.., after) = aim(&raid);
        assert!(after > before + 0.4, "knocked from {before} to {after}");
        let mut driven = None;
        for _ in 0..20 * HZ {
            raid.tick(&field, &VILLAGERS, &mut player, false);
            let Some(b) = raid.beast else { break };
            if b.mood == Mood::Leaving {
                continue;
            }
            // Follow it and keep swinging.
            let (ax, az, far) = aim(&raid);
            let _ = far;
            player.x = b.x - ax * 1.5;
            player.z = b.z - az * 1.5;
            let (px, pz) = (b.x - player.x, b.z - player.z);
            let n = px.hypot(pz);
            driven = driven.or(raid.strike(&player, (px / n, pz / n), 1, REACH));
        }
        assert_eq!(driven, Some(Event::Driven(Kind::Wolf)));
        assert_eq!(raid.taken, [false, false]);
    }

    #[test]
    fn a_beast_that_touches_the_player_pushes_them_away() {
        let field = Field::default();
        let mut raid = Raid::default();
        let mut player = Walker::at((14., 9.));
        until(&mut raid, &field, &mut player, LULL + 1, |r, _| {
            r.beast.is_some()
        });
        let b = raid.beast.as_mut().unwrap();
        (b.x, b.z) = (14.6, 9.);
        for _ in 0..20 {
            raid.tick(&field, &VILLAGERS, &mut player, false);
            player.step(&field, 0., 0., false, DT);
        }
        assert!(player.x < 13.8, "player is at {}", player.x);
    }

    #[test]
    fn a_shut_gate_holds_the_wolf_for_a_while_and_then_breaks() {
        let field = Field::default();
        let mut raid = Raid::default();
        let mut player = Walker::at((-10., 15.));
        let mut events = vec![];
        for _ in 0..LULL + BATTER + 5 {
            events.extend(raid.tick(&field, &VILLAGERS, &mut player, true));
        }
        assert_eq!(events, [Event::Battering, Event::Broke]);
        assert_eq!(raid.beast.unwrap().mood, Mood::Hunting);
        // The crab does not use the gate, so shutting it does not slow it.
        let mut raid = Raid {
            raids: 2,
            ..Raid::default()
        };
        let mut events = vec![];
        for _ in 0..LULL + 5 {
            events.extend(raid.tick(&field, &VILLAGERS, &mut player, true));
        }
        assert_eq!(events, [Event::Came(Kind::Crab)]);
    }

    #[test]
    fn the_crab_comes_from_the_river() {
        assert_eq!(Kind::Crab.road(), Side::West);
        assert_eq!(Kind::Boar.road(), Side::East);
    }
}
