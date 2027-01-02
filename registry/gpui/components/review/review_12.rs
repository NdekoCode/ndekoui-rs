use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PencilIcon, RotateCcwIcon, TriangleAlertIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::radio_group::{Radio, RadioGroup};
use ndekoui_gpui::text_field::FormEvent;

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
use super::parts::shake::use_shake;
use super::parts::use_focus_hand_off::use_focus_hand_off;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuestionChoice {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuestionAnswer {
    pub choice_ids: Vec<&'static str>,
    pub other: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentQuestionPress {
    Submit,
    Reopen,
    Choice(&'static str),
}

#[derive(Clone)]
struct QuestionActions {
    pick: Callback<&'static str>,
    submit: Callback<()>,
    reopen: Callback<()>,
}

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

#[track_caller]
fn use_agent_question_handle(window: &mut Window, cx: &mut App) -> AgentQuestionHandle {
    let actions = use_hook(window, cx, || CopyValue::new(None));
    AgentQuestionHandle { actions }
}

fn row_look() -> Look {
    Look::new()
        .group("row")
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .relative()
        .flex()
        .cursor_pointer()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_2p5()
        .transition(
            Moves::COLORS | Moves::SHADOW | Moves::MOVE,
            150,
            Curve::OutStrong,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .has_data("checked", |look| {
            look.bg(theme().primary.opacity(0.06))
                .ring_color(theme().primary.opacity(0.4))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn mark_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.25))
        .bg(theme().card)
        .text_color(theme().primary_foreground)
        .flex()
        .size_4()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .group_data("row", "has-checked", |look| {
            look.bg(theme().primary).ring_color(theme().primary)
        })
}

fn row_pressed_look() -> Look {
    Look::new()
        .scale(0.985)
        .bg(theme().foreground.opacity(0.06))
}

const MISSING: &str = "Pick an answer or write your own first";

const MAX_NUMBERED: usize = 9;

fn row_pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return row_pressed_look();
    }
    Look::new()
}

fn digit_of(key: &WebKey) -> Option<usize> {
    let WebKey::Character(text) = key else {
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

fn other_tone_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new()
            .bg(theme().primary.opacity(0.06))
            .ring_color(theme().primary.opacity(0.4));
    }
    Look::new()
}

fn other_mark_tone_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new().bg(theme().primary).ring_color(theme().primary);
    }
    Look::new()
}

struct RadioMark {
    key: Key,
}

component!(RadioMark);

impl RadioMark {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for RadioMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let looks = cn([mark_look(), Look::new().mt_0p5().rounded_full()]);
        div().look(looks).data("aria-hidden", true).child(
            div().look(
                Look::new()
                    .block()
                    .size_1p5()
                    .scale(0.0)
                    .rounded_full()
                    .using(|look, vars| look.bg(vars.current()))
                    .transition(Moves::MOVE, 150, Curve::OutStrong)
                    .group_data("row", "has-checked", |look| look.scale(1.0)),
            ),
        )
    }
}

#[allow(dead_code)]
struct ChoiceRow {
    key: Key,
    choice: QuestionChoice,
    number: usize,
    is_hand_off_stop: bool,
    is_pressed: bool,
}

component!(ChoiceRow);

#[allow(dead_code)]
impl ChoiceRow {
    #[track_caller]
    pub fn new(choice: QuestionChoice) -> Self {
        Self {
            key: Key::here(),
            choice,
            number: 0,
            is_hand_off_stop: false,
            is_pressed: false,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
    }

    pub fn is_hand_off_stop(mut self, is_hand_off_stop: bool) -> Self {
        self.is_hand_off_stop = is_hand_off_stop;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }
}

impl RenderOnce for ChoiceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            choice,
            number,
            is_hand_off_stop,
            is_pressed,
            ..
        } = self;

        let pressed = row_pressed_of(is_pressed);
        let looks = cn([row_look(), pressed]);
        html::label()
            .look(looks)
            .child(
                Radio::new()
                    .look(Look::new().sr_only())
                    .value(choice.id)
                    .data("hand-off", is_hand_off_stop),
            )
            .child(RadioMark::new())
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(choice.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(choice.description),
                    ),
            )
            .child(
                Kbd::new()
                    .look(
                        Look::new()
                            .hidden()
                            .at_container(px(384.0), |look| look.flex()),
                    )
                    .data("aria-hidden", true)
                    .child(number.to_string()),
            )
    }
}

