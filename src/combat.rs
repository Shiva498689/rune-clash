use super::*;
use avian3d::{collision::collider::contact_query, prelude::Collider};
use bevy::math::{Quat, Vec3};
pub const IDLE: usize = 18;
#[derive(Clone, Default)]
pub struct Fighter {
    pub w: usize,
    pub school: usize,
    pub hp: i32,
    pub stamina: i32,
    pub heat: i32,
    pub mana: i32,
    pub focus: i32,
    pub regen: i32,
    pub hot: i32,
    pub recent: i32,
    pub risk: bool,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub dir: f32,
    pub walking: f32,
    pub action: usize,
    pub frame: i32,
    pub stun: i32,
    pub connected: bool,
    pub combo: i32,
    pub chain: i32,
    pub effect: i32,
    pub status: usize,
    pub stacks: i32,
    pub buff: i32,
    pub last: usize,
    pub repeats: i32,
    pub since: i32,
    pub plan: Vec<usize>,
    pub trace: Vec<usize>,
    pub cooldown: i32,
    pub buffer: Option<(usize, i32)>,
    pub hits: i32,
    pub planned: bool,
}
impl Fighter {
    pub fn new(w: usize, school: usize, x: f32) -> Self {
        Self {
            w,
            school,
            x,
            dir: if x > 0. { -1. } else { 1. },
            action: IDLE,
            hp: 150,
            stamina: 100,
            mana: 100,
            focus: 3,
            last: IDLE,
            ..Default::default()
        }
    }
    pub fn weapon(&self, away: bool) -> usize {
        if away { 5 } else { self.w }
    }
    pub fn startup(&self, b: &Book, w: usize) -> i32 {
        if self.action == IDLE {
            return 0;
        }
        (b.moves[self.action].1
            + if matches!(self.action, 0 | 1 | 6 | 7) {
                b.weapons[w].3
            } else {
                0
            })
        .max(0)
    }
    pub fn arm(&mut self, p: &[usize], limit: usize, free: bool) -> bool {
        if self.cooldown > 0
            || !self.trace.is_empty()
            || p.is_empty()
            || !p
                .iter()
                .enumerate()
                .all(|(i, &a)| allowed(&p[..i], a, self, limit))
        {
            return false;
        }
        if !free {
            self.focus -= if p.iter().any(|a| matches!(a, 6 | 7 | 16)) {
                2
            } else {
                1
            }
        }
        self.hits = 0;
        self.buffer = None;
        self.plan = p.to_vec();
        self.trace = p.to_vec();
        true
    }
    fn start(&mut self, a: usize, b: &Book) -> bool {
        if a >= 18 {
            return false;
        }
        let cost = b.moves[a].5;
        let heat = match a {
            6 => 50,
            7 | 16 => 100,
            _ => 0,
        };
        if cost > self.stamina
            || heat > self.heat
            || heat > 0 && self.hot > 0
            || a == 8 && self.w != 0
        {
            return false;
        }
        if matches!(a, 3 | 14..=16) {
            if self.mana < 25 {
                return false;
            }
            self.mana -= 25
        }
        if heat > 0 {
            self.risk = self.heat > 90;
            if self.recent > 0 {
                self.hot = 360
            }
            self.recent = 480;
            self.heat -= heat
        }
        self.stamina -= cost;
        self.repeats = if self.last == a && self.since < 300 {
            (self.repeats + 1).min(5)
        } else {
            0
        };
        self.last = a;
        self.since = 0;
        self.action = a;
        self.frame = 0;
        self.connected = false;
        true
    }
}
impl Duel {
    pub fn step(&mut self, b: &Book, s: &mut Save, walk: f32, guard: bool) {
        if self.won.is_some() {
            return;
        }
        self.flash = (self.flash - 1).max(0);
        self.insight = (self.insight - 1).max(0);
        if self.stop > 0 {
            self.stop -= 1;
            return;
        }
        if self.clash > 0 {
            self.clash -= 1;
            if self.clash == 0 {
                self.f[usize::from(self.qte >= 5)].stun = 65
            }
            return;
        }
        if self.cine > 0 {
            self.cine -= 1;
            if matches!(self.cine, 115 | 76 | 31) {
                let i = self.actor;
                let j = 1 - i;
                let damage = if self.qte == 0 {
                    13
                } else if i == 0 {
                    16
                } else {
                    11
                };
                self.f[j].hp -= damage;
                self.spark = Vec3::new(self.f[j].x, 1.4, 0.);
                self.sound = 1;
                self.stop = 4
            }
            return;
        }
        self.ticks += 1;
        self.ai(b, s);
        for i in 0..2 {
            self.act(i, b, s);
            let f = &mut self.f[i];
            if i == 0 && f.stun == 0 {
                if f.action == IDLE {
                    if f.plan.is_empty() {
                        f.walking = walk;
                    }
                    if guard {
                        f.start(4, b);
                    }
                } else if f.action == 4 && guard && f.frame >= 13 {
                    f.frame = 12
                }
            }
            let speed = if f.effect == 0 {
                0.085
            } else {
                match f.status {
                    4 => 0.,
                    1 => 0.046,
                    _ => 0.085,
                }
            };
            f.x = (f.x + speed * f.walking).clamp(-6., 6.);
        }
        if self.distance() < 0.85 && (self.f[0].y - self.f[1].y).abs() < 1.1 {
            let mid = ((self.f[0].x + self.f[1].x) * 0.5).clamp(-5.57, 5.57);
            let side = if self.f[0].x < self.f[1].x { 1. } else { -1. };
            self.f[0].x = mid - 0.43 * side;
            self.f[1].x = mid + 0.43 * side;
        }
        for i in 0..2 {
            let f = &self.f[i];
            let a = f.action;
            if a == IDLE || f.connected {
                continue;
            }
            let w = f.weapon(self.away(i));
            let m = &b.moves[a];
            let t = f.frame - f.startup(b, w);
            if t < 0 || t >= m.2 {
                continue;
            }
            if a == 15 {
                self.f[i].buff = 300;
                self.f[i].connected = true;
                continue;
            }
            if m.4 == 0 {
                continue;
            }
            if a == 3 || a == 8 || a == 6 && w == 7 {
                if let Some(p) = self
                    .shots
                    .iter_mut()
                    .find(|p| a == 8 && p.kind == 8 && p.who == i)
                {
                    p.back = true;
                    p.stuck = false;
                    p.age = 0
                } else {
                    self.shots.push(Shot {
                        who: i,
                        x: f.x,
                        y: f.y + 1.2,
                        speed: f.dir * 0.18,
                        kind: a,
                        age: 0,
                        back: false,
                        stuck: false,
                    })
                }
                self.f[i].connected = true;
                continue;
            }
            let reach = match a {
                17 => 1.4,
                2 => 1.9,
                14 => 3.,
                16 => 5.,
                _ => b.weapons[w].1 + if a >= 6 { 0.6 } else { 0. },
            };
            let center = Vec3::new(
                f.x + f.dir * reach * 0.5,
                f.y + if a == 2 { 0.65 } else { 1.3 },
                0.,
            );
            let dest = &self.f[1 - i];
            if contact_query::intersection_test(
                &Collider::cuboid(reach, 0.68, 0.75),
                center,
                Quat::IDENTITY,
                &Collider::capsule(0.3, 1.39),
                Vec3::new(dest.x, dest.y + 1., 0.),
                Quat::IDENTITY,
            )
            .unwrap_or_default()
            {
                self.f[i].connected = true;
                self.hit(i, a, b, s);
                if self.cine > 0 || self.clash > 0 {
                    break;
                }
            }
        }
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|p| {
            p.age += 1;
            let i = p.who;
            let d = &self.f[1 - i];
            if p.back {
                let dx = self.f[i].x - p.x;
                if dx.abs() < 0.36 {
                    self.stop = 5;
                    self.sound = 2;
                    return false;
                }
                p.speed = dx.signum() * 0.32;
                p.y = 1.15 + 0.52 * (p.age as f32 * 0.14).sin()
            }
            if p.stuck {
                if p.age % 60 == 0 && (p.x - d.x).abs() < 0.55 {
                    self.f[1 - i].hp -= 2
                }
                return true;
            }
            p.x += p.speed;
            if (p.x - d.x).abs() < 0.42 && p.y > d.y && p.y < d.y + 2. && (!p.back || p.age > 2) {
                self.hit(i, p.kind, b, s);
                if p.kind != 8 {
                    return false;
                }
                if p.back {
                    p.x += p.speed * 2.
                } else {
                    p.stuck = true
                }
            }
            if p.x.abs() > 6.3 && !p.back {
                p.stuck = true;
                return p.kind == 8;
            }
            true
        });
        self.shots = shots;
        if !self.training && self.puzzle.is_none() {
            if self.ticks % 600 == 500 {
                self.hazard = self.f[(self.ticks / 600 % 2) as usize].x;
                self.say(["Pillar falling", "Thin ice", "Lava vent", "Lightning"][self.arena])
            }
            if self.ticks % 600 == 599 {
                for f in &mut self.f {
                    if (f.x - self.hazard).abs() < 1. && f.y < 0.5 && f.action != 5 {
                        f.hp -= 12;
                        f.stun = 28
                    }
                }
            }
        }
        if self.training {
            self.f[0].heat = 100;
            for f in &mut self.f {
                if f.hp <= 0 {
                    f.hp = 150
                }
            }
        } else if let Some(n) = self.puzzle {
            if self.plans > 0 || self.ticks > 1800 || self.f[0].hp <= 0 {
                self.won = Some(usize::from(!self.perfect || self.damage < b.puzzles[n].2))
            }
        } else if self.f.iter().any(|a| a.hp <= 0) || self.ticks >= 5400 {
            self.won = Some(usize::from(self.f[0].hp < self.f[1].hp))
        }
    }
}
#[cfg(test)]
mod checks {
    use super::*;
    #[test]
    fn heat() {
        let b = book().unwrap();
        let mut f = Fighter::new(0, 0, 0.);
        f.heat = 100;
        assert!(f.start(6, &b));
        assert!(f.start(6, &b));
        assert_eq!(f.hot, 360);
        f.heat = 100;
        assert!(!f.start(7, &b))
    }
    #[test]
    fn scaling() {
        assert_eq!(scaled(100, 1, 0), 90);
        assert_eq!(scaled(100, 20, 5), 20)
    }
    #[test]
    fn fairness() {
        let b = book().unwrap();
        let mut wins = 0;
        for seed in 1..=20 {
            let mut s = Save::default();
            let mut d = Duel::new(&b, &s, 0, 0, false, seed);
            for k in 0..6500 {
                if d.distance() < 2.32 && k % 7 == 0 {
                    d.input([0, 1, 2][(k / 7) % 3])
                }
                let w = if d.distance() > 1.85 { d.f[0].dir } else { 0. };
                d.step(&b, &mut s, w, false);
                if d.won.is_some() {
                    break;
                }
            }
            assert!(d.won.is_some());
            if d.won == Some(1) {
                wins += 1;
                assert!(d.damage > 0)
            }
        }
        assert!(wins <= 17)
    }
}
#[derive(Clone, Copy)]
pub struct Shot {
    pub who: usize,
    pub x: f32,
    pub y: f32,
    pub speed: f32,
    pub kind: usize,
    pub age: i32,
    pub stuck: bool,
    pub back: bool,
}
pub struct Duel {
    pub f: [Fighter; 2],
    pub level: usize,
    pub arena: usize,
    pub training: bool,
    pub puzzle: Option<usize>,
    pub ticks: i32,
    pub stop: i32,
    pub spark: Vec3,
    pub shots: Vec<Shot>,
    pub text: String,
    pub flash: i32,
    pub cine: i32,
    pub actor: usize,
    pub qte: i32,
    pub clash: i32,
    pub clashed: bool,
    pub delay: i32,
    pub reads: i32,
    pub read_last: bool,
    pub rng: u32,
    pub insight: i32,
    pub history: Vec<Vec<usize>>,
    pub freq: [u32; 18],
    pub next: Vec<usize>,
    pub best: i32,
    pub damage: i32,
    pub sound: usize,
    pub hazard: f32,
    pub plans: i32,
    pub perfect: bool,
    pub seen: usize,
    pub secret: bool,
    pub won: Option<usize>,
}
fn scaled(power: i32, combo: i32, stale: i32) -> i32 {
    (power as f32 * 0.9_f32.powi(combo).max(0.4) * (1. - stale.min(5) as f32 * 0.1)).round() as i32
}
impl Duel {
    pub fn new(b: &Book, s: &Save, level: usize, arena: usize, training: bool, seed: u32) -> Self {
        let l = &b.levels[level];
        let mut a = Fighter::new(s.weapon, s.school, -2.35);
        if training {
            a.heat = 100
        }
        if s.style == 2 {
            a.focus = 4
        }
        Self {
            f: [a, Fighter::new(l.1, l.2, 2.35)],
            arena,
            level,
            training,
            puzzle: None,
            ticks: 0,
            stop: 0,
            spark: Vec3::ZERO,
            shots: vec![],
            text: l.4.clone(),
            flash: 70,
            cine: 0,
            actor: 0,
            qte: 0,
            clash: 0,
            clashed: false,
            delay: 36,
            reads: b.difficulty[s.difficulty].1,
            read_last: false,
            rng: seed,
            insight: 0,
            history: vec![],
            freq: [0; 18],
            next: vec![],
            best: 0,
            damage: 0,
            sound: 0,
            hazard: 0.,
            plans: 0,
            perfect: false,
            seen: IDLE,
            secret: false,
            won: None,
        }
    }
    pub fn say(&mut self, msg: &str) {
        self.text = msg.into();
        self.flash = 65
    }
    pub fn distance(&self) -> f32 {
        (self.f[0].x - self.f[1].x).abs()
    }
    pub fn away(&self, i: usize) -> bool {
        self.shots.iter().any(|p| p.who == i && p.kind == 8)
    }
    fn rand(&mut self) -> u32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 16) % 100
    }
    pub fn input(&mut self, id: usize) {
        if self.clash > 0 || self.cine > 0 {
            if id == 0 && (self.clash > 0 || (44..100).contains(&self.cine)) {
                self.qte += 1
            }
            return;
        }
        if !self.f[0].trace.is_empty() {
            self.finish_plan(0, true)
        }
        self.f[0].buffer = Some((id, 8))
    }
    fn ai(&mut self, b: &Book, s: &Save) {
        self.delay -= 1;
        if self.training
            || self.delay > 0
            || self.f[1].action != IDLE
            || self.f[1].stun > 0
            || !self.f[1].plan.is_empty()
        {
            return;
        }
        let dist = self.distance();
        let roll = self.rand();
        let diff = if s.kids || s.story { 0 } else { s.difficulty };
        let (lag, _, rate) = b.difficulty[diff];
        self.delay = lag + (self.rand() % 9) as i32 - 4 + if roll < 10 { 16 } else { 0 };
        if let Some(n) = self.puzzle {
            self.f[1].buffer = Some((if dist > 2.2 { 9 } else { b.puzzles[n].1 }, 8));
            self.delay = 40;
            return;
        }
        let a = &self.f[0];
        let c = &self.f[1];
        let repeated = self
            .history
            .iter()
            .rev()
            .take(2)
            .filter(|p| p.first() == Some(&a.last))
            .count()
            == 2;
        let likely = if a.last < IDLE {
            s.habits[a.last]
                .iter()
                .enumerate()
                .max_by_key(|(_, count)| **count)
                .map(|(id, n)| (id, *n))
        } else {
            None
        };
        let predicted = a.last < IDLE
            && a.since >= 4
            && (repeated
                || a.repeats >= 2
                || likely.is_some_and(|(_, n)| {
                    n > 4 && n as u64 * 2 > s.habits[a.last].iter().map(|x| *x as u64).sum()
                }));
        let read = s.adaptive
            && self.reads > 0
            && !self.read_last
            && predicted
            && self.level >= 2
            && roll < rate + 15;
        self.read_last = read;
        if read {
            self.reads -= 1
        }
        let defensive = a.action < IDLE && a.frame >= lag && b.moves[a.action].4 > 0 && roll < rate;
        let mut choice = if c.combo >= 3 {
            10
        } else if read || defensive {
            if a.last == 4 || read && likely.is_some_and(|(id, _)| id == 4) {
                17
            } else if roll.is_multiple_of(2) {
                4
            } else {
                5
            }
        } else if c.heat >= 100 && c.hot == 0 && dist < 2.5 {
            7
        } else if dist > b.weapons[c.w].1 {
            if roll < 10 + diff as u32 * 4 && c.mana >= 25 {
                3
            } else {
                9
            }
        } else if c.heat >= 50 && roll < 20 && c.hot == 0 {
            6
        } else if roll
            < if s.kids {
                55
            } else {
                (35_i32 - self.level as i32 * 2 - diff as i32 * 4).max(5) as u32
            }
        {
            11
        } else {
            [0, 1, 2, 0, 1, 4, 17][(roll as usize + self.level) % 7]
        };
        if s.kids && choice == 17 {
            choice = 1
        }
        let limit = s.limit();
        let p = if !self.next.is_empty() {
            std::mem::take(&mut self.next)
        } else if roll > 80 && self.level > 0 {
            vec![choice, 0, 2]
        } else {
            vec![]
        };
        if !self.f[1].arm(&p, limit, false) {
            self.f[1].buffer = Some((choice, 8))
        }
    }
    fn finish_plan(&mut self, i: usize, broken: bool) {
        let f = &mut self.f[i];
        if f.trace.is_empty() {
            return;
        }
        f.cooldown = 240;
        f.plan.clear();
        let trace = std::mem::take(&mut f.trace);
        let success = !broken && f.hits > 0;
        f.hits = 0;
        f.planned = false;
        if success {
            f.heat = (f.heat + 10).min(100)
        }
        if i == 0 {
            self.history.push(trace);
            self.plans += 1;
            self.perfect = success;
            if success {
                self.say("Perfect Plan!");
                self.sound = 3
            } else {
                self.say("Plan broken")
            }
        }
    }
    fn act(&mut self, i: usize, b: &Book, s: &mut Save) {
        let j = 1 - i;
        let dist = self.distance();
        let dir = if self.f[j].x > self.f[i].x { 1. } else { -1. };
        let away = self.away(i);
        let enemy = self.f[j].action;
        let f = &mut self.f[i];
        let w = f.weapon(away);
        f.walking = 0.;
        for v in [
            &mut f.stun,
            &mut f.hot,
            &mut f.recent,
            &mut f.cooldown,
            &mut f.chain,
            &mut f.buff,
            &mut f.effect,
        ] {
            *v = (*v - 1).max(0)
        }
        if f.chain == 0 {
            f.combo = 0
        }
        f.since += 1;
        f.regen += 1;
        if f.regen >= 360 {
            f.regen = 0;
            f.focus = (f.focus + 1).min(if s.style == 2 { 4 } else { 3 })
        }
        if self.ticks % 3 == 0 && f.action != 4 {
            f.stamina = (f.stamina + 1).min(100)
        }
        if self.ticks % 10 == 0 {
            f.mana = (f.mana + 1).min(100)
        }
        if self.ticks % 60 == 0 && f.since > 180 {
            f.heat = (f.heat - 1).max(0)
        }
        if f.effect > 0 && f.status == 0 && self.ticks % 30 == 0 {
            f.hp -= 2
        }
        if f.buff > 0 && f.school == 5 && self.ticks % 30 == 0 {
            f.hp = (f.hp + 3).min(150)
        }
        f.y = (f.y + f.vy).max(0.);
        f.vy = if f.y == 0. { 0. } else { f.vy - 0.012 };
        if let Some((a, t)) = f.buffer {
            f.buffer = if t > 0 { Some((a, t - 1)) } else { None }
        }
        if f.stun > 0 {
            return;
        }
        if f.action != IDLE {
            f.frame += 1;
            let m = &b.moves[f.action];
            let start = f.startup(b, w);
            if f.frame >= start + m.2 + m.3
                || f.action == 0 && f.connected && f.frame >= start + m.2 && f.buffer.is_some()
            {
                if matches!(f.action, 6 | 7 | 16) && f.risk && !f.connected {
                    f.hot = 360
                }
                f.action = IDLE;
                f.frame = 0;
            } else {
                match f.action {
                    9 => f.walking = dir,
                    10 => f.walking = -dir,
                    5 if f.frame < 12 => f.walking = -dir * 1.4,
                    6 | 7 if f.frame < start => f.walking = dir * 0.6,
                    _ => {}
                }
                return;
            }
        }
        f.dir = dir;
        let mut a = IDLE;
        if let Some((id, _)) = f.buffer.take() {
            a = id
        } else if let Some(&id) = f.plan.first() {
            if matches!(id, 0..=2 | 6 | 7 | 17)
                && dist
                    > if id == 17 {
                        1.35
                    } else {
                        b.weapons[w].1 - 0.15
                    }
            {
                f.walking = dir;
                return;
            }
            f.planned = true;
            f.plan.remove(0);
            a = if id == 13 {
                if matches!(enemy, 0..=3 | 6 | 7) { 4 } else { 1 }
            } else {
                id
            };
        } else if !f.trace.is_empty() {
            if self
                .shots
                .iter()
                .any(|shot| shot.who == i && !shot.stuck && shot.age < 80)
            {
                return;
            }
            self.finish_plan(i, false);
            return;
        }
        if a == IDLE {
            return;
        }
        let last = f.last;
        if !f.start(a, b) {
            self.finish_plan(i, true);
            return;
        }
        if i == 0 {
            self.freq[a] += 1;
            if last < IDLE {
                s.habits[last][a] = s.habits[last][a].saturating_add(1)
            }
        }
    }
    fn hit(&mut self, i: usize, id: usize, b: &Book, s: &mut Save) {
        let j = 1 - i;
        let a = &self.f[i];
        let d = &self.f[j];
        let m = &b.moves[id];
        let w = a.weapon(self.away(i) && id != 8);
        if d.action == 5 && (1..=13).contains(&d.frame) {
            return;
        }
        if id == 17 && d.action == 17 && d.frame < 9 {
            self.f[i].stun = 14;
            self.f[j].stun = 14;
            self.say("Throw break");
            return;
        }
        let guard = d.action == 4 && id != 17;
        if guard
            && d.frame
                < 6 + if j == 0 && s.runes[d.w].contains(&3) {
                    3
                } else {
                    0
                }
        {
            self.f[i].stun = 32;
            self.f[i].action = IDLE;
            self.f[j].heat = (self.f[j].heat + 24).min(100);
            self.f[j].regen += 160;
            self.f[j].hits += 1;
            self.stop = 7;
            self.sound = 2;
            self.say("Perfect parry");
            self.finish_plan(i, true);
            return;
        }
        if !self.clashed && id == 1 && d.action == 1 && a.planned && d.planned && d.frame > 6 {
            self.clashed = true;
            self.clash = 60;
            self.qte = 0;
            self.f[0].action = IDLE;
            self.f[1].action = IDLE;
            return;
        }
        if !guard && matches!(id, 7 | 16) {
            self.cine = 180;
            self.actor = i;
            self.qte = 0;
            self.sound = 3;
            for f in &mut self.f {
                f.action = IDLE;
                f.buffer = None;
                f.x = -f.dir * 0.95;
                f.y = 0.;
                f.vy = 0.
            }
            self.f[i].hits += 1;
            return;
        }
        let mut power = m.4 * b.weapons[w].2 / 100;
        if i == 0 {
            power += 2 * (s.tiers[a.w] as i32 - 1)
        } else if s.kids || s.story {
            power = (power / 2).max(1)
        }
        if a.buff > 0 || d.status == 3 && d.effect > 0 {
            power = power * 5 / 4
        }
        if d.hot > 0 && !s.kids {
            power = power * 11 / 10
        }
        let weak = i == 0 && id == b.levels[self.level].3;
        if weak && !guard {
            power = power * 3 / 2;
            self.secret = true;
            s.secrets[self.level] = true
        }
        if i == 0 && matches!(self.level, 3 | 7 | 11) && d.hp < 80 && !self.secret {
            power = (power / 2).max(1)
        }
        let dmg = if guard {
            if d.w == 3 { 0 } else { 2 }
        } else {
            scaled(power, a.combo, a.repeats)
        };
        let dir = a.dir;
        let school = if i == 0 && s.infusion[a.w] > 0 && id == 6 {
            s.infusion[a.w] - 1
        } else {
            a.school
        };
        self.spark = Vec3::new(d.x - dir * 0.28, d.y + 1.25, 0.4);
        self.stop = (3 + dmg / 3).clamp(3, 12);
        self.sound = if guard { 2 } else { 1 };
        let d = &mut self.f[j];
        d.hp -= dmg;
        d.heat = (d.heat + 6).min(100);
        if guard {
            d.stamina -= 18;
            if d.stamina <= 0 {
                d.action = IDLE;
                d.stun = 50;
                d.stamina = 0;
                self.say("Guard broken")
            }
        } else {
            if !(d.w == 2 && d.action == 1 && d.frame > 6) {
                d.action = IDLE;
                d.stun = m.6
            }
            d.x = (d.x + dir * m.7).clamp(-6., 6.);
            if d.x.abs() > 5.95 {
                d.stun += 10
            }
            if id == 1 {
                d.vy = 0.085
            }
            if matches!(id, 3 | 14 | 6) {
                d.status = school;
                d.effect = 150;
                match school {
                    1 => {
                        d.stacks += 1;
                        if d.stacks >= 3 {
                            d.stun = 65;
                            d.stacks = 0
                        }
                    }
                    2 => d.stun += 12,
                    5 => self.f[i].hp = (self.f[i].hp + 7).min(150),
                    _ => {}
                }
            }
            self.finish_plan(j, true);
            let a = &mut self.f[i];
            a.combo += 1;
            a.chain = 49;
            a.hits += 1;
            a.heat = (a.heat + 15 - a.repeats * 2
                + if i == 0 && s.runes[a.w].contains(&1) {
                    5
                } else {
                    0
                })
            .min(100);
            if w == 6 || i == 0 && s.runes[a.w].contains(&2) {
                a.hp = (a.hp + 2).min(150)
            }
            if i == 0 {
                self.best = self.best.max(a.combo);
                self.damage += dmg
            }
            if weak {
                self.say("Weakness revealed")
            }
        }
    }
}
