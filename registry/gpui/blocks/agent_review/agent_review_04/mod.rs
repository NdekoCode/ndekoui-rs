pub mod browser;
pub mod data;
pub mod session;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, StopIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{Slider, SliderControl, SliderIndicator, SliderThumb, SliderTrack};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::{Timespan, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::{ClockGate, LiveDuration};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::replay_button::ReplayButton;

use self::browser::{BrowserFrame, FormHandlers};
use self::data::{OPERATOR, PERSON_NAME, TASK, format_price, total_of};
use self::session::{
    Actor, ApprovalStatus, ComputerAction, ComputerState, Decision, Frame, LOOP_AFTER_MS,
    SessionStatus, initial, is_agent_held, live_frame_of, reducer, resting, script, shown_frame_of,
};

fn log_row_look() -> Look {
    Look::new()
        .flex()
        .min_h_10()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const APPROVAL_KEY: &str = "approval";

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusWord {
    Working,
    Waiting,
    Control,
    Paused,
    Done,
    Stopped,
}

impl StatusWord {
    fn text(self) -> &'static str {
        match self {
            Self::Working => "Working",
            Self::Waiting => "Waiting on you",
            Self::Control => "You have control",
            Self::Paused => "Paused",
            Self::Done => "Done",
            Self::Stopped => "Stopped",
        }
    }

    fn variant(self) -> BadgeVariant {
        match self {
            Self::Working => BadgeVariant::Default,
            Self::Waiting => BadgeVariant::Warning,
            Self::Control => BadgeVariant::Info,
            Self::Paused => BadgeVariant::Secondary,
            Self::Done => BadgeVariant::Success,
            Self::Stopped => BadgeVariant::Destructive,
        }
    }
}

fn status_word_of(state: &ComputerState) -> StatusWord {
    if state.status == SessionStatus::Stopped {
        return StatusWord::Stopped;
    }
    if state.status == SessionStatus::Done {
        return StatusWord::Done;
    }
    if state.approval == ApprovalStatus::Pending {
        return StatusWord::Waiting;
    }
    if state.control == Actor::Person {
        return StatusWord::Control;
    }
    if state.is_paused {
        return StatusWord::Paused;
    }
    StatusWord::Working
}

fn pause_label_of(is_paused: bool) -> &'static str {
    if is_paused {
        return "Resume";
    }
    "Pause"
}

fn control_label_of(control: Actor) -> &'static str {
    if control == Actor::Person {
        return "Hand back";
    }
    "Take over"
}

fn control_variant_of(control: Actor) -> ButtonVariant {
    if control == Actor::Person {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94);
    }
    Look::new()
}

fn allow_tint_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().bg(theme().primary.opacity(0.85));
    }
    Look::new()
}

fn row_tone_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().bg(theme().primary.opacity(0.1));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn amount_of(state: &ComputerState) -> String {
    let live = live_frame_of(state);
    let total = total_of(live.period, live.has_addon);
    format_price(total)
}

fn approval_items_of(state: &ComputerState) -> Vec<String> {
    let is_pending = state.approval == ApprovalStatus::Pending;
    if !is_pending {
        return Vec::new();
    }
    vec![amount_of(state)]
}

fn timespan_of(state: &ComputerState) -> Timespan {
    Timespan {
        started_at: state.started_at,
        ended_at: state.ended_at,
    }
}

struct OperatorTile {
    key: Key,
}

component!(OperatorTile);

impl OperatorTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OperatorTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(OPERATOR.series);

        MeshTile::new()
            .look(Look::new().size_6().rounded(theme().radius_md))
            .seed(OPERATOR.name)
            .color(color)
    }
}

struct ActorMark {
    key: Key,
    actor: Actor,
}

component!(ActorMark);

impl ActorMark {
    #[track_caller]
    pub fn new(actor: Actor) -> Self {
        Self {
            key: Key::here(),
            actor,
        }
    }
}

impl RenderOnce for ActorMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { actor, .. } = self;

        if actor == Actor::Agent {
            return OperatorTile::new().into_any_element();
        }
        Avatar::new()
            .look(Look::new().size_6())
            .seed(PERSON_NAME)
            .into_any_element()
    }
}

struct LogRow {
    key: Key,
    frame: Frame,
    presence: PresenceRow,
    is_shown: bool,
    on_view: EventHandler<usize>,
}

component!(LogRow);

