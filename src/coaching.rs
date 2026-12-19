use super::*;
pub const PACE: [&str; 4] = ["25%", "50%", "75%", "100%"];
impl Game {
    pub fn can_plan(&self) -> bool {
        let f = &self.d.f[0];
        f.focus > 0
            && f.cooldown == 0
            && f.trace.is_empty()
            && self.d.cine == 0
            && self.d.clash == 0
            && self.d.won.is_none()
    }
    pub fn suggestion(&self) -> (&'static str, Vec<usize>) {
        let f = &self.d.f[0];
        let enemy = &self.d.f[1];
        let (hint, mut steps) = if let Some(n) = self.d.puzzle {
            match self.book.puzzles[n].1 {
                4 => (
                    "A grab beats guard. Close the gap and throw them.",
                    vec![17, 1],
                ),
                1 => ("Beat the slow swing with a fast strike.", vec![0, 1]),
                3 => (
                    "Interrupt the cast before the bolt leaves their hand.",
                    vec![0, 3],
                ),
                11 => (
                    "They are waiting. Use the opening for a heavy hit.",
                    vec![1, 0],
                ),
                _ => (
                    "Strike first. Follow with a stronger hit while they recover.",
                    vec![0, 1],
                ),
            }
        } else if enemy.action == 4 {
            (
                "They are blocking. A grab slips past their guard.",
                vec![17, 0],
            )
        } else if self.d.distance() > 2.6 && f.mana >= 25 {
            (
                "You are far apart. Cast first, then close in for a strike.",
                vec![3, 9, 0],
            )
        } else if matches!(enemy.action, 1 | 6 | 7 | 16) {
            (
                "A big hit is coming. Guard, then counter with a quick strike.",
                vec![4, 0, 1],
            )
        } else if f.heat == 100 && f.hot == 0 && f.focus >= 2 {
            (
                "Your Heat is full. Try a super while they recover.",
                vec![0, 7],
            )
        } else {
            (
                "Start with a quick hit, then use Heavy while they recover.",
                vec![0, 1],
            )
        };
        if self.d.puzzle.is_some() && f.heat == 100 && f.focus >= 2 {
            steps = vec![7]
        } else if self.d.puzzle.is_some() && f.heat >= 50 && f.focus >= 2 {
            steps = vec![6]
        }
        let mut legal = Vec::new();
        for id in steps {
            if let Some(n) = self.d.puzzle {
                let puzzle = &self.book.puzzles[n];
                if !puzzle.6.contains(&id) || legal.len() >= puzzle.5 {
                    continue;
                }
            }
            if allowed(&legal, id, f, self.s.limit()) {
                legal.push(id)
            }
        }
        let tip = match legal.first() {
            Some(7) => "A super uses full Heat. Try it before the first swing.",
            Some(6) => "Use the starting Heat for a skill before they can respond.",
            _ => hint,
        };
        (tip, legal)
    }
    pub fn handle_panel(&mut self, button: Option<usize>) -> bool {
        let Some(id) = button else { return false };
        if self.mouse_plan {
            match id {
                0..=17 => self.card(id),
                34 => {
                    self.plan.pop();
                }
                35 => self.plan.clear(),
                36 => self.plan = self.suggestion().1,
                37 => {
                    if !self.d.f[0].arm(&self.plan, self.s.limit(), false) {
                        return true;
                    }
                    self.ready = false;
                    self.close_panel();
                }
                38 => self.close_panel(),
                _ => {}
            }
            return true;
        }
        match id {
            24 if self.can_plan() => {
                self.plan.clear();
                self.planning = true;
                self.mouse_plan = true;
                self.approach = None;
                self.held_button = None;
            }
            25 => self.go(Pause),
            26 => {
                self.s.pace = (self.s.pace + 3) % 4;
                self.save()
            }
            27 => self.boxes = !self.boxes,
            29 => self.ready = false,
            30..=33 => {
                if self.d.f[0].arm(&self.s.quick[id - 30], self.s.limit(), self.s.style == 2) {
                    self.ready = false;
                    self.approach = None
                } else {
                    self.toast("Plan unavailable. Check Focus, Heat and cooldown.")
                }
            }
            _ => return false,
        }
        true
    }
    pub fn close_panel(&mut self) {
        self.mouse_plan = false;
        self.planning = false;
        self.plan.clear();
        self.widgets.clear();
        self.held_button = None
    }
}
pub fn describe(id: usize) -> &'static str {
    match id {
        0 => "Fast close strike. Click once to approach and attack.",
        1 => "Slow, strong swing. Use it after a quick hit.",
        2 => "Kick to make space and push your rival away.",
        3 => "Fire a ranged bolt. Costs 25 Mana.",
        4 => "Hold to block. Click just before a hit for a parry.",
        5 => "Dodge an incoming swing and step back.",
        6 => "Powerful weapon attack. Costs 50 Heat.",
        7 => "Start a cinematic strike. Needs full Heat.",
        8 => "Throw the Frost Axe. Click again to call it back.",
        9 => "Take a step toward your rival.",
        10 => "Move away to create room for a spell.",
        11 => "Bait an attack by briefly dropping your guard.",
        12 => "Fake a heavy attack to draw out a defense.",
        13 => "If they attack, guard. Otherwise use Heavy.",
        14 => "Blast a nearby opponent. Costs 25 Mana.",
        15 => "Boost your attacks. Costs 25 Mana.",
        16 => "Spell finisher. Costs 100 Heat and 25 Mana.",
        17 => "Grab a blocking rival at close range.",
        20 | 21 => "Hold to walk. Release to stop.",
        22 => "Jump over hazards or incoming projectiles.",
        23 => "Reveal the rival's next move for one Focus.",
        24 => "Pause and choose moves. Take as long as you need.",
        26 => "Cycle the pace from 25% to 100%.",
        _ => "Click a move to act. Hold a direction to walk.",
    }
}
