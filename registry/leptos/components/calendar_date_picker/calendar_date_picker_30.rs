use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DateRange, DayPickerMode, DaySelection, Matcher};
use ndekoui_leptos::focus_trap::InitialFocusTarget;
use ndekoui_leptos::icons::{CalendarIcon, ChevronLeftIcon, ChevronRightIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::popover::{
    Align, InteractionType, OpenChangeReason, PopoverPopup, PopoverPortal, PopoverPositioner,
    PopoverRoot, PopoverTrigger, Side,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::period_words::{
    PERIOD_PRESETS, Period, period_text_of, previous_period_of, read_period,
};
use super::parts::today::use_today;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{
    Autoplay, AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, hold, pressed_quiet_of, use_press};
use crate::components::lib::recipes::{MENU_ITEM, POPUP_TRANSITION};
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::switch::Switch;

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
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Step {
    Periods,
    Days,
}

/// A period picked by its words, read again each day, or by its days.
#[derive(Clone, PartialEq)]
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

fn typing() -> TypingOptions {
    TypingOptions {
        start_after: 400.0,
        character_ms: 70.0,
    }
}

/// The picker's state: the panel, its draft and what was applied.
#[derive(Clone, Copy)]
struct PeriodPickerState {
    today: Signal<Option<CalendarDate>>,
    is_open: RwSignal<bool>,
    step: RwSignal<Step>,
    /// 1 when the days step opens, -1 when the periods come back.
    step_shift: RwSignal<f64>,
    text: RwSignal<String>,
    draft: RwSignal<Selection>,
    compare: RwSignal<bool>,
    day_range: RwSignal<Option<DateRange>>,
    applied: RwSignal<Selection>,
    applied_compare: RwSignal<bool>,
}

fn use_period_picker(today: Signal<Option<CalendarDate>>) -> PeriodPickerState {
    PeriodPickerState {
        today,
        is_open: RwSignal::new(true),
        step: RwSignal::new(Step::Periods),
        step_shift: RwSignal::new(1.0),
        text: RwSignal::new(String::new()),
        draft: RwSignal::new(rest_selection()),
        compare: RwSignal::new(false),
        day_range: RwSignal::new(None),
        applied: RwSignal::new(rest_selection()),
        applied_compare: RwSignal::new(false),
    }
}

impl PeriodPickerState {
    /// Opens the panel on what was applied.
    fn open_panel(&self) {
        let today = self.today.get_untracked();
        let applied = self.applied.get_untracked();
        let applied_compare = self.applied_compare.get_untracked();
        let day_range = range_of_selection(&applied, today);
        self.draft.set(applied);
        self.compare.set(applied_compare);
        self.step.set(Step::Periods);
        self.text.set(String::new());
        self.day_range.set(day_range);
        self.is_open.set(true);
    }

    fn change_open(&self, next: bool) {
        if next {
            self.open_panel();
            return;
        }
        self.is_open.set(false);
    }

    fn select_phrase(&self, phrase: &str) {
        let phrase = phrase.to_string();
        self.draft.set(Selection::Phrase(phrase));
    }

    fn select_typed(&self) {
        let today = self.today.get_untracked();
        let text = self.text.get_untracked();
        let typed_period = read_typed_period(&text, today);
        if typed_period.is_none() {
            return;
        }
        let phrase = phrase_of(&text);
        self.draft.set(Selection::Phrase(phrase));
    }

    fn choose_days(&self, range: Option<DateRange>) {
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

    fn show_days(&self) {
        self.step_shift.set(1.0);
        self.step.set(Step::Days);
    }

    fn show_periods(&self) {
        self.step_shift.set(-1.0);
        self.step.set(Step::Periods);
    }

    fn apply(&self) {
        let draft = self.draft.get_untracked();
        let compare = self.compare.get_untracked();
        self.applied.set(draft);
        self.applied_compare.set(compare);
        self.is_open.set(false);
    }

    fn cancel(&self) {
        self.is_open.set(false);
    }

    fn reset(&self) {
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
    #[prop(into)] label: MaybeProp<String>,
    #[prop(into)] dates: Signal<String>,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into, optional)] is_pressed: Signal<bool>,
    on_select: Callback<()>,
) -> impl IntoView {
    let class = move || {
        let is_held = is_pressed.get();
        let pressed_look = pressed_quiet_of(is_held);
        cn(&[MENU_ITEM, ROW, pressed_look])
    };
    let pressed_text = move || pressed_text_of(is_selected.get());
    let mark_class = Signal::derive(move || {
        let state = mark_state_of(is_selected.get());
        cn(&[MARK, state])
    });
    view! {
        <li>
            <button
                type="button"
                aria-pressed=pressed_text
                on:click=move |_| on_select.run(())
                class=class
            >
                <span class="truncate">{move || label.get()}</span>
                <span class="text-muted-foreground flex shrink-0 items-center gap-2 text-xs tabular-nums">
                    {move || dates.get()}
                    <SelectedMark class=mark_class />
                </span>
            </button>
        </li>
    }
}

/// A field that reads a typed period, with the period it reads as on top
/// of the presets.
#[component]
fn PeriodsStep(picker: PeriodPickerState, pressed: Signal<Option<PressKey>>) -> impl IntoView {
    let today = picker.today;
    let text = picker.text;
    let typed_period = Memo::new(move |_| {
        let known_today = today.get();
        text.with(|text| read_typed_period(text, known_today))
    });
    let reads_as = Signal::derive(move || {
        let known_today = today.get();
        let period = typed_period.get();
        text.with(|text| reads_as_of(text, period, known_today))
    });
    let shows_typed_row = move || {
        let has_typed_period = typed_period.with(Option::is_some);
        let is_preset_text = text.with(|text| is_preset(text));
        has_typed_period && !is_preset_text
    };
    let typed_label = Signal::derive(move || text.with(|text| capitalized(text)));
    let typed_dates = Signal::derive(move || {
        let known_today = today.get();
        let period = typed_period.get();
        text_of_period(period, known_today)
    });
    let is_typed_selected = Signal::derive(move || {
        let phrase = text.with(|text| phrase_of(text));
        picker
            .draft
            .with(|draft| is_phrase_selected(draft, &phrase))
    });
    let is_typed_pressed = Signal::derive(move || {
        let held = pressed.get();
        held == Some(PressKey::Typed)
    });
    let select_typed = Callback::new(move |_: ()| picker.select_typed());
    let select_on_enter = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        if !is_enter {
            return;
        }
        event.prevent_default();
        picker.select_typed();
    };
    let change_text = move |next: String| text.set(next);
    let presets = move || {
        PERIOD_PRESETS
            .iter()
            .map(move |preset| {
                let phrase = preset.phrase;
                let label = preset.label;
                let dates = Signal::derive(move || {
                    let known_today = today.get();
                    let period = read_typed_period(phrase, known_today);
                    text_of_period(period, known_today)
                });
                let is_selected = Signal::derive(move || {
                    picker.draft.with(|draft| is_phrase_selected(draft, phrase))
                });
                let select = Callback::new(move |_: ()| picker.select_phrase(phrase));
                view! {
                    <PeriodRow label=label dates=dates is_selected=is_selected on_select=select />
                }
            })
            .collect_view()
    };

    view! {
        <div class="flex w-[min(20rem,calc(100vw-4rem))] flex-col gap-2">
            <Input
                attr:aria-label="Period"
                value=text
                on_value_change=change_text
                on:keydown=select_on_enter
                attr:placeholder="Type a period"
                attr:autocomplete="off"
                attr:spellcheck="false"
            />
            <div class="text-muted-foreground flex min-h-4 items-center px-0.5 text-xs">
                <WordRoll text=reads_as />
            </div>
            <ul class="flex flex-col">
                <Show when=shows_typed_row>
                    <PeriodRow
                        label=typed_label
                        dates=typed_dates
                        is_selected=is_typed_selected
                        is_pressed=is_typed_pressed
                        on_select=select_typed
                    />
                </Show>
                {presets}
            </ul>
        </div>
    }
}

/// The days of one month, or two side by side when there is room, up to
/// today.
#[component]
fn DaysStep(picker: PeriodPickerState, is_two_up: Signal<bool>) -> impl IntoView {
    let today = picker.today;
    let calendar_today = clock_today();
    let draft_text = Signal::derive(move || {
        let known_today = today.get();
        let period = picker
            .draft
            .with(|draft| period_of_selection(draft, known_today));
        text_of_period(period, known_today)
    });
    let selected = Signal::derive(move || {
        let range = picker.day_range.get();
        DaySelection::Range(range)
    });
    let matchers = Signal::derive(move || {
        let known_today = today.get();
        future_matchers_of(known_today)
    });
    let choose = move |selection: DaySelection| {
        let DaySelection::Range(range) = selection else {
            return;
        };
        picker.choose_days(range);
    };
    // A new month count mounts a new calendar, as React's `key` does, so
    // it opens on the months that end with today.
    let calendar = move || {
        let shows_two = is_two_up.get();
        let month_count = month_count_of(shows_two);
        let known_today = today.get_untracked();
        let first_month = first_shown_month_of(known_today, month_count);
        view! {
            <AnimatedCalendar
                today=calendar_today
                mode=DayPickerMode::Range
                number_of_months=month_count
                selected=selected
                on_select=choose
                default_month=first_month
                disabled=matchers
            />
        }
    };

    view! {
        <div class="flex flex-col gap-1">
            <div class="flex items-center justify-between gap-3">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| picker.show_periods()
                    class="-ms-2"
                >
                    <ChevronLeftIcon class="size-3.5" />
                    "Periods"
                </Button>
                <span class="text-muted-foreground text-xs tabular-nums">
                    <WordRoll text=draft_text />
                </span>
            </div>
            {calendar}
        </div>
    }
}

/// One step of the panel, sliding in as the other leaves.
#[component]
fn StepSlide(
    step: Step,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    picker: PeriodPickerState,
    is_two_up: Signal<bool>,
    pressed: Signal<Option<PressKey>>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {step_view_of(step, picker, is_two_up, pressed)}
        </div>
    }
}

fn step_view_of(
    step: Step,
    picker: PeriodPickerState,
    is_two_up: Signal<bool>,
    pressed: Signal<Option<PressKey>>,
) -> AnyView {
    if step == Step::Days {
        return view! { <DaysStep picker=picker is_two_up=is_two_up /> }.into_any();
    }
    view! { <PeriodsStep picker=picker pressed=pressed /> }.into_any()
}

/// The comparison switch, the previous period it adds and the buttons that
/// close the panel.
#[component]
fn PanelFooter(picker: PeriodPickerState, pressed: Signal<Option<PressKey>>) -> impl IntoView {
    let compare_id = use_id();
    let label_for = compare_id.clone();
    let today = picker.today;
    let period = Memo::new(move |_| {
        let known_today = today.get();
        picker
            .draft
            .with(|draft| period_of_selection(draft, known_today))
    });
    let has_period = Signal::derive(move || period.with(Option::is_some));
    let shows_previous = Signal::derive(move || {
        let compares = picker.compare.get();
        let has_draft_period = has_period.get();
        let has_today = today.with(Option::is_some);
        compares && has_draft_period && has_today
    });
    let previous_text = Signal::derive(move || {
        let known_today = today.get();
        let draft_period = period.get();
        previous_text_of(draft_period, known_today)
    });
    let is_apply_disabled = Signal::derive(move || !has_period.get());
    let apply_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Apply);
        let pressed_look = pressed_quiet_of(is_pressed);
        pressed_look.to_string()
    });

    view! {
        <div class="flex flex-col gap-2">
            <div class="flex items-center justify-between gap-3">
                <Label attr:r#for=label_for class="font-normal">
                    "Compare with previous period"
                </Label>
                <Switch
                    id=compare_id
                    checked=picker.compare
                    on_checked_change=move |next: bool| picker.compare.set(next)
                />
            </div>
            <Fold open=shows_previous>
                <p class="text-muted-foreground flex gap-1 text-xs">
                    "Previous"
                    <WordRoll text=previous_text class="text-foreground" />
                </p>
            </Fold>
            <div class="flex justify-end gap-2">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| picker.cancel()
                >
                    "Cancel"
                </Button>
                <Button
                    size=ButtonSize::Sm
                    disabled=is_apply_disabled
                    on_click=move |_: ev::MouseEvent| picker.apply()
                    class=apply_class
                >
                    "Apply"
                </Button>
            </div>
        </div>
    }
}

