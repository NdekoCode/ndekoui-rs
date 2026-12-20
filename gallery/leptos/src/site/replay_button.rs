//! The button that plays an animated example again from its first frame, as
//! `app/_site/replay-button.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::RefreshCwIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[component]
pub fn ReplayButton(#[prop(into)] on_replay: Callback<()>) -> impl IntoView {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, "text-muted-foreground"]);
    let replay = move |_| on_replay.run(());
    view! {
        <Tooltip>
            <TooltipTrigger class=classes on_click=replay attr:aria-label="Replay the animation">
                <RefreshCwIcon />
            </TooltipTrigger>
            <TooltipContent>"Replay"</TooltipContent>
        </Tooltip>
    }
}
