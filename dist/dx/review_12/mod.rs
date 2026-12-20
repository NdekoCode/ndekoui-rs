use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PencilIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::motion_presets::fade_presence;
use crate::components::animated_size::AnimatedSize;
use crate::components::button::{Button, ButtonSize};
use crate::components::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::kbd::Kbd;
use crate::components::live_region::LiveRegion;
use crate::components::mesh_tile::MeshTile;

use self::parts::settled_line::SettledLine;
use self::parts::shake::{SHAKE_REST, use_shake};
use self::parts::use_focus_hand_off::use_focus_hand_off;

/// One answer the agent offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestionChoice {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

/// What a person answered: the choices picked and what they wrote.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionAnswer {
    pub choice_ids: Vec<&'static str>,
    pub other: String,
}

/// The control a demonstration holds down: Send answer, Change, or a
/// choice by its id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentQuestionPress {
    Submit,
    Reopen,
    Choice(&'static str),
}

#[derive(Clone, Copy)]
struct QuestionActions {
    pick: Callback<&'static str>,
    submit: Callback<()>,
    reopen: Callback<()>,
}

/// Picks and sends from outside, for a demonstration or a shortcut of the
/// page.
#[derive(Clone, Copy, PartialEq)]
pub struct AgentQuestionHandle {
    actions: CopyValue<Option<QuestionActions>>,
}

impl AgentQuestionHandle {
    pub fn pick(&self, choice_id: &'static str) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.pick.call(choice_id);
    }

    pub fn submit(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.submit.call(());
    }

    pub fn reopen(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.reopen.call(());
    }
}

/// A handle for a question card, kept for the life of the component.
fn use_agent_question_handle() -> AgentQuestionHandle {
    let actions = use_hook(|| CopyValue::new(None));
    AgentQuestionHandle { actions }
}

const ROW: &str = "group/row hairline-ring ring-foreground/10 relative flex cursor-pointer gap-3 rounded-lg p-2.5 transition-[background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) hover:bg-foreground/[0.03] has-[:checked]:bg-primary/[0.06] has-[:checked]:ring-primary/40 has-[:focus-visible]:ring-[3px] has-[:focus-visible]:ring-ring/25";

const MARK: &str = "hairline-ring ring-foreground/25 bg-card text-primary-foreground flex size-4 shrink-0 items-center justify-center transition-[background-color,box-shadow] duration-150 group-has-[:checked]/row:bg-primary group-has-[:checked]/row:ring-primary";

const ROW_PRESSED: &str = "scale-[0.985] bg-foreground/[0.06]";

const MISSING: &str = "Pick an answer or write your own first";

/// Keys 1 to 9 pick a choice.
const MAX_NUMBERED: usize = 9;

fn row_pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return ROW_PRESSED;
    }
    ""
}

/// The choice key `key` numbers, 1 to 9.
fn digit_of(key: &Key) -> Option<usize> {
    let Key::Character(text) = key else {
        return None;
    };
    let mut characters = text.chars();
    let first = characters.next()?;
    let has_more = characters.next().is_some();
    if has_more {
        return None;
    }
    let digit = first.to_digit(10)?;
    let is_choice_key = (1..=9).contains(&digit);
    if !is_choice_key {
        return None;
    }
    Some(digit as usize)
}

/// A written answer replaces the picked choice.
fn active_ids_of(ids: &[&'static str], other: &str) -> Vec<&'static str> {
    let has_other = !other.trim().is_empty();
    if has_other {
        return Vec::new();
    }
    ids.to_vec()
}

fn title_of(choices: &[QuestionChoice], id: &'static str) -> &'static str {
    let found = choices.iter().find(|choice| choice.id == id);
    let Some(choice) = found else {
        return id;
    };
    choice.title
}

fn answer_text_of(answer: &QuestionAnswer, choices: &[QuestionChoice]) -> String {
    let mut parts: Vec<String> = answer
        .choice_ids
        .iter()
        .map(|id| title_of(choices, id).to_string())
        .collect();
    if !answer.other.is_empty() {
        let written = format!("“{}”", answer.other);
        parts.push(written);
    }
    parts.join(", ")
}

fn hand_off_of(is_stop: bool) -> Option<&'static str> {
    if is_stop {
        return Some("");
    }
    None
}

fn range_of(count: usize) -> String {
    if count == 1 {
        return "1".to_string();
    }
    format!("1 to {count}")
}

fn keys_hint_of(count: usize) -> String {
    let range = range_of(count);
    format!("{range} pick")
}

fn other_tone_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary/[0.06] ring-primary/40";
    }
    ""
}

