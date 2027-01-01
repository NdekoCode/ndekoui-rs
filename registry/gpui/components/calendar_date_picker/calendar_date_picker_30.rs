use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DateRange, DayPickerMode, DaySelection, Matcher};
use ndekoui_gpui::focus_trap::InitialFocusTarget;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CalendarIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::lib::recipes::{menu_item, popup_transition};
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::switch::Switch;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::period_words::{
    PERIOD_PRESETS, Period, period_text_of, previous_period_of, read_period,
};
use super::parts::today::use_today;

const REST_PHRASE: &str = "last 30 days";

const DEMO_PHRASE: &str = "since sep 3";

const SWAP_SHIFT_PX: f64 = 10.0;

const NARROW_REM: f64 = 36.0;

const DEMO_START_DAYS_AGO: i64 = 12;

const DEMO_END_DAYS_AGO: i64 = 4;

fn mark_look() -> Look {
    Look::new().transition(Moves::MOVE | Moves::OPACITY, 150, Curve::OutStrong)
}

fn row_look() -> Look {
    Look::new()
        .cursor_pointer()
        .justify_between()
        .gap_3()
        .pr_1p5()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn trigger_look() -> Look {
    Look::new()
        .w_full()
        .justify_between()
        .font_weight(FontWeight::NORMAL)
}

fn popup_look() -> Look {
    Look::new()
        .surface_raised()
        .using(|look, vars| look.max_w(vars.px("available-width")))
        .rounded(theme().radius_xl)
        .p_3()
        .text_size(px(13.0))
}

const EMPTY_TEXT: &str = "Pick a period";

const TYPE_HINT: &str = "Try “last 2 weeks”, “Q3” or “since sep 3”";

const UNREADABLE_TEXT: &str = "Can’t read that yet";

const STEP_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const STEP_FADE: PresenceMotion = PresenceMotion {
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
    transition: STEP_TRANSITION,
    delay: 0.0,
    exit_transition: STEP_TRANSITION,
    exit_delay: 0.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Periods,
    Days,
}

#[derive(Clone)]
enum Selection {
    Phrase(String),
    Days(Period),
}

#[derive(Clone, Copy, PartialEq)]
enum PressKey {
    Typed,
    Days,
    Apply,
}

fn rest_selection() -> Selection {
    let phrase = REST_PHRASE.to_string();
    Selection::Phrase(phrase)
}

fn mark_state_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new()
        .scale(0.75)
        .opacity(0.0)
        .transition_duration(100)
}

fn pressed_text_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "true";
    }
    "false"
}

fn period_of_selection(selection: &Selection, today: Option<CalendarDate>) -> Option<Period> {
    let today = today?;
    match selection {
        Selection::Days(period) => Some(*period),
        Selection::Phrase(phrase) => read_period(phrase, today),
    }
}

fn range_of_selection(selection: &Selection, today: Option<CalendarDate>) -> Option<DateRange> {
    let period = period_of_selection(selection, today)?;
    let range = DateRange::new(period.from, period.to);
    Some(range)
}

fn is_phrase_selected(selection: &Selection, phrase: &str) -> bool {
    let Selection::Phrase(selected) = selection else {
        return false;
    };
    selected == phrase
}

fn text_of_period(period: Option<Period>, today: Option<CalendarDate>) -> String {
    let (Some(period), Some(today)) = (period, today) else {
        return EMPTY_TEXT.to_string();
    };
    period_text_of(period, today)
}

fn previous_text_of(period: Option<Period>, today: Option<CalendarDate>) -> String {
    let (Some(period), Some(today)) = (period, today) else {
        return String::new();
    };
    let previous = previous_period_of(period);
    period_text_of(previous, today)
}

fn capitalized(text: &str) -> String {
    let trimmed = text.trim();
    let mut characters = trimmed.chars();
    let Some(first) = characters.next() else {
        return String::new();
    };
    let upper: String = first.to_uppercase().collect();
    let rest = characters.as_str();
    format!("{upper}{rest}")
}

fn phrase_of(text: &str) -> String {
    let trimmed = text.trim();
    trimmed.to_lowercase()
}

fn is_preset(text: &str) -> bool {
    let phrase = phrase_of(text);
    PERIOD_PRESETS.iter().any(|preset| preset.phrase == phrase)
}

fn read_typed_period(text: &str, today: Option<CalendarDate>) -> Option<Period> {
    let today = today?;
    read_period(text, today)
}

