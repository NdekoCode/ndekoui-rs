use dioxus::prelude::*;

const SCROLL_TO_TARGET: &str = r#"
const id = await dioxus.recv();
const target = document.getElementById(id);
target?.scrollIntoView({ behavior: "instant" });
"#;

fn fragment_of(route: &str) -> Option<&str> {
    let (_, fragment) = route.split_once('#')?;
    if fragment.is_empty() {
        return None;
    }
    Some(fragment)
}

async fn scroll_to_target(id: String) {
    let scroll = document::eval(SCROLL_TO_TARGET);
    let _ = scroll.send(id);
    let _ = scroll.await;
}

pub fn use_scroll_to_named_target() {
    let route = history().current_route();
    let named_target = fragment_of(&route);
    let named_target = named_target.map(String::from);
    use_effect(move || {
        let Some(id) = named_target.clone() else {
            return;
        };
        spawn(scroll_to_target(id));
    });
}
