use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::ui::chat_motion::Swap;
use crate::components::ui::switch::Switch;

use super::comparison::filter_summary_of;

/// The Only differences switch, with a line that says what it hides.
#[component]
pub fn DifferencesSwitch(
    is_on: bool,
    on_change: EventHandler<bool>,
    #[props(into)] class: Option<String>,
) -> Element {
    let summary = filter_summary_of(is_on);
    let caller = class.unwrap_or_default();
    let classes = cn(&["flex flex-col gap-1.5", &caller]);
    rsx! {
        div { class: classes,
            label { class: "flex w-fit cursor-pointer items-center gap-2.5 text-[13px] font-medium",
                Switch { checked: is_on, on_checked_change: on_change }
                "Only differences"
            }
            p { class: "text-muted-foreground text-xs text-pretty",
                Swap { swap_key: summary.clone(), "{summary}" }
            }
        }
    }
}
