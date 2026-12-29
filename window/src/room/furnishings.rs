//! Coordinates are cell centres, in metres. Openings come from the routine's
//! floor. Beds, seats, shower and stove deliberately include walkable stations.
use super::*;
use rustcity::MorningRecord;

pub(super) fn assemble(m: &mut Model) {
    shell(m);
    bath(m);
    kitchen(m);
    sleeping(m);
    dining(m);
    sitting(m);
    entrance(m);
    plant(m, 1., 0., 3., 0.92);
    plant(m, 11., 0., 3., 0.75);
    plant(m, 8., 0.56, 8., 0.54);
}

fn shell(m: &mut Model) {
    // A dark cross-section separates the timber floor from the sea-coloured ground.
    m.block(INK, [6., -0.36, 4.5], [12.58, 0.58, 9.58]);
    m.block(OAK, [6., -0.17, 4.5], [12.56, 0.10, 9.56]);
    for i in 0..25 {
        let z = 0.18 + i as f32 * 0.36;
        let cut = 3. + ((i * 3) % 7) as f32;
        let pine = [0xe4b47d, 0xdba674, 0xe5af73, 0xeabe88];
        m.block(pine[i % 4], [cut / 2., -0.04, z], [cut - 0.012, 0.08, 0.35]);
        m.block(
            pine[(i + 1) % 4],
            [cut / 2. + 6., -0.04, z],
            [12. - cut - 0.012, 0.08, 0.35],
        );
    }
    wall(m, [6., 0.], [12.50, 0.36], 2.66, SAGE);
    wall(m, [0., 4.5], [0.36, 9.0], 2.64, SEA);
    wall(m, [12., 4.5], [0.36, 9.0], 0.70, SEA);
    for x in [2.22, 10.28] {
        wall(m, [x, 9.], [4.94, 0.36], 0.33, SEA);
    }
    for (z, row) in MorningRecord::walkable().iter().enumerate().take(4).skip(1) {
        for (x, open) in row.iter().enumerate().take(12).skip(1) {
            if *open {
                continue;
            }
            let height = if z == 3 { 0.84 } else { 1.62 };
            let depth = if z == 3 && x != 4 && x != 7 { 0.25 } else { 1. };
            let width = if depth < 1. || z == 3 { 1. } else { 0.34 };
            wall(
                m,
                [x as f32, z as f32],
                [width, depth],
                height,
                if x < 7 { SAGE } else { SEA },
            );
        }
    }
    for x in [2., 5.5, 9.5] {
        window(m, x);
    }
    // Sill and moulding pick out the open front of the cutaway.
    m.block(LINEN, [6., 0.10, 0.21], [11.68, 0.20, 0.08]);
    m.block(LINEN, [0.21, 0.10, 4.5], [0.08, 0.20, 8.7]);
    m.block(LINEN, [11.79, 0.10, 4.5], [0.08, 0.20, 8.7]);
}

fn wall(m: &mut Model, [x, z]: [f32; 2], [w, d]: [f32; 2], h: f32, paint: u32) {
    m.block(paint, [x, h / 2., z], [w, h, d]);
    m.block(TRIM, [x, h + 0.035, z], [w + 0.04, 0.07, d + 0.04]);
}

fn window(m: &mut Model, x: f32) {
    m.block(TRIM, [x, 1.72, 0.205], [1.97, 1.42, 0.13]);
    m.block(SKY, [x, 1.72, 0.28], [1.78, 1.25, 0.04]);
    m.block(MILK, [x, 1.72, 0.34], [0.065, 1.28, 0.07]);
    m.block(MILK, [x, 1.80, 0.34], [1.82, 0.06, 0.07]);
    m.block(LINEN, [x, 1.02, 0.34], [2.06, 0.10, 0.31]);
    for edge in [-0.94, 0.94] {
        m.block(LINEN, [x + edge, 1.72, 0.33], [0.09, 1.36, 0.08]);
    }
}

