use leptos::prelude::*;
use ndekoui_leptos::icons::RotateCcwIcon;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const LABEL: &str = "Replay the run";

#[component]
pub fn ReplayButton(
    #[prop(into)] is_shown: Signal<bool>,
    #[prop(into)] on_replay: Callback<()>,
    #[prop(into, default = String::from(LABEL).into())] label: Signal<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let presence = use_presence(is_shown, motion);
    let replay = move |_| on_replay.run(());

    view! {
        <Show when=move || presence.is_mounted()>
            <span class="inline-flex" style=move || presence.style() node_ref=presence.node()>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=replay
                    class="text-muted-foreground"
                >
                    <RotateCcwIcon />
                    {label}
                </Button>
            </span>
        </Show>
    }
}
