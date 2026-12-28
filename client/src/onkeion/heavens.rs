use super::*;
use crate::look::{Clouds, Look};

pub fn material(look: &Look) -> Material {
    let material = load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
 attribute vec3 position;
 attribute vec4 color0;
 uniform mat4 Model,Projection;
 varying highp vec3 ray;
 varying lowp vec3 base;
 void main(){
    ray=position;
    base=color0.rgb/255.0;
    gl_Position=Projection*Model*vec4(position,1.0);
 }"#,
            fragment: include_str!("sky.frag"),
        },
        MaterialParams {
            pipeline_params: miniquad::PipelineParams {
                depth_test: miniquad::Comparison::LessOrEqual,
                depth_write: true,
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("seconds", UniformType::Float1),
                UniformDesc::new("sun", UniformType::Float3),
                UniformDesc::new("zenith", UniformType::Float3),
                UniformDesc::new("night", UniformType::Float2),
                UniformDesc::new("cloud", UniformType::Float3).array(4),
                UniformDesc::new("cloudAmount", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .expect("sky shader");
    let sky = &look.sky;
    material.set_uniform("sun", look.sun_at.normalize());
    material.set_uniform("zenith", sky.zenith);
    material.set_uniform("night", vec2(sky.stars, f32::from(u8::from(sky.lyra))));
    let c = sky.clouds.unwrap_or(Clouds {
        low: Vec3::ZERO,
        high: Vec3::ZERO,
        edge: Vec3::ZERO,
        rim: Vec3::ZERO,
    });
    material.set_uniform_array("cloud", &[c.low, c.high, c.edge, c.rim]);
    material.set_uniform("cloudAmount", f32::from(u8::from(sky.clouds.is_some())));
    material
}

// A folded ridge. Each crest runs into a spur rather than a vertical strip.
fn ridge(m: &mut Batch, origin: Vec3, profile: &[(f32, f32)], depth: f32, dark: u32, light: u32) {
    let mut previous = None;
    for &(x, y) in profile {
        let crest = origin + vec3(x, y, 0.);
        let knee = origin
            + vec3(
                x * 1.06 - 2.5 + (x * 0.22).sin() * 2.,
                y * 0.62 - 6. + (x * 0.61).cos() * 1.6,
                depth * (0.55 + 0.21 * (x * 0.46).sin()),
            );
        let foot = origin + vec3(x * 1.17 - 4., -32., depth);
        if let Some((a, b, c)) = previous {
            for [u, v, w] in [
                [a, crest, b],
                [b, crest, knee],
                [b, knee, c],
                [c, knee, foot],
            ] {
                let normal = (v - u).cross(w - u).normalize_or_zero();
                let intensity = normal.dot(vec3(0.82, 0.44, 0.34)).abs();
                let pigment = mix(rgb(dark), rgb(light), intensity);
                let points = [u, v, w];
                m.face(
                    points,
                    points.map(|q| {
                        mix(
                            pigment,
                            rgb(0xea9fbd),
                            ((origin.y - q.y - 4.) / 17.).clamp(0., 1.),
                        )
                    }),
                );
            }
        }
        previous = Some((crest, knee, foot));
    }
}

pub fn olympus(m: &mut Batch) {
    let p = vec3(-26., 41., -112.);
    ridge(
        m,
        p - Z * 7.,
        &[
            (-48., -27.),
            (-34., -14.),
            (-29., -11.),
            (-24., -7.),
            (-21., -6.),
            (-16., -7.),
            (-11., -4.),
            (-5., -5.),
            (6., -4.),
            (11., -1.),
            (15., 2.),
            (18., -2.),
            (21., -4.),
            (26., -12.),
            (31., -10.),
            (46., -26.),
        ],
        8.,
        0xbc81ad,
        0xffcbad,
    );
    // Each precinct shares its footprint with a rock shelf.
    for (x, y, k) in [(-18., -5.8, 0.39), (12.8, -4.5, 0.43), (-2., 0.58, 0.83)] {
        let o = p + X * x + Y * y;
        let at = |x: f32, y: f32, z: f32| o + vec3(x, y, z) * k;
        m.block(at(0., -1.45, 0.), vec3(18., 2.35, 6.) * k, 0xb47892);
        for (i, w) in [16., 15., 14.].into_iter().enumerate() {
            m.block(
                at(0., -0.27 + i as f32 * 0.28, 0.),
                vec3(w, 0.3, 4.8 - i as f32 * 0.36) * k,
                0xffc995,
            );
        }
        m.block(at(0., 2.8, -0.5), vec3(11.9, 5., 1.3) * k, 0x95658d);
        for i in 0..8 {
            let x = (i as f32 - 3.5) * 1.72;
            m.rod(
                at(x, 0.4, 1.42),
                at(x, 5.2, 1.42),
                0.37 * k,
                0.28 * k,
                0xffebc0,
            );
            m.block(at(x, 5.05, 1.42), vec3(0.94, 0.36, 0.94) * k, 0xffd68a);
        }
        m.block(at(0., 5.56, 0.), vec3(14.4, 0.72, 4.2) * k, 0xffcf8d);
        m.block(at(0., 5.59, 0.), vec3(14.46, 0.29, 4.3) * k, 0xb87378);
        m.face(
            [
                at(-7.3, 5.87, 2.43),
                at(7.3, 5.87, 2.43),
                at(0., 8.12, 2.43),
            ],
            [rgb(0xcf8078), rgb(0xf1a875), rgb(0xffdb86)],
        );
        for side in [-1., 1.] {
            m.quad(
                at(0., 8.18, -2.4),
                at(0., 8.18, 2.4),
                at(side * 7.7, 5.9, 2.4),
                at(side * 7.7, 5.9, -2.4),
                rgb(0xffb766),
            );
            m.rod(
                at(0., 8.18, 2.4),
                at(side * 7.7, 5.9, 2.4),
                0.18 * k,
                0.18 * k,
                0xfff1b1,
            );
            for j in 0..3 {
                let a = at(side * (8.6 + j as f32 * 1.03), -2.7, -0.1);
                m.rod(
                    a,
                    a + Y * (5.8 - j as f32 * 0.93) * k,
                    0.83 * k,
                    0.,
                    0x78568c,
                );
            }
        }
        m.rod(
            at(0., 6.75, 2.45),
            at(0., 6.75, 2.56),
            0.55 * k,
            0.55 * k,
            0xffed92,
        );
    }
    ridge(
        m,
        p + Z * 3.1,
        &[
            (-39., -25.),
            (-28., -14.),
            (-24., -13.),
            (-22., -7.3),
            (-18., -7.1),
            (-14., -7.15),
            (-12., -5.),
            (-10., -4.),
            (-8.8, -1.34),
            (-6., -1.24),
            (-3., -1.45),
            (0., -1.28),
            (4.9, -1.33),
            (7., -3.6),
            (8.7, -5.65),
            (13., -5.82),
            (17., -5.87),
            (20., -9.),
            (22., -12.),
            (26., -13.),
            (39., -27.),
        ],
        7.,
        0x865b9f,
        0xf3ae94,
    );
    // A split cascade drops from the western saddle into the lower ridge.
    for (x, w) in [(-9.2, 0.34), (-10.1, 0.13)] {
        let lip = p + vec3(x, -2.35, 4.25);
        let foot = lip + vec3(1.2, -11., 4.7);
        let ice = rgb(0xffecc8);
        let spray = rgb(0xd2a6d4);
        m.face(
            [lip - X * w, lip + X * w, foot + X * w * 1.4],
            [ice, rgb(0xc2e2fa), spray],
        );
        m.face(
            [lip - X * w, foot - X * w, foot + X * w * 1.4],
            [ice, spray, spray],
        );
    }
    ridge(
        m,
        p + Z * 9.,
        &[
            (-36., -28.),
            (-24., -15.),
            (-21., -16.),
            (-15., -11.),
            (-11., -8.),
            (-8., -10.),
            (-5., -14.),
            (1., -10.),
            (6., -6.4),
            (9., -9.),
            (12., -12.),
            (18., -10.),
            (26., -18.),
            (38., -28.),
        ],
        6.,
        0x86609c,
        0xe391a4,
    );
}
