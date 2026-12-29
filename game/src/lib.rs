pub const PLOTS: [(i32, i32); 6] = [(-1, 0), (0, 0), (1, 0), (-1, 1), (0, 1), (1, 1)];
pub const MARKET: (i32, i32) = (3, 0);
pub const GROWTH: u32 = 5 * hill_engine::HZ;
#[derive(Clone, Default, Debug, PartialEq, Eq)]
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
        self.try_interact(tile);
    }

    fn try_interact(&mut self, tile: (i32, i32)) -> Option<FarmEvent> {
        if tile == MARKET {
            let count = self.turnips;
            if count == 0 {
                return None;
            }
            let earned = count.checked_mul(5)?;
            self.coins = self.coins.checked_add(earned)?;
            self.turnips = 0;
            return Some(FarmEvent::Sold { count, earned });
        }
        let i = PLOTS.iter().position(|&p| p == tile)?;
        match self.plots[i] {
            None => {
                self.plots[i] = Some(0);
                Some(FarmEvent::Planted(tile))
            }
            Some(GROWTH) => {
                self.turnips = self.turnips.checked_add(1)?;
                self.plots[i] = None;
                Some(FarmEvent::Harvested(tile))
            }
            _ => None,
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
pub mod atlas;
pub mod flock;
pub mod health;
pub mod ladon;
pub mod raid;
pub mod tale;
pub mod trial;
pub mod walk;

pub mod homestead;
pub mod world;
use homestead::FarmEvent;

#[test]
fn sale_overflow_preserves_inventory_and_balance() {
    let mut farm = Farm {
        turnips: 2,
        coins: u32::MAX - 1,
        ..Farm::default()
    };
    let before = farm.clone();
    assert_eq!(farm.try_interact(MARKET), None);
    assert_eq!(farm, before);
}
