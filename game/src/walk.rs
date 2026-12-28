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
/// Half the width of the walker's square footprint.
const REACH: f32 = 0.28;

/// One value per square cell of a map centered on the origin.
pub struct Grid<T> {
    half: f32,
    cell: f32,
    side: usize,
    cells: Vec<T>,
}
impl<T: Copy> Grid<T> {
    /// Covers `-half..=half` on x and z with a value at every `cell` meters.
    pub fn new(half: f32, cell: f32, fill: T) -> Self {
        let side = (2. * half / cell).ceil() as usize + 1;
        Self {
            half,
            cell,
            side,
            cells: vec![fill; side * side],
        }
    }
    /// Column and row of a position, in cells, before rounding.
    fn place(&self, x: f32, z: f32) -> (f32, f32) {
        ((x + self.half) / self.cell, (z + self.half) / self.cell)
    }
    fn index(&self, i: isize, j: isize) -> Option<usize> {
        let inside = |v: isize| (0..self.side as isize).contains(&v);
        (inside(i) && inside(j)).then(|| j as usize * self.side + i as usize)
    }
    /// The value at the nearest cell, or `None` off the map.
    pub fn nearest(&self, x: f32, z: f32) -> Option<T> {
        let (i, j) = self.place(x, z);
        let at = self.index(i.round() as isize, j.round() as isize)?;
        Some(self.cells[at])
    }
    /// Calls `change` for each cell center inside a triangle, with the cell's
    /// value and the triangle's height there. Points are `[x, y, z]`.
    pub fn cover(&mut self, t: [[f32; 3]; 3], mut change: impl FnMut(&mut T, f32)) {
        let [a, b, c] = t.map(|p| self.place(p[0], p[2]));
        let det = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if det.abs() < 1e-9 {
            return;
        }
        let low = |f: fn(f32, f32) -> f32, p: f32, q: f32, r: f32| f(f(p, q), r);
        let (i0, i1) = (low(f32::min, a.0, b.0, c.0), low(f32::max, a.0, b.0, c.0));
        let (j0, j1) = (low(f32::min, a.1, b.1, c.1), low(f32::max, a.1, b.1, c.1));
        for j in j0.floor() as isize..=j1.ceil() as isize {
            for i in i0.floor() as isize..=i1.ceil() as isize {
                let (x, z) = (i as f32 - a.0, j as f32 - a.1);
                let u = (x * (c.1 - a.1) - z * (c.0 - a.0)) / det;
                let v = (z * (b.0 - a.0) - x * (b.1 - a.1)) / det;
                // A little slack so cells on a shared edge are never missed.
                if u.min(v) < -1e-4 || u + v > 1.0001 {
                    continue;
                }
                if let Some(at) = self.index(i, j) {
                    let y = t[0][1] * (1. - u - v) + t[1][1] * u + t[2][1] * v;
                    change(&mut self.cells[at], y);
                }
            }
        }
    }
}
impl Grid<f32> {
    /// Blends the four values around a position. The edge extends outward.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let last = (self.side - 1) as f32;
        let (i, j) = self.place(x, z);
        let (i, j) = (i.clamp(0., last), j.clamp(0., last));
        let (a, b) = (
            (i as usize).min(self.side - 2),
            (j as usize).min(self.side - 2),
        );
        let (u, v) = (i - a as f32, j - b as f32);
        let at = |a: usize, b: usize| self.cells[b * self.side + a];
        (at(a, b) * (1. - u) + at(a + 1, b) * u) * (1. - v)
            + (at(a, b + 1) * (1. - u) + at(a + 1, b + 1) * u) * v
    }
}
impl Grid<bool> {
    /// Marks every cell whose center is within `r` of a point.
    pub fn mark(&mut self, x: f32, z: f32, r: f32) {
        let (i, j) = self.place(x, z);
        let n = r / self.cell;
        for b in (j - n).floor() as isize..=(j + n).ceil() as isize {
            for a in (i - n).floor() as isize..=(i + n).ceil() as isize {
                if (a as f32 - i).hypot(b as f32 - j) <= n
                    && let Some(at) = self.index(a, b)
                {
                    self.cells[at] = true;
                }
            }
        }
    }
    /// True if any marked cell center lies within the walker's footprint.
    fn touches(&self, x: f32, z: f32) -> bool {
        let (i0, j0) = self.place(x - REACH, z - REACH);
        let (i1, j1) = self.place(x + REACH, z + REACH);
        (j0.ceil() as isize..=j1.floor() as isize).any(|j| {
            (i0.ceil() as isize..=i1.floor() as isize)
                .any(|i| self.index(i, j).is_some_and(|at| self.cells[at]))
        })
    }
}