impl LogRow {
    #[track_caller]
    pub fn new(frame: Frame, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            frame,
            presence,
            is_shown: false,
            on_view: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn on_view(mut self, on_view: impl Fn(usize) + 'static) -> Self {
        self.on_view = Callback::new(on_view);
        self
    }
}

impl RenderOnce for LogRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            frame,
            presence,
            is_shown,
            on_view,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let id = frame.id;
        let number = id + 1;
        let looks = cn([log_row_look(), row_tone_of(is_shown)]);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                html::button()
                    .look(looks)
                    .when(is_shown, |parent| parent.aria_current(true))
                    .on_click(move |_| on_view.call(id))
                    .child(ActorMark::new(frame.actor))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().line_height(relative(1.375)))
                            .child(frame.text),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_4()
                                    .flex_shrink_0()
                                    .text_right()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(number.to_string()),
                    ),
            )
            .carried(presence)
    }
}

struct ActionLog {
    key: Key,
    frames: Vec<Frame>,
    shown_id: usize,
    on_view: EventHandler<usize>,
}

component!(ActionLog);

impl ActionLog {
    #[track_caller]
    pub fn new(frames: Vec<Frame>) -> Self {
        Self {
            key: Key::here(),
            frames,
            shown_id: 0,
            on_view: Callback::new(|_| {}),
        }
    }

    pub fn shown_id(mut self, shown_id: usize) -> Self {
        self.shown_id = shown_id;
        self
    }

    pub fn on_view(mut self, on_view: impl Fn(usize) + 'static) -> Self {
        self.on_view = Callback::new(on_view);
        self
    }
}

impl RenderOnce for ActionLog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            frames,
            shown_id,
            on_view,
            ..
        } = self;

        let list = use_presence_list(
            window,
            cx,
            &frames,
            |frame: &Frame| frame.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Actions")
            .children(rows.into_iter().map(|row| {
                LogRow::new(row.item, row.presence)
                    .key(row.key)
                    .is_shown(row.item.id == shown_id)
                    .on_view({
                        let on_view = on_view.clone();
                        move |event| on_view.call(event)
                    })
            }))
    }
}

struct ApprovalCard {
    key: Key,
    amount: String,
    presence: PresenceRow,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
}

component!(ApprovalCard);

impl ApprovalCard {
    #[track_caller]
    pub fn new(presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            amount: String::new(),
            presence,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn amount(mut self, amount: impl Into<String>) -> Self {
        self.amount = amount.into();
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for ApprovalCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            amount,
            presence,
            pressed,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_allow_pressed = pressed == Some("allow");
        let allow_look = cn([
            pressed_of(is_allow_pressed),
            allow_tint_of(is_allow_pressed),
        ]);

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().warning.opacity(0.1))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2p5())
                            .child(
                                BrandTile::new()
                                    .brand(BrandSlug::Visa)
                                    .size(BrandTileSize::Lg)
                                    .title("Visa"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(format!("Pay {amount}")),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().warning_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Card ending 4242, cannot be undone"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_end().gap_2())
                            .child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let on_decide = on_decide.clone();
                                        move |_| on_decide.call(Decision::Denied)
                                    })
                                    .child("Deny"),
                            )
                            .child(
                                Button::new()
                                    .look(allow_look)
                                    .r#type("button")
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| on_decide.call(Decision::Approved))
                                    .child("Allow the payment"),
                            ),
                    ),
            )
            .carried(presence)
    }
}

/// The look of a native range field: its handle stays inside the two ends of the line.
struct FrameSlider {
    key: Key,
    last_index: usize,
    shown: usize,
    on_scrub: EventHandler<usize>,
}

component!(FrameSlider);

impl FrameSlider {
    #[track_caller]
    pub fn new(on_scrub: EventHandler<usize>) -> Self {
        Self {
            key: Key::here(),
            last_index: 0,
            shown: 0,
            on_scrub,
        }
    }

    pub fn last_index(mut self, last_index: usize) -> Self {
        self.last_index = last_index;
        self
    }

    pub fn shown(mut self, shown: usize) -> Self {
        self.shown = shown;
        self
    }
}