fn reads_as_of(text: &str, typed_period: Option<Period>, today: Option<CalendarDate>) -> String {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return TYPE_HINT.to_string();
    }
    let (Some(period), Some(today)) = (typed_period, today) else {
        return UNREADABLE_TEXT.to_string();
    };
    let period_text = period_text_of(period, today);
    format!("Reads as {period_text}")
}

fn month_count_of(is_two_up: bool) -> u32 {
    if is_two_up {
        return 2;
    }
    1
}

fn first_shown_month_of(today: Option<CalendarDate>, month_count: u32) -> Option<CalendarDate> {
    let today = today?;
    let count = month_count as i32;
    let months_back = count - 1;
    let first_month = today.add_months(-months_back);
    Some(first_month)
}

fn future_matchers_of(today: Option<CalendarDate>) -> Vec<Matcher> {
    let Some(today) = today else {
        return Vec::new();
    };
    vec![Matcher::After(today)]
}

fn step_slide_of(direction: f64) -> PresenceMotion {
    let offset = direction * SWAP_SHIFT_PX;
    let enter = Target {
        opacity: Some(0.0),
        x: Some(offset),
        ..Target::NONE
    };
    let center = Target {
        opacity: Some(1.0),
        x: Some(0.0),
        ..Target::NONE
    };
    let leave = Target {
        opacity: Some(0.0),
        x: Some(-offset),
        ..Target::NONE
    };
    PresenceMotion {
        initial: enter,
        animate: center,
        exit: leave,
        transition: STEP_TRANSITION,
        delay: 0.0,
        exit_transition: STEP_TRANSITION,
        exit_delay: 0.0,
    }
}

fn step_motion_of(should_reduce_motion: bool, direction: f64) -> PresenceMotion {
    if should_reduce_motion {
        return STEP_FADE;
    }
    step_slide_of(direction)
}

fn demo_end_of(today: CalendarDate, is_complete: bool) -> Option<CalendarDate> {
    if !is_complete {
        return None;
    }
    let end = today.add_days(-DEMO_END_DAYS_AGO);
    Some(end)
}

fn typing() -> TypingOptions {
    TypingOptions {
        start_after: 400.0,
        character_ms: 70.0,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PeriodPickerState {
    today: Signal<Option<CalendarDate>>,
    is_open: Signal<bool>,
    step: Signal<Step>,
    step_shift: Signal<f64>,
    text: Signal<String>,
    draft: Signal<Selection>,
    compare: Signal<bool>,
    day_range: Signal<Option<DateRange>>,
    applied: Signal<Selection>,
    applied_compare: Signal<bool>,
}

#[track_caller]
fn use_period_picker(
    window: &mut Window,
    cx: &mut App,
    today: Signal<Option<CalendarDate>>,
) -> PeriodPickerState {
    let is_open = use_signal(window, cx, || true);
    let step = use_signal(window, cx, || Step::Periods);
    let step_shift = use_signal(window, cx, || 1.0);
    let text = use_signal(window, cx, String::new);
    let draft = use_signal(window, cx, rest_selection);
    let compare = use_signal(window, cx, || false);
    let day_range = use_signal(window, cx, || None);
    let applied = use_signal(window, cx, rest_selection);
    let applied_compare = use_signal(window, cx, || false);
    PeriodPickerState {
        today,
        is_open,
        step,
        step_shift,
        text,
        draft,
        compare,
        day_range,
        applied,
        applied_compare,
    }
}

impl PeriodPickerState {
    fn open_panel(self) {
        let today = *self.today.peek();
        let applied = self.applied.peek().clone();
        let applied_compare = *self.applied_compare.peek();
        let day_range = range_of_selection(&applied, today);
        self.draft.set(applied);
        self.compare.set(applied_compare);
        self.step.set(Step::Periods);
        self.text.set(String::new());
        self.day_range.set(day_range);
        self.is_open.set(true);
    }

    fn change_open(self, next: bool) {
        if next {
            self.open_panel();
            return;
        }
        self.is_open.set(false);
    }

    fn change_text(self, next: String) {
        self.text.set(next);
    }

    fn change_compare(self, next: bool) {
        self.compare.set(next);
    }

    fn select_phrase(self, phrase: &str) {
        let phrase = phrase.to_string();
        self.draft.set(Selection::Phrase(phrase));
    }

    fn select_typed(self) {
        let today = *self.today.peek();
        let text = self.text.peek().clone();
        let typed_period = read_typed_period(&text, today);
        if typed_period.is_none() {
            return;
        }
        let phrase = phrase_of(&text);
        self.draft.set(Selection::Phrase(phrase));
    }

    fn choose_days(self, range: Option<DateRange>) {
        self.day_range.set(range);
        let Some(DateRange {
            from: Some(from),
            to: Some(to),
        }) = range
        else {
            return;
        };
        let period = Period { from, to };
        self.draft.set(Selection::Days(period));
    }

    fn show_days(self) {
        self.step_shift.set(1.0);
        self.step.set(Step::Days);
    }

    fn show_periods(self) {
        self.step_shift.set(-1.0);
        self.step.set(Step::Periods);
    }

    fn apply(self) {
        let draft = self.draft.peek().clone();
        let compare = *self.compare.peek();
        self.applied.set(draft);
        self.applied_compare.set(compare);
        self.is_open.set(false);
    }

    fn cancel(self) {
        self.is_open.set(false);
    }

    fn reset(self) {
        self.is_open.set(true);
        self.step.set(Step::Periods);
        self.text.set(String::new());
        self.draft.set(rest_selection());
        self.compare.set(false);
        self.day_range.set(None);
        self.applied.set(rest_selection());
        self.applied_compare.set(false);
    }
}

struct PeriodRow {
    key: Key,
    label: String,
    dates: String,
    is_selected: bool,
    is_pressed: bool,
    on_select: EventHandler<()>,
}

component!(PeriodRow);

impl PeriodRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            dates: String::new(),
            is_selected: false,
            is_pressed: false,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn dates(mut self, dates: impl Into<String>) -> Self {
        self.dates = dates.into();
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(()) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for PeriodRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            dates,
            is_selected,
            is_pressed,
            on_select,
            ..
        } = self;

        let pressed_look = pressed_quiet_of(is_pressed);
        let looks = cn([menu_item(), row_look(), pressed_look]);
        let pressed_text = pressed_text_of(is_selected);
        let mark_state = mark_state_of(is_selected);
        let own_mark_look = cn([mark_look(), mark_state]);
        div().child(
            html::button()
                .look(looks)
                .aria_pressed(pressed_text == "true")
                .on_click(move |_| on_select.call(()))
                .child(div().look(Look::new().truncate()).child(label))
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .flex_shrink_0()
                                .items_center()
                                .gap_2()
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(dates)
                        .child(SelectedMark::new().look(own_mark_look)),
                ),
        )
    }
}

