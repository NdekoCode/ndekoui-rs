use ndekoui_gpui::motion::{
    Carry, CubicBezier, LayoutSlide, NumberSlot, NumberSlotContent, NumberTrend, NumberTrendState,
    PresenceMode, PresenceMotion, PresenceRow, SlideItem, Target, Transition, is_drawn,
    number_slots, number_structure, use_digit_wheel, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

const SLIDE: Transition = Transition::spring(0.5, 0.0);

const FADE_EASE: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_IN: Transition = Transition::tween(0.2, FADE_EASE);

const FADE_OUT: Transition = Transition::tween(0.12, FADE_EASE);

const ROLL: Transition = Transition::tween(0.5, FADE_EASE);

const DIGIT_COUNT: i32 = 10;

const PREFIX_KEY: &str = "prefix";

const SUFFIX_KEY: &str = "suffix";

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

const INSTANT_FADE: PresenceMotion = PresenceMotion {
    transition: Transition::Instant,
    exit_transition: Transition::Instant,
    ..FADE
};

fn root_look() -> Look {
    Look::new()
        .flex()
        .w_fit()
        .items_baseline()
        .whitespace_nowrap()
        .tabular()
}

/// A format that cannot be written shows the number plainly.
fn formatter_of(locale: NumberLocale, format: &NumberFormatOptions) -> NumberFormat {
    let formatter = NumberFormat::new(locale, format);
    formatter.unwrap_or_else(|_| NumberFormat::plain(locale))
}

fn drawn_text_of(text: Option<SharedString>) -> Option<SharedString> {
    let is_shown = is_drawn(text.as_deref());
    if !is_shown {
        return None;
    }
    text
}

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

fn affix_view(slide: LayoutSlide, key: &'static str, text: SharedString) -> impl IntoElement {
    let item = slide.item(key);
    div()
        .look(Look::new().flex_none())
        .child(text)
        .carried(item)
}

pub struct MotionNumber {
    key: Key,
    value: f64,
    locale: NumberLocale,
    format: NumberFormatOptions,
    prefix: Option<SharedString>,
    suffix: Option<SharedString>,
    look: Look,
}

component!(MotionNumber);
ndekoui_gpui::default_new!(MotionNumber);

impl MotionNumber {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: 0.0,
            locale: NumberLocale::default(),
            format: NumberFormatOptions::default(),
            prefix: None,
            suffix: None,
            look: Look::new(),
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn locale(mut self, locale: NumberLocale) -> Self {
        self.locale = locale;
        self
    }

    pub fn format(mut self, format: NumberFormatOptions) -> Self {
        self.format = format;
        self
    }

    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MotionNumber {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = self.value;
        let should_reduce_motion = prefers_reduced_motion(cx);
        let trend_state = use_hook(window, cx, || {
            CopyValue::new(NumberTrendState::first(value))
        });
        trend_state.write().follow(value);
        let trend = trend_state.read().trend();
        let formatter = formatter_of(self.locale, &self.format);
        let parts = formatter.format_to_parts(value);
        let slots = number_slots(&parts);
        let prefix = drawn_text_of(self.prefix);
        let suffix = drawn_text_of(self.suffix);
        let layout = number_structure(&slots, prefix.as_deref(), suffix.as_deref());
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &SLIDE, should_reduce_motion);
        let list = use_presence_list(window, cx, &slots, key_of_slot, PresenceMode::PopLayout);
        let formatted = formatter.format(value);
        let spoken_value = spoken_value_of(&formatted, prefix.as_deref(), suffix.as_deref());
        let motion = slot_motion_of(should_reduce_motion);
        let mut slot_views = Vec::new();
        for row in list.rows() {
            let slide_item = slide.row(&row);
            let row_key = SharedString::from(row.key);
            let slot = Slot {
                key: Key::here().named(row_key),
                slot: row.item,
                presence: row.presence,
                slide_item,
                motion,
                trend,
                should_reduce_motion,
            };
            slot_views.push(slot);
        }
        let prefix = prefix.map(|prefix| affix_view(slide, PREFIX_KEY, prefix));
        let suffix = suffix.map(|suffix| affix_view(slide, SUFFIX_KEY, suffix));
        let spoken = div().look(Look::new().sr_only()).child(spoken_value);
        let drawn = div()
            .look(Look::new().relative().flex().items_baseline())
            .children(prefix)
            .children(slot_views)
            .children(suffix);
        div()
            .look(cn([root_look(), self.look]))
            .child(spoken)
            .child(drawn)
    }
}

struct Slot {
    key: Key,
    slot: NumberSlot,
    presence: PresenceRow,
    slide_item: SlideItem,
    motion: PresenceMotion,
    trend: NumberTrend,
    should_reduce_motion: bool,
}

component!(Slot);

impl RenderOnce for Slot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let presence = use_row_presence(window, cx, self.presence, self.motion);
        let content = match self.slot.content {
            NumberSlotContent::Symbol(text) => {
                // The look is what tells a row of texts where this one stands.
                let symbol = div().look(Look::new()).child(text);
                symbol.into_any_element()
            }
            NumberSlotContent::Digit { digit, glyph } => Wheel {
                key: Key::here(),
                digit,
                glyph,
                trend: self.trend,
                should_reduce_motion: self.should_reduce_motion,
            }
            .into_any_element(),
        };
        let look = Look::new().flex_none();
        div()
            .look(cn([look, presence.look()]))
            .child(content)
            .carried(presence)
            .carried(self.slide_item)
    }
}

struct Wheel {
    key: Key,
    digit: u8,
    glyph: char,
    trend: NumberTrend,
    should_reduce_motion: bool,
}

component!(Wheel);

fn wheel_digit(place: i32, cell: f64) -> impl IntoElement {
    let digit = place.rem_euclid(DIGIT_COUNT);
    let cells_below = f64::from(place) - cell;
    let place = Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top(relative(cells_below as f32))
        .text_center();
    div().look(place).child(digit.to_string())
}

impl RenderOnce for Wheel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strip = use_digit_wheel(
            window,
            cx,
            self.digit,
            self.trend,
            &ROLL,
            self.should_reduce_motion,
        );
        let cell = strip.cell();
        let upper = cell.floor();
        let is_between = cell > upper;
        let upper = upper as i32;
        let room = div()
            .look(Look::new().invisible())
            .child(self.glyph.to_string());
        let lower = is_between.then(|| wheel_digit(upper + 1, cell));
        // The look takes the digits along when the number stands in something scaled.
        div()
            .look(Look::new().relative().flex().overflow_y_hidden())
            .child(room)
            .child(wheel_digit(upper, cell))
            .children(lower)
    }
}
