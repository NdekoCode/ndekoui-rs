use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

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

#[derive(Clone)]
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

fn segment_look() -> Look {
    Look::new()
        .rounded_none()
        .first(|look| look.rounded_l(theme().radius_md))
        .last(|look| look.rounded_r(theme().radius_md))
        .focus_visible(|look| look.z(10))
}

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

pub struct Button40 {
    key: Key,
}

component!(Button40);
ndekoui_gpui::default_new!(Button40);

#[allow(dead_code)]
impl Button40 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button40 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let method: Signal<MergeMethod> = use_signal(window, cx, || MergeMethod::Merge);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let label_variants = label_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &method(), |method: &MergeMethod| *method);
        let swap_rows = swap.rows();
        let look = cn([
            button_variants(ButtonVariant::Default, ButtonSize::Icon),
            segment_look(),
        ]);
        let value = merge_method_text(method());
        let select_method = move |next_method: MergeMethod| method.set(next_method);
        div()
            .look(
                Look::new()
                    .flex()
                    .children_look(|look| look.not_first(|look| look.ml_neg_px())),
            )
            .child(
                Button::new().look(segment_look()).child(
                    AnimatedSize::new()
                        .axis(SizeAxis::Width)
                        .r#as(AnimatedSizeAs::Span)
                        .content_look(Look::new().relative().flex())
                        .children(swap_rows.into_iter().map(|row| {
                            SwapRow::new(row.item, row.presence, label_variants)
                                .key(merge_method_text(row.key))
                        })),
                ),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(look)
                            .aria_label("Merge options")
                            .child(ChevronDownIcon::new()),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().max_w_64().md(|look| look.max_w_80()))
                            .align(Align::End)
                            .side_offset(4.0)
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(value)
                                    .on_value_change(move |value: String| {
                                        if let Some(next_method) = merge_method_from_text(&value) {
                                            select_method(next_method)
                                        }
                                    })
                                    .children(MERGE_METHODS.iter().copied().map(|value| {
                                        let option = merge_option_of(value);
                                        DropdownMenuRadioItem::new()
                                            .key(merge_method_text(value))
                                            .look(Look::new().h_auto().items_start().py_2())
                                            .value(merge_method_text(value))
                                            .close_on_click(true)
                                            .child(
                                                div()
                                                    .look(Look::new().flex().flex_col().gap_1())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().font_weight(
                                                                    FontWeight::MEDIUM,
                                                                ),
                                                            )
                                                            .child(option.label),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(option.description),
                                                    ),
                                            )
                                            .into_any_element()
                                    })),
                            ),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    method: MergeMethod,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(method: MergeMethod, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            method,
            presence,
            motion,
        }
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            method,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let selected_label = merge_option_of(method).label;
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(selected_label)
            .carried(presence)
    }
}
