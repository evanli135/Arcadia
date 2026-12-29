mod bot;
mod breeze;
mod depth;
mod geometry;
mod glb;
mod json;
mod look;
mod onkeion;
mod play;
mod region;
mod river;
mod scene;
mod sound;
mod wash;
use hill_engine::Clock;
use hill_game::atlas;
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
/// Where progress is kept, in the folder the game is run from.
const SAVE: &str = "arcadia.save";

/// A place and what is needed to draw it.
struct Stage {
    scene: scene::Scene,
    breeze: Material,
    heavens: Material,
    /// Regions fog their lights and add halos. Onkeion draws as it always has.
    air: Option<(Material, Material)>,
    /// The roads out: the side each leaves by, where it leads and where it starts.
    exits: Vec<(atlas::Side, &'static str, (f32, f32))>,
}
impl Stage {
    /// Builds a region by name, or Onkeion for `None`.
    fn load(region: Option<&str>, pantheon: bool) -> Self {
        let mut scene = match region {
            Some(name) => region::build(name).unwrap_or_else(|e| {
                eprintln!("{e}");
                std::process::exit(2);
            }),
            None => onkeion::build(pantheon),
        };
        let exits: Vec<_> = atlas::roads(&scene.name)
            .into_iter()
            .map(|(side, to)| (side, to, atlas::exit(&scene.field, side)))
            .collect();
        for &(_, _, (x, z)) in &exits {
            waystone(&mut scene.glow, vec3(x, scene.field.ground(x, z), z));
        }
        Self {
            breeze: breeze::material(scene.shadows.clone(), &scene.look),
            heavens: onkeion::heavens::material(&scene.look),
            air: (!scene.home)
                .then(|| (breeze::glow_material(&scene.look), breeze::shine_material())),
            scene,
            exits,
        }
    }
}

/// A herm marks where a road leaves: a square pillar with a gilded head, as
/// stood at crossroads and boundaries all over Arcadia, where Hermes was born.
fn waystone(batch: &mut geometry::Batch, foot: Vec3) {
    batch.block(foot + vec3(0., 0.1, 0.), vec3(0.5, 0.2, 0.5), 0x8a86b8);
    batch.block(foot + vec3(0., 0.85, 0.), vec3(0.3, 1.3, 0.3), 0xd8d0e8);
    batch.block(foot + vec3(0., 1.66, 0.), vec3(0.26, 0.32, 0.26), 0xffc83d);
    batch.block(foot + vec3(0., 1.87, 0.), vec3(0.34, 0.1, 0.34), 0xfff2a0);
}

#[macroquad::main(config)]
async fn main() {
    let pantheon = std::env::args().any(|a| a == "--pantheon");
    let Stage {
        mut scene,
        mut breeze,
        mut heavens,
        mut air,
        mut exits,
    } = Stage::load(region().as_deref(), pantheon);
    let mut play = play::Play::default();
    // Progress is kept beside the game unless this is a picture, a
    // measurement or a fresh start with `--new`.
    let keeps =
        !std::env::args().any(|a| ["--preview", "--measure", "--new"].contains(&a.as_str()));
    let mut kept = String::new();
    let mut had_save = false;
    if keeps {
        let read = std::fs::read_to_string(SAVE).ok();
        if let Some(tale) = read.as_deref().and_then(hill_game::tale::Tale::load) {
            play.tale = tale;
            had_save = true;
            play.known_over = play.tale.at_peace();
            kept = play.tale.save();
        }
    }
    let mut ticks = 0u32;
    let sounds = sound::Sounds::start().await;
    let mut ear = sound::Ear::default();
    let mut was_stung = false;
    play.enter(&mut scene);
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
    // The game opens on its title, over the place itself. `--new` skips it.
    // `--playtest` hands the controls to a bot, which plays to the ending as
    // fast as the machine allows and says how it went.
    let mut bot = std::env::args()
        .any(|a| a == "--playtest")
        .then(bot::Bot::default);
    let keeps = keeps && bot.is_none();
    let mut title = keeps;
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
        // E does whatever the story offers here. Failing that, at the edge
        // of a place, it takes the road to the next.
        if title {
            yaw += get_frame_time() * 0.04;
            if is_key_pressed(KeyCode::N) && had_save {
                play.tale = hill_game::tale::Tale::default();
                play.known_over = false;
                play.enter(&mut scene);
                had_save = false;
            }
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
                title = false;
                (yaw, pitch) = scene.facing;
                clock = Clock::default();
            }
        }
        let alive = p.dead_ticks == 0 && !preview && !title;
        let deed = alive.then(|| play.offer(&p)).flatten();
        let cmd = match &mut bot {
            Some(bot) if alive => bot.think(&play, &scene, &exits, &p),
            _ => bot::Cmd::default(),
        };
        if let Some(bot) = &bot {
            if play.tale.at_peace() {
                println!(
                    "PLAYTEST reached the ending in {:.0} s of play, falling {} times",
                    bot.ticks as f32 / 60.,
                    bot.falls
                );
                break;
            }
            if bot.ticks > 60 * 60 * 60 {
                println!("PLAYTEST stuck in {}: {}", scene.name, play.tale.goal());
                std::process::exit(1);
            }
        }
        if let Some((deed, _)) = deed
            .as_ref()
            .filter(|_| is_key_pressed(KeyCode::E) || cmd.act)
        {
            play.tale.act(*deed);
        }
        if alive && is_key_pressed(KeyCode::Space) {
            p.jump();
        }
        if let Some(fx) = ear.hear(play.tale.heard()) {
            sounds.play(fx);
        }
        let stung = play.health.stung();
        if stung && !was_stung {
            sounds.play(sound::Fx::Hurt);
        }
        was_stung = stung;
        if let Some(facing) = cmd.strike {
            play.strike(&p, facing);
        }
        if alive && is_key_pressed(KeyCode::F) {
            sounds.play(sound::Fx::Swing);
            play.strike(&p, (yaw.sin(), -yaw.cos()));
        }
        let road = (alive && deed.is_none())
            .then(|| atlas::road_at(&exits, &p))
            .flatten()
            .filter(|r| !play.barred(&scene, r.0));
        if let Some((side, to)) =
            road.filter(|r| is_key_pressed(KeyCode::E) || cmd.travel == Some(r.0))
        {
            // Building a place takes a few seconds, so say where we are going.
            clear_background(Color::from_hex(0x1e1230));
            let words = format!("On the road to {}", atlas::title(to));
            let wide = measure_text(&words, None, 34, 1.).width;
            draw_text(
                &words,
                (screen_width() - wide) * 0.5,
                screen_height() * 0.5,
                34.,
                WHITE,
            );
            next_frame().await;
            Stage {
                scene,
                breeze,
                heavens,
                air,
                exits,
            } = Stage::load((to != atlas::HOME).then_some(to), pantheon);
            play.enter(&mut scene);
            // Arrive by the road that leads back, facing into the place.
            let back = side.opposite();
            let arrive = exits.iter().find(|e| e.0 == back).map(|e| e.2);
            p = Walker::at(arrive.unwrap_or(scene.field.spawn()));
            last = p;
            (yaw, pitch) = (
                match side {
                    atlas::Side::North => 0.,
                    atlas::Side::East => std::f32::consts::FRAC_PI_2,
                    atlas::Side::South => std::f32::consts::PI,
                    atlas::Side::West => -std::f32::consts::FRAC_PI_2,
                },
                0.,
            );
            clock = Clock::default();
            continue;
        }
        let dt = get_frame_time().min(0.05);
        yaw += axis(KeyCode::Right, KeyCode::Left) * dt * 1.8;
        pitch = (pitch + axis(KeyCode::Up, KeyCode::Down) * dt * 1.5).clamp(-1.48, 1.48);
        let forward = vec3(yaw.sin(), 0., -yaw.cos());
        let dir = (forward * axis(KeyCode::W, KeyCode::S)
            + forward.cross(Vec3::Y) * axis(KeyCode::D, KeyCode::A))
        .normalize_or_zero();
        let mut fallen = false;
        let mut dir = dir;
        let steps = if title {
            0
        } else {
            clock.advance_physics(dt as f64)
        };
        // The bot plays thirty ticks a frame and steers afresh on each.
        let steps = if bot.is_some() { 30 } else { steps };
        for step in 0..steps {
            if let Some(bot) = bot.as_mut().filter(|_| step > 0) {
                let cmd = bot.think(&play, &scene, &exits, &p);
                dir = vec3(cmd.dir.0, 0., cmd.dir.1);
            } else if bot.is_some() {
                dir = vec3(cmd.dir.0, 0., cmd.dir.1);
            }
            if scene.home {
                river.step();
            }
            last = p;
            if play.tick(&mut scene, &mut p) {
                fallen = true;
                break;
            }
            ticks += 1;
            // Write progress down every two seconds, if there is any.
            if keeps && ticks.is_multiple_of(120) {
                let now = play.tale.save();
                if now != kept && std::fs::write(SAVE, &now).is_ok() {
                    kept = now;
                }
            }
            p.step(
                &scene.field,
                dir.x,
                dir.z,
                is_key_down(KeyCode::LeftShift) || bot.is_some(),
                STEP,
            );
            if last.dead_ticks > 0 && p.dead_ticks == 0 {
                last = p;
                yaw = -0.18;
                pitch = -0.045;
                break;
            }
        }
        if let (true, Some(bot)) = (fallen, &mut bot) {
            bot.falls += 1;
            println!("[{:>5.0} s] fell in {}", bot.ticks as f32 / 60., scene.name);
        }
        if fallen {
            // Worn down by a monster: the player wakes at Demeter's temple.
            clear_background(Color::from_hex(0x1e1230));
            let words = "You fall. Someone carries you home.";
            let wide = measure_text(words, None, 34, 1.).width;
            draw_text(
                words,
                (screen_width() - wide) * 0.5,
                screen_height() * 0.5,
                34.,
                WHITE,
            );
            next_frame().await;
            if !scene.home {
                Stage {
                    scene,
                    breeze,
                    heavens,
                    air,
                    exits,
                } = Stage::load(None, pantheon);
                play.enter(&mut scene);
            }
            p = Walker::at(play::Play::wake_at(&scene.field));
            last = p;
            (yaw, pitch) = (0., 0.);
            clock = Clock::default();
            continue;
        }
        // The bot does not need the picture.
        if bot.is_some() {
            next_frame().await;
            continue;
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
            scene.field.ground(x, z)
                + 1.62
                + 0.025 * (stride * 4.).sin()
                + last.lift
                + (p.lift - last.lift) * t,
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
        play.draw(false);
        drawn += scene.tiles.draw(sight);
        scene.backdrop.draw();
        gl_use_default_material();
        if let Some((glow, shine)) = &air {
            glow.set_uniform("seconds", time);
            glow.set_uniform("eye", eye);
            gl_use_material(glow);
            scene.glow.draw();
            drawn += scene.glow_tiles.draw(sight);
            play.draw(true);
            gl_use_material(shine);
            region::air::halos(&scene.look.lamps, eye, view).draw();
            region::air::drift(&scene.motes, time, eye, view).draw();
            gl_use_default_material();
            play.draw_beast(&scene);
        } else {
            scene.glow.draw();
            for mover in &scene.movers {
                mover.draw(true);
            }
            play.draw(true);
            play.draw_beast(&scene);
        }
        if scene.home {
            rapids.draw(&river);
            onkeion::offering(time).draw();
            breeze::pollen(time, eye, view).draw();
        }
        if !preview && !title {
            play.draw_hand(eye, yaw, pitch);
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
        if title {
            play::title_card(had_save, play.tale.at_peace());
            next_frame().await;
            continue;
        }
        if !preview {
            play.overlay();
        }
        let words = match (deed, road) {
            (Some((_, words)), _) => Some(format!("E   {words}")),
            (_, Some((side, to))) => Some(format!(
                "E   Take the road {} to {}",
                side.name(),
                atlas::title(to)
            )),
            _ => None,
        };
        if let Some(words) = words {
            let wide = measure_text(&words, None, 22, 1.).width;
            let (x, y) = ((screen_width() - wide) * 0.5, screen_height() * 0.72);
            draw_rectangle(
                x - 14.,
                y - 25.,
                wide + 28.,
                37.,
                Color::new(0.08, 0.06, 0.1, 0.88),
            );
            draw_text(&words, x, y, 22., WHITE);
        }
        if !captured && p.dead_ticks == 0 {
            draw_rectangle(
                18.,
                screen_height() - 55.,
                800.,
                37.,
                Color::new(0.08, 0.06, 0.1, 0.88),
            );
            draw_text(
                "Click to look   /   WASD walk   /   Shift run   /   Space jump   /   E act   /   F strike   /   Esc release",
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
