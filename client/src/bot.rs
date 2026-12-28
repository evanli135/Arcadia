//! A player that plays itself, for `--playtest`. It walks the real maps,
//! does what the story asks, fights what comes at it and takes the roads,
//! and reports whether it reached the ending. It knows nothing a player
//! could not see: the goal, what E offers, where things stand.
use crate::{play::Play, scene::Scene};
use hill_game::{
    atlas::{self, Side},
    tale::{Chapter, Deed, ORE, Plot, Who},
    trial::{TRIALS, Trial},
    walk::Walker,
};

/// What the bot does on one physics tick.
#[derive(Default)]
pub struct Cmd {
    pub dir: (f32, f32),
    pub act: bool,
    /// The direction to swing in.
    pub strike: Option<(f32, f32)>,
    pub travel: Option<Side>,
}

#[derive(Default)]
pub struct Bot {
    pub ticks: u32,
    pub falls: u32,
    step: (f32, f32),
    goal: (f32, f32),
    think: u32,
    said: String,
}

type Exits = [(Side, &'static str, (f32, f32))];

/// The place to be in and the deed to do there, if any.
/// Says whether a deed is the one wanted.
type Want = fn(Deed) -> bool;

fn aim(play: &Play) -> (&'static str, Option<Want>) {
    let t = &play.tale;
    let demeter: Want = |d| d == Deed::Greet(Who::Demeter);
    let sow: Want = |d| matches!(d, Deed::Sow(_));
    let reap: Want = |d| matches!(d, Deed::Reap(_));
    let home = atlas::HOME;
    match t.chapter {
        Chapter::Arrival | Chapter::Returning | Chapter::Offering => (home, Some(demeter)),
        Chapter::Sowing | Chapter::Golden => (home, Some(sow)),
        Chapter::Reaping | Chapter::Gleaning => (home, Some(reap)),
        Chapter::Waiting | Chapter::Tending | Chapter::Peace => (home, None),
        // Fallen on the road with the harvest lost: grow another.
        Chapter::Carrying if t.purse.sheaves == 0 => {
            if t.plots.contains(&Plot::Ripe) {
                (home, Some(reap))
            } else if t.purse.seeds > 0 {
                (home, Some(sow))
            } else if t.plots.iter().any(|p| matches!(p, Plot::Growing(_))) {
                (home, None)
            } else {
                (home, Some(demeter))
            }
        }
        Chapter::Carrying => ("thelpusa", Some(|d| d == Deed::Greet(Who::Ploutos))),
        Chapter::Settled if t.driven == 0 => (home, None),
        Chapter::Settled => (home, Some(demeter)),
        Chapter::Trials => match TRIALS.iter().find(|x| !t.has(**x)) {
            None => (home, Some(demeter)),
            Some(Trial::Forge) if t.pickaxe && t.ore < ORE => {
                ("black_crag", Some(|d| matches!(d, Deed::Mine(_))))
            }
            Some(Trial::Forge) => ("black_crag", Some(|d| d == Deed::Greet(Who::Hephaestus))),
            Some(Trial::River) => ("ladon_waters", None),
            Some(Trial::Woods) => ("silverwood", None),
            Some(Trial::Hills) => ("singing_hills", None),
            Some(Trial::Fallow) => ("red_fallow", None),
        },
        Chapter::Errand => ("sunless_garden", Some(|d| d == Deed::Greet(Who::Daughter))),
    }
}

/// The road to take out of `from` to get to `to`.
fn road(from: &str, to: &str) -> Option<Side> {
    if from == to {
        return None;
    }
    let mut seen = vec![from];
    let mut queue: Vec<(&str, Side)> = atlas::roads(from)
        .into_iter()
        .map(|(s, p)| (p, s))
        .collect();
    let mut i = 0;
    while i < queue.len() {
        let (place, first) = queue[i];
        i += 1;
        if place == to {
            return Some(first);
        }
        if !seen.contains(&place) {
            seen.push(place);
            queue.extend(atlas::roads(place).into_iter().map(|(_, p)| (p, first)));
        }
    }
    None
}

impl Bot {
    fn say(&mut self, words: String) {
        if words != self.said {
            println!("[{:>5.0} s] {words}", self.ticks as f32 / 60.);
            self.said = words;
        }
    }
    /// Heads for `to` one half-meter step at a time. Each step is planned
    /// from the end of the last, so the route stays on one grid. Planning
    /// from wherever the walker happens to stand can flip the route between
    /// two ways round an obstacle and leave it pacing.
    fn head(&mut self, scene: &Scene, p: &Walker, to: (f32, f32), near: f32) -> (f32, f32) {
        let here = (p.x, p.z);
        let gap = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        if gap(here, to) <= near {
            return (0., 0.);
        }
        self.think += 1;
        // Start afresh after a knock, a new place, or two seconds going nowhere.
        let lost = gap(here, self.step) > 1.5 || self.think > 120;
        let moved = gap(self.goal, to) > 1.5;
        if lost || moved || gap(here, self.step) < 0.15 {
            let from = if lost { here } else { self.step };
            self.step = atlas::toward(&scene.field, from, to, near).unwrap_or(to);
            self.goal = to;
            self.think = 0;
        }
        let (dx, dz) = (self.step.0 - here.0, self.step.1 - here.1);
        let far = dx.hypot(dz).max(0.001);
        (dx / far, dz / far)
    }

    pub fn think(&mut self, play: &Play, scene: &Scene, exits: &Exits, p: &Walker) -> Cmd {
        self.ticks += 1;
        let mut cmd = Cmd::default();
        if p.dead_ticks > 0 {
            return cmd;
        }
        let (place, deed) = aim(play);
        let here = (p.x, p.z);
        let away = |at: &(f32, f32)| (at.0 - here.0).hypot(at.1 - here.1);
        // Fight what is here if this is where the fight is, or it is close.
        let foe = play
            .foes(scene)
            .into_iter()
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .filter(|f| scene.name == place || away(f) < 9.);
        if let Some(foe) = foe {
            let gap = away(&foe).max(0.01);
            cmd.dir = self.head(scene, p, foe, 1.5);
            if gap < 2.2 {
                cmd.strike = Some(((foe.0 - here.0) / gap, (foe.1 - here.1) / gap));
            }
            self.say(format!("{}: fighting", scene.name));
            return cmd;
        }
        if scene.name != place {
            let Some(side) = road(&scene.name, place) else {
                self.say(format!("{}: no road to {place}", scene.name));
                return cmd;
            };
            let Some(&(_, _, at)) = exits.iter().find(|e| e.0 == side) else {
                return cmd;
            };
            if atlas::road_at(exits, p).is_some_and(|r| r.0 == side) && play.offer(p).is_none() {
                cmd.travel = Some(side);
            } else {
                cmd.dir = self.head(scene, p, at, 0.6);
            }
            self.say(format!(
                "{}: taking the {} road to {place}",
                scene.name,
                side.name()
            ));
            return cmd;
        }
        let Some(want) = deed else {
            self.say(format!("{}: waiting ({})", scene.name, play.tale.goal()));
            return cmd;
        };
        match play.offer(p) {
            Some((offered, _)) if want(offered) => cmd.act = true,
            _ => match play.spot(want) {
                Some((at, reach)) => cmd.dir = self.head(scene, p, at, reach * 0.6),
                None => self.say(format!("{}: nothing to do the deed on", scene.name)),
            },
        }
        self.say(format!("{}: {}", scene.name, play.tale.goal()));
        cmd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_is_a_road_between_any_two_places() {
        let mut places = vec![atlas::HOME];
        places.extend(crate::region::NAMES);
        for from in &places {
            for to in &places {
                assert_eq!(road(from, to).is_some(), from != to, "{from} to {to}");
            }
        }
        assert_eq!(road(atlas::HOME, "thelpusa"), Some(Side::East));
        assert_eq!(road("red_fallow", "silverwood"), Some(Side::East));
    }
}
