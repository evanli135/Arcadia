//! Puts the story on screen: the plots at Onkeion, Ploutos at Thelpusa, what
//! the player can do where they stand, and the words along the bottom.
use crate::geometry::Batch;
use crate::glb;
use crate::onkeion::life::Motion;
use crate::scene::Scene;
use hill_game::atlas::{self, Side};
use hill_game::flock::Flock;
use hill_game::health::{FULL, Health};
use hill_game::raid::{Event, Kind, Raid};
use hill_game::tale::{
    Chapter, Cue, Deed, GOLDEN_GROWTH, Gate, PLOTS, Plot, Tale, WORKS, Who, Work,
};
use hill_game::trial::{Hunt, Trial};
use hill_game::walk::{Field, Walker};
use macroquad::prelude::*;

/// South of the road at Onkeion, west of the path and behind the opening view.
pub const PLOT_AT: [(f32, f32); PLOTS] = [
    (-3.4, 13.4),
    (-1.9, 13.4),
    (-0.4, 13.4),
    (-3.4, 15.0),
    (-1.9, 15.0),
    (-0.4, 15.0),
];
const DEMETER: (f32, f32) = (0.9, -11.3);
/// How near the player must stand to a plot or a person.
/// Ticks one swing takes: a little under half a second.
const SWING: u32 = 26;
const PLOT_REACH: f32 = 1.7;
const TALK_REACH: f32 = 3.2;

macro_rules! model {
    ($path:literal) => {
        &include_bytes!(concat!("../../art/models/", $path, ".glb"))[..]
    };
}

/// What the story adds to the place the player is in.
#[derive(Default)]
struct Props {
    /// A deed, where it is done and how near the player must be.
    spots: Vec<(Deed, (f32, f32), f32)>,
    /// Soil for every plot, then each plot as a sprout, half grown and ripe.
    soil: Batch,
    crops: Vec<[Batch; 18]>,
    /// The east gate's doors: open, shut and broken.
    doors: Vec<Batch>,
    lit: Batch,
    glow: Batch,
    /// Where each villager stands, and which mover draws them.
    villagers: Vec<(f32, f32)>,
    movers: Vec<usize>,
    /// The wolf, the boar and the crab, each standing at the origin.
    beasts: Vec<(Batch, Batch)>,
    sheep: Batch,
    /// What the player holds: sickle, bronze sword, forged sword.
    hands: Vec<(Batch, Batch)>,
    /// What can be built in Onkeion: the marked site, then the thing itself.
    works: Vec<(Batch, Batch, Batch)>,
    /// The lumps of ore at the Black Crag, one batch each.
    ore: Vec<Batch>,
}

#[derive(Default)]
pub struct Play {
    pub tale: Tale,
    pub raid: Raid,
    /// The trial of the place the player is in, while its foes still stand.
    hunt: Option<(Trial, Hunt)>,
    /// Pan's strays, in the Singing Hills.
    flock: Flock,
    props: Props,
    /// Ticks since the story ended in this sitting, for the closing words.
    ended: Option<u32>,
    /// Set when a saved story had already ended, so the words are not repeated.
    pub known_over: bool,
    pub health: Health,
    /// Ticks since the last swing.
    swing: u32,
}

/// Adds a model standing at `foot`, lit as the scene is.
fn stand(lit: &mut Batch, glow: &mut Batch, file: &[u8], foot: Vec3, turn: f32, scene: &Scene) {
    let turn = Quat::from_rotation_y(turn);
    for t in glb::load(file).expect("a model from art/models") {
        let p = t.points.map(|p| foot + turn * p);
        if t.glow {
            glow.face(p, t.colors);
        } else if scene.home {
            lit.shaded(p, t.colors);
        } else {
            lit.lit(p, t.colors, scene.look.sun);
        }
    }
}

/// The open spot nearest to `want` with room to stand around it.
fn open_near(field: &Field, want: (f32, f32)) -> (f32, f32) {
    dry_near(field, want, f32::NEG_INFINITY)
}

/// As `open_near`, on ground at least as high as `floor`: out of the water.
fn dry_near(field: &Field, want: (f32, f32), floor: f32) -> (f32, f32) {
    let roomy = |x: f32, z: f32| {
        [(0., 0.), (0.6, 0.), (-0.6, 0.), (0., 0.6), (0., -0.6)]
            .iter()
            .all(|(a, b)| field.clear(x + a, z + b))
    };
    let mut best = (want, f32::INFINITY);
    for i in -24..=24 {
        for j in -24..=24 {
            let (x, z) = (want.0 + i as f32 * 0.5, want.1 + j as f32 * 0.5);
            let away = (x - want.0).hypot(z - want.1);
            if away < best.1 && roomy(x, z) && field.ground(x, z) >= floor {
                best = ((x, z), away);
            }
        }
    }
    best.0
}

/// Where a place's trial foes keep their ground.
fn lairs(name: &str, field: &Field) -> Vec<(f32, f32)> {
    let spawn = field.spawn();
    // Meters east and south of where the road comes in.
    let (offsets, floor): (&[(f32, f32)], f32) = match name {
        // The Ladon's road comes in through shallows 0.9 m down. The crab
        // keeps to a bank.
        "ladon_waters" => (&[(9., -16.)], field.ground(spawn.0, spawn.1) + 1.0),
        "silverwood" => (&[(6., -15.)], f32::NEG_INFINITY),
        "singing_hills" => (&[(-9., -17.)], f32::NEG_INFINITY),
        "red_fallow" => (&[(-6., -12.), (5., -15.), (1., -20.)], f32::NEG_INFINITY),
        _ => (&[], 0.),
    };
    offsets
        .iter()
        .map(|o| dry_near(field, (spawn.0 + o.0, spawn.1 + o.1), floor))
        .collect()
}