fn other_mark_tone_of(is_chosen: bool) -> &'static str {
    if is_chosen {
        return "bg-primary ring-primary";
    }
    ""
}

/// The mark of a choice: a dot that grows in once it is picked.
#[component]
fn RadioMark() -> Element {
    let classes = cn(&[MARK, "mt-0.5 rounded-full"]);
    rsx! {
        span { "aria-hidden": "true", class: classes,
            span { class: "block size-1.5 scale-0 rounded-full bg-current transition-transform duration-150 ease-(--ease-out-strong) group-has-[:checked]/row:scale-100" }
        }
    }
}

/// One choice: a hidden radio, its mark, its title and description, and
/// the number key that picks it.
#[component]
fn ChoiceRow(
    choice: QuestionChoice,
    number: usize,
    name: String,
    is_checked: bool,
    is_hand_off_stop: bool,
    is_pressed: bool,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let pressed = row_pressed_of(is_pressed);
    let classes = cn(&[ROW, pressed]);
    let hand_off = hand_off_of(is_hand_off_stop);
    rsx! {
        label { class: classes,
            input {
                r#type: "radio",
                name,
                checked: is_checked,
                "data-hand-off": hand_off,
                onchange: move |_| on_pick.call(choice.id),
                class: "sr-only",
            }
            RadioMark {}
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "text-[13px] font-medium", "{choice.title}" }
                span { class: "text-muted-foreground text-xs leading-5", "{choice.description}" }
            }
            Kbd { "aria-hidden": "true", class: "hidden @sm:inline-flex", "{number}" }
        }
    }
}

/// Another answer, written in place of the choices.
#[component]
fn OtherRow(
    value: String,
    placeholder: &'static str,
    is_chosen: bool,
    on_change: EventHandler<String>,
) -> Element {
    let tone = other_tone_of(is_chosen);
    let classes = cn(&[ROW, "items-center", tone]);
    let mark_tone = other_mark_tone_of(is_chosen);
    let mark_classes = cn(&[MARK, "rounded-full", mark_tone]);
    // Digits typed here are text: they never reach the card's number keys,
    // as React skips them for a text field.
    let keep_digits = move |event: KeyboardEvent| {
        let key = event.key();
        let is_digit = digit_of(&key).is_some();
        if is_digit {
            event.stop_propagation();
        }
    };
    rsx! {
        label { class: classes,
            span { "aria-hidden": "true", class: mark_classes,
                PencilIcon { class: "size-2.5" }
            }
            input {
                r#type: "text",
                value,
                placeholder,
                autocomplete: "off",
                oninput: move |event: FormEvent| on_change.call(event.value()),
                onkeydown: keep_digits,
                class: "placeholder:text-muted-foreground/75 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]",
            }
        }
    }
}

/// The hint once a send found no answer: it shakes each time it appears.
#[component]
fn MissingHint() -> Element {
    let shake = use_shake();
    rsx! {
        p {
            style: SHAKE_REST,
            class: "text-warning-foreground flex items-center gap-1.5 text-xs",
            "data-ndekoui-shake": shake.mark(),
            onmounted: move |event| shake.on_mounted(event),
            TriangleAlertIcon { class: "size-3.5" }
            "{MISSING}"
        }
    }
}

/// What the card shows: the question, or the answer it got.
#[derive(Clone, Debug, PartialEq)]
enum QuestionFace {
    Asking,
    Answered(QuestionAnswer),
}

fn face_key_of(face: &QuestionFace) -> &'static str {
    match face {
        QuestionFace::Asking => "asking",
        QuestionFace::Answered(_) => "answered",
    }
}

