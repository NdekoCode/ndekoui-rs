use leptos::ev;
use leptos::html::{Div, P};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{PencilIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::fade_presence;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;

use super::parts::settled_line::SettledLine;
use super::parts::shake::{SHAKE_REST, use_shake};
use super::parts::use_focus_hand_off::use_focus_hand_off;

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
#[derive(Clone, Copy)]
pub struct AgentQuestionHandle {
    actions: StoredValue<Option<QuestionActions>>,
}

impl Default for AgentQuestionHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl AgentQuestionHandle {
    pub fn pick(&self, choice_id: &'static str) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.pick.run(choice_id);
    }

    pub fn submit(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.submit.run(());
    }

    pub fn reopen(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.reopen.run(());
    }
}

const ROW: &str = "group/row hairline-ring ring-foreground/10 relative flex cursor-pointer gap-3 rounded-lg p-2.5 transition-[background-color,box-shadow,scale] duration-150 ease-(--ease-out-strong) hover:bg-foreground/[0.03] has-[:checked]:bg-primary/[0.06] has-[:checked]:ring-primary/40 has-[:focus-visible]:ring-[3px] has-[:focus-visible]:ring-ring/25";

const MARK: &str = "hairline-ring ring-foreground/25 bg-card text-primary-foreground flex size-4 shrink-0 items-center justify-center transition-[background-color,box-shadow] duration-150 group-has-[:checked]/row:bg-primary group-has-[:checked]/row:ring-primary";

const ROW_PRESSED: &str = "scale-[0.985] bg-foreground/[0.06]";

const TEXT_FIELD: &str = "input[type=\"text\"], textarea";

const MISSING: &str = "Pick an answer or write your own first";

/// Keys 1 to 9 pick a choice.
const MAX_NUMBERED: usize = 9;

fn row_pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return ROW_PRESSED;
    }
    ""
}

fn element_of(event: &ev::KeyboardEvent) -> Option<Element> {
    let target = event.target()?;
    target.dyn_into::<Element>().ok()
}

fn is_text_field(event: &ev::KeyboardEvent) -> bool {
    let Some(element) = element_of(event) else {
        return false;
    };
    element.matches(TEXT_FIELD).unwrap_or(false)
}

fn is_button_target(event: &ev::KeyboardEvent) -> bool {
    let Some(element) = element_of(event) else {
        return false;
    };
    let button = element.closest("button").ok().flatten();
    button.is_some()
}

/// The choice key `key` numbers, 1 to 9.
fn digit_of(key: &str) -> Option<usize> {
    let mut characters = key.chars();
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
fn RadioMark() -> impl IntoView {
    let classes = cn(&[MARK, "mt-0.5 rounded-full"]);
    view! {
        <span aria-hidden="true" class=classes>
            <span class="block size-1.5 scale-0 rounded-full bg-current transition-transform duration-150 ease-(--ease-out-strong) group-has-[:checked]/row:scale-100"></span>
        </span>
    }
}

/// One choice: a hidden radio, its mark, its title and description, and
/// the number key that picks it.
#[component]
fn ChoiceRow(
    choice: QuestionChoice,
    number: usize,
    name: String,
    is_checked: Signal<bool>,
    is_hand_off_stop: Signal<bool>,
    is_pressed: Signal<bool>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let classes = move || {
        let pressed = row_pressed_of(is_pressed.get());
        cn(&[ROW, pressed])
    };
    let hand_off = move || hand_off_of(is_hand_off_stop.get());
    let pick = move |_: ev::Event| on_pick.run(choice.id);
    view! {
        <label class=classes>
            <input
                r#type="radio"
                name=name
                prop:checked=move || is_checked.get()
                data-hand-off=hand_off
                on:change=pick
                class="sr-only"
            />
            <RadioMark />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="text-[13px] font-medium">{choice.title}</span>
                <span class="text-muted-foreground text-xs leading-5">{choice.description}</span>
            </span>
            <Kbd attr:aria-hidden="true" class="hidden @sm:inline-flex">
                {number}
            </Kbd>
        </label>
    }
}

/// Another answer, written in place of the choices.
#[component]
fn OtherRow(
    value: Signal<String>,
    placeholder: &'static str,
    is_chosen: Signal<bool>,
    on_change: Callback<String>,
) -> impl IntoView {
    let classes = move || {
        let tone = other_tone_of(is_chosen.get());
        cn(&[ROW, "items-center", tone])
    };
    let mark_classes = move || {
        let tone = other_mark_tone_of(is_chosen.get());
        cn(&[MARK, "rounded-full", tone])
    };
    let change_text = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_change.run(text);
    };
    let starting_value = value.get_untracked();
    view! {
        <label class=classes>
            <span aria-hidden="true" class=mark_classes>
                <PencilIcon class="size-2.5" />
            </span>
            <input
                r#type="text"
                value=starting_value
                prop:value=move || value.get()
                placeholder=placeholder
                autocomplete="off"
                on:input=change_text
                class="placeholder:text-muted-foreground/75 min-w-0 flex-1 bg-transparent text-base outline-none md:text-[13px]"
            />
        </label>
    }
}

