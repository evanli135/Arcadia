use super::*;
pub fn house(m: &mut Batch, f: &mut Field, x: f32, z: f32) {
    let p = base(x, z);
    f.add(x, z, 5.6, 4.5);
    m.block(p + Y * 1.05, vec3(5.6, 3.6, 4.5), 0xffe4b2);
    m.block(p - Y * 0.12, vec3(5.7, 1., 4.6), 0xb29379);
    for side in [-1., 1.] {
        let e = p + X * side * 3.25 + Y * 2.8;
        let top = p + Y * 4.1;
        let d = Z * 2.65;
        m.quad(e - d, e + d, top + d, top - d, rgb(0xd75c36));
        for i in 0..27 {
            let off = Z * (i as f32 * 0.2 - 2.6);
            m.rod(
                e + off,
                top + off,
                0.066,
                0.066,
                if i % 3 == 0 { 0xff9254 } else { 0xed743e },
            );
        }
        let a = p + Z * side * 2.25 + Y * 2.84;
        m.tri(a - X * 2.85, a + X * 2.85, a + Y * 1.26, rgb(0xffda98));
        let w = p + X * side * 1.72 + Z * 2.27 + Y * 1.58;
        m.block(w, vec3(0.85, 1.02, 0.09), 0x543843);
        m.block(w, vec3(0.68, 0.85, 0.12), 0xffbd59);
        for j in [-1., 1.] {
            m.block(w + j * X * 0.59, vec3(0.33, 1., 0.14), 0x358485);
        }
        m.block(w, vec3(0.07, 1., 0.15), 0x543843);
        m.block(w - Y * 0.52, vec3(1.1, 0.1, 0.33), 0xb47c4b);
    }
    let door = p + Z * 2.32;
    m.block(door + Y, vec3(1.37, 2.55, 0.18), 0x704332);
    m.block(door + Y * 0.94, vec3(1.1, 2.38, 0.2), 0x31777c);
    for i in 0..3 {
        m.block(
            door + Z * (0.3 + i as f32 * 0.3),
            vec3(1.8, 0.55 - i as f32 * 0.16, 0.35),
            0xe8c69e,
        );
    }
    for side in [-1., 1.] {
        let a = door + X * side * 1.22 + Z * 1.1;
        m.rod(a - Y * 0.6, a + Y * 2.43, 0.08, 0.07, 0x925132);
        f.add(a.x, a.z, 0.16, 0.16);
    }
    for i in -5..=5 {
        let a = door + X * i as f32 * 0.26 + Y * 2.63;
        let b = a + Z * 1.4 - Y * 0.25;
        m.quad(
            a,
            a + X * 0.26,
            b + X * 0.26,
            b,
            rgb(if i % 2 == 0 { 0xffdb91 } else { 0xd65334 }),
        );
    }
}
pub fn shrine(m: &mut Batch, f: &mut Field) {
    let p = base(-3., -15.);
    f.add(p.x, p.z, 7., 5.);
    for i in 0..3 {
        let t = i as f32;
        m.block(
            p + Y * (t * 0.21 - 0.25),
            vec3(7. - t * 0.5, 0.86, 5. - t * 0.5),
            0xffdeb1,
        );
    }
    for i in 0..4 {
        for j in [-1., 1.] {
            let a = p + X * (i as f32 * 1.65 - 2.475) + Z * j * 1.45;
            m.rod(a, a + Y * 4.3, 0.28, 0.21, 0xffefcc);
            for h in [0.76, 3.88] {
                m.rod(a + Y * h, a + Y * (h + 0.095), 0.32, 0.32, 0x25569b);
                m.rod(
                    a + Y * (h + 0.095),
                    a + Y * (h + 0.155),
                    0.325,
                    0.325,
                    0xffc146,
                );
            }
            m.block(a + Y * 4.18, vec3(0.7, 0.28, 0.7), 0xffe0af);
        }
    }
    m.block(p + Y * 4.57, vec3(6.4, 0.52, 4.35), 0xffdfac);
    m.block(p + Y * 4.56, vec3(6.45, 0.39, 4.4), 0x174787);
    for s in [-1., 1.] {
        let a = p + Y * 4.83 + Z * s * 2.17;
        m.tri(a - X * 3.2, a + X * 3.2, a + Y * 1.16, rgb(0x23559b));
        let b = p + Y * 4.8 + X * s * 3.55;
        let c = p + Y * 6.1;
        m.quad(
            b - Z * 2.4,
            b + Z * 2.4,
            c + Z * 2.4,
            c - Z * 2.4,
            rgb(0xe66b3a),
        );
    }
    // A repeating gold meander on the lapis frieze.
    let key = [(0, 4), (0, 0), (5, 0), (5, 3), (2, 3), (2, 2), (3, 2)];
    for i in 0..13 {
        let start = p + X * (i as f32 * 0.48 - 3.12) + Y * 4.43 + Z * 2.211;
        let point = |(x, y): (i32, i32)| start + X * (x as f32 * 0.08) + Y * (y as f32 * 0.066);
        for pair in key.windows(2) {
            let a = point(pair[0]);
            let b = point(pair[1]);
            let along = (b - a).normalize() * 0.025;
            let across = along.cross(Z);
            m.quad(
                a - along - across,
                a - along + across,
                b + along + across,
                b + along - across,
                rgb(0xffdc64),
            );
        }
    }
    let disc = p + Y * 5.22 + Z * 2.21;
    m.rod(disc, disc + Z * 0.08, 0.31, 0.31, 0xffbd20);
    for i in 0..12 {
        let t = i as f32 * std::f32::consts::TAU / 12.;
        let d = X * t.cos() + Y * t.sin();
        m.tri(
            disc + d * 0.32,
            disc + d * 0.49,
            disc + d * 0.36 + d.cross(Z) * 0.07,
            rgb(0xffbd30),
        );
    }
}

// Demeter's offering floats between the central columns.
pub fn offering(time: f32) -> Batch {
    let mut m = Batch::default();
    let p = base(-3., -13.25) + Y * (1.65 + 0.12 * (time * 1.6).sin());
    let right = dir(time * 0.45);
    m.rod(p, p + Y * 1.56, 0.032, 0.018, 0xffcc38);
    for i in 0..5 {
        for sign in [-1., 1.] {
            let a = p + Y * (0.32 + i as f32 * 0.21);
            let b = a + Y * 0.39 + right * sign * (0.34 - 0.03 * i as f32);
            let mid = (a + b) * 0.5;
            for axis in [right, Y.cross(right)] {
                for s in [-1., 1.] {
                    m.face(
                        [a, mid + axis * s * 0.117, b],
                        [rgb(0xffac12), rgb(0xffed54), rgb(0xfffee0)],
                    );
                }
            }
        }
    }
    for i in 0..36 {
        let a = i as f32 * 2.4;
        let t = (i as f32 * 0.618 + time * 0.12).fract();
        let center = p + dir(a + t) * (0.8 + a.sin() * 0.54) + Y * (3.3 * t - 0.5);
        let size = (t * std::f32::consts::PI).sin() * (0.06 + 0.04 * (time * 2. + a).sin());
        for v in [X, Z] {
            m.face(
                [
                    center - v * size * 0.5,
                    center + v * size * 0.5,
                    center + Y * size,
                ],
                [rgb(0xfff798); 3],
            );
            m.face(
                [
                    center - v * size * 0.5,
                    center + v * size * 0.5,
                    center - Y * size,
                ],
                [rgb(0xfff798); 3],
            );
        }
    }
    m
}
