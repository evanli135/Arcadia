mod breeze;
mod depth;
mod geometry;
mod glb;
mod json;
mod look;
mod onkeion;
mod region;
mod river;
mod scene;
mod wash;
use hill_engine::Clock;
use hill_game::ladon::STEP;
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
        draw_call_index_capacity: 120000,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let pantheon = std::env::args().any(|a| a == "--pantheon");
    let mut scene = match region() {
        Some(name) => region::build(&name).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(2);
        }),
        None => onkeion::build(pantheon),
    };
    let breeze = breeze::material(scene.shadows.clone(), &scene.look);
    let heavens = onkeion::heavens::material(&scene.look);
    // Regions fog their lights and add halos. Onkeion draws as it always has.
    let air = (!scene.home).then(|| (breeze::glow_material(&scene.look), breeze::shine_material()));
    let mut wash = wash::Wash::new();
    let mut river = hill_game::ladon::River::default();
    let mut rapids = river::Rapids::new();
    // Only Onkeion has the Ladon rapids.
    for _ in 0..if scene.home { 1100 } else { 0 } {
        river.step();
    }
    let mut p = Walker::at(scene.field.spawn());
    let mut last = p;
    let mut clock = Clock::default();
    let (mut yaw, mut pitch) = scene.facing;
    let mut captured = false;
    let preview = std::env::args().any(|a| a == "--preview");
    // `--measure` turns on the spot for a few seconds, prints frame times and
    // exits. `--draw-all` turns off culling, to compare.
    let measure = std::env::args().any(|a| a == "--measure");
    let draw_all = std::env::args().any(|a| a == "--draw-all");
    let mut frames: Vec<(f64, usize)> = vec![];
    let mut started = std::time::Instant::now();
    // Named views of Onkeion for its preview pictures.
    let view = |flag: &str| preview && scene.home && std::env::args().any(|a| a == flag);
    let cottage = view("--cottage");
    let skyline = view("--sky");
    let wheat = view("--wheat");
    let bank = view("--river");
    let death = view("--death");
    let crag = view("--crag");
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
            if scene.home {
                river.step();
            }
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
        let aspect = screen_width() / screen_height();
        let sight = geometry::Sight::new(eye, view, scene.look.fov, aspect, scene.detail);
        let sight = (!draw_all).then_some(&sight);
        let mut drawn = 0;
        heavens.set_uniform("seconds", time);
        gl_use_material(&heavens);
        scene.sky.draw();
        gl_use_default_material();
        set_camera(&depth::Layer(camera(eye), false));
        breeze.set_uniform("seconds", time);
        breeze.set_uniform("eye", eye);
        gl_use_material(&breeze);
        scene.mesh.draw();
        for mover in &mut scene.movers {
            // A preview shows everyone at rest, as they were placed.
            if !preview {
                mover.step(time, get_frame_time(), eye);
            }
            mover.draw(false);
        }
        drawn += scene.tiles.draw(sight);
        scene.backdrop.draw();
        gl_use_default_material();
        if let Some((glow, shine)) = &air {
            glow.set_uniform("seconds", time);
            glow.set_uniform("eye", eye);
            gl_use_material(glow);
            scene.glow.draw();
            drawn += scene.glow_tiles.draw(sight);
            gl_use_material(shine);
            region::air::halos(&scene.look.lamps, eye, view).draw();
            region::air::drift(&scene.motes, time, eye, view).draw();
            gl_use_default_material();
        } else {
            scene.glow.draw();
            for mover in &scene.movers {
                mover.draw(true);
            }
        }
        if scene.home {
            rapids.draw(&river);
            onkeion::offering(time).draw();
            breeze::pollen(time, eye, view).draw();
        }
        set_default_camera();
        wash.present();
        if scene.home {
            river::overlay(x, p.dead_ticks);
        }
        if preview {
            get_screen_data().export_png(&if crag {
                "crag.png".to_string()
            } else if death {
                "death.png".to_string()
            } else if bank {
                "river.png".to_string()
            } else if wheat {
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
        if measure {
            // Skip the first frames, which include loading.
            frames.push((started.elapsed().as_secs_f64() * 1000., drawn));
            started = std::time::Instant::now();
            yaw += 0.05;
            if frames.len() == 140 {
                let timed = &frames[14..];
                let n = timed.len() as f64;
                let mean = timed.iter().map(|f| f.0).sum::<f64>() / n;
                let worst = timed.iter().map(|f| f.0).fold(0., f64::max);
                let seen = timed.iter().map(|f| f.1).sum::<usize>() as f64 / n;
                let all = scene.tiles.triangles() + scene.glow_tiles.triangles();
                println!(
                    "{}: {mean:.1} ms a frame, {worst:.1} ms at worst, {seen:.0} of {all} tiled triangles drawn on average",
                    scene.name
                );
                break;
            }
        }
    }
}
