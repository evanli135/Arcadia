use crate::geometry::{Batch, rgb};
use hill_game::ladon::{self, BANK, FAR, LEVEL, River, SIDE};
use macroquad::prelude::*;

pub struct Rapids {
    water: Mesh,
    wood: Batch,
    shader: Material,
}
impl Rapids {
    pub fn new() -> Self {
        let mut water = Mesh {
            vertices: vec![],
            indices: vec![],
            texture: None,
        };
        // The grid fits the 120,000 index budget and uses 16-bit vertex indices.
        const W: u16 = 73;
        for j in 0..=256u16 {
            for i in 0..W {
                let p = vec3(BANK - i as f32 * 0.5, LEVEL, j as f32 * 0.5 - 64.);
                water.vertices.push(Vertex::new2(p, Vec2::ZERO, WHITE));
                if i > 0 && j > 0 {
                    let n = j * W + i;
                    water
                        .indices
                        .extend([n - W - 1, n - W, n, n, n - 1, n - W - 1]);
                }
            }
        }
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
        for v in &mut self.water.vertices {
            let p = &mut v.position;
            p.y = ladon::height(p.x, p.z, t);
        }
        self.shader.set_uniform("clock", t);
        gl_use_material(&self.shader);
        draw_mesh(&self.water);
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
        center("Deadly current   /   Stay on shore", 74., 18, WHITE);
    }
}
