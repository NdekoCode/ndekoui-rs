use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DateRange, DayPickerMode, DaySelection, Matcher};
use ndekoui_dioxus::focus_trap::InitialFocusTarget;
use ndekoui_dioxus::icons::{CalendarIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use self::parts::period_words::{
    PERIOD_PRESETS, Period, period_text_of, previous_period_of, read_period,
};
use self::parts::today::use_today;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_is_narrow::use_is_narrow;
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::recipes::{MENU_ITEM, POPUP_TRANSITION};
use crate::components::animated_size::{AnimatedSize, SizeAxis};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::chat_motion::Fold;
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::selected_mark::SelectedMark;
use crate::components::switch::Switch;

const REST_PHRASE: &str = "last 30 days";

const DEMO_PHRASE: &str = "since sep 3";

const SWAP_SHIFT_PX: f64 = 10.0;

const NARROW_REM: f64 = 36.0;

/// The demonstration picks from 12 days ago to 4 days ago.
const DEMO_START_DAYS_AGO: i64 = 12;

const DEMO_END_DAYS_AGO: i64 = 4;

const MARK: &str = "transition-[scale,opacity] duration-150 ease-(--ease-out-strong)";

const ROW: &str = "hover:bg-foreground/5 cursor-pointer justify-between gap-3 pr-1.5";

const TRIGGER: &str = "w-full justify-between font-normal";

const POPUP: &str =
    "surface-raised max-w-(--available-width) rounded-xl p-3 text-[13px] outline-none";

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

/// The panel's view: the periods to pick from, or the days of a calendar.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Periods,
    Days,
}

/// A period picked by its words, read again each day, or by its days.
#[derive(Clone)]
enum Selection {
    Phrase(String),
    Days(Period),
}

/// A control the demonstration presses.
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

fn mark_state_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "scale-100 opacity-100";
    }
    "scale-75 opacity-0 duration-100"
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

/// The period before `period`, as text; empty while either is unknown.
fn previous_text_of(period: Option<Period>, today: Option<CalendarDate>) -> String {
    let (Some(period), Some(today)) = (period, today) else {
        return String::new();
    };
    let previous = previous_period_of(period);
    period_text_of(previous, today)
}

/// The text trimmed, its first letter in capitals.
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

/// The words a typed period is kept as.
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

/// The days after today cannot be picked.
fn future_matchers_of(today: Option<CalendarDate>) -> Vec<Matcher> {
    let Some(today) = today else {
        return Vec::new();
    };
    vec![Matcher::After(today)]
}

/// The new step comes in from the side it was opened towards, and the old
/// one leaves on the other, as motion's `custom` looks.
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

/// The day the demonstration's range ends on, none while it is half picked.
fn demo_end_of(today: CalendarDate, is_complete: bool) -> Option<CalendarDate> {
    if !is_complete {
        return None;
    }
    let end = today.add_days(-DEMO_END_DAYS_AGO);
    Some(end)
}

/// The selector of the element the demonstration marks.
fn selector_of_mark(mark: String) -> String {
    format!("[data-ndekoui-autoplay=\"{mark}\"]")
}

fn typing() -> TypingOptions {
    TypingOptions {
        start_after: 400.0,
        character_ms: 70.0,
    }
}

/// The picker's state: the panel, its draft and what was applied.
#[derive(Clone, Copy, PartialEq)]
struct PeriodPickerState {
    today: Signal<Option<CalendarDate>>,
    is_open: Signal<bool>,
    step: Signal<Step>,
    /// 1 when the days step opens, -1 when the periods come back.
    step_shift: Signal<f64>,
    text: Signal<String>,
    draft: Signal<Selection>,
    compare: Signal<bool>,
    day_range: Signal<Option<DateRange>>,
    applied: Signal<Selection>,
    applied_compare: Signal<bool>,
}

