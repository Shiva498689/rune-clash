use super::*;
use crate::coaching::{PACE, describe};
fn hovered(g: &Game) -> Option<usize> {
    g.widgets
        .iter()
        .find(|w| w.id.is_some() && w.contains(g.mouse))
        .and_then(|w| w.id)
}
fn enabled(g: &Game, id: usize) -> bool {
    let f = &g.d.f[0];
    match id {
        3 | 14 | 15 => f.mana >= 25,
        6 => f.heat >= 50 && f.hot == 0,
        7 => f.heat >= 100 && f.hot == 0,
        8 => f.w == 0,
        16 => f.heat >= 100 && f.hot == 0 && f.mana >= 25,
        23 => f.focus > 0,
        24 => g.can_plan(),
        30..=33 => g.can_plan() && g.s.style != 0,
        _ => true,
    }
}
pub(super) fn draw(u: &mut Ui, g: &Game) {
    let d = &g.d;
    let f = &d.f[0];
    let h = hovered(g);
    u.2 = if h.is_some() { g.cursor } else { usize::MAX };
    if g.mouse_plan {
        u.rect(118., 150., 1044., 540., INK);
        u.txt(
            150.,
            169.,
            980.,
            27.,
            GOLD,
            "Battle plan    /    Time paused",
        );
        let (tip, recommended) = g.suggestion();
        u.txt(140., 216., 1000., 18., ICE, tip);
        u.txt(
            140.,
            249.,
            1000.,
            16.,
            WHITE,
            format!("Suggested    {}", strip(&recommended, &g.book)),
        );
        for (i, &id) in CARDS.iter().enumerate() {
            let x = 153. + (i % 4) as f32 * 246.;
            let y = 292. + (i / 4) as f32 * 52.;
            let label = match id {
                3 => "Cast   25 MP",
                6 => "Skill   50 Heat",
                7 => "Super   100 Heat",
                8 if d.away(0) => "Recall",
                14 => "Burst   25 MP",
                13 => "If attacked",
                _ => &g.book.moves[id].0,
            };
            u.button(g.legal_card(id).then_some(id), [x, y, 235., 45.], label)
        }
        let max = if let Some(n) = d.puzzle {
            g.s.limit().min(g.book.puzzles[n].5)
        } else {
            g.s.limit()
        };
        u.txt(
            135.,
            510.,
            1010.,
            16.,
            DIM,
            if let Some(id @ 0..=17) = h {
                describe(id)
            } else {
                "Pick cards in order, or use the suggestion. Click Run plan when ready."
            },
        );
        u.rect(153., 547., 973., 53., PANEL);
        u.txt(
            153.,
            559.,
            973.,
            20.,
            GOLD,
            format!(
                "Your plan   {}/{}    {}",
                g.plan.len(),
                max,
                strip(&g.plan, &g.book)
            ),
        );
        for (id, x, w, label) in [
            (36, 153., 246., "Use suggestion"),
            (34, 409., 128., "Undo"),
            (35, 547., 128., "Clear"),
            (38, 685., 158., "Back"),
            (37, 853., 273., "Run plan  >"),
        ] {
            let on = match id {
                34 | 35 | 37 => !g.plan.is_empty(),
                36 => !recommended.is_empty(),
                _ => true,
            };
            u.button(on.then_some(id), [x, 617., w, 50.], label);
        }
        return;
    }
    if d.cine > 0 || d.clash > 0 || d.won.is_some() {
        return;
    }
    u.rect(12., 529., 1256., 183., INK);
    let tip = if g.ready {
        "Time is paused. Click a move to start or choose Plan for help.".into()
    } else if let Some(id) = h {
        if (30..=33).contains(&id) {
            strip(&g.s.quick[id - 30], &g.book)
        } else {
            describe(id).into()
        }
    } else if !f.trace.is_empty() {
        format!("Executing   {}", strip(&f.trace, &g.book))
    } else if let Some(id) = g.approach {
        format!("Moving into range for {}", g.book.moves[id].0)
    } else {
        g.suggestion().0.to_owned()
    };
    u.txt(23., 541., 860., 16., ICE, tip);
    u.txt(
        889.,
        541.,
        365.,
        15.,
        GOLD,
        format!(
            "Mana {}    Stamina {}    Heat {}",
            f.mana, f.stamina, f.heat
        ),
    );
    if d.puzzle.is_none() {
        let ids = [
            20, 21, 22, 4, 5, 0, 1, 2, 17, 8, 3, 14, 15, 16, 11, 12, 13, 6, 7, 23,
        ];
        for (i, id) in ids.into_iter().enumerate() {
            let x = 24. + (i % 10) as f32 * 124.;
            let y = 573. + (i / 10) as f32 * 45.;
            let label = match id {
                20 => "< Left",
                21 => "Right >",
                22 => "Jump",
                4 => "Guard",
                8 if d.away(0) => "Recall",
                8 => "Throw",
                13 => "Counter",
                23 => "Insight",
                _ => &g.book.moves[id].0,
            };
            u.button(enabled(g, id).then_some(id), [x, y, 116., 39.], label);
            if matches!(id, 0..=2 | 4 | 5 | 20 | 21 | 22) {
                u.rect(x, y + 37., 116., 2., if id <= 2 { GOLD } else { ICE })
            }
        }
        for i in 0..4 {
            u.button(
                enabled(g, 30 + i).then_some(30 + i),
                [24. + i as f32 * 117., 664., 109., 39.],
                format!("Quick {}", i + 1),
            )
        }
    } else {
        u.txt(
            54.,
            583.,
            1160.,
            23.,
            WHITE,
            "Click Plan to pick a sequence. Win in one plan.",
        );
        u.txt(
            54.,
            620.,
            1160.,
            18.,
            ICE,
            "You can take as long as you need before clicking Run plan.",
        );
    }
    let plan = if f.cooldown > 0 {
        format!("Plan  {:.1}s", f.cooldown as f32 / 60.)
    } else {
        "Plan  +".into()
    };
    u.button(enabled(g, 24).then_some(24), [492., 664., 204., 39.], plan);
    u.btn(26, 706., 661., 194., format!("Speed  {}", PACE[g.s.pace]));
    if d.training {
        u.btn(27, 910., 661., 156., "Hitboxes")
    } else if g.ready && d.puzzle.is_none() {
        u.btn(29, 910., 661., 156., "Start")
    } else {
        u.txt(910., 675., 156., 12., DIM, &g.brain)
    }
    u.btn(25, 1076., 661., 176., "Pause")
}
