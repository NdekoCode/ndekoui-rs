//! The button that plays an animated example again from its first frame, as
//! `app/_site/replay-button.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::RefreshCwIcon;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[component]
pub fn ReplayButton(on_replay: EventHandler<()>) -> Element {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, "text-muted-foreground"]);
    rsx! {
        Tooltip {
            TooltipTrigger {
                class: classes,
                onclick: move |_| on_replay.call(()),
                "aria-label": "Replay the animation",
                RefreshCwIcon {}
            }
            TooltipContent { "Replay" }
        }
    }
}