fn use_period_picker(today: Signal<Option<CalendarDate>>) -> PeriodPickerState {
    let is_open = use_signal(|| true);
    let step = use_signal(|| Step::Periods);
    let step_shift = use_signal(|| 1.0);
    let text = use_signal(String::new);
    let draft = use_signal(rest_selection);
    let compare = use_signal(|| false);
    let day_range = use_signal(|| None);
    let applied = use_signal(rest_selection);
    let applied_compare = use_signal(|| false);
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
    /// Opens the panel on what was applied.
    fn open_panel(mut self) {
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

    fn change_open(mut self, next: bool) {
        if next {
            self.open_panel();
            return;
        }
        self.is_open.set(false);
    }

    fn change_text(mut self, next: String) {
        self.text.set(next);
    }

    fn change_compare(mut self, next: bool) {
        self.compare.set(next);
    }

    fn select_phrase(mut self, phrase: &str) {
        let phrase = phrase.to_string();
        self.draft.set(Selection::Phrase(phrase));
    }

    fn select_typed(mut self) {
        let today = *self.today.peek();
        let text = self.text.peek().clone();
        let typed_period = read_typed_period(&text, today);
        if typed_period.is_none() {
            return;
        }
        let phrase = phrase_of(&text);
        self.draft.set(Selection::Phrase(phrase));
    }

    fn choose_days(mut self, range: Option<DateRange>) {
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

    fn show_days(mut self) {
        self.step_shift.set(1.0);
        self.step.set(Step::Days);
    }

    fn show_periods(mut self) {
        self.step_shift.set(-1.0);
        self.step.set(Step::Periods);
    }

    fn apply(mut self) {
        let draft = self.draft.peek().clone();
        let compare = *self.compare.peek();
        self.applied.set(draft);
        self.applied_compare.set(compare);
        self.is_open.set(false);
    }

    fn cancel(mut self) {
        self.is_open.set(false);
    }

    fn reset(mut self) {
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

/// A period to pick: its name, its days and a mark while it is picked.
#[component]
fn PeriodRow(
    #[props(into)] label: String,
    dates: String,
    is_selected: bool,
    #[props(default)] is_pressed: bool,
    on_select: EventHandler<()>,
) -> Element {
    let pressed_look = pressed_quiet_of(is_pressed);
    let classes = cn(&[MENU_ITEM, ROW, pressed_look]);
    let pressed_text = pressed_text_of(is_selected);
    let mark_state = mark_state_of(is_selected);
    let mark_class = cn(&[MARK, mark_state]);
    rsx! {
        li {
            button {
                r#type: "button",
                aria_pressed: pressed_text,
                onclick: move |_| on_select.call(()),
                class: classes,
                span { class: "truncate", "{label}" }
                span { class: "text-muted-foreground flex shrink-0 items-center gap-2 text-xs tabular-nums",
                    "{dates}"
                    SelectedMark { class: mark_class }
                }
            }
        }
    }
}

/// A field that reads a typed period, with the period it reads as on top
/// of the presets.
#[component]
fn PeriodsStep(picker: PeriodPickerState, pressed: Option<PressKey>) -> Element {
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
    let select_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        if !is_enter {
            return;
        }
        event.prevent_default();
        picker.select_typed();
    };
    let presets = PERIOD_PRESETS.iter().map(|preset| {
        let phrase = preset.phrase;
        let period = read_typed_period(phrase, known_today);
        let dates = text_of_period(period, known_today);
        let is_selected = is_phrase_selected(&draft, phrase);
        rsx! {
            PeriodRow {
                key: "{phrase}",
                label: preset.label,
                dates,
                is_selected,
                on_select: move |_: ()| picker.select_phrase(phrase),
            }
        }
    });

    rsx! {
        div { class: "flex w-[min(20rem,calc(100vw-4rem))] flex-col gap-2",
            Input {
                aria_label: "Period",
                value: text,
                on_value_change: move |next: String| picker.change_text(next),
                onkeydown: select_on_enter,
                placeholder: "Type a period",
                autocomplete: "off",
                "spellcheck": "false",
            }
            div { class: "text-muted-foreground flex min-h-4 items-center px-0.5 text-xs",
                WordRoll { text: reads_as }
            }
            ul { class: "flex flex-col",
                if shows_typed_row {
                    PeriodRow {
                        label: typed_label,
                        dates: typed_dates,
                        is_selected: is_typed_selected,
                        is_pressed: is_typed_pressed,
                        on_select: move |_: ()| picker.select_typed(),
                    }
                }
                {presets}
            }
        }
    }
}

/// The days of one month, or two side by side when there is room, up to
/// today.
#[component]
fn DaysStep(picker: PeriodPickerState, is_two_up: bool) -> Element {
    let calendar_today = use_hook(clock_today);
    let known_today = (picker.today)();
    let draft = (picker.draft)();
    let draft_period = period_of_selection(&draft, known_today);
    let draft_text = text_of_period(draft_period, known_today);
    let day_range = (picker.day_range)();
    let selected = DaySelection::Range(day_range);
    let month_count = month_count_of(is_two_up);
    let first_month = first_shown_month_of(known_today, month_count);
    let matchers = future_matchers_of(known_today);
    let choose = move |selection: DaySelection| {
        let DaySelection::Range(range) = selection else {
            return;
        };
        picker.choose_days(range);
    };

    rsx! {
        div { class: "flex flex-col gap-1",
            div { class: "flex items-center justify-between gap-3",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| picker.show_periods(),
                    class: "-ms-2",
                    ChevronLeftIcon { class: "size-3.5" }
                    "Periods"
                }
                span { class: "text-muted-foreground text-xs tabular-nums",
                    WordRoll { text: draft_text }
                }
            }
            // A new month count mounts a new calendar, as React's `key`
            // does, so it opens on the months that end with today.
            AnimatedCalendar {
                key: "{month_count}",
                today: calendar_today,
                mode: DayPickerMode::Range,
                number_of_months: month_count,
                selected,
                on_select: choose,
                default_month: first_month,
                disabled: matchers,
            }
        }
    }
}

/// One step of the panel, sliding in as the other leaves.
#[component]
fn StepSlide(
    step: Step,
    presence: PresenceRow,
    motion: PresenceMotion,
    picker: PeriodPickerState,
    is_two_up: bool,
    pressed: Option<PressKey>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_days = step == Step::Days;
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            if is_days {
                DaysStep { picker, is_two_up }
            } else {
                PeriodsStep { picker, pressed }
            }
        }
    }
}