struct PeriodsStep {
    key: Key,
    picker: PeriodPickerState,
    pressed: Option<PressKey>,
}

component!(PeriodsStep);

impl PeriodsStep {
    #[track_caller]
    pub fn new(picker: PeriodPickerState) -> Self {
        Self {
            key: Key::here(),
            picker,
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for PeriodsStep {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            picker, pressed, ..
        } = self;

        let known_today = (picker.today)();
        let text = (picker.text)();
        let draft = (picker.draft)();
        let typed_period = read_typed_period(&text, known_today);
        let reads_as = reads_as_of(&text, typed_period, known_today);
        let has_typed_period = typed_period.is_some();
        let is_preset_text = is_preset(&text);
        let shows_typed_row = has_typed_period && !is_preset_text;
        let typed_phrase = phrase_of(&text);
        let is_typed_selected = is_phrase_selected(&draft, &typed_phrase);
        let typed_label = capitalized(&text);
        let typed_dates = text_of_period(typed_period, known_today);
        let is_typed_pressed = pressed == Some(PressKey::Typed);
        let select_on_enter = {
            let picker = picker.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                if !is_enter {
                    return;
                }
                prevent_default();
                picker.select_typed();
            }
        };
        let presets = PERIOD_PRESETS.iter().map(|preset| {
            let phrase = preset.phrase;
            let period = read_typed_period(phrase, known_today);
            let dates = text_of_period(period, known_today);
            let is_selected = is_phrase_selected(&draft, phrase);
            PeriodRow::new()
                .key(phrase)
                .label(preset.label)
                .dates(dates)
                .is_selected(is_selected)
                .on_select({
                    let picker = picker.clone();
                    move |_: ()| picker.select_phrase(phrase)
                })
                .into_any_element()
        });

        div()
            .look(
                Look::new()
                    .flex()
                    .w(px(320.0).min(vw(100.0) + px(-64.0)))
                    .flex_col()
                    .gap_2(),
            )
            .child(
                Input::new()
                    .aria_label("Period")
                    .value(text)
                    .on_value_change({
                        let picker = picker.clone();
                        move |next: String| picker.change_text(next)
                    })
                    .on_key_down(select_on_enter)
                    .placeholder("Type a period"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_h_4()
                            .items_center()
                            .px_0p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(WordRoll::new().text(reads_as)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .when(shows_typed_row, |parent| {
                        parent.child(
                            PeriodRow::new()
                                .label(typed_label)
                                .dates(typed_dates)
                                .is_selected(is_typed_selected)
                                .is_pressed(is_typed_pressed)
                                .on_select(move |_: ()| picker.select_typed()),
                        )
                    })
                    .children(presets),
            )
    }
}

struct DaysStep {
    key: Key,
    picker: PeriodPickerState,
    is_two_up: bool,
}

component!(DaysStep);

impl DaysStep {
    #[track_caller]
    pub fn new(picker: PeriodPickerState) -> Self {
        Self {
            key: Key::here(),
            picker,
            is_two_up: false,
        }
    }

    pub fn is_two_up(mut self, is_two_up: bool) -> Self {
        self.is_two_up = is_two_up;
        self
    }
}

impl RenderOnce for DaysStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            picker, is_two_up, ..
        } = self;