/// The hint once a send found no answer: it shakes each time it appears.
#[component]
fn MissingHint() -> impl IntoView {
    let hint = NodeRef::<P>::new();
    use_shake(hint);
    view! {
        <p node_ref=hint style=SHAKE_REST class="text-warning-foreground flex items-center gap-1.5 text-xs">
            <TriangleAlertIcon class="size-3.5" />
            {MISSING}
        </p>
    }
}

fn keys_hint_view_of(text: String, is_missing: bool) -> AnyView {
    if is_missing {
        return view! { <MissingHint /> }.into_any();
    }
    view! {
        <p class="text-muted-foreground flex items-center gap-1 text-xs">
            {text} ", " <Kbd>"Enter"</Kbd> " sends"
        </p>
    }
    .into_any()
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
    choices: StoredValue<Vec<QuestionChoice>>,
    active_ids: Signal<Vec<&'static str>>,
    other: Signal<String>,
    on_other_change: Callback<String>,
    nudges: Signal<u32>,
    pressed: Signal<Option<AgentQuestionPress>>,
    on_pick: Callback<&'static str>,
    on_submit: Callback<()>,
) -> impl IntoView {
    let group_name = use_id();
    let title_id = use_id();
    let count = choices.with_value(Vec::len);
    let keys_hint = keys_hint_of(count.min(MAX_NUMBERED));
    let has_other = Signal::derive(move || other.with(|text| !text.trim().is_empty()));
    let has_answer = move || {
        let has_choice = active_ids.with(|ids| !ids.is_empty());
        has_choice || has_other.get()
    };
    // A memo, so the hint is drawn again only when it turns missing or is
    // nudged once more, as React keys it by the number of nudges.
    let is_missing = Memo::new(move |_| {
        let was_nudged = nudges.get() > 0;
        was_nudged && !has_answer()
    });
    let stop_id = Signal::derive(move || {
        let first_active = active_ids.with(|ids| ids.first().copied());
        let first_choice = choices.with_value(|all| all.first().map(|choice| choice.id));
        first_active.or(first_choice)
    });
    let handle_keys = move |event: ev::KeyboardEvent| {
        let is_composing = event.is_composing();
        let has_command = event.meta_key() || event.ctrl_key();
        let has_modifier = has_command || event.alt_key();
        let is_blocked = is_composing || has_modifier;
        if is_blocked {
            return;
        }
        let key = event.key();
        let digit = digit_of(&key);
        let is_typing = is_text_field(&event);
        let number = digit.filter(|_| !is_typing);
        if let Some(number) = number {
            let index = number - 1;
            let choice = choices.with_value(|all| all.get(index).copied());
            if let Some(choice) = choice {
                event.prevent_default();
                on_pick.run(choice.id);
            }
            return;
        }
        let is_enter = key == "Enter";
        if is_enter && !is_button_target(&event) {
            event.prevent_default();
            on_submit.run(());
        }
    };
    let rows = move || {
        choices
            .get_value()
            .into_iter()
            .enumerate()
            .map(|(index, choice)| {
                let is_checked =
                    Signal::derive(move || active_ids.with(|ids| ids.contains(&choice.id)));
                let is_stop = Signal::derive(move || stop_id.get() == Some(choice.id));
                let is_pressed = Signal::derive(move || {
                    pressed.get() == Some(AgentQuestionPress::Choice(choice.id))
                });
                view! {
                    <ChoiceRow
                        choice=choice
                        number=index + 1
                        name=group_name.clone()
                        is_checked=is_checked
                        is_hand_off_stop=is_stop
                        is_pressed=is_pressed
                        on_pick=on_pick
                    />
                }
            })
            .collect_view()
    };
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(AgentQuestionPress::Submit);
        pressed_solid_of(is_pressed).to_string()
    });
    let send = Callback::new(move |_: ev::MouseEvent| on_submit.run(()));
    let hint = move || {
        nudges.track();
        keys_hint_view_of(keys_hint.clone(), is_missing.get())
    };
    let labelled_by = title_id.clone();
    view! {
        <div
            role="group"
            aria-labelledby=labelled_by
            on:keydown=handle_keys
            class="flex flex-col gap-3 p-4"
        >
            <div class="text-muted-foreground flex items-center gap-2 text-xs">
                <MeshTile seed=agent.name color=series_color_of(agent.series) />
                <span>
                    <span class="text-foreground font-medium">{agent.name}</span>
                    " needs an answer before it goes on"
                </span>
            </div>
            <div class="flex flex-col gap-1">
                <p id=title_id class="text-sm font-medium text-balance">{question}</p>
                <p class="text-muted-foreground text-xs leading-5">
                    <span class="text-foreground font-medium">"Why it asks "</span>
                    {reason}
                </p>
            </div>
            <fieldset class="flex min-w-0 flex-col gap-1.5">
                <legend class="sr-only">{question}</legend>
                {rows}
                <OtherRow
                    value=other
                    placeholder="Something else"
                    is_chosen=has_other
                    on_change=on_other_change
                />
            </fieldset>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <Button r#type="button" size=ButtonSize::Sm on_click=send class=send_class>
                    "Send answer"
                </Button>
                {hint}
            </div>
        </div>
    }
}

