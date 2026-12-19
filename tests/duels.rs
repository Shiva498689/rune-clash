use rune_clash::*;

fn simulate(duel: &mut Duel, b: &Book, s: &mut Save, n: usize) {
    for _ in 0..n {
        duel.step(b, s, 0., false)
    }
}

#[test]
fn all_puzzles_can_be_won_by_a_starter() {
    let b = book().unwrap();
    assert_eq!(b.puzzles.len(), 30);
    for (i, p) in b.puzzles.iter().enumerate() {
        let mut solved = false;
        'choices: for &first in &p.6 {
            for &second in &p.6 {
                for plan in [vec![first], vec![first, second]] {
                    let mut s = Save::default();
                    let mut d = Duel::new(&b, &s, i % 15, 0, false, 9);
                    d.puzzle = Some(i);
                    d.f[0].x = -1.;
                    d.f[1].x = 1.;
                    d.f[0].heat = p.3;
                    d.f[1].heat = 60;
                    d.delay = p.4;
                    if d.f[0].arm(&plan, p.5, false) {
                        simulate(&mut d, &b, &mut s, 500);
                        if d.won == Some(0) {
                            solved = true;
                            break 'choices;
                        }
                    }
                }
            }
        }
        assert!(solved, "No starter solution for {}", p.0)
    }
}
#[test]
fn either_fighter_can_take_and_return_control() {
    let b = book().unwrap();
    for i in 0..2 {
        let mut s = Save::default();
        let mut d = Duel::new(&b, &s, 0, 0, true, 13);
        d.f[0].x = -0.9;
        d.f[1].x = 0.9;
        d.f[i].heat = 100;
        d.f[i].buffer = Some((7, 8));
        simulate(&mut d, &b, &mut s, 25);
        assert!(d.cine > 0);
        assert_eq!(d.actor, i);
        d.input(1);
        assert!(d.f[0].buffer.is_none());
        simulate(&mut d, &b, &mut s, 210);
        assert_eq!(d.cine, 0);
        assert!(d.f[1 - i].hp < 150);
        d.input(0);
        d.step(&b, &mut s, 0., false);
        assert_eq!(d.f[0].action, 0)
    }
}
#[test]
fn axe_returns_and_rearms() {
    let b = book().unwrap();
    let mut s = Save::default();
    let mut d = Duel::new(&b, &s, 0, 0, true, 1);
    d.input(8);
    simulate(&mut d, &b, &mut s, 70);
    assert!(d.away(0));
    assert!(d.f[1].hp < 150);
    d.input(8);
    simulate(&mut d, &b, &mut s, 80);
    assert!(!d.away(0))
}
#[test]
fn plan_crosses_a_gap_and_yields_to_manual_control() {
    let b = book().unwrap();
    let mut s = Save::default();
    let mut d = Duel::new(&b, &s, 0, 0, true, 1);
    assert!(d.f[0].arm(&[0, 1, 2], 3, false));
    simulate(&mut d, &b, &mut s, 45);
    assert!(d.damage > 0);
    d.input(5);
    assert!(d.f[0].plan.is_empty());
    assert_eq!(d.f[0].cooldown, 240);
    assert!(!d.f[0].arm(&[1], 3, false));
}
#[test]
fn every_weakness_is_reachable() {
    let b = book().unwrap();
    for (i, l) in b.levels.iter().enumerate() {
        let mut s = Save::default();
        let mut d = Duel::new(&b, &s, i, 0, true, 1);
        d.f[0].x = -0.6;
        d.f[1].x = 0.6;
        d.input(l.3);
        simulate(&mut d, &b, &mut s, 55);
        assert!(s.secrets[i], "{}", l.0)
    }
}
