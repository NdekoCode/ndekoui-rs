use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::use_hover::use_hover;
use self::parts::waitlist_stack::{StackEntry, WaitlistPerson, WaitlistStack};
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::use_kept_height::use_kept_height;
use crate::components::use_timeouts::use_timeouts;
use crate::components::demonstration::{
    PRESS_LEAD_MS, key_delay_of, prefixes_of, pressed_solid_of, use_press,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::chat_motion::Swap;
use crate::components::input::Input;
use crate::components::live_region::LiveRegion;
use crate::components::morph_button::{MorphButton, MorphLabels, MorphState};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Status {
    Idle,
    Invalid,
    Busy,
    Joined,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
struct Joiner {
    id: String,
    name: String,
    is_leaving: bool,
    /// Joined here, now: its avatar slides in. Someone who started on the
    /// list is simply there.
    is_new: bool,
}

const IDLE_HINT: &str = "One email when your invite is ready";

const BUSY_HINT: &str = "Adding you to the list";

const JOINED_HINT: &str = "We will email you when your spot opens";

const JOINED_MESSAGE: &str = "You are on the list";

const FAILED_MESSAGE: &str = "Something went wrong, try again";

/// A leaving avatar is drawn this long, the time its slide takes, before
/// it is removed.
const LEAVE_MS: u64 = 500;

/// Where a script takes the id of the field.
const ID_SLOT: &str = "__ID__";

/// Nudges the row of the field once, as a refused address does.
const NUDGE: &str = r#"
const row = document.getElementById(__ID__)?.parentElement;
const frames = [
  { transform: "translateX(0px)" },
  { transform: "translateX(-4px)" },
  { transform: "translateX(4px)" },
  { transform: "translateX(-2px)" },
  { transform: "translateX(0px)" },
];
row?.animate(frames, { duration: 300, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
"#;

/// Puts the focus back in the field, its text selected.
const FOCUS: &str = r#"
const field = document.getElementById(__ID__);
field?.focus();
field?.select();
"#;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const JOIN: &str = "join";

/// What a join answers once the address is saved: `true` joins, `false`
/// shows an error and lets them try again.
type Answer = Rc<dyn Fn(bool)>;

fn button_labels() -> MorphLabels {
    MorphLabels {
        idle: "Join waitlist".to_string(),
        busy: "Joining".to_string(),
        done: JOINED_MESSAGE.to_string(),
    }
}

/// Whether the domain after the @ has a dot with something on each side.
fn has_dotted_domain(domain: &str) -> bool {
    let last = domain.len().saturating_sub(1);
    let dots = domain.match_indices('.');
    let mut inner_dots = dots.filter(|(at, _)| *at > 0 && *at < last);
    inner_dots.next().is_some()
}

/// One @ with a name before it and a dotted domain after it, and no
/// space, as `/^[^\s@]+@[^\s@]+\.[^\s@]+$/`.
fn is_address(address: &str) -> bool {
    let has_space = address.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((name, domain)) = address.split_once('@') else {
        return false;
    };
    let has_name = !name.is_empty();
    let has_one_at = !domain.contains('@');
    if !has_name {
        return false;
    }
    if !has_one_at {
        return false;
    }
    has_dotted_domain(domain)
}

fn problem_of(address: &str) -> Option<&'static str> {
    if address.is_empty() {
        return Some("Enter your email address");
    }
    let has_space = address.chars().any(char::is_whitespace);
    if has_space {
        return Some("An email address has no spaces");
    }
    let Some(at) = address.find('@') else {
        return Some("An email address has an @ in it");
    };
    if at == 0 {
        return Some("Add a name before the @");
    }
    if !is_address(address) {
        return Some("Add the domain after the @");
    }
    None
}

fn hint_of(status: Status, problem: &str) -> String {
    match status {
        Status::Invalid => problem.to_string(),
        Status::Busy => BUSY_HINT.to_string(),
        Status::Joined => JOINED_HINT.to_string(),
        Status::Failed => FAILED_MESSAGE.to_string(),
        Status::Idle => IDLE_HINT.to_string(),
    }
}

fn hint_tone_of(status: Status) -> &'static str {
    let is_invalid = status == Status::Invalid;
    let has_failed = status == Status::Failed;
    if is_invalid || has_failed {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn morph_state_of(status: Status) -> MorphState {
    match status {
        Status::Busy => MorphState::Busy,
        Status::Joined => MorphState::Done,
        _ => MorphState::Idle,
    }
}

/// Typing again takes a refused or failed attempt back to a fresh one.
fn settled_status_of(current: Status) -> Status {
    let is_invalid = current == Status::Invalid;
    let has_failed = current == Status::Failed;
    if is_invalid || has_failed {
        return Status::Idle;
    }
    current
}

fn leave(current: &mut Option<Joiner>) {
    if let Some(joiner) = current {
        joiner.is_leaving = true;
    }
}

/// Clears the joiner once it has left, and only then: a new one who
/// joined in the meantime stays.
fn clear_when_left(current: &mut Option<Joiner>) {
    let has_left = current.as_ref().is_some_and(|joiner| joiner.is_leaving);
    if has_left {
        *current = None;
    }
}

fn is_on_list(joiner: Option<&Joiner>) -> bool {
    joiner.is_some_and(|joiner| !joiner.is_leaving)
}

fn entries_of(people: &[WaitlistPerson], joiner: Option<&Joiner>) -> Vec<StackEntry> {
    let others = people.iter().map(StackEntry::of);
    let Some(joiner) = joiner else {
        return others.collect();
    };
    if joiner.is_leaving {
        return others.collect();
    }
    let you = StackEntry {
        id: joiner.id.clone(),
        name: joiner.name.clone(),
        is_arrival: joiner.is_new,
        label: Some("You".to_string()),
    };
    std::iter::once(you).chain(others).collect()
}

fn leaver_of(joiner: Option<&Joiner>) -> Option<WaitlistPerson> {
    let joiner = joiner?;
    if !joiner.is_leaving {
        return None;
    }
    let person = WaitlistPerson {
        id: joiner.id.clone(),
        name: joiner.name.clone(),
    };
    Some(person)
}

fn starting_status_of(joined_as: Option<&str>) -> Status {
    if joined_as.is_none() {
        return Status::Idle;
    }
    Status::Joined
}

fn starting_joiner_of(joined_as: Option<&str>) -> Option<Joiner> {
    let name = joined_as?;
    let joiner = Joiner {
        id: "you-0".to_string(),
        name: name.to_string(),
        is_leaving: false,
        is_new: false,
    };
    Some(joiner)
}

/// Runs `script` with the field's id in it. The script needs no answer.
fn run_on_field(script: &str, field_id: &str) {
    let id = format!("{field_id:?}");
    let source = script.replace(ID_SLOT, &id);
    let _ = document::eval(&source);
}

fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

#[derive(Clone, Copy)]
struct FieldActions {
    type_text: Callback<String>,
    submit: Callback<()>,
    undo: Callback<()>,
}

/// Types and sends from outside, for a demonstration.
#[derive(Clone, Copy, PartialEq)]
struct WaitlistFieldHandle {
    actions: CopyValue<Option<FieldActions>>,
}

impl WaitlistFieldHandle {
    /// Puts this text in the field, as typed.
    fn type_text(&self, text: String) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.type_text.call(text);
    }

    /// Sends the address in the field, as the button does.
    fn submit(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.submit.call(());
    }

    /// Takes the new address off the list, as Change email does.
    fn undo(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.undo.call(());
    }
}

/// A handle for a waitlist field, kept for the life of the component.
fn use_waitlist_field_handle() -> WaitlistFieldHandle {
    let actions = use_hook(|| CopyValue::new(None));
    WaitlistFieldHandle { actions }
}

/// An email field with its button. A refused address nudges the field
/// once and says what is wrong; a good one turns the button into "You are
/// on the list" and slides the new avatar into the stack while the last
/// one tucks under a counter that rolls. Change email takes the address
/// back.
#[component]
fn WaitlistField(
    /// The people on the list, the latest first, not counting the visitor.
    /// The first few wear the stack.
    people: Vec<WaitlistPerson>,
    /// How many people are on the list in all, the ones in the stack
    /// included and the visitor left out: the visitor is added once they
    /// join.
    total: f64,
    /// Called with a valid address and the answer to give once it is
    /// saved.
    on_join: Callback<(String, Answer)>,
    /// Starts as if this address had already joined, for a visitor who is
    /// on the list or for a picture that rests.
    joined_as: Option<&'static str>,
    /// The line beside the stack.
    caption: &'static str,
    /// Shows the button held down, for a demonstration that presses it.
    is_pressed: bool,
    /// Types and sends from outside, for a demonstration.
    handle: WaitlistFieldHandle,
) -> Element {
    let mut email = use_signal(|| joined_as.unwrap_or_default().to_string());
    let mut status = use_signal(|| starting_status_of(joined_as));
    let mut problem = use_signal(String::new);
    let mut joiner = use_signal(|| starting_joiner_of(joined_as));
    let mut announcement = use_signal(String::new);
    let mut focus_after = use_hook(|| CopyValue::new(false));
    let field_id = use_id();
    let hint_id = use_id();
    let mut join_count = use_hook(|| CopyValue::new(0_u32));
    let timeouts = use_timeouts();
    let is_still = use_prefers_reduced_motion();
    let current_joiner = joiner();
    let entries = entries_of(&people, current_joiner.as_ref());
    let leaver = leaver_of(current_joiner.as_ref());
    let is_listed = is_on_list(current_joiner.as_ref());
    let added = f64::from(u8::from(is_listed));
    let count = total + added;
    let current_status = status();
    let is_invalid = current_status == Status::Invalid;
    let is_busy = current_status == Status::Busy;
    let has_joined = current_status == Status::Joined;
    let is_locked = is_busy || has_joined;
    let hint = hint_of(current_status, &problem());

    let focused_id = field_id.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let current = status();
        let should_focus = *focus_after.peek();
        let is_idle = current == Status::Idle;
        if !should_focus || !is_idle {
            return;
        }
        focus_after.set(false);
        run_on_field(FOCUS, &focused_id);
    });

    let nudged_id = field_id.clone();
    let nudge = use_callback(move |_: ()| {
        let still = *is_still.peek();
        if still {
            return;
        }
        run_on_field(NUDGE, &nudged_id);
    });

    let refuse = use_callback(move |(message, announces): (&'static str, bool)| {
        status.set(Status::Invalid);
        problem.set(message.to_string());
        nudge.call(());
        if announces {
            announcement.set(message.to_string());
        }
    });

    let finish_join = use_callback(move |(name, is_saved, announces): (String, bool, bool)| {
        if !is_saved {
            status.set(Status::Failed);
            if announces {
                announcement.set(FAILED_MESSAGE.to_string());
            }
            return;
        }
        let number = *join_count.peek() + 1;
        join_count.set(number);
        let id = format!("you-{number}");
        let arrived = Joiner {
            id,
            name,
            is_leaving: false,
            is_new: true,
        };
        joiner.set(Some(arrived));
        status.set(Status::Joined);
        if announces {
            announcement.set(JOINED_MESSAGE.to_string());
        }
    });

    let attempt = use_callback(move |(address, announces): (String, bool)| {
        let current = *status.peek();
        let is_busy = current == Status::Busy;
        let has_joined = current == Status::Joined;
        let locked = is_busy || has_joined;
        if locked {
            return;
        }
        let trimmed = address.trim().to_string();
        if let Some(message) = problem_of(&trimmed) {
            refuse.call((message, announces));
            return;
        }
        status.set(Status::Busy);
        let name = trimmed.clone();
        let answer: Answer = Rc::new(move |is_saved: bool| {
            finish_join.call((name.clone(), is_saved, announces));
        });
        on_join.call((trimmed, answer));
    });

    let type_text = use_callback(move |text: String| {
        email.set(text);
        let current = *status.peek();
        status.set(settled_status_of(current));
    });

    let undo = use_callback(move |_: ()| {
        let has_joiner = joiner.peek().is_some();
        if !has_joiner {
            return;
        }
        joiner.with_mut(leave);
        status.set(Status::Idle);
        timeouts.schedule(move || joiner.with_mut(clear_when_left), LEAVE_MS);
    });

    let submit = use_callback(move |_: ()| {
        let address = email.peek().clone();
        attempt.call((address, false));
    });

    let submit_from_person = move |event: FormEvent| {
        event.prevent_default();
        let address = email.peek().clone();
        attempt.call((address, true));
    };

    let change_from_person = move |_: MouseEvent| {
        focus_after.set(true);
        undo.call(());
    };

    let mut kept = handle.actions;
    kept.set(Some(FieldActions {
        type_text,
        submit,
        undo,
    }));

    let hint_class = cn(&["text-xs", hint_tone_of(current_status)]);
    let label_for = field_id.clone();
    let described_by = hint_id.clone();
    let swap_key = hint.clone();
    rsx! {
        form {
            novalidate: true,
            onsubmit: submit_from_person,
            class: "flex w-full flex-col gap-4",
            div { class: "flex flex-col gap-1.5",
                label { r#for: label_for, class: "text-[13px] font-medium", "Join the waitlist" }
                div { class: "flex gap-2",
                    Input {
                        id: field_id,
                        r#type: "email",
                        name: "email",
                        inputmode: "email",
                        autocomplete: "email",
                        "spellcheck": "false",
                        placeholder: "you@company.com",
                        value: email(),
                        on_value_change: type_text,
                        readonly: readonly_if(is_locked),
                        aria_invalid: "{is_invalid}",
                        aria_describedby: described_by,
                    }
                    MorphButton {
                        r#type: "submit",
                        state: morph_state_of(current_status),
                        labels: button_labels(),
                        class: pressed_solid_of(is_pressed),
                    }
                }
                div { class: "flex items-start justify-between gap-3",
                    p { id: hint_id, class: hint_class,
                        Swap { swap_key, "{hint}" }
                    }
                    if has_joined {
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Link,
                            size: ButtonSize::Sm,
                            onclick: change_from_person,
                            class: "h-auto shrink-0 p-0 text-xs",
                            "Change email"
                        }
                    }
                }
            }
            WaitlistStack {
                entries,
                leaver,
                count,
                caption,
            }
            LiveRegion { message: announcement() }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum BeatKind {
    Type(String),
    Press,
    Submit,
    Undo,
}

#[derive(Clone, Debug, PartialEq)]
struct DemoBeat {
    after: f64,
    kind: BeatKind,
}

const TOTAL: f64 = 2418.0;

const FIRST_PART: &str = "amina";

const SECOND_PART: &str = "@example.com";

const FULL_ADDRESS: &str = "amina@example.com";

/// What the demonstration's server takes to answer, long enough for the
/// button to show it is working.
const JOIN_MS: u64 = 650;

fn people() -> Vec<WaitlistPerson> {
    let named = [
        ("theo", "Theo Marchetti"),
        ("priya", "Priya Raman"),
        ("kasongo", "Kasongo Tshibola"),
        ("elise", "Elise Moreau"),
        ("jonas", "Jonas Weber"),
    ];
    named
        .into_iter()
        .map(|(id, name)| WaitlistPerson {
            id: id.to_string(),
            name: name.to_string(),
        })
        .collect()
}

fn typed_beats_of(
    typed_before: &str,
    typed: &str,
    start_after: u64,
    character_ms: u64,
) -> Vec<DemoBeat> {
    let prefixes = prefixes_of(typed);
    prefixes
        .into_iter()
        .enumerate()
        .map(|(index, prefix)| {
            let after = key_delay_of(index, start_after, character_ms);
            let text = format!("{typed_before}{prefix}");
            DemoBeat {
                after: after as f64,
                kind: BeatKind::Type(text),
            }
        })
        .collect()
}

fn beat(after: f64, kind: BeatKind) -> DemoBeat {
    DemoBeat { after, kind }
}

/// The address is typed without its domain and sent, which is refused;
/// then it is finished and sent again, and joins.
fn demo_beats() -> Vec<DemoBeat> {
    let mut beats = typed_beats_of("", FIRST_PART, 1200, 80);
    beats.push(beat(600.0, BeatKind::Press));
    beats.push(beat(PRESS_LEAD, BeatKind::Submit));
    let finished = typed_beats_of(FIRST_PART, SECOND_PART, 1800, 70);
    beats.extend(finished);
    beats.push(beat(600.0, BeatKind::Press));
    beats.push(beat(PRESS_LEAD, BeatKind::Submit));
    beats.push(beat(4600.0, BeatKind::Undo));
    let cleared = BeatKind::Type(String::new());
    beats.push(beat(900.0, cleared));
    beats
}

fn resting_address_of(is_resting: bool) -> Option<&'static str> {
    if is_resting {
        return Some(FULL_ADDRESS);
    }
    None
}

#[component]
fn Input66Demo(is_resting: bool) -> Element {
    let field = use_waitlist_field_handle();
    let (pressed, press) = use_press::<&'static str>();
    let hover = use_hover();
    let timeouts = use_timeouts();
    let play_beat = move |kind: &BeatKind| match kind {
        BeatKind::Type(text) => field.type_text(text.clone()),
        BeatKind::Press => press.call(JOIN),
        BeatKind::Submit => field.submit(),
        BeatKind::Undo => field.undo(),
    };
    let steps: Vec<AutoplayStep> = demo_beats()
        .into_iter()
        .map(|beat| AutoplayStep::new(beat.after, move || play_beat(&beat.kind)))
        .collect();
    let is_enabled = !hover.is_hovered();
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .enabled(is_enabled);
    let demo = use_autoplay(steps, options);
    let kept = use_kept_height();
    let join_after_delay = use_callback(move |(_, answer): (String, Answer)| {
        timeouts.schedule(move || answer(true), JOIN_MS);
    });
    let is_join_pressed = pressed() == Some(JOIN);
    rsx! {
        div {
            class: "w-full max-w-[24rem]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onpointerenter: move |event| hover.starts(event),
            onpointerleave: move |_| hover.ends(),
            WaitlistField {
                handle: field,
                people: people(),
                total: TOTAL,
                on_join: join_after_delay,
                joined_as: resting_address_of(is_resting),
                caption: "on the waitlist · Illustrative",
                is_pressed: is_join_pressed,
            }
        }
    }
}

/// A waitlist field that refuses an address without its domain, then
/// joins the finished one and slides the new avatar into the stack. Under
/// reduced motion the piece rests on its best picture, the address in,
/// the button saying so and the new avatar in the stack, and the
/// demonstration is built again from there.
#[component]
pub fn Input66() -> Element {
    let is_still = use_prefers_reduced_motion();
    let is_resting = is_still();
    rsx! {
        Input66Demo { key: "{is_resting}", is_resting }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
