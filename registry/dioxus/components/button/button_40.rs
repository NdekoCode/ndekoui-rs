use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

const MERGE_METHODS: [MergeMethod; 3] =
    [MergeMethod::Merge, MergeMethod::Squash, MergeMethod::Rebase];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

struct MergeOption {
    label: &'static str,
    description: &'static str,
}

fn merge_option_of(merge_method: MergeMethod) -> &'static MergeOption {
    match merge_method {
        MergeMethod::Merge => &MergeOption {
            label: "Merge pull request",
            description: "All commits from this branch will be added to the base branch via a merge commit.",
        },
        MergeMethod::Squash => &MergeOption {
            label: "Squash and merge",
            description: "The 6 commits from this branch will be combined into one commit in the base branch.",
        },
        MergeMethod::Rebase => &MergeOption {
            label: "Rebase and merge",
            description: "The 6 commits from this branch will be rebased and added to the base branch.",
        },
    }
}

const SEGMENT: &str = "rounded-none first:rounded-s-full last:rounded-e-full focus-visible:z-10";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn merge_method_text(merge_method: MergeMethod) -> &'static str {
    match merge_method {
        MergeMethod::Merge => "merge",
        MergeMethod::Squash => "squash",
        MergeMethod::Rebase => "rebase",
    }
}

fn merge_method_from_text(text: &str) -> Option<MergeMethod> {
    match text {
        "merge" => Some(MergeMethod::Merge),
        "squash" => Some(MergeMethod::Squash),
        "rebase" => Some(MergeMethod::Rebase),
        _ => None,
    }
}

/// A merge button whose menu picks the method, and the label resizes to the
/// choice.
#[component]
pub fn Button40() -> Element {
    let mut method: Signal<MergeMethod> = use_signal(|| MergeMethod::Merge);
    let should_reduce_motion = use_prefers_reduced_motion();
    let label_variants = label_variants_of(should_reduce_motion());
    let swap = use_swap(&method(), |method: &MergeMethod| *method);
    let swap_rows = swap.rows();
    let class = cn(&[
        &button_variants(ButtonVariant::Default, ButtonSize::Icon),
        SEGMENT,
    ]);
    let value = merge_method_text(method());
    let mut select_method = move |next_method: MergeMethod| method.set(next_method);
    rsx! {
        div { class: "inline-flex -space-x-px",
            Button { class: SEGMENT,
                AnimatedSize {
                    axis: SizeAxis::Width,
                    r#as: AnimatedSizeAs::Span,
                    content_class: "relative flex",
                    for row in swap_rows {
                        SwapRow {
                            key: "{merge_method_text(row.key)}",
                            method: row.item,
                            presence: row.presence,
                            motion: label_variants,
                        }
                    }
                }
            }
            DropdownMenu {
                DropdownMenuTrigger { class, aria_label: "Merge options", ChevronDownIcon {
                } }
                DropdownMenuContent {
                    align: Align::End,
                    side_offset: 4.0,
                    class: "max-w-64 md:max-w-xs",
                    DropdownMenuRadioGroup {
                        value: "{value}",
                        on_value_change: move |value: String| {
                            if let Some(next_method) = merge_method_from_text(&value) {
                                select_method(next_method)
                            }
                        },
                        {
                            MERGE_METHODS
                                .iter()
                                .copied()
                                .map(|value| {
                                    let option = merge_option_of(value);
                                    rsx! {
                                        DropdownMenuRadioItem {
                                            key: "{merge_method_text(value)}",
                                            value: merge_method_text(value),
                                            close_on_click: true,
                                            class: "h-auto items-start py-2",
                                            span { class: "flex flex-col gap-1",
                                                span { class: "font-medium", "{option.label}" }
                                                span { class: "text-muted-foreground text-xs", "{option.description}" }
                                            }
                                        }
                                    }
                                })
                        }
                    }
                }
            }
        }
    }
}

/// One value of the swap, entering and leaving its place.
#[component]
fn SwapRow(method: MergeMethod, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let selected_label = merge_option_of(method).label;
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{selected_label}"
        }
    }
}
