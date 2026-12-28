pub const PLOTS: [(i32, i32); 6] = [(-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
pub const MARKET: (i32, i32) = (3, 0);
pub const GROWTH: u32 = 150;
#[derive(Default)]
pub struct Farm {
    pub plots: [Option<u32>; 6],
    pub turnips: u32,
    pub coins: u32,
}
impl Farm {
    pub fn tick(&mut self) {
        for age in self.plots.iter_mut().flatten() {
            *age = (*age + 1).min(GROWTH);
        }
    }
    pub fn prompt(&self, tile: (i32, i32)) -> &'static str {
        if tile == MARKET {
            return "Sell all turnips  /  5g each";
        }
        match PLOTS.iter().position(|&p| p == tile).map(|i| self.plots[i]) {
            None => "Walk onto soil or the gold mat",
            Some(None) => "Plant turnip",
            Some(Some(GROWTH)) => "Harvest turnip",
            _ => "Growing...",
        }
    }
    pub fn interact(&mut self, tile: (i32, i32)) {
        if tile == MARKET {
            self.coins += 5 * self.turnips;
            self.turnips = 0;
        }
        if let Some(i) = PLOTS.iter().position(|&p| p == tile) {
            match self.plots[i] {
                None => self.plots[i] = Some(0),
                Some(GROWTH) => {
                    self.turnips += 1;
                    self.plots[i] = None;
                }
                _ => {}
            }
        }
    }
}
#[test]
fn harvest_and_sell_once() {
    let mut farm = Farm::default();
    let tile = PLOTS[0];
    farm.interact(tile);
    for _ in 1..GROWTH {
        farm.tick();
    }
    farm.interact(tile);
    assert_eq!(farm.turnips, 0);
    farm.tick();
    farm.interact(tile);
    assert_eq!(farm.turnips, 1);
    assert_eq!(farm.plots[0], None);
    farm.interact(MARKET);
    farm.interact(MARKET);
    assert_eq!((farm.coins, farm.turnips), (5, 0));
}
pub mod ladon;
pub mod walk;
