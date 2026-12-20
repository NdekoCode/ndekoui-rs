use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::inline_listbox::{InlineListbox, ListOption, label_of_value};
use self::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};
use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::{WordRoll, WordRollWord};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::hold;
use crate::components::words::noun_of;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::card::Card;
use crate::components::live_region::LiveRegion;

const WORD: &str = "text-foreground relative inline-flex cursor-pointer items-center rounded-md px-1 font-medium select-none decoration-foreground/30 underline decoration-dotted underline-offset-[6px] outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const HELD_WORD: &str = "bg-foreground/10";

const SCRUB_WORD: &str = "cursor-ew-resize touch-none";

const POPUP: &str = "absolute top-full left-0 z-30 mt-1.5 block min-w-40";

/// How far left the popup around the list `__LIST__` moves to stay
/// inside the page, from where it stands now, `__SHIFT__` pixels from its
/// own place.
const POPUP_SHIFT: &str = r#"
const listbox = document.getElementById("__LIST__");
const popup = listbox ? listbox.parentElement : null;
if (!popup) {
  return __SHIFT__;
}
const limit = document.documentElement.clientWidth - 12;
const overflow = popup.getBoundingClientRect().right - __SHIFT__ - limit;
if (overflow > 0) {
  return -overflow;
}
return 0;
"#;

/// Keeps the pointer on the number marked `__ID__` while it dials, as
/// `setPointerCapture` does in React.
const CAPTURE_POINTER: &str = r#"
const word = document.getElementById("__ID__");
if (word) {
  try {
    word.setPointerCapture(__POINTER__);
  } catch (error) {}
}
"#;

const EASE_IN_OUT: CubicBezier = CubicBezier::new(0.42, 0.0, 0.58, 1.0);
const POPUP_TRANSITION: Transition =
    Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));
const POPUP_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

const fn popup_motion(enter_shift: f64) -> PresenceMotion {
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            y: Some(enter_shift),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            y: Some(0.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition: POPUP_TRANSITION,
        delay: 0.0,
        exit_transition: POPUP_EXIT,
        exit_delay: 0.0,
    }
}

const POPUP_MOTION: PresenceMotion = popup_motion(-4.0);
const STILL_POPUP_MOTION: PresenceMotion = popup_motion(0.0);

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

fn held_of(is_held: bool) -> &'static str {
    if is_held {
        return HELD_WORD;
    }
    ""
}

fn popup_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL_POPUP_MOTION;
    }
    POPUP_MOTION
}

fn shown_id_of(is_mounted: bool, id: &str) -> Option<String> {
    if is_mounted {
        return Some(id.to_string());
    }
    None
}

/// A word of the sentence that opens a list of other words under it.
#[component]
fn ChoiceWord(#[props(into)] label: String, control: InlineListboxControl) -> Element {
    let options = control.options;
    let root_id = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_root_id = shown_id_of(is_mounted(), &root_id);
    let should_reduce_motion = use_prefers_reduced_motion();
    let listbox = use_inline_listbox(control, shown_root_id.clone());
    let is_open = listbox.is_open();
    let current_label = label_of_value(options, control.value);
    let presence = use_presence(is_open, popup_motion_of(should_reduce_motion()));
    let mut popup_left = use_signal(|| 0.0_f64);
    let is_popup_mounted = presence.is_mounted();
    let list_id = listbox.list_id();
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive(
        (&is_open, &is_popup_mounted),
        move |(_is_open, is_popup_mounted)| {
            if !is_popup_mounted {
                return;
            }
            let shift = *popup_left.peek();
            let script = POPUP_SHIFT.replace("__LIST__", &list_id);
            let script = script.replace("__SHIFT__", &shift.to_string());
            spawn(async move {
                let answer = document::eval(&script).join::<f64>().await;
                let Ok(next) = answer else {
                    return;
                };
                popup_left.set(next);
            });
        },
    ));
    let toggle = move |_| {
        if is_open {
            listbox.close();
            return;
        }
        listbox.open_around();
    };
    let handle_key = move |event: KeyboardEvent| listbox.handle_key(&event);
    let classes = cn(&[WORD, held_of(is_open)]);
    let left = popup_left();
    let look = presence.style();
    let popup_style = format!("left: {left}px;{look}");
    let on_highlight = move |next: Option<&'static str>| listbox.change_highlight(next);
    let on_pick = move |next: &'static str| listbox.pick(next);
    rsx! {
        span {
            id: shown_root_id,
            onmounted: move |_| is_mounted.set(true),
            class: "relative inline-block",
            button {
                r#type: "button",
                role: "combobox",
                "aria-label": "{label}: {current_label}",
                "aria-haspopup": "listbox",
                "aria-expanded": "{is_open}",
                "aria-controls": listbox.controls_id(),
                "aria-activedescendant": listbox.active_id(),
                onclick: toggle,
                onkeydown: handle_key,
                class: classes,
                "{current_label}"
            }
            if is_popup_mounted {
                span {
                    style: popup_style,
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    class: POPUP,
                    InlineListbox {
                        id: listbox.list_id(),
                        label: label.clone(),
                        options,
                        value: control.value,
                        highlighted: listbox.active_value(),
                        on_highlight,
                        on_pick,
                    }
                }
            }
        }
    }
}