        let calendar_today = use_hook(window, cx, clock_today);
        let known_today = (picker.today)();
        let draft = (picker.draft)();
        let draft_period = period_of_selection(&draft, known_today);
        let draft_text = text_of_period(draft_period, known_today);
        let day_range = (picker.day_range)();
        let selected = DaySelection::Range(day_range);
        let month_count = month_count_of(is_two_up);
        let first_month = first_shown_month_of(known_today, month_count);
        let matchers = future_matchers_of(known_today);
        let choose = {
            let picker = picker.clone();
            move |selection: DaySelection| {
                let DaySelection::Range(range) = selection else {
                    return;
                };
                picker.choose_days(range);
            }
        };

        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Button::new()
                            .look(Look::new().ml_neg_2())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| picker.show_periods())
                            .child(ChevronLeftIcon::new().look(Look::new().size_3p5()))
                            .child("Periods"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(WordRoll::new().text(draft_text)),
                    ),
            )
            .child(
                AnimatedCalendar::new(calendar_today)
                    .key(month_count.to_string())
                    .mode(DayPickerMode::Range)
                    .number_of_months(month_count)
                    .selected(selected)
                    .on_select(choose)
                    .when_some(first_month, |parent, default_month| {
                        parent.default_month(default_month)
                    })
                    .disabled(matchers),
            )
    }
}

struct StepSlide {
    key: Key,
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
    picker: PeriodPickerState,
    is_two_up: bool,
    pressed: Option<PressKey>,
}

component!(StepSlide);

impl StepSlide {
    #[track_caller]
    pub fn new(
        step: Step,
        presence: PresenceRow,
        motion: PresenceMotion,
        picker: PeriodPickerState,
    ) -> Self {
        Self {
            key: Key::here(),
            step,
            presence,
            motion,
            picker,
            is_two_up: false,
            pressed: None,
        }
    }

    pub fn is_two_up(mut self, is_two_up: bool) -> Self {
        self.is_two_up = is_two_up;
        self
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for StepSlide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            step,
            presence,
            motion,
            picker,
            is_two_up,
            pressed,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let is_days = step == Step::Days;
        div()
            .look(presence.look())
            .map(|parent| {
                if is_days {
                    return parent.child(DaysStep::new(picker).is_two_up(is_two_up));
                }
                parent.child(
                    PeriodsStep::new(picker)
                        .when_some(pressed, |parent, pressed| parent.pressed(pressed)),
                )
            })
            .carried(presence)
    }
}

struct PanelFooter {
    key: Key,
    picker: PeriodPickerState,
    pressed: Option<PressKey>,
}

component!(PanelFooter);

