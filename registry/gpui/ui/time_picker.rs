#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{FontWeight, KeyDownEvent, Role, ScrollHandle, point};
use ndekoui_gpui::component;
use ndekoui_gpui::component::Key;
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::use_callback;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTrigger,
};

const OPTION_HEIGHT: usize = 32;

const COLUMN_HEIGHT: usize = 192;

const MINUTES_IN_HOUR: u16 = 60;

const HALF_DAY: u16 = 12;

const LAST_MINUTE: u16 = 1439;

const FALLBACK_MINUTES: u16 = 540;

const UNREADABLE: &str = "Type a time such as 9:30 pm or 21:30.";

fn trigger() -> Look {
    let theme = theme();
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .w(px(32.0))
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme.radius_md)
        .text_color(theme.muted_foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme.foreground))
        .when_data("popup-open", |look| look.text_color(theme.foreground))
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
        .disabled(|look| look.cursor_default().opacity(0.5))
}

fn column() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .h(px(COLUMN_HEIGHT as f32))
        .w(px(56.0))
        .flex_col()
        .rounded(theme.radius_md)
        .focus_visible(|look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

fn option_look() -> Look {
    Look::new()
        .flex()
        .h(px(OPTION_HEIGHT as f32))
        .flex_none()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .text_size(px(13.0))
        .tabular()
        .select_none()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn option_on() -> Look {
    let theme = theme();
    Look::new()
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .font_weight(FontWeight::MEDIUM)
}

fn option_off() -> Look {
    let foreground = theme().foreground;
    Look::new()
        .text_color(foreground)
        .hover(|look| look.bg(foreground.opacity(0.05)))
}

fn option_disabled() -> Look {
    Look::new().cursor_default().opacity(0.35)
}

fn problem_look() -> Look {
    Look::new()
        .text_xs()
        .text_color(theme().destructive_ink)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .starting(|look| look.translate_y(px(-2.0)).opacity(0.0))
        .motion_reduce(|look| look.no_transition())
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HourCycle {
    #[default]
    Twelve,
    TwentyFour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    min: u16,
    max: u16,
}

impl Bounds {
    fn new(min: Option<u16>, max: Option<u16>) -> Self {
        Self {
            min: min.unwrap_or_default(),
            max: max.unwrap_or(LAST_MINUTE),
        }
    }

    fn holds(self, minutes: u16) -> bool {
        let is_late_enough = minutes >= self.min;
        let is_early_enough = minutes <= self.max;
        is_late_enough && is_early_enough
    }

    fn holds_part(self, from: u16, to: u16) -> bool {
        let starts_in_time = from <= self.max;
        let ends_in_time = to >= self.min;
        starts_in_time && ends_in_time
    }

    fn pull(self, minutes: u16) -> u16 {
        minutes.clamp(self.min, self.max)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TimeOption {
    value: u16,
    label: String,
    is_disabled: bool,
}

fn twelve_of(hour: u16) -> u16 {
    let rest = hour % HALF_DAY;
    if rest == 0 {
        return HALF_DAY;
    }
    rest
}

fn period_of(hour: u16) -> &'static str {
    if hour < HALF_DAY {
        return "AM";
    }
    "PM"
}

pub fn time_text_of(minutes: u16, cycle: HourCycle) -> String {
    let hour = minutes / MINUTES_IN_HOUR;
    let minute = minutes % MINUTES_IN_HOUR;
    match cycle {
        HourCycle::Twelve => {
            let shown = twelve_of(hour);
            let period = period_of(hour);
            format!("{shown}:{minute:02} {period}")
        }
        HourCycle::TwentyFour => format!("{hour:02}:{minute:02}"),
    }
}

fn shifted_hour_of(hour: u16, is_morning: bool, is_evening: bool) -> Option<u16> {
    let names_period = is_morning || is_evening;
    if !names_period {
        return Some(hour);
    }
    let is_on_clock = (1..=HALF_DAY).contains(&hour);
    if !is_on_clock {
        return None;
    }
    let base = hour % HALF_DAY;
    if is_evening {
        return Some(base + HALF_DAY);
    }
    Some(base)
}

pub fn parse_time(text: &str) -> Option<u16> {
    let lowered = text.trim().to_lowercase();
    let is_morning = lowered.contains('a');
    let is_evening = lowered.contains('p');
    let groups = lowered.split(|character: char| !character.is_ascii_digit());
    let groups: Vec<&str> = groups.filter(|group| !group.is_empty()).collect();
    let (hour_text, minute_text) = match groups.as_slice() {
        [whole] if whole.len() <= 2 => (*whole, "0"),
        [whole] => whole.split_at(whole.len() - 2),
        [hour, minute] => (*hour, *minute),
        _ => return None,
    };
    let hour = hour_text.parse::<u16>().ok()?;
    let minute = minute_text.parse::<u16>().ok()?;
    let hour = shifted_hour_of(hour, is_morning, is_evening)?;
    let is_real = hour < 24 && minute < MINUTES_IN_HOUR;
    is_real.then_some(hour * MINUTES_IN_HOUR + minute)
}

fn read_time(text: &str, bounds: Bounds, cycle: HourCycle) -> Result<Option<u16>, String> {
    let is_blank = text.trim().is_empty();
    if is_blank {
        return Ok(None);
    }
    let Some(minutes) = parse_time(text) else {
        return Err(UNREADABLE.to_string());
    };
    if bounds.holds(minutes) {
        return Ok(Some(minutes));
    }
    let from = time_text_of(bounds.min, cycle);
    let to = time_text_of(bounds.max, cycle);
    Err(format!("Pick a time between {from} and {to}."))
}

fn hour_label_of(hour: u16, cycle: HourCycle) -> String {
    match cycle {
        HourCycle::Twelve => twelve_of(hour).to_string(),
        HourCycle::TwentyFour => format!("{hour:02}"),
    }
}

fn hour_options_of(current: u16, cycle: HourCycle, bounds: Bounds) -> Vec<TimeOption> {
    let is_evening = current / MINUTES_IN_HOUR >= HALF_DAY;
    let hours = match (cycle, is_evening) {
        (HourCycle::TwentyFour, _) => 0..24,
        (HourCycle::Twelve, false) => 0..HALF_DAY,
        (HourCycle::Twelve, true) => HALF_DAY..24,
    };
    let options = hours.map(|hour| {
        let from = hour * MINUTES_IN_HOUR;
        let to = from + MINUTES_IN_HOUR - 1;
        TimeOption {
            value: hour,
            label: hour_label_of(hour, cycle),
            is_disabled: !bounds.holds_part(from, to),
        }
    });
    options.collect()
}

fn minute_options_of(current: u16, step: u16, bounds: Bounds) -> Vec<TimeOption> {
    let hour_start = current - current % MINUTES_IN_HOUR;
    let minutes = (0..MINUTES_IN_HOUR).step_by(usize::from(step.max(1)));
    let options = minutes.map(|minute| TimeOption {
        value: minute,
        label: format!("{minute:02}"),
        is_disabled: !bounds.holds(hour_start + minute),
    });
    options.collect()
}

fn period_options_of(bounds: Bounds) -> Vec<TimeOption> {
    let noon = HALF_DAY * MINUTES_IN_HOUR;
    let morning = TimeOption {
        value: 0,
        label: "AM".to_string(),
        is_disabled: !bounds.holds_part(0, noon - 1),
    };
    let evening = TimeOption {
        value: 1,
        label: "PM".to_string(),
        is_disabled: !bounds.holds_part(noon, LAST_MINUTE),
    };
    vec![morning, evening]
}

fn with_hour(current: u16, hour: u16) -> u16 {
    let minute = current % MINUTES_IN_HOUR;
    hour * MINUTES_IN_HOUR + minute
}

fn with_minute(current: u16, minute: u16) -> u16 {
    let hour_start = current - current % MINUTES_IN_HOUR;
    hour_start + minute
}

fn with_period(current: u16, period: u16) -> u16 {
    let half = HALF_DAY * MINUTES_IN_HOUR;
    current % half + period * half
}

fn stepped_of(current: u16, key: &str, step: u16, bounds: Bounds) -> Option<u16> {
    let next = match key {
        "ArrowUp" => current.saturating_add(step),
        "ArrowDown" => current.saturating_sub(step),
        _ => return None,
    };
    Some(bounds.pull(next))
}

fn position_of(options: &[TimeOption], selected: Option<u16>) -> Option<usize> {
    let selected = selected?;
    options.iter().position(|option| option.value == selected)
}

fn neighbour_of(options: &[TimeOption], selected: Option<u16>, key: &str) -> Option<u16> {
    let at = position_of(options, selected);
    let next_index = at.map_or(0, |at| at + 1);
    let found = match key {
        "ArrowDown" => options
            .iter()
            .skip(next_index)
            .find(|option| !option.is_disabled),
        "ArrowUp" => options
            .iter()
            .take(at.unwrap_or_default())
            .rfind(|option| !option.is_disabled),
        "Home" => options.iter().find(|option| !option.is_disabled),
        "End" => options.iter().rfind(|option| !option.is_disabled),
        _ => None,
    };
    found.map(|option| option.value)
}

fn is_column_key(key: &str) -> bool {
    matches!(key, "ArrowDown" | "ArrowUp" | "Home" | "End")
}

fn scroll_top_of(position: usize) -> usize {
    let top = position * OPTION_HEIGHT;
    let margin = (COLUMN_HEIGHT - OPTION_HEIGHT) / 2;
    top.saturating_sub(margin)
}

fn option_tone_of(is_selected: bool, is_disabled: bool) -> Look {
    if is_selected {
        return option_on();
    }
    if is_disabled {
        return option_disabled();
    }
    option_off()
}

struct Column {
    key: Key,
    label: &'static str,
    options: Vec<TimeOption>,
    selected: Option<u16>,
    on_select: EventHandler<u16>,
}

component!(Column);

impl Column {
    #[track_caller]
    fn new(
        label: &'static str,
        options: Vec<TimeOption>,
        selected: Option<u16>,
        on_select: impl Fn(u16) + 'static,
    ) -> Self {
        Self {
            key: Key::here(),
            label,
            options,
            selected,
            on_select: EventHandler::new(on_select),
        }
    }

    /// Brings the chosen option to the middle when it changes.
    fn use_centred_scroll(&self, window: &mut Window, cx: &mut App) -> ScrollHandle {
        let scroll = use_hook(window, cx, ScrollHandle::new);
        let shown = use_hook(window, cx, || CopyValue::new(None::<usize>));
        let position = position_of(&self.options, self.selected);
        let is_same = shown.get() == position;
        if is_same {
            return scroll;
        }
        shown.set(position);
        if let Some(position) = position {
            let top = scroll_top_of(position) as f32;
            scroll.set_offset(point(px(0.0), px(-top)));
        }
        scroll
    }
}

impl RenderOnce for Column {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = self.use_centred_scroll(window, cx);
        let selected = self.selected;
        let on_select = self.on_select;
        let rows = self
            .options
            .iter()
            .map(|option| option_view(option, selected, &on_select));
        let rows: Vec<AnyElement> = rows.collect();
        let listed = self.options;
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = web_key(&event.keystroke);
            if !is_column_key(&key) {
                return;
            }
            cx.stop_propagation();
            let next = neighbour_of(&listed, selected, &key);
            if let Some(next) = next {
                on_select.call(next);
            }
        };
        div()
            .id(self.label)
            .role(Role::ListBox)
            .aria_label(self.label)
            .focusable()
            .tab_index(0)
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .on_key_down(press_key)
            .look(column())
            .children(rows)
    }
}

fn option_view(
    option: &TimeOption,
    selected: Option<u16>,
    on_select: &EventHandler<u16>,
) -> AnyElement {
    let value = option.value;
    let is_selected = selected == Some(value);
    let tone = option_tone_of(is_selected, option.is_disabled);
    let on_select = on_select.clone();
    let mut row = div()
        .id(usize::from(value))
        .role(Role::ListBoxOption)
        .aria_label(option.label.clone())
        .aria_selected(is_selected);
    if is_selected {
        row = row.aria_active_descendant();
    }
    if !option.is_disabled {
        row = row.on_click(move |_, _, _| on_select.call(value));
    }
    row.look(cn([option_look(), tone]))
        .child(option.label.clone())
        .into_any_element()
}

pub struct TimePicker {
    key: Key,
    label: SharedString,
    value: Option<u16>,
    on_value_change: Option<EventHandler<Option<u16>>>,
    hour_cycle: HourCycle,
    minute_step: u16,
    min: Option<u16>,
    max: Option<u16>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    disabled: bool,
    look: Look,
}

component!(TimePicker);
ndekoui_gpui::default_new!(TimePicker);

impl TimePicker {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            value: None,
            on_value_change: None,
            hour_cycle: HourCycle::default(),
            minute_step: 5,
            min: None,
            max: None,
            description: None,
            error: None,
            disabled: false,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: u16) -> Self {
        self.value = Some(value);
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(Option<u16>) + 'static) -> Self {
        self.on_value_change = Some(EventHandler::new(on_value_change));
        self
    }

    pub fn hour_cycle(mut self, hour_cycle: HourCycle) -> Self {
        self.hour_cycle = hour_cycle;
        self
    }

    pub fn minute_step(mut self, minute_step: u16) -> Self {
        self.minute_step = minute_step;
        self
    }

    pub fn min(mut self, min: u16) -> Self {
        self.min = Some(min);
        self
    }

    pub fn max(mut self, max: u16) -> Self {
        self.max = Some(max);
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

#[derive(Clone, Copy)]
struct Draft {
    text: Signal<Option<String>>,
    problem: Signal<Option<String>>,
}

impl Draft {
    fn type_text(self, text: String) {
        self.problem.set(None);
        self.text.set(Some(text));
    }

    fn clear(self) {
        self.text.set(None);
        self.problem.set(None);
    }
}

impl RenderOnce for TimePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || None::<String>);
        let problem = use_signal(window, cx, || None::<String>);
        let draft = Draft { text, problem };
        let hour_cycle = self.hour_cycle;
        let minute_step = self.minute_step;
        let value = self.value;
        let bounds = Bounds::new(self.min, self.max);
        let base = bounds.pull(value.unwrap_or(FALLBACK_MINUTES));
        let on_value_change = self.on_value_change;
        let choose = use_callback(window, cx, move |next: Option<u16>| {
            draft.clear();
            if let Some(handler) = &on_value_change {
                handler.call(next);
            }
        });
        let settled = choose.clone();
        let settle = use_callback(window, cx, move |(): ()| {
            let typed = draft.text.peek().clone();
            let Some(typed) = typed else {
                return;
            };
            match read_time(&typed, bounds, hour_cycle) {
                Ok(next) => settled.call(next),
                Err(message) => draft.problem.set(Some(message)),
            }
        });
        let written = value.map(|minutes| time_text_of(minutes, hour_cycle));
        let shown = draft.text.get().or(written).unwrap_or_default();
        let own_problem = draft.problem.get().map(SharedString::from);
        let shown_problem = self.error.or(own_problem);
        let is_invalid = shown_problem.is_some();
        let stepped_choose = choose.clone();
        let entered = settle.clone();
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = web_key(&event.keystroke);
            if key == "Enter" {
                entered.call(());
                return;
            }
            let stepped = stepped_of(base, &key, minute_step, bounds);
            if stepped.is_some() {
                cx.stop_propagation();
                stepped_choose.call(stepped);
            }
        };
        let input = Input::new()
            .look(Look::new().pr(px(32.0)).tabular())
            .disabled(self.disabled)
            .value(shown)
            .placeholder(time_text_of(FALLBACK_MINUTES, hour_cycle))
            .on_value_change(move |typed: String| draft.type_text(typed))
            .on_blur(move |_| settle.call(()));
        let clock = PopoverTrigger::new()
            .look(trigger())
            .disabled(self.disabled)
            .aria_label(format!("Choose {}", self.label))
            .child(ClockIcon::new().look(Look::new().size(px(16.0))));
        let columns = time_columns(value, base, hour_cycle, minute_step, bounds, &choose);
        let actions = popup_actions(value.is_none(), choose);
        let popup = PopoverContent::new()
            .align(Align::End)
            .look(Look::new().w_auto().p(px(8.0)))
            .child(columns)
            .child(actions);
        let control = div()
            .relative()
            .child(
                div()
                    .id("typed-time")
                    .capture_key_down(press_key)
                    .child(input),
            )
            .child(Popover::new().child(clock).child(popup));
        let mut field = Field::new()
            .look(self.look)
            .disabled(self.disabled)
            .invalid(is_invalid)
            .child(FieldLabel::new().child(self.label))
            .child(control);
        if let Some(description) = self.description {
            field = field.child(FieldDescription::new().child(description));
        }
        if let Some(problem) = shown_problem {
            field = field.child(problem_view(problem));
        }
        field
    }
}