/// Where a dial started.
#[derive(Clone, Copy)]
struct Dial {
    start_x: f64,
    start_value: i32,
    has_moved: bool,
}

const DIAL_THRESHOLD_PX: f64 = 3.0;
const PAGE_STEPS: i32 = 10;

const HANDLED_KEYS: [&str; 8] = [
    "ArrowLeft",
    "ArrowDown",
    "ArrowRight",
    "ArrowUp",
    "PageDown",
    "PageUp",
    "Home",
    "End",
];

fn is_decrease_key(key: &str) -> bool {
    key == "ArrowLeft" || key == "ArrowDown"
}

fn is_increase_key(key: &str) -> bool {
    key == "ArrowRight" || key == "ArrowUp"
}

/// A number of the sentence dialed by dragging it sideways, or with the
/// arrow keys.
#[component]
fn ScrubWord(
    #[props(into)] label: String,
    value: i32,
    min: i32,
    max: i32,
    pixels_per_step: f64,
    #[props(into)] value_text: String,
    on_value_change: Callback<i32>,
    #[props(default)] is_dialing: bool,
    children: Element,
) -> Element {
    let word_id = use_id();
    let mut is_mounted = use_signal(|| false);
    let shown_word_id = shown_id_of(is_mounted(), &word_id);
    let dial = use_hook(|| CopyValue::new(None::<Dial>));
    let mut is_dragging = use_signal(|| false);
    let is_held = is_dragging() || is_dialing;
    let change = move |next: i32| {
        let bounded = next.clamp(min, max);
        if bounded != value {
            on_value_change.call(bounded);
        }
    };
    let start_dial = move |event: PointerEvent| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        let pointer_text = event.pointer_id().to_string();
        let script = CAPTURE_POINTER.replace("__ID__", &word_id);
        let script = script.replace("__POINTER__", &pointer_text);
        document::eval(&script);
        let start = Dial {
            start_x: event.client_coordinates().x,
            start_value: value,
            has_moved: false,
        };
        let mut dial = dial;
        dial.set(Some(start));
        is_dragging.set(true);
    };
    let move_dial = move |event: PointerEvent| {
        let Some(mut start) = dial.cloned() else {
            return;
        };
        let travel = event.client_coordinates().x - start.start_x;
        if travel.abs() >= DIAL_THRESHOLD_PX {
            start.has_moved = true;
            let mut dial = dial;
            dial.set(Some(start));
        }
        if !start.has_moved {
            return;
        }
        let steps = (travel / pixels_per_step).round() as i32;
        change(start.start_value + steps);
    };
    let mut end_dial = move || {
        let mut dial = dial;
        dial.set(None);
        is_dragging.set(false);
    };
    let step_with_keys = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if is_decrease_key(&key) {
            change(value - 1);
        }
        if is_increase_key(&key) {
            change(value + 1);
        }
        if key == "PageDown" {
            change(value - PAGE_STEPS);
        }
        if key == "PageUp" {
            change(value + PAGE_STEPS);
        }
        if key == "Home" {
            change(min);
        }
        if key == "End" {
            change(max);
        }
        let is_handled = HANDLED_KEYS.contains(&key.as_str());
        if is_handled {
            event.prevent_default();
        }
    };
    let classes = cn(&[WORD, SCRUB_WORD, held_of(is_held)]);
    rsx! {
        span {
            id: shown_word_id,
            onmounted: move |_| is_mounted.set(true),
            role: "spinbutton",
            tabindex: "0",
            "aria-label": "{label}",
            "aria-valuemin": "{min}",
            "aria-valuemax": "{max}",
            "aria-valuenow": "{value}",
            "aria-valuetext": "{value_text}",
            onpointerdown: start_dial,
            onpointermove: move_dial,
            onpointerup: move |_| end_dial(),
            onpointercancel: move |_| end_dial(),
            onkeydown: step_with_keys,
            class: classes,
            {children}
        }
    }
}

