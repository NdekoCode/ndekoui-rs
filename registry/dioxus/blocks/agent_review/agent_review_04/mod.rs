pub mod browser;
pub mod data;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, StopIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

const LOG_ROW: &str = "focus-visible:ring-ring/25 flex min-h-10 w-full cursor-pointer items-center gap-2.5 rounded-lg px-2 py-1.5 text-start text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

/// The key of the approval card among the session log's layers.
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

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94]";
    }
    ""
}

fn allow_tint_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "bg-primary/85";
    }
    ""
}

fn row_tone_of(is_shown: bool) -> &'static str {
    if is_shown {
        return "bg-primary/10";
    }
    "hover:bg-foreground/[0.04]"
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

/// The agent's tile, in its series colour.
#[component]
fn OperatorTile() -> Element {
    let color = series_color_of(OPERATOR.series);

    rsx! {
        MeshTile { seed: OPERATOR.name, color, class: "size-6 rounded-md" }
    }
}

/// Who made a move: the agent's tile or the person's avatar.
#[component]
fn ActorMark(actor: Actor) -> Element {
    if actor == Actor::Agent {
        return rsx! {
            OperatorTile {}
        };
    }
    rsx! {
        Avatar { class: "size-6", seed: PERSON_NAME }
    }
}

/// A move in the log: pressing it shows its frame in the browser.
#[component]
fn LogRow(
    frame: Frame,
    presence: PresenceRow,
    is_shown: bool,
    on_view: EventHandler<usize>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let id = frame.id;
    let number = id + 1;
    let classes = cn(&[LOG_ROW, row_tone_of(is_shown)]);

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "aria-current": "{is_shown}",
                onclick: move |_| on_view.call(id),
                class: classes,
                ActorMark { actor: frame.actor }
                span { class: "min-w-0 flex-1 leading-snug", {frame.text} }
                span { class: "text-muted-foreground w-4 shrink-0 text-end text-xs tabular-nums",
                    "{number}"
                }
            }
        }
    }
}

/// Every move so far, the agent's and the person's, one per frame.
#[component]
fn ActionLog(frames: Vec<Frame>, shown_id: usize, on_view: EventHandler<usize>) -> Element {
    let list = use_presence_list(&frames, |frame: &Frame| frame.id, PresenceMode::Sync);
    let rows = list.rows();

    rsx! {
        ol { "aria-label": "Actions", class: "flex flex-col",
            for row in rows {
                LogRow {
                    key: "{row.key}",
                    frame: row.item,
                    presence: row.presence,
                    is_shown: row.item.id == shown_id,
                    on_view,
                }
            }
        }
    }
}

/// The card that asks before the agent pays, folding in and out as a row
/// of the list does.
#[component]
fn ApprovalCard(
    amount: String,
    presence: PresenceRow,
    pressed: Option<&'static str>,
    on_decide: EventHandler<Decision>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let is_allow_pressed = pressed == Some("allow");
    let allow_class = cn(&[
        pressed_of(is_allow_pressed),
        allow_tint_of(is_allow_pressed),
    ]);

    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "bg-warning/10 flex flex-col gap-3 rounded-lg p-3",
                div { class: "flex items-center gap-2.5",
                    BrandTile {
                        brand: BrandSlug::Visa,
                        size: BrandTileSize::Lg,
                        title: "Visa",
                    }
                    div { class: "flex min-w-0 flex-col leading-tight",
                        h2 { class: "text-sm font-medium", "Pay {amount}" }
                        span { class: "text-warning-foreground text-xs",
                            "Card ending 4242, cannot be undone"
                        }
                    }
                }
                div { class: "flex items-center justify-end gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_decide.call(Decision::Denied),
                        "Deny"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_decide.call(Decision::Approved),
                        class: allow_class,
                        "Allow the payment"
                    }
                }
            }
        }
    }
}

