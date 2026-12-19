use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const TOGGLE_LABELS: [&str; 2] = ["Read more", "Show less"];

const BIO: &str = "text-muted-foreground text-[13px] leading-5 text-pretty";

const TOGGLE: &str = "-mx-1 h-6 px-1 text-[13px]";

fn toggle_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Show less";
    }
    "Read more"
}

fn clamp_of(is_open: bool) -> &'static str {
    if is_open {
        return "line-clamp-none";
    }
    "line-clamp-3"
}

/// A bio cut to three lines, with Read more when the cut hides something.
/// Each resize measures it again; while it is open there is nothing to
/// measure, so the last answer stands.
#[component]
pub fn MemberBio(
    name: &'static str,
    bio: &'static str,
    is_open: bool,
    is_pressed: bool,
    on_toggle: EventHandler<()>,
) -> Element {
    let bio_id = use_id();
    let mut text_node = use_signal(|| None::<Rc<MountedData>>);
    let mut can_expand = use_signal(|| true);
    let measure = move |event: ResizeEvent| {
        if is_open {
            return;
        }
        let Some(node) = text_node() else {
            return;
        };
        let Ok(border_box) = event.get_border_box_size() else {
            return;
        };
        let client_height = border_box.height;
        spawn(async move {
            let Ok(scroll) = node.get_scroll_size().await else {
                return;
            };
            let is_cut = scroll.height > client_height;
            can_expand.set(is_cut);
        });
    };
    let shows_toggle = can_expand() || is_open;
    let text_class = cn(&[BIO, clamp_of(is_open)]);
    let toggle_class = cn(&[TOGGLE, pressed_quiet_of(is_pressed)]);
    let labels = TOGGLE_LABELS.iter().map(|label| label.to_string());
    let labels: Vec<String> = labels.collect();
    rsx! {
        div { class: "flex flex-col items-start gap-1",
            AnimatedSize { class: "w-full",
                p {
                    id: "{bio_id}",
                    class: text_class,
                    onmounted: move |mounted| text_node.set(Some(mounted.data())),
                    onresize: measure,
                    "{bio}"
                }
            }
            if shows_toggle {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Link,
                    size: ButtonSize::Sm,
                    aria_expanded: "{is_open}",
                    aria_controls: "{bio_id}",
                    onclick: move |_| on_toggle.call(()),
                    class: toggle_class,
                    WordRoll { text: toggle_label_of(is_open), labels }
                    span { class: "sr-only", " about {name}" }
                }
            }
        }
    }
}