struct OtherRow {
    key: Key,
    value: String,
    placeholder: &'static str,
    is_chosen: bool,
    on_change: EventHandler<String>,
}

component!(OtherRow);

impl OtherRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            placeholder: "",
            is_chosen: false,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn placeholder(mut self, placeholder: &'static str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn is_chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for OtherRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            value,
            placeholder,
            is_chosen,
            on_change,
            ..
        } = self;

        let tone = other_tone_of(is_chosen);
        let looks = cn([row_look(), Look::new().items_center(), tone]);
        let mark_tone = other_mark_tone_of(is_chosen);
        let mark_looks = cn([mark_look(), Look::new().rounded_full(), mark_tone]);
        let keep_digits = move |event: KeyDownEvent| {
            let key = html::key_of(&event);
            let is_digit = digit_of(&key).is_some();
            if is_digit {
                stop_propagation();
            }
        };
        html::label()
            .look(looks)
            .child(
                div()
                    .look(mark_looks)
                    .data("aria-hidden", true)
                    .child(PencilIcon::new().look(Look::new().size_2p5())),
            )
            .child(
                html::input()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .bg(transparent_black())
                            .text_base()
                            .line_height(rems(1.5))
                            .placeholder(|look| {
                                look.text_color(theme().muted_foreground.opacity(0.75))
                            })
                            .md(|look| look.text_size(px(13.0))),
                    )
                    .r#type("text")
                    .value(value)
                    .placeholder(placeholder)
                    .on_input(move |event: FormEvent| on_change.call(event.value()))
                    .on_key_down(keep_digits),
            )
    }
}

struct MissingHint {
    key: Key,
}

component!(MissingHint);

impl MissingHint {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MissingHint {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shake = use_shake(window, cx);
        div()
            .look(
                Look::new()
                    .text_color(theme().warning_foreground)
                    .flex()
                    .items_center()
                    .gap_1p5()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(TriangleAlertIcon::new().look(Look::new().size_3p5()))
            .child(MISSING)
            .carried(shake.mover())
    }
}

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuestionAgent {
    pub name: &'static str,
    pub series: SeriesSlot,
}

struct AskingBody {
    key: Key,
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
}

component!(AskingBody);

impl AskingBody {
    #[track_caller]
    pub fn new(
        agent: QuestionAgent,
        choices: Vec<QuestionChoice>,
        active_ids: Vec<&'static str>,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            question: "",
            reason: "",
            choices,
            active_ids,
            other: String::new(),
            on_other_change: Callback::new(|_| {}),
            nudges: 0,
            pressed: None,
            on_pick: Callback::new(|_| {}),
            on_submit: Callback::new(|_| {}),
        }
    }

    pub fn question(mut self, question: &'static str) -> Self {
        self.question = question;
        self
    }

    pub fn reason(mut self, reason: &'static str) -> Self {
        self.reason = reason;
        self
    }

    pub fn other(mut self, other: impl Into<String>) -> Self {
        self.other = other.into();
        self
    }

    pub fn on_other_change(mut self, on_other_change: impl Fn(String) + 'static) -> Self {
        self.on_other_change = Callback::new(on_other_change);
        self
    }

    pub fn nudges(mut self, nudges: u32) -> Self {
        self.nudges = nudges;
        self
    }

