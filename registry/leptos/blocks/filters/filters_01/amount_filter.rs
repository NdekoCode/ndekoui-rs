use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, XIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::slider::{
    Slider as SliderPrimitive, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::{AMOUNT_BOUNDS, AMOUNT_PRESETS, AmountRange, HISTOGRAM_BIN_COUNT, Invoice};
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

fn bin_at(bins: &[HistogramBin], index: usize) -> HistogramBin {
    let found = bins.get(index).copied();
    found.unwrap_or_default()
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
fn Histogram(#[prop(into)] bins: Signal<Vec<HistogramBin>>) -> impl IntoView {
    let bars = (0..HISTOGRAM_BIN_COUNT).map(move |index| {
        let bin = move || bins.with(|bins| bin_at(bins, index));
        view! { <span style=move || bar_style_of(bin()) class=move || bar_class_of(bin()) /> }
    });
    let bars = bars.collect_view();
    view! {
        <div aria-hidden="true" class="flex h-16 items-end gap-0.5">
            {bars}
        </div>
    }
}

/// Built from the slider's parts so the thumbs and the fill can glide to a
/// preset and still follow the pointer without lag.
#[component]
fn RangeSlider(
    #[prop(into)] value: Signal<AmountRange>,
    #[prop(into)] is_gliding: Signal<bool>,
    #[prop(into)] on_value_change: Callback<AmountRange>,
    #[prop(into)] on_value_committed: Callback<AmountRange>,
) -> impl IntoView {
    let minimum_steps = AMOUNT_BOUNDS.min_gap / AMOUNT_BOUNDS.step;
    let values = Signal::derive(move || {
        let (start, end) = value.get();
        vec![start, end]
    });
    let gliding = move || gliding_attribute_of(is_gliding.get());
    let amount_aria_text =
        Callback::new(|(_, value, _): (String, f64, usize)| format_amount(value));
    let change_range = move |next: Vec<f64>| {
        let range = range_of(&next);
        on_value_change.run(range);
    };
    let commit_range = move |next: Vec<f64>| {
        let range = range_of(&next);
        on_value_committed.run(range);
    };
    // Drawn inside the slider, which gives the thumbs their context.
    let thumbs = move || {
        let thumbs = THUMB_LABELS.iter().enumerate().map(move |(index, label)| {
            view! {
                <SliderThumb
                    index=index
                    aria_label=label.to_string()
                    value_text=amount_aria_text
                    class=THUMB
                />
            }
        });
        thumbs.collect_view()
    };
    view! {
        <SliderPrimitive
            value=values
            min=AMOUNT_BOUNDS.min
            max=AMOUNT_BOUNDS.max
            step=AMOUNT_BOUNDS.step
            min_steps_between_values=minimum_steps
            on_value_change=change_range
            on_value_committed=commit_range
            attr:data-gliding=gliding
            class="group/range w-full"
        >
            <SliderControl class="relative flex w-full touch-none items-center py-2 select-none">
                <SliderTrack class="bg-foreground/10 relative h-1 w-full grow rounded-full">
                    <SliderIndicator class=INDICATOR />
                    {thumbs}
                </SliderTrack>
            </SliderControl>
        </SliderPrimitive>
    }
}

/// The common ranges, the one the draft matches pressed.
#[component]
fn PresetList(
    #[prop(into)] draft: Signal<AmountRange>,
    #[prop(into)] on_pick: Callback<AmountRange>,
) -> impl IntoView {
    let presets = AMOUNT_PRESETS.iter().map(move |preset| {
        let is_pressed = move || pressed_text_of(preset.range, draft.get());
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                attr:aria-pressed=is_pressed
                on_click=move |_| on_pick.run(preset.range)
                class=PRESET
            >
                {preset.label}
            </Button>
        }
    });
    let presets = presets.collect_view();
    view! {
        <div role="group" aria-label="Common ranges" class="flex flex-wrap gap-1.5">
            {presets}
        </div>
    }
}

/// Mounted each time the popover opens, so the draft starts from the
/// applied range.
#[component]
fn AmountPanel(
    #[prop(into)] invoices: Signal<Vec<&'static Invoice>>,
    #[prop(into)] value: Signal<AmountRange>,
    #[prop(into)] on_value_change: Callback<AmountRange>,
) -> impl IntoView {
    let draft = RwSignal::new(value.get_untracked());
    let is_gliding = RwSignal::new(false);
    let bins = Signal::derive(move || {
        let range = draft.get();
        invoices.with(|invoices| histogram_of(invoices, range))
    });
    let matches = Memo::new(move |_| {
        let range = draft.get();
        invoices.with(|invoices| invoices_in_range(invoices, range))
    });
    let match_count = Signal::derive(move || matches.with(Vec::len));
    let match_value = Signal::derive(move || match_count.get() as f64);
    let match_total = Signal::derive(move || matches.with(|matches| total_of(matches)));
    let count_noun = move || invoice_count_label(match_count.get());
    let is_reset = Signal::derive(move || is_full_range(draft.get()));
    let draft_label = move || range_label_of(draft.get());
    let follow_pointer = Callback::new(move |range: AmountRange| {
        is_gliding.set(false);
        draft.set(range);
    });
    let jump_to = Callback::new(move |range: AmountRange| {
        is_gliding.set(true);
        draft.set(range);
        on_value_change.run(range);
    });
    let reset = move |_: ev::MouseEvent| jump_to.run(FULL_RANGE);
    let lowest = format_amount(AMOUNT_BOUNDS.min);
    let highest = format_amount(AMOUNT_BOUNDS.max);
    let done_class = button_variants(ButtonVariant::Default, ButtonSize::Sm);
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-baseline justify-between gap-3">
                <PopoverTitle>"Amount"</PopoverTitle>
                <span class="text-muted-foreground text-xs tabular-nums">{draft_label}</span>
            </div>
            <div class="flex flex-col gap-1">
                <Histogram bins=bins />
                <RangeSlider
                    value=draft
                    is_gliding=is_gliding
                    on_value_change=follow_pointer
                    on_value_committed=on_value_change
                />
                <div class="text-muted-foreground flex justify-between text-xs tabular-nums">
                    <span>{lowest}</span>
                    <span>{highest}</span>
                </div>
            </div>
            <PresetList draft=draft on_pick=jump_to />
            <div class="flex items-center gap-2 pt-1">
                <p class="text-muted-foreground min-w-0 flex-1 truncate text-xs">
                    <MotionNumber value=match_value class="text-foreground font-medium" />
                    " "
                    {count_noun}
                    " · "
                    <MotionNumber
                        value=match_total
                        locale=CURRENCY_LOCALE
                        format=CURRENCY_FORMAT
                    />
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=is_reset
                    on_click=reset
                >
                    "Reset"
                </Button>
                <PopoverClose class=done_class>"Done"</PopoverClose>
            </div>
        </div>
    }
}

