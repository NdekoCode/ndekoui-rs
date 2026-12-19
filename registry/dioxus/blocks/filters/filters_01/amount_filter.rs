use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, XIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::{AMOUNT_BOUNDS, AMOUNT_PRESETS, AmountRange, Invoice};
use super::invoice_model::{
    CURRENCY_FORMAT, CURRENCY_LOCALE, FULL_RANGE, HistogramBin, format_amount, histogram_of,
    invoice_count_label, invoices_in_range, is_full_range, range_label_of, total_of,
};

const THUMB_LABELS: [&str; 2] = ["Lowest amount", "Highest amount"];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: SWAP_SHOWN,
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: FADE_SHOWN,
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const THUMB: &str = concat!(
    "group/thumb relative block size-4 shrink-0 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)] hairline-ring ring-foreground/15 outline-none ",
    "transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) data-dragging:scale-110 ",
    "group-data-gliding/range:transition-[inset-inline-start,scale,box-shadow] group-data-gliding/range:duration-200 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/30",
);

const INDICATOR: &str = concat!(
    "bg-primary rounded-full ",
    "group-data-gliding/range:transition-[inset-inline-start,width] group-data-gliding/range:duration-200 group-data-gliding/range:ease-(--ease-out-strong)",
);

const PRESET: &str = "aria-pressed:bg-primary/10 aria-pressed:text-primary-ink aria-pressed:ring-primary/30 dark:aria-pressed:bg-primary/15";

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

/// The range the slider's values hold: a lone value runs to the maximum.
fn range_of(values: &[f64]) -> AmountRange {
    let start = values.first().copied();
    let start = start.unwrap_or(AMOUNT_BOUNDS.min);
    let end = values.get(1).copied();
    let end = end.unwrap_or(AMOUNT_BOUNDS.max);
    (start, end)
}

fn bar_height_of(bin: HistogramBin) -> String {
    if bin.count == 0 {
        return "2px".to_string();
    }
    let share = bin.share * 100.0;
    let percent = share.max(8.0);
    format!("{percent}%")
}

fn bar_style_of(bin: HistogramBin) -> String {
    let height = bar_height_of(bin);
    format!("height:{height}")
}

fn bar_tone_of(bin: HistogramBin) -> &'static str {
    if bin.is_in_range {
        return "bg-primary";
    }
    "bg-foreground/10"
}

fn bar_class_of(bin: HistogramBin) -> String {
    let tone = bar_tone_of(bin);
    cn(&["flex-1 rounded-[3px] transition-colors duration-150", tone])
}

fn trigger_label_of(range: AmountRange) -> String {
    if is_full_range(range) {
        return "Any amount".to_string();
    }
    range_label_of(range)
}

fn gliding_attribute_of(is_gliding: bool) -> Option<&'static str> {
    if is_gliding {
        return Some("true");
    }
    None
}

fn pressed_text_of(range: AmountRange, draft: AmountRange) -> String {
    let is_current = range == draft;
    is_current.to_string()
}

/// The spread of the invoices' amounts, the bars inside the range lit.
#[component]
fn Histogram(bins: Vec<HistogramBin>) -> Element {
    rsx! {
        div { aria_hidden: "true", class: "flex h-16 items-end gap-0.5",
            for (index, bin) in bins.into_iter().enumerate() {
                span {
                    key: "{index}",
                    style: bar_style_of(bin),
                    class: bar_class_of(bin),
                }
            }
        }
    }
}

/// Built from the slider's parts so the thumbs and the fill can glide to a
/// preset and still follow the pointer without lag.
#[component]
fn RangeSlider(
    value: AmountRange,
    is_gliding: bool,
    on_value_change: EventHandler<AmountRange>,
    on_value_committed: EventHandler<AmountRange>,
) -> Element {
    let minimum_steps = AMOUNT_BOUNDS.min_gap / AMOUNT_BOUNDS.step;
    let (start, end) = value;
    let gliding = gliding_attribute_of(is_gliding);
    let amount_aria_text = use_callback(|(_, value, _): (String, f64, usize)| format_amount(value));
    let change_range = move |next: Vec<f64>| {
        let range = range_of(&next);
        on_value_change.call(range);
    };
    let commit_range = move |next: Vec<f64>| {
        let range = range_of(&next);
        on_value_committed.call(range);
    };
    rsx! {
        SliderPrimitive {
            value: vec![start, end],
            min: AMOUNT_BOUNDS.min,
            max: AMOUNT_BOUNDS.max,
            step: AMOUNT_BOUNDS.step,
            min_steps_between_values: minimum_steps,
            on_value_change: change_range,
            on_value_committed: commit_range,
            class: "group/range w-full",
            "data-gliding": gliding,
            SliderControl { class: "relative flex w-full touch-none items-center py-2 select-none",
                SliderTrack { class: "bg-foreground/10 relative h-1 w-full grow rounded-full",
                    SliderIndicator { class: INDICATOR }
                    for (index, label) in THUMB_LABELS.iter().enumerate() {
                        SliderThumb {
                            key: "{label}",
                            index,
                            aria_label: label.to_string(),
                            value_text: amount_aria_text,
                            class: THUMB,
                        }
                    }
                }
            }
        }
    }
}

