use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    CubicBezier, NumberSlot, NumberSlotContent, NumberTrend, NumberTrendState, PresenceMode,
    PresenceMotion, PresenceRow, Target, Transition, is_drawn, number_slots, number_structure,
    strip_text, use_digit_wheel, use_layout_slide, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn formatter_of(locale: NumberLocale, format: &NumberFormatOptions) -> NumberFormat {
    let formatter = NumberFormat::new(locale, format);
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

/// The value as screen readers hear it, prefix and suffix included.
fn spoken_value_of(formatted: &str, prefix: Option<&str>, suffix: Option<&str>) -> String {
    let prefix = prefix.unwrap_or_default();
    let suffix = suffix.unwrap_or_default();
    format!("{prefix}{formatted}{suffix}")
}

fn key_of_slot(slot: &NumberSlot) -> String {
    slot.key.clone()
}

fn slot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return INSTANT_FADE;
    }
    FADE
}

/// A number whose digits roll to each new value, each on its own wheel, up
/// when the value grows and down when it falls. Digits that appear or
/// leave fade, and the others slide to their new places. Screen readers
/// hear the whole value once, and under reduced motion the digits change
/// at once.
#[component]
pub fn MotionNumber(
    /// The number to show.
    value: f64,
    /// The locale the number is written for: `NumberLocale::EnUs` when
    /// left out.
    #[props(default)]
    locale: NumberLocale,
    /// How the number is written, as `Intl.NumberFormat`'s options. Options
    /// `Intl.NumberFormat` refuses, such as a minimum above the maximum,
    /// stop the app, as React's `RangeError` does.
    #[props(default)]
    format: NumberFormatOptions,
    /// Text drawn before the number, such as `+`.
    #[props(into)]
    prefix: Option<String>,
    /// Text drawn after the number, such as ` seats`.
    #[props(into)]
    suffix: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let mut trend_state = use_hook(|| CopyValue::new(NumberTrendState::first(value)));
    // The trend follows the value while the number renders, as the component
    // updates its state during render.
    trend_state.write().follow(value);
    let trend = trend_state.read().trend();
    let formatter = formatter_of(locale, &format);
    let parts = formatter.format_to_parts(value);
    let slots = number_slots(&parts);
    let prefix = drawn_text_of(prefix);
    let suffix = drawn_text_of(suffix);
    let layout = number_structure(&slots, prefix.as_deref(), suffix.as_deref());
    let slide = use_layout_slide();
    // Before the list pops its leaving slots, so the slide reads where
    // every slot stood.
    slide.follow(&layout, &SLIDE, reduces_motion);
    let list = use_presence_list(&slots, key_of_slot, PresenceMode::PopLayout);
    let rows = list.rows();
    let formatted = formatter.format(value);
    let spoken_value = spoken_value_of(&formatted, prefix.as_deref(), suffix.as_deref());
    let motion = slot_motion_of(reduces_motion);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        span { class: root_class,
            span { class: "sr-only", "{spoken_value}" }
            span {
                "aria-hidden": "true",
                class: SLOTS_CLASS,
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                if let Some(prefix) = prefix {
                    span { "{prefix}" }
                }
                for row in rows {
                    Slot {
                        key: "{row.key}",
                        slot: row.item,
                        presence: row.presence,
                        motion,
                        trend,
                        should_reduce_motion: reduces_motion,
                    }
                }
                if let Some(suffix) = suffix {
                    span { "{suffix}" }
                }
            }
        }
    }
}

/// One place of the number: a digit on its wheel, or a symbol. It fades
/// in when it appears and out when it leaves.
#[component]
fn Slot(
    slot: NumberSlot,
    presence: PresenceRow,
    motion: PresenceMotion,
    trend: NumberTrend,
    should_reduce_motion: bool,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let style = presence.style();
    let pop_id = presence.pop_id();
    let mark = presence.mark();
    match slot.content {
        NumberSlotContent::Symbol(text) => rsx! {
            span {
                style,
                "data-ndekoui-pop": pop_id,
                "data-ndekoui-presence": mark,
                onmounted: move |event| presence.on_mounted(event),
                "{text}"
            }
        },
        NumberSlotContent::Digit { digit, glyph } => rsx! {
            span {
                class: DIGIT_CLASS,
                style,
                "data-ndekoui-pop": pop_id,
                "data-ndekoui-presence": mark,
                onmounted: move |event| presence.on_mounted(event),
                DigitWheel {
                    digit,
                    glyph,
                    trend,
                    should_reduce_motion,
                }
            }
        },
    }
}

/// A digit on its wheel. The hidden glyph gives the slot its size, and the
/// strip above it shows the digit.
#[component]
fn DigitWheel(digit: u8, glyph: char, trend: NumberTrend, should_reduce_motion: bool) -> Element {
    let wheel = use_digit_wheel(digit, trend, should_reduce_motion);
    let strip = use_hook(strip_text);

    rsx! {
        span { class: "invisible", "{glyph}" }
        span {
            class: STRIP_CLASS,
            style: wheel.resting_style(),
            "data-ndekoui-wheel": wheel.mark(),
            onmounted: move |event| wheel.on_mounted(event),
            ontransitionend: move |_| wheel.settle(),
            "{strip}"
        }
    }
}
