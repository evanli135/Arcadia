use crate::geometry::{Batch, rgb};
use crate::look::{LAMPS, Look};
use hill_game::walk::ground;
use macroquad::prelude::*;

pub fn material(map: Texture2D, look: &Look) -> Material {
    use crate::onkeion::light;
    let material = load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
 attribute vec3 position;
 attribute vec4 color0;
 attribute vec2 texcoord;
 uniform mat4 Model, Projection;
 uniform float seconds;
 uniform vec3 water[2];
 varying lowp vec3 pigment;
 varying highp vec3 surface;
 varying highp vec3 receiver;
 void main(){
    vec3 p=position;
    surface=position;

    pigment=color0.rgb/255.0;
    // Untextured geometry stores signed bend weight and phase in its UVs.
    float phase=texcoord.y;
    if(texcoord.x>0.0){
        float gust=sin(phase-seconds*1.65)+0.32*sin(phase*2.7-seconds*3.1);
        p.xz+=vec2(0.115,0.042)*gust*texcoord.x;
        p.y-=0.008*gust*gust*texcoord.x;
    }else if(texcoord.x<0.0){
        float shimmer=0.5+0.5*sin(phase+seconds*2.3);
        p.z+=0.16*sin(phase*0.4+seconds);
        pigment=mix(water[0],water[1],shimmer*shimmer);
    }
    receiver=p;
    gl_Position=Projection*Model*vec4(p,1.0);
 }"#,
            fragment: include_str!("paint.frag"),
        },
        MaterialParams {
            pipeline_params: miniquad::PipelineParams {
                depth_test: miniquad::Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
            textures: vec!["SunMap".into()],
            uniforms: vec![
                UniformDesc::new("seconds", UniformType::Float1),
                UniformDesc::new("sunProjection", UniformType::Float4),
                UniformDesc::new("water", UniformType::Float3).array(2),
                UniformDesc::new("tone", UniformType::Float3).array(6),
                UniformDesc::new("shadeFill", UniformType::Float3),
                UniformDesc::new("lampAt", UniformType::Float4).array(LAMPS),
                UniformDesc::new("lampColor", UniformType::Float3).array(LAMPS),
                UniformDesc::new("lampFade", UniformType::Float2).array(LAMPS),
                UniformDesc::new("lampCount", UniformType::Float1),
            ],
        },
    )
    .expect("meadow shader");
    material.set_texture("SunMap", map);
    material.set_uniform(
        "sunProjection",
        vec4(
            look.slope().x,
            look.slope().y,
            look.shadow_width,
            light::MAP_SIZE as f32,
        ),
    );
    material.set_uniform_array("water", &look.water);
    let tones = [look.lit, look.half, look.shade].map(|t| [t.scale, t.lift]);
    material.set_uniform_array("tone", tones.as_flattened());
    material.set_uniform("shadeFill", look.shade_fill);
    assert!(look.lamps.len() <= LAMPS, "too many lamps for the shader");
    let lamp = |i: usize| look.lamps.get(i).copied();
    let at: [Vec4; LAMPS] =
        std::array::from_fn(|i| lamp(i).map_or(Vec4::ZERO, |l| l.at.extend(l.near)));
    let color: [Vec3; LAMPS] =
        std::array::from_fn(|i| lamp(i).map_or(Vec3::ZERO, |l| l.color * l.strength));
    let fade: [Vec2; LAMPS] = std::array::from_fn(|i| {
        lamp(i).map_or(Vec2::ONE, |l| vec2(l.far, f32::from(u8::from(l.tight))))
    });
    material.set_uniform_array("lampAt", &at);
    material.set_uniform_array("lampColor", &color);
    material.set_uniform_array("lampFade", &fade);
    material.set_uniform("lampCount", look.lamps.len() as f32);
    material
}

pub fn pollen(time: f32, eye: Vec3, view: Vec3) -> Batch {
    let mut batch = Batch::default();
    let right = view.cross(Vec3::Y).normalize();
    let up = right.cross(view);
    for i in 0..740 {
        let seed = i as f32;
        let x = (seed * 13.754 + time * 0.29).rem_euclid(40.) - 20.;
        let z = (seed * 23.19).rem_euclid(44.) - 22. + 0.24 * (time + seed).sin();
        let y =
            ground(x, z) + 0.62 + 2.2 * (seed * 0.718).fract() + 0.32 * (seed + time * 0.82).sin();
        let p = vec3(x, y, z);
        let delta = p - eye;
        let d = delta.length();
        if !(1.0..16.).contains(&d) || delta.dot(view) < d * 0.45 {
            continue;
        }
        let pulse = (0.5 + 0.5 * (seed * 1.37 + time * 1.7).sin()).powi(3);
        let size = 0.022 * pulse * (d - 1.).min(1.) * ((16. - d) * 0.25).min(1.);
        let v = up * size;
        let u = right * size * 0.7;
        for sign in [-1., 1.] {
            batch.face(
                [p - u, p + u, p + sign * v],
                [rgb(0xffec86), rgb(0xffffde), rgb(0xffda57)],
            );
        }
    }
    batch
}