fn bath(m: &mut Model) {
    for i in 0..7 {
        for j in 0..5 {
            let c = if (i + j) % 2 == 1 { 0xa8c9be } else { 0xcfdfcb };
            m.block(
                c,
                [0.49 + i as f32 * 0.51, 0.018, 0.50 + j as f32 * 0.49],
                [0.50, 0.035, 0.48],
            );
        }
    }
    m.block(MILK, [2., 0.08, 1.], [1.32, 0.13, 1.21]);
    m.block(SAGE, [2., 0.15, 1.], [1.17, 0.025, 1.09]);
    m.disc(TRIM, [2., 0.175, 1.26], [0.15, 0.015, 0.15]);
    m.disc(BRASS, [1.42, 1.22, 0.48], [0.08, 2.26, 0.08]);
    m.block(BRASS, [1.71, 2.32, 0.48], [0.66, 0.07, 0.07]);
    m.block(BRASS, [2., 2.32, 0.67], [0.08, 0.07, 0.45]);
    m.disc(TRIM, [2., 2.22, 0.88], [0.39, 0.13, 0.39]);
    m.block(MILK, [0.45, 0.76, 1.98], [0.58, 0.86, 0.86]);
    m.ball(SEA, [0.49, 1.19, 1.98], [0.40, 0.06, 0.59]);
    m.block(OAK, [3.73, 1.18, 1.85], [0.19, 0.08, 1.1]);
    m.block(RED, [3.68, 0.92, 1.75], [0.16, 0.65, 0.63]);
    m.block(LINEN, [3.58, 0.74, 1.75], [0.04, 0.10, 0.63]);
}

fn kitchen(m: &mut Model) {
    for i in 0..5 {
        let x = 7.91 + 0.861 * i as f32;
        m.block(SEA, [x, 0.45, 0.51], [0.842, 0.9, 0.63]);
        m.block(BRASS, [x, 0.72, 0.852], [0.36, 0.052, 0.056]);
    }
    m.block(MILK, [9.63, 0.94, 0.51], [4.46, 0.11, 0.72]);
    m.block(INK, [10., 1.01, 0.52], [1.04, 0.055, 0.64]);
    m.block(TRIM, [10., 0.44, 0.86], [0.90, 0.68, 0.07]);
    m.block(INK, [10., 0.40, 0.91], [0.73, 0.40, 0.03]);
    m.block(LINEN, [10., 0.73, 0.93], [0.76, 0.043, 0.06]);
    m.disc(SAGE, [10.24, 1.05, 0.53], [0.32, 0.02, 0.32]);
    m.disc(RED, [9.76, 1.16, 0.53], [0.35, 0.255, 0.35]);
    m.disc(TRIM, [9.76, 1.299, 0.53], [0.39, 0.05, 0.39]);
    m.ball(INK, [9.76, 1.35, 0.53], [0.12, 0.11, 0.12]);
    m.block(TRIM, [8.39, 1., 0.51], [0.7, 0.07, 0.44]);
    m.disc(BRASS, [8.10, 1.15, 0.30], [0.055, 0.34, 0.055]);
    m.block(BRASS, [8.19, 1.30, 0.3], [0.23, 0.05, 0.05]);
    m.block(OAK, [11.48, 1.06, 1.93], [0.64, 2.12, 1.24]);
    m.block(SEA, [11.12, 1.47, 1.93], [0.10, 1.19, 1.14]);
    m.block(SEA, [11.12, 0.44, 1.93], [0.10, 0.77, 1.14]);
    m.block(BRASS, [11.04, 1.41, 2.33], [0.078, 0.63, 0.08]);
    for (i, c) in [LINEN, RED, HONEY].into_iter().enumerate() {
        m.disc(c, [10.86 + i as f32 * 0.29, 1.2, 0.53], [0.24, 0.40, 0.24]);
    }
}

