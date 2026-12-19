use serde::{Deserialize, Serialize};
pub mod combat;
pub use combat::*;
pub type Weapon = (String, f32, i32, i32, String, bool);
pub type Move = (String, i32, i32, i32, i32, i32, i32, f32);
pub type Puzzle = (String, usize, i32, i32, i32, usize, Vec<usize>);
#[derive(Deserialize)]
pub struct Book {
    pub weapons: Vec<Weapon>,
    pub moves: Vec<Move>,
    pub levels: Vec<(String, usize, usize, usize, String)>,
    pub schools: Vec<String>,
    pub arenas: Vec<String>,
    pub costs: [u32; 5],
    pub puzzles: Vec<Puzzle>,
    pub cuts: Vec<(i32, f32)>,
    pub difficulty: [(i32, i32, u32); 4],
}
pub fn book() -> Result<Book, ron::error::SpannedError> {
    ron::from_str(include_str!("../assets/data/game.ron"))
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Save {
    pub save_version: u8,
    pub xp: u32,
    pub iron: u32,
    pub gems: u32,
    pub unlocked: usize,
    pub stars: [u8; 15],
    pub secrets: [bool; 15],
    pub losses: [u8; 15],
    pub tiers: [usize; 8],
    pub runes: [[usize; 2]; 8],
    pub infusion: [usize; 8],
    pub weapon: usize,
    pub school: usize,
    pub difficulty: usize,
    pub pace: usize,
    pub kids: bool,
    pub story: bool,
    pub style: usize,
    pub adaptive: bool,
    pub shake: bool,
    pub sounds: bool,
    pub contrast: bool,
    pub graphics: usize,
    pub target: usize,
    pub quick: [Vec<usize>; 4],
    pub puzzles: [u8; 30],
    pub habits: [[u32; 18]; 18],
    pub binds: Vec<usize>,
    pub brain: usize,
    pub asked: bool,
}
impl Default for Save {
    fn default() -> Self {
        Self {
            save_version: 1,
            xp: 0,
            iron: 0,
            gems: 0,
            unlocked: 0,
            stars: [0; 15],
            secrets: [false; 15],
            losses: [0; 15],
            tiers: [1, 0, 0, 0, 0, 1, 0, 0],
            runes: [[0; 2]; 8],
            infusion: [0; 8],
            weapon: 0,
            school: 0,
            difficulty: 1,
            pace: 1,
            kids: false,
            story: false,
            style: 1,
            adaptive: true,
            shake: true,
            sounds: true,
            contrast: false,
            graphics: 1,
            target: 1,
            quick: [vec![9, 0, 1], vec![11, 4, 2], vec![10, 3], vec![5, 0, 2]],
            puzzles: [0; 30],
            habits: [[0; 18]; 18],
            binds: (0..18).collect(),
            brain: 0,
            asked: false,
        }
    }
}
impl Save {
    pub fn load(raw: &str) -> Result<Self, String> {
        let mut s: Self = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        if s.save_version > 1
            || s.weapon >= 8
            || s.tiers[s.weapon] == 0
            || s.school >= 6
            || s.unlocked >= 15
            || s.difficulty > 3
            || s.pace > 3
            || s.style > 2
            || s.graphics > 3
            || s.target > 5
            || s.brain > 4
            || s.binds.len() != 18
            || s.binds.iter().any(|i| *i >= 36)
            || s.quick.iter().flatten().any(|i| *i >= 18)
            || s.tiers.iter().any(|t| *t > 5)
            || s.infusion.iter().any(|i| *i > 6)
            || s.runes.iter().flatten().any(|i| *i > 4)
        {
            return Err("Unsupported save".into());
        }
        s.save_version = 1;
        Ok(s)
    }
    pub fn limit(&self) -> usize {
        if self.kids && self.xp < 200 {
            2
        } else {
            3 + usize::from(self.xp >= 400) + usize::from(self.runes[self.weapon].contains(&4))
        }
    }
    pub fn upgrade(&mut self, b: &Book, w: usize) -> bool {
        let t = self.tiers[w];
        if t == 5 || self.iron < b.costs[t] {
            return false;
        }
        self.iron -= b.costs[t];
        self.tiers[w] += 1;
        self.weapon = w;
        true
    }
}
mod validator;
pub use validator::{CARDS, allowed};
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration() {
        assert_eq!(
            Save::load(r#"{"save_version":0,"iron":4}"#).unwrap().iron,
            4
        )
    }
    #[test]
    fn recipes() {
        let mut s = Save::default();
        let b = book().unwrap();
        assert!(!s.upgrade(&b, 2));
        s.iron = 2;
        assert!(s.upgrade(&b, 2));
        assert_eq!(s.iron, 0)
    }
    #[test]
    fn plans() {
        let f = Fighter::new(0, 0, 0.);
        for n in 0..10000 {
            let mut p = vec![];
            for k in 0..9 {
                let id = (n * 31 + k * 7 + n / (k + 1)) % 18;
                if allowed(&p, id, &f, 5) {
                    p.push(id)
                }
            }
            assert!(p.len() <= 5 && p.iter().filter(|a| **a == 13).count() <= 1 && !p.contains(&7))
        }
    }
}