/// The backup rule the sentence says.
#[derive(Clone, Copy, PartialEq)]
struct Rule {
    frequency: &'static str,
    hour: i32,
    copies: i32,
    scope: &'static str,
}

const FREQUENCIES: [ListOption; 3] = [
    ListOption {
        value: "day",
        label: "day",
    },
    ListOption {
        value: "week",
        label: "week",
    },
    ListOption {
        value: "month",
        label: "month",
    },
];

const SCOPES: [ListOption; 3] = [
    ListOption {
        value: "all",
        label: "all projects",
    },
    ListOption {
        value: "active",
        label: "active projects",
    },
    ListOption {
        value: "one",
        label: "this project",
    },
];

const MIN_COPIES: i32 = 1;
const MAX_COPIES: i32 = 90;
const LAST_HOUR: i32 = 23;

const RESTING_RULE: Rule = Rule {
    frequency: "day",
    hour: 2,
    copies: 30,
    scope: "all",
};

fn is_frequency(value: &str) -> bool {
    FREQUENCIES.iter().any(|option| option.value == value)
}

fn is_scope(value: &str) -> bool {
    SCOPES.iter().any(|option| option.value == value)
}

fn gigabytes_per_copy_of(scope: &str) -> f64 {
    match scope {
        "all" => 4.2,
        "active" => 2.4,
        _ => 0.8,
    }
}

fn hour_text_of(hour: i32) -> String {
    format!("{hour:02}:00")
}

fn stored_gigabytes_of(rule: Rule) -> i32 {
    let per_copy = gigabytes_per_copy_of(rule.scope);
    let stored = per_copy * f64::from(rule.copies);
    stored.round() as i32
}

fn count_of(copies: i32) -> usize {
    copies.unsigned_abs() as usize
}

fn copy_noun_of(copies: i32) -> String {
    noun_of(count_of(copies), "copy", Some("copies"))
}

/// The numbers stay the same words while they change, so only the digits
/// roll.
fn explanation_of(rule: Rule) -> Vec<WordRollWord> {
    let stored = stored_gigabytes_of(rule);
    let unit = noun_of(count_of(rule.copies), rule.frequency, None);
    let copies_value = f64::from(rule.copies);
    let stored_value = f64::from(stored);
    let copies_word = WordRollWord::node(
        "copies",
        rule.copies.to_string(),
        rsx! {
            MotionNumber { value: copies_value }
        },
    );
    let stored_word = WordRollWord::node(
        "stored",
        format!("{stored} GB"),
        rsx! {
            MotionNumber { value: stored_value, suffix: " GB" }
        },
    );
    vec![
        "Restores".into(),
        "the".into(),
        "last".into(),
        copies_word,
        unit.into(),
        "·".into(),
        "about".into(),
        stored_word,
    ]
}

fn spoken_rule_of(rule: Rule) -> String {
    let frequency = rule.frequency;
    let time = hour_text_of(rule.hour);
    let copies = rule.copies;
    let copy_noun = copy_noun_of(copies);
    let scope = label_of_value(&SCOPES, rule.scope);
    format!("Back up every {frequency} at {time} and keep {copies} {copy_noun} for {scope}")
}