/// Where the line is cast from: on Onkeion's dock, just out over the water.
/// The far end of the dock is where the west road leaves, and E there must
/// take the road, so the fishing keeps clear of it.
const FISH_REACH: f32 = 1.2;
fn dock_spot() -> (f32, f32) {
    (hill_game::ladon::BANK - 0.6, hill_game::ladon::DOCK_Z)
}

/// Where each thing can be built in Onkeion.
fn sites(field: &Field) -> [(Work, (f32, f32)); 3] {
    [
        (Work::Scarecrow, open_near(field, (-6.2, 14.2))),
        (Work::Store, open_near(field, (-6.5, 19.5))),
        (Work::Shrine, open_near(field, (4.5, 15.5))),
    ]
}

/// Where Pan's three strays stand, and the fold to bring them to: Pan
/// himself, or the spawn without him.
fn strays(field: &Field, pan: Option<(f32, f32)>) -> (Vec<(f32, f32)>, (f32, f32)) {
    let spawn = field.spawn();
    let at = [(13., -5.), (-13., -9.), (5., -26.)];
    (
        at.iter()
            .map(|o| open_near(field, (spawn.0 + o.0, spawn.1 + o.1)))
            .collect(),
        pan.unwrap_or(spawn),
    )
}

/// Where the three lumps of ore sit: around the smith, or the spawn without him.
fn lodes(field: &Field, smith: Option<(f32, f32)>) -> Vec<(f32, f32)> {
    let c = smith.unwrap_or(field.spawn());
    [(4.5, 1.5), (-4., 3.), (1., 6.)]
        .iter()
        .map(|o| open_near(field, (c.0 + o.0, c.1 + o.1)))
        .collect()
}

/// The opening card, drawn over the place the game starts in.
pub fn title_card(saved: bool, told: bool) {
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0., 0., w, h, Color::new(0.08, 0.06, 0.1, 0.45));
    let center = |words: &str, y: f32, size: u16, color: Color| {
        let wide = measure_text(words, None, size, 1.).width;
        draw_text(words, (w - wide) * 0.5, y, size as f32, color);
    };
    draw_rectangle(
        w * 0.5 - 330.,
        h * 0.26,
        660.,
        290.,
        Color::new(0.08, 0.06, 0.1, 0.88),
    );
    center("ARCADIA", h * 0.26 + 92., 96, Color::from_hex(0xffc83d));
    center(
        "A farm at Onkeion, under Demeter",
        h * 0.26 + 132.,
        22,
        WHITE,
    );
    let begin = match (saved, told) {
        (true, true) => "Enter   Return to your farm",
        (true, false) => "Enter   Continue your story",
        _ => "Enter   Begin",
    };
    center(begin, h * 0.26 + 196., 26, WHITE);
    if saved {
        center(
            "N   Start a new story. The old one is written over",
            h * 0.26 + 232.,
            20,
            Color::from_hex(0xffe9a8),
        );
    }
    center(
        "WASD walk    Mouse look    E act    F strike    Space jump",
        h * 0.26 + 268.,
        17,
        Color::from_hex(0xc8c0d8),
    );
}

