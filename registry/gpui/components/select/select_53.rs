use gpui::{KeyDownEvent, Role, deferred};
use gpui_base::POPUP_PRIORITY;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::pointer_area::{PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::hold;
use crate::components::lib::words::noun_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;

use super::parts::inline_listbox::{InlineListbox, ListOption, label_of_value};
use super::parts::use_inline_listbox::{InlineListboxControl, use_inline_listbox};

fn word_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .relative()
        .flex()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .px_1()
        .font_weight(FontWeight::MEDIUM)
        .select_none()
        .underline()
        .text_decoration_color(theme().foreground.opacity(0.3))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn held_word_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.1))
}

fn scrub_word_look() -> Look {
    Look::new().cursor_ew_resize()
}

fn popup_look() -> Look {
    Look::new()
        .absolute()
        .top_full()
        .left_0()
        .z(30)
        .mt_1p5()
        .block()
        .min_w_40()
}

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

fn held_of(is_held: bool) -> Look {
    if is_held {
        return held_word_look();
    }
    Look::new()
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

struct ChoiceWord {
    key: Key,
    label: String,
    control: InlineListboxControl,
}

component!(ChoiceWord);

impl ChoiceWord {
    #[track_caller]
    pub fn new(control: InlineListboxControl) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            control,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for ChoiceWord {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, control, .. } = self;

        let options = control.options;
        let root_id = use_id(window, cx);
        let is_mounted = use_signal(window, cx, || false);
        let shown_root_id = shown_id_of(is_mounted(), &root_id);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let listbox = use_inline_listbox(window, cx, control.clone(), shown_root_id.clone());
        let is_open = listbox.is_open();
        let current_label = label_of_value(options, control.value);
        let presence = use_presence(window, cx, is_open, popup_motion_of(should_reduce_motion()));
        let popup_left = use_signal(window, cx, || 0.0_f64);
        let is_popup_mounted = presence.is_mounted();
        let list_id = listbox.list_id();
        use_reactive_effect(window, cx, (is_open, is_popup_mounted), {
            let popup_left = popup_left.clone();
            move |(_is_open, is_popup_mounted)| {
                if !is_popup_mounted {
                    return;
                }
                let list_id = list_id.clone();
                spawn(async move {
                    Frames::start().next().await;
                    let shift = *popup_left.peek();
                    popup_left.set(popup_shift_of(&list_id, shift));
                });
            }
        });
        let toggle = {
            let is_open = is_open.clone();
            let listbox = listbox.clone();
            move |_| {
                if is_open {
                    listbox.close();
                    return;
                }
                listbox.open_around();
            }
        };
        let handle_key = {
            let listbox = listbox.clone();
            move |event: KeyDownEvent| listbox.handle_key(&event)
        };
        let looks = cn([word_look(), held_of(is_open)]);
        let left = popup_left();
        let look = presence.look();
        let popup_style = cn([Look::new().left(px(left as f32)), look]);
        let on_highlight = {
            let listbox = listbox.clone();
            move |next: Option<&'static str>| listbox.change_highlight(next)
        };
        let on_pick = {
            let listbox = listbox.clone();
            move |next: &'static str| listbox.pick(next)
        };
        html::tag()
            .look(Look::new().relative())
            .when_some(shown_root_id, |parent, text| parent.id(text))
            .on_mounted(move |_| is_mounted.set(true))
            .child(
                html::button()
                    .look(looks)
                    .role(Role::ComboBox)
                    .aria_label(format!("{label}: {current_label}"))
                    .aria_haspopup("listbox")
                    .aria_expanded(is_open)
                    .on_click(toggle)
                    .on_key_down(handle_key)
                    .child(current_label),
            )
            .when(is_popup_mounted, |parent| {
                let popup = div()
                    .look(cn([popup_style, popup_look()]))
                    .child(
                        InlineListbox::new(options)
                            .id(listbox.list_id())
                            .label(label.clone())
                            .value(control.value)
                            .when_some(listbox.active_value(), |parent, highlighted| {
                                parent.highlighted(highlighted)
                            })
                            .on_highlight(on_highlight)
                            .on_pick(on_pick),
                    )
                    .carried(presence);
                parent.child(deferred(popup).with_priority(POPUP_PRIORITY))
            })
    }
}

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

