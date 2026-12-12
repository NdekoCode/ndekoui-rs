use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowUpIcon;

use crate::components::lib::demonstration::pressed_solid_of;

const FIELD_CLASS: &str = "bg-card hairline-ring ring-border flex h-10 items-center gap-2 rounded-xl ps-3.5 pe-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

const LINE_CLASS: &str = "min-w-0 flex-1 truncate text-[13px] leading-5 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) data-[sent=true]:-translate-y-2 data-[sent=true]:opacity-0";

const SEND_CLASS: &str = "bg-primary text-primary-foreground flex size-7 shrink-0 items-center justify-center rounded-full transition-[scale,background-color] duration-150 ease-(--ease-out-strong)";

/// The drawing of a prompt field for a scene: a line that a script types,
/// and a send key it presses.
#[component]
pub fn PromptField(
    typed: String,
    /// Shows the caret after the text.
    is_typing: bool,
    /// Holds the send key down.
    is_sending: bool,
    /// The line leaves upwards, as a request that has just been sent.
    #[props(default)]
    is_sent: bool,
    /// A new key starts the next line in place, so it does not come back
    /// down the way the last one left.
    #[props(default)]
    line_key: usize,
) -> Element {
    let pressed = pressed_solid_of(is_sending);
    let send_class = cn(&[SEND_CLASS, pressed]);
    // A keyed list of one line: a new key makes a new line, as React
    // mounts a new element for a new `key`.
    let lines = std::iter::once(line_key);
    rsx! {
        div { class: FIELD_CLASS,
            for key in lines {
                p {
                    key: "{key}",
                    "data-sent": is_sent.to_string(),
                    class: LINE_CLASS,
                    "{typed}"
                    if is_typing {
                        span { class: "bg-foreground ms-px inline-block h-4 w-px align-text-bottom" }
                    }
                }
            }
            span { class: send_class,
                ArrowUpIcon { class: "size-4" }
            }
        }
    }
}
