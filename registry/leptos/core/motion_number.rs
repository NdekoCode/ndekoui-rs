use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    CubicBezier, NumberSlot, NumberSlotContent, NumberTrend, NumberTrendState, PresenceMode,
    PresenceMotion, PresenceRow, Target, Transition, is_drawn, number_slots, number_structure,
    strip_text, use_digit_wheel, use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::use_prefers_reduced_motion;

const SLIDE: Transition = Transition::spring(0.5, 0.0);

const FADE_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: Transition = Transition::tween(0.2, FADE_EASE);

const FADE_OUT: Transition = Transition::tween(0.12, FADE_EASE);

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// A slot fades in when it appears and out when it leaves.
const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

/// Under reduced motion, a slot shows and goes at once.
const INSTANT_FADE: PresenceMotion = PresenceMotion {
    transition: Transition::Instant,
    exit_transition: Transition::Instant,
    ..FADE
};

const ROOT_CLASS: &str = "inline-flex items-baseline whitespace-nowrap tabular-nums";

const SLOTS_CLASS: &str = "relative inline-flex items-baseline whitespace-pre";

const DIGIT_CLASS: &str = "relative inline-flex overflow-y-clip";

const STRIP_CLASS: &str = "absolute inset-x-0 top-0 text-center whitespace-pre transition-transform duration-500 ease-[cubic-bezier(0.23,1,0.32,1)] motion-reduce:transition-none";

/// What the number draws: its slots, its prefix and suffix, and their
/// layout, which changes only when one of them appears or leaves.
#[derive(Clone, Debug, PartialEq)]
struct Drawing {
    slots: Vec<NumberSlot>,
    prefix: Option<String>,
    suffix: Option<String>,
    layout: String,
}

/// What each slot reads from the number.
#[derive(Clone, Copy)]
struct NumberParts {
    shown: RwSignal<Drawing>,
    trend: Signal<NumberTrend>,
    should_reduce_motion: Signal<bool>,
}

fn formatter_of(locale: Option<NumberLocale>, format: Option<NumberFormatOptions>) -> NumberFormat {
    let locale = locale.unwrap_or_default();
    let options = format.unwrap_or_default();
    let formatter = NumberFormat::new(locale, &options);
    formatter.unwrap_or_else(|error| panic!("MotionNumber's format is invalid: {error}"))
}

/// A prefix or suffix when it holds some text.
fn drawn_text_of(text: Option<String>) -> Option<String> {
    let is_shown = is_drawn(text.as_deref());
    if !is_shown {
        return None;
    }
    text
}

fn drawing_of(
    formatter: &NumberFormat,
    value: f64,
    prefix: Option<String>,
    suffix: Option<String>,
) -> Drawing {
    let parts = formatter.format_to_parts(value);
    let slots = number_slots(&parts);
    let prefix = drawn_text_of(prefix);
    let suffix = drawn_text_of(suffix);
    let layout = number_structure(&slots, prefix.as_deref(), suffix.as_deref());
    Drawing {
        slots,
        prefix,
        suffix,
        layout,
    }
}

/// The value as screen readers hear it, prefix and suffix included.
fn spoken_value_of(
    formatter: &NumberFormat,
    value: f64,
    prefix: Option<String>,
    suffix: Option<String>,
) -> String {
    let formatted = formatter.format(value);
    let prefix = prefix.unwrap_or_default();
    let suffix = suffix.unwrap_or_default();
    format!("{prefix}{formatted}{suffix}")
}

/// The trend once the number has seen `value`, as the component updates
/// its state while it renders.
fn next_trend_state(last: Option<&NumberTrendState>, value: f64) -> NumberTrendState {
    let Some(last) = last else {
        return NumberTrendState::first(value);
    };
    let mut next = *last;
    next.follow(value);
    next
}

fn key_of_slot(slot: &NumberSlot) -> String {
    slot.key.clone()
}

/// What the slot keyed `key` draws now, if the number still has it.
fn content_of_key(slots: &[NumberSlot], key: &str) -> Option<NumberSlotContent> {
    let slot = slots.iter().find(|slot| slot.key == key);
    let slot = slot?;
    let content = slot.content.clone();
    Some(content)
}

/// What a slot draws: the number's content for its key, or, once its key
/// has gone, what it drew last.
fn next_content(
    last: Option<&NumberSlotContent>,
    current: Option<NumberSlotContent>,
    first: &NumberSlotContent,
) -> NumberSlotContent {
    if let Some(current) = current {
        return current;
    }
    if let Some(last) = last {
        return last.clone();
    }
    first.clone()
}

fn digit_of(content: &NumberSlotContent) -> u8 {
    match content {
        NumberSlotContent::Digit { digit, .. } => *digit,
        NumberSlotContent::Symbol(_) => 0,
    }
}

fn glyph_of(content: &NumberSlotContent) -> String {
    match content {
        NumberSlotContent::Digit { glyph, .. } => glyph.to_string(),
        NumberSlotContent::Symbol(text) => text.clone(),
    }
}

fn slot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return INSTANT_FADE;
    }
    FADE
}

fn affix_view(text: String) -> impl IntoView {
    view! { <span>{text}</span> }
}

