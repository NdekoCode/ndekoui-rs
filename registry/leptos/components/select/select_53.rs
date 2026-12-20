use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::inline_listbox::{InlineListbox, ListOption, label_of_value};
use super::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::words::noun_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;

const WORD: &str = "text-foreground relative inline-flex cursor-pointer items-center rounded-md px-1 font-medium select-none decoration-foreground/30 underline decoration-dotted underline-offset-[6px] outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const HELD_WORD: &str = "bg-foreground/10";

const SCRUB_WORD: &str = "cursor-ew-resize touch-none";

const POPUP: &str = "absolute top-full left-0 z-30 mt-1.5 block min-w-40";

const VIEWPORT_MARGIN_PX: f64 = 12.0;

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

fn expanded_of(is_open: bool) -> &'static str {
    if is_open {
        return "true";
    }
    "false"
}

/// How far left the popup of the list `list_id` moves to stay inside the
/// page, from where it stands now, `shift` pixels from its own place.
fn popup_shift_of(list_id: &str, shift: f64) -> f64 {
    let Some(listbox) = document().get_element_by_id(list_id) else {
        return shift;
    };
    let Some(popup) = listbox.parent_element() else {
        return shift;
    };
    let Some(page) = document().document_element() else {
        return shift;
    };
    let limit = f64::from(page.client_width()) - VIEWPORT_MARGIN_PX;
    let right = popup.get_bounding_client_rect().right();
    let resting_right = right - shift;
    let overflow = resting_right - limit;
    if overflow > 0.0 {
        return -overflow;
    }
    0.0
}

