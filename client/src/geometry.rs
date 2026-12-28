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
    pub fn face(&mut self, p: [Vec3; 3], c: [Color; 3]) {
        self.moving_face(p, c, [Vec2::ZERO; 3]);
    }
    pub fn moving_face(&mut self, p: [Vec3; 3], c: [Color; 3], motion: [Vec2; 3]) {
        if self.0.last().is_none_or(|m| m.vertices.len() > 59990) {
            self.0.push(Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            });
        }
        let m = self.0.last_mut().unwrap();
        for ((v, col), uv) in p.into_iter().zip(c).zip(motion) {
            m.indices.push(m.vertices.len() as u16);
            m.vertices.push(Vertex::new2(v, uv, col));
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
