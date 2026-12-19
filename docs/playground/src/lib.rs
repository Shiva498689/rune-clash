use std::cell::RefCell;
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Element, Event};
#[path = "../../../src/validator.rs"]
mod validator;
struct Fighter {
    w: usize,
    focus: i32,
    heat: i32,
    hot: i32,
    mana: i32,
}
thread_local! {static PLAN:RefCell<Vec<usize>>=const{RefCell::new(Vec::new())};static DRAG:RefCell<usize>=const{RefCell::new(0)};}
const MOVES: [&str; 18] = [
    "Light",
    "Heavy",
    "Kick",
    "Cast",
    "Guard",
    "Dodge",
    "Skill",
    "Super",
    "Throw",
    "Advance",
    "Retreat",
    "Bait",
    "Feint",
    "If attack",
    "Burst",
    "Enchant",
    "Ultimate",
    "Grab",
];
fn get(id: &str) -> Option<Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}
fn on(el: &Element, name: &str, handler: impl FnMut(Event) + 'static) {
    let cb = Closure::wrap(Box::new(handler) as Box<dyn FnMut(Event)>);
    if el
        .add_event_listener_with_callback(name, cb.as_ref().unchecked_ref())
        .is_ok()
    {
        cb.forget()
    }
}
fn legal(p: &[usize], a: usize) -> bool {
    validator::allowed(
        p,
        a,
        &Fighter {
            w: 0,
            focus: 3,
            heat: 100,
            hot: 0,
            mana: 50,
        },
        3,
    )
}
fn edit(id: usize) {
    PLAN.with_borrow_mut(|p|{
 if id==99{p.clear()}else if legal(p,id){p.push(id)}
 for &a in &validator::CARDS{if let Some(btn)=get(&format!("a{a}")){if legal(p,a){let _=btn.remove_attribute("disabled");}else{let _=btn.set_attribute("disabled","");}}}
 if let Some(strip)=get("strip"){strip.set_text_content(Some(&if p.is_empty(){"Drop a card here or click one above".into()}else{p.iter().map(|&i|MOVES[i]).collect::<Vec<_>>().join("  →  ")}))}
 if let Some(stage)=get("stage"){
 let mut x=55;
 let mut points=vec![x.to_string()];let mut angles=vec!["0".to_string()];
 for &a in p.iter(){x=match a{9=>205,10|5=>55,0..=2|6|7|17=>215,_=>x};points.push(x.to_string());angles.push(match a{0..=3|6..=8|17=>"-95",4|13=>"-150",_=>"30"}.into())}
 points.push("55".into());angles.push("0".into());
 let person=r#"<circle cy="-50" r="10"/><path d="M0 -40V-15L-16 0 M0 -15L16 0 M0 -31L-14 -25"/>"#;
 stage.set_inner_html(&format!(r##"<svg viewBox="0 0 390 100" stroke-width="5" fill="none" stroke-linecap="round"><path d="M12 84H378" stroke="#596582"/><g transform="translate(265,80)" stroke="#ff806c">{person}</g><g stroke="#57c6bb" transform="translate(0 80)"><animateTransform attributeName="transform" type="translate" values="{}" dur="3s" repeatCount="indefinite"/>{person}<g transform="translate(0,-32)"><path d="M0 0V38" stroke="#deb06c"><animateTransform attributeName="transform" type="rotate" values="{}" dur="3s" repeatCount="indefinite"/></path></g></g></svg>"##,points.iter().map(|x|format!("{x} 80")).collect::<Vec<_>>().join(";"),angles.join(";")))
 }
 })
}
#[wasm_bindgen(start)]
pub fn begin() {
    if let Some(deck) = get("deck") {
        deck.set_inner_html(
            &validator::CARDS
                .iter()
                .map(|&i| {
                    format!(
                        r#"<button draggable="true" id="a{i}">{}</button>"#,
                        MOVES[i]
                    )
                })
                .collect::<String>(),
        );
        for a in validator::CARDS {
            if let Some(el) = get(&format!("a{a}")) {
                on(&el, "click", move |_| edit(a));
                on(&el, "dragstart", move |_| DRAG.set(a))
            }
        }
        if let Some(drop) = get("strip") {
            on(&drop, "dragover", |e| e.prevent_default());
            on(&drop, "drop", |e| {
                e.prevent_default();
                edit(DRAG.with_borrow(|n| *n))
            })
        }
        if let Some(el) = get("clear") {
            on(&el, "click", |_| edit(99))
        }
        edit(99)
    }
    for (n, text) in [
        "Rush breaks a patient guard with a grab.",
        "Wait lets you see through a trick.",
        "Trick draws out a rush. Dodge, then hit back.",
    ]
    .iter()
    .enumerate()
    {
        if let Some(el) = get(&format!("tri{n}")) {
            on(&el, "click", move |_| {
                if let Some(out) = get("answer") {
                    out.set_text_content(Some(text))
                }
            })
        }
    }
    let keys = [
        ("j", "West", "Light"),
        ("k", "North", "Heavy"),
        ("l", "South", "Kick"),
        ("u", "East", "Cast"),
        ("i", "RB", "Guard"),
        (" ", "LT", "Dodge"),
        ("o", "RT", "Skill"),
        ("p", "Select", "Super"),
        ("r", "LS", "Throw"),
        ("Tab", "LB", "Plan"),
    ];
    if let Some(el) = get("keys") {
        el.set_inner_html(
            &keys
                .iter()
                .enumerate()
                .map(|(i, (key, pad, _))| {
                    format!(
                        "<button id='key{i}'>{} / {pad}</button>",
                        if *key == " " {
                            "Space".into()
                        } else {
                            key.to_uppercase()
                        }
                    )
                })
                .collect::<String>(),
        );
        for (i, (_, _, name)) in keys.iter().copied().enumerate() {
            if let Some(btn) = get(&format!("key{i}")) {
                on(&btn, "click", move |_| {
                    if let Some(e) = get("action") {
                        e.set_text_content(Some(name))
                    }
                })
            }
        }
        if let Some(root) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.document_element())
        {
            on(&root, "keydown", move |e| {
                if let Some(key) = e.dyn_ref::<web_sys::KeyboardEvent>()
                    && let Some((_, _, name)) = keys.iter().find(|(k, _, _)| key.key() == *k)
                    && let Some(out) = get("action")
                {
                    out.set_text_content(Some(name))
                }
            })
        }
    }
}
