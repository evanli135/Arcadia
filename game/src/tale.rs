//! The story so far, and the work it asks for: sow, reap, carry and sell.
//!
//! Demeter came to Onkeion looking for her daughter and stayed. She sends the
//! player to farm it. Her son Ploutos, god of the wealth that comes out of the
//! ground, keeps the market in Thelpusa and pays for what they grow.
//!
//! The script is the `say` function: one entry for each thing that can be
//! said. Everything else here only decides which entry is due.
use crate::atlas;
use crate::trial::{TRIALS, Trial};

/// Ticks from sowing to ripe barley, at the physics rate. The undying wheat
/// takes twice as long.
pub const GROWTH: u32 = 25 * hill_engine::PHYSICS_HZ;
pub const GOLDEN_GROWTH: u32 = 2 * GROWTH;
pub const PLOTS: usize = 6;
/// What one plot gives, what Ploutos pays for a sheaf and asks for a seed.
pub const YIELD: u32 = 2;
pub const PRICE: u32 = 3;
pub const SEED_COST: u32 = 1;
/// A bronze xiphos. With it each blow counts for two.
pub const SWORD_COST: u32 = 20;
/// A bronze breastplate. In it a monster's touch hurts half as much.
pub const ARMOR_COST: u32 = 30;
/// What it costs to mend a broken gate, and what a god gives on first meeting.
pub const MEND_COST: u32 = 3;
/// What Pan pays for bringing his strays in.
pub const HERDING: u32 = 8;
/// A fish bites this long after the cast, give or take, and stays on the
/// line this long.
const BITE: u32 = 3 * hill_engine::PHYSICS_HZ;
const HOOKED: u32 = 3 * hill_engine::PHYSICS_HZ / 2;

/// What the farmer can put up in Onkeion, once, for silver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Work {
    /// A fed monster no longer flattens a plot on its way out.
    Scarecrow,
    /// Ploutos pays one drachma more a basket for stored grain.
    Store,
    /// Monsters come half as often.
    Shrine,
}

pub const WORKS: [Work; 3] = [Work::Scarecrow, Work::Store, Work::Shrine];

impl Work {
    pub fn cost(self) -> u32 {
        [15, 40, 30][self as usize]
    }
    fn name(self) -> &'static str {
        ["a scarecrow", "a grain store", "a shrine to Demeter"][self as usize]
    }
}
pub const FAVOR: u32 = 5;
/// Lumps of ore at the Black Crag, all of which the forged sword needs, and
/// what a god pays for a trial done.
pub const ORE: u32 = 3;
pub const THANKS: u32 = 10;
/// How long a spoken line stays up, in ticks.
const HEARD: u32 = 9 * hill_engine::PHYSICS_HZ;

/// What can be sown. Ploutos stocks better seed as the gods come round:
/// each kind takes longer, costs more, and fills more baskets.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Crop {
    #[default]
    Barley,
    Wheat,
    Grape,
    Olive,
    Pomegranate,
}

pub const CROPS: [Crop; 5] = [
    Crop::Barley,
    Crop::Wheat,
    Crop::Grape,
    Crop::Olive,
    Crop::Pomegranate,
];

