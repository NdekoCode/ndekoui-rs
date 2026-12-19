pub mod browser;
pub mod data;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon, StopIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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

fn is_running_of(state: &ComputerState) -> bool {
    state.status == SessionStatus::Running
}

fn has_control_of(state: &ComputerState) -> bool {
    state.control == Actor::Person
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

fn latest_of<K: PartialEq, T>(rows: Vec<PresenceItem<K, T>>, key: K, fallback: T) -> T {
    let row = rows.into_iter().find(|row| row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// The agent's tile, in its series colour.
#[component]
fn OperatorTile() -> impl IntoView {
    let color = series_color_of(OPERATOR.series);

    view! { <MeshTile seed=OPERATOR.name color=color class="size-6 rounded-md" /> }
}

fn actor_mark_of(actor: Actor) -> AnyView {
    if actor == Actor::Agent {
        return view! { <OperatorTile /> }.into_any();
    }
    view! { <Avatar class="size-6" seed=PERSON_NAME /> }.into_any()
}

/// A move in the log: pressing it shows its frame in the browser.
#[component]
fn LogRow(
    frame: Signal<Frame>,
    presence: PresenceRow,
    shown_id: Signal<usize>,
    on_view: Callback<usize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let id = move || frame.with(|frame| frame.id);
    let is_shown = move || shown_id.get() == id();
    let current = move || is_shown().to_string();
    let classes = move || cn(&[LOG_ROW, row_tone_of(is_shown())]);
    let mark = move || {
        let actor = frame.with(|frame| frame.actor);
        actor_mark_of(actor)
    };
    let text = move || frame.with(|frame| frame.text);
    let number = move || id() + 1;

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <button
                type="button"
                aria-current=current
                on:click=move |_| on_view.run(id())
                class=classes
            >
                {mark}
                <span class="min-w-0 flex-1 leading-snug">{text}</span>
                <span class="text-muted-foreground w-4 shrink-0 text-end text-xs tabular-nums">
                    {number}
                </span>
            </button>
        </li>
    }
}

/// Every move so far, the agent's and the person's, one per frame.
#[component]
fn ActionLog(
    frames: Signal<Vec<Frame>>,
    shown_id: Signal<usize>,
    on_view: Callback<usize>,
) -> impl IntoView {
    let list = use_presence_list(frames, |frame: &Frame| frame.id, PresenceMode::Sync);
    let row = move |row: PresenceItem<usize, Frame>| {
        let key = row.key;
        let first = row.item;
        let frame = Signal::derive(move || latest_of(list.rows(), key, first));
        view! { <LogRow frame=frame presence=row.presence shown_id=shown_id on_view=on_view /> }
    };

    view! {
        <ol aria-label="Actions" class="flex flex-col">
            <For each=move || list.rows() key=|row| row.key children=row />
        </ol>
    }
}

/// The card that asks before the agent pays, folding in and out as a row
/// of the list does.
#[component]
fn ApprovalCard(
    amount: Signal<String>,
    presence: PresenceRow,
    pressed: Signal<Option<&'static str>>,
    on_decide: Callback<Decision>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let title = move || format!("Pay {}", amount.get());
    let allow_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("allow");
        cn(&[pressed_of(is_pressed), allow_tint_of(is_pressed)])
    });

    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="bg-warning/10 flex flex-col gap-3 rounded-lg p-3">
                <div class="flex items-center gap-2.5">
                    <BrandTile brand=BrandSlug::Visa size=BrandTileSize::Lg title="Visa" />
                    <div class="flex min-w-0 flex-col leading-tight">
                        <h2 class="text-sm font-medium">{title}</h2>
                        <span class="text-warning-foreground text-xs">
                            "Card ending 4242, cannot be undone"
                        </span>
                    </div>
                </div>
                <div class="flex items-center justify-end gap-2">
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_| on_decide.run(Decision::Denied)
                    >
                        "Deny"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=move |_| on_decide.run(Decision::Approved)
                        class=allow_class
                    >
                        "Allow the payment"
                    </Button>
                </div>
            </div>
        </div>
    }
}