fn sleeping(m: &mut Model) {
    for (z, cloth, edge) in [(6., SEA, SAGE), (7., RED, SALMON)] {
        m.block(TRIM, [1.27, 0.18, z], [2.08, 0.22, 0.93]);
        m.block(OAK, [1.27, 0.33, z], [2.15, 0.16, 0.98]);
        m.block(LINEN, [1.27, 0.49, z], [2.04, 0.21, 0.96]);
        m.ball(MILK, [0.61, 0.65, z], [0.64, 0.23, 0.82]);
        m.block(cloth, [1.64, 0.63, z], [1.37, 0.18, 0.97]);
        for dx in [1.08, 2.02, 2.19] {
            m.block(edge, [dx, 0.73, z], [0.086, 0.025, 0.97]);
        }
    }
    // Two bed bays end against the solid wardrobe cells (3,5) and (3,6).
    m.block(WALNUT, [3., 0.61, 5.5], [0.84, 1.21, 1.90]);
    for i in 0..2 {
        let z = 5.04 + 0.92 * i as f32;
        m.block(OAK, [3.44, 0.62, z], [0.06, 1.06, 0.87]);
        m.disc(BRASS, [3.5, 0.62, z], [0.08, 0.18, 0.08]);
    }
    m.block(HONEY, [3., 1.26, 5.5], [0.93, 0.11, 1.97]);
    plant(m, 3., 1.33, 5., 0.46);
    m.block(OAK, [0.78, 0.34, 4.83], [0.93, 0.69, 0.77]);
    lamp(m, 0.8, 0.7, 4.8);
    for z in [5.75, 7.24] {
        m.block(WALNUT, [0.22, 1.70, z], [0.09, 1.07, 1.14]);
        m.block(LINEN, [0.29, 1.70, z], [0.06, 0.94, 1.02]);
        m.block(SEA, [0.34, 1.60, z], [0.04, 0.44, 0.82]);
        m.part(
            Disc,
            MUSTARD,
            [0.37, 1.9, z + 0.16],
            [0.32, 0.04, 0.32],
            Quat::from_rotation_z(1.57),
        );
    }
}

fn dining(m: &mut Model) {
    m.block(RED, [6., 0.024, 5.47], [4.05, 0.04, 3.09]);
    for z in [4.12, 4.27, 6.67, 6.82] {
        m.block(HONEY, [6., 0.05, z], [4.05, 0.016, 0.056]);
    }
    for i in 0..14 {
        let x = 4.17 + i as f32 * 0.28;
        for z in [3.87, 7.06] {
            m.block(LINEN, [x, 0.025, z], [0.085, 0.018, 0.14]);
        }
    }
    for x in [5.61, 6.39] {
        for z in [4.72, 6.27] {
            m.block(WALNUT, [x, 0.48, z], [0.11, 0.85, 0.11]);
        }
    }
    m.block(OAK, [6., 0.94, 5.5], [1.08, 0.15, 2.03]);
    m.block(HONEY, [6., 1.04, 5.5], [1.10, 0.065, 2.07]);
    m.block(LINEN, [6., 1.083, 5.5], [0.46, 0.025, 2.08]);
    for x in [5., 7.] {
        let side = x - 6.;
        m.block(TRIM, [x, 0.31, 5.], [0.50, 0.50, 0.50]);
        m.block(SEA, [x, 0.55, 5.], [0.73, 0.14, 0.74]);
        m.block(SEA, [x + 0.33 * side, 0.89, 5.], [0.09, 0.63, 0.72]);
        m.disc(MILK, [6. + side * 0.32, 1.10, 5.], [0.33, 0.05, 0.33]);
        m.disc(SEA, [6. + side * 0.29, 1.175, 5.4], [0.18, 0.20, 0.18]);
    }
    m.disc(SALMON, [6., 1.23, 6.02], [0.32, 0.28, 0.32]);
    for dx in [-0.13, 0., 0.12] {
        m.disc(SEA, [6. + dx, 1.50, 6.], [0.04, 0.48, 0.04]);
        m.ball(MUSTARD, [6. + dx, 1.74 - dx.abs(), 6.], [0.2, 0.22, 0.2]);
    }
}

