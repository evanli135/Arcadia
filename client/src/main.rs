mod breeze;
mod depth;
mod geometry;
mod glb;
mod json;
mod look;
mod onkeion;
mod region;
mod scene;
mod wash;
use hill_engine::{Clock, HZ};
use hill_game::walk::Walker;
use macroquad::prelude::*;
/// The name after `--region`, if the flag was given.
fn region() -> Option<String> {
    let mut args = std::env::args().skip_while(|a| a != "--region");
    args.next().map(|_| args.next().unwrap_or_default())
}
fn config() -> macroquad::conf::Conf {
    let place = region().and_then(|name| region::settings(&name).ok());
    let place = place.map_or("Onkeion".into(), |s| s.title);
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: format!("Blue Hill • {place}"),
            window_width: 1280,
            window_height: 800,
            high_dpi: true,
            sample_count: 1,
            ..Default::default()
        },
        draw_call_vertex_capacity: 60000,
        draw_call_index_capacity: 60000,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let pantheon = std::env::args().any(|a| a == "--pantheon");
    let scene = match region() {
        Some(name) => region::build(&name).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2);
        }),
        None => onkeion::build(pantheon),
    };
    let breeze = breeze::material(scene.shadows.clone(), &scene.look);
    let heavens = onkeion::heavens::material(&scene.look);
    let mut wash = wash::Wash::new();
    let mut p = Walker::at(scene.field.spawn());
    let mut last = p;
    let mut clock = Clock::default();
    let (mut yaw, mut pitch) = scene.facing;
    let mut captured = false;
    let preview = std::env::args().any(|a| a == "--preview");
    let cottage = preview && std::env::args().any(|a| a == "--cottage");
    let skyline = preview && std::env::args().any(|a| a == "--sky");
    let wheat = preview && std::env::args().any(|a| a == "--wheat");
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
        for _ in 0..clock.advance(dt as f64) * 2 {
            last = p;
            p.step(
                &scene.field,
                dir.x,
                dir.z,
                is_key_down(KeyCode::LeftShift),
                0.5 / HZ as f32,
            );
        }
        let t = clock.fraction();
        let x = last.x + (p.x - last.x) * t;
        let z = last.z + (p.z - last.z) * t;
        let stride = last.distance + (p.distance - last.distance) * t;
        let (x, z) = if wheat {
            (5.6, 7.1)
        } else if cottage {
            (-0.25, 3.4)
        } else {
            (x, z)
        };
        let eye = vec3(
            x,
            scene.field.ground(x, z) + 1.62 + 0.025 * (stride * 4.).sin(),
            z,
        );
        let view = forward * pitch.cos() + Vec3::Y * pitch.sin();
        wash.resize();
        let camera = |pos| Camera3D {
            render_target: Some(wash.target.clone()),
            position: pos,
            up: Vec3::Y,
            target: pos + view,
            fovy: scene.look.fov,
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
        clear_background(Color::from_hex(scene.look.clear));

        let time = if preview { 0. } else { get_time() as f32 };
        heavens.set_uniform("seconds", time);
        gl_use_material(&heavens);
        scene.sky.draw();
        gl_use_default_material();
        set_camera(&depth::Layer(camera(eye), false));
        breeze.set_uniform("seconds", time);
        gl_use_material(&breeze);
        scene.mesh.draw();
        scene.backdrop.draw();
        gl_use_default_material();
        scene.glow.draw();
        if scene.home {
            onkeion::offering(time).draw();
            breeze::pollen(time, eye, view).draw();
        }
        set_default_camera();
        wash.present();
        if preview {
            get_screen_data().export_png(&if wheat {
                "wheat.png".to_string()
            } else if skyline {
                "sky.png".to_string()
            } else if cottage {
                "cottage.png".to_string()
            } else {
                format!("{}.png", scene.name)
            });
            break;
        }
        if !captured {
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
