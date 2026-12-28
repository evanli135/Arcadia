//! The story so far, and the work it asks for: sow, reap, carry and sell.
//!
//! Demeter came to Onkeion looking for her daughter and stayed. She sends the
//! player to farm it. Her son Ploutos, god of the wealth that comes out of the
//! ground, keeps the market in Thelpusa and pays for what they grow.
//!
//! The script is the `say` function: one entry for each thing that can be
//! said. Everything else here only decides which entry is due.
use crate::atlas;

/// Ticks from sowing to ripe barley, at the physics rate.
pub const GROWTH: u32 = 25 * hill_engine::PHYSICS_HZ;
pub const PLOTS: usize = 6;
/// What one plot gives, what Ploutos pays for a sheaf and asks for a seed.
pub const YIELD: u32 = 2;
pub const PRICE: u32 = 3;
pub const SEED_COST: u32 = 1;
/// A bronze xiphos. With it each blow counts for two.
pub const SWORD_COST: u32 = 20;
/// How long a spoken line stays up, in ticks.
const HEARD: u32 = 9 * hill_engine::PHYSICS_HZ;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Plot {
    #[default]
    Bare,
    Growing(u32),
    Ripe,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Purse {
    pub seeds: u32,
    pub sheaves: u32,
    pub drachmae: u32,
    pub sword: bool,
}

/// Where the story stands. Each chapter names what the player should do next.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Chapter {
    #[default]
    Arrival,
    Sowing,
    Waiting,
    Reaping,
    Carrying,
    Returning,
    /// The first harvest is sold and reported. The player farms as they please.
    Settled,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Demeter,
    Ploutos,
}

/// Something the player can do where they stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Greet(Who),
    Sow(usize),
    Reap(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Line {
    pub speaker: &'static str,
    pub words: &'static str,
}

/// Every line in the story.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Welcome,
    SeedsAgain,
    Sown,
    Ripe,
    Reaped,
    Vale,
    Thelpusa,
    FirstSale,
    Sale,
    SeedBought,
    NothingToSell,
    Report,
    Blessing,
    Wolf,
    Boar,
    Crab,
    Taken,
    Driven,
    Fed,
    SwordBought,
}

pub fn say(cue: Cue) -> Line {
    use Cue::*;
    let (speaker, words) = match cue {
        Welcome => (
            "Demeter",
            "You came. I walked this valley looking for my daughter and found fallow ground and hungry people. Take this seed. The plots south of the road are yours.",
        ),
        SeedsAgain => (
            "Demeter",
            "The plots are south of the road, past the well. Barley first.",
        ),
        Sown => (
            "Demeter",
            "Barley wants patience. It ripens while you watch the road.",
        ),
        Ripe => ("", "The barley is ripe."),
        Reaped => (
            "Demeter",
            "Carry it east through the gate and across Asphodel Vale to Thelpusa. My son Ploutos keeps the market there.",
        ),
        Vale => ("", "Asphodel Vale. The road runs east to Thelpusa."),
        Thelpusa => (
            "",
            "Thelpusa. Ploutos sits by the market with his horn of plenty.",
        ),
        FirstSale => (
            "Ploutos",
            "Barley from Onkeion! I was born in a field ploughed three times, so I know good grain by its weight. I cannot see who deserves it, so I pay everyone the same. Tell my mother.",
        ),
        Sale => ("Ploutos", "Good weight. Here is your silver."),
        SeedBought => (
            "Ploutos",
            "Seed for your silver. Put it in the ground before you spend the rest.",
        ),
        NothingToSell => (
            "Ploutos",
            "Bring me grain and I will pay for it. Bring me silver and I will sell you seed.",
        ),
        Report => (
            "Demeter",
            "Sold, and at a fair price? Then Onkeion eats this winter. Keep the plots full. The roads are open to you.",
        ),
        Blessing => ("Demeter", "The ground remembers who tends it."),
        Wolf => (
            "",
            "Lycaon is at the east gate. He was a king before Zeus made him a wolf, and he still eats like one. Strike him with F.",
        ),
        Boar => (
            "",
            "The Erymanthian boar is through the east gate. Strike it with F before it reaches the village.",
        ),
        Crab => (
            "",
            "A giant crab is climbing out of the Ladon in the west. Strike it with F.",
        ),
        Taken => (
            "",
            "It has carried a villager off. Drive it away and they will come back.",
        ),
        Driven => (
            "",
            "It turns and runs. The village scrapes together a few drachmae for you.",
        ),
        Fed => ("", "It has what it came for, and goes."),
        SwordBought => (
            "Ploutos",
            "A xiphos, leaf-bladed, good bronze. Wealth that cannot defend itself is only bait.",
        ),
    };
    Line { speaker, words }
}