fn phase_of(answer: Option<&QuestionAnswer>) -> String {
    if answer.is_some() {
        return "answered".to_string();
    }
    "asking".to_string()
}

fn face_of(answer: Option<QuestionAnswer>) -> QuestionFace {
    let Some(answer) = answer else {
        return QuestionFace::Asking;
    };
    QuestionFace::Answered(answer)
}

/// The agent asking a person.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuestionAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

/// The question itself: who asks and why, the choices with their number
/// keys, another answer to write, and Send answer.
#[component]
fn AskingBody(
    agent: QuestionAgent,
    question: &'static str,
    reason: &'static str,
    choices: Vec<QuestionChoice>,
    active_ids: Vec<&'static str>,
    other: String,
    on_other_change: EventHandler<String>,
    nudges: u32,
    pressed: Option<AgentQuestionPress>,
    on_pick: EventHandler<&'static str>,
    on_submit: EventHandler<()>,
) -> Element {
    let group_name = use_id();
    let title_id = use_id();
    let count = choices.len();
    let keys_hint = keys_hint_of(count.min(MAX_NUMBERED));
    let has_other = !other.trim().is_empty();
    let has_choice = !active_ids.is_empty();
    let has_answer = has_choice || has_other;
    let was_nudged = nudges > 0;
    let is_missing = was_nudged && !has_answer;
    let first_active = active_ids.first().copied();
    let first_choice = choices.first().map(|choice| choice.id);
    let stop_id = first_active.or(first_choice);
    let keyed_choices = choices.clone();
    let handle_keys = move |event: KeyboardEvent| {
        let is_composing = event.is_composing();
        let modifiers = event.modifiers();
        let has_command = modifiers.meta() || modifiers.ctrl();
        let has_modifier = has_command || modifiers.alt();
        let is_blocked = is_composing || has_modifier;
        if is_blocked {
            return;
        }
        let key = event.key();
        // The text field keeps its digits, so a digit here picks.
        if let Some(number) = digit_of(&key) {
            let index = number - 1;
            if let Some(choice) = keyed_choices.get(index) {
                event.prevent_default();
                on_pick.call(choice.id);
            }
            return;
        }
        // Send answer stops its own Enter, so Enter here sends.
        let is_enter = key == Key::Enter;
        if is_enter {
            event.prevent_default();
            on_submit.call(());
        }
    };
    let keep_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        if is_enter {
            event.stop_propagation();
        }
    };
    let is_send_pressed = pressed == Some(AgentQuestionPress::Submit);
    let send_class = pressed_solid_of(is_send_pressed);
    rsx! {
        div {
            role: "group",
            "aria-labelledby": title_id.clone(),
            onkeydown: handle_keys,
            class: "flex flex-col gap-3 p-4",
            div { class: "text-muted-foreground flex items-center gap-2 text-xs",
                MeshTile { seed: agent.name, color: series_color_of(agent.series) }
                span {
                    span { class: "text-foreground font-medium", "{agent.name}" }
                    " needs an answer before it goes on"
                }
            }
            div { class: "flex flex-col gap-1",
                p { id: title_id, class: "text-sm font-medium text-balance", "{question}" }
                p { class: "text-muted-foreground text-xs leading-5",
                    span { class: "text-foreground font-medium", "Why it asks " }
                    "{reason}"
                }
            }
            fieldset { class: "flex min-w-0 flex-col gap-1.5",
                legend { class: "sr-only", "{question}" }
                for (index, choice) in choices.into_iter().enumerate() {
                    ChoiceRow {
                        key: "{choice.id}",
                        choice,
                        number: index + 1,
                        name: group_name.clone(),
                        is_checked: active_ids.contains(&choice.id),
                        is_hand_off_stop: stop_id == Some(choice.id),
                        is_pressed: pressed == Some(AgentQuestionPress::Choice(choice.id)),
                        on_pick,
                    }
                }
                OtherRow {
                    value: other,
                    placeholder: "Something else",
                    is_chosen: has_other,
                    on_change: on_other_change,
                }
            }
            div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_submit.call(()),
                    onkeydown: keep_enter,
                    class: send_class,
                    "Send answer"
                }
                if is_missing {
                    MissingHint { key: "{nudges}" }
                } else {
                    p { class: "text-muted-foreground flex items-center gap-1 text-xs",
                        "{keys_hint}, "
                        Kbd { "Enter" }
                        " sends"
                    }
                }
            }
        }
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(content: Element, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// A question an agent asks before it goes on: its choices with number
/// keys, another answer to write, and Send answer, which turns the card
/// into the answer with a way back.
#[component]
fn AgentQuestion(
    agent: QuestionAgent,
    question: &'static str,
    /// One line on why the agent asks before it goes on.
    reason: &'static str,
    choices: Vec<QuestionChoice>,
    /// What a person wrote as another answer.
    other: String,
    on_other_change: EventHandler<String>,
    /// Choices picked when the card first shows.
    default_choice_ids: Vec<&'static str>,
    /// Putting the card back to its first state: change this number.
    reset_token: u32,
    handle: AgentQuestionHandle,
    pressed: Option<AgentQuestionPress>,
    /// A demonstration is not read aloud.
    is_demonstrating: bool,
) -> Element {
    let defaults = default_choice_ids.clone();
    let mut choice_ids = use_signal(|| defaults);
    let mut answer = use_signal(|| None::<QuestionAnswer>);
    let mut nudges = use_signal(|| 0_u32);
    let mut notice = use_signal(String::new);
    let mut seen_token = use_signal(|| reset_token);
    let phase = phase_of(answer.read().as_ref());
    let hand_off = use_focus_hand_off(phase);
    let active_ids = active_ids_of(&choice_ids.read(), &other);
    use_effect(use_reactive!(|reset_token, default_choice_ids| {
        let seen = *seen_token.peek();
        if seen == reset_token {
            return;
        }
        seen_token.set(reset_token);
        choice_ids.set(default_choice_ids);
        answer.set(None);
        nudges.set(0);
    }));
    let has_written = !other.is_empty();
    let pick = use_callback(move |choice_id: &'static str| {
        choice_ids.set(vec![choice_id]);
        if has_written {
            on_other_change.call(String::new());
        }
    });
    let trimmed = other.trim().to_string();
    let submitted_ids = active_ids.clone();
    let answer_choices = choices.clone();
    let submit = use_callback(move |_: ()| {
        let has_answer = !submitted_ids.is_empty() || !trimmed.is_empty();
        if !has_answer {
            nudges += 1;
            notice.set(MISSING.to_string());
            return;
        }
        hand_off.mark_if_focus_inside();
        let next = QuestionAnswer {
            choice_ids: submitted_ids.clone(),
            other: trimmed.clone(),
        };
        let text = answer_text_of(&next, &answer_choices);
        answer.set(Some(next));
        nudges.set(0);
        let answered = format!("You answered: {text}");
        notice.set(answered);
    });
    let reopen = use_callback(move |_: ()| {
        hand_off.mark_if_focus_inside();
        answer.set(None);
        notice.set("The question is open again".to_string());
    });
    let mut kept = handle.actions;
    kept.set(Some(QuestionActions {
        pick,
        submit,
        reopen,
    }));
    let face = face_of(answer());
    let faces = use_swap(&face, face_key_of);
    let rows = faces.rows();
    let is_reopen_pressed = pressed == Some(AgentQuestionPress::Reopen);
    let current_notice = notice();
    let message = spoken_unless(is_demonstrating, &current_notice).to_string();
    let content_of = move |face: QuestionFace| {
        let QuestionFace::Answered(given) = face else {
            return rsx! {
                AskingBody {
                    agent,
                    question,
                    reason,
                    choices: choices.clone(),
                    active_ids: active_ids.clone(),
                    other: other.clone(),
                    on_other_change,
                    nudges: nudges(),
                    pressed,
                    on_pick: pick,
                    on_submit: submit,
                }
            };
        };
        let text = answer_text_of(&given, &choices);
        rsx! {
            SettledLine {
                icon: rsx! {
                    DrawnCheck { tone: DrawnCheckTone::Success, entrance: DrawnCheckEntrance::Draw }
                },
                action_label: "Change",
                action_icon: rsx! {
                    RotateCcwIcon {}
                },
                on_action: reopen,
                is_action_pressed: is_reopen_pressed,
                span { class: "text-muted-foreground", "You answered: " }
                span { class: "font-medium", "{text}" }
            }
        }
    };
    rsx! {
        div {
            class: "surface-raised @container overflow-hidden rounded-xl",
            "data-ndekoui-hand-off": hand_off.mark(),
            onmounted: move |event| hand_off.on_mounted(event),
            AnimatedSize {
                for row in rows {
                    FaceRow {
                        key: "{row.key}",
                        content: content_of(row.item),
                        presence: row.presence,
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

const PLANNER: QuestionAgent = QuestionAgent {
    name: "Planner",
    series: SeriesSlot::One,
};

const CHOICES: [QuestionChoice; 3] = [
    QuestionChoice {
        id: "production",
        title: "Run it in production",
        description: "Applies the change to the live orders table in one go",
    },
    QuestionChoice {
        id: "staging",
        title: "Staging first",
        description: "Runs on the copy, compares row counts, then asks you again",
    },
    QuestionChoice {
        id: "night",
        title: "Wait for the quiet window",
        description: "Schedules it for 02:00, when the shop is least busy",
    },
];

const OTHER_ANSWER: &str = "Staging, orders table only";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn resting_choices_of(is_resting: bool) -> Vec<&'static str> {
    if is_resting {
        return vec!["staging"];
    }
    Vec::new()
}

/// The card and its demonstration: Staging first is picked and sent, then
/// changed for a written answer.
#[component]
fn QuestionDemo(is_resting: bool) -> Element {
    let mut other = use_signal(String::new);
    let mut round = use_signal(|| 0_u32);
    let card = use_agent_question_handle();
    let (pressed, press) = use_press::<AgentQuestionPress>();
    let reset_demo = move || {
        other.set(String::new());
        round += 1;
    };
    let typing = TypingOptions {
        start_after: 1100.0,
        character_ms: 45.0,
    };
    let mut steps = vec![
        AutoplayStep::new(1500.0, move || {
            press.call(AgentQuestionPress::Choice("staging"))
        }),
        AutoplayStep::new(PRESS_LEAD, move || card.pick("staging")),
        AutoplayStep::new(1100.0, move || press.call(AgentQuestionPress::Submit)),
        AutoplayStep::new(PRESS_LEAD, move || card.submit()),
        AutoplayStep::new(2200.0, move || press.call(AgentQuestionPress::Reopen)),
        AutoplayStep::new(PRESS_LEAD, move || card.reopen()),
    ];
    steps.extend(typing_steps(
        OTHER_ANSWER,
        move |text| other.set(text),
        typing,
    ));
    steps.extend([
        AutoplayStep::new(900.0, move || press.call(AgentQuestionPress::Submit)),
        AutoplayStep::new(PRESS_LEAD, move || card.submit()),
        AutoplayStep::new(2400.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(reset_demo);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    rsx! {
        div {
            class: "flex min-h-[26rem] w-full max-w-[28rem] flex-col",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            AgentQuestion {
                agent: PLANNER,
                question: "Where should the orders migration run first?",
                reason: "It cannot be rolled back once it reaches production",
                choices: CHOICES.to_vec(),
                other: other(),
                on_other_change: move |text: String| other.set(text),
                default_choice_ids: resting_choices_of(is_resting),
                reset_token: round(),
                handle: card,
                pressed: pressed(),
                is_demonstrating: demo.is_autoplaying(),
            }
        }
    }
}

/// A question an agent asks before it goes on, with choices picked by
/// number keys, another answer to write, and a sent answer that can be
/// changed. Under reduced motion the card rests on a picked choice.
#[component]
pub fn Review12() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_resting = should_reduce_motion();
    rsx! {
        QuestionDemo { key: "{is_resting}", is_resting }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
