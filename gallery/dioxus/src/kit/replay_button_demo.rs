use dioxus::prelude::*;

use crate::components::ui::replay_button::ReplayButton;

#[component]
pub fn ReplayButtonDemo() -> Element {
    let mut round = use_signal(|| 1_u32);
    let replay = move |()| round += 1;

    rsx! {
        div { class: "flex items-center gap-3 text-[13px]",
            span { class: "text-muted-foreground tabular-nums", "Round {round}" }
            ReplayButton { is_shown: true, on_replay: replay }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        ReplayButtonDemo {}
    }
}
