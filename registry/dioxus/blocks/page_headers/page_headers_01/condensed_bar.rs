use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::PencilIcon;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chip::Chip;

const BAR: &str = "bg-background hairline-b border-border absolute inset-x-0 top-0 transition-[translate,opacity] duration-200 ease-(--ease-out-strong)";

const SHOWN: &str = "translate-y-0 opacity-100";

const HIDDEN: &str = "-translate-y-full opacity-0";

fn place_of(is_shown: bool) -> &'static str {
    if is_shown {
        return SHOWN;
    }
    HIDDEN
}

/// `aria-hidden` as React writes it: `"true"` while the bar is away, or no attribute.
fn hidden_of(is_shown: bool) -> Option<&'static str> {
    if is_shown {
        return None;
    }
    Some("true")
}

/// The bar that takes the header's place once the title has scrolled under it: the title, the
/// status, Edit and a line for the tasks done. Away, it leaves the tab order.
#[component]
pub fn CondensedBar(
    is_shown: bool,
    title: String,
    status_label: &'static str,
    status_color: &'static str,
    progress: f64,
    on_edit: EventHandler<()>,
) -> Element {
    let progress_style = format!("transform:scaleX({progress})");
    let place = place_of(is_shown);
    let bar_class = cn(&[BAR, place]);
    let is_away = !is_shown;
    let hidden = hidden_of(is_shown);
    rsx! {
        div { inert: is_away, "aria-hidden": hidden, class: bar_class,
            div { class: "mx-auto flex h-12 max-w-5xl items-center gap-3 px-4 @2xl:px-8",
                p { class: "min-w-0 truncate text-sm font-semibold", "{title}" }
                Chip { color: status_color, "{status_label}" }
                span { class: "flex-1" }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_edit.call(()),
                    PencilIcon {}
                    "Edit"
                }
            }
            span {
                aria_hidden: "true",
                style: progress_style,
                class: "bg-primary absolute inset-x-0 bottom-0 h-0.5 origin-left",
            }
        }
    }
}
