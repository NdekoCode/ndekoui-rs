use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{RedoIcon, UndoIcon, ZoomInIcon, ZoomOutIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_dioxus::use_prefers_reduced_motion;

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
fn ZoomValue(store: ViewStore) -> Element {
    let percent = use_zoom_percent(store);
    rsx! {
        span { class: "text-muted-foreground w-10 shrink-0 text-center text-xs tabular-nums",
            span { class: "sr-only", "Zoom " }
            "{percent}%"
        }
    }
}

fn has_figures_of(last_run: Option<RunTotals>, has_run_started: bool) -> bool {
    let has_last_run = last_run.is_some();
    has_last_run || has_run_started
}

/// The figures of the last run that ended. They stand at zero while the first run plays and roll
/// once, when a run ends: a figure never ticks while a run is on its way.
#[component]
fn RunFigures(#[props(!optional)] last_run: Option<RunTotals>, has_run_started: bool) -> Element {
    let has_figures = has_figures_of(last_run, has_run_started);
    if !has_figures {
        return rsx! {
            span { class: "text-muted-foreground px-1.5 text-xs", "No run yet" }
        };
    }
    let totals = last_run.unwrap_or(NO_TOTALS);
    let seconds = totals.duration_ms / 1000.0;
    rsx! {
        span { class: "flex items-center gap-2 px-1.5 text-xs",
            span { class: "sr-only", "Last run" }
            MotionNumber { value: seconds, format: SECONDS_FORMAT, suffix: "s" }
            MotionNumber { value: totals.cost_usd, format: COST_FORMAT }
            Badge { variant: BadgeVariant::Secondary, "Illustrative" }
        }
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
    motion: PresenceMotion,
    on_undo_notice: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            class: NOTICE,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "min-w-0 py-0.5 pe-1.5", "{notice.text}" }
            if notice.can_undo {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_undo_notice.call(()),
                    class: "text-primary-ink h-6",
                    "Undo"
                }
            }
        }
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
    can_undo: bool,
    can_redo: bool,
    #[props(!optional)] echo: Option<HistoryEcho>,
    #[props(!optional)] notice: Option<Notice>,
    #[props(!optional)] last_run: Option<RunTotals>,
    has_run_started: bool,
    on_undo: EventHandler<()>,
    on_redo: EventHandler<()>,
    on_undo_notice: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let notice_presence = rise_presence_of(should_reduce_motion());
    let notices = notices_of(notice);
    let list = use_presence_list(&notices, notice_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let undo_class = history_class_of(echo, HistoryEcho::Undo);
    let redo_class = history_class_of(echo, HistoryEcho::Redo);
    let store = viewport.store;
    rsx! {
        div {
            "data-solid": "true",
            "data-canvas-overlay": "bottom",
            class: "pointer-events-auto flex max-w-full min-w-0 flex-col items-start gap-1.5",
            for row in rows {
                NoticeLine {
                    key: "{row.key}",
                    notice: row.item,
                    presence: row.presence,
                    motion: notice_presence,
                    on_undo_notice,
                }
            }
            div {
                role: "toolbar",
                "aria-label": "Canvas tools",
                class: TOOLBAR,
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Zoom out",
                    onclick: move |_| viewport.zoom_by(-1),
                    class: "text-muted-foreground",
                    ZoomOutIcon {}
                }
                ZoomValue { store }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Zoom in",
                    onclick: move |_| viewport.zoom_by(1),
                    class: "text-muted-foreground",
                    ZoomInIcon {}
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_label: "Fit the whole flow in view",
                    onclick: move |_| viewport.fit(),
                    class: "text-muted-foreground",
                    "Fit"
                }
                span { "aria-hidden": "true", class: DIVIDER }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Undo",
                    disabled: !can_undo,
                    onclick: move |_| on_undo.call(()),
                    class: undo_class,
                    UndoIcon {}
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Redo",
                    disabled: !can_redo,
                    onclick: move |_| on_redo.call(()),
                    class: redo_class,
                    RedoIcon {}
                }
                span { "aria-hidden": "true", class: DIVIDER }
                RunFigures { last_run, has_run_started }
            }
        }
    }
}