impl PanelFooter {
    #[track_caller]
    pub fn new(picker: PeriodPickerState) -> Self {
        Self {
            key: Key::here(),
            picker,
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for PanelFooter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            picker, pressed, ..
        } = self;

        let compare_id = use_id(window, cx);
        let label_for = compare_id.clone();
        let known_today = (picker.today)();
        let compare = (picker.compare)();
        let draft = (picker.draft)();
        let period = period_of_selection(&draft, known_today);
        let has_period = period.is_some();
        let has_today = known_today.is_some();
        let shows_previous = compare && has_period && has_today;
        let previous_text = previous_text_of(period, known_today);
        let is_apply_disabled = !has_period;
        let is_apply_pressed = pressed == Some(PressKey::Apply);
        let apply_look = pressed_quiet_of(is_apply_pressed);

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Label::new()
                            .look(Look::new().font_weight(FontWeight::NORMAL))
                            .r#for(label_for)
                            .child("Compare with previous period"),
                    )
                    .child(
                        Switch::new()
                            .id(compare_id)
                            .checked(compare)
                            .on_checked_change({
                                let picker = picker.clone();
                                move |next: bool| picker.change_compare(next)
                            }),
                    ),
            )
            .child(
                Fold::new().open(shows_previous).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .gap_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Previous")
                        .child(
                            WordRoll::new()
                                .look(Look::new().text_color(theme().foreground))
                                .text(previous_text),
                        ),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().justify_end().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let picker = picker.clone();
                                move |_| picker.cancel()
                            })
                            .child("Cancel"),
                    )
                    .child(
                        Button::new()
                            .look(apply_look)
                            .size(ButtonSize::Sm)
                            .disabled(is_apply_disabled)
                            .on_click(move |_| picker.apply())
                            .child("Apply"),
                    ),
            )
    }
}

struct PeriodPicker {
    key: Key,
    picker: PeriodPickerState,
    is_two_up: bool,
    is_demonstrating: bool,
    pressed: Option<PressKey>,
}

component!(PeriodPicker);

impl PeriodPicker {
    #[track_caller]
    pub fn new(picker: PeriodPickerState) -> Self {
        Self {
            key: Key::here(),
            picker,
            is_two_up: false,
            is_demonstrating: false,
            pressed: None,
        }
    }

    pub fn is_two_up(mut self, is_two_up: bool) -> Self {
        self.is_two_up = is_two_up;
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for PeriodPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            picker,
            is_two_up,
            is_demonstrating,
            pressed,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let leave_focus = use_callback(window, cx, |_: Option<InteractionType>| {
            InitialFocusTarget::Unchanged
        });
        let step = (picker.step)();
        let swap = use_swap(window, cx, &step, |step: &Step| *step);
        let swap_rows = swap.rows();
        let step_shift = (picker.step_shift)();
        let step_motion = step_motion_of(should_reduce_motion(), step_shift);
        let keeps_focus = !is_demonstrating;
        let known_today = (picker.today)();
        let has_today = known_today.is_some();
        let applied = (picker.applied)();
        let applied_period = period_of_selection(&applied, known_today);
        let trigger_text = text_of_period(applied_period, known_today);
        let previous_text = previous_text_of(applied_period, known_today);
        let applied_compare = (picker.applied_compare)();
        let has_applied_period = applied_period.is_some();
        let shows_comparison = applied_compare && has_applied_period;
        let trigger_label = format!("Period: {trigger_text}");
        let shows_periods = step == Step::Periods;
        let is_days_pressed = pressed == Some(PressKey::Days);
        let days_look = pressed_quiet_of(is_days_pressed);
        let days_look = cn([Look::new().justify_between(), days_look]);
        let change_open = {
            let picker = picker.clone();
            move |(next, _reason): (bool, OpenChangeReason)| picker.change_open(next)
        };
        let own_trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let own_trigger_look = cn([own_trigger_look, trigger_look()]);
        let own_popup_look = cn([popup_look(), popup_transition()]);

        PopoverRoot::new()
            .open((picker.is_open)())
            .on_open_change(change_open)
            .child(
                div()
                    .look(Look::new().flex().w_full().max_w_80().flex_col().gap_1p5())
                    .child(
                        PopoverTrigger::new()
                            .look(own_trigger_look)
                            .aria_label(trigger_label)
                            .map(|parent| {
                                if has_today {
                                    return parent.child(WordRoll::new().text(trigger_text));
                                }
                                parent.child(div().child(trigger_text))
                            })
                            .child(
                                CalendarIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            ),
                    )
                    .child(
                        Fold::new().open(shows_comparison).child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .gap_1()
                                        .px_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Compared with")
                                .child(
                                    WordRoll::new()
                                        .look(Look::new().text_color(theme().foreground))
                                        .text(previous_text),
                                ),
                        ),
                    ),
            )
            .child(
                PopoverPortal::new().child(
                    PopoverPositioner::new()
                        .look(Look::new().z(50))
                        .side(Side::Bottom)
                        .align(Align::Start)
                        .side_offset(6.0)
                        .child(
                            PopoverPopup::new()
                                .look(own_popup_look)
                                .initial_focus(Callback::new(move |event| leave_focus.call(event)))
                                .final_focus(keeps_focus)
                                .child(
                                    AnimatedSize::new().axis(SizeAxis::Both).child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_3())
                                            .child(div().look(Look::new().relative()).children(
                                                swap_rows.into_iter().map(|row| {
                                                    StepSlide::new(
                                                        row.item,
                                                        row.presence,
                                                        step_motion,
                                                        picker,
                                                    )
                                                    .key(format!("{:?}", row.key))
                                                    .is_two_up(is_two_up)
                                                    .when_some(pressed, |parent, pressed| {
                                                        parent.pressed(pressed)
                                                    })
                                                }),
                                            ))
                                            .when(shows_periods, |parent| {
                                                parent.child(
                                                    Button::new()
                                                        .look(days_look)
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::Sm)
                                                        .on_click({
                                                            let picker = picker.clone();
                                                            move |_| picker.show_days()
                                                        })
                                                        .child("Pick exact days")
                                                        .child(ChevronRightIcon::new().look(
                                                            Look::new().size_3p5().opacity(0.6),
                                                        )),
                                                )
                                            })
                                            .child(
                                                PanelFooter::new(picker)
                                                    .when_some(pressed, |parent, pressed| {
                                                        parent.pressed(pressed)
                                                    }),
                                            ),
                                    ),
                                ),
                        ),
                ),
            )
    }
}

