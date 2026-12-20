use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowLeftIcon, CheckIcon, ChevronDownIcon, ChevronUpIcon, CopyIcon, EllipsisIcon, GitForkIcon,
    LinkIcon, StarIcon,
};
use ndekoui_dioxus::position::Align;

use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, Tooltip, TooltipContent, TooltipPayload, TooltipStore,
    TooltipTrigger, use_tooltip_handle,
};

use super::data::TaskDetail;
use super::detail_model::{current_user, key_of, task_url_of};
use super::motion_parts::Swap;
use super::task_glyphs::IssueTypeGem;
use super::use_copied::{copy_with_toast, use_copied};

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

/// How many words of the title the branch name keeps.
const BRANCH_WORDS: usize = 5;

fn is_slug_char(character: char) -> bool {
    let is_letter = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    is_letter || is_digit
}

fn is_slug_split(character: char) -> bool {
    !is_slug_char(character)
}

/// The title's first words, lowercase and joined by dashes.
fn slug_of(title: &str) -> String {
    let lowered = title.to_lowercase();
    let pieces = lowered.split(is_slug_split);
    let words = pieces.filter(|word| !word.is_empty());
    let first_words = words.take(BRANCH_WORDS);
    let first_words: Vec<&str> = first_words.collect();
    first_words.join("-")
}

/// The git branch for the task: its owner, key and title.
fn branch_name_of(task: &TaskDetail) -> String {
    let owner = current_user().id;
    let key = key_of(task.number);
    let lowered_key = key.to_lowercase();
    let slug = slug_of(task.title);
    format!("{owner}/{lowered_key}-{slug}")
}

/// The task's key, which says "Copied" for a moment once copied.
#[component]
fn NumberLabel(is_copied: bool, label: String) -> Element {
    rsx! {
        AnimatedSize { axis: SizeAxis::Width,
            Swap { swap_key: is_copied.to_string(),
                if is_copied {
                    span { "Copied" }
                } else {
                    span { class: "tabular-nums", "{label}" }
                }
            }
        }
    }
}

fn favourite_label_of(is_favourite: bool) -> &'static str {
    if is_favourite {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn star_stroke_of(is_favourite: bool) -> f64 {
    if is_favourite {
        return 2.25;
    }
    1.75
}

fn star_class_of(is_favourite: bool) -> String {
    if is_favourite {
        return "text-warning".to_string();
    }
    String::new()
}

fn link_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Link copied";
    }
    "Copy link"
}

/// The page's top bar: the way back, the task's type, key and parent,
/// where it stands in the list, arrows that walk it, a favourite star, a
/// copy of its link and a menu of other copies.
#[component]
pub fn PageBand(
    task: TaskDetail,
    position: usize,
    total: usize,
    is_favourite: bool,
    on_toggle_favourite: EventHandler<()>,
    on_previous: EventHandler<()>,
    on_next: EventHandler<()>,
) -> Element {
    let number_copy = use_copied();
    let link_copy = use_copied();
    let is_number_copied = (number_copy.is_copied)();
    let is_link_copied = (link_copy.is_copied)();
    let key = key_of(task.number);
    let link = task_url_of(task.number);
    let branch = branch_name_of(&task);
    let is_first = position <= 1;
    let is_last = position >= total;
    let step_hint = use_tooltip_handle::<TaskStepHint>();
    let hint = step_hint.payload();
    let ghost_class = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let icon_button = cn(&[&ghost_class]);
    let copy_number_label = format!("Copy {key}");
    let copy_number = {
        let copied_key = key.clone();
        move |_: MouseEvent| number_copy.copy(copied_key.clone())
    };
    let copy_link = {
        let copied_link = link.clone();
        move |_: MouseEvent| link_copy.copy(copied_link.clone())
    };
    let copy_id_from_menu = {
        let copied_key = key.clone();
        move |_: MouseEvent| {
            let confirmation = format!("{copied_key} copied");
            copy_with_toast(copied_key.clone(), confirmation);
        }
    };
    let copy_link_from_menu = move |_: MouseEvent| {
        copy_with_toast(link.clone(), "Link copied".to_string());
    };
    let copy_branch_from_menu = move |_: MouseEvent| {
        copy_with_toast(branch.clone(), "Branch name copied".to_string());
    };
    rsx! {
        div { class: "hairline-b border-border flex h-11 shrink-0 items-center gap-1 px-2 sm:px-3",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                href: "#",
                aria_label: "Back to tasks",
                ArrowLeftIcon {}
            }
            IssueTypeGem { kind: task.kind, class: "ms-1" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                aria_label: copy_number_label,
                onclick: copy_number,
                class: "px-2 text-[13px]",
                NumberLabel { is_copied: is_number_copied, label: key.clone() }
            }
            if let Some(parent) = task.parent {
                span { class: "text-muted-foreground hidden min-w-0 items-center gap-1.5 text-[13px] @2xl:flex",
                    span { aria_hidden: "true", "/" }
                    span { class: "shrink-0 tabular-nums", "{key_of(parent.number)}" }
                    span { class: "truncate", "{parent.title}" }
                }
            }
            div { class: "ms-auto flex shrink-0 items-center gap-1",
                span { class: "text-muted-foreground me-1 text-xs tabular-nums", "{position} / {total}" }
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
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: favourite_label_of(is_favourite),
                    aria_pressed: "{is_favourite}",
                    onclick: move |_| on_toggle_favourite.call(()),
                    Swap { swap_key: is_favourite.to_string(),
                        StarIcon {
                            class: star_class_of(is_favourite),
                            stroke_width: star_stroke_of(is_favourite),
                        }
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: link_label_of(is_link_copied),
                    onclick: copy_link,
                    Swap { swap_key: is_link_copied.to_string(),
                        if is_link_copied {
                            CheckIcon { class: "text-success-foreground" }
                        } else {
                            LinkIcon {}
                        }
                    }
                }
                DropdownMenu {
                    DropdownMenuTrigger { class: icon_button, aria_label: "More actions", EllipsisIcon {} }
                    DropdownMenuContent { align: Align::End, class: "w-52",
                        DropdownMenuItem { onclick: copy_id_from_menu,
                            CopyIcon {}
                            "Copy ID"
                        }
                        DropdownMenuItem { onclick: copy_link_from_menu,
                            LinkIcon {}
                            "Copy link"
                        }
                        DropdownMenuItem { onclick: copy_branch_from_menu,
                            GitForkIcon {}
                            "Copy branch name"
                        }
                    }
                }
            }
        }
    }
}