/// An agent renews a domain in a browser it controls: its pointer glides
/// from control to control, the person can take over or pause, a payment
/// waits for their yes, and every move is a frame the scrubber can go back
/// to.
#[component]
pub fn AgentReview04() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS)
        .hold_while(is_agent_held);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let shown = Memo::new(move |_| state.with(shown_frame_of));
    let shown_frame = Signal::derive(move || shown.get());
    let shown_id = Signal::derive(move || shown.with(|frame| frame.id));
    let frames = Signal::derive(move || state.with(|state| state.frames.clone()));
    let frame_count = move || state.with(|state| state.frames.len());
    let last_index = move || {
        let count = frame_count();
        let last = count.saturating_sub(1);
        last.to_string()
    };
    let is_following = move || state.with(|state| state.viewed.is_none());
    let is_running = Signal::derive(move || state.with(is_running_of));
    let has_control = Signal::derive(move || state.with(has_control_of));
    let is_paused = Signal::derive(move || state.with(|state| state.is_paused));
    let can_act = Signal::derive(move || {
        let is_live_view = is_following() && is_running.get();
        has_control.get() && is_live_view
    });
    let is_agent_waiting = Signal::derive(move || has_control.get() || is_paused.get());
    let cannot_pause = Signal::derive(move || {
        let can_pause = is_running.get() && !has_control.get();
        !can_pause
    });
    let is_stopped = Signal::derive(move || !is_running.get());
    let status_word = Memo::new(move |_| state.with(status_word_of));
    let status_text = Signal::derive(move || status_word.get().text().to_string());
    let status_variant = Signal::derive(move || status_word.get().variant());
    let can_replay = Signal::derive(move || {
        let is_over = is_finished.get() || !is_running.get();
        is_over && !is_autoplaying.get()
    });
    let message = Signal::derive(move || {
        let word = status_word.get().text();
        let live_text = state.with(|state| live_frame_of(state).text);
        let announcement = format!("{word}. {live_text}");
        let message = spoken_unless(is_autoplaying.get(), &announcement);
        message.to_string()
    });
    let clock = Signal::derive(move || state.with(timespan_of));
    let control = Signal::derive(move || state.with(|state| state.control));
    let control_variant = Signal::derive(move || control_variant_of(control.get()));
    let control_key = Signal::derive(move || control_label_of(control.get()).to_string());
    let control_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("takeover");
        pressed_of(is_pressed).to_string()
    });
    let paused_key = Signal::derive(move || is_paused.get().to_string());
    let frame_label = move || {
        let number = shown_id.get() + 1;
        let count = frame_count();
        format!("Frame {number} of {count}")
    };
    let frame_value = move || shown_id.get().to_string();
    let approvals = Memo::new(move |_| state.with(approval_items_of));
    let approval_list = use_presence_list(approvals, |_: &String| APPROVAL_KEY, PresenceMode::Sync);
    let is_addon_pressed = Signal::derive(move || pressed.get() == Some("addon"));
    let toggle_addon = Callback::new(move |_: ()| act.run(ComputerAction::Addon));
    let change_period = Callback::new(move |period: u8| act.run(ComputerAction::Period(period)));
    let view_frame =
        Callback::new(move |index: usize| act.run(ComputerAction::Viewed(Some(index))));
    let decide =
        Callback::new(move |decision: Decision| act.run(ComputerAction::Decided(decision)));
    let toggle_control = move || {
        if has_control.get_untracked() {
            act.run(ComputerAction::HandedBack);
            return;
        }
        act.run(ComputerAction::TookOver);
    };
    let scrub = move |event: ev::Event| {
        let value = event_target_value(&event);
        let index = value.parse::<usize>();
        let index = index.unwrap_or_default();
        act.run(ComputerAction::Viewed(Some(index)));
    };
    let form = FormHandlers {
        can_act,
        is_addon_pressed,
        on_toggle_addon: toggle_addon,
        on_period_change: change_period,
    };
    let approval_row = move |row: PresenceItem<&'static str, String>| {
        let first = row.item;
        let amount = Signal::derive(move || {
            let rows = approval_list.rows();
            latest_of(rows, APPROVAL_KEY, first.clone())
        });
        view! {
            <ApprovalCard amount=amount presence=row.presence pressed=pressed on_decide=decide />
        }
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-6"
            >
                <div class="mx-auto flex max-w-5xl flex-col gap-4">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <OperatorTile />
                        <div class="flex min-w-40 flex-1 flex-col leading-tight">
                            <h1 class="text-sm font-medium">{TASK}</h1>
                            <span class="text-muted-foreground text-xs">
                                {OPERATOR.name}
                                ", in a browser it controls"
                            </span>
                        </div>
                        <Badge variant=status_variant>
                            <Swap swap_key=status_text>{move || status_text.get()}</Swap>
                        </Badge>
                        <LiveDuration
                            item=clock
                            is_running=is_running
                            class="text-muted-foreground w-12 text-end text-[13px]"
                        />
                        <Show when=move || is_running.get()>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Destructive
                                size=ButtonSize::Sm
                                on_click=move |_| act.run(ComputerAction::Stopped)
                            >
                                <StopIcon />
                                "Stop"
                            </Button>
                        </Show>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the session"
                        />
                    </header>

                    <div class="flex flex-col gap-4 @3xl:flex-row @3xl:items-start">
                        <section aria-label="Browser" class="flex min-w-0 flex-1 flex-col gap-3">
                            <BrowserFrame
                                frame=shown_frame
                                is_agent_waiting=is_agent_waiting
                                form=form
                            />
                            <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                                <label class="flex min-w-48 flex-1 items-center gap-3 text-xs">
                                    <span class="text-muted-foreground w-24 shrink-0 tabular-nums">
                                        {frame_label}
                                    </span>
                                    <input
                                        type="range"
                                        min="0"
                                        max=last_index
                                        step="1"
                                        value=frame_value
                                        prop:value=frame_value
                                        aria-label="Frame"
                                        on:input=scrub
                                        class="accent-primary h-4 min-w-0 flex-1 cursor-pointer"
                                    />
                                </label>
                                <Show when=move || !is_following()>
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Ghost
                                        size=ButtonSize::Sm
                                        on_click=move |_| act.run(ComputerAction::Viewed(None))
                                        class="text-primary-ink"
                                    >
                                        "Back to live"
                                    </Button>
                                </Show>
                                <Button
                                    r#type="button"
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    disabled=cannot_pause
                                    on_click=move |_| act.run(ComputerAction::Paused)
                                >
                                    <Swap swap_key=paused_key>
                                        <Show when=move || is_paused.get()>
                                            <PlayIcon />
                                        </Show>
                                        <Show when=move || !is_paused.get()>
                                            <PauseIcon />
                                        </Show>
                                    </Swap>
                                    {move || pause_label_of(is_paused.get())}
                                </Button>
                                <Button
                                    r#type="button"
                                    variant=control_variant
                                    size=ButtonSize::Sm
                                    disabled=is_stopped
                                    on_click=move |_| toggle_control()
                                    class=control_class
                                >
                                    <Swap swap_key=control_key>{move || control_key.get()}</Swap>
                                </Button>
                            </div>
                            <Show when=move || has_control.get()>
                                <p class="bg-info/10 text-info-foreground rounded-lg px-3 py-2 text-[13px] transition-opacity duration-300 starting:opacity-0">
                                    "You have the controls: change the form in the browser above. "
                                    {OPERATOR.name}
                                    " waits until you hand back."
                                </p>
                            </Show>
                        </section>

                        <section
                            aria-label="Session log"
                            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:w-80 @3xl:shrink-0"
                        >
                            <For
                                each=move || approval_list.rows()
                                key=|row| row.key
                                children=approval_row
                            />
                            <h2 class="text-muted-foreground px-2 pt-1 text-xs">
                                "Actions, synced to the frames"
                            </h2>
                            <ActionLog frames=frames shown_id=shown_id on_view=view_frame />
                        </section>
                    </div>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
