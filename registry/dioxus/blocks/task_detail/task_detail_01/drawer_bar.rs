use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, LinkIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sheet::SheetClose;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipStore,
    TooltipTrigger, use_tooltip_handle,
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

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

/// The drawer's top bar: arrows that walk the list, where the task stands
/// in it, a copy of its link and the close button.
#[component]
pub fn DrawerBar(
    position: usize,
    total: usize,
    link: String,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    let copied = use_copied();
    let is_copied = (copied.is_copied)();
    let is_first = position <= 1;
    let is_last = position >= total;
    let step_hint = use_tooltip_handle::<TaskStepHint>();
    let hint = step_hint.payload();
    let icon_button = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let copy_link = move |_: MouseEvent| copied.copy(link.clone());
    rsx! {
        div { class: "flex h-12 shrink-0 items-center gap-1 px-3",
            TooltipTrigger {
                handle: TooltipStore::from(step_hint),
                payload: TooltipPayload::new(PREVIOUS_TASK_HINT),
                close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
                class: icon_button.clone(),
                button_disabled: is_first,
                aria_label: "Previous task",
                onclick: move |_| on_previous.call(()),
                ChevronUpIcon {}
            }
            TooltipTrigger {
                handle: TooltipStore::from(step_hint),
                payload: TooltipPayload::new(NEXT_TASK_HINT),
                close_delay: TOOLTIP_GLIDE_CLOSE_DELAY,
                class: icon_button.clone(),
                button_disabled: is_last,
                aria_label: "Next task",
                onclick: move |_| on_next.call(()),
                ChevronDownIcon {}
            }
            Tooltip { handle: TooltipStore::from(step_hint),
                TooltipContent { glide: true,
                    if let Some(hint) = hint {
                        "{hint.label} "
                        Kbd { "{hint.shortcut}" }
                    }
                }
            }
            span { class: "text-muted-foreground ms-1 text-xs tabular-nums", "{position} of {total}" }
            div { class: "ms-auto flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: copy_label_of(is_copied),
                    onclick: copy_link,
                    Swap { swap_key: is_copied.to_string(),
                        if is_copied {
                            CheckIcon { class: "text-success-foreground" }
                        } else {
                            LinkIcon {}
                        }
                    }
                }
                SheetClose { class: icon_button, aria_label: "Close", XIcon {} }
            }
        }
    }
}