#[derive(Clone, Default)]
pub struct Tale {
    pub chapter: Chapter,
    pub purse: Purse,
    pub plots: [Plot; PLOTS],
    /// The line being spoken and the ticks it has left.
    spoken: Option<(Cue, u32)>,
    seen_vale: bool,
    seen_town: bool,
}

impl Tale {
    /// What to do next, for the corner of the screen.
    pub fn goal(&self) -> &'static str {
        match self.chapter {
            Chapter::Arrival => "Speak with Demeter at her temple, north up the road",
            Chapter::Sowing => "Sow the plots south of the road",
            Chapter::Waiting => "Wait for the barley to ripen",
            Chapter::Reaping => "Reap the barley",
            Chapter::Carrying => "Carry the barley east to Ploutos in Thelpusa",
            Chapter::Returning => "Tell Demeter the harvest is sold",
            Chapter::Settled => "Farm, sell and explore as you like",
        }
    }
    pub fn line(&self) -> Option<Line> {
        self.spoken.map(|(cue, _)| say(cue))
    }
    fn wants_sword(&self) -> bool {
        !self.purse.sword && self.purse.drachmae >= SWORD_COST
    }
    /// How many blows one swing counts for.
    pub fn blows(&self) -> u32 {
        if self.purse.sword { 2 } else { 1 }
    }

    /// Everything worth keeping between runs, as lines of `key value`.
    pub fn save(&self) -> String {
        let plots: Vec<String> = self
            .plots
            .iter()
            .map(|p| match p {
                Plot::Bare => "bare".to_string(),
                Plot::Growing(age) => age.to_string(),
                Plot::Ripe => "ripe".to_string(),
            })
            .collect();
        format!(
            "arcadia 1\nchapter {}\nseeds {}\nsheaves {}\ndrachmae {}\nsword {}\nseen {} {}\nplots {}\n",
            self.chapter as u8,
            self.purse.seeds,
            self.purse.sheaves,
            self.purse.drachmae,
            self.purse.sword as u8,
            self.seen_vale as u8,
            self.seen_town as u8,
            plots.join(" ")
        )
    }

    /// Reads what `save` wrote. `None` for anything else, so a damaged file
    /// starts the story over instead of half of it.
    pub fn load(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "arcadia 1" {
            return None;
        }
        let mut field = |key: &str| -> Option<Vec<&str>> {
            let mut words = lines.next()?.split(' ');
            (words.next()? == key).then(|| words.collect())
        };
        let number = |words: &[&str], i: usize| words.get(i)?.parse::<u32>().ok();
        let chapter = match number(&field("chapter")?, 0)? {
            0 => Chapter::Arrival,
            1 => Chapter::Sowing,
            2 => Chapter::Waiting,
            3 => Chapter::Reaping,
            4 => Chapter::Carrying,
            5 => Chapter::Returning,
            6 => Chapter::Settled,
            _ => return None,
        };
        let purse = Purse {
            seeds: number(&field("seeds")?, 0)?,
            sheaves: number(&field("sheaves")?, 0)?,
            drachmae: number(&field("drachmae")?, 0)?,
            sword: number(&field("sword")?, 0)? == 1,
        };
        let seen = field("seen")?;
        let (seen_vale, seen_town) = (number(&seen, 0)? == 1, number(&seen, 1)? == 1);
        let words = field("plots")?;
        if words.len() != PLOTS {
            return None;
        }
        let mut plots = [Plot::Bare; PLOTS];
        for (plot, word) in plots.iter_mut().zip(words) {
            *plot = match word {
                "bare" => Plot::Bare,
                "ripe" => Plot::Ripe,
                age => Plot::Growing(age.parse::<u32>().ok().filter(|a| *a < GROWTH)?),
            };
        }
        Some(Self {
            chapter,
            purse,
            plots,
            spoken: None,
            seen_vale,
            seen_town,
        })
    }

    /// Says a line that something outside the story's chapters calls for.
    pub fn tell(&mut self, cue: Cue) {
        self.speak(cue);
    }
    fn speak(&mut self, cue: Cue) -> Cue {
        self.spoken = Some((cue, HEARD));
        cue
    }

    /// One physics tick: barley grows and the spoken line fades.
    pub fn tick(&mut self) {
        let mut ripened = false;
        for plot in &mut self.plots {
            if let Plot::Growing(age) = plot {
                *age += 1;
                if *age >= GROWTH {
                    *plot = Plot::Ripe;
                    ripened = true;
                }
            }
        }
        if let Some((_, left)) = &mut self.spoken {
            *left -= 1;
            if *left == 0 {
                self.spoken = None;
            }
        }
        if ripened {
            if self.chapter == Chapter::Waiting {
                self.chapter = Chapter::Reaping;
            }
            if !self.plots.iter().any(|p| matches!(p, Plot::Growing(_))) {
                self.speak(Cue::Ripe);
            }
        }
    }

    /// Called when the player walks into a place.
    pub fn arrive(&mut self, place: &str) -> Option<Cue> {
        let seen = match place {
            "asphodel_vale" => &mut self.seen_vale,
            "thelpusa" => &mut self.seen_town,
            _ => return None,
        };
        if std::mem::replace(seen, true) {
            return None;
        }
        Some(self.speak(if place == "thelpusa" {
            Cue::Thelpusa
        } else {
            Cue::Vale
        }))
    }

    /// The words for the prompt, or `None` if the deed cannot be done now.
    pub fn offer(&self, deed: Deed) -> Option<&'static str> {
        match deed {
            Deed::Greet(Who::Demeter) => Some("Speak with Demeter"),
            Deed::Greet(Who::Ploutos) if self.purse.sheaves > 0 => {
                Some("Sell your barley to Ploutos")
            }
            Deed::Greet(Who::Ploutos) if self.wants_sword() => {
                Some("Buy a bronze sword from Ploutos for 20 drachmae")
            }
            Deed::Greet(Who::Ploutos) if self.purse.drachmae >= SEED_COST => {
                Some("Buy barley seed from Ploutos")
            }
            Deed::Greet(Who::Ploutos) => Some("Speak with Ploutos"),
            Deed::Sow(i) if self.plots[i] == Plot::Bare && self.purse.seeds > 0 => {
                Some("Sow barley")
            }
            Deed::Reap(i) if self.plots[i] == Plot::Ripe => Some("Reap the barley"),
            _ => None,
        }
    }

    /// Does the deed. Returns what was said, if anything.
    pub fn act(&mut self, deed: Deed) -> Option<Cue> {
        self.offer(deed)?;
        let cue = match deed {
            Deed::Greet(Who::Demeter) => match self.chapter {
                Chapter::Arrival => {
                    self.purse.seeds += PLOTS as u32;
                    self.chapter = Chapter::Sowing;
                    Cue::Welcome
                }
                Chapter::Sowing => Cue::SeedsAgain,
                Chapter::Waiting | Chapter::Reaping => Cue::Sown,
                Chapter::Carrying => Cue::Reaped,
                Chapter::Returning => {
                    self.chapter = Chapter::Settled;
                    Cue::Report
                }
                Chapter::Settled => Cue::Blessing,
            },
            Deed::Greet(Who::Ploutos) => {
                if self.purse.sheaves > 0 {
                    let first = self.chapter == Chapter::Carrying;
                    self.purse.drachmae += self.purse.sheaves * PRICE;
                    self.purse.sheaves = 0;
                    if first {
                        self.chapter = Chapter::Returning;
                        Cue::FirstSale
                    } else {
                        Cue::Sale
                    }
                } else if self.wants_sword() {
                    self.purse.drachmae -= SWORD_COST;
                    self.purse.sword = true;
                    Cue::SwordBought
                } else if self.purse.drachmae >= SEED_COST {
                    // Buys enough to fill the plots, or what the purse allows.
                    let want = (PLOTS as u32).saturating_sub(self.purse.seeds).max(1);
                    let bought = want.min(self.purse.drachmae / SEED_COST);
                    self.purse.drachmae -= bought * SEED_COST;
                    self.purse.seeds += bought;
                    Cue::SeedBought
                } else {
                    Cue::NothingToSell
                }
            }
            Deed::Sow(i) => {
                self.purse.seeds -= 1;
                self.plots[i] = Plot::Growing(0);
                if self.chapter != Chapter::Sowing {
                    return None;
                }
                // The story moves on once the seed is all in the ground.
                if self.purse.seeds > 0 && self.plots.contains(&Plot::Bare) {
                    return None;
                }
                self.chapter = Chapter::Waiting;
                Cue::Sown
            }
            Deed::Reap(i) => {
                self.plots[i] = Plot::Bare;
                self.purse.sheaves += YIELD;
                if self.chapter != Chapter::Reaping || self.plots.iter().any(|p| *p != Plot::Bare) {
                    return None;
                }
                self.chapter = Chapter::Carrying;
                Cue::Reaped
            }
        };
        Some(self.speak(cue))
    }
}

