//! Strayed sheep in the Singing Hills. One follows the player once they
//! walk up to it, and stays when it has been brought to the fold.
use crate::{
    atlas,
    walk::{Field, Walker},
};

const HZ: u32 = hill_engine::PHYSICS_HZ;
const DT: f32 = hill_engine::PHYSICS_STEP;
/// How near the player must come for a sheep to follow, how far behind it
/// keeps, how fast it goes, and how near the fold counts as home.
pub const CALL: f32 = 2.5;
const HEEL: f32 = 2.2;
const SPEED: f32 = 3.0;
pub const FOLD: f32 = 4.5;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Sheep {
    pub x: f32,
    pub z: f32,
    pub facing: f32,
    pub following: bool,
    pub home: bool,
    step: (f32, f32),
    think: u32,
}

#[derive(Clone, Default)]
pub struct Flock {
    pub sheep: Vec<Sheep>,
    pub fold: (f32, f32),
    paid: bool,
}

impl Flock {
    pub fn new(strays: &[(f32, f32)], fold: (f32, f32)) -> Self {
        let sheep = |&(x, z): &(f32, f32)| Sheep {
            x,
            z,
            facing: 0.,
            following: false,
            home: false,
            step: (x, z),
            think: 0,
        };
        Self {
            sheep: strays.iter().map(sheep).collect(),
            fold,
            paid: false,
        }
    }
    pub fn home(&self) -> usize {
        self.sheep.iter().filter(|s| s.home).count()
    }

    /// One physics tick. True once, when the last sheep reaches the fold.
    pub fn tick(&mut self, field: &Field, player: &Walker) -> bool {
        let fold = self.fold;
        for s in self.sheep.iter_mut().filter(|s| !s.home) {
            let here = (s.x, s.z);
            let gap = (player.x - here.0).hypot(player.z - here.1);
            if gap < CALL {
                s.following = true;
            }
            if !s.following {
                continue;
            }
            if (fold.0 - here.0).hypot(fold.1 - here.1) < FOLD {
                s.home = true;
                continue;
            }
            if gap <= HEEL {
                continue;
            }
            // Planned from the end of the last step, as the monsters do.
            let arrived = (s.step.0 - here.0).hypot(s.step.1 - here.1) < 0.15;
            if s.think == 0 || arrived {
                let from = if arrived { s.step } else { here };
                s.step = atlas::toward(field, from, (player.x, player.z), HEEL).unwrap_or(here);
                s.think = HZ;
            }
            s.think -= 1;
            let (dx, dz) = (s.step.0 - here.0, s.step.1 - here.1);
            let far = dx.hypot(dz);
            if far > 0.02 {
                let go = (SPEED * DT).min(far);
                let to = (here.0 + dx / far * go, here.1 + dz / far * go);
                if field.open(here, to) {
                    (s.x, s.z) = to;
                    s.facing = dx.atan2(dz);
                } else {
                    s.think = 0;
                }
            }
        }
        let all = !self.sheep.is_empty() && self.sheep.iter().all(|s| s.home);
        all && !std::mem::replace(&mut self.paid, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheep_follow_once_called_and_stay_at_the_fold() {
        let field = Field::default();
        let mut flock = Flock::new(&[(6., 6.), (-9., 14.)], (0., -4.));
        let mut player = Walker::at((0., 16.));
        // Left alone, they stay where they strayed.
        for _ in 0..120 {
            assert!(!flock.tick(&field, &player));
        }
        assert_eq!((flock.sheep[0].x, flock.sheep[0].z), (6., 6.));
        // Walk to each, then to the fold.
        let mut done = 0;
        for goal in [(6., 7.5), (-9., 15.5), (0., -3.)] {
            for _ in 0..1200 {
                let (dx, dz) = (goal.0 - player.x, goal.1 - player.z);
                let far = dx.hypot(dz).max(0.01);
                if far > 0.3 {
                    player.step(&field, dx / far, dz / far, false, DT);
                }
                done += u32::from(flock.tick(&field, &player));
            }
        }
        assert_eq!((flock.home(), done), (2, 1), "{:?}", flock.sheep);
        // Paid once.
        assert!(!flock.tick(&field, &player));
    }
}
