use leptos::prelude::*;
use ndekoui_leptos::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{WAITING, Waiting, WaitingId};

fn tone_of(is_done: bool) -> &'static str {
    if is_done {
        return "opacity-60";
    }
    ""
}

fn waiting_variant_of(waiting: usize) -> BadgeVariant {
    if waiting == 0 {
        return BadgeVariant::Secondary;
    }
    BadgeVariant::Warning
}

fn state_key_of(is_done: bool) -> &'static str {
    if is_done {
        return "done";
    }
    "open"
}

fn arrived_rows_of(arrived: usize) -> Vec<Waiting> {
    let shown = arrived.min(WAITING.len());
    WAITING[..shown].to_vec()
}

fn is_listed_in(arrived: usize, id: WaitingId) -> bool {
    let rows = arrived_rows_of(arrived);
    rows.iter().any(|row| row.id == id)
}

/// A row that is leaving keeps what it showed last, as React's leaving
/// element keeps its last props.
fn kept_done_of(found: bool, is_listed: bool, previous: Option<&bool>) -> bool {
    if is_listed {
        return found;
    }
    let Some(kept) = previous else {
        return found;
    };
    *kept
}

/// One agent waiting for the person: who, for how long and what it asks,
/// with the action that answers it, swapped for a drawn check once done.
#[component]
fn WaitingRow(
    waiting: Waiting,
    presence: PresenceRow,
    arrived: Signal<usize>,
    resolved: Signal<Vec<WaitingId>>,
    pressed: Signal<Option<&'static str>>,
    on_act: Callback<WaitingId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let id = waiting.id;
    let press = id.press();
    let is_done = Memo::new(move |previous: Option<&bool>| {
        let found = resolved.with(|all| all.contains(&id));
        let is_listed = is_listed_in(arrived.get(), id);
        kept_done_of(found, is_listed, previous)
    });
    let text_class = move || {
        let tone = tone_of(is_done.get());
        cn(&[
            "flex min-w-0 flex-1 flex-col gap-0.5 transition-opacity duration-200",
            tone,
        ])
    };
    let state_key = Signal::derive(move || state_key_of(is_done.get()).to_string());
    let button_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press);
        pressed_quiet_of(is_pressed).to_string()
    });
    let act = move |_| on_act.run(id);
    let is_open = move || !is_done.get();
    let is_closed = move || is_done.get();

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-3 gap-y-2 px-1 py-2.5 @md:grid-cols-[auto_minmax(0,1fr)_auto]">
                <MeshTile
                    seed=waiting.agent
                    color=series_color_of(waiting.series)
                    size=MeshTileSize::Lg
                />
                <div class=text_class>
                    <p class="flex items-baseline gap-2 text-[13px] font-medium">
                        {waiting.agent}
                        <span class="text-muted-foreground text-xs font-normal tabular-nums">
                            {waiting.waited}
                        </span>
                    </p>
                    <p class="text-muted-foreground text-xs text-pretty">{waiting.ask}</p>
                </div>
                <Swap
                    swap_key=state_key
                    class="col-start-2 justify-self-start @md:col-start-auto @md:justify-self-end"
                >
                    <Show when=is_open>
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            variant=ButtonVariant::Outline
                            on_click=act
                            class=button_class
                        >
                            {waiting.action}
                        </Button>
                    </Show>
                    <Show when=is_closed>
                        <span class="text-success-foreground flex items-center gap-1.5 text-xs font-medium">
                            <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                            {waiting.done}
                        </span>
                    </Show>
                </Swap>
            </div>
        </li>
    }
}

/// The agents that stopped to ask for the person, in the order they
/// arrived, with how many still wait.
#[component]
pub fn NeedsYou(
    #[prop(into)] arrived: Signal<usize>,
    #[prop(into)] resolved: Signal<Vec<WaitingId>>,
    #[prop(into)] waiting: Signal<usize>,
    pressed: Signal<Option<&'static str>>,
    on_act: Callback<WaitingId>,
) -> impl IntoView {
    let rows = Signal::derive(move || arrived_rows_of(arrived.get()));
    let list = use_presence_list(rows, |row: &Waiting| row.id.key(), PresenceMode::Sync);
    let variant = Signal::derive(move || waiting_variant_of(waiting.get()));
    let count = Signal::derive(move || waiting.get() as f64);
    let is_nobody_waiting = move || waiting.get() == 0;

    view! {
        <section
            aria-label="Agents that need you"
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-2 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @2xl:p-5"
        >
            <header class="flex items-center justify-between gap-3">
                <h2 class="text-sm font-medium">"Needs you"</h2>
                <Badge variant=variant>
                    <MotionNumber value=count />
                    "waiting"
                </Badge>
            </header>
            <ul class="flex flex-col">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <WaitingRow
                        waiting=row.item
                        presence=row.presence
                        arrived=arrived
                        resolved=resolved
                        pressed=pressed
                        on_act=on_act
                    />
                </For>
            </ul>
            <Show when=is_nobody_waiting>
                <p class="text-muted-foreground py-6 text-center text-[13px]">
                    "Nothing is waiting on you"
                </p>
            </Show>
        </section>
    }
}