/// A word of the sentence that opens a list.
#[derive(Clone, Copy, PartialEq)]
enum WordId {
    Frequency,
    Scope,
}

/// A number of the sentence that dials.
#[derive(Clone, Copy, PartialEq)]
enum DialId {
    Hour,
    Copies,
}

/// The highlighted row of each list.
#[derive(Clone, Copy, PartialEq)]
struct Highlights {
    frequency: Option<&'static str>,
    scope: Option<&'static str>,
}

const NO_HIGHLIGHTS: Highlights = Highlights {
    frequency: None,
    scope: None,
};

impl Highlights {
    fn of(self, id: WordId) -> Option<&'static str> {
        match id {
            WordId::Frequency => self.frequency,
            WordId::Scope => self.scope,
        }
    }

    fn put(&mut self, id: WordId, value: Option<&'static str>) {
        match id {
            WordId::Frequency => self.frequency = value,
            WordId::Scope => self.scope = value,
        }
    }
}

fn word_value_of(rule: Rule, id: WordId) -> &'static str {
    match id {
        WordId::Frequency => rule.frequency,
        WordId::Scope => rule.scope,
    }
}

/// A backup rule written as a sentence: its words open lists and its
/// numbers dial sideways, played on their own until a person takes over.
#[component]
pub fn Select53() -> Element {
    let mut rule = use_signal(|| RESTING_RULE);
    let mut open_id = use_signal(|| None::<WordId>);
    let mut highlights = use_signal(|| NO_HIGHLIGHTS);
    let mut dialing = use_signal(|| None::<DialId>);
    let mut announcement = use_signal(String::new);
    let mut highlight_for = move |id: WordId, value: Option<&'static str>| {
        highlights.write().put(id, value);
    };
    let mut open_list = move |id: WordId| {
        open_id.set(Some(id));
        let value = word_value_of(*rule.peek(), id);
        highlight_for(id, Some(value));
    };
    let mut change_open = move |id: WordId, is_open: bool| {
        if is_open {
            open_id.set(Some(id));
            return;
        }
        let is_this = *open_id.peek() == Some(id);
        if is_this {
            open_id.set(None);
        }
    };
    let mut set_frequency = move |value: &'static str| {
        if is_frequency(value) {
            rule.write().frequency = value;
        }
    };
    let mut set_scope = move |value: &'static str| {
        if is_scope(value) {
            rule.write().scope = value;
        }
    };
    let mut set_hour = move |hour: i32| rule.write().hour = hour;
    let mut set_copies = move |copies: i32| rule.write().copies = copies;
    let mut pick_from_demo = move |id: WordId, value: &'static str| {
        if id == WordId::Frequency {
            set_frequency(value);
        }
        if id == WordId::Scope {
            set_scope(value);
        }
        open_id.set(None);
        highlight_for(id, None);
    };
    let mut steps = vec![
        AutoplayStep::new(2400.0, move || open_list(WordId::Frequency)),
        AutoplayStep::new(900.0, move || {
            highlight_for(WordId::Frequency, Some("week"))
        }),
        AutoplayStep::new(700.0, move || pick_from_demo(WordId::Frequency, "week")),
        AutoplayStep::new(1500.0, move || dialing.set(Some(DialId::Copies))),
    ];
    for copies in [33, 36, 39, 42, 45, 48] {
        steps.push(AutoplayStep::new(130.0, move || set_copies(copies)));
    }
    steps.push(AutoplayStep::new(500.0, move || dialing.set(None)));
    steps.push(AutoplayStep::new(1300.0, move || {
        dialing.set(Some(DialId::Hour))
    }));
    for hour in [3, 4, 5] {
        steps.push(AutoplayStep::new(130.0, move || set_hour(hour)));
    }
    steps.push(AutoplayStep::new(500.0, move || dialing.set(None)));
    steps.push(AutoplayStep::new(1300.0, move || open_list(WordId::Scope)));
    steps.push(AutoplayStep::new(900.0, move || {
        highlight_for(WordId::Scope, Some("active"));
    }));
    steps.push(AutoplayStep::new(700.0, move || {
        pick_from_demo(WordId::Scope, "active");
    }));
    steps.push(AutoplayStep::new(1800.0, hold));
    let autoplay = use_autoplay(
        steps,
        AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
            rule.set(RESTING_RULE);
            open_id.set(None);
            highlights.set(NO_HIGHLIGHTS);
            dialing.set(None);
        }),
    );
    let kept = use_kept_height();
    let choose_frequency = move |value: &'static str| {
        if !is_frequency(value) {
            return;
        }
        set_frequency(value);
        let next = *rule.peek();
        announcement.set(spoken_rule_of(next));
    };
    let choose_scope = move |value: &'static str| {
        if !is_scope(value) {
            return;
        }
        set_scope(value);
        let next = *rule.peek();
        announcement.set(spoken_rule_of(next));
    };
    let shown = rule();
    let shown_open_id = open_id();
    let shown_highlights = highlights();
    let shown_dialing = dialing();
    let frequency_control = InlineListboxControl {
        options: &FREQUENCIES,
        value: shown.frequency,
        on_value_change: Callback::new(choose_frequency),
        open: shown_open_id == Some(WordId::Frequency),
        on_open_change: Callback::new(move |is_open: bool| change_open(WordId::Frequency, is_open)),
        highlighted: shown_highlights.of(WordId::Frequency),
        on_highlighted_change: Callback::new(move |value: Option<&'static str>| {
            highlight_for(WordId::Frequency, value);
        }),
    };
    let scope_control = InlineListboxControl {
        options: &SCOPES,
        value: shown.scope,
        on_value_change: Callback::new(choose_scope),
        open: shown_open_id == Some(WordId::Scope),
        on_open_change: Callback::new(move |is_open: bool| change_open(WordId::Scope, is_open)),
        highlighted: shown_highlights.of(WordId::Scope),
        on_highlighted_change: Callback::new(move |value: Option<&'static str>| {
            highlight_for(WordId::Scope, value);
        }),
    };
    let copy_noun = copy_noun_of(shown.copies);
    let hour_text = hour_text_of(shown.hour);
    let copies_text = format!("{} {copy_noun}", shown.copies);
    let is_dialing_hour = shown_dialing == Some(DialId::Hour);
    let is_dialing_copies = shown_dialing == Some(DialId::Copies);
    let hour_value = f64::from(shown.hour);
    let copies_value = f64::from(shown.copies);
    let words = explanation_of(shown);
    rsx! {
        div {
            class: "min-h-[18rem] w-full max-w-md pb-10",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            Card { class: "gap-4 px-5",
                div { class: "flex items-center justify-between gap-2",
                    span { class: "text-muted-foreground text-xs font-medium", "Backup rule" }
                    Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                }
                div {
                    role: "group",
                    "aria-label": "Backup rule",
                    class: "text-muted-foreground text-lg leading-10",
                    "Back up every "
                    ChoiceWord { label: "Frequency", control: frequency_control }
                    " at "
                    ScrubWord {
                        label: "Time of day",
                        value: shown.hour,
                        min: 0,
                        max: LAST_HOUR,
                        pixels_per_step: 14.0,
                        value_text: hour_text,
                        on_value_change: move |hour: i32| set_hour(hour),
                        is_dialing: is_dialing_hour,
                        MotionNumber {
                            value: hour_value,
                            format: TWO_DIGITS,
                            suffix: ":00",
                        }
                    }
                    " and keep "
                    ScrubWord {
                        label: "Copies to keep",
                        value: shown.copies,
                        min: MIN_COPIES,
                        max: MAX_COPIES,
                        pixels_per_step: 4.0,
                        value_text: copies_text,
                        on_value_change: move |copies: i32| set_copies(copies),
                        is_dialing: is_dialing_copies,
                        MotionNumber { value: copies_value }
                    }
                    " {copy_noun} for "
                    ChoiceWord { label: "Projects", control: scope_control }
                }
                div { class: "flex flex-col gap-1",
                    WordRoll { words, class: "text-sm" }
                    p { class: "text-muted-foreground text-xs",
                        "Tap a word to pick another, drag a number sideways to dial it"
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