impl RenderOnce for FrameSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            last_index,
            shown,
            on_scrub,
            ..
        } = self;

        let has_one_frame = last_index == 0;
        let largest = last_index.max(1);
        let scrub = move |values: Vec<f64>| {
            let value = values.first().copied().unwrap_or_default();
            on_scrub.call(value.round() as usize);
        };
        let line_look = Look::new()
            .absolute()
            .top_1()
            .left(px(-8.0))
            .h_2()
            .rounded_full();
        let rest_look = Look::new()
            .right(px(-8.0))
            .bg(theme().foreground.opacity(0.06))
            .ring(theme().hairline, theme().foreground.opacity(0.2));
        let start_look = Look::new().w_4().bg(theme().primary);
        Slider::new()
            .look(Look::new().flex().h_4().min_w_0().flex_1().cursor_pointer())
            .value(vec![shown as f64])
            .max(largest as f64)
            .disabled(has_one_frame)
            .on_value_change(scrub)
            .child(
                SliderControl::new()
                    .look(
                        Look::new()
                            .relative()
                            .mx_2()
                            .flex()
                            .h_4()
                            .flex_1()
                            .items_center(),
                    )
                    .child(div().look(cn([line_look.clone(), rest_look])))
                    .child(div().look(cn([line_look, start_look])))
                    .child(
                        SliderTrack::new()
                            .look(Look::new().h_2().w_full())
                            .child(SliderIndicator::new().look(Look::new().bg(theme().primary))),
                    )
                    .child(
                        SliderThumb::new()
                            .look(
                                Look::new()
                                    .size_4()
                                    .rounded_full()
                                    .bg(theme().primary)
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.3))
                                    }),
                            )
                            .aria_label("Frame"),
                    ),
            )
    }
}

pub struct AgentReview04 {
    key: Key,
}

component!(AgentReview04);
ndekoui_gpui::default_new!(AgentReview04);