/// One value of the trigger's label, entering and leaving its place.
#[component]
fn LabelRow(label: String, presence: PresenceRow, motion: Signal<PresenceMotion>) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="tabular-nums" style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// A trigger that names the applied amount range, a panel to pick it over
/// the invoices' spread, and a button that clears it.
#[component]
pub fn AmountFilter(
    /// The invoices left by the other filters: the histogram draws their
    /// spread.
    #[prop(into)]
    invoices: Signal<Vec<&'static Invoice>>,
    #[prop(into)] value: Signal<AmountRange>,
    #[prop(into)] on_value_change: Callback<AmountRange>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let label = Signal::derive(move || trigger_label_of(value.get()));
    let is_filtered = Signal::derive(move || !is_full_range(value.get()));
    let labels = use_swap(label, String::clone);
    let clear = use_presence(is_filtered, variants);
    let outline = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&outline, "gap-1.5 pe-2.5"]);
    let clear_amount = move |_: ev::MouseEvent| on_value_change.run(FULL_RANGE);
    view! {
        <div class="flex items-center gap-1">
            <Popover>
                <PopoverTrigger class=trigger_class>
                    <span class="text-muted-foreground">"Amount"</span>
                    <AnimatedSize
                        r#as=AnimatedSizeAs::Span
                        axis=SizeAxis::Width
                        content_class="relative flex"
                    >
                        <For each=move || labels.rows() key=|row| row.key.clone() let:row>
                            <LabelRow label=row.item presence=row.presence motion=variants />
                        </For>
                    </AnimatedSize>
                    <ChevronDownIcon class="text-muted-foreground size-3.5" />
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-80">
                    <AmountPanel invoices=invoices value=value on_value_change=on_value_change />
                </PopoverContent>
            </Popover>
            <Show when=move || clear.is_mounted()>
                <span class="flex" style=move || clear.style() node_ref=clear.node()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Clear the amount filter"
                        on_click=clear_amount
                        class="rounded-full"
                    >
                        <XIcon />
                    </Button>
                </span>
            </Show>
        </div>
    }
}