fn sitting(m: &mut Model) {
    m.block(SEA, [9., 0.32, 5.5], [1., 0.52, 2.19]);
    m.block(SEA, [8.58, 0.77, 5.5], [0.26, 0.78, 2.15]);
    for z in [5.02, 5.98] {
        m.block(SAGE, [9.1, 0.62, z], [0.79, 0.24, 0.91]);
        m.block(SAGE, [8.76, 0.92, z], [0.25, 0.67, 0.91]);
    }
    for z in [4.47, 6.53] {
        m.block(SEA, [9., 0.60, z], [1., 0.73, 0.16]);
    }
    m.part(
        Block,
        MUSTARD,
        [8.98, 0.98, 5.96],
        [0.31, 0.52, 0.57],
        Quat::from_rotation_z(0.25),
    );
    m.block(WALNUT, [11.48, 0.37, 5.48], [0.53, 0.74, 2.44]);
    m.block(HONEY, [11.48, 0.79, 5.48], [0.59, 0.11, 2.51]);
    m.block(TRIM, [11.57, 1.3, 5.4], [0.12, 0.88, 1.47]);
    m.block(INK, [11.49, 1.32, 5.4], [0.06, 0.68, 1.32]);
    m.disc(SAGE, [10.37, 0.024, 5.48], [1.53, 0.048, 2.39]);
    lamp(m, 11.36, 0., 7.55);
}

fn entrance(m: &mut Model) {
    for x in [3.5, 8.5] {
        m.block(SEA, [x, 0.26, 8.], [1.97, 0.52, 0.79]);
        m.block(OAK, [x, 0.55, 8.], [2., 0.075, 0.88]);
        for i in 0..3 {
            m.block(
                TRIM,
                [x + (i as f32 - 1.) * 0.61, 0.29, 8.41],
                [0.53, 0.32, 0.05],
            );
        }
    }
    for i in 0..3 {
        m.block(
            [RED, TRIM, HONEY][i],
            [3.8, 0.63 + i as f32 * 0.08, 8.],
            [0.60, 0.07, 0.4],
        );
    }
    m.block(OAK, [6.25, 0.042, 9.], [3.06, 0.088, 0.40]);
    for x in [4.69, 7.81] {
        m.block(TRIM, [x, 0.49, 9.], [0.20, 0.99, 0.4]);
        m.block(HONEY, [x, 1., 9.], [0.24, 0.08, 0.44]);
    }
    m.block(SEA, [6.25, 0.023, 8.27], [2.18, 0.04, 0.92]);
    for x in [5.38, 5.50, 7., 7.12] {
        m.block(LINEN, [x, 0.05, 8.27], [0.05, 0.02, 0.9]);
    }
}

fn lamp(m: &mut Model, x: f32, y: f32, z: f32) {
    m.disc(TRIM, [x, y + 0.04, z], [0.43, 0.08, 0.43]);
    m.disc(BRASS, [x, y + 0.49, z], [0.068, 0.96, 0.068]);
    m.disc(LIGHT, [x, y + 0.92, z], [0.57, 0.42, 0.57]);
    m.disc(MUSTARD, [x, y + 1.14, z], [0.58, 0.04, 0.58]);
}

fn plant(m: &mut Model, x: f32, y: f32, z: f32, s: f32) {
    m.disc(RED, [x, y + 0.29 * s, z], [0.71 * s, 0.57 * s, 0.71 * s]);
    m.disc(SALMON, [x, y + 0.57 * s, z], [0.82 * s, 0.14 * s, 0.82 * s]);
    for i in 0..6 {
        let a = i as f32 * 1.047;
        let p = [x + 0.29 * s * a.cos(), y + 0.93 * s, z + 0.29 * s * a.sin()];
        let rot = Quat::from_rotation_y(-a) * Quat::from_rotation_z(-0.62);
        m.part(
            Ball,
            if i % 2 == 0 { 0x45856a } else { 0x61924c },
            p,
            [0.27 * s, 0.96 * s, 0.48 * s],
            rot,
        );
    }
    m.ball(
        0x789c58,
        [x, y + 1.22 * s, z],
        [0.34 * s, 1.06 * s, 0.34 * s],
    );
}
