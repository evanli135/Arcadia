//! Headless Onkeion simulation. Keep the static layout outside checkpoints.
use crate::{
    ladon::{River, STEP},
    walk::{Field, Walker},
};
use glam::Vec2;

/// World-space input shared by controllers and scripted simulations.
#[derive(Clone, Copy, Default, Debug)]
pub struct Movement {
    pub x: f32,
    pub z: f32,
    pub running: bool,
}

impl Movement {
    pub(crate) fn direction(self) -> Vec2 {
        let v = Vec2::new(self.x, self.z);
        if v.is_finite() {
            v.clamp_length_max(1.)
        } else {
            Vec2::ZERO
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum PlayerEvent {
    Drowned,
    Respawned,
}

/// Clone at a step boundary for an in-memory checkpoint, including cargo velocities.
#[derive(Clone, Default)]
pub struct World {
    steps: u64,
    player: Walker,
    previous: Walker,
    river: River,
}

pub struct Snapshot<'a> {
    pub steps: u64,
    pub previous: &'a Walker,
    pub player: &'a Walker,
    pub river: &'a River,
}

impl World {
    /// Match the opening scene's nine seconds of upstream traffic.
    pub fn onkeion() -> Self {
        let mut world = Self::default();
        for _ in 0..9 * hill_engine::PHYSICS_HZ {
            world.river.step();
        }
        world
    }

    pub fn snapshot(&self) -> Snapshot<'_> {
        Snapshot {
            steps: self.steps,
            previous: &self.previous,
            player: &self.player,
            river: &self.river,
        }
    }

    /// Call once per Clock::advance_physics step. Return transitions only once.
    pub fn step(&mut self, field: &Field, input: Movement) -> Option<PlayerEvent> {
        let dir = input.direction();
        self.river.step();
        self.previous = self.player;
        self.player.step(field, dir.x, dir.y, input.running, STEP);
        self.steps += 1;
        match (self.previous.dead_ticks, self.player.dead_ticks) {
            (0, 0) => None,
            (0, _) => Some(PlayerEvent::Drowned),
            (_, 0) => {
                // Teleports must not interpolate across the map.
                self.previous = self.player;
                Some(PlayerEvent::Respawned)
            }
            _ => None,
        }
    }
}
