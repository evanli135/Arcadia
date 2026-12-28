use crate::geometry::{Batch, rgb};
use hill_game::walk::ground;
use macroquad::prelude::*;

pub fn material(map: Texture2D) -> Material {
    use crate::onkeion::light;
    let material = load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
 attribute vec3 position;
 attribute vec4 color0;
 attribute vec2 texcoord;
 uniform mat4 Model, Projection;
 uniform float seconds;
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
        pigment=mix(vec3(0.22,0.74,0.76),vec3(1.0,0.97,0.71),shimmer*shimmer);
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
            ],
        },
    )
    .expect("meadow shader");
    material.set_texture("SunMap", map);
    material.set_uniform(
        "sunProjection",
        vec4(
            light::slope().x,
            light::slope().y,
            light::MAP_WIDTH,
            light::MAP_SIZE as f32,
        ),
    );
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
