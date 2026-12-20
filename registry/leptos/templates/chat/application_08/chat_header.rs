use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ListChecksIcon, PanelLeftIcon};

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
    #[prop(into)] title: Signal<String>,
    #[prop(into)] stage: Signal<Stage>,
    #[prop(into)] model: Signal<ModelId>,
    #[prop(into)] has_sidebar_sheet: Signal<bool>,
    #[prop(into)] has_details_sheet: Signal<bool>,
    #[prop(into)] is_sidebar_shown: Signal<bool>,
    #[prop(into)] is_details_shown: Signal<bool>,
    #[prop(into)] can_replay: Signal<bool>,
    on_toggle_sidebar: Callback<()>,
    on_toggle_details: Callback<()>,
    on_model_change: Callback<ModelId>,
    on_replay: Callback<()>,
) -> impl IntoView {
    let sidebar_label = move || sidebar_label_of(has_sidebar_sheet.get(), is_sidebar_shown.get());
    let sidebar_expanded =
        move || state_unless_sheet(has_sidebar_sheet.get(), is_sidebar_shown.get());
    let sidebar_popup = move || popup_of(has_sidebar_sheet.get());
    let details_pressed =
        move || state_unless_sheet(has_details_sheet.get(), is_details_shown.get());
    let details_popup = move || popup_of(has_details_sheet.get());
    let details_class = Signal::derive(move || {
        let tone = details_tone_of(is_details_shown.get());
        cn(&["gap-1.5 px-2", tone])
    });
    let dot = move || {
        let tone = dot_tone_of(stage.get())?;
        let class = cn(&["size-1.5 shrink-0 rounded-full", tone]);
        let shown = view! { <span aria-hidden="true" class=class></span> };
        Some(shown)
    };
    view! {
        <header class="flex h-14 shrink-0 items-center gap-1.5 px-3 @xl:px-4">
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:data-sidebar-toggle="true"
                attr:aria-label=sidebar_label
                attr:aria-expanded=sidebar_expanded
                attr:aria-haspopup=sidebar_popup
                on_click=move |_| on_toggle_sidebar.run(())
                class="text-muted-foreground"
            >
                <PanelLeftIcon />
            </Button>
            <h1 class="min-w-0 flex-1 truncate ps-1 text-sm font-medium">{move || title.get()}</h1>
            <ReplayButton is_shown=can_replay on_replay=on_replay label="Replay" />
            <ModelPicker value=model on_value_change=on_model_change />
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:data-details-toggle="true"
                attr:aria-pressed=details_pressed
                attr:aria-haspopup=details_popup
                on_click=move |_| on_toggle_details.run(())
                class=details_class
            >
                <ListChecksIcon />
                <span class="sr-only @2xl:not-sr-only">"Run details"</span>
                {dot}
            </Button>
        </header>
    }
}
