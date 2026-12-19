use bevy::prelude::*;
use rune_clash::*;
mod coaching;
mod control;
mod scene;
use control::control;
mod platform;
mod ui;
use platform::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Title,
    Ladder,
    Loadout,
    Forge,
    Settings,
    Puzzles,
    Journal,
    Fight,
    Result,
    Help,
    Brain,
    Pause,
    Bindings,
    Plans,
}
use Page::*;
#[derive(Resource)]
struct Game {
    book: Book,
    s: Save,
    d: Duel,
    page: Page,
    mode: Page,
    level: usize,
    arena: usize,
    wins: [u8; 2],
    cursor: usize,
    item: usize,
    slot: usize,
    binding: Option<usize>,
    clock: f32,
    acc: f32,
    elapsed: f32,
    planning: bool,
    mouse_plan: bool,
    ready: bool,
    held_button: Option<usize>,
    approach: Option<usize>,
    plan: Vec<usize>,
    budget: f32,
    remaining: f32,
    bank: usize,
    boxes: bool,
    debug: bool,
    notice: String,
    timer: f32,
    round_wait: f32,
    fps: f32,
    scale: i32,
    samples: Vec<f32>,
    max_fps: f32,
    quality: i32,
    frames: i32,
    second: f32,
    history: Vec<(i8, f32)>,
    widgets: Vec<ui::Widget>,
    mouse: Vec2,
    brain: String,
    request: i32,
    baseline: [i32; 2],
    guide: usize,
    finish: f32,
}
const KEYS: [KeyCode; 36] = {
    use KeyCode::*;
    [
        KeyJ,
        KeyK,
        KeyL,
        KeyU,
        KeyI,
        Space,
        KeyO,
        KeyP,
        KeyR,
        KeyD,
        KeyA,
        KeyB,
        KeyF,
        KeyC,
        KeyH,
        KeyY,
        KeyT,
        KeyG,
        KeyE,
        KeyQ,
        KeyV,
        KeyX,
        KeyZ,
        KeyN,
        KeyM,
        KeyW,
        KeyS,
        ArrowDown,
        ArrowUp,
        ArrowLeft,
        ArrowRight,
        ShiftLeft,
        ControlLeft,
        Comma,
        Period,
        Slash,
    ]
};
const LABELS: [&str; 36] = [
    "J", "K", "L", "U", "I", "Space", "O", "P", "R", "D", "A", "B", "F", "C", "H", "Y", "T", "G",
    "E", "Q", "V", "X", "Z", "N", "M", "W", "S", "Down", "Up", "Left", "Right", "Shift", "Ctrl",
    ",", ".", "/",
];
fn main() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();
    let b = match book() {
        Ok(b) => b,
        Err(e) => {
            failure(&e.to_string());
            return;
        }
    };
    let (s, notice) = load();
    let d = Duel::new(&b, &s, 0, 0, false, 77);
    let mut g = Game {
        book: b,
        s,
        d,
        page: Title,
        mode: Ladder,
        level: 0,
        arena: 0,
        wins: [0; 2],
        cursor: 0,
        item: 0,
        slot: 0,
        binding: None,
        clock: 0.,
        acc: 0.,
        elapsed: 0.,
        planning: false,
        mouse_plan: false,
        ready: true,
        held_button: None,
        approach: None,
        plan: vec![],
        budget: 12.,
        remaining: 0.,
        bank: 0,
        boxes: false,
        debug: false,
        notice,
        timer: 6.,
        round_wait: 0.,
        fps: 60.,
        scale: 100,
        samples: Vec::new(),
        max_fps: 60.,
        quality: 1,
        frames: 0,
        second: 0.,
        history: vec![],
        widgets: vec![],
        mouse: Vec2::ZERO,
        brain: String::new(),
        request: 0,
        baseline: [0; 2],
        guide: 0,
        finish: 0.,
    };
    g.item = g.s.weapon;
    if let Some(n) = start_puzzle() {
        g.mode = Puzzles;
        g.level = n.min(29);
        g.begin()
    }
    if g.s.brain > 0 {
        ai_init(g.s.brain as u32)
    }
    App::new()
        .insert_resource(g)
        .insert_resource(ClearColor(Color::srgb_u8(22, 24, 55)))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Rune Clash".into(),
                resolution: (1280, 720).into(),
                canvas: Some("#arena".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(CinematicPlugin)
        .add_systems(Startup, (scene::setup, ui::setup))
        .add_systems(
            Update,
            (control, scene::draw, ui::render, scene::audio).chain(),
        )
        .run();
}
struct CinematicPlugin;
impl Plugin for CinematicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, scene::camera);
    }
}
impl Game {
    fn toast(&mut self, t: &str) {
        self.notice = t.to_string();
        self.timer = 3.
    }
    fn save(&mut self) {
        if let Err(msg) = save(&self.s) {
            self.toast(&msg)
        }
    }
    fn go(&mut self, page: Page) {
        if page == Brain {
            let name = gpu_name().to_lowercase();
            self.item = if self.s.brain > 0 {
                self.s.brain
            } else if name.contains("rtx 40") || name.contains("rtx 50") {
                4
            } else if name.contains("rtx") || name.contains("rx 6") {
                3
            } else if name.contains("intel")
                || name.contains("integrated")
                || name.contains("radeon graphics")
            {
                1
            } else {
                2
            };
        }
        self.page = page;
        self.cursor = 0;
        self.binding = None;
        self.bank = 0;
        self.plan.clear();
        self.planning = false;
        self.mouse_plan = false;
        self.held_button = None;
        self.approach = None;
        self.widgets.clear()
    }
    fn begin(&mut self) {
        self.wins = [0; 2];
        self.round();
        self.save()
    }
    fn round(&mut self) {
        self.go(Fight);
        self.ready = true;
        self.acc = 0.;
        self.elapsed = 0.;
        self.remaining = 0.;
        self.round_wait = 0.;
        self.finish = 0.;
        self.request = 0;
        self.history.clear();
        self.budget = if self.s.style == 2 { 20. } else { 12. };
        let lv = if self.mode == Puzzles {
            self.level % 15
        } else {
            self.level
        };
        let mut d = Duel::new(
            &self.book,
            &self.s,
            lv,
            self.arena,
            self.mode == Help,
            (self.clock * 10000.) as u32 + 1,
        );
        if self.mode == Puzzles {
            d.puzzle = Some(self.level);
            d.f[0].x = -1.;
            d.f[1].x = 1.;
            d.f[0].heat = self.book.puzzles[self.level].3;
            d.f[1].heat = 60;
            d.delay = self.book.puzzles[self.level].4
        }
        if self.mode == Ladder && self.s.losses[lv] >= 2 {
            let id = self.book.levels[lv].3;
            d.say(&format!("Weak to {}", self.book.moves[id].0));
            d.flash = 180
        }
        if self.wins != [0; 2] {
            d.history = std::mem::take(&mut self.d.history)
        }
        self.d = d;
    }
    fn reward(&mut self) {
        let win = self.d.won == Some(0);
        let lv = self.level;
        if self.mode == Puzzles {
            if win {
                let n = 1 + u8::from(self.d.f[0].hp == 150) + u8::from(self.elapsed < 6.);
                if n > self.s.puzzles[lv] {
                    self.s.gems += 1
                }
                self.s.puzzles[lv] = self.s.puzzles[lv].max(n)
            }
        } else {
            self.s.iron += if win {
                3 + u32::from(self.d.best >= 3)
            } else {
                1
            };
            if win {
                self.s.xp += if self.s.story { 200 } else { 100 };
                self.s.gems += 1;
                if self.mode == Ladder {
                    self.s.stars[lv] = self.s.stars[lv].max(
                        1 + u8::from(self.d.f[0].hp == 150)
                            + u8::from(self.d.ticks < 2400 || self.d.best >= 3),
                    );
                    self.s.unlocked = self.s.unlocked.max((lv + 1).min(14));
                    self.s.losses[lv] = 0
                }
            } else {
                self.s.losses[lv] = self.s.losses[lv].saturating_add(1)
            }
            for row in &mut self.s.habits {
                for n in row {
                    *n = (*n as f32 * 0.88) as u32
                }
            }
        }
        self.go(Result);
        self.save()
    }
    fn select(&mut self, id: usize) {
        if id == 99 {
            self.save();
            self.go(Title);
            return;
        }
        match self.page {
            Title => match id {
                0 => {
                    self.mode = Ladder;
                    self.go(Ladder);
                    self.cursor = self.s.unlocked
                }
                1 => {
                    self.mode = Loadout;
                    self.level = self.s.unlocked;
                    self.go(Loadout)
                }
                2 => {
                    self.mode = Puzzles;
                    self.go(Puzzles)
                }
                3 => {
                    self.item = self.s.weapon;
                    self.go(Forge)
                }
                4 => {
                    self.mode = Help;
                    self.level = 0;
                    self.guide = 0;
                    self.begin()
                }
                5 => self.go(Journal),
                6 => self.go(Settings),
                7 => {
                    if !open_guide() {
                        self.go(Help)
                    }
                }
                _ => self.go(Brain),
            },
            Ladder => {
                if id <= self.s.unlocked {
                    self.level = id;
                    self.arena = (id / 4).min(3);
                    self.go(Loadout)
                }
            }
            Puzzles => {
                self.level = id;
                self.arena = (id / 6) % 4;
                self.begin()
            }
            Loadout => match id {
                0 => {
                    if !self.s.asked {
                        self.go(Brain)
                    } else {
                        self.begin()
                    }
                }
                1 => loop {
                    self.s.weapon = (self.s.weapon + 1) % 8;
                    if self.s.tiers[self.s.weapon] > 0 {
                        break;
                    }
                },
                2 => self.s.school = (self.s.school + 1) % ((self.s.xp / 100 + 3).min(6) as usize),
                3 => self.arena = (self.arena + 1) % 4,
                4 => self.level = (self.level + 1) % (self.s.unlocked + 1),
                5 => self.s.difficulty = (self.s.difficulty + 1) % 4,
                _ => {
                    self.go(Plans);
                    self.slot = 0
                }
            },
            Plans => match id {
                20 => {
                    self.slot = (self.slot + 1) % 4;
                    self.plan.clear()
                }
                21 => {
                    if !self.plan.is_empty() {
                        self.s.quick[self.slot] = self.plan.clone();
                        self.save();
                        self.toast("Quick Plan saved")
                    }
                }
                22 => {
                    self.plan.pop();
                }
                23 => self.go(Loadout),
                _ => self.card(id),
            },
            Forge => match id {
                0..=7 => self.item = id,
                8 => {
                    if self.s.upgrade(&self.book, self.item) {
                        self.d.sound = 3;
                        self.toast("Forged and equipped")
                    } else {
                        self.toast("Need more iron or already at max tier")
                    }
                }
                _ => {
                    let w = self.item;
                    if self.s.tiers[w] == 0 || self.s.gems == 0 {
                        self.toast("Craft this weapon and earn a rune first")
                    } else {
                        self.s.gems -= 1;
                        if id == 11 {
                            self.s.infusion[w] = (self.s.infusion[w] + 1) % 7
                        } else {
                            let v = &mut self.s.runes[w][id - 9];
                            *v = *v % 4 + 1
                        }
                        self.d.sound = 2;
                        self.save()
                    }
                }
            },
            Settings => {
                match id {
                    0 => self.s.difficulty = (self.s.difficulty + 1) % 4,
                    1 => self.s.style = (self.s.style + 1) % 3,
                    2 => self.s.kids = !self.s.kids,
                    3 => self.s.story = !self.s.story,
                    4 => self.s.shake = !self.s.shake,
                    5 => self.s.sounds = !self.s.sounds,
                    6 => self.s.contrast = !self.s.contrast,
                    7 => self.s.adaptive = !self.s.adaptive,
                    8 => self.s.graphics = (self.s.graphics + 1) % 4,
                    9 => self.s.target = (self.s.target + 1) % 6,
                    10 => self.go(Bindings),
                    11 => {
                        self.mode = Ladder;
                        self.level = 0;
                        self.go(Brain)
                    }
                    _ => {
                        self.s.habits = [[0; 18]; 18];
                        self.toast("Style memory reset")
                    }
                }
                self.save()
            }
            Bindings => self.binding = Some(id),
            Brain => match id {
                0 => self.item = (self.item % 4) + 1,
                1 | 2 => {
                    self.s.asked = true;
                    self.s.brain = if id == 2 { 0 } else { self.item.clamp(1, 4) };
                    ai_init(self.s.brain as u32);
                    self.begin()
                }
                3 => {
                    ai_init(9);
                    self.s.brain = 0;
                    self.save()
                }
                _ => self.s.kids = !self.s.kids,
            },
            Fight => {
                if self.planning {
                    self.card(id)
                }
            }
            Result => match id {
                0 => self.begin(),
                1 => {
                    self.level = (self.level + 1).min(if self.mode == Puzzles { 29 } else { 14 });
                    self.arena = (self.level / 4).min(3);
                    self.begin()
                }
                _ => self.go(Title),
            },
            Pause => {
                if id == 0 {
                    self.go(Fight)
                } else {
                    self.begin()
                }
            }
            _ => self.go(Title),
        }
    }
    fn legal_card(&self, id: usize) -> bool {
        if let Some(n) = self.d.puzzle {
            let p = &self.book.puzzles[n];
            if self.plan.len() >= p.5 || !p.6.contains(&id) {
                return false;
            }
        }
        allowed(&self.plan, id, &self.d.f[0], self.s.limit())
    }
    fn card(&mut self, id: usize) {
        let mut f = Fighter::new(self.s.weapon, self.s.school, 0.);
        f.heat = 100;
        if if self.page == Fight {
            self.legal_card(id)
        } else {
            allowed(&self.plan, id, &f, self.s.limit())
        } {
            self.plan.push(id);
            self.d.sound = 2
        }
    }
    fn tick(&mut self, dt: f32, walk: f32, block: bool) {
        if self.d.won.is_some() {
            if self.round_wait == 0. {
                let i = self.d.won.unwrap_or(1);
                self.wins[i] += 1;
                self.round_wait = 1.7;
                if self.wins[0] == 2 && self.d.f[0].heat >= 50 {
                    self.finish = 3.;
                    self.round_wait = 3.
                }
            }
            self.round_wait -= dt;
            if self.round_wait <= 0. {
                if self.wins.contains(&2) || self.mode == Puzzles {
                    self.reward()
                } else {
                    self.round()
                }
            }
            return;
        }
        if self.ready || self.mouse_plan {
            return;
        }
        self.elapsed += dt;
        self.acc += dt
            * 60.
            * [0.25, 0.5, 0.75, 1.][self.s.pace]
            * if self.planning {
                if self.s.style == 2 { 0.05 } else { 0.15 }
            } else {
                1.
            };
        while self.acc >= 1. {
            self.acc -= 1.;
            self.d.step(&self.book, &mut self.s, walk, block)
        }
        if self.s.brain > 0 && !self.d.training && self.mode != Puzzles {
            self.think()
        }
    }
}
fn motion(h: &[(i8, f32)], now: f32) -> Option<usize> {
    if h.len() < 2 {
        return None;
    }
    let n = h.len();
    let (a, t) = h[n - 2];
    let (b, u) = h[n - 1];
    if now - u > 0.25 {
        return None;
    }
    if n >= 3 && now - h[n - 3].1 < 0.55 {
        match (h[n - 3].0, a, b) {
            (2, 3, 1) => return Some(14),
            (1, 2, 3) => return Some(6),
            _ => {}
        }
    }
    match (a, b) {
        (-1, 1) if u - t > 0.4 => Some(1),
        (1, 1) if u - t < 0.27 => Some(9),
        _ => None,
    }
}
#[cfg(test)]
#[test]
fn motions() {
    assert_eq!(motion(&[(2, 0.), (3, 0.1), (1, 0.2)], 0.25), Some(14))
}