/// The common ranges, the one the draft matches pressed.
#[component]
fn PresetList(draft: AmountRange, on_pick: EventHandler<AmountRange>) -> Element {
    rsx! {
        div {
            role: "group",
            aria_label: "Common ranges",
            class: "flex flex-wrap gap-1.5",
            for preset in AMOUNT_PRESETS.iter() {
                Button {
                    key: "{preset.label}",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    aria_pressed: pressed_text_of(preset.range, draft),
                    onclick: move |_| on_pick.call(preset.range),
                    class: PRESET,
                    "{preset.label}"
                }
            }
        }
    }
}

/// Mounted each time the popover opens, so the draft starts from the
/// applied range.
#[component]
fn AmountPanel(
    invoices: Vec<&'static Invoice>,
    value: AmountRange,
    on_value_change: EventHandler<AmountRange>,
) -> Element {
    let mut draft = use_signal(|| value);
    let mut is_gliding = use_signal(|| false);
    let current = draft();
    let bins = histogram_of(&invoices, current);
    let matches = invoices_in_range(&invoices, current);
    let match_count = matches.len();
    let match_value = match_count as f64;
    let match_total = total_of(&matches);
    let count_noun = invoice_count_label(match_count);
    let is_reset = is_full_range(current);
    let draft_label = range_label_of(current);
    let follow_pointer = move |range: AmountRange| {
        is_gliding.set(false);
        draft.set(range);
    };
    let jump_to = use_callback(move |range: AmountRange| {
        is_gliding.set(true);
        draft.set(range);
        on_value_change.call(range);
    });
    let lowest = format_amount(AMOUNT_BOUNDS.min);
    let highest = format_amount(AMOUNT_BOUNDS.max);
    let done_class = button_variants(ButtonVariant::Default, ButtonSize::Sm);
    rsx! {
        div { class: "flex flex-col gap-4",
            div { class: "flex items-baseline justify-between gap-3",
                PopoverTitle { "Amount" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{draft_label}" }
            }
            div { class: "flex flex-col gap-1",
                Histogram { bins }
                RangeSlider {
                    value: current,
                    is_gliding: is_gliding(),
                    on_value_change: follow_pointer,
                    on_value_committed: on_value_change,
                }
                div { class: "text-muted-foreground flex justify-between text-xs tabular-nums",
                    span { "{lowest}" }
                    span { "{highest}" }
                }
            }
            PresetList {
                draft: current,
                on_pick: move |range: AmountRange| jump_to.call(range),
            }
            div { class: "flex items-center gap-2 pt-1",
                p { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs",
                    MotionNumber {
                        value: match_value,
                        class: "text-foreground font-medium",
                    }
                    " {count_noun} · "
                    MotionNumber {
                        value: match_total,
                        locale: CURRENCY_LOCALE,
                        format: CURRENCY_FORMAT,
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: is_reset,
                    onclick: move |_| jump_to.call(FULL_RANGE),
                    "Reset"
                }
                PopoverClose { class: done_class, "Done" }
            }
        }
    }
}

/// One value of the trigger's label, entering and leaving its place.
#[component]
fn LabelRow(label: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "tabular-nums",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
    }
}

/// A trigger that names the applied amount range, a panel to pick it over
/// the invoices' spread, and a button that clears it.
#[component]
pub fn AmountFilter(
    /// The invoices left by the other filters: the histogram draws their
    /// spread.
    invoices: Vec<&'static Invoice>,
    value: AmountRange,
    on_value_change: EventHandler<AmountRange>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let label = trigger_label_of(value);
    let is_filtered = !is_full_range(value);
    let labels = use_swap(&label, String::clone);
    let label_rows = labels.rows();
    let clear = use_presence(is_filtered, variants);
    let outline = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&outline, "gap-1.5 pe-2.5"]);
    rsx! {
        div { class: "flex items-center gap-1",
            Popover {
                PopoverTrigger { class: trigger_class,
                    span { class: "text-muted-foreground", "Amount" }
                    AnimatedSize {
                        r#as: AnimatedSizeAs::Span,
                        axis: SizeAxis::Width,
                        content_class: "relative flex",
                        for row in label_rows {
                            LabelRow {
                                key: "{row.key}",
                                label: row.item,
                                presence: row.presence,
                                motion: variants,
                            }
                        }
                    }
                    ChevronDownIcon { class: "text-muted-foreground size-3.5" }
                }
                PopoverContent { align: Align::Start, class: "w-80",
                    AmountPanel { invoices, value, on_value_change }
                }
            }
            if clear.is_mounted() {
                span {
                    class: "flex",
                    style: clear.style(),
                    "data-ndekoui-presence": clear.mark(),
                    onmounted: move |event| clear.on_mounted(event),
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        aria_label: "Clear the amount filter",
                        onclick: move |_| on_value_change.call(FULL_RANGE),
                        class: "rounded-full",
                        XIcon {}
                    }
                }
            }
        }
    }
}
