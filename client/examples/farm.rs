use hill_engine::{Clock, HZ};
use hill_game::{Farm, GROWTH, MARKET, PLOTS};
use macroquad::prelude::*;

fn block(x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: u32) {
    draw_cube(vec3(x, y, z), vec3(w, h, d), None, Color::from_hex(c));
}

#[macroquad::main("Blue Hill")]
async fn main() {
    let mut farm = Farm::default();
    let mut clock = Clock::default();
    let mut pos = vec2(0., 2.);
    let mut action = false;
    loop {
        let axis = |a, b| is_key_down(a) as i32 as f32 - is_key_down(b) as i32 as f32;
        let dir =
            vec2(axis(KeyCode::D, KeyCode::A), axis(KeyCode::S, KeyCode::W)).normalize_or_zero();
        action |= is_key_pressed(KeyCode::E);
        let cell = |p: Vec2| (p.x.round() as i32, p.y.round() as i32);
        for _ in 0..clock.advance(get_frame_time() as f64) {
            pos = (pos + dir * 3. / HZ as f32).clamp(vec2(-4., -1.), vec2(4., 3.));
            if std::mem::take(&mut action) {
                farm.interact(cell(pos));
            }
            farm.tick();
        }
        clear_background(Color::from_hex(0xbde4ed));
        let width = screen_width();
        let height = screen_height().max(1.);
        let scale = 10f32.max(14. * height / width.max(1.));
        set_camera(&Camera3D {
            position: vec3(0., 10., 9.),
            target: vec3(0., 0., 0.),
            projection: Projection::Orthographics,
            fovy: scale,
            ..Default::default()
        });
        block(0., -0.38, 0., 11., 0.6, 9., 0x926044);
        block(0., -0.08, 0., 11., 0.16, 9., 0x98c879);
        for x in [-4.7, -3.5, -2., 1.8, 4.6] {
            block(x, 0.5, -3., 0.28, 1., 0.28, 0x734730);
            for (y, r, c) in [(1.3, 0.9, 0x30765c), (1.95, 0.65, 0x489869)] {
                draw_sphere(vec3(x, y, -3.), r, None, Color::from_hex(c));
            }
        }
        block(0., 0.7, -3., 2.3, 1.4, 1.7, 0xffdba0);
        block(0., 0.52, -2.12, 0.65, 1.04, 0.1, 0x704538);
        for i in 0..5 {
            let t = i as f32;
            block(0., 1.5 + t * 0.19, -3., 2.8 - t * 0.5, 0.2, 2.1, 0xbd5546);
        }
        let (mx, mz) = (MARKET.0 as f32, MARKET.1 as f32);
        block(mx, 0.02, mz, 1., 0.04, 1., 0xffcb55);
        block(mx, 0.36, mz - 1.55, 1.6, 0.72, 0.65, 0x925437);
        for i in -2..=2 {
            block(
                mx + i as f32 * 0.38,
                1.6,
                mz - 1.55,
                0.38,
                0.19,
                1.,
                if i % 2 == 0 { 0xffcd63 } else { 0xfff2ce },
            );
        }
        for dx in [-0.7, 0.7] {
            block(mx + dx, 1., mz - 1.7, 0.08, 1., 0.08, 0x734730);
        }
        for ((x, z), age) in PLOTS.into_iter().zip(farm.plots) {
            let (x, z) = (x as f32, z as f32);
            block(x, 0.03, z, 0.95, 0.06, 0.95, 0x945739);
            if let Some(age) = age {
                let r = 0.08 + 0.18 * age as f32 / GROWTH as f32;
                draw_sphere(
                    vec3(x, 0.13, z),
                    r,
                    None,
                    if age == GROWTH { WHITE } else { LIME },
                );
                block(x, 0.16 + r, z, 0.13, 0.2, 0.13, 0x408043);
            }
        }
        let (x, z) = cell(pos);
        draw_cube_wires(vec3(x as f32, 0.09, z as f32), vec3(1., 0.02, 1.), WHITE);
        block(pos.x, 0.35, pos.y, 0.45, 0.6, 0.38, 0x405699);
        draw_sphere(
            vec3(pos.x, 0.83, pos.y),
            0.29,
            None,
            Color::from_hex(0xffcca4),
        );
        block(pos.x, 1., pos.y, 0.85, 0.09, 0.75, 0xffbb49);
        block(pos.x, 1.12, pos.y, 0.48, 0.2, 0.48, 0xed913a);
        set_default_camera();
        draw_rectangle(0., 0., width, 48., Color::from_hex(0x203f40));
        draw_text(
            format!(
                "BLUE HILL     {} turnips     {} gold",
                farm.turnips, farm.coins
            ),
            18.,
            31.,
            25.,
            WHITE,
        );
        draw_rectangle(0., height - 48., width, 48., Color::from_hex(0x203f40));
        draw_text(
            format!("WASD  Move     E  /  {}", farm.prompt(cell(pos))),
            18.,
            height - 17.,
            23.,
            WHITE,
        );
        next_frame().await;
    }
}