/// The places the first journey passes through, in order.
pub fn first_journey() -> [&'static str; 3] {
    [atlas::HOME, "asphodel_vale", "thelpusa"]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grow(tale: &mut Tale) {
        for _ in 0..GROWTH {
            tale.tick();
        }
    }

    #[test]
    fn the_first_harvest_can_be_played_from_start_to_finish() {
        let mut t = Tale::default();
        // Nothing can be sown before Demeter gives the seed.
        assert_eq!(t.offer(Deed::Sow(0)), None);
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Welcome));
        assert_eq!((t.chapter, t.purse.seeds), (Chapter::Sowing, 6));
        for i in 0..PLOTS {
            let said = t.act(Deed::Sow(i));
            assert_eq!(said, (i == PLOTS - 1).then_some(Cue::Sown));
        }
        assert_eq!(t.chapter, Chapter::Waiting);
        assert_eq!(t.offer(Deed::Reap(0)), None);
        grow(&mut t);
        assert_eq!(t.chapter, Chapter::Reaping);
        assert_eq!(t.line(), Some(say(Cue::Ripe)));
        for i in 0..PLOTS {
            t.act(Deed::Reap(i));
        }
        assert_eq!((t.chapter, t.purse.sheaves), (Chapter::Carrying, 12));
        // The road is the one the map gives.
        let road = first_journey();
        for pair in road.windows(2) {
            assert!(atlas::roads(pair[0]).iter().any(|r| r.1 == pair[1]));
        }
        assert_eq!(t.arrive("asphodel_vale"), Some(Cue::Vale));
        assert_eq!(t.arrive("asphodel_vale"), None);
        assert_eq!(t.arrive("thelpusa"), Some(Cue::Thelpusa));
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::FirstSale));
        assert_eq!((t.purse.sheaves, t.purse.drachmae), (0, 36));
        assert_eq!(t.chapter, Chapter::Returning);
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Report));
        assert_eq!(t.chapter, Chapter::Settled);
    }

    #[test]
    fn farming_after_the_story_turns_a_profit() {
        let mut t = Tale {
            chapter: Chapter::Settled,
            ..Tale::default()
        };
        t.purse.drachmae = 4;
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SeedBought));
        assert_eq!((t.purse.seeds, t.purse.drachmae), (4, 0));
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::NothingToSell));
        for i in 0..4 {
            assert_eq!(t.act(Deed::Sow(i)), None);
        }
        assert_eq!(t.offer(Deed::Sow(4)), None);
        grow(&mut t);
        for i in 0..4 {
            t.act(Deed::Reap(i));
        }
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::Sale));
        assert_eq!(t.purse.drachmae, 24);
    }

    #[test]
    fn a_saved_story_reads_back_the_same_and_damage_is_refused() {
        let mut t = Tale::default();
        t.act(Deed::Greet(Who::Demeter));
        for i in 0..4 {
            t.act(Deed::Sow(i));
        }
        for _ in 0..100 {
            t.tick();
        }
        t.plots[1] = Plot::Ripe;
        t.purse.drachmae = 41;
        t.purse.sword = true;
        t.arrive("asphodel_vale");
        let saved = t.save();
        let back = Tale::load(&saved).expect("reads its own save");
        assert_eq!(back.save(), saved);
        assert_eq!(
            (back.chapter, back.purse, back.plots),
            (t.chapter, t.purse, t.plots)
        );
        assert_eq!(back.line(), None);
        for bad in [
            "",
            "arcadia 2\n",
            &saved.replace("plots", "plot"),
            &saved.replace("chapter 1", "chapter 9"),
            &saved[..saved.len() - 9],
        ] {
            assert!(Tale::load(bad).is_none(), "{bad:?}");
        }
    }

    #[test]
    fn a_sword_costs_twenty_drachmae_and_doubles_a_blow() {
        let mut t = Tale {
            chapter: Chapter::Settled,
            ..Tale::default()
        };
        t.purse.drachmae = 25;
        assert_eq!(t.blows(), 1);
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SwordBought));
        assert_eq!((t.purse.sword, t.purse.drachmae, t.blows()), (true, 5, 2));
        // Only one sword. After that silver buys seed again.
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SeedBought));
    }

    #[test]
    fn a_line_fades_and_every_line_has_words() {
        let mut t = Tale::default();
        t.act(Deed::Greet(Who::Demeter));
        for _ in 0..HEARD - 1 {
            t.tick();
        }
        assert!(t.line().is_some());
        t.tick();
        assert_eq!(t.line(), None);
        use Cue::*;
        for cue in [
            Welcome,
            SeedsAgain,
            Sown,
            Ripe,
            Reaped,
            Vale,
            Thelpusa,
            FirstSale,
            Sale,
            SeedBought,
            NothingToSell,
            Report,
            Blessing,
            Wolf,
            Boar,
            Crab,
            Taken,
            Driven,
            Fed,
            SwordBought,
        ] {
            let words = say(cue).words;
            assert!(words.len() > 10 && words.len() < 200, "{cue:?}");
        }
    }
}
