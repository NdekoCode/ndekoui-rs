use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon, ThumbsUpIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_message::MessageActions;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::Feedback;
use super::use_copied::{CopyStatus, use_copied};

const ACTION_BUTTON: &str =
    "text-muted-foreground aria-pressed:bg-foreground/[0.06] aria-pressed:text-foreground";

fn copy_tooltip_of(status: CopyStatus) -> &'static str {
    match status {
        CopyStatus::Idle => "Copy",
        CopyStatus::Copied => "Copied",
        CopyStatus::Failed => "Couldn’t copy, select the text instead",
    }
}

fn toggled(current: Option<Feedback>, choice: Feedback) -> Option<Feedback> {
    if current == Some(choice) {
        return None;
    }
    Some(choice)
}

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
}

/// An icon action under a reply, its tooltip and its accessible name
/// saying what it does.
#[component]
fn ActionButton(
    #[prop(into)] tooltip: MaybeProp<String>,
    #[prop(into, optional)] pressed: MaybeProp<bool>,
    on_press: Callback<()>,
    children: Children,
) -> impl IntoView {
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let classes = cn(&[&look, ACTION_BUTTON]);
    let label = move || tooltip.get();
    let tooltip_text = move || tooltip.get();
    let is_pressed = move || pressed.get().map(|is_pressed| is_pressed.to_string());
    let press = move |_| on_press.run(());
    view! {
        <Tooltip>
            <TooltipTrigger
                class=classes
                on_click=press
                attr:aria-label=label
                attr:aria-pressed=is_pressed
            >
                {children()}
            </TooltipTrigger>
            <TooltipContent>{tooltip_text}</TooltipContent>
        </Tooltip>
    }
}

/// Copy the reply, or say whether it helped.
#[component]
pub fn ReplyActions(
    text: Signal<String>,
    feedback: Signal<Option<Feedback>>,
    on_feedback: Callback<Option<Feedback>>,
) -> impl IntoView {
    let copied = use_copied();
    let status = copied.status;
    let is_copied = Signal::derive(move || status.get() == CopyStatus::Copied);
    let is_helpful = Signal::derive(move || feedback.get() == Some(Feedback::Helpful));
    let is_not_helpful = Signal::derive(move || feedback.get() == Some(Feedback::NotHelpful));
    let tooltip = Signal::derive(move || copy_tooltip_of(status.get()).to_string());
    let copy_key = Signal::derive(move || is_copied.get().to_string());
    let copy_glyph = move || copy_glyph_of(is_copied.get());
    let copy_reply = Callback::new(move |()| copied.copy(text.get_untracked()));
    let mark_helpful = Callback::new(move |()| {
        let next = toggled(feedback.get_untracked(), Feedback::Helpful);
        on_feedback.run(next);
    });
    let mark_not_helpful = Callback::new(move |()| {
        let next = toggled(feedback.get_untracked(), Feedback::NotHelpful);
        on_feedback.run(next);
    });
    view! {
        <MessageActions class="-ms-1.5">
            <ActionButton tooltip=tooltip on_press=copy_reply>
                <Swap swap_key=copy_key>{copy_glyph}</Swap>
            </ActionButton>
            <ActionButton tooltip="Helpful" pressed=is_helpful on_press=mark_helpful>
                <ThumbsUpIcon class="size-3.5" />
            </ActionButton>
            <ActionButton tooltip="Not helpful" pressed=is_not_helpful on_press=mark_not_helpful>
                <ThumbsUpIcon class="size-3.5 rotate-180" />
            </ActionButton>
        </MessageActions>
    }
}
