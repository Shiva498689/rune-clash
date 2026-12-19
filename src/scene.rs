use super::*;
#[derive(Resource)]
pub struct Art {
    meshes: Vec<Handle<Mesh>>,
    mat: Vec<Handle<StandardMaterial>>,
    sounds: Vec<Handle<AudioSource>>,
}
#[derive(Component)]
pub struct Part(usize);
#[derive(Component)]
pub struct View;
const STEEL: usize = 1;
const GOLD: usize = 2;
const DARK: usize = 0;
const ICE: usize = 4;
const FIRE: usize = 5;
const BONE: usize = 3;
fn tone(kind: usize) -> AudioSource {
    let len = if kind == 4 { 88200 } else { 8500 };
    let mut raw = Vec::new();
    raw.extend(b"RIFF");
    raw.extend((36u32 + len * 2).to_le_bytes());
    raw.extend(b"WAVEfmt ");
    raw.extend(16u32.to_le_bytes());
    raw.extend([1, 0, 1, 0]);
    raw.extend(22050u32.to_le_bytes());
    raw.extend(44100u32.to_le_bytes());
    raw.extend([2, 0, 16, 0]);
    raw.extend(b"data");
    raw.extend((len * 2).to_le_bytes());
    for n in 0..len {
        let t = n as f32 / 22050.;
        let noise = (n.wrapping_mul(14532317) >> 16) as f32 / 32768. - 1.;
        let v = match kind {
            1 => ((640. * t - 930. * t * t).sin() + noise * 0.63) * (-16. * t).exp(),
            2 => ((4900. * t).sin() + 0.5 * (7350. * t).sin()) * (-12. * t).exp() * 0.5,
            3 => {
                ((1650. * t).sin() + (2475. * t).sin() + (3300. * t).sin()) * (-6. * t).exp() * 0.32
            }
            _ => {
                let freq = [55., 82.41, 65.41, 49.][t as usize];
                let phase = t.fract();
                ((phase * freq * 6.2831855).sin() + (phase * freq * 9.42).sin() * 0.42)
                    * (-3. * phase).exp()
                    * 0.15
            }
        };
        raw.extend(((v * 16000.) as i16).to_le_bytes())
    }
    AudioSource { bytes: raw.into() }
}
pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let colors: [u32; 24] = [
        0x1b2537, 0x516885, 0xeab55f, 0xe5e2ce, 0x67fff2, 0xff6548, 0x186d82, 0x9b3345, 0x192038,
        0x344262, 0x413955, 0xc49b92, 0xffe6ad, 0x11152a, 0x293750, 0xb1ccff, 0x507ba1, 0x65263b,
        0x444272, 0x87e3ff, 0xeba8ff, 0x253046, 0x131829, 0xff9b4a,
    ];
    let mat = colors
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            mats.add(StandardMaterial {
                base_color: Color::srgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8),
                unlit: matches!(i, 4 | 5 | 8..=23),
                metallic: if i < 4 { 0.24 } else { 0. },
                perceptual_roughness: 0.56,
                ..default()
            })
        })
        .collect();
    let mut backdrop = Mesh::from(Cuboid::default());
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        backdrop.attribute(Mesh::ATTRIBUTE_POSITION)
    {
        let shades: Vec<[f32; 4]> = positions
            .iter()
            .map(|p| {
                if p[1] > 0. {
                    [0.025, 0.04, 0.13, 1.]
                } else {
                    [2.1, 1.35, 1.1, 1.]
                }
            })
            .collect();
        backdrop.insert_attribute(Mesh::ATTRIBUTE_COLOR, shades);
    }
    let art = Art {
        meshes: vec![
            meshes.add(Cuboid::default()),
            meshes.add(Sphere::new(0.5)),
            meshes.add(Cone::default()),
            meshes.add(Cylinder::default()),
            meshes.add(Torus::new(0.47, 0.5)),
            meshes.add(backdrop),
        ],
        mat,
        sounds: (0..5).map(|i| audio.add(tone(i))).collect(),
    };
    c.spawn((
        Camera3d::default(),
        bevy::core_pipeline::tonemapping::Tonemapping::None,
        bevy::core_pipeline::tonemapping::DebandDither::Disabled,
        Transform::from_xyz(0., 2., 7.).looking_at(Vec3::Y, Vec3::Y),
        View,
        Msaa::Off,
    ));
    for (xyz, brightness, color) in [
        (Vec3::new(3., 7., 4.), 6900., Color::srgb(1., 0.83, 0.68)),
        (Vec3::new(-3., 4., -4.), 12500., Color::srgb(0.42, 0.76, 1.)),
    ] {
        if cfg!(feature = "gl") && xyz.z < 0. {
            continue;
        }
        c.spawn((
            DirectionalLight {
                illuminance: brightness,
                color,
                ..default()
            },
            Transform::from_translation(xyz).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
    for x in [-3.6, 3.6] {
        c.spawn((
            PointLight {
                color: Color::srgb(1., 0.41, 0.13),
                intensity: 14000.,
                range: 5.,
                ..default()
            },
            Transform::from_xyz(x, 1.45, -1.9),
        ));
    }
    for i in 0..620 {
        c.spawn((
            Part(i),
            Mesh3d(art.meshes[0].clone()),
            MeshMaterial3d(art.mat[0].clone()),
            Visibility::Hidden,
        ));
    }
    c.insert_resource(art);
}
#[derive(Clone)]
struct Shape(usize, usize, Transform);
#[derive(Default)]
struct Painter(Vec<Shape>);
fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
impl Painter {
    fn add(&mut self, shape: usize, col: usize, p: Vec3, s: Vec3, q: Quat) {
        self.0.push(Shape(
            shape,
            col,
            Transform {
                translation: p,
                rotation: q,
                scale: s,
            },
        ))
    }
    fn block(&mut self, col: usize, p: Vec3, s: Vec3) {
        self.add(0, col, p, s, Quat::IDENTITY)
    }
    fn ball(&mut self, col: usize, p: Vec3, s: Vec3) {
        self.add(1, col, p, s, Quat::IDENTITY)
    }
    fn rod(&mut self, col: usize, a: Vec3, b: Vec3, r: f32) {
        let d = b - a;
        self.add(
            0,
            col,
            a + d * 0.5,
            v(r, d.length() + 0.025, r),
            Quat::from_rotation_arc(Vec3::Y, d.normalize_or_zero()),
        )
    }
    fn weapon(&mut self, w: usize, hand: Vec3, angle: f32, dir: f32, lit: usize) {
        let axis = v(dir * angle.sin(), angle.cos(), 0.);
        let side = v(dir * angle.cos(), -angle.sin(), 0.);
        let p = |x: f32, y: f32| hand + axis * y + side * x;
        let length = [0.85, 0.63, 0.88, 1.29, 1.02, 0.12, 1.1, 1.1][w];
        if w == 5 {
            self.ball(GOLD, hand, Vec3::splat(0.35));
            return;
        }
        self.rod(
            GOLD,
            p(0., -if w == 3 || w == 7 { 0.87 } else { 0.32 }),
            p(0., length),
            0.07,
        );
        self.rod(DARK, p(0., -0.16), p(0., 0.16), 0.09);
        match w {
            0 => {
                self.rod(STEEL, p(-0.15, 0.69), p(0.28, 0.7), 0.23);
                self.rod(BONE, p(0.21, 0.50), p(0.28, 0.95), 0.17);
                self.rod(lit, p(0.31, 0.44), p(0.37, 0.99), 0.044);
                self.rod(GOLD, p(0., 0.57), p(0., 0.9), 0.105)
            }
            2 => {
                self.rod(STEEL, p(-0.34, 0.8), p(0.34, 0.8), 0.4);
                for x in [-0.3, 0.3] {
                    self.rod(GOLD, p(x, 0.58), p(x, 1.02), 0.12)
                }
            }
            6 => {
                self.rod(BONE, p(0., 1.1), p(0.48, 1.04), 0.13);
                self.rod(lit, p(0.48, 1.04), p(0.91, 0.77), 0.08)
            }
            7 => {
                for k in [-1., 1.] {
                    self.rod(lit, p(0., k * 0.4), p(0.25, k * 1.), 0.07)
                }
                self.rod(BONE, p(0.25, 1.), p(0.25, -1.), 0.018)
            }
            _ => {
                let base = if w == 3 { 0.97 } else { 0.18 };
                self.rod(GOLD, p(-0.16, base), p(0.16, base), 0.06);
                self.rod(BONE, p(0., base), p(0., length), 0.12);
                self.rod(lit, p(0.06, base), p(0.06, length + 0.1), 0.035)
            }
        }
    }
    fn knight(&mut self, g: &Game, i: usize) {
        let d = &g.d;
        let f = &d.f[i];
        let title = g.page == Title;
        let dir = if title { -1. } else { f.dir };
        let t = g.clock;
        let a = f.action;
        let w = if title {
            g.s.weapon
        } else {
            f.weapon(d.away(i))
        };
        let lit = if i == 0 {
            ICE
        } else if g.s.contrast {
            12
        } else {
            FIRE
        };
        let cloth = if i == 0 { 6 } else { 7 };
        let swing = if matches!(a,0..=3|6..=8|12|14|16|17) {
            let x = f.frame as f32 / (f.startup(&g.book, w) + 2) as f32;
            if x < 1. {
                x.powi(4) * 1.55 - x * 0.55
            } else {
                (1. - (x - 1.) * 0.74).max(0.)
            }
        } else if d.cine > 30 && d.actor == i {
            (t * 10.).sin()
        } else {
            0.
        };
        let step = if f.walking != 0. {
            (t * 15.).sin() * 0.24
        } else {
            0.
        };
        let down = if f.hp <= 0 {
            0.74
        } else if a == 5 {
            0.39
        } else if a == 4 || a == 11 {
            0.14
        } else {
            0.
        };
        let root = v(
            if title { 1.15 } else { f.x },
            if title { 0. } else { f.y },
            0.,
        );
        let lean = if f.stun > 0 {
            -0.23
        } else {
            0.08 + swing * 0.23
        };
        let at = |x: f32, y: f32, z: f32| root + v(x * dir, y, z);
        let chest = at(lean, 1.37 - down + (t * 3. + i as f32).sin() * 0.024, 0.);
        self.ball(22, v(root.x, 0.008, 0.), v(1.6, 0.022, 0.7));
        let hip = at(0., 0.91 - down, 0.);
        for k in [-1., 1.] {
            let foot = if k > 0. && a == 2 {
                at(0.43 + swing, 0.42 + swing * 0.45, 0.2)
            } else {
                at(k * (0.33 + step), 0.105 + (step * k).max(0.), k * 0.18)
            };
            let knee = (foot + hip) * 0.5 + v(0.1 * dir, 0., k * 0.055);
            self.rod(DARK, hip, knee, 0.27);
            self.rod(STEEL, knee, foot, 0.22);
            self.ball(GOLD, knee, Vec3::splat(0.24));
            self.block(DARK, foot + v(0.05 * dir, 0., 0.), v(0.38, 0.2, 0.26));
        }
        for k in -2..=2 {
            let z = k as f32 * 0.094;
            self.rod(
                if k == 2 { GOLD } else { cloth },
                chest + v(-0.15 * dir, 0.12, z),
                at(-0.65 - 0.12 * (t * 3. + z).sin(), 0.23 + z.abs(), z * 1.8),
                0.12,
            )
        }
        self.rod(DARK, hip, chest, 0.46);
        self.ball(STEEL, chest, v(0.65, 0.58, 0.68));
        for j in 0..3 {
            let y = -0.14 - j as f32 * 0.085;
            self.ball(
                if j == 0 { GOLD } else { STEEL },
                chest + v(0., y, 0.),
                v(0.56 - 0.03 * j as f32, 0.13, 0.58),
            );
        }
        self.block(GOLD, hip + Vec3::Y * 0.08, v(0.54, 0.11, 0.55));
        let head = chest + v(0.055 * dir, 0.51, 0.);
        self.ball(DARK, head, v(0.47, 0.54, 0.45));
        self.ball(STEEL, head + Vec3::Y * 0.12, v(0.54, 0.41, 0.51));
        self.block(lit, head + v(0.11 * dir, 0.01, 0.145), v(0.33, 0.045, 0.15));
        self.rod(
            GOLD,
            head + v(0.23 * dir, -0.14, 0.09),
            head + v(0.23 * dir, 0.2, 0.09),
            0.065,
        );
        self.ball(cloth, head - Vec3::Y * 0.245, v(0.62, 0.2, 0.61));
        for k in [-1., 1.] {
            let horn = head + v(-0.09 * dir, 0.17, k * 0.17);
            let end = horn + v(-0.19 * dir, 0.1, k * 0.15);
            self.rod(GOLD, horn, end, 0.1);
            self.rod(BONE, end, end + v(0.03 * dir, 0.25, k * 0.09), 0.06);
            let shoulder = chest + v(0., 0.09, k * 0.32);
            let hand = if a == 4 {
                at(0.49, 1.48, k * 0.19)
            } else if k < 0. {
                at(0.52 + 0.25 * swing, 1.22 - down, k * 0.27)
            } else {
                at(0.3 + swing * 0.65, 1.06 - down + 0.24 * swing, k * 0.4)
            };
            let elbow = (shoulder + hand) * 0.5 + v(-dir * 0.19, -0.16, k * 0.09);
            self.rod(DARK, shoulder, elbow, 0.21);
            self.rod(STEEL, elbow, hand, 0.2);
            self.ball(GOLD, shoulder, v(0.44, 0.38, 0.4));
            self.ball(STEEL, shoulder + Vec3::Y * 0.06, v(0.43, 0.33, 0.41));
            self.ball(DARK, hand, Vec3::splat(0.24));
            self.ball(lit, shoulder + v(0., 0.05, k * 0.2), Vec3::splat(0.09));
            if k > 0. || w == 1 {
                self.weapon(
                    w,
                    hand,
                    if title {
                        0.75
                    } else if a == 4 {
                        0.1
                    } else {
                        0.45 + swing * 1.25
                    },
                    dir,
                    lit,
                )
            } else if w == 3 {
                self.ball(GOLD, hand, v(0.24, 0.89, 0.7))
            }
        }
        if g.boxes && d.training && a < IDLE {
            self.rod(FIRE, chest, at(g.book.weapons[w].1, 1.35, 0.1), 0.04)
        }
    }
}
pub fn draw(
    g: Res<Game>,
    art: Res<Art>,
    mut query: Query<(
        &Part,
        &mut Transform,
        &mut Mesh3d,
        &mut MeshMaterial3d<StandardMaterial>,
        &mut Visibility,
    )>,
) {
    let mut p = Painter::default();
    let d = &g.d;
    let t = g.clock;
    let arena = if g.page == Title { 0 } else { g.arena };
    let glow = [ICE, 19, 23, 20][arena];
    let sky = [10, 16, 17, 18][arena];
    p.add(5, sky, v(0., 6., -27.), v(100., 23., 1.), Quat::IDENTITY);
    p.block(sky, v(0., 22., -28.), v(100., 12., 1.));
    p.ball(
        if arena == 2 { 23 } else { 12 },
        v(6.6, 5.7, -19.),
        v(8., 8., 0.5),
    );
    for i in 0..32 {
        let x = i as f32;
        let h = 4. + (x * 17.).sin() * 3.;
        p.block(
            15,
            v((x * 8.71) % 34. - 17., h + 3., -15.),
            Vec3::splat(0.045),
        );
        p.add(
            2,
            if i % 2 == 0 { 9 } else { 8 },
            v(x * 1.7 - 25., 0., -13. + (i % 2) as f32 * 3.),
            v(10., h + 4., 9.),
            Quat::IDENTITY,
        )
    }
    for i in -6..=6 {
        let x = i as f32 * 2.4;
        let h = 2.7 + 1.25 * (i as f32 * 2.6).cos();
        p.block(8, v(x, h * 0.5, -5.), v(0.86, h, 0.84));
        p.block(13, v(x, h, -5.), v(1.13, 0.22, 1.1));
        p.block(9, v(x, 0.3, -5.), v(1.28, 0.6, 1.2));
        p.block(glow, v(x, h * 0.57, -4.56), v(0.042, h * 0.55, 0.02));
        if i % 2 == 0 {
            p.ball(glow, v(x, h + 0.22, -5.), Vec3::splat(0.14))
        }
    }
    for x in [-8.4, -3.6, 3.6, 8.4] {
        let z = -2.4;
        p.add(3, 13, v(x, 0.5, z), v(0.33, 1., 0.33), Quat::IDENTITY);
        for (y, r, c) in [
            (0.12, 0.61, 14),
            (0.28, 0.41, GOLD),
            (0.9, 0.42, GOLD),
            (1., 0.68, 13),
            (1.1, 0.72, GOLD),
        ] {
            p.add(3, c, v(x, y, z), v(r, 0.11, r), Quat::IDENTITY);
        }
        for i in 0..5 {
            let a = i as f32 * 1.26;
            let h = 0.38 + 0.16 * (t * 6. + a + x).sin();
            p.add(
                2,
                23,
                v(x + 0.15 * a.cos(), 1.12 + h * 0.4, z + 0.15 * a.sin()),
                v(0.23, h, 0.23),
                Quat::from_rotation_z(0.2 * (a + t * 3.).sin()),
            );
            let drift = (t * 0.55 + a).fract();
            p.ball(
                12,
                v(x + a.sin() * 0.2 + drift * 0.24, 1.27 + drift, z),
                Vec3::splat(0.035 * (1. - drift)),
            );
        }
    }
    for x in [-5., 0., 5.] {
        if g.page == Title && x != 0. {
            continue;
        }
        let x = if g.page == Title { 2.25 } else { x };
        let glow = if g.page == Title { glow } else { 14 };
        for (r, c) in [(1.52, 14), (1.4, glow)] {
            p.add(
                4,
                c,
                v(x, 1.96, -3.9),
                Vec3::splat(r * 2.),
                Quat::from_rotation_x(1.57),
            )
        }
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::FRAC_PI_6 + t * 0.07;
            p.add(
                0,
                glow,
                v(x + a.cos() * 1.18, 1.96 + a.sin() * 1.18, -3.86),
                v(0.06, 0.21, 0.06),
                Quat::from_rotation_z(a),
            )
        }
    }
    for i in -10..=10 {
        let x = i as f32 * 1.2;
        p.block(
            if arena == 1 {
                16
            } else if i % 2 == 0 {
                14
            } else {
                21
            },
            v(x, -0.15, 0.),
            v(1.187, 0.3, 6.),
        )
    }
    for z in [-1.85, -1.7, 1.35, 1.5] {
        p.block(
            if z > 1.4 { GOLD } else { glow },
            v(0., 0., z),
            v(25., 0.016, 0.033),
        )
    }
    for i in -11..=11 {
        let x = i as f32 * 0.67;
        p.add(
            0,
            if i % 3 == 0 { glow } else { 14 },
            v(x, 0.004, -1.25),
            v(0.13, 0.01, 0.13),
            Quat::from_rotation_y(0.785),
        );
    }
    for i in 0..(12 + g.s.graphics.min(g.quality as usize) * 7) {
        let x = i as f32;
        p.ball(
            glow,
            v(
                (x * 11.7) % 18. - 9. + (x + t).sin() * 0.2,
                (x * 5.7 + t * 0.42) % 5.,
                -1.4,
            ),
            Vec3::splat(0.033),
        )
    }
    if g.page == Title {
        p.knight(&g, 0)
    } else if g.page == Forge {
        let pos = v(3.12, 1.25, 0.);
        if g.item == 5 {
            p.ball(GOLD, pos, Vec3::splat(0.51));
        }
        p.weapon(g.item, pos, 0.25 * t.sin(), 1., ICE);
        let rotation = Quat::from_rotation_y(t);
        for shape in
            p.0.iter_mut()
                .rev()
                .take_while(|s| s.2.translation.z.abs() < 0.1 && s.2.translation.y > 0.1)
        {
            shape.2.translation = pos + rotation * (shape.2.translation - pos);
            shape.2.rotation = rotation * shape.2.rotation;
        }
    } else if matches!(g.page, Fight | Pause | Result) {
        for i in 0..2 {
            p.knight(&g, i)
        }
        for shot in &d.shots {
            let pos = v(shot.x, shot.y, 0.5);
            if shot.kind == 8 {
                p.weapon(0, pos, if shot.stuck { 1.2 } else { t * 23. }, 1., ICE)
            } else {
                p.ball(
                    if shot.who == 0 { ICE } else { FIRE },
                    pos,
                    Vec3::splat(0.36),
                )
            }
        }
        if d.stop > 0 {
            for n in 0..22 {
                let a = n as f32 * 2.4;
                let dir = v(a.sin(), a.cos(), 0.);
                let mid = d.spark + dir * (0.9 - d.stop as f32 * 0.05);
                p.rod(
                    if n % 2 == 0 { 12 } else { 23 },
                    mid,
                    mid + dir * 0.22,
                    0.038,
                )
            }
        }
        if d.ticks % 600 >= 500 && !d.training {
            p.block(FIRE, v(d.hazard, 0.02, 0.), v(2., 0.04, 1.));
            p.ball(
                23,
                v(d.hazard, (600 - d.ticks % 600) as f32 * 0.06, 0.),
                Vec3::splat(0.5),
            )
        }
    }
    for (i, mut tr, mut mesh, mut m, mut vis) in &mut query {
        if let Some(Shape(a, b, t)) = p.0.get(i.0) {
            if *tr != *t {
                *tr = *t
            }
            if mesh.0 != art.meshes[*a] {
                mesh.0 = art.meshes[*a].clone()
            }
            if m.0 != art.mat[*b] {
                m.0 = art.mat[*b].clone()
            }
            if *vis != Visibility::Visible {
                *vis = Visibility::Visible
            }
        } else if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden
        }
    }
}
pub fn camera(g: Res<Game>, mut cam: Query<&mut Transform, With<View>>) {
    let d = &g.d;
    let title = g.page == Title;
    let center = if title || g.page == Forge {
        0.
    } else {
        (d.f[0].x + d.f[1].x) * 0.5
    };
    let mut z = if g.page == Forge {
        5.
    } else if title {
        4.1
    } else {
        (d.distance() * 0.78 + 2.75).max(5.85)
    };
    if d.cine > 0 {
        for &(frame, zoom) in &g.book.cuts {
            if 180 - d.cine >= frame {
                z /= zoom
            }
        }
    }
    let shake = if g.s.shake {
        (d.stop as f32 / 12.).powi(2) * 0.1 * (g.clock * 155.).sin()
    } else {
        0.
    };
    for mut tr in &mut cam {
        *tr = Transform::from_xyz(center + shake, if title { 1.35 } else { 1.95 }, z).looking_at(
            v(center, if g.page == Fight { 0.84 } else { 1.23 }, 0.),
            Vec3::Y,
        )
    }
}
pub fn audio(mut c: Commands, mut g: ResMut<Game>, art: Res<Art>, mut last: Local<f32>) {
    let id = std::mem::take(&mut g.d.sound);
    if !g.s.sounds {
        return;
    }
    if id > 0 {
        c.spawn((
            AudioPlayer::new(art.sounds[id].clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
    if g.page == Fight && g.clock - *last >= 4. {
        *last = g.clock;
        c.spawn((
            AudioPlayer::new(art.sounds[4].clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
}
