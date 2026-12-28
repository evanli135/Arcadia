use super::*;
use hill_game::walk::crag_foot;

// Two overlapping ridges. The near summit breaks against the sunlit upper face.
fn ridge(x: f32, upper: bool) -> [Vec3; 6] {
    let (center, west, east, rise, depth) = if upper {
        (14., 46., 66., 56., 39.)
    } else {
        (0., 35., 44., 24., 14.)
    };
    // A broad eastern shoulder and a steeper drop toward Olympus in the west.
    let width = if x < center { west } else { east };
    let distance = ((x - center).abs() / width).min(1.);
    let t = 1. - distance.powf(1.28);

    let h = 8. + rise * t + 1.6 * (x * 0.84).sin() + rnd() * 1.9;
    let z = if upper { -69. } else { crag_foot(x) };
    let bend = ((-x - 18.) / 6.).clamp(0., 1.) * 65.;
    let depth = depth + if upper { 0. } else { z + 56. };
    let spur = rnd();
    let point = |height: f32, retreat: f32, lean: f32| {
        vec3(
            x + lean * (0.7 + spur),
            height,
            z - bend - retreat * depth - spur * retreat * 2.,
        )
    };
    [
        vec3(x, -3., z - bend),
        point(2. + spur * 2., 0.04, 0.),
        point(h * 0.35, 0.2, -0.6),
        point(h * 0.55, 0.42, -1.5),
        point(h * 0.84, 0.79, -0.4),
        point(h, 1., 0.),
    ]
}

fn range(m: &mut Batch, upper: bool) {
    let stone = if upper {
        [0x4b4565, 0x574f73, 0x726589, 0xa18ba2, 0xe6b79f]
    } else {
        [0x39394e, 0x44435d, 0x514967, 0x66597b, 0xa38898]
    };
    let mut left = ridge(-52., upper);
    for i in -25..=41 {
        let right = ridge(i as f32 * 2., upper);
        let striation = 0.82 + 0.25 * rnd();
        for (j, color) in stone.into_iter().enumerate() {
            m.quad(
                left[j],
                right[j],
                right[j + 1],
                left[j + 1],
                tint(rgb(color), striation),
            );
        }
        left = right;
    }
}

pub(super) fn build(m: &mut Batch, f: &mut Field) {
    range(m, true);
    range(m, false);
    for (x, z) in [
        (-10., -43.),
        (-8., -47.),
        (14., -40.),
        (16., -43.),
        (12., -49.),
        (17., -51.),
        (-6., -51.),
    ] {
        tree(m, f, x, z, true);
    }
    for i in -17..=19 {
        let x = i as f32;
        let z = crag_foot(x);
        let h = 0.5 + rnd() * 1.9;
        m.crown(base(x, z) + Y * h * 0.28, vec3(1.35, h, 1.05), 0x585264);
        f.add(x, z, 1.85, 1.65);
    }
    for (x, z, r) in [
        (-6., -39., 1.7),
        (-4.6, -38., 0.8),
        (9., -43., 2.1),
        (7., -44., 0.94),
        (4., -51., 1.3),
        (-3., -49., 1.1),
        (14., -36., 1.65),
        (-9., -26., 1.55),
        (-7.6, -25., 0.68),
        (-5., -31., 1.15),
        (-2.7, -26.8, 0.82),
        (4.8, -24., 1.22),
        (6.3, -24.6, 0.64),
        (7.7, -30., 1.65),
        (3., -32., 0.85),
        (-12., -32., 1.4),
        (12., -27., 1.),
    ] {
        let p = base(x, z);
        m.crown(p + Y * r * 0.37, vec3(r, r * 0.92, r * 0.86), 0x696076);
        f.add(x, z, 1.8 * r, 1.55 * r);
        for _ in 0..10 {
            let q = p + dir(rnd() * std::f32::consts::TAU) * r * (0.85 + rnd());
            m.crown(
                base(q.x, q.z),
                vec3(1., 0.78, 0.87) * (0.09 + rnd() * 0.24),
                0x908391,
            );
        }
    }
}

#[test]
fn trail_reaches_field_but_rocks_and_cliff_stop_walker() {
    use hill_game::{ladon::STEP, walk::Walker};
    let mut field = Field::default();
    build(&mut Batch::default(), &mut field);
    let mut player = Walker::default();
    player.x = 0.;
    player.z = -20.;
    for _ in 0..480 {
        player.step(&field, 0., -1., true, STEP);
    }
    assert!((crag_foot(0.)..-52.).contains(&player.z));
    player.x = 4.8;
    player.z = -21.;
    for _ in 0..90 {
        player.step(&field, 0., -1., true, STEP);
    }
    assert!((-23. ..-22.).contains(&player.z));
}
