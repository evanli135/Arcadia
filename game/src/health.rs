//! The player's health. It sits on top of the walker's own death and
//! respawn: drowning in the Ladon is the walker's business, and being worn
//! down by monsters is this.
//!
//! Health is counted in half hearts. A monster's touch costs a whole heart,
//! or half of one in armor, no more than once a second. Left alone for a
//! while, it mends by itself.

const HZ: u32 = hill_engine::PHYSICS_HZ;
/// Five hearts.
pub const FULL: u32 = 10;
/// Ticks between one hurt and the next, before mending starts, and between
/// each half heart mended.
const SPARED: u32 = HZ;
const REST: u32 = 6 * HZ;
const MEND: u32 = 2 * HZ;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Health {
    pub left: u32,
    /// What it fills to: `FULL`, or more in a helmet.
    pub full: u32,
    /// Ticks since the last hurt.
    pub since: u32,
}

impl Default for Health {
    fn default() -> Self {
        Self {
            left: FULL,
            full: FULL,
            since: REST,
        }
    }
}

impl Health {
    /// One physics tick. `touched` is whether a monster is on the player.
    /// True when the last of it goes: the player has fallen, and it is
    /// filled again for when they wake.
    pub fn tick(&mut self, touched: bool, armored: bool) -> bool {
        self.since = self.since.saturating_add(1);
        if touched && self.since >= SPARED {
            self.since = 0;
            self.left = self.left.saturating_sub(if armored { 1 } else { 2 });
            if self.left == 0 {
                self.left = self.full;
                self.since = REST;
                return true;
            }
        } else if self.left < self.full
            && self.since >= REST
            && (self.since - REST).is_multiple_of(MEND)
        {
            self.left += 1;
        }
        false
    }
    /// Sets what it fills to. Putting a helmet on fills the new heart.
    pub fn fit(&mut self, full: u32) {
        if full > self.full {
            self.left += full - self.full;
        }
        self.full = full;
        self.left = self.left.min(full);
    }
    /// True for a moment after a hurt, for the screen to flash.
    pub fn stung(&self) -> bool {
        self.since < HZ / 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ticks under a monster until the player falls.
    fn lasts(armored: bool) -> u32 {
        let mut h = Health::default();
        (1..).find(|_| h.tick(true, armored)).unwrap()
    }

    #[test]
    fn five_touches_fell_the_player_and_armor_doubles_that() {
        // The first touch lands at once, the rest a second apart.
        assert_eq!(lasts(false), 1 + 4 * HZ);
        assert_eq!(lasts(true), 1 + 9 * HZ);
    }

    #[test]
    fn a_helmet_adds_a_heart() {
        let mut h = Health::default();
        h.tick(true, false);
        h.fit(FULL + 2);
        assert_eq!((h.left, h.full), (FULL, FULL + 2));
        h.fit(FULL + 2);
        assert_eq!(h.left, FULL);
        while !h.tick(true, false) {}
        assert_eq!(h.left, FULL + 2);
    }

    #[test]
    fn falling_fills_it_again() {
        let mut h = Health::default();
        while !h.tick(true, false) {}
        assert_eq!(h.left, FULL);
    }

    #[test]
    fn it_mends_after_a_rest_and_not_before() {
        let mut h = Health::default();
        h.tick(true, false);
        assert_eq!(h.left, FULL - 2);
        assert!(h.stung());
        for _ in 0..REST - 1 {
            h.tick(false, false);
        }
        assert_eq!(h.left, FULL - 2);
        h.tick(false, false);
        assert_eq!(h.left, FULL - 1);
        for _ in 0..MEND {
            h.tick(false, false);
        }
        assert_eq!(h.left, FULL);
        for _ in 0..10 * MEND {
            h.tick(false, false);
        }
        assert_eq!(h.left, FULL);
    }
}