struct ScrubWord {
    key: Key,
    label: String,
    value: i32,
    min: i32,
    max: i32,
    pixels_per_step: f64,
    value_text: String,
    on_value_change: Callback<i32>,
    is_dialing: bool,
    children: Vec<AnyElement>,
}

component!(ScrubWord);

impl ScrubWord {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            value: 0,
            min: 0,
            max: 0,
            pixels_per_step: 0.0,
            value_text: String::new(),
            on_value_change: Callback::new(|_| {}),
            is_dialing: false,
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: i32) -> Self {
        self.value = value;
        self
    }

    pub fn min(mut self, min: i32) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: i32) -> Self {
        self.max = max;
        self
    }

    pub fn pixels_per_step(mut self, pixels_per_step: f64) -> Self {
        self.pixels_per_step = pixels_per_step;
        self
    }

    pub fn value_text(mut self, value_text: impl Into<String>) -> Self {
        self.value_text = value_text.into();
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(i32) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }

    pub fn is_dialing(mut self, is_dialing: bool) -> Self {
        self.is_dialing = is_dialing;
        self
    }
}

impl ParentElement for ScrubWord {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ScrubWord {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            min,
            max,
            pixels_per_step,
            value_text,
            on_value_change,
            is_dialing,
            children,
            ..
        } = self;

        let word_id = use_id(window, cx);
        let is_mounted = use_signal(window, cx, || false);
        let shown_word_id = shown_id_of(is_mounted(), &word_id);
        let dial = use_hook(window, cx, || CopyValue::new(None::<Dial>));
        let is_dragging = use_signal(window, cx, || false);
        let is_held = is_dragging() || is_dialing;
        let change = {
            let max = max.clone();
            let min = min.clone();
            let value = value.clone();
            move |next: i32| {
                let bounded = next.clamp(min, max);
                if bounded != value {
                    on_value_change.call(bounded);
                }
            }
        };
        let area = use_pointer_area(window, cx);
        let start_dial = {
            let dial = dial.clone();
            let is_dragging = is_dragging.clone();
            let value = value.clone();
            move |x: f64| {
                dial.set(Some(Dial {
                    start_x: x,
                    start_value: value,
                    has_moved: false,
                }));
                is_dragging.set(true);
            }
        };
        let move_dial = {
            let change = change.clone();
            let dial = dial.clone();
            move |x: f64| {
                let Some(mut start) = dial.cloned() else {
                    return;
                };
                let travel = x - start.start_x;
                if travel.abs() >= DIAL_THRESHOLD_PX {
                    start.has_moved = true;
                    dial.set(Some(start));
                }
                if !start.has_moved {
                    return;
                }
                let steps = (travel / pixels_per_step).round() as i32;
                change(start.start_value + steps);
            }
        };
        let end_dial = move || {
            dial.set(None);
            is_dragging.set(false);
        };
        let step_with_keys = {
            let max = max.clone();
            let min = min.clone();
            let value = value.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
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
                    prevent_default();
                }
            }
        };
        let looks = cn([word_look(), scrub_word_look(), held_of(is_held)]);
        html::tag()
            .look(looks)
            .when_some(shown_word_id, |parent, text| parent.id(text))
            .on_mounted(move |_| is_mounted.set(true))
            .role(Role::SpinButton)
            .tabindex(0)
            .aria_label(label)
            .aria_min_numeric_value((min) as f64)
            .aria_max_numeric_value((max) as f64)
            .aria_numeric_value((value) as f64)
            .aria_value(value_text)
            .on_key_down(step_with_keys)
            .child(area.layer(move |step, spot| match step {
                PointerStep::Press => start_dial(f64::from(spot.position.x)),
                PointerStep::Drag => move_dial(f64::from(spot.position.x)),
                PointerStep::Release => end_dial(),
                PointerStep::Hover | PointerStep::Leave => {}
            }))
            .children(children)
    }
}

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