/// The trigger's label: plain text until today is known, then rolling
/// from one period to the next.
fn trigger_label_view(has_today: bool, text: Signal<String>) -> AnyView {
    if has_today {
        return view! { <WordRoll text=text /> }.into_any();
    }
    view! { <span>{move || text.get()}</span> }.into_any()
}

/// A trigger that opens a panel of periods, drawn inside `container`, with
/// the applied period and the one it is compared with under it.
#[component]
fn PeriodPicker(
    picker: PeriodPickerState,
    /// The element the panel is drawn in, so it stays inside the component.
    container: Signal<Option<Element>, LocalStorage>,
    is_two_up: Signal<bool>,
    /// True while a demonstration plays: it neither takes the focus nor
    /// gives it back.
    is_demonstrating: Signal<bool>,
    pressed: Signal<Option<PressKey>>,
) -> impl IntoView {
    let today = picker.today;
    let should_reduce_motion = use_prefers_reduced_motion();
    let step_motion = Signal::derive(move || {
        let reduces = should_reduce_motion.get();
        let direction = picker.step_shift.get();
        step_motion_of(reduces, direction)
    });
    let keeps_focus = Signal::derive(move || !is_demonstrating.get());
    let applied_period = Memo::new(move |_| {
        let known_today = today.get();
        picker
            .applied
            .with(|applied| period_of_selection(applied, known_today))
    });
    let trigger_text = Signal::derive(move || {
        let known_today = today.get();
        let period = applied_period.get();
        text_of_period(period, known_today)
    });
    let previous_text = Signal::derive(move || {
        let known_today = today.get();
        let period = applied_period.get();
        previous_text_of(period, known_today)
    });
    let shows_comparison = Signal::derive(move || {
        let compares = picker.applied_compare.get();
        let has_period = applied_period.with(Option::is_some);
        compares && has_period
    });
    let trigger_label = move || {
        let text = trigger_text.get();
        format!("Period: {text}")
    };
    let has_today = Memo::new(move |_| today.with(Option::is_some));
    let label_view = move || trigger_label_view(has_today.get(), trigger_text);
    let swap = use_swap(picker.step, |step: &Step| *step);
    let shows_periods = move || picker.step.get() == Step::Periods;
    let days_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Days);
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["justify-between", pressed_look])
    });
    let change_open = move |(next, _reason): (bool, OpenChangeReason)| picker.change_open(next);
    let leave_focus = Callback::new(|_: Option<InteractionType>| InitialFocusTarget::Unchanged);
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look, TRIGGER]);
    let popup_class = cn(&[POPUP, POPUP_TRANSITION]);
    let popup_class = StoredValue::new(popup_class);

    view! {
        <PopoverRoot open=picker.is_open on_open_change=change_open>
            <div class="flex w-full max-w-xs flex-col gap-1.5">
                <PopoverTrigger
                    class=trigger_class
                    attr:data-slot="button"
                    attr:aria-label=trigger_label
                >
                    {label_view}
                    <CalendarIcon class="text-muted-foreground size-4" />
                </PopoverTrigger>
                <Fold open=shows_comparison>
                    <p class="text-muted-foreground flex gap-1 px-1 text-xs">
                        "Compared with"
                        <WordRoll text=previous_text class="text-foreground" />
                    </p>
                </Fold>
            </div>
            <PopoverPortal container=container>
                <PopoverPositioner
                    side=Side::Bottom
                    align=Align::Start
                    side_offset=6.0
                    class="z-50"
                >
                    <PopoverPopup
                        initial_focus=leave_focus
                        final_focus=keeps_focus
                        class=popup_class.get_value()
                    >
                        <AnimatedSize axis=SizeAxis::Both>
                            <div class="flex flex-col gap-3">
                                <div class="relative">
                                    <For each=move || swap.rows() key=|row| row.key let:row>
                                        <StepSlide
                                            step=row.item
                                            presence=row.presence
                                            motion=step_motion
                                            picker=picker
                                            is_two_up=is_two_up
                                            pressed=pressed
                                        />
                                    </For>
                                </div>
                                <Show when=shows_periods>
                                    <Button
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::Sm
                                        on_click=move |_: ev::MouseEvent| picker.show_days()
                                        class=days_class
                                    >
                                        "Pick exact days"
                                        <ChevronRightIcon class="size-3.5 opacity-60" />
                                    </Button>
                                </Show>
                                <PanelFooter picker=picker pressed=pressed />
                            </div>
                        </AnimatedSize>
                    </PopoverPopup>
                </PopoverPositioner>
            </PopoverPortal>
        </PopoverRoot>
    }
}