    pub fn pressed(mut self, pressed: AgentQuestionPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(&'static str) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Callback::new(on_submit);
        self
    }
}

impl RenderOnce for AskingBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            agent,
            question,
            reason,
            choices,
            active_ids,
            other,
            on_other_change,
            nudges,
            pressed,
            on_pick,
            on_submit,
            ..
        } = self;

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
        let pick_value = {
            let on_pick = on_pick.clone();
            let ids: Vec<&'static str> = choices.iter().map(|choice| choice.id).collect();
            move |value: String| {
                let picked = ids.iter().find(|id| **id == value);
                if let Some(picked) = picked {
                    on_pick.call(picked);
                }
            }
        };
        let handle_keys = {
            let on_pick = on_pick.clone();
            let on_submit = on_submit.clone();
            move |event: KeyDownEvent| {
                let is_composing = html::is_composing(&event);
                let modifiers = event.keystroke.modifiers;
                let has_command = modifiers.platform || modifiers.control;
                let has_modifier = has_command || modifiers.alt;
                let is_blocked = is_composing || has_modifier;
                if is_blocked {
                    return;
                }
                let key = html::key_of(&event);
                if let Some(number) = digit_of(&key) {
                    let index = number - 1;
                    if let Some(choice) = keyed_choices.get(index) {
                        prevent_default();
                        on_pick.call(choice.id);
                    }
                    return;
                }
                let is_enter = key == WebKey::Enter;
                if is_enter {
                    prevent_default();
                    on_submit.call(());
                }
            }
        };
        let keep_enter = move |event: KeyDownEvent| {
            let is_enter = html::key_of(&event) == WebKey::Enter;
            if is_enter {
                stop_propagation();
            }
        };
        let is_send_pressed = pressed == Some(AgentQuestionPress::Submit);
        let send_look = pressed_solid_of(is_send_pressed);
        html::tag()
            .look(Look::new().flex().flex_col().gap_3().p_4())
            .role(Role::Group)
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        MeshTile::new()
                            .seed(agent.name)
                            .color(series_color_of(agent.series)),
                    )
                    .child(
                        html::inline()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name),
                            )
                            .child(" needs an answer before it goes on"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(question),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().foreground)
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Why it asks "),
                            )
                            .child(reason),
                    ),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().min_w_0().flex_col().gap_1p5())
                    .value(first_active.unwrap_or_default())
                    .on_value_change(pick_value)
                    .child(div().look(Look::new().sr_only()).child(question))
                    .children(choices.into_iter().enumerate().map(|(index, choice)| {
                        ChoiceRow::new(choice)
                            .key(choice.id)
                            .number(index + 1)
                            .is_hand_off_stop(stop_id == Some(choice.id))
                            .is_pressed(pressed == Some(AgentQuestionPress::Choice(choice.id)))
                    }))
                    .child(
                        OtherRow::new()
                            .value(other)
                            .placeholder("Something else")
                            .is_chosen(has_other)
                            .on_change(move |event| on_other_change.call(event)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2(),
                    )
                    .child(
                        Button::new()
                            .look(send_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_submit.call(()))
                            .on_key_down(keep_enter)
                            .child("Send answer"),
                    )
                    .map(|parent| {
                        if is_missing {
                            return parent.child(MissingHint::new().key(nudges.to_string()));
                        }
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(format!("{keys_hint}, "))
                                .child(Kbd::new().child("Enter"))
                                .child(" sends"),
                        )
                    }),
            )
    }
}

struct FaceRow {
    key: Key,
    content: AnyElement,
    presence: PresenceRow,
}

component!(FaceRow);

impl FaceRow {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            content: Empty.into_any_element(),
            presence,
        }
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = content.into_any_element();
        self
    }
}

impl RenderOnce for FaceRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            content, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div().look(presence.look()).child(content).carried(presence)
    }
}

struct AgentQuestion {
    key: Key,
    agent: QuestionAgent,
    question: &'static str,
    reason: &'static str,
    choices: Vec<QuestionChoice>,
    other: String,
    on_other_change: EventHandler<String>,
    default_choice_ids: Vec<&'static str>,
    reset_token: u32,
    handle: AgentQuestionHandle,
    pressed: Option<AgentQuestionPress>,
    is_demonstrating: bool,
}

component!(AgentQuestion);

impl AgentQuestion {
    #[track_caller]
    pub fn new(
        agent: QuestionAgent,
        choices: Vec<QuestionChoice>,
        default_choice_ids: Vec<&'static str>,
        handle: AgentQuestionHandle,
    ) -> Self {
        Self {
            key: Key::here(),
            agent,
            question: "",
            reason: "",
            choices,
            other: String::new(),
            on_other_change: Callback::new(|_| {}),
            default_choice_ids,
            reset_token: 0,
            handle,
            pressed: None,
            is_demonstrating: false,
        }
    }

