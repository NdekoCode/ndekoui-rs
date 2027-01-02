use std::rc::Rc;

use gpui::ClickEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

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

use super::parts::use_hover::use_hover;
use super::parts::waitlist_stack::{StackEntry, WaitlistPerson, WaitlistStack};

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
    is_new: bool,
}

const IDLE_HINT: &str = "One email when your invite is ready";

const BUSY_HINT: &str = "Adding you to the list";

const JOINED_HINT: &str = "We will email you when your spot opens";

const JOINED_MESSAGE: &str = "You are on the list";

const FAILED_MESSAGE: &str = "Something went wrong, try again";

const LEAVE_MS: u64 = 500;

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const JOIN: &str = "join";

type Answer = Rc<dyn Fn(bool)>;

fn button_labels() -> MorphLabels {
    MorphLabels {
        idle: "Join waitlist".to_string(),
        busy: "Joining".to_string(),
        done: JOINED_MESSAGE.to_string(),
    }
}

fn has_dotted_domain(domain: &str) -> bool {
    let last = domain.len().saturating_sub(1);
    let dots = domain.match_indices('.');
    let mut inner_dots = dots.filter(|(at, _)| *at > 0 && *at < last);
    inner_dots.next().is_some()
}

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

fn hint_tone_of(status: Status) -> Look {
    let is_invalid = status == Status::Invalid;
    let has_failed = status == Status::Failed;
    if is_invalid || has_failed {
        return Look::new().text_color(theme().destructive_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn morph_state_of(status: Status) -> MorphState {
    match status {
        Status::Busy => MorphState::Busy,
        Status::Joined => MorphState::Done,
        _ => MorphState::Idle,
    }
}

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

fn readonly_if(is_locked: bool) -> Option<bool> {
    if is_locked {
        return Some(true);
    }
    None
}

#[derive(Clone)]
struct FieldActions {
    type_text: Callback<String>,
    submit: Callback<()>,
    undo: Callback<()>,
}

#[derive(Clone, Copy, PartialEq)]
struct WaitlistFieldHandle {
    actions: CopyValue<Option<FieldActions>>,
}

impl WaitlistFieldHandle {
    fn type_text(&self, text: String) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.type_text.call(text);
    }

    fn submit(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.submit.call(());
    }

    fn undo(&self) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        actions.undo.call(());
    }
}

#[track_caller]
fn use_waitlist_field_handle(window: &mut Window, cx: &mut App) -> WaitlistFieldHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    WaitlistFieldHandle { actions }
}

struct WaitlistField {
    key: Key,
    people: Vec<WaitlistPerson>,
    total: f64,
    on_join: Callback<(String, Answer)>,
    joined_as: Option<&'static str>,
    caption: &'static str,
    is_pressed: bool,
    handle: WaitlistFieldHandle,
}

component!(WaitlistField);

impl WaitlistField {
    #[track_caller]
    pub fn new(people: Vec<WaitlistPerson>, handle: WaitlistFieldHandle) -> Self {
        Self {
            key: Key::here(),
            people,
            total: 0.0,
            on_join: Callback::new(|_| {}),
            joined_as: None,
            caption: "",
            is_pressed: false,
            handle,
        }
    }

    pub fn total(mut self, total: f64) -> Self {
        self.total = total;
        self
    }

    pub fn on_join(mut self, on_join: impl Fn((String, Answer)) + 'static) -> Self {
        self.on_join = Callback::new(on_join);
        self
    }

    pub fn joined_as(mut self, joined_as: &'static str) -> Self {
        self.joined_as = Some(joined_as);
        self
    }

    pub fn caption(mut self, caption: &'static str) -> Self {
        self.caption = caption;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for WaitlistField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            people,
            total,
            on_join,
            joined_as,
            caption,
            is_pressed,
            handle,
            ..
        } = self;

        let email = use_signal(window, cx, || joined_as.unwrap_or_default().to_string());
        let status = use_signal(window, cx, || starting_status_of(joined_as));
        let problem = use_signal(window, cx, String::new);
        let joiner = use_signal(window, cx, || starting_joiner_of(joined_as));
        let announcement = use_signal(window, cx, String::new);
        let focus_after = use_hook(window, cx, || CopyValue::new(false));
        let field_id = use_id(window, cx);
        let hint_id = use_id(window, cx);
        let join_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let timeouts = use_timeouts(window, cx);
        let is_still = use_prefers_reduced_motion(window, cx);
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
        use_effect(window, cx, {
            let focus_after = focus_after.clone();
            let status = status.clone();
            move || {
                let current = status();
                let should_focus = *focus_after.peek();
                let is_idle = current == Status::Idle;
                if !should_focus || !is_idle {
                    return;
                }
                focus_after.set(false);
                page::select_id(&focused_id);
            }
        });

        let nudged_id = field_id.clone();
        let nudge = use_callback(window, cx, move |_: ()| {
            let still = *is_still.peek();
            if still {
                return;
            }
            nudge_script(&nudged_id);
        });

        let refuse = use_callback(window, cx, {
            let announcement = announcement.clone();
            let status = status.clone();
            move |(message, announces): (&'static str, bool)| {
                status.set(Status::Invalid);
                problem.set(message.to_string());
                nudge.call(());
                if announces {
                    announcement.set(message.to_string());
                }
            }
        });

        let finish_join = use_callback(window, cx, {
            let announcement = announcement.clone();
            let joiner = joiner.clone();
            let status = status.clone();
            move |(name, is_saved, announces): (String, bool, bool)| {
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
            }
        });