/// A number whose digits roll to each new value, each on its own wheel, up
/// when the value grows and down when it falls. Digits that appear or
/// leave fade, and the others slide to their new places. Screen readers
/// hear the whole value once, and under reduced motion the digits change
/// at once.
#[component]
pub fn MotionNumber(
    /// The number to show.
    #[prop(into)]
    value: Signal<f64>,
    /// The locale the number is written for: `NumberLocale::EnUs` when
    /// left out.
    #[prop(into, optional)]
    locale: MaybeProp<NumberLocale>,
    /// How the number is written, as `Intl.NumberFormat`'s options. Options
    /// `Intl.NumberFormat` refuses, such as a minimum above the maximum,
    /// stop the app, as React's `RangeError` does.
    #[prop(into, optional)]
    format: MaybeProp<NumberFormatOptions>,
    /// Text drawn before the number, such as `+`.
    #[prop(into, optional)]
    prefix: MaybeProp<String>,
    /// Text drawn after the number, such as ` seats`.
    #[prop(into, optional)]
    suffix: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let formatter = Memo::new(move |_| formatter_of(locale.get(), format.get()));
    let trend_state = Memo::new(move |last: Option<&NumberTrendState>| {
        let current_value = value.get();
        next_trend_state(last, current_value)
    });
    let trend = Signal::derive(move || trend_state.with(NumberTrendState::trend));
    let drawing = Memo::new(move |_| {
        let current_value = value.get();
        let current_prefix = prefix.get();
        let current_suffix = suffix.get();
        formatter
            .with(|formatter| drawing_of(formatter, current_value, current_prefix, current_suffix))
    });
    let shown = RwSignal::new(drawing.get_untracked());
    let slide = use_layout_slide();
    // Effects run after mount, and never on the server. The slots slide
    // only when one of them appears or leaves, measured before the page
    // shows the new ones.
    Effect::new(move |_| {
        let next = drawing.get();
        let is_shown = shown.with_untracked(|shown| *shown == next);
        if is_shown {
            return;
        }
        let has_moved = shown.with_untracked(|shown| shown.layout != next.layout);
        if has_moved {
            let reduce = should_reduce_motion.get_untracked();
            slide.slide_on_change(SLIDE, reduce);
        }
        shown.set(next);
    });
    let slots = Signal::derive(move || shown.with(|shown| shown.slots.clone()));
    let list = use_presence_list(slots, key_of_slot, PresenceMode::PopLayout);
    let shown_prefix = Memo::new(move |_| shown.with(|shown| shown.prefix.clone()));
    let shown_suffix = Memo::new(move |_| shown.with(|shown| shown.suffix.clone()));
    let parts = NumberParts {
        shown,
        trend,
        should_reduce_motion,
    };
    let spoken_value = move || {
        let current_value = value.get();
        let current_prefix = prefix.get();
        let current_suffix = suffix.get();
        formatter.with(|formatter| {
            spoken_value_of(formatter, current_value, current_prefix, current_suffix)
        })
    };
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };

    view! {
        <span class=root_class>
            <span class="sr-only">{spoken_value}</span>
            <span aria-hidden="true" class=SLOTS_CLASS node_ref=slide.node()>
                {move || shown_prefix.get().map(affix_view)}
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <SlotView slot_key=row.key item=row.item presence=row.presence parts=parts />
                </For>
                {move || shown_suffix.get().map(affix_view)}
            </span>
        </span>
    }
}

/// One place of the number: a digit on its wheel, or a symbol. It fades
/// in when it appears and out when it leaves.
#[component]
fn SlotView(
    slot_key: String,
    item: NumberSlot,
    presence: PresenceRow,
    parts: NumberParts,
) -> impl IntoView {
    let reduce = parts.should_reduce_motion;
    let motion = Signal::derive(move || slot_motion_of(reduce.get()));
    let presence = use_row_presence(presence, motion);
    let first = item.content.clone();
    let content = Memo::new(move |last: Option<&NumberSlotContent>| {
        let current = parts
            .shown
            .with(|shown| content_of_key(&shown.slots, &slot_key));
        next_content(last, current, &first)
    });
    let glyph = Signal::derive(move || content.with(glyph_of));
    let is_digit = matches!(item.content, NumberSlotContent::Digit { .. });
    if !is_digit {
        return view! {
            <span style=move || presence.style() node_ref=presence.node()>
                {glyph}
            </span>
        }
        .into_any();
    }
    let digit = Signal::derive(move || content.with(digit_of));

    view! {
        <span class=DIGIT_CLASS style=move || presence.style() node_ref=presence.node()>
            <DigitWheel
                digit=digit
                glyph=glyph
                trend=parts.trend
                should_reduce_motion=parts.should_reduce_motion
            />
        </span>
    }
    .into_any()
}

/// A digit on its wheel. The hidden glyph gives the slot its size, and the
/// strip above it shows the digit.
#[component]
fn DigitWheel(
    digit: Signal<u8>,
    glyph: Signal<String>,
    trend: Signal<NumberTrend>,
    should_reduce_motion: Signal<bool>,
) -> impl IntoView {
    let wheel = use_digit_wheel(digit, trend, should_reduce_motion);

    view! {
        <span class="invisible">{glyph}</span>
        <span
            node_ref=wheel.node()
            on:transitionend=move |event| wheel.settle(&event)
            style=wheel.resting_style()
            class=STRIP_CLASS
        >
            {strip_text()}
        </span>
    }
}