    pub fn question(mut self, question: &'static str) -> Self {
        self.question = question;
        self
    }

    pub fn reason(mut self, reason: &'static str) -> Self {
        self.reason = reason;
        self
    }

    pub fn other(mut self, other: impl Into<String>) -> Self {
        self.other = other.into();
        self
    }

    pub fn on_other_change(mut self, on_other_change: impl Fn(String) + 'static) -> Self {
        self.on_other_change = Callback::new(on_other_change);
        self
    }

    pub fn reset_token(mut self, reset_token: u32) -> Self {
        self.reset_token = reset_token;
        self
    }

    pub fn pressed(mut self, pressed: AgentQuestionPress) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn is_demonstrating(mut self, is_demonstrating: bool) -> Self {
        self.is_demonstrating = is_demonstrating;
        self
    }
}

impl RenderOnce for AgentQuestion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            agent,
            question,
            reason,
            choices,
            other,
            on_other_change,
            default_choice_ids,
            reset_token,
            handle,
            pressed,
            is_demonstrating,
            ..
        } = self;

        let defaults = default_choice_ids.clone();
        let choice_ids = use_signal(window, cx, || defaults);
        let answer = use_signal(window, cx, || None::<QuestionAnswer>);
        let nudges = use_signal(window, cx, || 0_u32);
        let notice = use_signal(window, cx, String::new);
        let seen_token = use_signal(window, cx, || reset_token);
        let phase = phase_of(answer.read().as_ref());
        let hand_off = use_focus_hand_off(window, cx, phase);
        let active_ids = active_ids_of(&choice_ids.read(), &other);
        use_reactive_effect(window, cx, (reset_token, default_choice_ids.clone()), {
            let answer = answer.clone();
            let choice_ids = choice_ids.clone();
            let nudges = nudges.clone();
            move |(reset_token, default_choice_ids)| {
                let seen = *seen_token.peek();
                if seen == reset_token {
                    return;
                }
                seen_token.set(reset_token);
                choice_ids.set(default_choice_ids);
                answer.set(None);
                nudges.set(0);
            }
        });
        let has_written = !other.is_empty();
        let pick = use_callback(window, cx, {
            let on_other_change = on_other_change.clone();
            move |choice_id: &'static str| {
                choice_ids.set(vec![choice_id]);
                if has_written {
                    on_other_change.call(String::new());
                }
            }
        });
        let trimmed = other.trim().to_string();
        let submitted_ids = active_ids.clone();
        let answer_choices = choices.clone();
        let submit = use_callback(window, cx, {
            let answer = answer.clone();
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            let nudges = nudges.clone();
            move |_: ()| {
                let has_answer = !submitted_ids.is_empty() || !trimmed.is_empty();
                if !has_answer {
                    *nudges.write() += 1;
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
            }
        });
        let reopen = use_callback(window, cx, {
            let answer = answer.clone();
            let hand_off = hand_off.clone();
            let notice = notice.clone();
            move |_: ()| {
                hand_off.mark_if_focus_inside();
                answer.set(None);
                notice.set("The question is open again".to_string());
            }
        });
        let kept = handle.actions;
        kept.set(Some(QuestionActions {
            pick: pick.clone(),
            submit: submit.clone(),
            reopen: reopen.clone(),
        }));
        let face = face_of(answer());
        let faces = use_swap(window, cx, &face, face_key_of);
        let rows = faces.rows();
        let is_reopen_pressed = pressed == Some(AgentQuestionPress::Reopen);
        let current_notice = notice();
        let message = spoken_unless(is_demonstrating, &current_notice).to_string();
        let content_of = move |face: QuestionFace| {
            let QuestionFace::Answered(given) = face else {
                return AskingBody::new(agent, choices.clone(), active_ids.clone())
                    .question(question)
                    .reason(reason)
                    .other(other.clone())
                    .on_other_change({
                        let on_other_change = on_other_change.clone();
                        move |event| on_other_change.call(event)
                    })
                    .nudges(nudges())
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_pick({
                        let pick = pick.clone();
                        move |event| pick.call(event)
                    })
                    .on_submit({
                        let submit = submit.clone();
                        move |event| submit.call(event)
                    })
                    .into_any_element();
            };
            let text = answer_text_of(&given, &choices);
            SettledLine::new()
                .icon(
                    DrawnCheck::new()
                        .tone(DrawnCheckTone::Success)
                        .entrance(DrawnCheckEntrance::Draw)
                        .into_any_element(),
                )
                .action_label("Change")
                .action_icon(RotateCcwIcon::new().into_any_element())
                .on_action({
                    let reopen = reopen.clone();
                    move |event| reopen.call(event)
                })
                .is_action_pressed(is_reopen_pressed)
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child("You answered: "),
                )
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(text),
                )
                .into_any_element()
        };
        div()
            .look(
                Look::new()
                    .surface_raised()
                    .container()
                    .overflow_hidden()
                    .rounded(theme().radius_xl),
            )
            .track_focus(&hand_off.focus_scope())
            .child(AnimatedSize::new().children(rows.into_iter().map(|row| {
                FaceRow::new(row.presence)
                    .key(row.key)
                    .content(content_of(row.item))
            })))
            .child(LiveRegion::new().message(message))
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

