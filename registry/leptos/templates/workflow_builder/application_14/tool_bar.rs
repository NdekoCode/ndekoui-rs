use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{RedoIcon, UndoIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::session::{Notice, RunTotals};
use super::use_viewport::{Viewport, use_zoom_percent};
use super::viewport::ViewStore;

/// Under a dollar a cost keeps three decimals, as in the rest of the kit.
const COST_FORMAT: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const SECONDS_FORMAT: NumberFormatOptions = NumberFormatOptions {
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const DIVIDER: &str = "bg-border mx-0.5 h-4 w-(--hairline) shrink-0";

const NOTICE: &str =
    "surface-raised flex max-w-full items-center gap-1 rounded-lg py-1 ps-2.5 pe-1 text-[13px]";

const TOOLBAR: &str = "bg-card hairline-ring ring-border flex max-w-full flex-wrap items-center gap-y-0.5 rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NO_TOTALS: RunTotals = RunTotals {
    duration_ms: 0.0,
    cost_usd: 0.0,
};

/// A key that played Undo or Redo shows on its button, the way a press would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryEcho {
    Undo,
    Redo,
}

/// The only part of the tool bar that draws again while the canvas zooms.
#[component]
fn ZoomValue(store: ViewStore) -> impl IntoView {
    let percent = use_zoom_percent(store);
    view! {
        <span class="text-muted-foreground w-10 shrink-0 text-center text-xs tabular-nums">
            <span class="sr-only">"Zoom "</span>
            {move || percent.get()}
            "%"
        </span>
    }
}

fn has_figures_of(last_run: Option<RunTotals>, has_run_started: bool) -> bool {
    let has_last_run = last_run.is_some();
    has_last_run || has_run_started
}

/// The figures of the last run that ended. They stand at zero while the first run plays and roll
/// once, when a run ends: a figure never ticks while a run is on its way.
#[component]
fn RunFigures(
    #[prop(into)] last_run: Signal<Option<RunTotals>>,
    #[prop(into)] has_run_started: Signal<bool>,
) -> impl IntoView {
    let has_figures = move || has_figures_of(last_run.get(), has_run_started.get());
    let totals = move || last_run.get().unwrap_or(NO_TOTALS);
    let seconds = Signal::derive(move || totals().duration_ms / 1000.0);
    let cost = Signal::derive(move || totals().cost_usd);
    let no_run = || {
        view! { <span class="text-muted-foreground px-1.5 text-xs">"No run yet"</span> }
    };
    view! {
        <Show when=has_figures fallback=no_run>
            <span class="flex items-center gap-2 px-1.5 text-xs">
                <span class="sr-only">"Last run"</span>
                <MotionNumber value=seconds format=SECONDS_FORMAT suffix="s" />
                <MotionNumber value=cost format=COST_FORMAT />
                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
            </span>
        </Show>
    }
}

fn notices_of(notice: Option<Notice>) -> Vec<Notice> {
    let Some(notice) = notice else {
        return Vec::new();
    };
    vec![notice]
}

fn notice_key_of(notice: &Notice) -> u32 {
    notice.token
}

/// What just happened, keyed by its token: a newer line rises in while the older one leaves.
#[component]
fn NoticeLine(
    notice: Notice,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_undo_notice: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let undo = move |_: ev::MouseEvent| on_undo_notice.run(());
    let undo_button = notice.can_undo.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=undo
                class="text-primary-ink h-6"
            >
                "Undo"
            </Button>
        }
    });
    view! {
        <div class=NOTICE style=move || presence.style() node_ref=presence.node()>
            <span class="min-w-0 py-0.5 pe-1.5">{notice.text}</span>
            {undo_button}
        </div>
    }
}

fn history_class_of(echo: Option<HistoryEcho>, own: HistoryEcho) -> String {
    let is_echoed = echo == Some(own);
    cn(&["text-muted-foreground", pressed_quiet_of(is_echoed)])
}

/// Zoom, fit and history at the bottom of the canvas, then the figures of the last run. What just
/// happened shows in one line above it, with its way back: "Step removed, Undo".
#[component]
pub fn ToolBar(
    viewport: Viewport,
    #[prop(into)] can_undo: Signal<bool>,
    #[prop(into)] can_redo: Signal<bool>,
    #[prop(into)] echo: Signal<Option<HistoryEcho>>,
    #[prop(into)] notice: Signal<Option<Notice>>,
    #[prop(into)] last_run: Signal<Option<RunTotals>>,
    #[prop(into)] has_run_started: Signal<bool>,
    on_undo: Callback<()>,
    on_redo: Callback<()>,
    on_undo_notice: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let notice_presence = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let notices = Signal::derive(move || notices_of(notice.get()));
    let list = use_presence_list(notices, notice_key_of, PresenceMode::Sync);
    let cannot_undo = Signal::derive(move || !can_undo.get());
    let cannot_redo = Signal::derive(move || !can_redo.get());
    let undo_class = Signal::derive(move || history_class_of(echo.get(), HistoryEcho::Undo));
    let redo_class = Signal::derive(move || history_class_of(echo.get(), HistoryEcho::Redo));
    let zoom_out = move |_: ev::MouseEvent| viewport.zoom_by(-1);
    let zoom_in = move |_: ev::MouseEvent| viewport.zoom_by(1);
    let fit = move |_: ev::MouseEvent| viewport.fit();
    let undo = move |_: ev::MouseEvent| on_undo.run(());
    let redo = move |_: ev::MouseEvent| on_redo.run(());
    view! {
        <div
            data-solid="true"
            data-canvas-overlay="bottom"
            class="pointer-events-auto flex max-w-full min-w-0 flex-col items-start gap-1.5"
        >
            <For each=move || list.rows() key=|row| row.key let:row>
                <NoticeLine
                    notice=row.item
                    presence=row.presence
                    motion=notice_presence
                    on_undo_notice=on_undo_notice
                />
            </For>
            <div role="toolbar" aria-label="Canvas tools" class=TOOLBAR>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Zoom out"
                    on_click=zoom_out
                    class="text-muted-foreground"
                >
                    <ZoomOutIcon />
                </Button>
                <ZoomValue store=viewport.store />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Zoom in"
                    on_click=zoom_in
                    class="text-muted-foreground"
                >
                    <ZoomInIcon />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:aria-label="Fit the whole flow in view"
                    on_click=fit
                    class="text-muted-foreground"
                >
                    "Fit"
                </Button>
                <span aria-hidden="true" class=DIVIDER></span>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Undo"
                    disabled=cannot_undo
                    on_click=undo
                    class=undo_class
                >
                    <UndoIcon />
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Redo"
                    disabled=cannot_redo
                    on_click=redo
                    class=redo_class
                >
                    <RedoIcon />
                </Button>
                <span aria-hidden="true" class=DIVIDER></span>
                <RunFigures last_run=last_run has_run_started=has_run_started />
            </div>
        </div>
    }
}