/// The comparison switch, the previous period it adds and the buttons that
/// close the panel.
#[component]
fn PanelFooter(picker: PeriodPickerState, pressed: Option<PressKey>) -> Element {
    let compare_id = use_id();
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
    let apply_class = pressed_quiet_of(is_apply_pressed);

    rsx! {
        div { class: "flex flex-col gap-2",
            div { class: "flex items-center justify-between gap-3",
                Label { r#for: label_for, class: "font-normal", "Compare with previous period" }
                Switch {
                    id: compare_id,
                    checked: compare,
                    on_checked_change: move |next: bool| picker.change_compare(next),
                }
            }
            Fold { open: shows_previous,
                p { class: "text-muted-foreground flex gap-1 text-xs",
                    "Previous"
                    WordRoll { text: previous_text, class: "text-foreground" }
                }
            }
            div { class: "flex justify-end gap-2",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| picker.cancel(),
                    "Cancel"
                }
                Button {
                    size: ButtonSize::Sm,
                    disabled: is_apply_disabled,
                    onclick: move |_| picker.apply(),
                    class: apply_class,
                    "Apply"
                }
            }
        }
    }
}

/// A trigger that opens a panel of periods, drawn inside `container`, with
/// the applied period and the one it is compared with under it.
#[component]
fn PeriodPicker(
    picker: PeriodPickerState,
    /// The selector of the element the panel is drawn in, so it stays
    /// inside the component.
    container: Option<String>,
    is_two_up: bool,
    /// True while a demonstration plays: it neither takes the focus nor
    /// gives it back.
    is_demonstrating: bool,
    pressed: Option<PressKey>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let leave_focus = use_callback(|_: Option<InteractionType>| InitialFocusTarget::Unchanged);
    let step = (picker.step)();
    let swap = use_swap(&step, |step: &Step| *step);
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
    let days_class = cn(&["justify-between", days_look]);
    let change_open = move |(next, _reason): (bool, OpenChangeReason)| picker.change_open(next);
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look, TRIGGER]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);

    rsx! {
        PopoverRoot { open: (picker.is_open)(), on_open_change: change_open,
            div { class: "flex w-full max-w-xs flex-col gap-1.5",
                PopoverTrigger {
                    class: trigger_class,
                    "data-slot": "button",
                    aria_label: trigger_label,
                    if has_today {
                        WordRoll { text: trigger_text }
                    } else {
                        span { "{trigger_text}" }
                    }
                    CalendarIcon { class: "text-muted-foreground size-4" }
                }
                Fold { open: shows_comparison,
                    p { class: "text-muted-foreground flex gap-1 px-1 text-xs",
                        "Compared with"
                        WordRoll { text: previous_text, class: "text-foreground" }
                    }
                }
            }
            if let Some(container) = container {
                PopoverPortal { container,
                    PopoverPositioner {
                        side: Side::Bottom,
                        align: Align::Start,
                        side_offset: 6.0,
                        class: "z-50",
                        PopoverPopup {
                            initial_focus: leave_focus,
                            final_focus: keeps_focus,
                            class: popup_class,
                            AnimatedSize { axis: SizeAxis::Both,
                                div { class: "flex flex-col gap-3",
                                    div { class: "relative",
                                        for row in swap_rows {
                                            StepSlide {
                                                key: "{row.key:?}",
                                                step: row.item,
                                                presence: row.presence,
                                                motion: step_motion,
                                                picker,
                                                is_two_up,
                                                pressed,
                                            }
                                        }
                                    }
                                    if shows_periods {
                                        Button {
                                            variant: ButtonVariant::Ghost,
                                            size: ButtonSize::Sm,
                                            onclick: move |_| picker.show_days(),
                                            class: days_class,
                                            "Pick exact days"
                                            ChevronRightIcon { class: "size-3.5 opacity-60" }
                                        }
                                    }
                                    PanelFooter { picker, pressed }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// A period typed in words (`last 2 weeks`, `Q3`, `since sep 3`) or picked
/// from presets or days, with a comparison with the period before.
#[component]
pub fn CalendarDatePicker30() -> Element {
    let today = use_today();
    let picker = use_period_picker(today);
    let (pressed, press) = use_press::<PressKey>();
    let choose_demo_days = move |is_complete: bool| {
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
    };
    let write_text = move |next: String| picker.change_text(next);
    let lead = PRESS_LEAD_MS as f64;
    let mut steps = vec![AutoplayStep::new(2400.0, hold)];
    steps.extend(typing_steps(DEMO_PHRASE, write_text, typing()));
    steps.extend([
        AutoplayStep::new(900.0, move || press.call(PressKey::Typed)),
        AutoplayStep::new(lead, move || picker.select_typed()),
        AutoplayStep::new(1500.0, move || picker.change_compare(true)),
        AutoplayStep::new(1800.0, move || press.call(PressKey::Days)),
        AutoplayStep::new(lead, move || picker.show_days()),
        AutoplayStep::new(1400.0, move || choose_demo_days(false)),
        AutoplayStep::new(700.0, move || choose_demo_days(true)),
        AutoplayStep::new(1600.0, move || press.call(PressKey::Apply)),
        AutoplayStep::new(lead, move || picker.apply()),
        AutoplayStep::new(3000.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(move || picker.reset());
    let autoplay = use_autoplay(steps, options);
    let narrow = use_is_narrow(NARROW_REM);
    let kept = use_kept_height();
    let is_demonstrating = autoplay.is_autoplaying();
    let is_two_up = !narrow.is_narrow();
    let root_mark = autoplay.mark();
    let container = root_mark.map(selector_of_mark);
    let current_pressed = pressed();

    rsx! {
        div {
            class: "relative min-h-[34rem] w-full max-w-2xl",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event.clone());
                narrow.on_mounted(event);
            },
            PeriodPicker {
                picker,
                container,
                is_two_up,
                is_demonstrating,
                pressed: current_pressed,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
