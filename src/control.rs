use super::*;
pub(super) fn control(
    mut state: ResMut<Game>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    windows: Query<&Window>,
) {
    use GamepadButton as Pad;
    use KeyCode::*;
    let g = &mut *state;
    let dt = time.delta_secs().min(0.15);
    g.clock += dt;
    #[cfg(target_arch = "wasm32")]
    if g.clock > 0.45
        && g.clock < 2.
        && let Some(element) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("loading"))
    {
        element.remove()
    }
    g.timer -= dt;
    g.frames += 1;
    if dt > 0. && g.clock > 0.8 {
        g.max_fps = g.max_fps.max((1. / dt).min(240.))
    }
    g.second += dt;
    if g.second >= 1. {
        g.fps = g.frames as f32 / g.second;
        g.frames = 0;
        g.second = 0.;
        g.brain = ai_progress();
        g.samples.push(g.fps);
        if g.samples.len() > 24 {
            g.samples.remove(0);
        }
        let goal = [30., 60., 120., 144., g.max_fps, 0.][g.s.target].min(g.max_fps);
        if g.clock > 2. {
            if g.fps < goal * 0.89 {
                g.quality = (g.quality - 1).max(0);
                g.scale = (g.scale - 5).max(50)
            } else if g.fps > goal * 1.08
                || (g.fps > goal * 0.98 && g.samples.iter().rev().take(4).all(|&n| n > goal * 0.98))
            {
                g.quality = (g.quality + 1).min(3);
                g.scale = (g.scale + 5).min(100)
            }
            #[cfg(target_arch = "wasm32")]
            if let Some(view) = web_sys::window()
                .and_then(|w| w.document())
                .and_then(|d| d.get_element_by_id("viewport"))
            {
                let scale = g.scale;
                let _=view.set_attribute("style",&format!("width:{scale}%;height:{scale}%;transform-origin:top left;transform:scale({})",100./scale as f32));
            }
        }
    }
    let pad = pads.iter().next();
    let p = |key| pad.is_some_and(|v| v.just_pressed(key));
    let held = |key| pad.is_some_and(|v| v.pressed(key));
    let k = |key| keys.just_pressed(key);
    if k(Backquote) {
        g.debug = !g.debug
    }
    if k(Escape) || p(Pad::Start) {
        if g.mouse_plan {
            g.close_panel();
            return;
        }
        match g.page {
            Fight => g.go(Page::Pause),
            Page::Pause => g.go(Fight),
            _ => g.select(99),
        }
        return;
    }
    if let Some(id) = g.binding {
        if let Some(n) = KEYS.iter().position(|key| k(*key)) {
            let old = g.s.binds[id];
            if let Some(other) = g.s.binds.iter().position(|v| *v == n) {
                g.s.binds[other] = old
            }
            g.s.binds[id] = n;
            g.binding = None;
            g.save()
        }
        return;
    }
    let old = g.mouse;
    if let Some(w) = windows.iter().next()
        && let Some(pos) = w.cursor_position()
    {
        g.mouse = ui::pointer(w, pos)
    }
    let hovered = g
        .widgets
        .iter()
        .filter(|w| w.id.is_some())
        .position(|w| w.contains(g.mouse));
    let click = mouse.just_pressed(MouseButton::Left);
    if let Some(n) = hovered
        && (old != g.mouse || click)
    {
        g.cursor = n
    }
    if g.page != Fight {
        let opts: Vec<usize> = g.widgets.iter().filter_map(|w| w.id).collect();
        let len = opts.len();
        if len == 0 {
            return;
        }
        if k(ArrowDown) || k(ArrowRight) || p(Pad::DPadDown) || p(Pad::DPadRight) {
            g.cursor = (g.cursor + 1) % len
        }
        if k(ArrowUp) || k(ArrowLeft) || p(Pad::DPadUp) || p(Pad::DPadLeft) {
            g.cursor = (g.cursor + len - 1) % len
        }
        if click && hovered.is_some() || k(Enter) || p(Pad::South) {
            g.select(opts[g.cursor % len])
        }
        return;
    }
    let target = hovered.and_then(|n| g.widgets.iter().filter_map(|w| w.id).nth(n));
    let pressed = if click { target } else { None };
    if click {
        g.held_button = target
    }
    if !mouse.pressed(MouseButton::Left) {
        g.held_button = None
    }
    if g.handle_panel(pressed) {
        return;
    }
    if g.mouse_plan {
        return;
    }
    if pressed.is_some()
        || keys.get_just_pressed().next().is_some()
        || pad
            .is_some_and(|v| v.get_just_pressed().next().is_some() || v.left_stick().length() > 0.2)
    {
        g.ready = false
    }
    if g.ready {
        return;
    }
    let key = |i: usize| KEYS[g.s.binds[i]];
    let mut walk = f32::from(keys.pressed(key(9)) || keys.pressed(ArrowRight))
        - f32::from(keys.pressed(key(10)) || keys.pressed(ArrowLeft));
    if let Some(v) = pad
        && v.left_stick().x.abs() > 0.25
    {
        walk = v.left_stick().x
    }
    if let Some(id @ (20 | 21)) = g.held_button.or(pressed) {
        walk = if id == 20 { -1. } else { 1. };
    }
    if walk != 0. {
        g.approach = None;
    }
    let forward = walk * g.d.f[0].dir > 0.1;
    let down = keys.pressed(KeyS) || keys.pressed(ArrowDown);
    let dir = match (forward, down) {
        (true, true) => 3,
        (true, false) => 1,
        (_, true) => 2,
        _ if walk != 0. => -1,
        _ => 0,
    };
    if dir != 0
        && g.history
            .last()
            .is_none_or(|v| v.0 != dir || k(KeyD) || k(KeyA))
    {
        g.history.push((dir, g.clock));
        if g.history.len() > 8 {
            g.history.remove(0);
        }
    }
    let special = motion(&g.history, g.clock);
    if g.finish > 0. && (pressed == Some(28) || special == Some(14) && k(key(0))) {
        g.d.f[1].y = 2.;
        g.d.sound = 3;
        g.finish = 0.;
        g.round_wait = 1.;
        g.d.stop = 10
    }
    if g.d.won.is_some() {
        g.tick(dt, 0., false);
        return;
    }
    let tactical = g.s.style == 2;
    if k(KeyV) {
        g.boxes = !g.boxes
    }
    let tab = keys.pressed(Tab) || held(Pad::LeftTrigger);
    if (k(Tab) || p(Pad::LeftTrigger))
        && (g.s.style != 0 || g.mode == Puzzles)
        && g.d.f[0].focus > 0
        && g.d.f[0].cooldown == 0
        && g.d.f[0].trace.is_empty()
        && g.budget > 0.
        && g.d.cine == 0
    {
        g.planning = true;
        g.plan.clear();
        g.bank = 0;
        g.remaining = if g.s.kids {
            6.
        } else if tactical {
            5.
        } else {
            3.
        };
        if g.d.distance() < 2. && g.d.puzzle.is_none() && !g.d.training {
            g.d.delay = 0
        }
    }
    if g.planning {
        if k(ShiftLeft) || p(Pad::RightTrigger) {
            g.bank = 1 - g.bank
        }
        for (n, button) in [
            Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8,
        ]
        .iter()
        .enumerate()
        {
            if k(*button) {
                g.card(CARDS[g.bank * 8 + n])
            }
        }
        if click
            && let Some(n) = hovered
            && let Some(id) = g.widgets.iter().filter_map(|w| w.id).nth(n)
        {
            g.card(id)
        }
        if p(Pad::South)
            && let Some(v) = pad
        {
            let stick = v.right_stick();
            let n = ((stick.x.atan2(stick.y) / std::f32::consts::FRAC_PI_4).round() as i32)
                .rem_euclid(8) as usize;
            g.card(CARDS[g.bank * 8 + n])
        }
        if k(Backspace) || p(Pad::East) {
            g.plan.pop();
        }
        g.remaining -= dt;
        g.budget = (g.budget - dt).max(0.);
        if !tab || g.remaining <= 0. || g.budget <= 0. {
            g.planning = false;
            g.d.f[0].arm(&g.plan, g.s.limit(), false);
            g.plan.clear()
        }
    } else {
        if (k(KeyW) || k(ArrowUp) || p(Pad::RightThumb) || pressed == Some(22))
            && g.d.f[0].y == 0.
            && g.d.f[0].stun == 0
            && g.d.cine == 0
        {
            g.d.f[0].vy = 0.205
        }
        if g.s.style != 0 && g.mode != Puzzles {
            for (n, btn) in [F1, F2, F3, F4].iter().enumerate() {
                if k(*btn) || p([Pad::DPadUp, Pad::DPadRight, Pad::DPadDown, Pad::DPadLeft][n]) {
                    g.d.f[0].arm(&g.s.quick[n], g.s.limit(), tactical);
                }
            }
        }
        if (k(KeyQ) || pressed == Some(23)) && g.d.f[0].focus > 0 {
            g.d.insight = 100;
            g.d.f[0].focus -= 1
        }
        let mut action = (0..18).find(|&i| i != 9 && i != 10 && k(key(i)));
        for (i, btn) in [
            Pad::West,
            Pad::North,
            Pad::South,
            Pad::East,
            Pad::RightTrigger,
            Pad::LeftTrigger2,
            Pad::RightTrigger2,
            Pad::Select,
            Pad::LeftThumb,
        ]
        .iter()
        .enumerate()
        {
            if p(*btn) {
                action = Some(i)
            }
        }
        if action.is_some() {
            g.approach = None
        }
        if let Some(id @ 0..=17) = pressed {
            g.approach = None;
            if matches!(id, 0..=2 | 6 | 7 | 14 | 16 | 17) && g.d.cine == 0 && g.d.clash == 0 {
                if !g.d.f[0].trace.is_empty() {
                    g.d.input(id);
                    g.d.f[0].buffer = None
                }
                g.approach = Some(id)
            } else {
                action = Some(id)
            }
        }
        if pressed == Some(28) {
            action = Some(0)
        }
        if let Some(id) = g.approach {
            let f = &g.d.f[0];
            let reach = match id {
                17 => 1.28,
                2 => 1.8,
                14 => 2.8,
                16 => 4.8,
                _ => g.book.weapons[f.weapon(g.d.away(0))].1 - 0.1,
            };
            if g.d.distance() > reach {
                walk = (g.d.f[1].x - f.x).signum()
            } else if f.stun == 0 && f.action == IDLE {
                action = Some(id);
                g.approach = None
            }
        }
        if let Some(mut id) = action {
            if id == 0
                && let Some(a) = special
            {
                id = a
            }
            if id == 13 {
                id = if matches!(g.d.f[1].action, 0..=3) {
                    4
                } else {
                    1
                }
            }
            if g.mode != Puzzles || g.d.cine > 0 || g.d.clash > 0 {
                g.d.input(id)
            }
            if g.mode == Page::Help && [0, 1, 2, 4, 5, 3, 8, 7][g.guide] == id {
                g.guide = (g.guide + 1) % 8
            }
        }
    }
    let block =
        keys.pressed(KEYS[g.s.binds[4]]) || held(Pad::RightTrigger) || g.held_button == Some(4);
    g.tick(dt, walk, block)
}
