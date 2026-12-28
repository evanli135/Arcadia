mod breeze;
mod depth;
mod geometry;
mod glb;
mod onkeion;
mod river;
mod wash;
use hill_engine::Clock;
use hill_game::ladon::STEP;
use hill_game::walk::{Walker, footing};
use macroquad::prelude::*;
fn config() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "Blue Hill • Onkeion".into(),
            window_width: 1280,
            window_height: 800,
            high_dpi: true,
            sample_count: 1,
            ..Default::default()
        },
        draw_call_vertex_capacity: 60000,
        draw_call_index_capacity: 120000,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let pantheon = std::env::args().any(|a| a == "--pantheon");
    let scene = onkeion::build(pantheon);
    let breeze = breeze::material(scene.shadows);
    let heavens = onkeion::heavens::material();
    heavens.set_uniform("sun", onkeion::light::SUN.normalize());
    let mut wash = wash::Wash::new();
    let mut river = hill_game::ladon::River::default();
    let mut rapids = river::Rapids::new();
    for _ in 0..1100 {
        river.step();
    }
    let mut p = Walker::default();
    let mut last = p;
    let mut clock = Clock::default();
    let (mut yaw, mut pitch) = (-0.18f32, -0.045f32);
    let mut captured = false;
    let preview = std::env::args().any(|a| a == "--preview");
    let cottage = preview && std::env::args().any(|a| a == "--cottage");
    let skyline = preview && std::env::args().any(|a| a == "--sky");
    let wheat = preview && std::env::args().any(|a| a == "--wheat");
    let bank = preview && std::env::args().any(|a| a == "--river");
    let death = preview && std::env::args().any(|a| a == "--death");
    let crag = preview && std::env::args().any(|a| a == "--crag");
    if crag {
        p.x = 1.;
        p.z = -19.;
        last = p;
        yaw = 0.03;
        pitch = 0.31;
    }
    if death {
        p.x = -17.2;
        p.z = 0.;
        for _ in 0..65 {
            p.step(&scene.field, -1., 0., true, STEP);
        }
        assert!(p.dead_ticks > 0);
        last = p;
    }
    if bank || death {
        yaw = -1.57;
        pitch = -0.17;
    }
    if bank {
        yaw = -2.26;
        pitch = -0.26;
    }
    if wheat {
        yaw = -0.115;
        pitch = 0.085;
    }
    if skyline {
        pitch = 0.31;
    }
    if cottage {
        yaw = -0.99;
        pitch = 0.015;
    }
    loop {
        if is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Escape) {
            captured = !is_key_pressed(KeyCode::Escape);
            set_cursor_grab(captured);
            show_mouse(!captured);
        } else if captured {
            let d = mouse_delta_position();
            yaw -= d.x * screen_width() * 0.0012;
            pitch += d.y * screen_height() * 0.0012;
        }
        let axis = |a, b| i32::from(is_key_down(a)) as f32 - i32::from(is_key_down(b)) as f32;
        let dt = get_frame_time().min(0.05);
        yaw += axis(KeyCode::Right, KeyCode::Left) * dt * 1.8;
        pitch = (pitch + axis(KeyCode::Up, KeyCode::Down) * dt * 1.5).clamp(-1.48, 1.48);
        let forward = vec3(yaw.sin(), 0., -yaw.cos());
        let dir = (forward * axis(KeyCode::W, KeyCode::S)
            + forward.cross(Vec3::Y) * axis(KeyCode::D, KeyCode::A))
        .normalize_or_zero();
        for _ in 0..clock.advance_physics(dt as f64) {
            river.step();
            last = p;
            p.step(
                &scene.field,
                dir.x,
                dir.z,
                is_key_down(KeyCode::LeftShift),
                STEP,
            );
            if last.dead_ticks > 0 && p.dead_ticks == 0 {
                last = p;
                yaw = -0.18;
                pitch = -0.045;
                break;
            }
        }
        let t = clock.fraction();
        let x = last.x + (p.x - last.x) * t;
        let z = last.z + (p.z - last.z) * t;
        let stride = last.distance + (p.distance - last.distance) * t;
        let (x, z) = if bank {
            (-15.8, 1.8)
        } else if wheat {
            (5.6, 7.1)
        } else if cottage {
            (-0.25, 3.4)
        } else {
            (x, z)
        };
        let eye = vec3(x, footing(x, z) + 1.62 + 0.025 * (stride * 4.).sin(), z);
        let view = forward * pitch.cos() + Vec3::Y * pitch.sin();
        wash.resize();
        let camera = |pos| Camera3D {
            render_target: Some(wash.target.clone()),
            position: pos,
            up: Vec3::Y,
            target: pos + view,
            fovy: 1.14,
            z_near: 0.05,
            z_far: 220.,
            ..Default::default()
        };
        set_camera(&depth::Layer(
            Camera3D {
                z_near: 35.,
                ..camera(Vec3::ZERO)
            },
            true,
        ));
        clear_background(Color::from_hex(0xffc298));

        let time = if preview { 0. } else { get_time() as f32 };
        heavens.set_uniform("seconds", time);
        gl_use_material(&heavens);
        scene.sky.draw();
        gl_use_default_material();
        set_camera(&depth::Layer(camera(eye), false));
        breeze.set_uniform("seconds", time);
        gl_use_material(&breeze);
        scene.mesh.draw();
        gl_use_default_material();
        scene.glow.draw();
        rapids.draw(&river);
        onkeion::offering(time).draw();
        breeze::pollen(time, eye, view).draw();
        set_default_camera();
        wash.present();
        river::overlay(x, p.dead_ticks);
        if preview {
            get_screen_data().export_png(if crag {
                "crag.png"
            } else if death {
                "death.png"
            } else if bank {
                "river.png"
            } else if wheat {
                "wheat.png"
            } else if skyline {
                "sky.png"
            } else if cottage {
                "cottage.png"
            } else {
                "onkeion.png"
            });
            break;
        }
        if !captured && p.dead_ticks == 0 {
            draw_rectangle(
                18.,
                screen_height() - 55.,
                461.,
                37.,
                Color::new(0.1, 0.08, 0.12, 0.72),
            );
            draw_text(
                "Click to look   /   WASD walk   /   Shift run   /   Esc release",
                30.,
                screen_height() - 31.,
                17.,
                WHITE,
            );
        }
        next_frame().await;
    }
}