impl Play {
    /// Call on entering a place: builds what the story adds there.
    pub fn enter(&mut self, scene: &mut Scene) {
        let mut props = Props::default();
        let ground = |f: &Field, (x, z): (f32, f32)| vec3(x, f.ground(x, z), z);
        // The monsters, in the order of `Kind`.
        let models = [
            model!("mythical_creatures/lycaon_wolf"),
            model!("mythical_creatures/erymanthian_boar"),
            model!("mythical_creatures/giant_crab"),
            model!("mythical_creatures/stymphalian_bird"),
        ];
        props.beasts = models
            .map(|file| {
                let (mut lit, mut glow) = (Batch::default(), Batch::default());
                stand(&mut lit, &mut glow, file, Vec3::ZERO, 0., scene);
                (lit, glow)
            })
            .into();
        let held = [
            model!("tools/sickle"),
            model!("equipment/sword_xiphos"),
            model!("equipment/sword_of_the_sun"),
        ];
        props.hands = held
            .map(|file| {
                let (mut lit, mut glow) = (Batch::default(), Batch::default());
                stand(&mut lit, &mut glow, file, Vec3::ZERO, 0., scene);
                (lit, glow)
            })
            .into();
        // A trial's foes stand until they are beaten, and then are gone.
        let trial = Trial::of(&scene.name);
        self.hunt = trial.filter(|t| !self.tale.has(*t)).and_then(|t| {
            let (kind, _, extra) = t.foes()?;
            Some((t, Hunt::new(kind, &lairs(&scene.name, &scene.field), extra)))
        });
        self.flock = Flock::default();
        if scene.name == "singing_hills" {
            let pan = scene
                .people
                .iter()
                .find(|p| p.0 == "god_pan")
                .map(|p| (p.1.x, p.1.z));
            let (strays, fold) = strays(&scene.field, pan);
            self.flock = Flock::new(&strays, fold);
            let mut unused = Batch::default();
            stand(
                &mut props.sheep,
                &mut unused,
                model!("farm_animals/sheep"),
                Vec3::ZERO,
                0.,
                scene,
            );
            self.tale.tell(Cue::Strays);
        }
        if trial == Some(Trial::Forge) {
            let smith = scene
                .people
                .iter()
                .find(|p| p.0 == "god_hephaestus")
                .map(|p| (p.1.x, p.1.z));
            for (i, at) in lodes(&scene.field, smith).into_iter().enumerate() {
                let foot = ground(&scene.field, at);
                let mut lump = Batch::default();
                lump.block(foot + vec3(0., 0.3, 0.), vec3(0.9, 0.6, 0.8), 0x6a5a6a);
                lump.block(foot + vec3(0.12, 0.62, 0.05), vec3(0.5, 0.3, 0.5), 0x7a6878);
                lump.block(
                    foot + vec3(-0.2, 0.42, 0.36),
                    vec3(0.3, 0.22, 0.12),
                    0xe0582e,
                );
                lump.block(foot + vec3(0.2, 0.7, 0.2), vec3(0.22, 0.18, 0.16), 0xff8a3c);
                lump.block(
                    foot + vec3(0.3, 0.3, -0.36),
                    vec3(0.24, 0.2, 0.12),
                    0xe0582e,
                );
                props.ore.push(lump);
                props.spots.push((Deed::Mine(i), at, 1.9));
            }
        }
        match scene.name.as_str() {
            "onkeion" => {
                props
                    .spots
                    .push((Deed::Greet(Who::Demeter), DEMETER, TALK_REACH));
                // A rod stands at the end of the dock, where the fishing is.
                let dock = dock_spot();
                let end = vec3(
                    dock.0 - 0.9,
                    scene.field.ground(dock.0, dock.1),
                    dock.1 + 0.5,
                );
                stand(
                    &mut props.lit,
                    &mut props.glow,
                    model!("tools/fishing_rod"),
                    end,
                    -1.2,
                    scene,
                );
                props.spots.push((Deed::Fish, dock, FISH_REACH));
                // Three sites to build on, each marked with stakes until it is.
                for (work, at) in sites(&scene.field) {
                    let foot = ground(&scene.field, at);
                    let mut stakes = Batch::default();
                    for (dx, dz) in [(-0.7, -0.7), (0.7, -0.7), (-0.7, 0.7), (0.7, 0.7)] {
                        stakes.block(foot + vec3(dx, 0.3, dz), vec3(0.09, 0.6, 0.09), 0xc9a26a);
                        stakes.block(foot + vec3(dx, 0.58, dz), vec3(0.16, 0.08, 0.16), 0xe0582e);
                    }
                    let (mut lit, mut glow) = (Batch::default(), Batch::default());
                    match work {
                        Work::Scarecrow => stand(
                            &mut lit,
                            &mut glow,
                            model!("buildings_and_props/scarecrow"),
                            foot,
                            0.4,
                            scene,
                        ),
                        Work::Store => {
                            for (k, (dx, dz)) in
                                [(-0.6, 0.), (0.6, 0.1), (0., -0.7)].into_iter().enumerate()
                            {
                                let file = model!("buildings_and_props/hay_bale");
                                stand(
                                    &mut lit,
                                    &mut glow,
                                    file,
                                    foot + vec3(dx, 0., dz),
                                    k as f32,
                                    scene,
                                );
                            }
                            for (dx, dz) in [(-0.9, 0.8), (0.9, 0.9), (0.2, 0.9)] {
                                let file = model!("buildings_and_props/amphora");
                                stand(
                                    &mut lit,
                                    &mut glow,
                                    file,
                                    foot + vec3(dx, 0., dz),
                                    dx,
                                    scene,
                                );
                            }
                        }
                        // The art kit's shrine is the size of a house. This is a
                        // wayside one: a stepped altar with her torch on it.
                        Work::Shrine => {
                            lit.block(foot + vec3(0., 0.15, 0.), vec3(1.5, 0.3, 1.5), 0xc9b8a8);
                            lit.block(foot + vec3(0., 0.42, 0.), vec3(1.1, 0.24, 1.1), 0xd8cab8);
                            lit.block(foot + vec3(0., 1.0, 0.), vec3(0.5, 0.95, 0.5), 0xe8dcc8);
                            lit.block(foot + vec3(0., 1.52, 0.), vec3(0.72, 0.12, 0.72), 0x3a6ad8);
                            lit.block(foot + vec3(0., 1.72, 0.), vec3(0.2, 0.3, 0.2), 0xc9a26a);
                            glow.block(foot + vec3(0., 1.98, 0.), vec3(0.26, 0.26, 0.26), 0xffc83d);
                            glow.block(foot + vec3(0., 2.2, 0.), vec3(0.14, 0.22, 0.14), 0xfff2a0);
                        }
                    }
                    props.works.push((stakes, lit, glow));
                    props.spots.push((Deed::Build(work), at, 2.4));
                }
                // The gate is worked from a post a few steps inside it.
                let (gx, gz) = atlas::exit(&scene.field, Side::East);
                props.doors = crate::onkeion::gate::doors(gz).into();
                let post = open_near(&scene.field, (gx - 4.2, gz + 1.6));
                let foot = ground(&scene.field, post);
                props
                    .soil
                    .block(foot + vec3(0., 0.55, 0.), vec3(0.22, 1.1, 0.22), 0x6a3c2c);
                props
                    .soil
                    .block(foot + vec3(0., 1.0, 0.), vec3(0.7, 0.12, 0.12), 0xc9a26a);
                props.spots.push((Deed::Gate, post, 1.5));
                for (i, mover) in scene.movers.iter().enumerate() {
                    if let Motion::Watch(_) = mover.motion {
                        props.villagers.push((mover.pivot.x, mover.pivot.z));
                        props.movers.push(i);
                    }
                }
                for (i, &at) in PLOT_AT.iter().enumerate() {
                    props.spots.push((Deed::Sow(i), at, PLOT_REACH));
                    props.spots.push((Deed::Reap(i), at, PLOT_REACH));
                    let foot = ground(&scene.field, at);
                    props
                        .soil
                        .block(foot + vec3(0., 0.03, 0.), vec3(1.25, 0.12, 1.25), 0x4a2a24);
                    props
                        .soil
                        .block(foot + vec3(0., 0.06, 0.), vec3(1.05, 0.12, 1.05), 0x6a3c2c);
                    // Three stages for each crop in the order of `Crop`, then
                    // the undying wheat.
                    let stages = [
                        model!("crops/barley_1"),
                        model!("crops/barley_2"),
                        model!("crops/barley_3"),
                        model!("crops/wheat_1"),
                        model!("crops/wheat_2"),
                        model!("crops/wheat_3"),
                        model!("crops/grape_1"),
                        model!("crops/grape_2"),
                        model!("crops/grape_3"),
                        model!("crops/olive_1"),
                        model!("crops/olive_2"),
                        model!("crops/olive_3"),
                        model!("crops/pomegranate_1"),
                        model!("crops/pomegranate_2"),
                        model!("crops/pomegranate_3"),
                        model!("crops/ambrosial_wheat_1"),
                        model!("crops/ambrosial_wheat_2"),
                        model!("crops/ambrosial_wheat_3"),
                    ];
                    props.crops.push(stages.map(|file: &[u8]| {
                        let (mut lit, mut glow) = (Batch::default(), Batch::default());
                        // Grain stands nine to a plot. A vine or a tree is one.
                        let tall = glb::load(file)
                            .expect("a model from art/models")
                            .iter()
                            .flat_map(|t| t.points)
                            .any(|p| p.y > 1.4);
                        for k in if tall { 4..5 } else { 0..9 } {
                            let offset = vec3((k % 3) as f32 - 1., 0., (k / 3) as f32 - 1.) * 0.33;
                            let at = foot + offset + vec3(0., 0.1, 0.);
                            stand(&mut lit, &mut glow, file, at, k as f32 * 1.9, scene);
                        }
                        lit
                    }));
                }
            }
            "thelpusa" => {
                let spawn = scene.field.spawn();
                let at = open_near(&scene.field, (spawn.0 + 2.5, spawn.1 - 7.));
                let foot = ground(&scene.field, at);
                // He faces south, toward the road in from the Vale.
                stand(
                    &mut props.lit,
                    &mut props.glow,
                    model!("gods/god_ploutos"),
                    foot,
                    0.,
                    scene,
                );
                scene.field.add(at.0, at.1, 0.5, 0.5);
                props
                    .spots
                    .push((Deed::Greet(Who::Ploutos), at, TALK_REACH));
                // The sword he sells stands point up beside him.
                let sword = model!("equipment/sword_xiphos");
                let beside = foot + vec3(0.75, 0.35, 0.1);
                stand(&mut props.lit, &mut props.glow, sword, beside, 0.6, scene);
            }
            _ => {}
        }
        // The gods the art set down here can be spoken with.
        for (model, at) in &scene.people {
            if let Some(who) = Who::of(model) {
                props
                    .spots
                    .push((Deed::Greet(who), (at.x, at.z), TALK_REACH + 1.));
            }
        }
        // The armies of the Ladon, set down near where the road comes in.
        // Each is (model, meters east and south of the spawn, degrees turned).
        type Dweller = (&'static [u8], f32, f32, f32);
        let frog = model!("mythical_creatures/frog_warrior");
        let mouse = model!("mythical_creatures/mouse_warrior");
        let dwellers: Vec<Dweller> = match scene.name.as_str() {
            // The frogs and the mice face each other across the bank.
            "ladon_waters" => vec![
                (frog, -5.5, -5., 90.),
                (frog, -6.5, -7., 90.),
                (frog, -5.5, -9., 90.),
                (mouse, 3.5, -5., -90.),
                (mouse, 4.5, -7., -90.),
                (mouse, 3.5, -9., -90.),
            ],
            _ => vec![],
        };
        let spawn = scene.field.spawn();
        // The road into the Ladon comes in through the shallows, which lie
        // 0.9 m below the surface. Its creatures stand on the banks.
        let floor = if scene.name == "ladon_waters" {
            scene.field.ground(spawn.0, spawn.1) + 1.0
        } else {
            f32::NEG_INFINITY
        };
        for (file, east, south, turn) in dwellers {
            let at = dry_near(&scene.field, (spawn.0 + east, spawn.1 + south), floor);
            let foot = ground(&scene.field, at);
            stand(
                &mut props.lit,
                &mut props.glow,
                file,
                foot,
                turn.to_radians(),
                scene,
            );
            scene.field.add(at.0, at.1, 0.7, 0.7);
        }
        self.props = props;
        self.tale.arrive(&scene.name);
    }

    /// One physics tick. Barley grows everywhere. Raids happen at Onkeion,
    /// once there is a crop in the ground worth staying for.
    /// True on the tick the player is worn down and falls. They should then
    /// be woken at `wake_at` in Onkeion.
    pub fn tick(&mut self, scene: &mut Scene, p: &mut Walker) -> bool {
        self.step(scene, p);
        let touched =
            (scene.home && self.raid.touching) || self.hunt.as_ref().is_some_and(|h| h.1.touching);
        self.health
            .fit(FULL + if self.tale.helmet() { 2 } else { 0 });
        let fell = self.health.tick(touched, self.tale.armor);
        if fell {
            self.tale.fell();
        }
        fell
    }

    /// Where the player wakes after a fall: in front of Demeter.
    pub fn wake_at(field: &Field) -> (f32, f32) {
        open_near(field, (DEMETER.0, DEMETER.1 + 2.6))
    }

    fn step(&mut self, scene: &mut Scene, p: &mut Walker) {
        self.tale.tick();
        self.swing = self.swing.saturating_add(1);
        if let Some(ticks) = &mut self.ended {
            *ticks += 1;
        }
        if let Some((_, hunt)) = &mut self.hunt {
            hunt.tick(&scene.field, p);
        }
        if self.flock.tick(&scene.field, p) {
            self.tale.herded();
        }
        let early = matches!(self.tale.chapter, Chapter::Arrival | Chapter::Sowing);
        if !scene.home || early {
            self.raid.touching = false;
            return;
        }
        if self.tale.at_peace() {
            // Nothing hungry crosses the wall any more. Whoever was taken is home.
            self.raid = Raid::default();
            if !self.known_over {
                self.known_over = true;
                self.ended = Some(0);
            }
        } else {
            self.raid.calm = self.tale.has_built(Work::Shrine);
            let shut = self.tale.gate == Gate::Shut;
            match self.raid.tick(&scene.field, &self.props.villagers, p, shut) {
                Some(Event::Came(kind)) => self.tale.tell(match kind {
                    Kind::Wolf => Cue::Wolf,
                    Kind::Boar => Cue::Boar,
                    Kind::Crab | Kind::Bird => Cue::Crab,
                }),
                Some(Event::Took(_)) => self.tale.tell(Cue::Taken),
                Some(Event::Fed) => self.tale.raided(),
                Some(Event::Battering) => self.tale.tell(Cue::Battering),
                Some(Event::Broke) => self.tale.gate_broke(),
                _ => {}
            }
        }
        for (i, &mover) in self.props.movers.iter().enumerate() {
            scene.movers[mover].hidden = self.raid.taken.get(i).copied().unwrap_or(false);
        }
    }

    /// True if the road out by `side` is shut: the east gate, when barred.
    pub fn barred(&self, scene: &Scene, side: Side) -> bool {
        scene.home && side == Side::East && self.tale.gate == Gate::Shut
    }

    /// The player swings at whatever is in front of them.
    pub fn strike(&mut self, p: &Walker, facing: (f32, f32)) {
        // A swing takes a moment. Mashing the key does not hit faster.
        if self.swing < SWING {
            return;
        }
        self.swing = 0;
        // Artemis's bow carries nine meters.
        let far = if self.tale.bow() {
            9.
        } else {
            hill_game::raid::REACH
        };
        if let Some((trial, hunt)) = &mut self.hunt
            && hunt.strike(p, facing, self.tale.blows(), far)
        {
            self.tale.won(*trial);
        }
        if let Some(Event::Driven(kind)) = self.raid.strike(p, facing, self.tale.blows(), far) {
            self.tale.drove(kind.nature().2);
        }
    }

    /// Draws the beast, which is not in the baked shadows, at full brightness.
    /// Where the first thing is that the story would let `want` be done on.
    pub fn spot(&self, want: fn(Deed) -> bool) -> Option<((f32, f32), f32)> {
        self.props
            .spots
            .iter()
            .find(|s| want(s.0) && self.tale.offer(s.0).is_some())
            .map(|s| (s.1, s.2))
    }

    /// Where every monster about is standing.
    pub fn foes(&self, scene: &Scene) -> Vec<(f32, f32)> {
        let mut out = vec![];
        if let (Some(b), true) = (self.raid.beast, scene.home) {
            out.push((b.x, b.z));
        }
        if let Some((_, hunt)) = &self.hunt {
            out.extend(hunt.foes.iter().filter(|f| !f.gone).map(|f| (f.x, f.z)));
        }
        out
    }

    /// Draws what the player holds, low and to the right of the eye, and
    /// swings it for a moment after a strike.
    pub fn draw_hand(&self, eye: Vec3, yaw: f32, pitch: f32) {
        let which = if self.tale.forged {
            2
        } else if self.tale.purse.sword {
            1
        } else {
            0
        };
        let Some((lit, glow)) = self.props.hands.get(which) else {
            return;
        };
        // Out and down fast, back slowly.
        let t = (self.swing as f32 / SWING as f32).min(1.);
        let arc = if t < 0.3 {
            t / 0.3
        } else {
            1. - (t - 0.3) / 0.7
        };
        let gl = unsafe { get_internal_gl().quad_gl };
        gl.push_model_matrix(
            Mat4::from_translation(eye)
                * Mat4::from_rotation_y(-yaw)
                * Mat4::from_rotation_x(pitch)
                * Mat4::from_translation(vec3(0.3 - 0.22 * arc, -0.42, -0.62 - 0.1 * arc))
                * Mat4::from_rotation_x(-0.25 - 1.15 * arc)
                * Mat4::from_rotation_z(0.18 + 0.5 * arc)
                * Mat4::from_scale(Vec3::splat(0.55)),
        );
        lit.draw();
        glow.draw();
        gl.pop_model_matrix();
    }

    /// Draws whatever monsters are about: the raider at home, a trial's foes
    /// elsewhere.
    pub fn draw_beast(&self, scene: &Scene) {
        if let (Some(b), true) = (self.raid.beast, scene.home) {
            // While it batters the gate it is shown outside the doors, facing in.
            let outside = matches!(b.mood, hill_game::raid::Mood::Battering(_));
            let (x, facing) = if outside {
                (
                    crate::onkeion::gate::EAST + 1.4,
                    -std::f32::consts::FRAC_PI_2,
                )
            } else {
                (b.x, b.facing)
            };
            self.draw_one(scene, b.kind, (x, b.z), facing, b.stung);
        }
        if let Some((_, hunt)) = &self.hunt {
            for f in hunt.foes.iter().filter(|f| !f.gone) {
                self.draw_one(scene, f.kind, (f.x, f.z), f.facing, f.stung);
            }
        }
        for s in &self.flock.sheep {
            let at = vec3(s.x, scene.field.ground(s.x, s.z), s.z);
            let gl = unsafe { get_internal_gl().quad_gl };
            gl.push_model_matrix(Mat4::from_translation(at) * Mat4::from_rotation_y(s.facing));
            self.props.sheep.draw();
            gl.pop_model_matrix();
        }
    }
    fn draw_one(&self, scene: &Scene, kind: Kind, (x, z): (f32, f32), facing: f32, stung: u32) {
        let Some((lit, glow)) = self.props.beasts.get(kind as usize) else {
            return;
        };
        // It rears back for a moment when struck.
        let flinch = (1. - stung as f32 / 14.).max(0.) * -0.35;
        let at = vec3(x, scene.field.ground(x, z), z);
        let gl = unsafe { get_internal_gl().quad_gl };
        gl.push_model_matrix(
            Mat4::from_translation(at)
                * Mat4::from_rotation_y(facing)
                * Mat4::from_rotation_x(flinch),
        );
        lit.draw();
        glow.draw();
        gl.pop_model_matrix();
    }

    /// The nearest thing the player can do here, with the words for it.
    pub fn offer(&self, p: &Walker) -> Option<(Deed, String)> {
        self.props
            .spots
            .iter()
            .filter_map(|&(deed, at, reach)| {
                let away = (p.x - at.0).hypot(p.z - at.1);
                if away > reach {
                    return None;
                }
                let words = self.tale.offer(deed)?;
                Some((away, deed, words))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, deed, words)| (deed, words))
    }

    /// Draws what is lit by the sun, or what glows, with the material in use.
    pub fn draw(&self, glow: bool) {
        if glow {
            self.props.glow.draw();
            for (i, (_, _, glow)) in self.props.works.iter().enumerate() {
                if self.tale.has_built(WORKS[i]) {
                    glow.draw();
                }
            }
            return;
        }
        self.props.soil.draw();
        self.props.lit.draw();
        for (i, stages) in self.props.crops.iter().enumerate() {
            let crop = self.tale.sown[i];
            let first = crop as usize * 3;
            match self.tale.plots[i] {
                Plot::Bare => {}
                Plot::Growing(age) if age < crop.growth() / 2 => stages[first].draw(),
                Plot::Growing(_) => stages[first + 1].draw(),
                Plot::Ripe => stages[first + 2].draw(),
                Plot::Golden(age) if age < GOLDEN_GROWTH / 2 => stages[15].draw(),
                Plot::Golden(_) => stages[16].draw(),
                Plot::GoldenRipe => stages[17].draw(),
            }
        }
        for (i, lump) in self.props.ore.iter().enumerate() {
            if self.tale.ore_left(i) {
                lump.draw();
            }
        }
        for (i, (stakes, lit, _)) in self.props.works.iter().enumerate() {
            if self.tale.has_built(WORKS[i]) {
                lit.draw()
            } else {
                stakes.draw()
            }
        }
        if let Some(doors) = self.props.doors.get(self.tale.gate as usize) {
            doors.draw();
        }
    }

    /// The goal, the purse and whatever is being said, over the picture.
    pub fn overlay(&self) {
        let goal = self.tale.goal();
        let panel = Color::new(0.08, 0.06, 0.1, 0.88);
        let purse = self.tale.purse;
        let purse = format!(
            "Seed {} ({})    Harvest {}    Drachmae {}{}{}{}{}",
            purse.seeds,
            self.tale.seed.name(),
            purse.sheaves,
            purse.drachmae,
            match (self.tale.forged, purse.sword) {
                (true, _) => "    Forged sword",
                (_, true) => "    Sword",
                _ if self.tale.pickaxe => "    Pick",
                _ => "",
            },
            match (self.tale.armor, self.tale.helmet()) {
                (true, true) => "    Breastplate, helmet",
                (true, false) => "    Breastplate",
                (false, true) => "    Helmet",
                _ => "",
            },
            if purse.golden_seed {
                "    Undying seed"
            } else {
                ""
            },
            if purse.ambrosia {
                "    Ambrosial wheat"
            } else {
                ""
            }
        );
        // The closing words, for twenty seconds after the last line is earned.
        if self.ended.is_some_and(|t| t < 20 * 60) {
            let title = "ARCADIA";
            let under =
                "Onkeion is fed, kept and at peace. The farm is yours for as long as you like.";
            let wide = measure_text(title, None, 64, 1.).width;
            let (cx, y) = (screen_width() * 0.5, screen_height() * 0.3);
            let under_wide = measure_text(under, None, 22, 1.).width;
            draw_rectangle(
                cx - under_wide * 0.5 - 24.,
                y - 64.,
                under_wide + 48.,
                124.,
                panel,
            );
            draw_text(title, cx - wide * 0.5, y, 64., Color::from_hex(0xffc83d));
            draw_text(under, cx - under_wide * 0.5, y + 38., 22., WHITE);
        }
        let wide = measure_text(&goal, None, 20, 1.)
            .width
            .max(measure_text(&purse, None, 18, 1.).width);
        draw_rectangle(18., 18., wide + 28., 62., panel);
        draw_text(&goal, 32., 42., 20., WHITE);
        draw_text(&purse, 32., 68., 18., Color::from_hex(0xffe9a8));
        // Five hearts, in halves, under the purse. A hurt flashes the screen's edge.
        let hearts = self.health.full as f32 / 2.;
        draw_rectangle(18., 84., hearts * 26. + 24., 30., panel);
        for i in 0..self.health.full / 2 {
            let x = 32. + i as f32 * 26.;
            let filled = (self.health.left as f32 / 2. - i as f32).clamp(0., 1.);
            draw_rectangle(x, 92., 20., 14., Color::from_hex(0x4a2a3a));
            draw_rectangle(x, 92., 20. * filled, 14., Color::from_hex(0xff5a5a));
        }
        if self.health.stung() {
            let red = Color::new(1., 0.2, 0.2, 0.35);
            let (w, h) = (screen_width(), screen_height());
            draw_rectangle(0., 0., w, 26., red);
            draw_rectangle(0., h - 26., w, 26., red);
            draw_rectangle(0., 0., 26., h, red);
            draw_rectangle(w - 26., 0., 26., h, red);
        }
        let Some(line) = self.tale.line() else {
            return;
        };
        let rows = wrap(line.words, (screen_width() * 0.62).min(820.));
        let wide = rows
            .iter()
            .map(|r| measure_text(r, None, 22, 1.).width)
            .fold(0., f32::max);
        let named = !line.speaker.is_empty();
        let tall = rows.len() as f32 * 28. + if named { 54. } else { 26. };
        let (x, mut y) = ((screen_width() - wide) * 0.5, screen_height() - tall - 70.);
        draw_rectangle(x - 18., y, wide + 36., tall, panel);
        y += 30.;
        if named {
            draw_text(line.speaker, x, y, 22., Color::from_hex(0xffc83d));
            y += 28.;
        }
        for row in rows {
            draw_text(&row, x, y, 22., WHITE);
            y += 28.;
        }
    }
}

/// Breaks words into rows no wider than `width` pixels at the size lines are drawn.
fn wrap(words: &str, width: f32) -> Vec<String> {
    let mut rows = vec![String::new()];
    for word in words.split_whitespace() {
        let row = rows.last_mut().expect("at least one row");
        let longer = if row.is_empty() {
            word.to_string()
        } else {
            format!("{row} {word}")
        };
        if !row.is_empty() && measure_text(&longer, None, 22, 1.).width > width {
            rows.push(word.to_string());
        } else {
            *row = longer;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plots_and_demeter_can_be_reached_in_onkeion() {
        let field = crate::onkeion::field_for_tests();
        for (x, z) in PLOT_AT {
            // The player stands on the plot itself to work it.
            assert!(field.clear(x, z), "plot at {x}, {z} is blocked");
            assert!(z > 12., "plot at {x}, {z} would show in the opening view");
        }
        // Somewhere within reach of Demeter is open ground.
        let near = open_near(&field, (DEMETER.0, DEMETER.1 + 1.5));
        let away = (near.0 - DEMETER.0).hypot(near.1 - DEMETER.1);
        assert!(
            away < TALK_REACH,
            "nearest open ground is {away} m from Demeter"
        );
    }

    #[test]
    fn beasts_can_walk_from_their_roads_to_every_villager() {
        use hill_game::atlas;
        let field = crate::onkeion::field_for_tests();
        let villagers = [(-2.7, -0.2), (-0.7, 3.0), (3.1, -0.4), (-3.6, 9.4)];
        for kind in [Kind::Wolf, Kind::Crab] {
            let mut at = atlas::exit(&field, kind.road());
            for to in villagers {
                // Follow the steps all the way, as a beast would.
                let mut steps = 0;
                while (at.0 - to.0).hypot(at.1 - to.1) > 1.5 {
                    at = atlas::toward(&field, at, to, 1.5)
                        .unwrap_or_else(|| panic!("{kind:?} has no way to {to:?} from {at:?}"));
                    steps += 1;
                    assert!(steps < 400, "{kind:?} wanders on the way to {to:?}");
                }
            }
        }
    }

    /// Walks step by step, as a player would have to.
    fn walk(field: &Field, mut at: (f32, f32), to: (f32, f32), near: f32) -> Result<u32, String> {
        let mut steps = 0;
        while (at.0 - to.0).hypot(at.1 - to.1) > near {
            at = atlas::toward(field, at, to, near)
                .ok_or(format!("no way from {at:?} to {to:?}"))?;
            steps += 1;
            if steps > 600 {
                return Err(format!("still walking to {to:?} after 300 m"));
            }
        }
        Ok(steps)
    }

    #[test]
    fn everyone_the_story_needs_can_be_walked_to() {
        use crate::region::{NAMES, layout, read};
        // At home: Demeter, every plot and the gate post, from the spawn and
        // from each road in.
        let home = crate::onkeion::field_for_tests();
        let (gx, gz) = atlas::exit(&home, Side::East);
        let post = open_near(&home, (gx - 4.2, gz + 1.6));
        let mut starts = vec![home.spawn()];
        starts.extend(
            atlas::roads(atlas::HOME)
                .iter()
                .map(|r| atlas::exit(&home, r.0)),
        );
        for from in starts {
            walk(&home, from, DEMETER, TALK_REACH).unwrap();
            walk(&home, from, post, 1.5).unwrap();
            for plot in PLOT_AT {
                walk(&home, from, plot, PLOT_REACH).unwrap();
            }
        }
        // The dock's end and each building site can be reached.
        walk(&home, home.spawn(), dock_spot(), FISH_REACH).unwrap();
        // Nothing E does at home may sit where E should take a road.
        let mut deeds = vec![
            ("fishing", dock_spot(), FISH_REACH),
            ("Demeter", DEMETER, TALK_REACH),
        ];
        deeds.extend(sites(&home).map(|s| ("a site", s.1, 2.4)));
        deeds.extend(PLOT_AT.map(|at| ("a plot", at, PLOT_REACH)));
        for (what, at, reach) in deeds {
            for (side, _) in atlas::roads(atlas::HOME) {
                let exit = atlas::exit(&home, side);
                let gap = (at.0 - exit.0).hypot(at.1 - exit.1);
                assert!(
                    gap > atlas::NEAR + reach,
                    "{what} is {gap} m from the {side:?} road"
                );
            }
        }
        for (work, at) in sites(&home) {
            walk(&home, home.spawn(), at, 2.4).unwrap_or_else(|e| panic!("{work:?}: {e}"));
        }
        // A fallen player wakes within speaking distance of Demeter.
        let wake = Play::wake_at(&home);
        assert!((wake.0 - DEMETER.0).hypot(wake.1 - DEMETER.1) <= TALK_REACH);
        walk(&home, wake, home.spawn(), 1.).unwrap();
        // The post must not sit where the road's own prompt would hide it.
        assert!((post.0 - gx).hypot(post.1 - gz) > atlas::NEAR + 1.5);
        // Away: every god the art placed, and Ploutos, from each road in.
        let mut met = vec![];
        for name in NAMES {
            let (settings, parts) = read(name).unwrap();
            let field = layout::field(&settings, &parts);
            let spawn = field.spawn();
            let mut people: Vec<(Who, (f32, f32), f32)> = parts
                .iter()
                .filter_map(|p| {
                    Some((Who::of(&p.node)?, (p.origin.x, p.origin.z), TALK_REACH + 1.))
                })
                .collect();
            people.dedup();
            if name == "thelpusa" {
                let at = open_near(&field, (spawn.0 + 2.5, spawn.1 - 7.));
                people.push((Who::Ploutos, at, TALK_REACH));
            }
            // What the trials need: each lair near enough to rouse, each lump of ore.
            let smith = people.iter().find(|p| p.0 == Who::Hephaestus).map(|p| p.1);
            let mut marks: Vec<((f32, f32), f32)> = lairs(name, &field)
                .into_iter()
                .map(|at| (at, hill_game::trial::REACH))
                .collect();
            if name == "singing_hills" {
                let pan = people.iter().find(|p| p.0 == Who::Pan).map(|p| p.1);
                let (sheep, fold) = strays(&field, pan);
                assert_eq!(sheep.len(), 3);
                for at in sheep {
                    walk(&field, at, fold, hill_game::flock::FOLD - 1.)
                        .unwrap_or_else(|e| panic!("a stray to the fold: {e}"));
                    walk(&field, field.spawn(), at, hill_game::flock::CALL - 0.5)
                        .unwrap_or_else(|e| panic!("to a stray: {e}"));
                }
            }
            if name == "black_crag" {
                marks.extend(lodes(&field, smith).into_iter().map(|at| (at, 1.9)));
            }
            assert_eq!(
                marks.len(),
                Trial::of(name).map_or(0, |t| t.foes().map_or(3, |f| f.1)),
                "{name}"
            );
            for (at, reach) in marks {
                for (side, _) in atlas::roads(name) {
                    walk(&field, atlas::exit(&field, side), at, reach)
                        .unwrap_or_else(|e| panic!("trial in {name} from the {side:?} road: {e}"));
                }
            }
            for (who, at, reach) in people {
                for (side, _) in atlas::roads(name) {
                    let from = atlas::exit(&field, side);
                    walk(&field, from, at, reach).unwrap_or_else(|e| {
                        panic!("{who:?} in {name} from the {side:?} road: {e}")
                    });
                }
                met.push(who);
            }
        }
        for who in [
            Who::Ploutos,
            Who::Daughter,
            Who::Persephone,
            Who::Poseidon,
            Who::Artemis,
            Who::Pan,
            Who::Hephaestus,
            Who::Ares,
        ] {
            assert!(met.contains(&who), "{who:?} is nowhere to be found");
        }
    }

    #[test]
    fn only_what_the_story_allows_is_offered() {
        let mut play = Play::default();
        play.props.spots.push((Deed::Sow(0), (0., 0.), PLOT_REACH));
        play.props
            .spots
            .push((Deed::Greet(Who::Demeter), (2., 0.), TALK_REACH));
        let p = Walker::at((0.2, 0.));
        // No seed yet, so the plot offers nothing and Demeter is nearest.
        assert_eq!(play.offer(&p).map(|o| o.0), Some(Deed::Greet(Who::Demeter)));
        play.tale.act(Deed::Greet(Who::Demeter));
        assert_eq!(play.offer(&p).map(|o| o.0), Some(Deed::Sow(0)));
        assert_eq!(play.offer(&Walker::at((30., 30.))), None);
    }
}
