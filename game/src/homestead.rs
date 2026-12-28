//! Legacy farm scenario. Its small map and movement rules are independent of Onkeion.
use crate::{Farm, world::Movement};
use glam::{Vec2, vec2};

#[derive(Debug, PartialEq, Eq)]
pub enum FarmEvent {
    Planted((i32, i32)),
    Harvested((i32, i32)),
    Sold { count: u32, earned: u32 },
}

#[derive(Clone)]
pub struct Homestead {
    position: Vec2,
    farm: Farm,
}

impl Default for Homestead {
    fn default() -> Self {
        Self {
            position: vec2(0., 2.),
            farm: Farm::default(),
        }
    }
}

impl Homestead {
    pub fn position(&self) -> Vec2 {
        self.position
    }
    pub fn farm(&self) -> &Farm {
        &self.farm
    }
    pub fn tile(&self) -> (i32, i32) {
        (
            self.position.x.round() as i32,
            self.position.y.round() as i32,
        )
    }

    /// One game tick. Resolve the action using the occupied tile after movement.
    pub fn step(&mut self, input: Movement, interact: bool) -> Option<FarmEvent> {
        self.position = (self.position + input.direction() * 3. / hill_engine::HZ as f32)
            .clamp(vec2(-4., -1.), vec2(4., 3.));
        let event = if interact {
            self.farm.try_interact(self.tile())
        } else {
            None
        };
        self.farm.tick();
        event
    }
}