/// One face of the card, fading in or out as the other takes its place.
#[component]
fn FaceRow(presence: PresenceRow, children: Children) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            {children()}
        </div>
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
    other: Signal<String>,
    on_other_change: Callback<String>,
    /// Choices picked when the card first shows.
    default_choice_ids: Vec<&'static str>,
    /// Putting the card back to its first state: change this number.
    reset_token: Signal<u32>,
    handle: AgentQuestionHandle,
    pressed: Signal<Option<AgentQuestionPress>>,
    /// A demonstration is not read aloud.
    is_demonstrating: Signal<bool>,
) -> impl IntoView {
    let defaults = StoredValue::new(default_choice_ids);
    let choices = StoredValue::new(choices);
    let choice_ids = RwSignal::new(defaults.get_value());
    let answer = RwSignal::new(None::<QuestionAnswer>);
    let nudges = RwSignal::new(0_u32);
    let notice = RwSignal::new(String::new());
    let phase = Signal::derive(move || answer.with(|current| phase_of(current.as_ref())));
    let hand_off = use_focus_hand_off(phase);
    let active_ids = Signal::derive(move || {
        let ids = choice_ids.get();
        other.with(|text| active_ids_of(&ids, text))
    });
    Effect::watch(
        move || reset_token.get(),
        move |_, _, _| {
            choice_ids.set(defaults.get_value());
            answer.set(None);
            nudges.set(0);
        },
        false,
    );
    let pick = Callback::new(move |choice_id: &'static str| {
        choice_ids.set(vec![choice_id]);
        let has_written = other.with_untracked(|text| !text.is_empty());
        if has_written {
            on_other_change.run(String::new());
        }
    });
    let submit = Callback::new(move |_: ()| {
        let ids = active_ids.get_untracked();
        let trimmed = other.with_untracked(|text| text.trim().to_string());
        let has_answer = !ids.is_empty() || !trimmed.is_empty();
        if !has_answer {
            nudges.update(|current| *current += 1);
            notice.set(MISSING.to_string());
            return;
        }
        hand_off.mark_if_focus_inside();
        let next = QuestionAnswer {
            choice_ids: ids,
            other: trimmed,
        };
        let text = choices.with_value(|all| answer_text_of(&next, all));
        answer.set(Some(next));
        nudges.set(0);
        let answered = format!("You answered: {text}");
        notice.set(answered);
    });
    let reopen = Callback::new(move |_: ()| {
        hand_off.mark_if_focus_inside();
        answer.set(None);
        notice.set("The question is open again".to_string());
    });
    handle.actions.set_value(Some(QuestionActions {
        pick,
        submit,
        reopen,
    }));
    let face = Signal::derive(move || face_of(answer.get()));
    let faces = use_swap(face, face_key_of);
    let is_reopen_pressed =
        Signal::derive(move || pressed.get() == Some(AgentQuestionPress::Reopen));
    let content_of = move |face: QuestionFace| {
        let QuestionFace::Answered(given) = face else {
            return view! {
                <AskingBody
                    agent=agent
                    question=question
                    reason=reason
                    choices=choices
                    active_ids=active_ids
                    other=other
                    on_other_change=on_other_change
                    nudges=nudges.into()
                    pressed=pressed
                    on_pick=pick
                    on_submit=submit
                />
            }
            .into_any();
        };
        let text = choices.with_value(|all| answer_text_of(&given, all));
        view! {
            <SettledLine
                icon=|| view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }
                action_label="Change"
                action_icon=|| view! { <RotateCcwIcon /> }
                on_action=reopen
                is_action_pressed=is_reopen_pressed
            >
                <span class="text-muted-foreground">"You answered: "</span>
                <span class="font-medium">{text}</span>
            </SettledLine>
        }
        .into_any()
    };
    let message = Signal::derive(move || {
        let current = notice.get();
        spoken_unless(is_demonstrating.get(), &current).to_string()
    });
    view! {
        <div node_ref=hand_off.root class="surface-raised @container overflow-hidden rounded-xl">
            <AnimatedSize>
                <For each=move || faces.rows() key=|row| row.key let:row>
                    <FaceRow presence=row.presence>{content_of(row.item.clone())}</FaceRow>
                </For>
            </AnimatedSize>
            <LiveRegion message=message />
        </div>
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
fn QuestionDemo(is_resting: bool) -> impl IntoView {
    let other = RwSignal::new(String::new());
    let round = RwSignal::new(0_u32);
    let card = AgentQuestionHandle::default();
    let (pressed, press) = use_press::<AgentQuestionPress>();
    let write = Callback::new(move |text: String| other.set(text));
    let reset_demo = move || {
        other.set(String::new());
        round.update(|current| *current += 1);
    };
    let typing = TypingOptions {
        start_after: 1100.0,
        character_ms: 45.0,
    };
    let mut steps = vec![
        AutoplayStep::new(1500.0, move || {
            press.run(AgentQuestionPress::Choice("staging"))
        }),
        AutoplayStep::new(PRESS_LEAD, move || card.pick("staging")),
        AutoplayStep::new(1100.0, move || press.run(AgentQuestionPress::Submit)),
        AutoplayStep::new(PRESS_LEAD, move || card.submit()),
        AutoplayStep::new(2200.0, move || press.run(AgentQuestionPress::Reopen)),
        AutoplayStep::new(PRESS_LEAD, move || card.reopen()),
    ];
    steps.extend(typing_steps(OTHER_ANSWER, write, typing));
    steps.extend([
        AutoplayStep::new(900.0, move || press.run(AgentQuestionPress::Submit)),
        AutoplayStep::new(PRESS_LEAD, move || card.submit()),
        AutoplayStep::new(2400.0, hold),
    ]);
    let options = AutoplayOptions::new()
        .loop_after(2200.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    view! {
        <div node_ref=demo.node_ref class="flex min-h-[26rem] w-full max-w-[28rem] flex-col">
            <AgentQuestion
                agent=PLANNER
                question="Where should the orders migration run first?"
                reason="It cannot be rolled back once it reaches production"
                choices=CHOICES.to_vec()
                other=other.into()
                on_other_change=write
                default_choice_ids=resting_choices_of(is_resting)
                reset_token=round.into()
                handle=card
                pressed=pressed
                is_demonstrating=demo.is_autoplaying
            />
        </div>
    }
}

/// A question an agent asks before it goes on, with choices picked by
/// number keys, another answer to write, and a sent answer that can be
/// changed. Under reduced motion the card rests on a picked choice.
#[component]
pub fn Review12() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    move || {
        let is_resting = should_reduce_motion.get();
        view! { <QuestionDemo is_resting=is_resting /> }
    }
}
