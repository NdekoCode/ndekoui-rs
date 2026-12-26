use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::focus_trap::FocusGuard;
use crate::id::use_id;
use crate::time::wait_ms;

const SCRIPT: &str = include_str!("portal.js");
const NODE_SLOT: &str = "__NODE__";
const CONTAINER_SLOT: &str = "__CONTAINER__";
const OWNER_STYLE: &str = "clip-path:inset(50%);position:fixed;top:0;left:0";

async fn remove_left_node(id: String) {
    wait_ms(0).await;
    let source = format!("document.getElementById(\"{id}\")?.remove();");
    document::eval(&source);
}

#[component]
pub fn Portal(
    #[props(default)] guards: bool,
    owner_role: Option<&'static str>,
    container: Option<String>,
    children: Element,
) -> Element {
    let id = use_id();
    let mut is_mounted = use_signal(|| false);
    use_effect(move || {
        is_mounted.set(true);
    });
    let left = id.clone();
    use_drop(move || {
        spawn_forever(remove_left_node(left));
    });
    let has_mounted = is_mounted();
    if !has_mounted {
        return rsx! {};
    }
    let chosen = container.unwrap_or_default();
    let source = SCRIPT.replace(NODE_SLOT, &id);
    let source = source.replace(CONTAINER_SLOT, &chosen);
    let move_node = move |_| {
        document::eval(&source);
    };
    let anchor = String::new();
    let owned = id.clone();
    rsx! {
        {anchor.clone()}
        if guards {
            FocusGuard { outside: true }
            span { role: owner_role, "aria-owns": owned, style: OWNER_STYLE }
            FocusGuard { outside: true }
        }
        div { id, "data-base-ui-portal": "", onmounted: move_node, {children} }
        {anchor}
    }
}