/// An agent renews a domain in a browser it controls: its pointer glides
/// from control to control, the person can take over or pause, a payment
/// waits for their yes, and every move is a frame the scrubber can go back
/// to.
#[component]
pub fn AgentReview04() -> Element {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
        .hold_while(is_agent_held);
    let session = use_session(config);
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
    let control_class = pressed_of(is_takeover_pressed);
    let approvals = approval_items_of(&state);
    let approval_list =
        use_presence_list(&approvals, |_: &String| APPROVAL_KEY, PresenceMode::Sync);
    let approval_rows = approval_list.rows();
    let toggle_addon = use_callback(move |_: ()| session.act(ComputerAction::Addon));
    let change_period = use_callback(move |period: u8| {
        session.act(ComputerAction::Period(period));
    });
    let form = FormHandlers {
        can_act,
        is_addon_pressed: pressed == Some("addon"),
        on_toggle_addon: toggle_addon,
        on_period_change: change_period,
    };
    let toggle_control = move |_: MouseEvent| {
        if has_control {
            session.act(ComputerAction::HandedBack);
            return;
        }
        session.act(ComputerAction::TookOver);
    };
    let scrub = move |event: FormEvent| {
        let value = event.value();
        let index = value.parse::<usize>();
        let index = index.unwrap_or_default();
        session.act(ComputerAction::Viewed(Some(index)));
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6",
                div { class: "mx-auto flex max-w-5xl flex-col gap-4",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        OperatorTile {}
                        div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                            h1 { class: "text-sm font-medium", {TASK} }
                            span { class: "text-muted-foreground text-xs",
                                "{OPERATOR.name}, in a browser it controls"
                            }
                        }
                        Badge { variant: status_word.variant(),
                            Swap { swap_key: status_text, "{status_text}" }
                        }
                        LiveDuration {
                            item: clock,
                            is_running,
                            class: "text-muted-foreground w-12 text-end text-[13px]",
                        }
                        if is_running {
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Destructive,
                                size: ButtonSize::Sm,
                                onclick: move |_| session.act(ComputerAction::Stopped),
                                StopIcon {}
                                "Stop"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the session",
                        }
                    }

                    div { class: "flex flex-col gap-4 @3xl:flex-row @3xl:items-start",
                        section {
                            "aria-label": "Browser",
                            class: "flex min-w-0 flex-1 flex-col gap-3",
                            BrowserFrame {
                                mark: session.mark(),
                                frame: shown,
                                is_agent_waiting,
                                form,
                            }
                            div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                                label { class: "flex min-w-48 flex-1 items-center gap-3 text-xs",
                                    span { class: "text-muted-foreground w-24 shrink-0 tabular-nums",
                                        "Frame {shown_number} of {frame_count}"
                                    }
                                    input {
                                        r#type: "range",
                                        min: "0",
                                        max: "{last_index}",
                                        step: "1",
                                        value: "{shown.id}",
                                        "aria-label": "Frame",
                                        oninput: scrub,
                                        class: "accent-primary h-4 min-w-0 flex-1 cursor-pointer",
                                    }
                                }
                                if !is_following {
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| session.act(ComputerAction::Viewed(None)),
                                        class: "text-primary-ink",
                                        "Back to live"
                                    }
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    disabled: !can_pause,
                                    onclick: move |_| session.act(ComputerAction::Paused),
                                    Swap { swap_key: paused_key,
                                        if state.is_paused {
                                            PlayIcon {}
                                        }
                                        if !state.is_paused {
                                            PauseIcon {}
                                        }
                                    }
                                    {pause_label_of(state.is_paused)}
                                }
                                Button {
                                    r#type: "button",
                                    variant: control_variant_of(state.control),
                                    size: ButtonSize::Sm,
                                    disabled: !is_running,
                                    onclick: toggle_control,
                                    class: control_class,
                                    Swap { swap_key: control_label, "{control_label}" }
                                }
                            }
                            if has_control {
                                p { class: "bg-info/10 text-info-foreground rounded-lg px-3 py-2 text-[13px] transition-opacity duration-300 starting:opacity-0",
                                    "You have the controls: change the form in the browser above. "
                                    "{OPERATOR.name} waits until you hand back."
                                }
                            }
                        }

                        section {
                            "aria-label": "Session log",
                            class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-80 @3xl:shrink-0",
                            for row in approval_rows {
                                ApprovalCard {
                                    key: "{row.key}",
                                    amount: row.item,
                                    presence: row.presence,
                                    pressed,
                                    on_decide: move |decision: Decision| session.act(ComputerAction::Decided(decision)),
                                }
                            }
                            h2 { class: "text-muted-foreground px-2 pt-1 text-xs",
                                "Actions, synced to the frames"
                            }
                            ActionLog {
                                frames: state.frames.clone(),
                                shown_id: shown.id,
                                on_view: move |index: usize| session.act(ComputerAction::Viewed(Some(index))),
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
