use std::sync::Arc;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::use_hover::use_hover;
use super::parts::waitlist_stack::{StackEntry, WaitlistPerson, WaitlistStack};
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, key_delay_of, prefixes_of, pressed_solid_of, use_press,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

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

const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)"},{"transform":"translateX(-4px)"},{"transform":"translateX(4px)"},{"transform":"translateX(-2px)"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":300,"easing":"cubic-bezier(0.23, 1, 0.32, 1)"}"#;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const JOIN: &str = "join";

/// What a join answers once the address is saved: `true` joins, `false`
/// shows an error and lets them try again.
type Answer = Arc<dyn Fn(bool) + Send + Sync>;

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

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

#[derive(Clone, Copy)]
struct FieldActions {
    type_text: Callback<String>,
    submit: Callback<()>,
    undo: Callback<()>,
}

/// Types and sends from outside, for a demonstration.
#[derive(Clone, Copy)]
struct WaitlistFieldHandle {
    actions: StoredValue<Option<FieldActions>>,
}

impl Default for WaitlistFieldHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl WaitlistFieldHandle {
    /// Puts this text in the field, as typed.
    fn type_text(&self, text: String) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.type_text.run(text);
    }

    /// Sends the address in the field, as the button does.
    fn submit(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.submit.run(());
    }

    /// Takes the new address off the list, as Change email does.
    fn undo(&self) {
        let Some(actions) = self.actions.get_value() else {
            return;
        };
        actions.undo.run(());
    }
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
    #[prop(into)]
    is_pressed: Signal<bool>,
    /// Types and sends from outside, for a demonstration.
    handle: WaitlistFieldHandle,
) -> impl IntoView {
    let starting_email = joined_as.unwrap_or_default().to_string();
    let email = RwSignal::new(starting_email);
    let status = RwSignal::new(starting_status_of(joined_as));
    let problem = RwSignal::new(String::new());
    let joiner = RwSignal::new(starting_joiner_of(joined_as));
    let announcement = RwSignal::new(String::new());
    let row = NodeRef::<Div>::new();
    let field = NodeRef::<leptos::html::Input>::new();
    let focus_after = StoredValue::new(false);
    let field_id = use_id();
    let hint_id = use_id();
    let join_count = StoredValue::new(0_u32);
    let timeouts = use_timeouts();
    let is_still = use_prefers_reduced_motion();
    let people = StoredValue::new(people);
    let entries = Signal::derive(move || {
        let current = joiner.get();
        people.with_value(|people| entries_of(people, current.as_ref()))
    });
    let leaver = Signal::derive(move || {
        let current = joiner.get();
        leaver_of(current.as_ref())
    });
    let count = Signal::derive(move || {
        let current = joiner.get();
        let is_listed = is_on_list(current.as_ref());
        let added = f64::from(u8::from(is_listed));
        total + added
    });
    let is_invalid = Memo::new(move |_| status.get() == Status::Invalid);
    let has_joined = Memo::new(move |_| status.get() == Status::Joined);
    let is_locked = Memo::new(move |_| {
        let current = status.get();
        let is_busy = current == Status::Busy;
        let joined = current == Status::Joined;
        is_busy || joined
    });
    let hint = Signal::derive(move || {
        let current = status.get();
        problem.with(|problem| hint_of(current, problem))
    });

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let current = status.get();
        let should_focus = focus_after.get_value();
        let is_idle = current == Status::Idle;
        if !should_focus || !is_idle {
            return;
        }
        focus_after.set_value(false);
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
        input.select();
    });

    let nudge = move || {
        let still = is_still.get_untracked();
        let Some(element) = row.get_untracked() else {
            return;
        };
        if still {
            return;
        }
        animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
    };

    let refuse = move |message: &'static str, announces: bool| {
        status.set(Status::Invalid);
        problem.set(message.to_string());
        nudge();
        if announces {
            announcement.set(message.to_string());
        }
    };

    let finish_join = move |name: String, is_saved: bool, announces: bool| {
        if !is_saved {
            status.set(Status::Failed);
            if announces {
                announcement.set(FAILED_MESSAGE.to_string());
            }
            return;
        }
        join_count.update_value(|count| *count += 1);
        let number = join_count.get_value();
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
    };

    let attempt = move |address: String, announces: bool| {
        let locked = is_locked.get_untracked();
        if locked {
            return;
        }
        let trimmed = address.trim().to_string();
        if let Some(message) = problem_of(&trimmed) {
            refuse(message, announces);
            return;
        }
        status.set(Status::Busy);
        let name = trimmed.clone();
        let answer: Answer = Arc::new(move |is_saved: bool| {
            finish_join(name.clone(), is_saved, announces);
        });
        on_join.run((trimmed, answer));
    };

    let type_text = move |text: String| {
        email.set(text);
        status.update(|current| *current = settled_status_of(*current));
    };

    let undo = move || {
        let has_joiner = joiner.with_untracked(Option::is_some);
        if !has_joiner {
            return;
        }
        joiner.update(leave);
        status.set(Status::Idle);
        timeouts.schedule(move || joiner.update(clear_when_left), LEAVE_MS);
    };

    let submit = move || {
        let address = email.get_untracked();
        attempt(address, false);
    };

    let submit_from_person = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let address = email.get_untracked();
        attempt(address, true);
    };

    let change_from_person = move |_: ev::MouseEvent| {
        focus_after.set_value(true);
        undo();
    };

    let actions = FieldActions {
        type_text: Callback::new(type_text),
        submit: Callback::new(move |()| submit()),
        undo: Callback::new(move |()| undo()),
    };
    handle.actions.set_value(Some(actions));

    let morph_state = Signal::derive(move || morph_state_of(status.get()));
    let button_class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    let hint_class = move || cn(&["text-xs", hint_tone_of(status.get())]);
    let invalid_value = move || is_invalid.get().to_string();
    let typed = Signal::derive(move || email.get());
    let label_for = field_id.clone();
    let described_by = hint_id.clone();
    let change_button = move || {
        let shows = has_joined.get();
        shows.then(|| {
            view! {
                <Button
                    r#type="button"
                    variant=ButtonVariant::Link
                    size=ButtonSize::Sm
                    on_click=change_from_person
                    class="h-auto shrink-0 p-0 text-xs"
                >
                    "Change email"
                </Button>
            }
        })
    };
    view! {
        <form novalidate=true on:submit=submit_from_person class="flex w-full flex-col gap-4">
            <div class="flex flex-col gap-1.5">
                <label for=label_for class="text-[13px] font-medium">
                    "Join the waitlist"
                </label>
                <div node_ref=row class="flex gap-2">
                    <Input
                        node_ref=field
                        id=field_id
                        attr:r#type="email"
                        attr:name="email"
                        attr:inputmode="email"
                        attr:autocomplete="email"
                        attr:spellcheck="false"
                        attr:placeholder="you@company.com"
                        value=typed
                        on_value_change=type_text
                        attr:readonly=move || is_locked.get()
                        attr:aria-invalid=invalid_value
                        aria_describedby=described_by
                    />
                    <MorphButton
                        r#type="submit"
                        state=morph_state
                        labels=button_labels()
                        class=button_class
                    />
                </div>
                <div class="flex items-start justify-between gap-3">
                    <p id=hint_id class=hint_class>
                        <Swap swap_key=hint>{move || hint.get()}</Swap>
                    </p>
                    {change_button}
                </div>
            </div>
            <WaitlistStack entries=entries leaver=leaver count=count caption=caption />
            <LiveRegion message=announcement />
        </form>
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
fn Input66Demo(is_resting: bool) -> impl IntoView {
    let field = WaitlistFieldHandle::default();
    let (pressed, press) = use_press::<&'static str>();
    let hover = use_hover();
    let timeouts = use_timeouts();
    let play_beat = move |kind: &BeatKind| match kind {
        BeatKind::Type(text) => field.type_text(text.clone()),
        BeatKind::Press => press.run(JOIN),
        BeatKind::Submit => field.submit(),
        BeatKind::Undo => field.undo(),
    };
    let steps: Vec<AutoplayStep> = demo_beats()
        .into_iter()
        .map(|beat| AutoplayStep::new(beat.after, move || play_beat(&beat.kind)))
        .collect();
    let is_enabled = Signal::derive(move || !hover.is_hovered().get());
    let options = AutoplayOptions::new()
        .loop_after(1500.0)
        .enabled(is_enabled);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let join_after_delay = Callback::new(move |(_, answer): (String, Answer)| {
        timeouts.schedule(move || answer(true), JOIN_MS);
    });
    let is_join_pressed = Signal::derive(move || pressed.get() == Some(JOIN));
    view! {
        <div
            node_ref=demo.node_ref
            class="w-full max-w-[24rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <WaitlistField
                handle=field
                people=people()
                total=TOTAL
                on_join=join_after_delay
                joined_as=resting_address_of(is_resting)
                caption="on the waitlist · Illustrative"
                is_pressed=is_join_pressed
            />
        </div>
    }
}

/// A waitlist field that refuses an address without its domain, then
/// joins the finished one and slides the new avatar into the stack. Under
/// reduced motion the piece rests on its best picture, the address in,
/// the button saying so and the new avatar in the stack, and the
/// demonstration is built again from there.
#[component]
pub fn Input66() -> impl IntoView {
    let is_still = use_prefers_reduced_motion();
    move || {
        let is_resting = is_still.get();
        view! { <Input66Demo is_resting=is_resting /> }
    }
}
