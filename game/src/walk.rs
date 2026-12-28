use crate::ladon;
/// Southern foot of Black Crag, shared by collision and the cliff mesh.
pub fn crag_foot(x: f32) -> f32 {
    // The western spur meets the headland above the Ladon.
    -56. + 21. * ((-x - 7.) / 10.).clamp(0., 1.) + 1.25 * (x * 0.45).sin() + 0.55 * (x * 1.27).cos()
}
pub fn ground(x: f32, z: f32) -> f32 {
    let inland = 0.38 * (x * 0.23 + z * 0.12).sin()
        + 0.32 * (z * 0.34).cos()
        + 0.18 * (x * 0.45 - z * 0.21).sin();
    let distance = x - crate::ladon::BANK;
    if distance <= 0. {
        return crate::ladon::LEVEL + distance.max(-5.);
    }
    let beach = ladon::LEVEL + distance * 0.25;
    beach + (inland - beach) * ((distance - 2.) / 3.).clamp(0., 1.)
}
pub fn footing(x: f32, z: f32) -> f32 {
    if ladon::on_dock(x, z) {
        ladon::DECK
    } else {
        ground(x, z)
    }
}
pub fn path(z: f32) -> f32 {
    2.4 * (z * 0.18).sin()
}
#[derive(Default)]
pub struct Field {
    pub solids: Vec<[f32; 4]>,
}
impl Field {
    pub fn add(&mut self, x: f32, z: f32, w: f32, d: f32) {
        self.solids.push([x, z, w * 0.5 + 0.28, d * 0.5 + 0.28]);
    }
    fn clear(&self, x: f32, z: f32) -> bool {
        (ladon::DOCK_END - 1. ..=19.).contains(&x)
            && z <= 21.
            && z >= crag_foot(x) + 0.32
            && self
                .solids
                .iter()
                .all(|&[a, b, w, d]| (x - a).abs() >= w || (z - b).abs() >= d)
    }
}
#[derive(Clone, Copy)]
pub struct Walker {
    pub x: f32,
    pub z: f32,
    pub distance: f32,
    pub dead_ticks: u16,
    vx: f32,
    vz: f32,
}
impl Default for Walker {
    fn default() -> Self {
        Self {
            x: path(10.),
            z: 10.,
            distance: 0.,
            dead_ticks: 0,
            vx: 0.,
            vz: 0.,
        }
    }
}
pub const RESPAWN_TICKS: u16 = 150;
impl Walker {
    pub fn step(&mut self, field: &Field, dx: f32, dz: f32, run: bool, dt: f32) {
        if self.dead_ticks > 0 {
            self.dead_ticks -= 1;
            if self.dead_ticks == 0 {
                *self = Self::default();
            }
            return;
        }
        let speed = if run { 5.6 } else { 3.35 };
        let k = 1. - (-14. * dt).exp();
        self.vx += (dx * speed - self.vx) * k;
        self.vz += (dz * speed - self.vz) * k;
        let (x, z) = (self.x, self.z);
        if field.clear(x + self.vx * dt, z) {
            self.x += self.vx * dt
        } else {
            self.vx = 0.
        }
        if field.clear(self.x, z + self.vz * dt) {
            self.z += self.vz * dt
        } else {
            self.vz = 0.
        }
        if self.x <= ladon::BANK && !ladon::on_dock(self.x, self.z) {
            self.dead_ticks = RESPAWN_TICKS;
        }
        self.distance += (x - self.x).hypot(z - self.z);
    }
}
#[test]
fn slides_along_wall() {
    let mut f = Field::default();
    f.add(0., 7., 30., 1.);
    let mut p = Walker::default();
    for _ in 0..60 {
        p.step(&f, 0.6, -0.8, true, 1. / 60.);
    }
    assert!(p.z >= 7.78 && p.z < 7.9 && p.x > 5.);
}
#[test]
fn entering_ladon_kills_and_respawns() {
    let mut p = Walker::default();
    let field = Field::default();
    for _ in 0..300 {
        p.step(&field, -1., 0., true, 1. / 60.);
        if p.dead_ticks > 0 {
            break;
        }
    }
    assert_eq!(p.dead_ticks, 150);
    assert!((crate::ladon::BANK - 0.1..=crate::ladon::BANK).contains(&p.x));
    for _ in 0..150 {
        p.step(&field, -1., 0., true, 1. / 60.);
    }
    assert_eq!((p.x, p.z, p.dead_ticks), (path(10.), 10., 0));
}

#[test]
fn dock_supports_walker_until_the_edge() {
    let mut p = Walker {
        x: -16.,
        z: ladon::DOCK_Z,
        ..Walker::default()
    };
    let field = Field::default();
    for _ in 0..75 {
        p.step(&field, -1., 0., true, ladon::STEP);
    }
    assert!(p.x < ladon::BANK && p.dead_ticks == 0);
    assert_eq!(footing(p.x, p.z), ladon::DECK);
    for (dx, dz) in [(-1., 0.), (0., 1.), (0., -1.)] {
        let mut walker = p;
        for _ in 0..40 {
            walker.step(&field, dx, dz, true, ladon::STEP);
        }
        assert!(walker.dead_ticks > 0);
    }
}
