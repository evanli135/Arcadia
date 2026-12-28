/// Limits catch-up after a stall so returning from sleep cannot skip a season.
#[derive(Default)]
pub struct Clock(f64);
pub const HZ: u32 = 30;
impl Clock {
    pub fn fraction(&self) -> f32 {
        self.0 as f32
    }
    pub fn advance(&mut self, seconds: f64) -> u32 {
        self.advance_at(seconds, HZ)
    }
    pub fn advance_physics(&mut self, seconds: f64) -> u32 {
        self.advance_at(seconds, HZ * 2)
    }
    fn advance_at(&mut self, seconds: f64, hz: u32) -> u32 {
        self.0 += seconds.clamp(0., 0.25) * hz as f64;
        let n = self.0.floor();
        self.0 -= n;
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
