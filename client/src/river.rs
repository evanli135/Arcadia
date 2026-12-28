use crate::geometry::{Batch, rgb};
use hill_game::ladon::{self, BANK, FAR, LEVEL, River, SIDE};
use macroquad::prelude::*;

pub struct Rapids {
    water: [Mesh; 2],
    wood: Batch,
    shader: Material,
}
impl Rapids {
    pub fn new() -> Self {
        let water = [-ladon::REACH, 0.].map(|start| {
            let mut water = Mesh {
                vertices: vec![],
                indices: vec![],
                texture: None,
            };
            // The grid fits the 120,000 index budget and uses 16-bit vertex indices.
            const W: u16 = 73;
            for j in 0..=220u16 {
                for i in 0..W {
                    let p = vec3(BANK - i as f32 * 0.5, LEVEL, j as f32 * 0.5 + start);
                    water.vertices.push(Vertex::new2(p, Vec2::ZERO, WHITE));
                    if i > 0 && j > 0 {
                        let n = j * W + i;
                        water
                            .indices
                            .extend([n - W - 1, n - W, n, n, n - 1, n - W - 1]);
                    }
                }
            }
            water
        });
        let shader = load_material(
            ShaderSource::Glsl {
                vertex: r#"#version 100
 attribute vec3 position;
 uniform mat4 Projection,Model;
 varying highp vec3 point;
 void main(){point=position;gl_Position=Projection*Model*vec4(position,1.0);}"#,
                fragment: include_str!("river.frag"),
            },
            MaterialParams {
                pipeline_params: miniquad::PipelineParams {
                    depth_test: miniquad::Comparison::LessOrEqual,
                    depth_write: true,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("clock", UniformType::Float1),
                    UniformDesc::new("channel", UniformType::Float4),
                ],
                ..Default::default()
            },
        )
        .expect("river shader");
        shader.set_uniform("channel", vec4(BANK, FAR, LEVEL, ladon::FLOW));
        let mut wood = Batch::default();
        wood.block(Vec3::ZERO, Vec3::splat(SIDE - 0.06), 0x76391d);
        for (u, v, n) in [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::Z, Vec3::X, Vec3::Y),
        ] {
            for sign in [-1., 1.] {
                let face = n * sign * (SIDE * 0.5);
                for i in -2..=2 {
                    wood.block(
                        face + u * i as f32 * 0.191,
                        u * 0.182 + v * 0.97 + n * 0.065,
                        if i % 2 == 0 { 0xd9893c } else { 0xc66a2d },
                    );
                }
                for d in [-0.52, 0.52] {
                    wood.block(face + u * d, v * SIDE + u * 0.13 + n * 0.12, 0xffbd65);
                    wood.block(face + v * d, u * SIDE + v * 0.13 + n * 0.12, 0xf2a44c);
                }
                let center = face + n * sign * 0.05;
                let diag = (u + v) * 0.46;
                let side = (u - v) * 0.05;
                wood.quad(
                    center - diag - side,
                    center - diag + side,
                    center + diag + side,
                    center + diag - side,
                    rgb(0xffcd79),
                );
            }
        }
        Self {
            water,
            shader,
            wood,
        }
    }
    pub fn draw(&mut self, river: &River) {
        let t = river.time();
        for v in self.water.iter_mut().flat_map(|m| &mut m.vertices) {
            let p = &mut v.position;
            p.y = ladon::height(p.x, p.z, t);
        }
        self.shader.set_uniform("clock", t);
        gl_use_material(&self.shader);
        for mesh in &self.water {
            draw_mesh(mesh);
        }
        gl_use_default_material();
        for b in &river.boxes {
            let transform = Mat4::from_rotation_translation(b.rotation, b.center);
            // Macroquad applies the model matrix to every face of this rigid crate.
            unsafe {
                get_internal_gl().quad_gl.push_model_matrix(transform);
            }
            self.wood.draw();
            unsafe {
                get_internal_gl().quad_gl.pop_model_matrix();
            }
        }
    }
}
pub fn overlay(x: f32, dead: u16) {
    let w = screen_width();
    let h = screen_height();
    let center = |s: &str, y: f32, size: u16, c: Color| {
        let length = measure_text(s, None, size, 1.).width;
        draw_text(s, (w - length) * 0.5, y, size as f32, c);
    };
    if dead > 0 {
        let t = 1. - dead as f32 / hill_game::walk::RESPAWN_TICKS as f32;
        draw_rectangle(
            0.,
            0.,
            w,
            h,
            Color::new(0.018, 0.052, 0.12, (0.48 + t * 1.2).min(0.94)),
        );
        center("The Ladon claimed you", h * 0.48, 42, rgb(0xffe6a6));
        center("Returning to Onkeion...", h * 0.48 + 40., 24, WHITE);
    } else if x < BANK + 4.5 {
        draw_rectangle(
            w * 0.5 - 169.,
            24.,
            338.,
            64.,
            Color::new(0.05, 0.08, 0.14, 0.78),
        );
        center("L A D O N   R I V E R", 51., 23, rgb(0xffdf92));
        center("Deadly current   /   Stay out of water", 74., 18, WHITE);
    }
}

pub fn dock(m: &mut Batch) {
    use ladon::{DECK, DOCK_END, DOCK_START, DOCK_Z, HALF_WIDTH};
    let length = DOCK_START - DOCK_END;
    let pitch = length / 22.;
    for i in 0..22 {
        let x = DOCK_END + pitch * (i as f32 + 0.5);
        let color = [0xb86a3f, 0xd88a52, 0xc47947, 0xe09b5f, 0xbc7044][i % 5];
        m.block(
            vec3(x, DECK - 0.06, DOCK_Z),
            vec3(pitch - 0.015, 0.12, 2. * HALF_WIDTH),
            color,
        );
        for side in [-1., 1.] {
            let nail = vec3(x, DECK, DOCK_Z + side * 0.84);
            m.rod(nail, nail + Vec3::Y * 0.009, 0.024, 0.024, 0x503a35);
        }
    }
    for side in [-1., 1.] {
        m.block(
            vec3(DOCK_END + length * 0.5, DECK - 0.22, DOCK_Z + side * 0.84),
            vec3(length, 0.22, 0.18),
            0x79402c,
        );
        for i in 0..4 {
            let p = vec3(
                DOCK_END + 0.22 + i as f32 * 2.1,
                DECK,
                DOCK_Z + side * (HALF_WIDTH + 0.09),
            );
            m.rod(p - Vec3::Y * 2., p + Vec3::Y * 0.48, 0.18, 0.14, 0x86462b);
            m.rod(p + Vec3::Y * 0.48, p + Vec3::Y * 0.5, 0.14, 0.13, 0xeab17b);
            for j in 0..3 {
                let a = p + Vec3::Y * (0.21 + j as f32 * 0.049);
                m.rod(a, a + Vec3::Y * 0.043, 0.164, 0.164, 0xe2b06a);
            }
        }
    }
}