/// A word of the sentence that opens a list of other words under it.
#[component]
fn ChoiceWord(#[prop(into)] label: String, control: InlineListboxControl) -> impl IntoView {
    let options = control.options;
    let root = NodeRef::<Span>::new();
    let root_element = Signal::derive_local(move || root.get().map(Element::from));
    let should_reduce_motion = use_prefers_reduced_motion();
    let listbox = use_inline_listbox(control, root_element);
    let current_label = move || label_of_value(options, control.value.get());
    let is_open = Signal::derive(move || listbox.is_open());
    let motion = Signal::derive(move || popup_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_open, motion);
    let popup_left = RwSignal::new(0.0_f64);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        is_open.track();
        let is_mounted = presence.is_mounted();
        if !is_mounted {
            return;
        }
        let list_id = listbox.list_id();
        let shift = popup_shift_of(&list_id, popup_left.get_untracked());
        popup_left.set(shift);
    });
    let toggle = move |_| {
        let is_open = listbox.is_open();
        if is_open {
            listbox.close();
            return;
        }
        listbox.open_around();
    };
    let handle_key = move |event: KeyboardEvent| listbox.handle_key(&event);
    let label = StoredValue::new(label);
    let spoken_label = move || {
        let label = label.get_value();
        let current = current_label();
        format!("{label}: {current}")
    };
    let classes = move || cn(&[WORD, held_of(listbox.is_open())]);
    let expanded = move || expanded_of(listbox.is_open());
    let controls = move || listbox.controls_id();
    let active = move || listbox.active_id();
    let popup_style = move || {
        let left = popup_left.get();
        let look = presence.style();
        format!("left: {left}px;{look}")
    };
    let highlighted = Signal::derive(move || listbox.active_value());
    let on_highlight =
        Callback::new(move |value: Option<&'static str>| listbox.change_highlight(value));
    let on_pick = Callback::new(move |value: &'static str| listbox.pick(value));
    view! {
        <span node_ref=root class="relative inline-block">
            <button
                type="button"
                role="combobox"
                aria-label=spoken_label
                aria-haspopup="listbox"
                aria-expanded=expanded
                aria-controls=controls
                aria-activedescendant=active
                on:click=toggle
                on:keydown=handle_key
                class=classes
            >
                {current_label}
            </button>
            <Show when=move || presence.is_mounted()>
                <span style=popup_style node_ref=presence.node() class=POPUP>
                    <InlineListbox
                        id=listbox.list_id()
                        label=label.get_value()
                        options=options
                        value=control.value
                        highlighted=highlighted
                        on_highlight=on_highlight
                        on_pick=on_pick
                    />
                </span>
            </Show>
        </span>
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
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<i32>,
    min: i32,
    max: i32,
    pixels_per_step: f64,
    #[prop(into)] value_text: Signal<String>,
    on_value_change: Callback<i32>,
    #[prop(into, optional)] is_dialing: Signal<bool>,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let dial = StoredValue::new(None::<Dial>);
    let is_dragging = RwSignal::new(false);
    let is_held = move || is_dragging.get() || is_dialing.get();
    let change = move |next: i32| {
        let bounded = next.clamp(min, max);
        let current = value.get_untracked();
        if bounded != current {
            on_value_change.run(bounded);
        }
    };
    let start_dial = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        if let Some(span) = node.get_untracked() {
            let _ = span.set_pointer_capture(event.pointer_id());
        }
        let start = Dial {
            start_x: f64::from(event.client_x()),
            start_value: value.get_untracked(),
            has_moved: false,
        };
        dial.set_value(Some(start));
        is_dragging.set(true);
    };
    let move_dial = move |event: PointerEvent| {
        let Some(mut start) = dial.get_value() else {
            return;
        };
        let travel = f64::from(event.client_x()) - start.start_x;
        if travel.abs() >= DIAL_THRESHOLD_PX {
            start.has_moved = true;
            dial.set_value(Some(start));
        }
        if !start.has_moved {
            return;
        }
        let steps = (travel / pixels_per_step).round() as i32;
        change(start.start_value + steps);
    };
    let end_dial = move |_: PointerEvent| {
        dial.set_value(None);
        is_dragging.set(false);
    };
    let step_with_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let current = value.get_untracked();
        if is_decrease_key(&key) {
            change(current - 1);
        }
        if is_increase_key(&key) {
            change(current + 1);
        }
        if key == "PageDown" {
            change(current - PAGE_STEPS);
        }
        if key == "PageUp" {
            change(current + PAGE_STEPS);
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
    let classes = move || cn(&[WORD, SCRUB_WORD, held_of(is_held())]);
    let value_now = move || value.get().to_string();
    let value_min = min.to_string();
    let value_max = max.to_string();
    view! {
        <span
            node_ref=node
            role="spinbutton"
            tabindex="0"
            aria-label=label
            aria-valuemin=value_min
            aria-valuemax=value_max
            aria-valuenow=value_now
            aria-valuetext=value_text
            on:pointerdown=start_dial
            on:pointermove=move_dial
            on:pointerup=end_dial
            on:pointercancel=end_dial
            on:keydown=step_with_keys
            class=classes
        >
            {children()}
        </span>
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
fn explanation_of(rule: Rule, copies: Signal<f64>, stored: Signal<f64>) -> Vec<WordRollWord> {
    let stored_now = stored_gigabytes_of(rule);
    let unit = noun_of(count_of(rule.copies), rule.frequency, None);
    let copies_word = WordRollWord::node("copies", rule.copies.to_string(), move || {
        view! { <MotionNumber value=copies /> }
    });
    let stored_word = WordRollWord::node("stored", format!("{stored_now} GB"), move || {
        view! { <MotionNumber value=stored suffix=" GB" /> }
    });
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
pub fn Select53() -> impl IntoView {
    let rule = RwSignal::new(RESTING_RULE);
    let open_id = RwSignal::new(None::<WordId>);
    let highlights = RwSignal::new(NO_HIGHLIGHTS);
    let dialing = RwSignal::new(None::<DialId>);
    let announcement = RwSignal::new(String::new());
    let highlight_for = move |id: WordId, value: Option<&'static str>| {
        highlights.update(|current| current.put(id, value));
    };
    let open_list = move |id: WordId| {
        open_id.set(Some(id));
        let value = word_value_of(rule.get_untracked(), id);
        highlight_for(id, Some(value));
    };
    let change_open = move |id: WordId, is_open: bool| {
        if is_open {
            open_id.set(Some(id));
            return;
        }
        open_id.update(|current| {
            let is_this = *current == Some(id);
            if is_this {
                *current = None;
            }
        });
    };
    let set_frequency = move |value: &'static str| {
        if is_frequency(value) {
            rule.update(|current| current.frequency = value);
        }
    };
    let set_scope = move |value: &'static str| {
        if is_scope(value) {
            rule.update(|current| current.scope = value);
        }
    };
    let set_hour = move |hour: i32| rule.update(|current| current.hour = hour);
    let set_copies = move |copies: i32| rule.update(|current| current.copies = copies);
    let pick_from_demo = move |id: WordId, value: &'static str| {
        if id == WordId::Frequency {
            set_frequency(value);
        }
        if id == WordId::Scope {
            set_scope(value);
        }
        open_id.set(None);
        highlight_for(id, None);
    };
    let choose_frequency = Callback::new(move |value: &'static str| {
        if !is_frequency(value) {
            return;
        }
        set_frequency(value);
        let next = rule.get_untracked();
        announcement.set(spoken_rule_of(next));
    });
    let choose_scope = Callback::new(move |value: &'static str| {
        if !is_scope(value) {
            return;
        }
        set_scope(value);
        let next = rule.get_untracked();
        announcement.set(spoken_rule_of(next));
    });
    let start_over = move || {
        rule.set(RESTING_RULE);
        open_id.set(None);
        highlights.set(NO_HIGHLIGHTS);
        dialing.set(None);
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
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let control_of =
        move |id: WordId, options: &'static [ListOption], choose: Callback<&'static str>| {
            InlineListboxControl {
                options,
                value: Signal::derive(move || word_value_of(rule.get(), id)),
                on_value_change: choose,
                open: Signal::derive(move || open_id.get() == Some(id)),
                on_open_change: Callback::new(move |is_open: bool| change_open(id, is_open)),
                highlighted: Signal::derive(move || highlights.get().of(id)),
                on_highlighted_change: Callback::new(move |value: Option<&'static str>| {
                    highlight_for(id, value);
                }),
            }
        };
    let frequency_control = control_of(WordId::Frequency, &FREQUENCIES, choose_frequency);
    let scope_control = control_of(WordId::Scope, &SCOPES, choose_scope);
    let hour = Signal::derive(move || rule.get().hour);
    let copies = Signal::derive(move || rule.get().copies);
    let hour_number = Signal::derive(move || f64::from(rule.get().hour));
    let copies_number = Signal::derive(move || f64::from(rule.get().copies));
    let stored_number = Signal::derive(move || f64::from(stored_gigabytes_of(rule.get())));
    let hour_text = Signal::derive(move || hour_text_of(rule.get().hour));
    let copy_noun = move || copy_noun_of(rule.get().copies);
    let copies_text = Signal::derive(move || {
        let count = rule.get().copies;
        let noun = copy_noun_of(count);
        format!("{count} {noun}")
    });
    let is_dialing_hour = Signal::derive(move || dialing.get() == Some(DialId::Hour));
    let is_dialing_copies = Signal::derive(move || dialing.get() == Some(DialId::Copies));
    let set_hour_callback = Callback::new(set_hour);
    let set_copies_callback = Callback::new(set_copies);
    let words = Signal::derive(move || explanation_of(rule.get(), copies_number, stored_number));
    let message = Signal::derive(move || announcement.get());
    view! {
        <div node_ref=autoplay.node_ref class="min-h-[18rem] w-full max-w-md pb-10">
            <Card class="gap-4 px-5">
                <div class="flex items-center justify-between gap-2">
                    <span class="text-muted-foreground text-xs font-medium">"Backup rule"</span>
                    <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                </div>
                <div
                    role="group"
                    aria-label="Backup rule"
                    class="text-muted-foreground text-lg leading-10"
                >
                    "Back up every "
                    <ChoiceWord label="Frequency" control=frequency_control />
                    " at "
                    <ScrubWord
                        label="Time of day"
                        value=hour
                        min=0
                        max=LAST_HOUR
                        pixels_per_step=14.0
                        value_text=hour_text
                        on_value_change=set_hour_callback
                        is_dialing=is_dialing_hour
                    >
                        <MotionNumber value=hour_number format=TWO_DIGITS suffix=":00" />
                    </ScrubWord>
                    " and keep "
                    <ScrubWord
                        label="Copies to keep"
                        value=copies
                        min=MIN_COPIES
                        max=MAX_COPIES
                        pixels_per_step=4.0
                        value_text=copies_text
                        on_value_change=set_copies_callback
                        is_dialing=is_dialing_copies
                    >
                        <MotionNumber value=copies_number />
                    </ScrubWord>
                    " "
                    {copy_noun}
                    " for "
                    <ChoiceWord label="Projects" control=scope_control />
                </div>
                <div class="flex flex-col gap-1">
                    <WordRoll words=words class="text-sm" />
                    <p class="text-muted-foreground text-xs">
                        "Tap a word to pick another, drag a number sideways to dial it"
                    </p>
                </div>
            </Card>
            <LiveRegion message=message />
        </div>
    }
}
