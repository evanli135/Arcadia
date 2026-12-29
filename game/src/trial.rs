//! The trials: what each of the five outlying regions asks of the player
//! before Demeter will send them to the Sunless Garden.
//!
//! Four are hunts. A foe keeps to its ground until the player comes near,
//! then goes for them, knocks them back on touch and is knocked back by each
//! blow. Beaten, it is gone for good. The fifth, at the Black Crag, is ore to
//! mine for Hephaestus, which lives in the story's own state.
use crate::{
    atlas,
    raid::Kind,
    walk::{Field, Walker},
};

const HZ: u32 = hill_engine::PHYSICS_HZ;
const DT: f32 = hill_engine::PHYSICS_STEP;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Trial {
    /// Ore for Hephaestus at the Black Crag.
    Forge,
    /// The crab that has scattered the frogs and the mice on the Ladon.
    River,
    /// Lycaon in his den in Silverwood.
    Woods,
    /// The boar loose among Pan's flocks in the Singing Hills.
    Hills,
    /// The Stymphalian birds in the Red Fallow.
    Fallow,
}

pub const TRIALS: [Trial; 5] = [
    Trial::Forge,
    Trial::River,
    Trial::Woods,
    Trial::Hills,
    Trial::Fallow,
];

impl Trial {
    pub fn of(place: &str) -> Option<Self> {
        Some(match place {
            "black_crag" => Trial::Forge,
            "ladon_waters" => Trial::River,
            "silverwood" => Trial::Woods,
            "singing_hills" => Trial::Hills,
            "red_fallow" => Trial::Fallow,
            _ => return None,
        })
    }
    /// What must be beaten there: the kind, how many, and how much tougher
    /// than the ones that raid Onkeion.
    pub fn foes(self) -> Option<(Kind, usize, u32)> {
        match self {
            Trial::Forge => None,
            Trial::River => Some((Kind::Crab, 1, 8)),
            Trial::Woods => Some((Kind::Wolf, 1, 9)),
            Trial::Hills => Some((Kind::Boar, 1, 9)),
            Trial::Fallow => Some((Kind::Bird, 3, 4)),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Foe {
    pub kind: Kind,
    pub x: f32,
    pub z: f32,
    pub facing: f32,
    pub blows_left: u32,
    pub stung: u32,
    pub gone: bool,
    home: (f32, f32),
    roused: bool,
    vx: f32,
    vz: f32,
    step: (f32, f32),
    think: u32,
}

/// How near the player must come to rouse a foe, how far it will follow, and
/// how near it must be to touch.
pub const NOTICE: f32 = 11.;
const LEASH: f32 = 26.;
const TOUCH: f32 = 1.1;
pub const REACH: f32 = crate::raid::REACH;

#[derive(Clone, Default)]
pub struct Hunt {
    pub foes: Vec<Foe>,
    /// True on a tick when a foe is on the player.
    pub touching: bool,
}

impl Hunt {
    /// Foes of one kind standing at `homes`, each taking `extra` more blows.
    pub fn new(kind: Kind, homes: &[(f32, f32)], extra: u32) -> Self {
        let foe = |&home: &(f32, f32)| Foe {
            kind,
            x: home.0,
            z: home.1,
            facing: 0.,
            blows_left: kind.nature().0 + extra,
            stung: 999,
            gone: false,
            home,
            roused: false,
            vx: 0.,
            vz: 0.,
            step: home,
            think: 0,
        };
        Self {
            foes: homes.iter().map(foe).collect(),
            touching: false,
        }
    }
    pub fn cleared(&self) -> bool {
        self.foes.iter().all(|f| f.gone)
    }

    pub fn tick(&mut self, field: &Field, player: &mut Walker) {
        self.touching = false;
        for foe in self.foes.iter_mut().filter(|f| !f.gone) {
            foe.stung = foe.stung.saturating_add(1);
            let here = (foe.x, foe.z);
            let to_player = (player.x - here.0).hypot(player.z - here.1);
            let from_home = (foe.home.0 - here.0).hypot(foe.home.1 - here.1);
            if player.dead_ticks > 0 || from_home > LEASH {
                foe.roused = false;
            } else if to_player < NOTICE {
                foe.roused = true;
            }
            let goal = if foe.roused {
                Some(((player.x, player.z), 0.9))
            } else if from_home > 0.6 {
                Some((foe.home, 0.5))
            } else {
                None
            };
            let mut want = (0., 0.);
            if let Some((to, near)) = goal {
                // Each step is planned from the end of the last, so the way round an
                // obstacle cannot flip back and forth. It starts afresh from where it
                // stands after a blow, or two seconds without arriving.
                let arrived = (foe.step.0 - here.0).hypot(foe.step.1 - here.1) < 0.15;
                if foe.think == 0 || arrived {
                    let from = if arrived { foe.step } else { here };
                    foe.step = atlas::toward(field, from, to, near).unwrap_or(here);
                    foe.think = 2 * HZ;
                }
                foe.think -= 1;
                let (dx, dz) = (foe.step.0 - here.0, foe.step.1 - here.1);
                let far = dx.hypot(dz);
                if far > 0.05 {
                    let speed = foe.kind.nature().1;
                    want = (dx / far * speed, dz / far * speed);
                    foe.facing = dx.atan2(dz);
                }
            }
            let k = 1. - (-9. * DT).exp();
            foe.vx += (want.0 - foe.vx) * k;
            foe.vz += (want.1 - foe.vz) * k;
            if field.open(here, (here.0 + foe.vx * DT, here.1)) {
                foe.x += foe.vx * DT;
            } else {
                foe.vx = 0.;
            }
            if field.open((foe.x, here.1), (foe.x, here.1 + foe.vz * DT)) {
                foe.z += foe.vz * DT;
            } else {
                foe.vz = 0.;
            }
            let (px, pz) = (player.x - foe.x, player.z - foe.z);
            let gap = px.hypot(pz);
            if foe.roused && gap < TOUCH && gap > 0.01 {
                player.shove(px / gap * 1.2, pz / gap * 1.2);
                self.touching = true;
            }
        }
    }

    /// The player swings. Hits the nearest foe in reach and in front of them.
    /// True if that was the last blow on the last foe.
    /// `far` is how far an arrow carries, or `REACH` with no bow. Past arm's
    /// reach the aim must be truer and the hit counts for one blow.
    pub fn strike(&mut self, player: &Walker, facing: (f32, f32), blows: u32, far: f32) -> bool {
        let aim = |f: &Foe| {
            let (dx, dz) = (f.x - player.x, f.z - player.z);
            let gap = dx.hypot(dz);
            let aim = if gap > 0.5 {
                (dx * facing.0 + dz * facing.1) / gap
            } else {
                1.
            };
            (gap <= far.max(REACH) && aim >= if gap > REACH { 0.9 } else { 0.3 }).then_some(gap)
        };
        let hit = self
            .foes
            .iter_mut()
            .filter(|f| !f.gone)
            .filter_map(|f| Some((aim(f)?, f)))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((gap, foe)) = hit else {
            return false;
        };
        let (blows, push) = if gap > REACH { (1, 3.) } else { (blows, 9.) };
        let gap = gap.max(0.01);
        foe.vx = (foe.x - player.x) / gap * push;
        foe.vz = (foe.z - player.z) / gap * push;
        foe.stung = 0;
        foe.think = 0;
        foe.roused = true;
        foe.blows_left = foe.blows_left.saturating_sub(blows);
        foe.gone = foe.blows_left == 0;
        foe.gone && self.cleared()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outlying_region_has_a_trial_and_the_story_regions_have_none() {
        for place in [
            "black_crag",
            "ladon_waters",
            "silverwood",
            "singing_hills",
            "red_fallow",
        ] {
            assert!(Trial::of(place).is_some(), "{place}");
        }
        for place in ["onkeion", "asphodel_vale", "thelpusa", "sunless_garden"] {
            assert_eq!(Trial::of(place), None);
        }
        assert_eq!(Trial::Forge.foes(), None);
        assert_eq!(Trial::Fallow.foes().map(|f| f.1), Some(3));
    }

    #[test]
    fn a_foe_keeps_its_ground_until_the_player_comes_near_then_gives_chase() {
        let field = Field::default();
        let mut hunt = Hunt::new(Kind::Boar, &[(8., 2.)], 0);
        let mut player = Walker::at((-8., 16.));
        for _ in 0..120 {
            hunt.tick(&field, &mut player);
        }
        assert_eq!((hunt.foes[0].x, hunt.foes[0].z), (8., 2.));
        player = Walker::at((2., 6.));
        let start = (hunt.foes[0].x - 2f32).hypot(hunt.foes[0].z - 6.);
        for _ in 0..90 {
            hunt.tick(&field, &mut player);
            (player.x, player.z) = (2., 6.);
        }
        let now = (hunt.foes[0].x - 2f32).hypot(hunt.foes[0].z - 6.);
        assert!(now < start - 2., "closed from {start} to {now}");
    }

    #[test]
    fn an_arrow_reaches_past_the_sword_for_one_blow_and_needs_a_true_aim() {
        let mut hunt = Hunt::new(Kind::Boar, &[(7., 0.)], 0);
        let player = Walker::at((0., 0.));
        let full = hunt.foes[0].blows_left;
        // Out of reach without a bow, and with one when the aim is off.
        hunt.strike(&player, (1., 0.), 3, REACH);
        hunt.strike(&player, (0.8, 0.6), 3, 9.);
        assert_eq!(hunt.foes[0].blows_left, full);
        hunt.strike(&player, (1., 0.), 3, 9.);
        assert_eq!(hunt.foes[0].blows_left, full - 1);
        (hunt.foes[0].x, hunt.foes[0].z) = (12., 0.);
        hunt.strike(&player, (1., 0.), 3, 9.);
        assert_eq!(hunt.foes[0].blows_left, full - 1);
    }

    #[test]
    fn blows_clear_a_hunt_one_foe_at_a_time() {
        let mut hunt = Hunt::new(Kind::Bird, &[(1.5, 0.), (0., 1.5)], 0);
        let player = Walker::at((0., 0.));
        let blows = Kind::Bird.nature().0;
        // Facing east, only the eastern bird is in front.
        for i in 0..blows {
            assert!(!hunt.strike(&player, (1., 0.), 1, REACH), "blow {i}");
            // Put it back within reach, as if it had come on again.
            (hunt.foes[0].x, hunt.foes[0].z) = (1.5, 0.);
        }
        assert!(hunt.foes[0].gone && !hunt.foes[1].gone && !hunt.cleared());
        assert!(
            !hunt.strike(&player, (1., 0.), 1, REACH),
            "nothing left to the east"
        );
        // A sword's double blow finishes the other in half the swings.
        let mut cleared = false;
        for _ in 0..blows.div_ceil(2) {
            cleared = hunt.strike(&player, (0., 1.), 2, REACH);
            (hunt.foes[1].x, hunt.foes[1].z) = (0., 1.5);
        }
        assert!(cleared && hunt.cleared());
    }
}