        let attempt = use_callback(window, cx, {
            let status = status.clone();
            move |(address, announces): (String, bool)| {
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
                let answer: Answer = Rc::new({
                    let finish_join = finish_join.clone();
                    move |is_saved: bool| {
                        finish_join.call((name.clone(), is_saved, announces));
                    }
                });
                on_join.call((trimmed, answer));
            }
        });

        let type_text = use_callback(window, cx, {
            let email = email.clone();
            let status = status.clone();
            move |text: String| {
                email.set(text);
                let current = *status.peek();
                status.set(settled_status_of(current));
            }
        });

        let undo = use_callback(window, cx, move |_: ()| {
            let has_joiner = joiner.peek().is_some();
            if !has_joiner {
                return;
            }
            joiner.with_mut(leave);
            status.set(Status::Idle);
            timeouts.schedule(
                {
                    let joiner = joiner.clone();
                    move || joiner.with_mut(clear_when_left)
                },
                LEAVE_MS,
            );
        });

        let submit = use_callback(window, cx, {
            let attempt = attempt.clone();
            let email = email.clone();
            move |_: ()| {
                let address = email.peek().clone();
                attempt.call((address, false));
            }
        });

        let submit_from_person = {
            let email = email.clone();
            move |_: FormEvent| {
                prevent_default();
                let address = email.peek().clone();
                attempt.call((address, true));
            }
        };

        let change_from_person = {
            let undo = undo.clone();
            move |_: ClickEvent| {
                focus_after.set(true);
                undo.call(());
            }
        };

        let kept = handle.actions;
        kept.set(Some(FieldActions {
            type_text: type_text.clone(),
            submit,
            undo,
        }));

        let hint_look = cn([
            Look::new().text_xs().line_height(rems(1.0)),
            hint_tone_of(current_status),
        ]);
        let label_for = field_id.clone();
        let swap_key = hint.clone();
        control::form(
            submit_from_person,
            div()
                .look(Look::new().flex().w_full().flex_col().gap_4())
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .r#for(label_for)
                                .child("Join the waitlist"),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    Input::new()
                                        .id(field_id.clone())
                                        .r#type("email")
                                        .placeholder("you@company.com")
                                        .value(email())
                                        .on_value_change(move |event| type_text.call(event))
                                        .readonly(readonly_if(is_locked).is_some())
                                        .aria_invalid(is_invalid),
                                )
                                .child(
                                    MorphButton::new()
                                        .look(pressed_solid_of(is_pressed))
                                        .r#type("submit")
                                        .state(morph_state_of(current_status))
                                        .labels(button_labels()),
                                )
                                .carried(page::shaken(format!("{}-box", field_id))),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_start().justify_between().gap_3())
                                .child(html::tag().look(hint_look).id(hint_id).child(
                                    Swap::new().swap_key(swap_key).content(move || hint.clone()),
                                ))
                                .when(has_joined, |parent| {
                                    parent.child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .h_auto()
                                                    .flex_shrink_0()
                                                    .p_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .r#type("button")
                                            .variant(ButtonVariant::Link)
                                            .size(ButtonSize::Sm)
                                            .on_click(change_from_person)
                                            .child("Change email"),
                                    )
                                }),
                        ),
                )
                .child(
                    WaitlistStack::new(entries)
                        .when_some(leaver, |parent, leaver| parent.leaver(leaver))
                        .count(count)
                        .caption(caption),
                )
                .child(LiveRegion::new().message(announcement())),
        )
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

struct Input66Demo {
    key: Key,
    is_resting: bool,
}

component!(Input66Demo);

impl Input66Demo {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_resting: false,
        }
    }

    pub fn is_resting(mut self, is_resting: bool) -> Self {
        self.is_resting = is_resting;
        self
    }
}

impl RenderOnce for Input66Demo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let field = use_waitlist_field_handle(window, cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let hover = use_hover(window, cx);
        let timeouts = use_timeouts(window, cx);
        let play_beat = {
            let field = field.clone();
            move |kind: &BeatKind| match kind {
                BeatKind::Type(text) => field.type_text(text.clone()),
                BeatKind::Press => press.call(JOIN),
                BeatKind::Submit => field.submit(),
                BeatKind::Undo => field.undo(),
            }
        };
        let steps: Vec<AutoplayStep> = demo_beats()
            .into_iter()
            .map(|beat| {
                AutoplayStep::new(beat.after, {
                    let play_beat = play_beat.clone();
                    move || play_beat(&beat.kind)
                })
            })
            .collect();
        let is_enabled = !hover.is_hovered();
        let options = AutoplayOptions::new()
            .loop_after(1500.0)
            .enabled(is_enabled);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let join_after_delay = use_callback(window, cx, move |(_, answer): (String, Answer)| {
            timeouts.schedule(move || answer(true), JOIN_MS);
        });
        let is_join_pressed = pressed() == Some(JOIN);
        html::tag()
            .look(cn([
                Look::new().w_full().max_w_96(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                WaitlistField::new(people(), field)
                    .total(TOTAL)
                    .on_join(move |event| join_after_delay.call(event))
                    .when_some(resting_address_of(is_resting), |parent, joined_as| {
                        parent.joined_as(joined_as)
                    })
                    .caption("on the waitlist · Illustrative")
                    .is_pressed(is_join_pressed),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Input66 {
    key: Key,
}

component!(Input66);
ndekoui_gpui::default_new!(Input66);

#[allow(dead_code)]
impl Input66 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input66 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(window, cx);
        let is_resting = is_still();
        Input66Demo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}

pub(super) fn nudge_script(field_id: &str) {
    page::shake(&format!("{field_id}-box"));
}
