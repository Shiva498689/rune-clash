mod panel;
use super::*;
use bevy::text::FontSize;
const GOLD: u32 = 0xf7cb83;
const ICE: u32 = 0x83ebe1;
const WHITE: u32 = 0xf5f0df;
const INK: u32 = 0x101627;
const PANEL: u32 = 0x192338;
const DIM: u32 = 0x9baac1;
const RED: u32 = 0xff7964;
pub struct Widget {
    pub id: Option<usize>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    size: f32,
    msg: String,
    fg: u32,
    bg: u32,
}
impl Widget {
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
}
#[derive(Component)]
pub struct Index(usize);
pub fn setup(mut c: Commands) {
    for i in 0..160 {
        c.spawn((
            Index(i),
            Text::new(""),
            TextLayout::justify(Justify::Center),
            Node {
                position_type: PositionType::Absolute,
                ..default()
            },
            BackgroundColor(Color::NONE),
            ZIndex(i as i32),
        ));
    }
}
fn size(w: &Window) -> (f32, Vec2) {
    let v = Vec2::new(w.width(), w.height());
    let s = (v.x / 1280.).min(v.y / 720.).max(0.01);
    (s, (v - Vec2::new(1280., 720.) * s) * 0.5)
}
pub fn pointer(w: &Window, p: Vec2) -> Vec2 {
    let (s, o) = size(w);
    (p - o) / s
}
fn col(v: u32) -> Color {
    if v == 0 {
        Color::NONE
    } else {
        Color::srgba_u8(
            (v >> 16) as u8,
            (v >> 8) as u8,
            v as u8,
            if v == INK { 249 } else { 255 },
        )
    }
}
#[allow(clippy::type_complexity)]
pub fn render(
    mut game: ResMut<Game>,
    windows: Query<&Window>,
    mut q: Query<(
        &Index,
        &mut Text,
        &mut Node,
        &mut TextFont,
        &mut TextColor,
        &mut BackgroundColor,
    )>,
) {
    let g = &mut *game;
    let Some(win) = windows.iter().next() else {
        return;
    };
    let (s, o) = size(win);
    let mut u = Ui(vec![], 0, g.cursor);
    if g.page == Fight {
        hud(&mut u, g)
    } else {
        menu(&mut u, g)
    }
    if g.debug {
        u.txt(
            10.,
            655.,
            550.,
            16.,
            ICE,
            format!(
                "{}   {:.0} FPS   {} ticks   {} entities in HUD",
                gpu_name(),
                g.fps,
                g.d.ticks,
                u.0.len()
            ),
        )
    }
    if g.timer > 0. && !g.notice.is_empty() {
        u.rect(350., 641., 580., 42., INK);
        u.txt(350., 651., 580., 18., GOLD, &g.notice)
    }
    for (index, mut t, mut n, mut f, mut color, mut bg) in &mut q {
        let Some(a) = u.0.get(index.0) else {
            if n.display != Display::None {
                n.display = Display::None
            }
            continue;
        };
        let mut node = Node {
            position_type: PositionType::Absolute,
            left: px(o.x + a.x * s),
            top: px(o.y + a.y * s),
            width: px(a.w * s),
            height: px(a.h * s),
            ..default()
        };
        if a.size > 0. {
            node.top = px(o.y + (a.y + (a.h - a.size * 1.24) * 0.5) * s)
        }
        if *n != node {
            *n = node
        }
        if t.0 != a.msg {
            t.0.clone_from(&a.msg)
        }
        let font = FontSize::Px((a.size * s).max(1.));
        if f.font_size != font {
            f.font_size = font
        }
        if color.0 != col(a.fg) {
            color.0 = col(a.fg)
        }
        if bg.0 != col(a.bg) {
            bg.0 = col(a.bg)
        }
    }
    g.widgets = u.0
}
struct Ui(Vec<Widget>, usize, usize);
impl Ui {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, bg: u32) {
        self.0.push(Widget {
            id: None,
            x,
            y,
            w,
            h,
            size: 0.,
            msg: String::new(),
            fg: 0,
            bg,
        })
    }
    fn txt(&mut self, x: f32, y: f32, w: f32, size: f32, fg: u32, msg: impl Into<String>) {
        self.0.push(Widget {
            id: None,
            x,
            y,
            w,
            h: size * 1.3,
            size,
            msg: msg.into(),
            fg,
            bg: 0,
        })
    }
    fn btn(&mut self, id: usize, x: f32, y: f32, w: f32, msg: impl Into<String>) {
        self.button(Some(id), [x, y, w, 45.], msg)
    }
    fn button(&mut self, id: Option<usize>, r: [f32; 4], msg: impl Into<String>) {
        let [x, y, w, h] = r;
        let sel = id.is_some() && self.1 == self.2;
        self.1 += usize::from(id.is_some());
        self.rect(x, y, w, h, if sel { GOLD } else { PANEL });
        if let Some(v) = self.0.last_mut() {
            v.id = id
        }
        let msg = msg.into();
        let font = 18_f32.min((w - 14.) / (msg.chars().count().max(1) as f32 * 0.58));
        self.txt(
            x,
            y + h / 2. - font * 0.65,
            w,
            font,
            if sel {
                INK
            } else if id.is_none() {
                0x687384
            } else {
                WHITE
            },
            msg,
        )
    }
    fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, v: f32, c: u32) {
        self.rect(x, y, w, h, 0x30384a);
        self.rect(x, y, w * v.clamp(0., 1.), h, c)
    }
}
const DIFF: [&str; 4] = ["Easy", "Normal", "Hard", "Mythic"];
fn yn(v: bool) -> &'static str {
    if v { "On" } else { "Off" }
}
fn strip(p: &[usize], b: &Book) -> String {
    p.iter()
        .map(|i| b.moves[*i].0.as_str())
        .collect::<Vec<_>>()
        .join("  >  ")
}
fn menu(u: &mut Ui, g: &Game) {
    let b = &g.book;
    let s = &g.s;
    let d = &g.d;
    if g.page == Title {
        u.rect(68., 48., 430., 618., INK);
        u.txt(
            68.,
            80.,
            430.,
            15.,
            ICE,
            "T H E    S H A T T E R E D    R E A L M S",
        );
        u.txt(68., 108., 430., 60., GOLD, "RUNE CLASH");
        u.rect(126., 194., 314., 2., GOLD);
        for (i, label) in [
            "Ladder",
            "Free Fight",
            "Plan Puzzles",
            "Forge",
            "Training Dojo",
            "Bestiary",
            "Settings",
            "How to Play",
        ]
        .iter()
        .enumerate()
        {
            u.button(Some(i), [114., 222. + i as f32 * 50., 338., 43.], *label)
        }
        u.txt(
            68.,
            629.,
            430.,
            14.,
            DIM,
            "ARROWS    /    ENTER    /    MOUSE",
        );
        u.txt(
            807.,
            657.,
            420.,
            16.,
            WHITE,
            format!(
                "{}   /   {} XP   /   {} iron",
                b.weapons[s.weapon].0, s.xp, s.iron
            ),
        );
        return;
    }
    let title = match g.page {
        Ladder => "The ascent",
        Loadout => "Prepare for battle",
        Puzzles => "Plan puzzles",
        Journal => "Bestiary",
        Forge => "The forge",
        Settings => "Settings",
        Bindings => "Keyboard bindings",
        Plans => "Quick plans",
        Brain => "AI opponent",
        Pause => "Paused",
        Result => {
            if d.won == Some(0) {
                "Victory"
            } else {
                "Defeat"
            }
        }
        _ => "How to play",
    };
    u.rect(166., 40., 948., 641., INK);
    u.txt(200., 67., 880., 42., GOLD, title);
    u.rect(220., 131., 840., 2., GOLD);
    match g.page {
        Ladder | Journal => {
            for (i, l) in b.levels.iter().enumerate() {
                let label = if g.page == Journal {
                    format!(
                        "{}   /   {}",
                        l.0,
                        if s.secrets[i] {
                            &b.moves[l.3].0
                        } else {
                            "Unknown"
                        }
                    )
                } else {
                    format!(
                        "{:02}    {}  {}",
                        i + 1,
                        l.0,
                        "*".repeat(s.stars[i] as usize)
                    )
                };
                u.button(
                    (i <= s.unlocked && g.page == Ladder).then_some(i),
                    [
                        220. + (i % 3) as f32 * 285.,
                        170. + (i / 3) as f32 * 76.,
                        266.,
                        58.,
                    ],
                    label,
                )
            }
            u.txt(
                220.,
                560.,
                840.,
                18.,
                ICE,
                if g.page == Journal {
                    "Discover weaknesses by mixing attacks."
                } else {
                    "Win a duel to unlock the next rival. Bosses guard gates 4, 8 and 12."
                },
            )
        }
        Puzzles => {
            for (i, &stars) in s.puzzles.iter().enumerate() {
                let n = i % 6;
                u.button(
                    Some(i),
                    [
                        213. + n as f32 * 144.,
                        160. + (i / 6) as f32 * 76.,
                        133.,
                        57.,
                    ],
                    format!(
                        "{} {} {}",
                        i + 1,
                        ["Guard", "Smash", "Bolt", "Bait", "Rush", "Flare"][n],
                        "*".repeat(stars as usize)
                    ),
                )
            }
            u.txt(
                220.,
                555.,
                840.,
                18.,
                ICE,
                "One plan. Higher rows need less damage. Win runes for the Forge.",
            )
        }
        Loadout => {
            for (i, t) in [
                "Fight".into(),
                format!("Weapon    /    {}", b.weapons[s.weapon].0),
                format!("Magic    /    {}", b.schools[s.school]),
                format!("Arena    /    {}", b.arenas[g.arena]),
                format!("Rival    /    {}", b.levels[g.level].0),
                format!("Difficulty    /    {}", DIFF[s.difficulty]),
                "Edit Quick Plans".into(),
            ]
            .into_iter()
            .enumerate()
            {
                u.button(
                    (g.mode == Loadout || !matches!(i, 3 | 4)).then_some(i),
                    [377., 160. + i as f32 * 56., 526., 46.],
                    t,
                )
            }
            u.txt(
                220.,
                558.,
                840.,
                17.,
                ICE,
                "Select a row to cycle gear. Win fights to open more schools.",
            )
        }
        Forge => {
            for (i, w) in b.weapons.iter().enumerate() {
                u.btn(
                    i,
                    222.,
                    159. + i as f32 * 53.,
                    300.,
                    format!("{}     T{}", w.0, s.tiers[i]),
                )
            }
            let n = g.item;
            let w = &b.weapons[n];
            let tier = s.tiers[n];
            u.txt(560., 158., 480., 27., GOLD, &w.4);
            u.txt(
                560.,
                208.,
                480.,
                18.,
                ICE,
                format!(
                    "Iron   {}       Runes   {}       Reach   {:.1}",
                    s.iron, s.gems, w.1
                ),
            );
            u.bar(
                600.,
                247.,
                400.,
                10.,
                (w.2 as f32 + tier as f32 * 8.) / 175.,
                ICE,
            );
            u.btn(
                8,
                590.,
                287.,
                420.,
                if tier == 5 {
                    "Maximum tier".into()
                } else {
                    format!(
                        "{}   /   {} iron",
                        if tier == 0 { "Craft" } else { "Upgrade" },
                        b.costs[tier]
                    )
                },
            );
            for i in 0..2 {
                u.btn(
                    9 + i,
                    590.,
                    348. + i as f32 * 61.,
                    420.,
                    format!(
                        "Slot {}   /   {}    +1 rune to cycle",
                        i + 1,
                        ["Empty", "Heat", "Drain", "Parry", "Planner"][s.runes[n][i]]
                    ),
                )
            }
            u.btn(
                11,
                590.,
                470.,
                420.,
                format!(
                    "Infuse   /   {}    +1 rune to cycle",
                    if s.infusion[n] == 0 {
                        "None"
                    } else {
                        &b.schools[s.infusion[n] - 1]
                    }
                ),
            );
            u.txt(
                560.,
                540.,
                480.,
                17.,
                DIM,
                "Craft or upgrade a weapon to equip it.",
            )
        }
        Settings => {
            for (i, rate) in g.samples.iter().enumerate() {
                let h = (800. / rate.max(1.)).min(41.);
                u.rect(
                    672. + i as f32 * 14.,
                    522. - h,
                    10.,
                    h,
                    if *rate >= 50. { ICE } else { GOLD },
                );
            }
            for (i, t) in [
                format!("Difficulty   /   {}", DIFF[s.difficulty]),
                format!(
                    "Combat   /   {}",
                    ["Real-time", "Hybrid", "Tactical"][s.style]
                ),
                format!("Kids mode   /   {}", yn(s.kids)),
                format!("Story mode   /   {}", yn(s.story)),
                format!("Screen shake   /   {}", yn(s.shake)),
                format!("Audio   /   {}", yn(s.sounds)),
                format!("High contrast   /   {}", yn(s.contrast)),
                format!("Adaptive AI   /   {}", yn(s.adaptive)),
                format!(
                    "Particles   /   {}",
                    ["Low", "Medium", "High", "Ultra"][s.graphics]
                ),
                format!(
                    "FPS goal   /   {}",
                    ["30", "60", "120", "144", "Display", "Unlimited"][s.target]
                ),
                "Rebind keys".into(),
                "AI opponent".into(),
                "Reset style memory".into(),
            ]
            .into_iter()
            .enumerate()
            {
                u.btn(
                    i,
                    225. + (i % 2) as f32 * 425.,
                    151. + (i / 2) as f32 * 55.,
                    405.,
                    t,
                )
            }
            u.txt(
                205.,
                551.,
                870.,
                16.,
                ICE,
                format!(
                    "{}   /   {:.0} FPS   /   {}%   /   {}",
                    gpu_name(),
                    g.fps,
                    g.scale,
                    g.brain
                ),
            )
        }
        Bindings => {
            for (i, m) in b.moves.iter().enumerate() {
                u.btn(
                    i,
                    224. + (i % 3) as f32 * 282.,
                    160. + (i / 3) as f32 * 61.,
                    264.,
                    format!(
                        "{}     {}",
                        m.0,
                        if g.binding == Some(i) {
                            "Press a key"
                        } else {
                            LABELS[s.binds[i]]
                        }
                    ),
                )
            }
        }
        Brain => {
            u.txt(
                220.,
                166.,
                840.,
                20.,
                WHITE,
                "Your opponent's AI brain runs on your own PC.",
            );
            u.txt(220., 214., 840., 16., ICE, gpu_name());
            for (i, t) in [
                format!(
                    "{}    /    change tier",
                    [
                        "",
                        "Lite    335 MB",
                        "Standard    500 MB",
                        "High    1.1 GB",
                        "Ultra    2.3 GB"
                    ][g.item.clamp(1, 4)]
                ),
                "Download & play".into(),
                "Play without AI download".into(),
                "Delete downloaded model".into(),
                format!("Kids mode   /   {}", yn(s.kids)),
            ]
            .into_iter()
            .enumerate()
            {
                u.btn(i, 380., 260. + i as f32 * 57., 520., t)
            }
        }
        Plans => {
            let mut f = Fighter::new(s.weapon, s.school, 0.);
            f.heat = 100;
            u.txt(
                225.,
                154.,
                830.,
                21.,
                ICE,
                format!("F{}    /    {}", g.slot + 1, strip(&s.quick[g.slot], b)),
            );
            for (i, &a) in CARDS.iter().enumerate() {
                u.button(
                    allowed(&g.plan, a, &f, s.limit()).then_some(a),
                    [
                        220. + (i % 4) as f32 * 212.,
                        209. + (i / 4) as f32 * 58.,
                        200.,
                        46.,
                    ],
                    &b.moves[a].0,
                )
            }
            u.txt(220., 460., 840., 19., GOLD, strip(&g.plan, b));
            for (i, t) in ["Next slot", "Save", "Undo", "Loadout"].iter().enumerate() {
                u.btn(i + 20, 220. + i as f32 * 212., 525., 200., *t)
            }
        }
        Result => {
            let mut stats: Vec<_> = d.freq.iter().enumerate().filter(|(_, n)| **n > 0).collect();
            stats.sort_by_key(|(_, v)| std::cmp::Reverse(**v));
            u.txt(
                220.,
                172.,
                840.,
                22.,
                ICE,
                format!(
                    "{}   -   {}      /      Best combo   {}      /      {} XP",
                    g.wins[0], g.wins[1], d.best, s.xp
                ),
            );
            u.txt(220., 238., 840., 22., GOLD, "Your fighting style");
            u.txt(
                220.,
                281.,
                840.,
                20.,
                WHITE,
                stats
                    .iter()
                    .take(3)
                    .map(|(i, n)| format!("{}  x{}", b.moves[*i].0, n))
                    .collect::<Vec<_>>()
                    .join("      "),
            );
            u.txt(
                220.,
                326.,
                840.,
                16.,
                DIM,
                if d.secret {
                    "Weakness recorded in the Bestiary"
                } else {
                    "Mix up your opening move to stay unpredictable."
                },
            );
            u.btn(0, 380., 405., 520., "Rematch");
            if d.won == Some(0) && matches!(g.mode, Ladder | Puzzles) {
                u.btn(1, 380., 468., 520., "Next challenge")
            }
        }
        Pause => {
            u.btn(0, 380., 250., 520., "Resume");
            u.btn(1, 380., 314., 520., "Restart match")
        }
        _ => {
            for (i, t) in [
                "A / D move     W jump     J light     K heavy     L kick",
                "I guard     Space dodge     G grab     R throw or recall",
                "U cast     H burst     Y enchant     T ultimate",
                "O skill at 50 Heat     P super at 100 Heat",
                "Hold Tab and press 1-8. Shift swaps cards. Release to run.",
                "F1-F4 quick plans      Q insight      Esc menu",
            ]
            .iter()
            .enumerate()
            {
                u.txt(220., 178. + i as f32 * 60., 840., 22., WHITE, *t)
            }
        }
    }
    u.btn(99, 480., 607., 320., "Main menu")
}
fn hud(u: &mut Ui, g: &Game) {
    let d = &g.d;
    let b = &g.book;
    let s = &g.s;
    for (i, f) in d.f.iter().enumerate() {
        let x = if i == 0 { 34. } else { 728. };
        let c = if i == 0 {
            ICE
        } else if s.contrast {
            GOLD
        } else {
            RED
        };
        u.rect(x - 10., 19., 538., 117., INK);
        u.txt(
            x,
            25.,
            518.,
            18.,
            WHITE,
            format!(
                "{}     /     {}     /     {}   {} HP",
                if i == 0 {
                    "Astrid"
                } else {
                    &b.levels[d.level].0
                },
                b.weapons[f.w].0,
                "*".repeat(g.wins[i] as usize),
                f.hp.max(0)
            ),
        );
        u.bar(x, 55., 518., 16., f.hp as f32 / 150., c);
        u.bar(x, 78., 254., 6., f.stamina as f32 / 100., 0x97d68b);
        u.bar(x + 264., 78., 254., 6., f.mana as f32 / 100., 0x849afe);
        u.bar(
            x,
            93.,
            341.,
            9.,
            f.heat as f32 / 100.,
            if f.hot > 0 { RED } else { GOLD },
        );
        u.txt(
            x,
            107.,
            341.,
            14.,
            GOLD,
            if f.hot > 0 {
                format!("OVERHEAT   {:.1}s", f.hot as f32 / 60.)
            } else {
                format!("HEAT   {}%", f.heat)
            },
        );
        u.txt(x + 345., 95., 175., 17., ICE, "Focus          ");
        for j in 0..if s.style == 2 { 4 } else { 3 } {
            u.rect(
                x + 430. + 20. * j as f32,
                100.,
                13.,
                13.,
                if j < f.focus { ICE } else { 0x425066 },
            );
        }
        if f.combo > 1 {
            u.txt(x, 155., 250., 27., c, format!("{} HITS", f.combo))
        }
    }
    u.rect(575., 19., 130., 117., INK);
    u.txt(
        575.,
        29.,
        130.,
        44.,
        GOLD,
        ((5400 - d.ticks).max(0) / 60).to_string(),
    );
    u.txt(
        575.,
        92.,
        130.,
        16.,
        WHITE,
        format!("ROUND  {}", g.wins.iter().sum::<u8>() + 1),
    );
    let f = &d.f[0];
    if d.flash > 0 {
        u.txt(250., 163., 780., 27., GOLD, &d.text)
    }
    if d.insight > 0 {
        let id = d.f[1].plan.first().copied().unwrap_or(d.f[1].action);
        u.txt(
            790.,
            200.,
            420.,
            22.,
            ICE,
            b.moves.get(id).map_or("Waiting", |m| m.0.as_str()),
        )
    }
    panel::draw(u, g);
    if g.mouse_plan {
        return;
    }
    if d.training {
        u.rect(32., 203., 365., 106., INK);
        let m = &b.moves[f.action.min(17)];
        u.txt(
            32.,
            210.,
            365.,
            17.,
            ICE,
            format!(
                "Dojo   /   Try {}",
                b.moves[[0, 1, 2, 4, 5, 3, 8, 7][g.guide]].0
            ),
        );
        u.txt(
            32.,
            241.,
            365.,
            15.,
            WHITE,
            if f.action == IDLE {
                "Ready".into()
            } else {
                format!(
                    "{}   frame {}   [{} / {} / {}]",
                    m.0, f.frame, m.1, m.2, m.3
                )
            },
        );
        u.txt(
            32.,
            273.,
            365.,
            15.,
            GOLD,
            "Click Hitboxes to inspect reach",
        )
    }
    if let Some(n) = d.puzzle {
        u.rect(300., 198., 680., 42., INK);
        u.txt(
            300.,
            207.,
            680.,
            18.,
            WHITE,
            format!(
                "{}   /   Click Plan. Deal {} damage in one plan.   {}s",
                b.puzzles[n].0,
                b.puzzles[n].2,
                30 - d.ticks / 60
            ),
        )
    }
    if g.planning {
        u.rect(320., 146., 640., 459., INK);
        for n in 0..8 {
            let a = CARDS[n + 8 * g.bank];
            let angle = n as f32 * std::f32::consts::FRAC_PI_4;
            u.button(
                g.legal_card(a).then_some(a),
                [
                    562. + angle.sin() * 217.,
                    328. - angle.cos() * 145.,
                    156.,
                    45.,
                ],
                format!("{}  {}", n + 1, b.moves[a].0),
            )
        }
        u.txt(
            518.,
            303.,
            244.,
            34.,
            GOLD,
            format!("{:.1}s", g.remaining.min(g.budget)),
        );
        u.txt(517., 360., 246., 16., ICE, "Shift   /   more cards");
        u.txt(330., 534., 620., 18., WHITE, strip(&g.plan, b));
        u.txt(
            330.,
            568.,
            620.,
            14.,
            DIM,
            "Backspace   Undo      /      Release Tab   Execute",
        )
    }
    if d.cine > 0 || d.clash > 0 {
        u.rect(0., 0., 1280., 115., INK);
        u.rect(0., 608., 1280., 112., INK);
        if d.clash > 0 || (44..100).contains(&d.cine) {
            u.button(
                Some(28),
                [400., 630., 480., 65.],
                if d.clash > 0 {
                    "Click five times!"
                } else if d.actor == 0 {
                    "Click to empower!"
                } else {
                    "Click to struggle!"
                },
            );
            return;
        }
        u.txt(
            200.,
            32.,
            880.,
            35.,
            GOLD,
            if d.clash > 0 {
                "PLAN CLASH"
            } else {
                &b.weapons[d.f[d.actor].w].4
            },
        );
        u.txt(
            200.,
            646.,
            880.,
            25.,
            WHITE,
            if d.clash > 0 {
                "Tap Light five times!"
            } else if (44..100).contains(&d.cine) {
                if d.actor == 0 {
                    "Light   /   Empower"
                } else {
                    "Light   /   Struggle"
                }
            } else {
                ""
            },
        )
    }
    if let Some(i) = d.won {
        u.rect(310., 292., 660., 110., INK);
        if g.finish > 0. {
            u.button(Some(28), [340., 315., 600., 65.], "Click to finish!");
            return;
        }
        u.txt(
            310.,
            324.,
            660.,
            32.,
            GOLD,
            if g.finish > 0. {
                "FINISH    /    Down, diagonal, forward + Light"
            } else if i == 0 {
                "ROUND WON"
            } else {
                "ROUND LOST"
            },
        )
    }
}
