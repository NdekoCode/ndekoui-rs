use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon, PauseIcon, PlayIcon};
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsList as TabsListPrimitive, TabsTab as TabsTabPrimitive,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::{SLIDES, Slide};

const TAB: &str = "group/dot focus-visible:ring-ring focus-visible:ring-offset-background flex h-8 cursor-pointer items-center rounded-full px-1 outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const TRACK: &str = "bg-foreground/15 group-hover/dot:bg-foreground/25 group-data-active/dot:bg-foreground/20 relative h-1 w-6 overflow-hidden rounded-full transition-colors duration-150";

const FILL: &str = "bg-foreground absolute inset-0 origin-left rounded-full";

fn rotation_label_of(is_rotating: bool) -> &'static str {
    if is_rotating {
        return "Pause the quotes";
    }
    "Play the quotes"
}

/// While the quotes turn, the bar of the current one fills from empty; at rest it is full.
fn fill_style_of(is_rotating: bool) -> &'static str {
    if is_rotating {
        return "transform: scaleX(0)";
    }
    "transform: scaleX(1)"
}

fn is_slide_id(value: &str) -> bool {
    SLIDES.iter().any(|slide| slide.id == value)
}

fn tab_label_of(position: usize, slide: &Slide) -> String {
    let count = SLIDES.len();
    format!("Quote {position} of {count}, {}", slide.person.name)
}

/// Play or Pause, the previous and next quote, and a dot per quote whose bar fills with the time
/// the current one has left. The fill is found inside the tab by the slide clock.
#[component]
pub fn CarouselControls(
    active_id: &'static str,
    is_rotating: bool,
    tab_id_base: String,
    panel_id: String,
    on_pick: EventHandler<String>,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
    on_toggle_rotation: EventHandler<()>,
) -> Element {
    let pick_tab = move |value: String| {
        if is_slide_id(&value) {
            on_pick.call(value);
        }
    };
    let swap_key = is_rotating.to_string();
    let rotation_label = rotation_label_of(is_rotating);
    let fill_style = fill_style_of(is_rotating);
    rsx! {
        div { class: "flex items-center gap-1",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: rotation_label,
                onclick: move |_| on_toggle_rotation.call(()),
                class: "text-muted-foreground",
                Swap { swap_key,
                    if is_rotating {
                        PauseIcon {}
                    }
                    if !is_rotating {
                        PlayIcon {}
                    }
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                aria_label: "Show the previous quote",
                onclick: move |_| on_previous.call(()),
                ChevronLeftIcon {}
            }
            TabsPrimitive { value: active_id, on_value_change: pick_tab,
                TabsListPrimitive {
                    activate_on_focus: true,
                    aria_label: "Choose a quote",
                    class: "flex items-center px-1",
                    for (index, slide) in SLIDES.iter().enumerate() {
                        TabsTabPrimitive {
                            key: "{slide.id}",
                            value: slide.id,
                            id: tab_id_of(&tab_id_base, slide.id),
                            aria_controls: "{panel_id}",
                            aria_label: tab_label_of(index + 1, slide),
                            class: TAB,
                            span { class: TRACK,
                                if slide.id == active_id {
                                    span { style: fill_style, class: FILL }
                                }
                            }
                        }
                    }
                }
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::IconSm,
                aria_label: "Show the next quote",
                onclick: move |_| on_next.call(()),
                ChevronRightIcon {}
            }
        }
    }
}

pub fn tab_id_of(base: &str, slide_id: &str) -> String {
    format!("{base}-tab-{slide_id}")
}
