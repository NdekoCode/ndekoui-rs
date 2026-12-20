use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, LinkIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sheet::SheetClose;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipTrigger,
    use_tooltip_handle,
};

use super::motion_parts::Swap;
use super::use_copied::use_copied;

/// What the shared tooltip of the step buttons says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TaskStepHint {
    label: &'static str,
    shortcut: &'static str,
}

const PREVIOUS_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Previous task",
    shortcut: "K",
};

const NEXT_TASK_HINT: TaskStepHint = TaskStepHint {
    label: "Next task",
    shortcut: "J",
};

fn hint_label_of(hint: TaskStepHint) -> impl IntoView {
    view! {
        {hint.label}
        " "
        <Kbd>{hint.shortcut}</Kbd>
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

fn copy_glyph_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="text-success-foreground" /> }.into_any();
    }
    view! { <LinkIcon /> }.into_any()
}

fn place_label_of(position: usize, total: usize) -> String {
    format!("{position} of {total}")
}

/// The drawer's top bar: arrows that walk the list, where the task stands
/// in it, a copy of its link and the close button.
#[component]
pub fn DrawerBar(
    #[prop(into)] position: Signal<usize>,
    #[prop(into)] total: Signal<usize>,
    #[prop(into)] link: Signal<String>,
    on_previous: Callback<()>,
    on_next: Callback<()>,
) -> impl IntoView {
    let copied = use_copied();
    let is_copied = copied.is_copied;
    let is_first = Signal::derive(move || position.get() <= 1);
    let is_last = Signal::derive(move || position.get() >= total.get());
    let step_hint = use_tooltip_handle::<TaskStepHint>();
    let hint = move || {
        let payload = step_hint.payload();
        payload.map(hint_label_of)
    };
    let place_label = move || place_label_of(position.get(), total.get());
    let copy_label = move || copy_label_of(is_copied.get());
    let copy_key = Signal::derive(move || is_copied.get().to_string());
    let copy_glyph = move || copy_glyph_of(is_copied.get());
    let copy_link = move |_: ev::MouseEvent| copied.copy(link.get_untracked());
    let previous = move |_: ev::MouseEvent| on_previous.run(());
    let next = move |_: ev::MouseEvent| on_next.run(());
    let icon_button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let previous_class = icon_button.clone();
    let next_class = icon_button.clone();
    view! {
        <div class="flex h-12 shrink-0 items-center gap-1 px-3">
            <TooltipTrigger
                handle=step_hint
                payload=TooltipPayload::new(PREVIOUS_TASK_HINT)
                close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                class=previous_class
                button_disabled=is_first
                on_click=previous
                attr:aria-label="Previous task"
            >
                <ChevronUpIcon />
            </TooltipTrigger>
            <TooltipTrigger
                handle=step_hint
                payload=TooltipPayload::new(NEXT_TASK_HINT)
                close_delay=TOOLTIP_GLIDE_CLOSE_DELAY
                class=next_class
                button_disabled=is_last
                on_click=next
                attr:aria-label="Next task"
            >
                <ChevronDownIcon />
            </TooltipTrigger>
            <Tooltip handle=step_hint>
                <TooltipContent glide=true>{hint}</TooltipContent>
            </Tooltip>
            <span class="text-muted-foreground ms-1 text-xs tabular-nums">{place_label}</span>
            <div class="ms-auto flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=copy_label
                    on_click=copy_link
                >
                    <Swap swap_key=copy_key>{copy_glyph}</Swap>
                </Button>
                <SheetClose class=icon_button attr:aria-label="Close">
                    <XIcon />
                </SheetClose>
            </div>
        </div>
    }
}