/// A period typed in words (`last 2 weeks`, `Q3`, `since sep 3`) or picked
/// from presets or days, with a comparison with the period before.
#[component]
pub fn CalendarDatePicker30() -> impl IntoView {
    let today = use_today();
    let picker = use_period_picker(today);
    let (pressed, press) = use_press::<PressKey>();
    let choose_demo_days = move |is_complete: bool| {
        let Some(known_today) = today.get_untracked() else {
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
    let write_text = Callback::new(move |next: String| picker.text.set(next));
    let lead = PRESS_LEAD_MS as f64;
    let mut steps = vec![AutoplayStep::new(2400.0, hold)];
    steps.extend(typing_steps(DEMO_PHRASE, write_text, typing()));
    steps.extend([
        AutoplayStep::new(900.0, move || press.run(PressKey::Typed)),
        AutoplayStep::new(lead, move || picker.select_typed()),
        AutoplayStep::new(1500.0, move || picker.compare.set(true)),
        AutoplayStep::new(1800.0, move || press.run(PressKey::Days)),
        AutoplayStep::new(lead, move || picker.show_days()),
        AutoplayStep::new(1400.0, move || choose_demo_days(false)),
        AutoplayStep::new(700.0, move || choose_demo_days(true)),
        AutoplayStep::new(1600.0, move || press.run(PressKey::Apply)),
        AutoplayStep::new(lead, move || picker.apply()),
        AutoplayStep::new(3000.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(1800.0)
        .on_reset(move || picker.reset());
    let Autoplay {
        node_ref: root_ref,
        is_autoplaying,
        ..
    } = use_autoplay::<Div>(steps, options);
    let is_narrow = use_is_narrow(root_ref, NARROW_REM);
    use_kept_height(root_ref);
    let is_two_up = Signal::derive(move || !is_narrow.get());
    let container = Signal::derive_local(move || {
        let root = root_ref.get();
        root.map(Element::from)
    });

    view! {
        <div node_ref=root_ref class="relative min-h-[34rem] w-full max-w-2xl">
            <PeriodPicker
                picker=picker
                container=container
                is_two_up=is_two_up
                is_demonstrating=is_autoplaying
                pressed=pressed
            />
        </div>
    }
}