fn explanation_of(rule: Rule) -> Vec<WordRollWord> {
    let stored = stored_gigabytes_of(rule);
    let unit = noun_of(count_of(rule.copies), rule.frequency, None);
    let copies_value = f64::from(rule.copies);
    let stored_value = f64::from(stored);
    let copies_word = WordRollWord::node(
        "copies",
        rule.copies.to_string(),
        MotionNumber::new().value(copies_value).into_any_element(),
    );
    let stored_word = WordRollWord::node(
        "stored",
        format!("{stored} GB"),
        MotionNumber::new()
            .value(stored_value)
            .suffix(" GB")
            .into_any_element(),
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

#[derive(Clone, Copy, PartialEq)]
enum WordId {
    Frequency,
    Scope,
}

#[derive(Clone, Copy, PartialEq)]
enum DialId {
    Hour,
    Copies,
}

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

pub struct Select53 {
    key: Key,
}

component!(Select53);
ndekoui_gpui::default_new!(Select53);

#[allow(dead_code)]
impl Select53 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select53 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rule = use_signal(window, cx, || RESTING_RULE);
        let open_id = use_signal(window, cx, || None::<WordId>);
        let highlights = use_signal(window, cx, || NO_HIGHLIGHTS);
        let dialing = use_signal(window, cx, || None::<DialId>);
        let announcement = use_signal(window, cx, String::new);
        let highlight_for = {
            let highlights = highlights.clone();
            move |id: WordId, value: Option<&'static str>| {
                highlights.write().put(id, value);
            }
        };
        let open_list = {
            let highlight_for = highlight_for.clone();
            let open_id = open_id.clone();
            let rule = rule.clone();
            move |id: WordId| {
                open_id.set(Some(id));
                let value = word_value_of(*rule.peek(), id);
                highlight_for(id, Some(value));
            }
        };
        let change_open = {
            let open_id = open_id.clone();
            move |id: WordId, is_open: bool| {
                if is_open {
                    open_id.set(Some(id));
                    return;
                }
                let is_this = *open_id.peek() == Some(id);
                if is_this {
                    open_id.set(None);
                }
            }
        };
        let set_frequency = {
            let rule = rule.clone();
            move |value: &'static str| {
                if is_frequency(value) {
                    rule.write().frequency = value;
                }
            }
        };
        let set_scope = {
            let rule = rule.clone();
            move |value: &'static str| {
                if is_scope(value) {
                    rule.write().scope = value;
                }
            }
        };
        let set_hour = {
            let rule = rule.clone();
            move |hour: i32| rule.write().hour = hour
        };
        let set_copies = {
            let rule = rule.clone();
            move |copies: i32| rule.write().copies = copies
        };
        let pick_from_demo = {
            let highlight_for = highlight_for.clone();
            let open_id = open_id.clone();
            let set_frequency = set_frequency.clone();
            let set_scope = set_scope.clone();
            move |id: WordId, value: &'static str| {
                if id == WordId::Frequency {
                    set_frequency(value);
                }
                if id == WordId::Scope {
                    set_scope(value);
                }
                open_id.set(None);
                highlight_for(id, None);
            }
        };
        let mut steps = vec![
            AutoplayStep::new(2400.0, {
                let open_list = open_list.clone();
                move || open_list(WordId::Frequency)
            }),
            AutoplayStep::new(900.0, {
                let highlight_for = highlight_for.clone();
                move || highlight_for(WordId::Frequency, Some("week"))
            }),
            AutoplayStep::new(700.0, {
                let pick_from_demo = pick_from_demo.clone();
                move || pick_from_demo(WordId::Frequency, "week")
            }),
            AutoplayStep::new(1500.0, {
                let dialing = dialing.clone();
                move || dialing.set(Some(DialId::Copies))
            }),
        ];
        for copies in [33, 36, 39, 42, 45, 48] {
            steps.push(AutoplayStep::new(130.0, {
                let set_copies = set_copies.clone();
                move || set_copies(copies)
            }));
        }
        steps.push(AutoplayStep::new(500.0, {
            let dialing = dialing.clone();
            move || dialing.set(None)
        }));
        steps.push(AutoplayStep::new(1300.0, {
            let dialing = dialing.clone();
            move || dialing.set(Some(DialId::Hour))
        }));
        for hour in [3, 4, 5] {
            steps.push(AutoplayStep::new(130.0, {
                let set_hour = set_hour.clone();
                move || set_hour(hour)
            }));
        }
        steps.push(AutoplayStep::new(500.0, {
            let dialing = dialing.clone();
            move || dialing.set(None)
        }));
        steps.push(AutoplayStep::new(1300.0, move || open_list(WordId::Scope)));
        steps.push(AutoplayStep::new(900.0, {
            let highlight_for = highlight_for.clone();
            move || {
                highlight_for(WordId::Scope, Some("active"));
            }
        }));
        steps.push(AutoplayStep::new(700.0, move || {
            pick_from_demo(WordId::Scope, "active");
        }));
        steps.push(AutoplayStep::new(1800.0, hold));
        let autoplay = use_autoplay(
            window,
            cx,
            steps,
            AutoplayOptions::new().loop_after(2400.0).on_reset({
                let dialing = dialing.clone();
                let highlights = highlights.clone();
                let open_id = open_id.clone();
                let rule = rule.clone();
                move || {
                    rule.set(RESTING_RULE);
                    open_id.set(None);
                    highlights.set(NO_HIGHLIGHTS);
                    dialing.set(None);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let choose_frequency = {
            let announcement = announcement.clone();
            let rule = rule.clone();
            move |value: &'static str| {
                if !is_frequency(value) {
                    return;
                }
                set_frequency(value);
                let next = *rule.peek();
                announcement.set(spoken_rule_of(next));
            }
        };
        let choose_scope = {
            let announcement = announcement.clone();
            let rule = rule.clone();
            move |value: &'static str| {
                if !is_scope(value) {
                    return;
                }
                set_scope(value);
                let next = *rule.peek();
                announcement.set(spoken_rule_of(next));
            }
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
            on_open_change: Callback::new({
                let change_open = change_open.clone();
                move |is_open: bool| change_open(WordId::Frequency, is_open)
            }),
            highlighted: shown_highlights.of(WordId::Frequency),
            on_highlighted_change: Callback::new({
                let highlight_for = highlight_for.clone();
                move |value: Option<&'static str>| {
                    highlight_for(WordId::Frequency, value);
                }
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
        div()
            .look(
                cn([
                    Look::new().min_h_72().w_full().max_w(rems(28.0)).pb_10(),
                    Look::new().min_h(kept.min_height()),
                ]),
            )
            .child(
                Card::new()
                    .look(Look::new().gap_4().px_5())
                    .child(
                        div()
                            .look(
                                Look::new().flex().items_center().justify_between().gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Backup rule"),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Illustrative"),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_lg()
                                    .line_height(rems(2.5)),
                            )
                            .role(Role::Group)
                            .aria_label("Backup rule")
                            .child("Back up every ")
                            .child(ChoiceWord::new(frequency_control).label("Frequency"))
                            .child(" at ")
                            .child(
                                ScrubWord::new()
                                    .label("Time of day")
                                    .value(shown.hour)
                                    .min(0)
                                    .max(LAST_HOUR)
                                    .pixels_per_step(14.0)
                                    .value_text(hour_text)
                                    .on_value_change(move |hour: i32| set_hour(hour))
                                    .is_dialing(is_dialing_hour)
                                    .child(
                                        MotionNumber::new()
                                            .value(hour_value)
                                            .format(TWO_DIGITS)
                                            .suffix(":00"),
                                    ),
                            )
                            .child(" and keep ")
                            .child(
                                ScrubWord::new()
                                    .label("Copies to keep")
                                    .value(shown.copies)
                                    .min(MIN_COPIES)
                                    .max(MAX_COPIES)
                                    .pixels_per_step(4.0)
                                    .value_text(copies_text)
                                    .on_value_change(move |copies: i32| set_copies(copies))
                                    .is_dialing(is_dialing_copies)
                                    .child(MotionNumber::new().value(copies_value)),
                            )
                            .child(format!(" {copy_noun} for "))
                            .child(ChoiceWord::new(scope_control).label("Projects")),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                WordRoll::new()
                                    .look(Look::new().text_sm().line_height(rems(1.25)))
                                    .words(words),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        "Tap a word to pick another, drag a number sideways to dial it",
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

const WINDOW_MARGIN_PX: f64 = 12.0;

/// How far the popup moves left to stay in the window.
fn popup_shift_of(list_id: &str, shift: f64) -> f64 {
    let Some(popup) = page::place_of(list_id) else {
        return shift;
    };
    let limit = page::window_width() - WINDOW_MARGIN_PX;
    let overflow = f64::from(popup.right()) - shift - limit;
    -overflow.max(0.0)
}