struct QuestionDemo {
    key: Key,
    is_resting: bool,
}

component!(QuestionDemo);

impl QuestionDemo {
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

impl RenderOnce for QuestionDemo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_resting, .. } = self;

        let other = use_signal(window, cx, String::new);
        let round = use_signal(window, cx, || 0_u32);
        let card = use_agent_question_handle(window, cx);
        let (pressed, press) = use_press::<AgentQuestionPress>(window, cx);
        let reset_demo = {
            let other = other.clone();
            let round = round.clone();
            move || {
                other.set(String::new());
                *round.write() += 1;
            }
        };
        let typing = TypingOptions {
            start_after: 1100.0,
            character_ms: 45.0,
        };
        let mut steps = vec![
            AutoplayStep::new(1500.0, {
                let press = press.clone();
                move || press.call(AgentQuestionPress::Choice("staging"))
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.pick("staging")
            }),
            AutoplayStep::new(1100.0, {
                let press = press.clone();
                move || press.call(AgentQuestionPress::Submit)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.submit()
            }),
            AutoplayStep::new(2200.0, {
                let press = press.clone();
                move || press.call(AgentQuestionPress::Reopen)
            }),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.reopen()
            }),
        ];
        steps.extend(typing_steps(
            OTHER_ANSWER,
            {
                let other = other.clone();
                move |text| other.set(text)
            },
            typing,
        ));
        steps.extend([
            AutoplayStep::new(900.0, move || press.call(AgentQuestionPress::Submit)),
            AutoplayStep::new(PRESS_LEAD, {
                let card = card.clone();
                move || card.submit()
            }),
            AutoplayStep::new(2400.0, hold),
        ]);
        let options = AutoplayOptions::new()
            .loop_after(2200.0)
            .on_reset(reset_demo);
        let demo = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(26.0))
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                AgentQuestion::new(
                    PLANNER,
                    CHOICES.to_vec(),
                    resting_choices_of(is_resting),
                    card,
                )
                .question("Where should the orders migration run first?")
                .reason("It cannot be rolled back once it reaches production")
                .other(other())
                .on_other_change(move |text: String| other.set(text))
                .reset_token(round())
                .when_some(pressed(), |parent, pressed| parent.pressed(pressed))
                .is_demonstrating(demo.is_autoplaying()),
            )
            .child(demo.probe())
            .child(kept.probe())
    }
}

pub struct Review12 {
    key: Key,
}

component!(Review12);
ndekoui_gpui::default_new!(Review12);

#[allow(dead_code)]
impl Review12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Review12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_resting = should_reduce_motion();
        QuestionDemo::new()
            .key(is_resting.to_string())
            .is_resting(is_resting)
    }
}
