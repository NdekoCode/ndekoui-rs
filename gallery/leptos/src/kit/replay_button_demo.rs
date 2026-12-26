use leptos::prelude::*;

use crate::components::ui::replay_button::ReplayButton;

#[component]
pub fn ReplayButtonDemo() -> impl IntoView {
    let round = RwSignal::new(1_u32);
    let replay = move |()| round.update(|current| *current += 1);

    view! {
        <div class="flex items-center gap-3 text-[13px]">
            <span class="text-muted-foreground tabular-nums">"Round " {round}</span>
            <ReplayButton is_shown=true on_replay=replay />
        </div>
    }
}

pub fn render() -> AnyView {
    view! { <ReplayButtonDemo /> }.into_any()
}