fn problem_view(problem: SharedString) -> impl IntoElement {
    div()
        .id("problem")
        .role(Role::Alert)
        .aria_label(problem.clone())
        .look(problem_look())
        .child(problem)
}

fn time_columns(
    value: Option<u16>,
    base: u16,
    hour_cycle: HourCycle,
    minute_step: u16,
    bounds: Bounds,
    choose: &Callback<Option<u16>>,
) -> impl IntoElement + use<> {
    let hour = value.map(|minutes| minutes / MINUTES_IN_HOUR);
    let minute = value.map(|minutes| minutes % MINUTES_IN_HOUR);
    let hour_choose = choose.clone();
    let hour_options = hour_options_of(base, hour_cycle, bounds);
    let hours = Column::new("Hour", hour_options, hour, move |hour| {
        let next = bounds.pull(with_hour(base, hour));
        hour_choose.call(Some(next));
    });
    let minute_choose = choose.clone();
    let minute_options = minute_options_of(base, minute_step, bounds);
    let minutes = Column::new("Minute", minute_options, minute, move |minute| {
        let next = bounds.pull(with_minute(base, minute));
        minute_choose.call(Some(next));
    });
    let row = div().flex().gap(px(4.0)).child(hours).child(minutes);
    let is_twelve = hour_cycle == HourCycle::Twelve;
    if !is_twelve {
        return row;
    }
    let period = value.map(|minutes| minutes / (HALF_DAY * MINUTES_IN_HOUR));
    let period_choose = choose.clone();
    let period_options = period_options_of(bounds);
    let periods = Column::new(
        "Morning or afternoon",
        period_options,
        period,
        move |period| {
            let next = bounds.pull(with_period(base, period));
            period_choose.call(Some(next));
        },
    );
    row.child(periods)
}

fn popup_actions(is_empty: bool, choose: Callback<Option<u16>>) -> impl IntoElement {
    let clear = Button::new()
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .disabled(is_empty)
        .on_click(move |_| choose.call(None))
        .child("Clear");
    let done = PopoverClose::new()
        .look(button_variants(ButtonVariant::Secondary, ButtonSize::Sm))
        .child("Done");
    div()
        .mt(px(8.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(clear)
        .child(done)
}
