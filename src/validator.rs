use super::Fighter;
pub const CARDS: [usize; 16] = [9, 0, 1, 4, 5, 3, 6, 13, 10, 11, 12, 2, 8, 7, 17, 14];
pub fn allowed(p: &[usize], id: usize, f: &Fighter, limit: usize) -> bool {
    if id >= 18
        || p.len() >= limit
        || p.last() == Some(&10) && matches!(id, 0..=2 | 17)
        || id == 13 && p.contains(&13)
    {
        return false;
    }
    let mut heat = f.heat;
    let mut mana = f.mana;
    for &a in p.iter().chain([&id]) {
        if a == 8 && f.w != 0 {
            return false;
        }
        if matches!(a, 3 | 14..=16) {
            mana -= 25
        }
        if matches!(a, 6 | 7 | 16) {
            if f.hot > 0 || f.focus < 2 {
                return false;
            }
            heat -= if a == 6 { 50 } else { 100 }
        }
    }
    f.focus > 0 && heat >= 0 && mana >= 0
}
