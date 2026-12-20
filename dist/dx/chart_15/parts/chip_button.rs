use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const CHIP: &str = "hairline-ring ring-foreground/12 hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 max-w-full cursor-pointer truncate rounded-full px-2.5 py-1 text-start text-xs outline-none";

const CHIP_MOTION: &str = "transition-[color,background-color,scale] duration-150 ease-(--ease-out-strong) focus-visible:ring-[3px] active:scale-[0.97]";

fn current_of(is_current: Option<bool>) -> &'static str {
    if is_current == Some(true) {
        return "bg-foreground/[0.08] text-foreground";
    }
    "text-muted-foreground"
}

/// A chip that can be the current one says whether it is; any other chip says nothing.
fn pressed_of(is_current: Option<bool>) -> Option<String> {
    let is_current = is_current?;
    Some(is_current.to_string())
}

/// A suggestion or a past entry as a pill: one press puts it to work.
#[component]
pub fn ChipButton(
    on_click: Callback<()>,
    /// Only for a chip that can be the current one, such as a question of the history.
    is_current: Option<bool>,
    children: Element,
) -> Element {
    let classes = cn(&[CHIP, CHIP_MOTION, current_of(is_current)]);
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": pressed_of(is_current),
            onclick: move |_| on_click.call(()),
            class: "{classes}",
            {children}
        }
    }
}
