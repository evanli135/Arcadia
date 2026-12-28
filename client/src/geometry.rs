use macroquad::prelude::*;
use std::f32::consts::TAU;
pub fn rgb(c: u32) -> Color {
    Color::from_hex(c)
}
pub fn tint(c: Color, s: f32) -> Color {
    Color::new((c.r * s).min(1.), (c.g * s).min(1.), (c.b * s).min(1.), 1.)
}
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.,
    )
}
pub fn rnd() -> f32 {
    rand::gen_range(0., 1.)
}
pub fn dir(a: f32) -> Vec3 {
    vec3(a.cos(), 0., a.sin())
}
#[derive(Default)]
pub struct Batch(pub Vec<Mesh>);
impl Batch {
    pub fn draw(&self) {
        for m in &self.0 {
            draw_mesh(m)
        }
    }
    pub fn triangles(&self) -> usize {
        self.0.iter().map(|m| m.vertices.len() / 3).sum()
    }
    pub fn face(&mut self, p: [Vec3; 3], c: [Color; 3]) {
        self.moving_face(p, c, [Vec2::ZERO; 3]);
    }
    pub fn moving_face(&mut self, p: [Vec3; 3], c: [Color; 3], motion: [Vec2; 3]) {
        let corner = |i: usize| Vertex::new2(p[i], motion[i], c[i]);
        self.push([corner(0), corner(1), corner(2)]);
    }
    /// Adds a finished triangle as it is.
    pub fn push(&mut self, corners: [Vertex; 3]) {
        if self.0.last().is_none_or(|m| m.vertices.len() > 59990) {
            self.0.push(Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            });
        }
        let m = self.0.last_mut().unwrap();
        for v in corners {
            m.indices.push(m.vertices.len() as u16);
            m.vertices.push(v);
        }
    }
    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, col: Color) {
        self.shaded([a, b, c], [col; 3]);
    }
    pub fn shaded(&mut self, points: [Vec3; 3], colors: [Color; 3]) {
        self.lit(points, colors, crate::look::ONKEION_SUN.normalize());
    }
    /// Paints a face in one of three values by how squarely it meets `light`,
    /// a direction of length one.
    pub fn lit(&mut self, points: [Vec3; 3], colors: [Color; 3], light: Vec3) {
        self.lit_moving(points, colors, light, [Vec2::ZERO; 3]);
    }
    /// The same, for a face that sways or shimmers. See `moving_face`.
    pub fn lit_moving(
        &mut self,
        [a, b, c]: [Vec3; 3],
        colors: [Color; 3],
        light: Vec3,
        motion: [Vec2; 3],
    ) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        // Two-sided procedural faces use the same three paint values.
        let incidence = n.dot(light).abs();
        let light = if incidence < 0.22 {
            0.82
        } else if incidence < 0.73 {
            0.95
        } else {
            1.055
        };
        self.moving_face([a, b, c], colors.map(|col| tint(col, light)), motion);
    }
    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, col: Color) {
        self.tri(a, b, c, col);
        self.tri(a, c, d, col);
    }
    pub fn block(&mut self, p: Vec3, size: Vec3, c: u32) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|v| v * size * 0.5);
        for (u, v, w) in [(x, y, z), (y, z, x), (z, x, y)] {
            for q in [p + w, p - w] {
                self.quad(q - u - v, q + u - v, q + u + v, q - u + v, rgb(c));
            }
        }
    }
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, s: f32, c: u32) {
        let (x, z) = (b - a).normalize().any_orthonormal_pair();
        let edge = |i: usize| {
            let t = i as f32 * TAU / 8.;
            x * t.cos() + z * t.sin()
        };
        for i in 0..8 {
            let u = edge(i);
            let v = edge(i + 1);
            self.quad(a + r * u, a + r * v, b + s * v, b + s * u, rgb(c));
            if s > 0. {
                self.tri(b, b + s * u, b + s * v, rgb(c));
            }
        }
    }
    pub fn crown(&mut self, p: Vec3, size: Vec3, c: u32) {
        let ring = |h: f32, r: f32| {
            std::array::from_fn::<_, 7, _>(|i| {
                p + size
                    * (dir(i as f32 * TAU / 7. + h * 0.5) * r * (0.8 + rnd() * 0.4)
                        + Vec3::Y * (h + rnd() * 0.18))
            })
        };
        let a = ring(-0.37, 0.85);
        let b = ring(0.36, 0.92);
        for i in 0..7 {
            let j = (i + 1) % 7;
            self.tri(a[i], a[j], p - Vec3::Y * size.y, tint(rgb(c), 0.67));
            self.quad(a[i], a[j], b[j], b[i], rgb(c));
            self.tri(b[i], b[j], p + Vec3::Y * size.y, tint(rgb(c), 1.23));
        }
    }
}

