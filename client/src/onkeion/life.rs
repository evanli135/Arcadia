//! Small movements for the hamlet's residents: chickens peck, the dog wags
//! its tail and villagers turn to look at the walker. Shadows are baked once,
//! so every movement stays close to where the shadow was cast.
use crate::geometry::Batch;
use macroquad::prelude::*;

pub enum Motion {
    /// Dips forward about a point at the hips, twice, every few seconds.
    Peck,
    /// Swings side to side about the root of the tail.
    Wag,
    /// Turns about the feet toward the walker when they come near.
    /// Holds the direction faced at rest, in radians.
    Watch(f32),
}

/// A part of a resident that moves about a fixed point.
pub struct Mover {
    pub lit: Batch,
    pub glow: Batch,
    pub pivot: Vec3,
    pub axis: Vec3,
    pub motion: Motion,
    /// Sets movers of a kind out of step with each other.
    pub phase: f32,
    /// Radians turned from rest.
    pub angle: f32,
    /// Carried off by a beast, and not drawn until it is driven away.
    pub hidden: bool,
}

/// How near the walker must be for a villager to look, and how far they turn.
const NOTICE: f32 = 7.;
const MOST: f32 = 1.1;

impl Mover {
    pub fn new(pivot: Vec3, axis: Vec3, motion: Motion) -> Self {
        Self {
            lit: Batch::default(),
            glow: Batch::default(),
            pivot,
            axis,
            motion,
            phase: pivot.x * 1.7 + pivot.z * 2.3,
            angle: 0.,
            hidden: false,
        }
    }
    /// The angle to hold at `time` with the walker at `walker`.
    fn target(&self, time: f32, walker: Vec3) -> f32 {
        match self.motion {
            Motion::Peck => {
                let beat = (time / 4.2 + self.phase).rem_euclid(1.);
                if beat < 0.24 {
                    0.6 * (beat / 0.24 * std::f32::consts::TAU).sin().abs()
                } else {
                    0.
                }
            }
            Motion::Wag => 0.5 * (time * 9. + self.phase).sin(),
            Motion::Watch(rest) => {
                let to = walker - self.pivot;
                if to.xz().length() > NOTICE {
                    return 0.;
                }
                let turn = to.x.atan2(to.z) - rest;
                let turn = (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                turn.clamp(-MOST, MOST)
            }
        }
    }
    pub fn step(&mut self, time: f32, dt: f32, walker: Vec3) {
        let target = self.target(time, walker);
        self.angle = match self.motion {
            // People turn their heads at leisure. Animals move at once.
            Motion::Watch(_) => self.angle + (target - self.angle) * (1. - (-dt * 3.5).exp()),
            _ => target,
        };
    }
    fn placed(&self) -> Mat4 {
        Mat4::from_translation(self.pivot)
            * Mat4::from_axis_angle(self.axis, self.angle)
            * Mat4::from_translation(-self.pivot)
    }
    /// Draws the lit or the glowing part with the material in use.
    pub fn draw(&self, glow: bool) {
        if self.hidden {
            return;
        }
        let gl = unsafe { get_internal_gl().quad_gl };
        gl.push_model_matrix(self.placed());
        if glow { &self.glow } else { &self.lit }.draw();
        gl.pop_model_matrix();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mover(motion: Motion) -> Mover {
        let mut m = Mover::new(vec3(2., 0., 3.), Vec3::Y, motion);
        m.phase = 0.;
        m
    }

    #[test]
    fn everyone_is_at_rest_at_the_start() {
        for motion in [Motion::Peck, Motion::Wag, Motion::Watch(0.)] {
            let m = mover(motion);
            assert_eq!(m.target(0., vec3(50., 0., 50.)), 0.);
            assert_eq!(m.placed(), Mat4::IDENTITY);
        }
    }

    #[test]
    fn a_chicken_pecks_twice_then_rests() {
        let m = mover(Motion::Peck);
        let at = |beat: f32| m.target(beat * 4.2, Vec3::ZERO);
        assert!(at(0.06) > 0.55 && at(0.18) > 0.55);
        assert!(at(0.12) < 0.05);
        assert_eq!(at(0.5), 0.);
    }

    #[test]
    fn a_villager_turns_toward_a_walker_who_is_near() {
        // Faces +Z at rest. The walker stands to the east, then far away.
        let mut m = mover(Motion::Watch(0.));
        for _ in 0..240 {
            m.step(0., 1. / 60., vec3(5., 0., 6.));
        }
        assert!((m.angle - 0.785).abs() < 0.01, "{}", m.angle);
        // Never more than a look over the shoulder.
        assert_eq!(m.target(0., vec3(3., 0., 0.)), MOST);
        for _ in 0..240 {
            m.step(0., 1. / 60., vec3(30., 0., 3.));
        }
        assert!(m.angle.abs() < 0.01);
    }
}