impl Crop {
    pub fn name(self) -> &'static str {
        ["barley", "wheat", "grapes", "olives", "pomegranates"][self as usize]
    }
    /// Ticks from sowing to ripe.
    pub fn growth(self) -> u32 {
        [25, 30, 38, 46, 55][self as usize] * hill_engine::PHYSICS_HZ
    }
    /// Baskets one plot gives. Ploutos pays `PRICE` for each.
    pub fn harvest(self) -> u32 {
        [YIELD, 3, 5, 7, 10][self as usize]
    }
    pub fn seed_cost(self) -> u32 {
        [SEED_COST, 2, 3, 4, 6][self as usize]
    }
    /// The best kind Ploutos stocks after this many trials.
    pub fn stocked(trials: usize) -> Self {
        CROPS[[0, 1, 2, 3, 3, 4][trials.min(5)]]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Plot {
    #[default]
    Bare,
    Growing(u32),
    Ripe,
    /// The undying wheat, growing and ripe.
    Golden(u32),
    GoldenRipe,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Purse {
    pub seeds: u32,
    pub sheaves: u32,
    pub drachmae: u32,
    pub sword: bool,
    /// The one seed the veiled daughter gives, and the sheaf it becomes.
    pub golden_seed: bool,
    pub ambrosia: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Gate {
    #[default]
    Open,
    Shut,
    Broken,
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
    /// The first harvest is sold. The village still has to be kept safe.
    Settled,
    /// Earning the favor of the five gods of the outlying regions.
    Trials,
    /// Sent south for the undying seed.
    Errand,
    Golden,
    Tending,
    Gleaning,
    Offering,
    /// The end. The monsters stay away and the farm is the player's.
    Peace,
}

const CHAPTERS: [Chapter; 14] = [
    Chapter::Arrival,
    Chapter::Sowing,
    Chapter::Waiting,
    Chapter::Reaping,
    Chapter::Carrying,
    Chapter::Returning,
    Chapter::Settled,
    Chapter::Trials,
    Chapter::Errand,
    Chapter::Golden,
    Chapter::Tending,
    Chapter::Gleaning,
    Chapter::Offering,
    Chapter::Peace,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Demeter,
    Ploutos,
    /// Demeter's second daughter, whose name is not spoken.
    Daughter,
    Persephone,
    Poseidon,
    Artemis,
    Pan,
    Hephaestus,
    Ares,
}

impl Who {
    /// The god a model from the art kit shows, by its file name.
    pub fn of(model: &str) -> Option<Self> {
        Some(match model {
            "god_demeter" => Who::Demeter,
            "god_ploutos" => Who::Ploutos,
            "god_unnamed_daughter" => Who::Daughter,
            "god_persephone" => Who::Persephone,
            "god_poseidon" => Who::Poseidon,
            "god_artemis" => Who::Artemis,
            "god_pan" => Who::Pan,
            "god_hephaestus" => Who::Hephaestus,
            "god_ares" => Who::Ares,
            _ => return None,
        })
    }
    fn name(self) -> &'static str {
        match self {
            Who::Demeter => "Demeter",
            Who::Ploutos => "Ploutos",
            Who::Daughter => "the veiled daughter",
            Who::Persephone => "Persephone",
            Who::Poseidon => "Poseidon",
            Who::Artemis => "Artemis",
            Who::Pan => "Pan",
            Who::Hephaestus => "Hephaestus",
            Who::Ares => "Ares",
        }
    }
}

/// Something the player can do where they stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Deed {
    Greet(Who),
    Sow(usize),
    Reap(usize),
    /// Shut, open or mend the east gate.
    Gate,
    /// Break a lump of ore out of the Black Crag.
    Mine(usize),
    /// Cast a line off the dock, or pull it in.
    Fish,
    Build(Work),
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
    Alms,
    Sown,
    Ripe,
    Reaped,
    Vale,
    Thelpusa,
    FirstSale,
    Sale,
    SeedBought,
    NothingToSell,
    NewSeed,
    Report,
    Blessing,
    Wolf,
    Boar,
    Crab,
    Taken,
    Driven,
    Fed,
    Trampled,
    SwordBought,
    ArmorBought,
    Fell,
    KeepThemSafe,
    Errand,
    ErrandAgain,
    Veiled,
    VeiledSilent,
    GoldSown,
    GoldRipe,
    GoldReaped,
    Ending,
    GateShut,
    GateOpened,
    GateMended,
    GateBroke,
    Battering,
    Strays,
    Herded,
    Cast,
    Bite,
    Caught,
    TooSoon,
    GotAway,
    Scared,
    BuiltScarecrow,
    BuiltStore,
    BuiltShrine,
    Persephone,
    Poseidon,
    Artemis,
    Pan,
    Hephaestus,
    Ares,
    Trials,
    TrialsAgain,
    HephPick,
    HephWait,
    HephForged,
    Ore,
    PoseidonThanks,
    ArtemisThanks,
    PanThanks,
    AresThanks,
    WonRiver,
    WonWoods,
    WonHills,
    WonFallow,
}

pub const CUES: [Cue; 70] = {
    use Cue::*;
    [
        Welcome,
        SeedsAgain,
        Alms,
        Sown,
        Ripe,
        Reaped,
        Vale,
        Thelpusa,
        FirstSale,
        Sale,
        SeedBought,
        NothingToSell,
        NewSeed,
        Report,
        Blessing,
        Wolf,
        Boar,
        Crab,
        Taken,
        Driven,
        Fed,
        Trampled,
        SwordBought,
        ArmorBought,
        Fell,
        KeepThemSafe,
        Errand,
        ErrandAgain,
        Veiled,
        VeiledSilent,
        GoldSown,
        GoldRipe,
        GoldReaped,
        Ending,
        GateShut,
        GateOpened,
        GateMended,
        GateBroke,
        Battering,
        Strays,
        Herded,
        Cast,
        Bite,
        Caught,
        TooSoon,
        GotAway,
        Scared,
        BuiltScarecrow,
        BuiltStore,
        BuiltShrine,
        Persephone,
        Poseidon,
        Artemis,
        Pan,
        Hephaestus,
        Ares,
        Trials,
        TrialsAgain,
        HephPick,
        HephWait,
        HephForged,
        Ore,
        PoseidonThanks,
        ArtemisThanks,
        PanThanks,
        AresThanks,
        WonRiver,
        WonWoods,
        WonHills,
        WonFallow,
    ]
};

pub fn say(cue: Cue) -> Line {
    use Cue::*;
    let (speaker, words) = match cue {
        Welcome => (
            "Demeter",
            "You came. I walked this valley looking for my daughter and found fallow ground and hungry people. Take this seed. The plots south of the road are yours.",
        ),
        Alms => (
            "Demeter",
            "Nothing in your hands and nothing in the ground. It happens to every farmer once. Here is seed. Start small.",
        ),
        SeedsAgain => (
            "Demeter",
            "The plots are south of the road, past the well. Barley first.",
        ),
        Sown => (
            "Demeter",
            "Barley wants patience. It ripens while you watch the road.",
        ),
        Ripe => ("", "The field is ripe."),
        NewSeed => (
            "Ploutos",
            "The gods speak well of you, so my horn gives better. New seed. I have changed what you were carrying for it too. It is slower, and worth the wait.",
        ),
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
            "Sold, and at a fair price? Then Onkeion eats this winter. But fed people draw hungry things. Keep them safe, then come back to me.",
        ),
        Blessing => ("Demeter", "The ground remembers who tends it."),
        Wolf => (
            "",
            "Lycaon is at the east gate. He was a king before Zeus made him a wolf, and he still eats like one. Strike him with F.",
        ),
        Boar => (
            "",
            "The Erymanthian boar is at the east gate. Strike it with F before it reaches the village.",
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
        Strays => (
            "",
            "Three of Pan's sheep have strayed across the pasture. Walk up to one and it will follow you. Bring them to Pan.",
        ),
        Herded => (
            "Pan",
            "All three, and not a tuft missing. Eight drachmae, and my thanks. They will stray again. They always do.",
        ),
        Cast => ("", "The line is out. Wait for the float to dip."),
        Bite => ("", "The float dips. Pull!"),
        Caught => (
            "",
            "A Ladon carp, fat as a loaf. Ploutos will buy it by the basket.",
        ),
        TooSoon => ("", "Too soon. The hook comes up bare."),
        GotAway => ("", "Too slow. It has the bait and is gone."),
        Scared => (
            "",
            "It has what it came for. It shies at the scarecrow and leaves your field alone.",
        ),
        BuiltScarecrow => (
            "",
            "The scarecrow is up. Nothing with sense will cross the plots now.",
        ),
        BuiltStore => (
            "",
            "The grain store is built. Dry grain keeps, and Ploutos pays more for it.",
        ),
        BuiltShrine => (
            "Demeter",
            "A shrine, with my torch on it. They will think twice now. Expect them half as often.",
        ),
        Trampled => (
            "",
            "It has what it came for, and goes out through your field. A plot is trampled flat.",
        ),
        ArmorBought => (
            "Ploutos",
            "A breastplate, hammered to fit. It will not stop a boar. It will make the boar work for it.",
        ),
        Fell => (
            "Demeter",
            "I found you on the road and carried you home. The barley you had on you is gone. Rest, then go again.",
        ),
        SwordBought => (
            "Ploutos",
            "A xiphos, leaf-bladed, good bronze. Wealth that cannot defend itself is only bait.",
        ),
        KeepThemSafe => (
            "Demeter",
            "Not yet. Something will come down the road for my people. Send it back the way it came, then speak to me.",
        ),
        Errand => (
            "Demeter",
            "You have fed them and kept them. One thing more. I have a second daughter, below, in the Sunless Garden. Her name is not spoken. She keeps a grain that does not die. Take the south road and ask her for it.",
        ),
        ErrandAgain => ("Demeter", "South, and down. She will know who sent you."),
        Veiled => (
            "The veiled daughter",
            "My mother sends a farmer and not a hero. Good. Heroes take. Here is one seed. Sow it where barley grew, and guard it. It ripens gold.",
        ),
        VeiledSilent => ("", "She does not turn her veil toward you."),
        GoldSown => (
            "",
            "The seed takes at once. It will be slow to ripen. The monsters will not wait for it.",
        ),
        GoldRipe => (
            "",
            "The undying wheat is ripe. It shines like the lamps of the Garden.",
        ),
        GoldReaped => ("", "One sheaf, heavy as bronze. Take it to Demeter."),
        Ending => (
            "Demeter",
            "Ambrosial wheat, grown in Arcadian ground by mortal hands. While it seeds here nothing that hungers will cross the wall. I came to this valley grieving. You have made it a home. Onkeion is yours.",
        ),
        GateShut => (
            "",
            "The gate is shut and barred. Nothing comes through without breaking it.",
        ),
        GateOpened => ("", "The gate stands open."),
        GateMended => (
            "",
            "New bars, new hinges. The gate is whole and stands open.",
        ),
        GateBroke => (
            "",
            "The bars give way. The gate is broken and it is through.",
        ),
        Battering => ("", "Something is battering at the east gate."),
        Persephone => (
            "Persephone",
            "You farm for my mother. Tell her the asphodel is in flower, and that I am well for half of every year. Take this for the road.",
        ),
        Poseidon => (
            "Poseidon",
            "The Ladon is mine and so are its horses. A crab has come up it and scattered the frogs and the mice, who were at war and happy. Send it back down and I will speak for you.",
        ),
        PoseidonThanks => (
            "Poseidon",
            "Take this bucket. It was filled at the Ladon and will not empty. Your crops will not thirst.",
        ),
        Artemis => (
            "Artemis",
            "I count every deer in these woods and I am short by three. Lycaon dens past the altar. He was a king. Do not expect him to run at the first blow.",
        ),
        ArtemisThanks => (
            "Artemis",
            "Take this bow. It reaches where a blade cannot. Aim true, it forgives nothing.",
        ),
        Pan => (
            "Pan",
            "Arcadia was mine before there were farms in it. I do not mind farms. I mind that boar. It is among my flocks on the high pasture. See to it, neighbor.",
        ),
        PanThanks => (
            "Pan",
            "Take this scythe. One stroke, and every ripe plot is in.",
        ),
        Hephaestus => (
            "Hephaestus",
            "Good bronze. Mind the edge. It will not need doing twice.",
        ),
        HephPick => (
            "Hephaestus",
            "They threw me off a mountain and I landed on my feet, more or less. Take this pick. There are three good lumps of ore in the rock by the forge. Bring them and I will make you something.",
        ),
        HephWait => (
            "Hephaestus",
            "Three lumps. The red veins, by the forge. I can wait. The fire cannot.",
        ),
        HephForged => (
            "Hephaestus",
            "There. Folded bronze, and a channel for the light. Each blow counts for three. Tell your goddess the smith sends it.",
        ),
        Ore => ("", "A lump of red ore comes free."),
        Ares => (
            "Ares",
            "A farmer who hits things. I have seen worse soldiers. The birds of Stymphalos roost in my country and shed bronze on my men. Three of them. Show me.",
        ),
        AresThanks => (
            "Ares",
            "Take this helmet. It has stopped worse than a boar.",
        ),
        Trials => (
            "Demeter",
            "You have fed them and kept them. Now the others must agree that Onkeion stands. Five gods hold the country around us: the smith, the sea lord, the huntress, the goat god and the god of war. Do what each asks.",
        ),
        TrialsAgain => (
            "Demeter",
            "Not all five yet. The smith is north. Poseidon is west and Ares beyond him. Artemis is north of the Vale and Pan south of it.",
        ),
        WonRiver => (
            "",
            "The crab slides back into the Ladon. Speak with Poseidon.",
        ),
        WonWoods => (
            "",
            "Lycaon limps off into the dark between the trees. Speak with Artemis.",
        ),
        WonHills => (
            "",
            "The boar crashes away downhill and the flocks close up behind it. Speak with Pan.",
        ),
        WonFallow => (
            "",
            "The last bird falls in a clatter of bronze. Speak with Ares.",
        ),
    };
    Line { speaker, words }
}

#[derive(Clone, Default)]
pub struct Tale {
    pub chapter: Chapter,
    pub purse: Purse,
    pub plots: [Plot; PLOTS],
    /// What was last sown in each plot, and the kind of seed in the purse.
    pub sown: [Crop; PLOTS],
    pub seed: Crop,
    pub gate: Gate,
    /// Monsters driven off so far.
    pub driven: u32,
    /// Which of the other gods have given their favor, one bit each.
    met: u32,
    /// Which trials are done, one bit each.
    trials: u32,
    pub pickaxe: bool,
    pub ore: u32,
    /// Which lumps of ore are gone, one bit each.
    mined: u32,
    /// Hephaestus's sword, which makes each blow count for three.
    pub forged: bool,
    pub armor: bool,
    /// Ticks played this sitting. Not kept.
    clock: u32,
    /// Ticks since the line was cast, or 0 with no line out. Not kept.
    cast: u32,
    /// Fish caught this sitting, which varies how long the next one takes.
    fish: u32,
    /// What has been built, one bit each.
    built: u32,
    /// The line being spoken and the ticks it has left.
    spoken: Option<(Cue, u32)>,
    seen_vale: bool,
    seen_town: bool,
}

impl Tale {
    /// What to do next, for the corner of the screen.
    pub fn goal(&self) -> String {
        let fixed = match self.chapter {
            Chapter::Arrival => "Speak with Demeter at her temple, north up the road",
            Chapter::Sowing => "Sow the plots south of the road",
            Chapter::Waiting => "Wait for the barley to ripen",
            Chapter::Reaping => "Reap the barley",
            Chapter::Carrying => "Carry the barley east to Ploutos in Thelpusa",
            Chapter::Returning => "Tell Demeter the harvest is sold",
            Chapter::Settled if self.driven == 0 => {
                "Drive off a monster. Keep farming until one comes"
            }
            Chapter::Settled => "Speak with Demeter",
            Chapter::Trials if self.trials_done() == TRIALS.len() => {
                "All five gods speak for you. Return to Demeter"
            }
            Chapter::Trials => {
                let left: Vec<&str> = TRIALS
                    .iter()
                    .filter(|t| !self.has(**t))
                    .map(|t| match t {
                        Trial::Forge => "Hephaestus",
                        Trial::River => "Poseidon",
                        Trial::Woods => "Artemis",
                        Trial::Hills => "Pan",
                        Trial::Fallow => "Ares",
                    })
                    .collect();
                return format!(
                    "Win the favor of the gods, {} of 5. Still to ask: {}",
                    self.trials_done(),
                    left.join(", ")
                );
            }
            Chapter::Errand => {
                "Take the south road to the Sunless Garden and find the veiled daughter"
            }
            Chapter::Golden => "Sow the undying seed in a bare plot at Onkeion",
            Chapter::Tending => "Guard the village until the undying wheat ripens",
            Chapter::Gleaning => "Reap the undying wheat",
            Chapter::Offering => "Bring the ambrosial wheat to Demeter",
            Chapter::Peace => "The story is told. Onkeion is yours",
        };
        fixed.to_string()
    }
    pub fn has(&self, trial: Trial) -> bool {
        self.trials & (1 << trial as u32) != 0
    }
    pub fn trials_done(&self) -> usize {
        TRIALS.iter().filter(|t| self.has(**t)).count()
    }
    /// What the gods give for their trials. Artemis: a bow, which strikes
    /// from a distance. Ares: a helmet, worth a heart. Poseidon: a bucket
    /// that never empties, so crops grow a quarter faster. Pan: a scythe,
    /// which reaps every ripe plot at a stroke.
    pub fn bow(&self) -> bool {
        self.has(Trial::Woods)
    }
    pub fn helmet(&self) -> bool {
        self.has(Trial::Fallow)
    }
    pub fn bucket(&self) -> bool {
        self.has(Trial::River)
    }
    pub fn scythe(&self) -> bool {
        self.has(Trial::Hills)
    }
    /// True while the lump of ore numbered `i` is still in the rock.
    pub fn ore_left(&self, i: usize) -> bool {
        self.mined & (1 << i) == 0
    }
    /// A trial is done. The god pays, and it counts toward the five.
    pub fn won(&mut self, trial: Trial) {
        if self.has(trial) {
            return;
        }
        self.trials |= 1 << trial as u32;
        self.purse.drachmae += THANKS;
        self.speak(match trial {
            Trial::Forge => Cue::HephForged,
            Trial::River => Cue::WonRiver,
            Trial::Woods => Cue::WonWoods,
            Trial::Hills => Cue::WonHills,
            Trial::Fallow => Cue::WonFallow,
        });
    }
    /// The line being spoken and the ticks it has left.
    pub fn heard(&self) -> Option<(Cue, u32)> {
        self.spoken
    }
    pub fn line(&self) -> Option<Line> {
        self.spoken.map(|(cue, _)| say(cue))
    }
    /// True once the story has ended. No more monsters come.
    pub fn at_peace(&self) -> bool {
        self.chapter == Chapter::Peace
    }
    /// Pan's strays are back at the fold, and he pays.
    pub fn herded(&mut self) {
        self.purse.drachmae += HERDING;
        self.speak(Cue::Herded);
    }
    pub fn has_built(&self, work: Work) -> bool {
        self.built & (1 << work as u32) != 0
    }
    /// What Ploutos pays for a basket.
    pub fn price(&self) -> u32 {
        PRICE + u32::from(self.has_built(Work::Store))
    }
    /// Ticks after the cast at which the fish bites.
    fn bite(&self) -> u32 {
        BITE + (self.fish * 37 % 5) * hill_engine::PHYSICS_HZ / 2
    }
    /// True while a line is in the water.
    pub fn fishing(&self) -> bool {
        self.cast > 0
    }
    /// A monster got what it came for. Once the first harvest is in, it also
    /// flattens one plot of ordinary crop on its way out.
    pub fn raided(&mut self) {
        let settled = CHAPTERS.iter().position(|c| *c == self.chapter) >= Some(6);
        let hit = self
            .plots
            .iter()
            .position(|p| matches!(p, Plot::Growing(_) | Plot::Ripe));
        match hit.filter(|_| settled) {
            Some(_) if self.has_built(Work::Scarecrow) => {
                self.speak(Cue::Scared);
            }
            Some(i) => {
                self.plots[i] = Plot::Bare;
                self.speak(Cue::Trampled);
            }
            None => {
                self.speak(Cue::Fed);
            }
        }
    }
    /// True with no seed, no harvest, nothing in the ground and no silver
    /// for seed: nothing left to farm with.
    pub fn destitute(&self) -> bool {
        self.purse.seeds == 0
            && self.purse.sheaves == 0
            && self.purse.drachmae < SEED_COST
            && !self
                .plots
                .iter()
                .any(|p| matches!(p, Plot::Growing(_) | Plot::Ripe))
    }
    fn wants_armor(&self) -> bool {
        !self.armor && self.purse.drachmae >= ARMOR_COST
    }
    /// The player was worn down and has been carried home. What they were
    /// carrying to market is lost.
    pub fn fell(&mut self) {
        self.purse.sheaves = 0;
        self.speak(Cue::Fell);
    }
    /// The best seed Ploutos has that the purse can pay for, if any.
    fn stock(&self) -> Option<Crop> {
        let best = Crop::stocked(self.trials_done()) as usize;
        CROPS[..=best]
            .iter()
            .rev()
            .copied()
            .find(|c| c.seed_cost() <= self.purse.drachmae)
    }
    fn wants_sword(&self) -> bool {
        !self.purse.sword && !self.forged && self.purse.drachmae >= SWORD_COST
    }
    /// How many blows one swing counts for.
    pub fn blows(&self) -> u32 {
        if self.forged {
            3
        } else if self.purse.sword {
            2
        } else {
            1
        }
    }
    /// A monster has been driven off, and the village pays.
    pub fn drove(&mut self, bounty: u32) {
        self.driven += 1;
        self.purse.drachmae += bounty;
        self.speak(Cue::Driven);
    }
    /// A monster has broken the shut gate.
    pub fn gate_broke(&mut self) {
        self.gate = Gate::Broken;
        self.speak(Cue::GateBroke);
    }

    /// Everything worth keeping between runs, as lines of a key and numbers.
    pub fn save(&self) -> String {
        let plots: Vec<String> = self
            .plots
            .iter()
            .map(|p| match p {
                Plot::Bare => "bare".to_string(),
                Plot::Growing(age) => age.to_string(),
                Plot::Ripe => "ripe".to_string(),
                Plot::Golden(age) => format!("g{age}"),
                Plot::GoldenRipe => "gold".to_string(),
            })
            .collect();
        let p = self.purse;
        format!(
            "arcadia 3\nchapter {}\npurse {} {} {}\nflags {} {} {} {} {}\ngate {}\nmet {}\ndriven {}\ntrials {} {} {} {} {}\nplots {}\narmor {}\ncrops {} {}\nbuilt {}\n",
            CHAPTERS
                .iter()
                .position(|c| *c == self.chapter)
                .unwrap_or(0),
            p.seeds,
            p.sheaves,
            p.drachmae,
            p.sword as u8,
            p.golden_seed as u8,
            p.ambrosia as u8,
            self.seen_vale as u8,
            self.seen_town as u8,
            self.gate as u8,
            self.met,
            self.driven,
            self.trials,
            self.pickaxe as u8,
            self.ore,
            self.mined,
            self.forged as u8,
            plots.join(" "),
            self.armor as u8,
            self.sown.map(|c| (c as usize).to_string()).join(" "),
            self.seed as usize,
            self.built
        )
    }

    /// Reads what `save` wrote. `None` for anything else, so a damaged file
    /// starts the story over instead of half of it.
    pub fn load(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "arcadia 3" {
            return None;
        }
        let mut words = |key: &str, count: usize| -> Option<Vec<&str>> {
            let mut words = lines.next()?.split(' ');
            let found: Vec<&str> = (words.next()? == key).then(|| words.collect())?;
            (found.len() == count).then_some(found)
        };
        let mut numbers = |key: &str, count: usize| -> Option<Vec<u32>> {
            words(key, count)?.iter().map(|w| w.parse().ok()).collect()
        };
        let chapter = *CHAPTERS.get(numbers("chapter", 1)?[0] as usize)?;
        let purse = numbers("purse", 3)?;
        let flags = numbers("flags", 5)?;
        if flags.iter().any(|f| *f > 1) {
            return None;
        }
        let gate = match numbers("gate", 1)?[0] {
            0 => Gate::Open,
            1 => Gate::Shut,
            2 => Gate::Broken,
            _ => return None,
        };
        let met = numbers("met", 1)?[0];
        let driven = numbers("driven", 1)?[0];
        let trials = numbers("trials", 5)?;
        if trials[1] > 1 || trials[4] > 1 || trials[2] > ORE {
            return None;
        }
        let mut plots = [Plot::Bare; PLOTS];
        for (plot, word) in plots.iter_mut().zip(words("plots", PLOTS)?) {
            let age = |w: &str, most: u32| w.parse::<u32>().ok().filter(|a| *a < most);
            *plot = match word {
                "bare" => Plot::Bare,
                "ripe" => Plot::Ripe,
                "gold" => Plot::GoldenRipe,
                w if w.starts_with('g') => Plot::Golden(age(&w[1..], GOLDEN_GROWTH)?),
                w => Plot::Growing(age(w, Crop::Pomegranate.growth())?),
            };
        }
        // Saves from before armor end at the plots.
        let armor = match lines.next() {
            None => false,
            Some("armor 0") => false,
            Some("armor 1") => true,
            Some(_) => return None,
        };
        // Saves from before the other crops end at the armor: all barley.
        let (mut sown, mut seed) = ([Crop::Barley; PLOTS], Crop::Barley);
        if let Some(line) = lines.next() {
            let kinds: Vec<Crop> = line
                .strip_prefix("crops ")?
                .split(' ')
                .map(|w| CROPS.get(w.parse::<usize>().ok()?).copied())
                .collect::<Option<_>>()?;
            if kinds.len() != PLOTS + 1 {
                return None;
            }
            sown.copy_from_slice(&kinds[..PLOTS]);
            seed = kinds[PLOTS];
        }
        // Saves from before building end at the crops.
        let built = match lines.next() {
            None => 0,
            Some(line) => line
                .strip_prefix("built ")?
                .parse::<u32>()
                .ok()
                .filter(|b| *b < 8)?,
        };
        // A plot cannot be older than its crop takes to ripen.
        if plots
            .iter()
            .zip(sown)
            .any(|(p, c)| matches!(p, Plot::Growing(a) if *a >= c.growth()))
        {
            return None;
        }
        Some(Self {
            chapter,
            purse: Purse {
                seeds: purse[0],
                sheaves: purse[1],
                drachmae: purse[2],
                sword: flags[0] == 1,
                golden_seed: flags[1] == 1,
                ambrosia: flags[2] == 1,
            },
            plots,
            sown,
            seed,
            gate,
            driven,
            met,
            trials: trials[0],
            pickaxe: trials[1] == 1,
            ore: trials[2],
            mined: trials[3],
            forged: trials[4] == 1,
            armor,
            clock: 0,
            cast: 0,
            fish: 0,
            built,
            spoken: None,
            seen_vale: flags[3] == 1,
            seen_town: flags[4] == 1,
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

    /// One physics tick: crops grow and the spoken line fades.
    pub fn tick(&mut self) {
        let (mut ripened, mut gold) = (false, false);
        self.clock = self.clock.wrapping_add(1);
        // Watered from Poseidon's bucket, a crop gains a tick in every four.
        let grown = 1 + u32::from(self.bucket() && self.clock.is_multiple_of(4));
        for (plot, crop) in self.plots.iter_mut().zip(self.sown) {
            match plot {
                Plot::Growing(age) => {
                    *age += grown;
                    if *age >= crop.growth() {
                        *plot = Plot::Ripe;
                        ripened = true;
                    }
                }
                Plot::Golden(age) => {
                    *age += 1;
                    if *age >= GOLDEN_GROWTH {
                        *plot = Plot::GoldenRipe;
                        gold = true;
                    }
                }
                _ => {}
            }
        }
        if self.cast > 0 {
            self.cast += 1;
            if self.cast == self.bite() {
                self.speak(Cue::Bite);
            } else if self.cast > self.bite() + HOOKED {
                self.cast = 0;
                self.speak(Cue::GotAway);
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
        if gold {
            if self.chapter == Chapter::Tending {
                self.chapter = Chapter::Gleaning;
            }
            self.speak(Cue::GoldRipe);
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
    pub fn offer(&self, deed: Deed) -> Option<String> {
        let fixed = |words: &str| Some(words.to_string());
        match deed {
            Deed::Greet(Who::Ploutos) if self.purse.sheaves > 0 => {
                fixed("Sell your harvest to Ploutos")
            }
            Deed::Greet(Who::Ploutos) if self.wants_sword() => {
                fixed("Buy a bronze sword from Ploutos for 20 drachmae")
            }
            Deed::Greet(Who::Ploutos) if self.wants_armor() => {
                fixed("Buy a bronze breastplate from Ploutos for 30 drachmae")
            }
            Deed::Greet(Who::Ploutos) if self.stock().is_some() => self
                .stock()
                .map(|c| format!("Buy seed for {} from Ploutos", c.name())),
            Deed::Greet(who) => Some(format!("Speak with {}", who.name())),
            Deed::Mine(i) if self.pickaxe && self.ore_left(i) => fixed("Mine the ore"),
            Deed::Mine(_) => None,
            Deed::Sow(i) if self.plots[i] != Plot::Bare => None,
            Deed::Sow(_) if self.purse.golden_seed => fixed("Sow the undying seed"),
            Deed::Sow(_) if self.purse.seeds > 0 => Some(format!("Sow {}", self.seed.name())),
            Deed::Sow(_) => None,
            Deed::Reap(i) if self.plots[i] == Plot::Ripe => {
                Some(format!("Reap the {}", self.sown[i].name()))
            }
            Deed::Reap(i) if self.plots[i] == Plot::GoldenRipe => fixed("Reap the undying wheat"),
            Deed::Reap(_) => None,
            Deed::Fish if self.cast == 0 => fixed("Cast your line"),
            Deed::Fish if self.cast >= self.bite() => fixed("Pull!"),
            Deed::Fish => fixed("Pull the line in"),
            Deed::Build(work) if self.has_built(work) => None,
            Deed::Build(work) if self.purse.drachmae < work.cost() => None,
            Deed::Build(work) => Some(format!(
                "Build {} for {} drachmae",
                work.name(),
                work.cost()
            )),
            Deed::Gate => match self.gate {
                Gate::Open => fixed("Shut the gate"),
                Gate::Shut => fixed("Open the gate"),
                Gate::Broken if self.purse.drachmae >= MEND_COST => {
                    fixed("Mend the gate for 3 drachmae")
                }
                Gate::Broken => None,
            },
        }
    }

    /// Does the deed. Returns what was said, if anything.
    pub fn act(&mut self, deed: Deed) -> Option<Cue> {
        self.offer(deed)?;
        // With nothing to sow, sell or spend, Demeter gives seed again. She
        // says so unless the story has something new to say.
        let alms = deed == Deed::Greet(Who::Demeter)
            && self.chapter != Chapter::Arrival
            && self.destitute();
        if alms {
            self.purse.seeds += 2;
            self.seed = Crop::Barley;
        }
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
                Chapter::Settled if self.driven == 0 => Cue::KeepThemSafe,
                Chapter::Settled => {
                    self.chapter = Chapter::Trials;
                    Cue::Trials
                }
                Chapter::Trials if self.trials_done() < TRIALS.len() => Cue::TrialsAgain,
                Chapter::Trials => {
                    self.chapter = Chapter::Errand;
                    Cue::Errand
                }
                Chapter::Errand | Chapter::Golden | Chapter::Tending | Chapter::Gleaning => {
                    Cue::ErrandAgain
                }
                Chapter::Offering => {
                    self.purse.ambrosia = false;
                    self.chapter = Chapter::Peace;
                    Cue::Ending
                }
                Chapter::Peace => Cue::Blessing,
            },
            Deed::Greet(Who::Ploutos) => {
                if self.purse.sheaves > 0 {
                    let first = self.chapter == Chapter::Carrying;
                    self.purse.drachmae += self.purse.sheaves * self.price();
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
                } else if self.wants_armor() {
                    self.purse.drachmae -= ARMOR_COST;
                    self.armor = true;
                    Cue::ArmorBought
                } else if let Some(crop) = self.stock() {
                    // Buys enough to fill the plots, or what the purse allows.
                    // Seed already in the purse is changed for the new kind.
                    let want = (PLOTS as u32).saturating_sub(self.purse.seeds).max(1);
                    let bought = want.min(self.purse.drachmae / crop.seed_cost());
                    self.purse.drachmae -= bought * crop.seed_cost();
                    self.purse.seeds += bought;
                    if std::mem::replace(&mut self.seed, crop) != crop {
                        Cue::NewSeed
                    } else {
                        Cue::SeedBought
                    }
                } else {
                    Cue::NothingToSell
                }
            }
            Deed::Greet(Who::Daughter) => {
                if self.chapter != Chapter::Errand {
                    Cue::VeiledSilent
                } else {
                    self.purse.golden_seed = true;
                    self.chapter = Chapter::Golden;
                    Cue::Veiled
                }
            }
            Deed::Greet(who) => {
                // Each of the others gives a little silver the first time.
                let bit = 1 << who as u32;
                if self.met & bit == 0 {
                    self.met |= bit;
                    self.purse.drachmae += FAVOR;
                }
                match who {
                    Who::Persephone => Cue::Persephone,
                    Who::Poseidon if self.has(Trial::River) => Cue::PoseidonThanks,
                    Who::Poseidon => Cue::Poseidon,
                    Who::Artemis if self.has(Trial::Woods) => Cue::ArtemisThanks,
                    Who::Artemis => Cue::Artemis,
                    Who::Pan if self.has(Trial::Hills) => Cue::PanThanks,
                    Who::Pan => Cue::Pan,
                    Who::Ares if self.has(Trial::Fallow) => Cue::AresThanks,
                    Who::Ares => Cue::Ares,
                    // The smith lends a pick, waits for ore, then forges.
                    _ if self.forged => Cue::Hephaestus,
                    _ if !self.pickaxe => {
                        self.pickaxe = true;
                        Cue::HephPick
                    }
                    _ if self.ore < ORE => Cue::HephWait,
                    _ => {
                        self.ore = 0;
                        self.forged = true;
                        self.won(Trial::Forge);
                        Cue::HephForged
                    }
                }
            }
            Deed::Sow(i) if self.purse.golden_seed => {
                self.purse.golden_seed = false;
                self.plots[i] = Plot::Golden(0);
                self.chapter = Chapter::Tending;
                Cue::GoldSown
            }
            Deed::Sow(i) => {
                self.purse.seeds -= 1;
                self.plots[i] = Plot::Growing(0);
                self.sown[i] = self.seed;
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
            Deed::Reap(i) if self.plots[i] == Plot::GoldenRipe => {
                self.plots[i] = Plot::Bare;
                self.purse.ambrosia = true;
                self.chapter = Chapter::Offering;
                Cue::GoldReaped
            }
            Deed::Reap(i) => {
                // Pan's scythe takes every ripe plot at a stroke.
                for j in 0..PLOTS {
                    if j == i || (self.scythe() && self.plots[j] == Plot::Ripe) {
                        self.plots[j] = Plot::Bare;
                        self.purse.sheaves += self.sown[j].harvest();
                    }
                }
                if self.chapter != Chapter::Reaping || self.plots.iter().any(|p| *p != Plot::Bare) {
                    return None;
                }
                self.chapter = Chapter::Carrying;
                Cue::Reaped
            }
            Deed::Mine(i) => {
                self.mined |= 1 << i;
                self.ore += 1;
                Cue::Ore
            }
            Deed::Fish if self.cast == 0 => {
                self.cast = 1;
                Cue::Cast
            }
            Deed::Fish => {
                let hooked = self.cast >= self.bite();
                self.cast = 0;
                if hooked {
                    self.fish += 1;
                    self.purse.sheaves += 1;
                    Cue::Caught
                } else {
                    Cue::TooSoon
                }
            }
            Deed::Build(work) => {
                self.purse.drachmae -= work.cost();
                self.built |= 1 << work as u32;
                match work {
                    Work::Scarecrow => Cue::BuiltScarecrow,
                    Work::Store => Cue::BuiltStore,
                    Work::Shrine => Cue::BuiltShrine,
                }
            }
            Deed::Gate => match self.gate {
                Gate::Open => {
                    self.gate = Gate::Shut;
                    Cue::GateShut
                }
                Gate::Shut => {
                    self.gate = Gate::Open;
                    Cue::GateOpened
                }
                Gate::Broken => {
                    self.purse.drachmae -= MEND_COST;
                    self.gate = Gate::Open;
                    Cue::GateMended
                }
            },
        };
        let repeat = matches!(
            cue,
            Cue::SeedsAgain
                | Cue::Sown
                | Cue::Reaped
                | Cue::KeepThemSafe
                | Cue::TrialsAgain
                | Cue::ErrandAgain
                | Cue::Blessing
        );
        Some(self.speak(if alms && repeat { Cue::Alms } else { cue }))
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
        t.won(Trial::Hills);
        t.act(Deed::Greet(Who::Hephaestus));
        t.act(Deed::Mine(1));
        t.arrive("asphodel_vale");
        let saved = t.save();
        let back = Tale::load(&saved).expect("reads its own save");
        assert_eq!(back.save(), saved);
        assert_eq!(
            (back.chapter, back.purse, back.plots),
            (t.chapter, t.purse, t.plots)
        );
        assert_eq!(back.line(), None);
        assert!(back.has(Trial::Hills) && back.pickaxe && back.ore == 1 && !back.ore_left(1));
        for bad in [
            "",
            "arcadia 2\n",
            "arcadia 9\n",
            &saved.replace("plots", "plot"),
            &saved.replace("chapter 1", "chapter 99"),
            &saved[..saved.len() - 55],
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
        for cue in CUES {
            let words = say(cue).words;
            assert!(words.len() > 10 && words.len() < 230, "{cue:?}");
        }
    }

    #[test]
    fn the_second_act_runs_from_the_first_monster_to_the_ending() {
        let mut t = Tale {
            chapter: Chapter::Settled,
            ..Tale::default()
        };
        // Demeter waits until the village has been defended once.
        t.purse.seeds = 1;
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::KeepThemSafe));
        assert_eq!(t.act(Deed::Greet(Who::Daughter)), Some(Cue::VeiledSilent));
        t.drove(6);
        assert_eq!((t.driven, t.purse.drachmae), (1, 6));
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Trials));
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::TrialsAgain));
        assert!(t.goal().starts_with("Win the favor of the gods, 0 of 5"));
        // The veiled daughter gives nothing until all five have spoken.
        assert_eq!(t.act(Deed::Greet(Who::Daughter)), Some(Cue::VeiledSilent));
        for trial in [Trial::River, Trial::Woods, Trial::Hills, Trial::Fallow] {
            t.won(trial);
            t.won(trial);
        }
        assert_eq!((t.trials_done(), t.purse.drachmae), (4, 6 + 4 * THANKS));
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::TrialsAgain));
        // The fifth is the smith's: a pick, three lumps of ore, a sword.
        assert_eq!(t.offer(Deed::Mine(0)), None);
        assert_eq!(t.act(Deed::Greet(Who::Hephaestus)), Some(Cue::HephPick));
        assert_eq!(t.act(Deed::Greet(Who::Hephaestus)), Some(Cue::HephWait));
        for i in 0..ORE as usize {
            assert_eq!(t.act(Deed::Mine(i)), Some(Cue::Ore));
            assert_eq!(t.offer(Deed::Mine(i)), None);
        }
        assert_eq!(t.blows(), 1);
        assert_eq!(t.act(Deed::Greet(Who::Hephaestus)), Some(Cue::HephForged));
        assert_eq!((t.blows(), t.trials_done()), (3, 5));
        assert_eq!(t.act(Deed::Greet(Who::Hephaestus)), Some(Cue::Hephaestus));
        assert_eq!(t.goal(), "All five gods speak for you. Return to Demeter");
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Errand));
        assert_eq!(t.act(Deed::Greet(Who::Daughter)), Some(Cue::Veiled));
        assert!(t.purse.golden_seed);
        // The undying seed goes in ahead of any barley in the purse.
        t.purse.seeds = 2;
        assert_eq!(
            t.offer(Deed::Sow(3)).as_deref(),
            Some("Sow the undying seed")
        );
        assert_eq!(t.act(Deed::Sow(3)), Some(Cue::GoldSown));
        assert_eq!((t.purse.seeds, t.chapter), (2, Chapter::Tending));
        for _ in 0..GOLDEN_GROWTH - 1 {
            t.tick();
        }
        assert_eq!(t.offer(Deed::Reap(3)), None);
        t.tick();
        assert_eq!(
            (t.plots[3], t.chapter),
            (Plot::GoldenRipe, Chapter::Gleaning)
        );
        assert_eq!(t.act(Deed::Reap(3)), Some(Cue::GoldReaped));
        assert!(t.purse.ambrosia && !t.at_peace());
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Ending));
        assert!(t.at_peace() && !t.purse.ambrosia);
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Blessing));
    }

    #[test]
    fn armor_is_sold_after_the_sword_and_a_fall_costs_the_barley() {
        let mut t = Tale::default();
        t.purse.drachmae = SWORD_COST + ARMOR_COST + 2;
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SwordBought));
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::ArmorBought));
        assert!(t.armor && t.purse.drachmae == 2);
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SeedBought));
        t.purse.sheaves = 4;
        let silver = t.purse.drachmae;
        t.fell();
        assert_eq!((t.purse.sheaves, t.purse.drachmae), (0, silver));
        assert_eq!(t.line().map(|l| l.speaker), Some("Demeter"));
        // Armor is kept in the save, and a save from before armor still reads.
        let saved = t.save();
        assert!(Tale::load(&saved).unwrap().armor);
        let older = &saved[..saved.find("armor").unwrap()];
        assert!(!Tale::load(older).unwrap().armor);
        // With the forged sword in hand, Ploutos no longer offers his.
        let mut t = Tale {
            forged: true,
            ..Tale::default()
        };
        t.purse.drachmae = SWORD_COST;
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::SeedBought));
    }

    #[test]
    fn better_seed_comes_with_the_gods_favor_and_pays_more() {
        assert_eq!(Crop::stocked(0), Crop::Barley);
        assert_eq!(Crop::stocked(5), Crop::Pomegranate);
        // Every kind earns more a plot than the one before, even counting
        // its seed, and takes longer.
        for pair in CROPS.windows(2) {
            let profit = |c: Crop| c.harvest() * PRICE - c.seed_cost();
            assert!(profit(pair[1]) > profit(pair[0]) && pair[1].growth() > pair[0].growth());
        }
        let mut t = Tale::default();
        t.purse.seeds = 2;
        t.purse.drachmae = 3;
        t.won(Trial::Hills);
        let silver = t.purse.drachmae;
        // Wheat now. The two barley seeds in the purse are changed for it.
        assert_eq!(
            t.offer(Deed::Greet(Who::Ploutos)).as_deref(),
            Some("Buy seed for wheat from Ploutos")
        );
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::NewSeed));
        assert_eq!(
            (t.seed, t.purse.seeds, t.purse.drachmae),
            (Crop::Wheat, 6, silver - 8)
        );
        assert_eq!(t.offer(Deed::Sow(0)).as_deref(), Some("Sow wheat"));
        t.act(Deed::Sow(0));
        for _ in 0..Crop::Barley.growth() {
            t.tick();
        }
        assert_eq!(t.plots[0], Plot::Growing(Crop::Barley.growth()));
        for _ in Crop::Barley.growth()..Crop::Wheat.growth() {
            t.tick();
        }
        assert_eq!(t.offer(Deed::Reap(0)).as_deref(), Some("Reap the wheat"));
        // The crop in the ground and the seed in the purse survive a save.
        let back = Tale::load(&t.save()).unwrap();
        assert_eq!(
            (back.sown[0], back.seed, back.plots[0]),
            (Crop::Wheat, Crop::Wheat, Plot::Ripe)
        );
        t.act(Deed::Reap(0));
        assert_eq!(t.purse.sheaves, 3);
        // A poor purse is sold the best it can pay for.
        t.purse.drachmae = 1;
        t.purse.sheaves = 0;
        assert_eq!(
            t.offer(Deed::Greet(Who::Ploutos)).as_deref(),
            Some("Buy seed for barley from Ploutos")
        );
        // A save from before the other crops reads as barley.
        let saved = Tale::default().save();
        let older = &saved[..saved.find("crops").unwrap()];
        assert_eq!(Tale::load(older).unwrap().seed, Crop::Barley);
    }

    #[test]
    fn a_fed_monster_tramples_a_plot_but_never_the_first_harvest_or_the_undying_wheat() {
        let mut t = Tale {
            chapter: Chapter::Waiting,
            ..Tale::default()
        };
        t.plots = [Plot::Growing(5); PLOTS];
        t.raided();
        assert_eq!(t.plots, [Plot::Growing(5); PLOTS]);
        assert_eq!(t.line().map(|l| l.words), Some(say(Cue::Fed).words));
        t.chapter = Chapter::Tending;
        t.plots = [
            Plot::Bare,
            Plot::Golden(9),
            Plot::Ripe,
            Plot::Bare,
            Plot::Bare,
            Plot::Bare,
        ];
        t.raided();
        assert_eq!(t.plots[1..3], [Plot::Golden(9), Plot::Bare]);
        t.raided();
        assert_eq!(t.plots[1], Plot::Golden(9));
    }

    /// Plays the whole story through the rules alone, from the first word
    /// to the last, the way a player would have to.
    #[test]
    fn the_whole_story_can_be_played_from_the_first_word_to_the_last() {
        let mut t = Tale::default();
        let mut seen = vec![t.chapter];
        let mut note = |t: &Tale| {
            if seen.last() != Some(&t.chapter) {
                seen.push(t.chapter);
            }
        };
        t.act(Deed::Greet(Who::Demeter));
        note(&t);
        for i in 0..PLOTS {
            t.act(Deed::Sow(i));
        }
        note(&t);
        for _ in 0..GROWTH {
            t.tick();
        }
        note(&t);
        for i in 0..PLOTS {
            t.act(Deed::Reap(i));
        }
        note(&t);
        t.arrive("asphodel_vale");
        t.arrive("thelpusa");
        t.act(Deed::Greet(Who::Ploutos));
        note(&t);
        t.act(Deed::Greet(Who::Demeter));
        note(&t);
        t.drove(6);
        t.act(Deed::Greet(Who::Demeter));
        note(&t);
        for who in [
            Who::Poseidon,
            Who::Artemis,
            Who::Pan,
            Who::Ares,
            Who::Hephaestus,
        ] {
            t.act(Deed::Greet(who));
        }
        for trial in [Trial::River, Trial::Woods, Trial::Hills, Trial::Fallow] {
            t.won(trial);
        }
        for i in 0..ORE as usize {
            t.act(Deed::Mine(i));
        }
        t.act(Deed::Greet(Who::Hephaestus));
        t.act(Deed::Greet(Who::Demeter));
        note(&t);
        t.act(Deed::Greet(Who::Daughter));
        note(&t);
        t.act(Deed::Sow(0));
        note(&t);
        for _ in 0..GOLDEN_GROWTH {
            t.tick();
        }
        note(&t);
        t.act(Deed::Reap(0));
        note(&t);
        t.act(Deed::Greet(Who::Demeter));
        note(&t);
        assert_eq!(seen, CHAPTERS);
        assert!(t.at_peace() && t.forged && t.purse.drachmae > 50);
        // Every chapter along the way names something to do.
        for chapter in CHAPTERS {
            assert!(
                Tale {
                    chapter,
                    ..Tale::default()
                }
                .goal()
                .len()
                    > 10
            );
        }
    }

    #[test]
    fn demeter_gives_seed_again_to_a_farmer_with_nothing() {
        // Fallen on the road with the first harvest: it is gone.
        let mut t = Tale {
            chapter: Chapter::Carrying,
            ..Tale::default()
        };
        t.purse.sheaves = 12;
        t.fell();
        assert!(t.destitute());
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Alms));
        assert_eq!((t.purse.seeds, t.chapter), (2, Chapter::Carrying));
        assert_eq!(t.act(Deed::Greet(Who::Demeter)), Some(Cue::Reaped));
        // A second harvest still counts as the first sale.
        t.act(Deed::Sow(0));
        for _ in 0..GROWTH {
            t.tick();
        }
        t.act(Deed::Reap(0));
        assert_eq!(t.act(Deed::Greet(Who::Ploutos)), Some(Cue::FirstSale));
        // Silver for seed is not destitute, and neither is a crop in the ground.
        assert!(!t.destitute());
    }

    #[test]
    fn the_gods_gifts_do_what_they_say() {
        let mut t = Tale::default();
        assert!(!(t.bow() || t.helmet() || t.bucket() || t.scythe()));
        // Without the scythe one plot is reaped. With it, every ripe one,
        // and never the undying wheat or a crop still growing.
        t.plots = [
            Plot::Ripe,
            Plot::Ripe,
            Plot::Growing(3),
            Plot::GoldenRipe,
            Plot::Ripe,
            Plot::Bare,
        ];
        t.act(Deed::Reap(0));
        assert_eq!((t.purse.sheaves, t.plots[1]), (YIELD, Plot::Ripe));
        t.won(Trial::Hills);
        t.act(Deed::Reap(1));
        assert_eq!(t.purse.sheaves, 3 * YIELD);
        assert_eq!(
            t.plots,
            [
                Plot::Bare,
                Plot::Bare,
                Plot::Growing(3),
                Plot::GoldenRipe,
                Plot::Bare,
                Plot::Bare
            ]
        );
        // The bucket ripens barley in four fifths of the time.
        let mut dry = Tale::default();
        let mut wet = Tale::default();
        wet.won(Trial::River);
        for t in [&mut dry, &mut wet] {
            t.plots[0] = Plot::Growing(0);
        }
        for _ in 0..GROWTH * 4 / 5 {
            dry.tick();
            wet.tick();
        }
        assert_eq!(
            (dry.plots[0], wet.plots[0]),
            (Plot::Growing(GROWTH * 4 / 5), Plot::Ripe)
        );
    }

    #[test]
    fn a_fish_is_caught_by_pulling_while_it_is_on_and_not_before_or_after() {
        let mut t = Tale::default();
        assert_eq!(t.offer(Deed::Fish).as_deref(), Some("Cast your line"));
        // Too soon.
        t.act(Deed::Fish);
        assert!(t.fishing());
        t.tick();
        assert_eq!(t.act(Deed::Fish), Some(Cue::TooSoon));
        assert!(!t.fishing() && t.purse.sheaves == 0);
        // In time.
        t.act(Deed::Fish);
        let mut bit = 0;
        while t.offer(Deed::Fish).as_deref() != Some("Pull!") {
            t.tick();
            bit += 1;
        }
        assert!((BITE - 1..BITE * 2).contains(&bit), "{bit}");
        assert_eq!(t.line().map(|l| l.words), Some(say(Cue::Bite).words));
        assert_eq!(t.act(Deed::Fish), Some(Cue::Caught));
        assert_eq!(t.purse.sheaves, 1);
        // Too late.
        t.act(Deed::Fish);
        for _ in 0..BITE * 2 + HOOKED + 2 {
            t.tick();
        }
        assert!(!t.fishing() && t.purse.sheaves == 1);
        assert_eq!(t.line().map(|l| l.words), Some(say(Cue::GotAway).words));
    }

    #[test]
    fn what_is_built_costs_silver_once_and_does_what_it_says() {
        let mut t = Tale {
            chapter: Chapter::Settled,
            ..Tale::default()
        };
        assert_eq!(t.offer(Deed::Build(Work::Scarecrow)), None);
        t.purse.drachmae = 100;
        for work in WORKS {
            assert!(
                t.offer(Deed::Build(work))
                    .unwrap()
                    .contains(&work.cost().to_string())
            );
            assert!(t.act(Deed::Build(work)).is_some());
            assert_eq!(t.offer(Deed::Build(work)), None);
        }
        assert_eq!(t.purse.drachmae, 100 - 15 - 40 - 30);
        // The scarecrow saves the plot.
        t.plots[0] = Plot::Ripe;
        t.raided();
        assert_eq!(t.plots[0], Plot::Ripe);
        // The store raises the price.
        let silver = t.purse.drachmae;
        t.purse.sheaves = 2;
        t.act(Deed::Greet(Who::Ploutos));
        assert_eq!(t.purse.drachmae, silver + 2 * (PRICE + 1));
        // It is all kept, and a save from before building has nothing built.
        let saved = t.save();
        let back = Tale::load(&saved).unwrap();
        assert!(WORKS.iter().all(|w| back.has_built(*w)));
        let older = &saved[..saved.find("built").unwrap()];
        assert!(!Tale::load(older).unwrap().has_built(Work::Store));
    }

    #[test]
    fn the_gate_shuts_opens_breaks_and_is_mended() {
        let mut t = Tale::default();
        assert_eq!(t.act(Deed::Gate), Some(Cue::GateShut));
        assert_eq!(t.gate, Gate::Shut);
        assert_eq!(t.act(Deed::Gate), Some(Cue::GateOpened));
        t.act(Deed::Gate);
        t.gate_broke();
        // Mending costs silver the player does not have yet.
        assert_eq!(t.offer(Deed::Gate), None);
        t.purse.drachmae = 5;
        assert_eq!(t.act(Deed::Gate), Some(Cue::GateMended));
        assert_eq!((t.gate, t.purse.drachmae), (Gate::Open, 2));
    }

    #[test]
    fn each_god_gives_a_favor_once() {
        let mut t = Tale::default();
        for (who, cue) in [
            (Who::Persephone, Cue::Persephone),
            (Who::Poseidon, Cue::Poseidon),
            (Who::Artemis, Cue::Artemis),
            (Who::Pan, Cue::Pan),
            (Who::Ares, Cue::Ares),
        ] {
            let before = t.purse.drachmae;
            assert_eq!(t.act(Deed::Greet(who)), Some(cue));
            assert_eq!(t.purse.drachmae, before + FAVOR);
            assert_eq!(t.act(Deed::Greet(who)), Some(cue));
            assert_eq!(t.purse.drachmae, before + FAVOR);
        }
        assert_eq!(Who::of("god_unnamed_daughter"), Some(Who::Daughter));
        assert_eq!(Who::of("villager_child"), None);
    }
}