/// Where the walker looks from, for leaving out what cannot be seen.
#[derive(Clone, Copy)]
pub struct Sight {
    pub eye: Vec3,
    /// Direction of view, of length one.
    pub view: Vec3,
    /// Angle from `view` to the corner of the picture, in radians.
    pub spread: f32,
    /// Small plants farther than this are left out.
    pub detail: f32,
}
impl Sight {
    /// From a vertical field of view and the picture's width over its height.
    pub fn new(eye: Vec3, view: Vec3, fov: f32, aspect: f32, detail: f32) -> Self {
        let spread = ((fov * 0.5).tan() * (1. + aspect * aspect).sqrt()).atan();
        Self {
            eye,
            view,
            spread,
            detail,
        }
    }
    /// Whether any part of a ball could be in the picture.
    pub fn sees(&self, center: Vec3, radius: f32) -> bool {
        let to = center - self.eye;
        let away = to.length();
        if away <= radius {
            return true;
        }
        let off = (to.dot(self.view) / away).clamp(-1., 1.).acos();
        off <= self.spread + (radius / away).asin()
    }
}

struct Tile {
    center: Vec3,
    radius: f32,
    /// Small plants, which are left out beyond a distance.
    detail: bool,
    batch: Batch,
}

/// A scene cut into squares of ground, so only those in view are drawn.
#[derive(Default)]
pub struct Tiles(Vec<Tile>);
impl Tiles {
    /// Sorts each triangle of `batch` into the square its middle falls in.
    pub fn add(&mut self, batch: Batch, size: f32, detail: bool) {
        let mut squares: std::collections::BTreeMap<(i32, i32), Batch> = Default::default();
        for mesh in &batch.0 {
            for t in mesh.vertices.as_chunks::<3>().0 {
                let mid = (t[0].position + t[1].position + t[2].position) / (3. * size);
                let square = squares.entry((mid.x.floor() as i32, mid.z.floor() as i32));
                square.or_default().push(*t);
            }
        }
        for batch in squares.into_values() {
            let points = || batch.0.iter().flat_map(|m| &m.vertices).map(|v| v.position);
            let lo = points().fold(Vec3::INFINITY, Vec3::min);
            let hi = points().fold(Vec3::NEG_INFINITY, Vec3::max);
            self.0.push(Tile {
                center: (lo + hi) * 0.5,
                // Leave room for grass that leans out of its square in the wind.
                radius: lo.distance(hi) * 0.5 + 0.3,
                detail,
                batch,
            });
        }
    }
    /// Draws what `sight` can see, or everything without one. Returns the
    /// number of triangles drawn.
    pub fn draw(&self, sight: Option<&Sight>) -> usize {
        let mut drawn = 0;
        for t in &self.0 {
            let seen = sight.is_none_or(|s| {
                s.sees(t.center, t.radius)
                    && !(t.detail && s.eye.distance(t.center) > s.detail + t.radius)
            });
            if seen {
                t.batch.draw();
                drawn += t.batch.triangles();
            }
        }
        drawn
    }
    pub fn triangles(&self) -> usize {
        self.0.iter().map(|t| t.batch.triangles()).sum()
    }
}

#[test]
fn sight_keeps_what_is_in_view_and_drops_what_is_behind() {
    let s = Sight::new(vec3(0., 1.6, 0.), -Vec3::Z, 1.14, 1.6, 40.);
    assert!(s.sees(vec3(0., 0., -30.), 1.));
    assert!(s.sees(vec3(20., 0., -30.), 1.));
    assert!(!s.sees(vec3(0., 0., 30.), 5.));
    assert!(!s.sees(vec3(60., 0., -10.), 5.));
    // Something large enough reaches into view from the side or from behind.
    assert!(s.sees(vec3(60., 0., -10.), 40.));
    assert!(s.sees(vec3(0., 0., 3.), 4.));
}

#[test]
fn tiles_keep_every_triangle() {
    let mut batch = Batch::default();
    for i in 0..500 {
        let p = vec3(i as f32 * 0.37 - 90., 0., (i * 7 % 160) as f32 - 80.);
        batch.tri(p, p + Vec3::X, p + Vec3::Z, WHITE);
    }
    let mut tiles = Tiles::default();
    tiles.add(batch, 16., false);
    assert_eq!(tiles.triangles(), 500);
    assert!(tiles.0.len() > 20);
    for t in &tiles.0 {
        let inside = |v: &Vertex| v.position.distance(t.center) <= t.radius;
        assert!(t.batch.0.iter().flat_map(|m| &m.vertices).all(inside));
    }
}