pub struct CalendarDatePicker30 {
    key: Key,
}

component!(CalendarDatePicker30);
ndekoui_gpui::default_new!(CalendarDatePicker30);

#[allow(dead_code)]
impl CalendarDatePicker30 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker30 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let picker = use_period_picker(window, cx, today);
        let (pressed, press) = use_press::<PressKey>(window, cx);
        let choose_demo_days = {
            let picker = picker.clone();
            move |is_complete: bool| {
                let Some(known_today) = *today.peek() else {
                    return;
                };
                let from = known_today.add_days(-DEMO_START_DAYS_AGO);
                let to = demo_end_of(known_today, is_complete);
                let range = DateRange {
                    from: Some(from),
                    to,
                };
                picker.choose_days(Some(range));
            }
        };
        let write_text = {
            let picker = picker.clone();
            move |next: String| picker.change_text(next)
        };
        let lead = PRESS_LEAD_MS as f64;
        let mut steps = vec![AutoplayStep::new(2400.0, hold)];
        steps.extend(typing_steps(DEMO_PHRASE, write_text, typing()));
        steps.extend([
            AutoplayStep::new(900.0, {
                let press = press.clone();
                move || press.call(PressKey::Typed)
            }),
            AutoplayStep::new(lead, {
                let picker = picker.clone();
                move || picker.select_typed()
            }),
            AutoplayStep::new(1500.0, {
                let picker = picker.clone();
                move || picker.change_compare(true)
            }),
            AutoplayStep::new(1800.0, {
                let press = press.clone();
                move || press.call(PressKey::Days)
            }),
            AutoplayStep::new(lead, {
                let picker = picker.clone();
                move || picker.show_days()
            }),
            AutoplayStep::new(1400.0, {
                let choose_demo_days = choose_demo_days.clone();
                move || choose_demo_days(false)
            }),
            AutoplayStep::new(700.0, move || choose_demo_days(true)),
            AutoplayStep::new(1600.0, move || press.call(PressKey::Apply)),
            AutoplayStep::new(lead, {
                let picker = picker.clone();
                move || picker.apply()
            }),
            AutoplayStep::new(3000.0, hold),
        ]);
        let options = AutoplayOptions::new().loop_after(1800.0).on_reset({
            let picker = picker.clone();
            move || picker.reset()
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let narrow = use_is_narrow(window, cx, NARROW_REM);
        let kept = use_kept_height(window, cx);
        let is_demonstrating = autoplay.is_autoplaying();
        let is_two_up = !narrow.is_narrow();
        let current_pressed = pressed();

        div()
            .look(cn([
                Look::new()
                    .relative()
                    .min_h(rems(34.0))
                    .w_full()
                    .max_w(rems(42.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                PeriodPicker::new(picker)
                    .is_two_up(is_two_up)
                    .is_demonstrating(is_demonstrating)
                    .when_some(current_pressed, |parent, pressed| parent.pressed(pressed)),
            )
            .child(autoplay.probe())
            .child(kept.probe())
            .child(narrow.probe())
    }
}
