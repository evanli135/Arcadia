use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
uniform mat4 Model, Projection;
varying highp vec2 uv;
void main(){
    uv=texcoord;
    gl_Position=Projection*Model*vec4(position,1.0);
}"#;

pub struct Wash {
    pub target: RenderTarget,
    material: Material,
}
// Keep full framebuffer detail on Retina. At modest resolutions the linear
// resolve averages a 2x2 grid per output pixel for fine grass and roof tiles.
fn canvas_size(output: Vec2) -> Vec2 {
    if output.x * output.y <= 2_100_000. && output.max_element() <= 2048. {
        output * 2.
    } else {
        output
    }
}
fn output_size() -> Vec2 {
    Vec2::from(miniquad::window::screen_size()).max(Vec2::ONE)
}
impl Wash {
    fn canvas() -> RenderTarget {
        let size = canvas_size(output_size());
        let target = render_target_ex(
            size.x as u32,
            size.y as u32,
            RenderTargetParams {
                depth: true,
                sample_count: 1,
            },
        );
        target.texture.set_filter(FilterMode::Linear);
        target
    }
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: include_str!("wash.frag"),
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("pixel", UniformType::Float2)],
                ..Default::default()
            },
        )
        .expect("watercolor shader");
        Self {
            target: Self::canvas(),
            material,
        }
    }
    pub fn resize(&mut self) {
        if self.target.texture.size() != canvas_size(output_size()) {
            self.target = Self::canvas();
        }
    }
    pub fn present(&self) {
        self.material
            .set_uniform("pixel", Vec2::ONE / output_size());
        gl_use_material(&self.material);
        draw_texture_ex(
            &self.target.texture,
            0.,
            0.,
            WHITE,
            DrawTextureParams {
                flip_y: true,
                dest_size: Some(vec2(screen_width(), screen_height())),
                ..Default::default()
            },
        );
        gl_use_default_material();
    }
}

#[test]
fn respects_physical_resolution() {
    assert_eq!(canvas_size(vec2(1280., 800.)), vec2(2560., 1600.));
    assert_eq!(canvas_size(vec2(2560., 1600.)), vec2(2560., 1600.));
    assert_eq!(canvas_size(vec2(3840., 2160.)), vec2(3840., 2160.));
}
