pub fn ground(x: f32, z: f32) -> f32 {
    0.38 * (x * 0.23 + z * 0.12).sin()
        + 0.32 * (z * 0.34).cos()
        + 0.18 * (x * 0.45 - z * 0.21).sin()
        - ((-x - 17.) * 0.75).clamp(0., 2.8)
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
        (-17.8..=19.).contains(&x)
            && z.abs() <= 21.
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
    vx: f32,
    vz: f32,
}
impl Default for Walker {
    fn default() -> Self {
        Self {
            x: path(10.),
            z: 10.,
            distance: 0.,
            vx: 0.,
            vz: 0.,
        }
    }
}
impl Walker {
    pub fn step(&mut self, field: &Field, dx: f32, dz: f32, run: bool, dt: f32) {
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
