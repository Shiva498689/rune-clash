use super::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/web/ai_bridge.js")]
extern "C" {
    pub fn ai_init(tier: u32);
    pub fn ai_progress() -> String;
    fn ai_decide(payload: &str) -> String;
    pub fn gpu_name() -> String;
}
#[cfg(not(target_arch = "wasm32"))]
pub fn gpu_name() -> String {
    "Desktop".into()
}
#[cfg(not(target_arch = "wasm32"))]
pub fn ai_init(_: u32) {}
#[cfg(not(target_arch = "wasm32"))]
pub fn ai_progress() -> String {
    "Local tactics".into()
}
#[cfg(not(target_arch = "wasm32"))]
fn ai_decide(_: &str) -> String {
    String::new()
}
#[cfg(target_arch = "wasm32")]
fn storage() -> std::result::Result<web_sys::Storage, String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .ok_or_else(|| "Storage unavailable".into())
}
pub fn load() -> (Save, String) {
    #[cfg(target_arch = "wasm32")]
    let raw = storage().and_then(|v| {
        v.get_item("rune_clash_1")
            .map_err(|_| "Save unavailable".to_string())
    });
    #[cfg(not(target_arch = "wasm32"))]
    let raw: std::result::Result<Option<String>, String> =
        Ok(std::fs::read_to_string(".local/save.json").ok());
    match raw.and_then(|x| x.map(|t| Save::load(&t)).transpose()) {
        Ok(x) => (x.unwrap_or_default(), String::new()),
        Err(e) => (Save::default(), e),
    }
}
pub fn save(s: &Save) -> std::result::Result<(), String> {
    let raw = serde_json::to_string(s).map_err(|e| e.to_string())?;
    #[cfg(target_arch = "wasm32")]
    return storage()?
        .set_item("rune_clash_1", &raw)
        .map_err(|_| "Save failed".into());
    #[cfg(not(target_arch = "wasm32"))]
    std::fs::create_dir_all(".local")
        .and_then(|_| std::fs::write(".local/save.json", raw))
        .map_err(|e| e.to_string())
}
pub fn start_puzzle() -> Option<usize> {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window()?
        .location()
        .search()
        .ok()?
        .strip_prefix("?start=puzzle-")?
        .parse::<usize>()
        .ok()?
        .checked_sub(1);
    #[cfg(not(target_arch = "wasm32"))]
    None
}
pub fn open_guide() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web_sys::window().is_some_and(|w| w.location().set_href("./guide/").is_ok());
    #[cfg(not(target_arch = "wasm32"))]
    false
}
pub fn failure(msg: &str) {
    eprintln!("{msg}");
    #[cfg(target_arch = "wasm32")]
    if let Some(e) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id("loading"))
    {
        e.set_text_content(Some(msg))
    }
}
impl Game {
    pub fn think(&mut self) {
        let d = &mut self.d;
        if d.ticks < self.request {
            return;
        }
        self.request = d.ticks + [180, 145, 100, 60][self.s.difficulty];
        let l = &self.book.levels[d.level];
        let c = &d.f[1];
        let choices: Vec<_> = [
            vec![9, 0, 1],
            vec![4, 1],
            vec![10, 3],
            vec![11, 13, 2],
            vec![9, 17],
            vec![5, 6],
            vec![9, 7],
            vec![8, 0],
            vec![12, 2],
        ]
        .into_iter()
        .filter(|p| {
            p.iter()
                .enumerate()
                .all(|(i, &id)| allowed(&p[..i], id, c, self.s.limit()))
        })
        .map(|p| p.iter().map(usize::to_string).collect::<Vec<_>>().join("-"))
        .collect();
        if choices.is_empty() {
            return;
        }
        let names = self
            .book
            .moves
            .iter()
            .enumerate()
            .map(|(i, m)| format!("{i}={}", m.0))
            .collect::<Vec<_>>()
            .join(",");
        let hp = [d.f[0].hp, c.hp];
        let prompt = serde_json::json!({"system":format!("You are {}, {} with {}. Pick a legal sequence to win. Level {}. Counter repeated openers. {}. Return only JSON. /no_think",l.0,l.4,self.book.weapons[c.w].0,d.level+1,names),
 "state":format!("player/you hp {hp:?}, range {:.1}, mana {}, heat {}, recent {:?}, opponent moves {:?}",d.distance(),c.mana,c.heat,d.history.iter().rev().take(5).collect::<Vec<_>>(),d.freq),
 "schema":{"type":"object","properties":{"p":{"type":"string","enum":choices}},"required":["p"],"additionalProperties":false}});
        let answer = ai_decide(&prompt.to_string());
        if self
            .baseline
            .iter()
            .zip(hp)
            .all(|(x, y)| (x - y).abs() < 38)
            && choices.contains(&answer)
        {
            d.next = answer.split('-').filter_map(|v| v.parse().ok()).collect()
        }
        self.baseline = hp;
    }
}
