//! Meters, kilograms and seconds. Positive Z is downstream (south).
use glam::{Quat, Vec3, vec3};
pub const BANK: f32 = -19.;
pub const FAR: f32 = -55.;
pub const LEVEL: f32 = -1.15;
pub const SIDE: f32 = 1.18;
pub use hill_engine::PHYSICS_STEP as STEP;
pub const FLOW: f32 = 6.;
pub const REACH: f32 = 110.;
pub const DOCK_Z: f32 = 5.6;
pub const DOCK_END: f32 = BANK - 5.;
pub const DOCK_START: f32 = BANK + 2.;
pub const HALF_WIDTH: f32 = 1.1;
pub const DECK: f32 = LEVEL + 0.60;
pub fn on_dock(x: f32, z: f32) -> bool {
    (DOCK_END..=DOCK_START).contains(&x) && (z - DOCK_Z).abs() <= HALF_WIDTH
}
const PERIOD: u32 = 6 * hill_engine::PHYSICS_HZ;

pub fn height(x: f32, z: f32, t: f32) -> f32 {
    let fade = ((BANK - x).min(x - FAR) * 0.6).clamp(0., 1.);
    let s = z - FLOW * t;
    let bend = 1.13 * (0.83 * x + 0.45 * s).sin() + 0.81 * (0.41 * x - 0.51 * s).cos();
    LEVEL
        + fade
            * (0.145 * (s * 1.6 + x * 0.63 + bend).sin()
                + 0.083 * (s * 2.4 - x * 1.19 + t - bend * 0.5).sin()
                + 0.05 * (s * 3.3 + x * 1.7).sin())
}

fn current(p: Vec3, t: f32) -> Vec3 {
    let edge = (BANK - p.x).min(p.x - FAR);
    let cross = 0.54 * (p.z * 0.42 + t * 0.7).sin() + 0.33 * (t + p.z * 0.12).cos();
    let inward = (p.x + 37.).signum() * (2.5 - edge).max(0.);
    vec3(
        cross - inward,
        0.,
        FLOW + 0.43 * (p.x * 0.8 + p.z * 0.12).sin(),
    )
}

#[derive(Clone)]
pub struct DriftBox {
    pub center: Vec3,
    pub rotation: Quat,
    velocity: Vec3,
    spin: Vec3,
}
impl DriftBox {
    fn new(x: f32) -> Self {
        Self {
            center: vec3(x, LEVEL - 3., -REACH + 2.),
            rotation: Quat::from_rotation_y(x),
            velocity: Vec3::ZERO,
            spin: Vec3::ZERO,
        }
    }
    fn integrate(&mut self, time: f32) {
        // Integrate pressure and drag at eight equal volume samples. Submerged
        // volume displaces water, and off-center forces supply roll, pitch and yaw.
        let mass = SIDE.powi(3) * 475.;
        let inertia = mass * SIDE * SIDE / 6.;
        let mut force = -Vec3::Y * 9.81 * mass;
        let mut torque = Vec3::ZERO;
        for i in 0..8 {
            let sign = |bit| if i & bit == 0 { -1. } else { 1. };
            let arm = self.rotation * vec3(sign(1), sign(2), sign(4)) * SIDE * 0.25;
            let p = self.center + arm;
            let wet = ((height(p.x, p.z, time) - p.y) / (SIDE * 0.5) + 0.5).clamp(0., 1.);
            let relative = current(p, time) - self.velocity - self.spin.cross(arm);
            let buoyancy = Vec3::Y * (1000. * 9.81 * SIDE.powi(3) / 8.);
            let drag = relative * vec3(2.6, 4.8, 2.6) * (mass / 8.);
            let f = (buoyancy + drag) * wet;
            force += f;
            torque += arm.cross(f);
        }
        self.velocity += STEP * force / mass;
        self.center += STEP * self.velocity;
        self.spin += STEP * torque / inertia;
        self.rotation = (Quat::from_scaled_axis(self.spin * STEP) * self.rotation).normalize();
    }
}

#[derive(Clone, Default)]
pub struct River {
    pub boxes: Vec<DriftBox>,
    ticks: u64,
}
impl River {
    pub fn time(&self) -> f32 {
        self.ticks as f32 * STEP
    }
    pub fn step(&mut self) {
        if self.ticks.is_multiple_of(PERIOD as u64) {
            let lane = (self.ticks / PERIOD as u64) % 3;
            self.boxes
                .push(DriftBox::new([-29., -32., -28.][lane as usize]));
        }
        let t = self.time();
        for b in &mut self.boxes {
            b.integrate(t);
        }
        self.boxes.retain(|b| b.center.z < REACH - 1.);
        self.ticks += 1;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_accelerates_and_floats_cargo() {
        let mut b = DriftBox::new(-24.);
        b.integrate(0.);
        assert!(b.velocity.y > 0. && b.velocity.z > 0. && b.velocity.z < FLOW);
        for i in 1..1200 {
            b.integrate(i as f32 * STEP);
        }
        assert!(b.center.z > 0. && (b.center.y - LEVEL).abs() < 0.5);
        assert!(b.spin.length() > 0.001 && b.rotation.is_normalized());
        b.center.y = 5.;
        b.velocity = Vec3::ZERO;
        b.integrate(10.);
        assert!(b.velocity.y < 0. && b.velocity.z == 0.);
    }
    #[test]
    fn repeated_passes_stay_in_channel() {
        let mut river = River::default();
        river.step();
        assert!(river.boxes[0].center.y + SIDE < LEVEL);
        let mut passes = 0;
        for _ in 0..5400 {
            river.step();
            assert!(river.boxes.len() <= 7);
            for b in &river.boxes {
                assert!((FAR + SIDE..BANK - SIDE).contains(&b.center.x));
                if (b.center.z - DOCK_Z).abs() < HALF_WIDTH + SIDE {
                    assert!(b.center.x + SIDE < DOCK_END);
                }
                if b.center.z.abs() < 0.05 {
                    passes += 1;
                }
            }
        }
        assert!(passes >= 10);
    }
}
