use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ListChecksIcon, PanelLeftIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::replay_button::ReplayButton;

use super::data::ModelId;
use super::model_picker::ModelPicker;
use super::session::Stage;

fn dot_tone_of(stage: Stage) -> Option<&'static str> {
    match stage {
        Stage::Thinking | Stage::Working | Stage::Answering => Some("bg-info animate-pulse"),
        Stage::Asking => Some("bg-warning"),
        _ => None,
    }
}

fn sidebar_label_of(has_sheet: bool, is_shown: bool) -> &'static str {
    if has_sheet {
        return "Open the chats";
    }
    if is_shown {
        return "Hide the chats";
    }
    "Show the chats"
}

/// A toggle state for the in-page panels; none for a button that opens a
/// sheet.
fn state_unless_sheet(has_sheet: bool, is_shown: bool) -> Option<String> {
    if has_sheet {
        return None;
    }
    Some(is_shown.to_string())
}

fn popup_of(has_sheet: bool) -> Option<&'static str> {
    if has_sheet {
        return Some("dialog");
    }
    None
}

fn details_tone_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground"
}

/// The chat's bar: the chats toggle, the title, the model and the run
/// details toggle, whose dot shows while the run works or waits.
#[component]
pub fn ChatHeader(
    title: &'static str,
    stage: Stage,
    model: ModelId,
    has_sidebar_sheet: bool,
    has_details_sheet: bool,
    is_sidebar_shown: bool,
    is_details_shown: bool,
    can_replay: bool,
    on_toggle_sidebar: EventHandler<()>,
    on_toggle_details: EventHandler<()>,
    on_model_change: EventHandler<ModelId>,
    on_replay: EventHandler<()>,
) -> Element {
    let dot_tone = dot_tone_of(stage);
    let details_class = cn(&["gap-1.5 px-2", details_tone_of(is_details_shown)]);
    rsx! {
        header { class: "flex h-14 shrink-0 items-center gap-1.5 px-3 @xl:px-4",
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                "data-sidebar-toggle": "true",
                aria_label: sidebar_label_of(has_sidebar_sheet, is_sidebar_shown),
                aria_expanded: state_unless_sheet(has_sidebar_sheet, is_sidebar_shown),
                aria_haspopup: popup_of(has_sidebar_sheet),
                onclick: move |_| on_toggle_sidebar.call(()),
                class: "text-muted-foreground",
                PanelLeftIcon {}
            }
            h1 { class: "min-w-0 flex-1 truncate ps-1 text-sm font-medium", "{title}" }
            ReplayButton { is_shown: can_replay, on_replay, label: "Replay" }
            ModelPicker { value: model, on_value_change: on_model_change }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                "data-details-toggle": "true",
                aria_pressed: state_unless_sheet(has_details_sheet, is_details_shown),
                aria_haspopup: popup_of(has_details_sheet),
                onclick: move |_| on_toggle_details.call(()),
                class: details_class,
                ListChecksIcon {}
                span { class: "sr-only @2xl:not-sr-only", "Run details" }
                if let Some(tone) = dot_tone {
                    span {
                        aria_hidden: "true",
                        class: cn(&["size-1.5 shrink-0 rounded-full", tone]),
                    }
                }
            }
        }
    }
}