#[allow(dead_code)]
impl AgentReview04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentReview04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
            .hold_while(is_agent_held);
        let session = use_session(window, cx, config);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let live = live_frame_of(&state);
        let shown = shown_frame_of(&state);
        let frame_count = state.frames.len();
        let last_index = frame_count.saturating_sub(1);
        let shown_number = shown.id + 1;
        let is_following = state.viewed.is_none();
        let is_running = state.status == SessionStatus::Running;
        let has_control = state.control == Actor::Person;
        let is_live_view = is_following && is_running;
        let can_act = has_control && is_live_view;
        let is_agent_waiting = has_control || state.is_paused;
        let can_pause = is_running && !has_control;
        let status_word = status_word_of(&state);
        let status_text = status_word.text();
        let is_over = session.is_finished() || !is_running;
        let can_replay = is_over && !is_autoplaying;
        let announcement = format!("{status_text}. {}", live.text);
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let clock = timespan_of(&state);
        let paused_key = state.is_paused.to_string();
        let control_label = control_label_of(state.control);
        let is_takeover_pressed = pressed == Some("takeover");
        let control_look = pressed_of(is_takeover_pressed);
        let approvals = approval_items_of(&state);
        let approval_list = use_presence_list(
            window,
            cx,
            &approvals,
            |_: &String| APPROVAL_KEY,
            PresenceMode::Sync,
        );
        let approval_rows = approval_list.rows();
        let toggle_addon =
            use_callback(window, cx, move |_: ()| session.act(ComputerAction::Addon));
        let change_period = use_callback(window, cx, move |period: u8| {
            session.act(ComputerAction::Period(period));
        });
        let form = FormHandlers {
            can_act,
            is_addon_pressed: pressed == Some("addon"),
            on_toggle_addon: toggle_addon,
            on_period_change: change_period,
        };
        let toggle_control = {
            let has_control = has_control.clone();
            move |_: ClickEvent| {
                if has_control {
                    session.act(ComputerAction::HandedBack);
                    return;
                }
                session.act(ComputerAction::TookOver);
            }
        };
        let scrub = Callback::new(move |index: usize| {
            session.act(ComputerAction::Viewed(Some(index)));
        });

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full()
                            .p_3()
                            .at_container(px(768.0), |look| look.p_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(64.0))
                                    .flex_col()
                                    .gap_4(),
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
                                    .child(OperatorTile::new())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_40()
                                                    .flex_1()
                                                    .flex_col()
                                                    .line_height(relative(1.25)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(TASK),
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
                                                        format!("{}, in a browser it controls", OPERATOR.name),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(status_word.variant())
                                            .child(
                                                Swap::new()
                                                    .swap_key(status_text)
                                                    .content(move || status_text),
                                            ),
                                    )
                                    .child(
                                        LiveDuration::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w_12()
                                                    .text_right()
                                                    .text_size(px(13.0)),
                                            )
                                            .item(clock)
                                            .is_running(is_running),
                                    )
                                    .when(
                                        is_running,
                                        |parent| {
                                            parent
                                                .child(
                                                    Button::new()
                                                        .r#type("button")
                                                        .variant(ButtonVariant::Destructive)
                                                        .size(ButtonSize::Sm)
                                                        .on_click(move |_| session.act(ComputerAction::Stopped))
                                                        .child(StopIcon::new())
                                                        .child("Stop"),
                                                )
                                        },
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(move |_| session.restart())
                                            .label("Replay the session"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .at_container(
                                                px(768.0),
                                                |look| look.flex_row().items_start(),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_3(),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Browser")
                                            .child(
                                                BrowserFrame::new(shown, form)
                                                    .is_agent_waiting(is_agent_waiting),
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
                                                        html::label()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .min_w_48()
                                                                    .flex_1()
                                                                    .items_center()
                                                                    .gap_3()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .w_24()
                                                                            .flex_shrink_0()
                                                                            .tabular(),
                                                                    )
                                                                    .child(format!("Frame {shown_number} of {frame_count}")),
                                                            )
                                                            .child(
                                                                FrameSlider::new(scrub)
                                                                    .last_index(last_index)
                                                                    .shown(shown.id),
                                                            ),
                                                    )
                                                    .when(
                                                        !is_following,
                                                        |parent| {
                                                            parent
                                                                .child(
                                                                    Button::new()
                                                                        .look(Look::new().text_color(theme().primary_ink))
                                                                        .r#type("button")
                                                                        .variant(ButtonVariant::Ghost)
                                                                        .size(ButtonSize::Sm)
                                                                        .on_click(move |_| session.act(ComputerAction::Viewed(None)))
                                                                        .child("Back to live"),
                                                                )
                                                        },
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .r#type("button")
                                                            .variant(ButtonVariant::Outline)
                                                            .size(ButtonSize::Sm)
                                                            .disabled(!can_pause)
                                                            .on_click(move |_| session.act(ComputerAction::Paused))
                                                            .child(
                                                                Swap::new()
                                                                    .swap_key(paused_key)
                                                                    .content({
                                                                        let state = state.clone();
                                                                        move || {
                                                                            Roots::new()
                                                                                .when(
                                                                                    state.is_paused,
                                                                                    |parent| parent.child(PlayIcon::new()),
                                                                                )
                                                                                .when(
                                                                                    !state.is_paused,
                                                                                    |parent| parent.child(PauseIcon::new()),
                                                                                )
                                                                        }
                                                                    }),
                                                            )
                                                            .child(pause_label_of(state.is_paused)),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .look(control_look)
                                                            .r#type("button")
                                                            .variant(control_variant_of(state.control))
                                                            .size(ButtonSize::Sm)
                                                            .disabled(!is_running)
                                                            .on_click(toggle_control)
                                                            .child(
                                                                Swap::new()
                                                                    .swap_key(control_label)
                                                                    .content(move || control_label),
                                                            ),
                                                    ),
                                            )
                                            .when(
                                                has_control,
                                                |parent| {
                                                    parent
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .bg(theme().info.opacity(0.1))
                                                                        .text_color(theme().info_foreground)
                                                                        .rounded(theme().radius_lg)
                                                                        .px_3()
                                                                        .py_2()
                                                                        .text_size(px(13.0))
                                                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                                                        .starting(|look| look.opacity(0.0)),
                                                                )
                                                                .child(
                                                                    format!(
                                                                        "You have the controls: change the form in the browser above. {} waits until you hand back.",
                                                                        OPERATOR.name
                                                                    ),
                                                                ),
                                                        )
                                                },
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().card)
                                                    .ring(theme().hairline, theme().border)
                                                    .flex()
                                                    .flex_col()
                                                    .gap_2()
                                                    .rounded(theme().radius_xl)
                                                    .p_2()
                                                    .shadow_css(
                                                        &[
                                                            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                                                .blur_radius(px(2.0)),
                                                        ],
                                                    )
                                                    .at_container(px(768.0), |look| look.w_80().flex_shrink_0())
                                                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                            )
                                            .role(Role::Region)
                                            .aria_label("Session log")
                                            .children(
                                                approval_rows
                                                    .into_iter()
                                                    .map(|row| {
                                                        ApprovalCard::new(row.presence)
                                                            .key(row.key)
                                                            .amount(row.item.clone())
                                                            .when_some(
                                                                pressed,
                                                                |parent, pressed| parent.pressed(pressed),
                                                            )
                                                            .on_decide(move |decision: Decision| {
                                                                    session.act(ComputerAction::Decided(decision))
                                                                })
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .px_2()
                                                            .pt_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Actions, synced to the frames"),
                                            )
                                            .child(
                                                ActionLog::new(state.frames.clone())
                                                    .shown_id(shown.id)
                                                    .on_view(move |index: usize| {
                                                            session.act(ComputerAction::Viewed(Some(index)))
                                                        }),
                                            ),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message))
                    .child(session.probe()),
            )
    }
}
