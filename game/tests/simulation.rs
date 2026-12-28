use hill_engine::{Clock, PHYSICS_HZ};
use hill_game::{
    GROWTH, MARKET,
    homestead::{FarmEvent, Homestead},
    walk::{Field, RESPAWN_TICKS, Walker},
    world::{Movement, PlayerEvent, World},
};

const WEST: Movement = Movement {
    x: -1.,
    z: 0.,
    running: true,
};

#[test]
fn fixed_steps_agree_across_render_rates() {
    for fps in [30, 60, 120, 144] {
        let mut world = World::default();
        let field = Field::default();
        let mut clock = Clock::default();
        for _ in 0..fps {
            for _ in 0..clock.advance_physics(1. / fps as f64) {
                world.step(&field, WEST);
            }
        }
        let s = world.snapshot();
        assert_eq!(s.steps, PHYSICS_HZ as u64, "{fps} fps");
        assert_eq!(s.river.time(), 1.);
        assert!((5.1..5.4).contains(&s.player.distance));
    }
}

#[test]
fn respawn_emits_once_and_resets_interpolation() {
    let mut world = World::onkeion();
    let field = Field::default();
    for _ in 0..300 {
        if world.step(&field, WEST) == Some(PlayerEvent::Drowned) {
            break;
        }
    }
    assert_eq!(world.snapshot().player.dead_ticks, RESPAWN_TICKS);
    let checkpoint = world.clone();
    for _ in 1..RESPAWN_TICKS {
        assert_eq!(world.step(&field, WEST), None);
    }
    assert_eq!(world.step(&field, WEST), Some(PlayerEvent::Respawned));
    let s = world.snapshot();
    assert!(s.river.time() > checkpoint.snapshot().river.time());
    for p in [s.previous, s.player] {
        assert_eq!(
            (p.x, p.z, p.distance, p.dead_ticks),
            (Walker::default().x, 10., 0., 0)
        );
    }
    assert_eq!(world.step(&field, Movement::default()), None);
}

#[test]
fn checkpoint_replays_player_and_cargo_after_branching() {
    let field = Field::default();
    let mut original = World::onkeion();
    for _ in 0..30 {
        original.step(&field, WEST);
    }
    let mut replay = original.clone();
    for world in [&mut original, &mut replay] {
        for _ in 0..180 {
            world.step(&field, Movement::default());
        }
    }
    let a = original.snapshot();
    let b = replay.snapshot();
    assert_eq!(a.player.x, b.player.x);
    assert_eq!(a.steps, b.steps);
    assert_eq!(a.river.boxes.len(), b.river.boxes.len());
    assert!(!a.river.boxes.is_empty());
    for (left, right) in a.river.boxes.iter().zip(&b.river.boxes) {
        assert_eq!(left.center, right.center);
        assert_eq!(left.rotation, right.rotation);
    }
}

#[test]
fn invalid_input_cannot_poison_motion_or_bypass_collision() {
    let mut world = World::default();
    let mut field = Field::default();
    let start = world.snapshot().player.x;
    field.add(start - 2., 10., 1., 2.);
    for x in [f32::NAN, f32::INFINITY] {
        world.step(&field, Movement { x, ..WEST });
        assert_eq!(world.snapshot().player.x, start);
    }
    for _ in 0..60 {
        world.step(&field, Movement { x: -100., ..WEST });
    }
    assert!((1.12..=1.22).contains(&world.snapshot().player.distance));
}

#[test]
fn walk_plant_wait_harvest_and_sell_once() {
    let mut home = Homestead::default();
    let idle = Movement::default();
    assert_eq!(home.step(idle, true), None);
    let north = Movement { z: -1., ..idle };
    for _ in 0..19 {
        home.step(north, false);
    }
    assert_eq!(home.step(north, true), Some(FarmEvent::Planted((0, 0))));
    for _ in 1..GROWTH {
        assert_eq!(home.step(idle, true), None);
    }
    assert_eq!(home.step(idle, true), Some(FarmEvent::Harvested((0, 0))));
    for _ in 0..30 {
        home.step(Movement { x: 1., ..idle }, false);
    }
    assert_eq!(home.tile(), MARKET);
    assert_eq!(
        home.step(idle, true),
        Some(FarmEvent::Sold {
            count: 1,
            earned: 5
        })
    );
    assert_eq!(home.step(idle, true), None);
    assert_eq!((home.farm().turnips, home.farm().coins), (0, 5));
}