/// Ground read from a region's model instead of Onkeion's formula.
pub struct Land {
    pub heights: Grid<f32>,
    /// Cells a walker cannot enter: walls, rocks, trunks and people.
    pub blocked: Grid<bool>,
    /// West, east, north and south limits: the least and greatest x, then z.
    pub bounds: [f32; 4],
    /// The steepest slope a walker manages, up or down, as rise over run.
    pub steepest: f32,
    pub spawn: (f32, f32),
}

#[derive(Default)]
pub struct Field {
    pub solids: Vec<[f32; 4]>,
    /// `None` is Onkeion.
    pub land: Option<Land>,
}
impl Field {
    pub fn add(&mut self, x: f32, z: f32, w: f32, d: f32) {
        self.solids.push([x, z, w * 0.5 + REACH, d * 0.5 + REACH]);
    }
    /// Height of whatever a walker stands on.
    pub fn ground(&self, x: f32, z: f32) -> f32 {
        match &self.land {
            Some(land) => land.heights.height(x, z),
            None => footing(x, z),
        }
    }
    /// Where a walker starts.
    pub fn spawn(&self) -> (f32, f32) {
        self.land.as_ref().map_or((path(10.), 10.), |l| l.spawn)
    }
    pub fn clear(&self, x: f32, z: f32) -> bool {
        let inside = match &self.land {
            Some(l) => {
                (l.bounds[0]..=l.bounds[1]).contains(&x)
                    && (l.bounds[2]..=l.bounds[3]).contains(&z)
                    && !l.blocked.touches(x, z)
            }
            None => {
                (ladon::DOCK_END - 1. ..=19.).contains(&x) && z <= 21. && z >= crag_foot(x) + 0.32
            }
        };
        inside
            && self
                .solids
                .iter()
                .all(|&[a, b, w, d]| (x - a).abs() >= w || (z - b).abs() >= d)
    }
    /// Whether a walker at `from` can move to `to`, a short step away.
    pub fn open(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        self.clear(to.0, to.1)
            && self.land.as_ref().is_none_or(|l| {
                // Cliffs stop a walker both ways, so nobody drops into a canal
                // they cannot climb out of.
                let rise = l.heights.height(to.0, to.1) - l.heights.height(from.0, from.1);
                rise.abs() <= l.steepest * (to.0 - from.0).hypot(to.1 - from.1)
            })
    }
}
#[derive(Clone, Copy)]
pub struct Walker {
    pub x: f32,
    pub z: f32,
    pub distance: f32,
    pub dead_ticks: u16,
    /// Height above the ground while jumping, in meters.
    pub lift: f32,
    vx: f32,
    vz: f32,
    /// Upward speed in meters a second.
    vy: f32,
}
/// Rises about 0.9 m and lands 0.6 s later.
const JUMP: f32 = 6.;
const GRAVITY: f32 = 20.;
impl Default for Walker {
    fn default() -> Self {
        Self {
            x: path(10.),
            z: 10.,
            distance: 0.,
            dead_ticks: 0,
            lift: 0.,
            vx: 0.,
            vz: 0.,
            vy: 0.,
        }
    }
}
pub const RESPAWN_TICKS: u16 = 150;
impl Walker {
    pub fn at((x, z): (f32, f32)) -> Self {
        Self {
            x,
            z,
            ..Self::default()
        }
    }
    /// Knocks the walker along the ground. Their own legs soon take over again.
    pub fn shove(&mut self, vx: f32, vz: f32) {
        self.vx += vx;
        self.vz += vz;
    }
    /// Leaves the ground, if standing on it.
    pub fn jump(&mut self) {
        if self.lift == 0. && self.dead_ticks == 0 {
            self.vy = JUMP;
        }
    }
    pub fn step(&mut self, field: &Field, dx: f32, dz: f32, run: bool, dt: f32) {
        if self.dead_ticks > 0 {
            self.dead_ticks -= 1;
            if self.dead_ticks == 0 {
                *self = Self::default();
            }
            return;
        }
        // A jump rises and falls on its own. It does not carry over obstacles.
        if self.lift > 0. || self.vy > 0. {
            self.vy -= GRAVITY * dt;
            self.lift = (self.lift + self.vy * dt).max(0.);
            if self.lift == 0. {
                self.vy = 0.;
            }
        }
        let speed = if run { 5.6 } else { 3.35 };
        let k = 1. - (-14. * dt).exp();
        self.vx += (dx * speed - self.vx) * k;
        self.vz += (dz * speed - self.vz) * k;
        let (x, z) = (self.x, self.z);
        if field.open((x, z), (x + self.vx * dt, z)) {
            self.x += self.vx * dt
        } else {
            self.vx = 0.
        }
        if field.open((self.x, z), (self.x, z + self.vz * dt)) {
            self.z += self.vz * dt
        } else {
            self.vz = 0.
        }
        // Only Onkeion borders the Ladon. Regions let a walker wade.
        if field.land.is_none() && self.x <= ladon::BANK && !ladon::on_dock(self.x, self.z) {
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

#[cfg(test)]
fn slab() -> Land {
    // A ramp that climbs 1 m per meter toward the east, then a cliff.
    let mut heights = Grid::new(20., 0.5, 0.);
    for (x0, x1, y0, y1) in [
        (-20., 10., -20., 10.),
        (10., 12., 10., 20.),
        (12., 20., 20., 20.),
    ] {
        let p = |x: f32, z: f32| [x, if x == x0 { y0 } else { y1 }, z];
        for t in [
            [p(x0, -20.), p(x1, -20.), p(x1, 20.)],
            [p(x0, -20.), p(x1, 20.), p(x0, 20.)],
        ] {
            heights.cover(t, |h, y| *h = y);
        }
    }
    Land {
        heights,
        blocked: Grid::new(20., 0.25, false),
        bounds: [-18., 18., -18., 18.],
        steepest: 2.2,
        spawn: (0., 5.),
    }
}
#[test]
fn reads_height_between_cells() {
    let land = slab();
    for (x, y) in [(-20., -20.), (0.3, 0.3), (7.77, 7.77), (9.5, 9.5)] {
        let h = land.heights.height(x, 3.1);
        assert!((h - y).abs() < 1e-3, "height {h} at {x}");
    }
    assert_eq!(land.heights.height(99., 99.), 20.);
}
#[test]
fn climbs_slopes_but_not_cliffs() {
    let f = Field {
        land: Some(slab()),
        ..Field::default()
    };
    let mut p = Walker::at(f.spawn());
    assert_eq!((p.x, p.z), (0., 5.));
    for _ in 0..600 {
        p.step(&f, 1., 0., true, 1. / 60.);
    }
    // The cliff rises 5 m per meter from x = 10.
    assert!(p.x > 9.5 && p.x < 10.6, "stopped at {}", p.x);
    assert!((f.ground(p.x, p.z) - p.x).abs() < 1.5);
}
#[test]
fn stays_inside_bounds_and_out_of_marked_cells() {
    let mut land = slab();
    land.blocked.mark(0., 0., 1.);
    let f = Field {
        land: Some(land),
        ..Field::default()
    };
    let mut p = Walker::at(f.spawn());
    for _ in 0..600 {
        p.step(&f, 0., -1., false, 1. / 60.);
    }
    assert!(p.z > 1.2 && p.z < 1.5, "stopped at {}", p.z);
    for _ in 0..1200 {
        p.step(&f, -1., 1., true, 1. / 60.);
    }
    assert!((p.x + 18.).abs() < 0.1 && (p.z - 18.).abs() < 0.1);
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

#[test]
fn a_jump_rises_under_a_meter_and_lands() {
    let field = Field::default();
    let mut p = Walker::default();
    p.jump();
    let (mut top, mut ticks) = (0f32, 0);
    loop {
        p.step(&field, 0., 0., false, 1. / 60.);
        top = top.max(p.lift);
        ticks += 1;
        if p.lift == 0. {
            break;
        }
        // A second jump in the air does nothing.
        p.jump();
    }
    assert!((0.8..1.0).contains(&top), "rose {top} m");
    assert!((33..40).contains(&ticks), "{ticks} ticks in the air");
    p.step(&field, 0., 0., false, 1. / 60.);
    assert_eq!(p.lift, 0.);
}
