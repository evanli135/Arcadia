/// Limits catch-up after a stall so returning from sleep cannot skip a season.
#[derive(Default)]
pub struct Clock(f64);
pub const HZ: u32 = 30;
pub const PHYSICS_HZ: u32 = HZ * 2;
pub const PHYSICS_STEP: f32 = 1. / PHYSICS_HZ as f32;

impl Clock {
    pub fn fraction(&self) -> f32 {
        self.0 as f32
    }
    pub fn advance(&mut self, seconds: f64) -> u32 {
        self.advance_at(seconds, HZ)
    }
    pub fn advance_physics(&mut self, seconds: f64) -> u32 {
        self.advance_at(seconds, PHYSICS_HZ)
    }
    fn advance_at(&mut self, seconds: f64, hz: u32) -> u32 {
        // A bad frame sample must not poison all subsequent frames.
        if !seconds.is_finite() {
            return 0;
        }
        self.0 += seconds.clamp(0., 0.25) * hz as f64;
        // Repeated fractional frames (e.g. 144 Hz) can land a few ulps
        // below an integer. Snap only within floating-point roundoff.
        let n = (self.0 + 16. * f64::EPSILON).floor();
        self.0 = (self.0 - n).max(0.);
        n as u32
    }
}
#[test]
fn keeps_fractional_ticks() {
    let mut clock = Clock::default();
    assert_eq!(clock.advance(0.05), 1);
    assert_eq!(clock.advance(0.05), 2);
    assert_eq!(clock.advance(60.), 7);
}

#[test]
fn invalid_frame_does_not_lose_physics_carry() {
    let mut clock = Clock::default();
    let half = 0.5 / PHYSICS_HZ as f64;
    assert_eq!(clock.advance_physics(half), 0);
    for dt in [f64::NAN, f64::INFINITY, -1.] {
        assert_eq!(clock.advance_physics(dt), 0);
        assert_eq!(clock.fraction(), 0.5);
    }
    assert_eq!(clock.advance_physics(half), 1);
    assert_eq!(clock.advance_physics(12.), PHYSICS_HZ / 4);
}

#[test]
fn partial_frame_stays_pending_until_boundary() {
    let mut clock = Clock::default();
    let step = 1. / PHYSICS_HZ as f64;
    assert_eq!(clock.advance_physics(step - 1e-8), 0);
    assert_eq!(clock.advance_physics(1e-8), 1);
    assert_eq!(clock.advance_physics(0.), 0);
}
