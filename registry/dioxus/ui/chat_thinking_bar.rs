use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_loader::TextLoader;

const THINKING_BAR: &str = "flex w-full items-center justify-between gap-3";
const LABEL_BUTTON: &str = "group/thinking focus-visible:ring-ring/25 -ms-1 inline-flex cursor-pointer items-center gap-0.5 rounded-md px-1 outline-none focus-visible:ring-[3px]";
const CHEVRON: &str =
    "text-muted-foreground group-hover/thinking:text-foreground size-3.5 transition-colors";

#[component]
pub fn ThinkingBar(
    #[props(into)] class: Option<String>,
    #[props(into, default = "Thinking".to_string())] text: String,
    on_stop: Option<EventHandler<()>>,
    #[props(into, default = "Answer now".to_string())] stop_label: String,
    on_click: Option<EventHandler<()>>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[THINKING_BAR, &caller_classes]);

    rsx! {
        div { "data-slot": "thinking-bar", class: classes,
            if let Some(on_click) = on_click {
                button {
                    r#type: "button",
                    onclick: move |_| on_click.call(()),
                    class: LABEL_BUTTON,
                    TextLoader { text: text.clone() }
                    ChevronRightIcon { class: CHEVRON }
                }
            } else {
                TextLoader { text: text.clone() }
            }
            if let Some(on_stop) = on_stop {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_stop.call(()),
                    class: "text-muted-foreground",
                    {stop_label}
                }
            }
        }
    }
}
