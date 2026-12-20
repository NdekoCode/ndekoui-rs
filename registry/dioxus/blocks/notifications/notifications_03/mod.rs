pub mod data;
pub mod motion_parts;
pub mod notice;

use std::collections::HashMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::RotateCcwIcon;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
};

use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::data::{
    NOTICES, NoticeData, SOURCES, Source, SourceId, SourceState, TEAM_NAME, WORKING_DURATION_MS,
};
use self::motion_parts::{Swap, fade_presence};
use self::notice::{Notice, NoticePhase};

const SOURCES_ANCHOR: &str = "sources";

type Phases = HashMap<&'static str, NoticePhase>;

fn phase_of(phases: &Phases, notice_id: &str) -> NoticePhase {
    let found = phases.get(notice_id);
    let Some(phase) = found else {
        return NoticePhase::Open;
    };
    *phase
}

/// Writes a notice's phase into the page's phases.
fn set_phase(phases: Signal<Phases>, notice_id: &'static str, phase: NoticePhase) {
    let mut phases = phases;
    let mut current = phases.write();
    current.insert(notice_id, phase);
}

fn is_source_resolved(phases: &Phases, source_id: SourceId) -> bool {
    let notice = NOTICES.iter().find(|item| item.source_id == source_id);
    let Some(notice) = notice else {
        return false;
    };
    let phase = phase_of(phases, notice.id);
    phase == NoticePhase::Resolved
}

fn source_state_of(source: &Source, is_resolved: bool) -> SourceState {
    if is_resolved {
        return source.resolved;
    }
    source.open
}

fn notice_key_of(notice: &NoticeData) -> &'static str {
    notice.id
}

fn shown_notices_of(dismissed_ids: &[&'static str]) -> Vec<NoticeData> {
    let mut shown = Vec::new();
    for notice in NOTICES {
        let is_dismissed = dismissed_ids.contains(&notice.id);
        if !is_dismissed {
            shown.push(*notice);
        }
    }
    shown
}

/// The notices, each folding open or closed as it arrives or is
/// dismissed; or, once all are dismissed, a line that brings them back.
/// The two fade into each other in place. A leaving pane keeps the
/// notices it last drew.
#[component]
fn NoticesPane(
    notices: Vec<NoticeData>,
    presence: PresenceRow,
    phases: Phases,
    on_action: EventHandler<&'static str>,
    on_dismiss: EventHandler<&'static str>,
    on_show_dismissed: EventHandler<MouseEvent>,
) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    let list = use_presence_list(&notices, notice_key_of, PresenceMode::Sync);
    let rows = list.rows();
    if notices.is_empty() {
        return rsx! {
            div {
                class: "flex flex-wrap items-center justify-between gap-2 pb-3",
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                p { class: "text-muted-foreground text-[13px]",
                    "No notices, a source that needs you will show one here"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: on_show_dismissed,
                    class: "text-muted-foreground",
                    RotateCcwIcon {}
                    "Show dismissed notices"
                }
            }
        };
    }
    let recovery_href = format!("#{SOURCES_ANCHOR}");
    rsx! {
        ul {
            aria_label: "Notices",
            aria_live: "polite",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for row in rows {
                Notice {
                    key: "{row.key}",
                    notice: row.item,
                    presence: row.presence,
                    phase: phase_of(&phases, row.key),
                    recovery_href: recovery_href.clone(),
                    on_action,
                    on_dismiss,
                }
            }
        }
    }
}

/// One source and its state, whose badge swaps once its notice is fixed.
#[component]
fn SourceRow(source: Source, is_resolved: bool) -> Element {
    let state = source_state_of(&source, is_resolved);
    rsx! {
        li { class: "flex min-h-14 items-center justify-between gap-3 px-4 py-3",
            div { class: "min-w-0",
                p { class: "truncate text-[13px] font-medium", "{source.name}" }
                p { class: "text-muted-foreground truncate text-xs", "{source.detail}" }
            }
            Swap { swap_key: state.label,
                Badge { variant: state.variant, "{state.label}" }
            }
        }
    }
}

/// A settings page whose notices say what broke in an import or a sync
/// and why: each one's action fixes it, the notice turns to the outcome
/// and the source's badge follows; dismissed notices come back on demand.
#[component]
pub fn Notifications03() -> Element {
    let mut dismissed_ids = use_signal(Vec::<&'static str>::new);
    let phases = use_signal(Phases::new);
    let timeouts = use_timeouts();
    let act = move |notice_id: &'static str| {
        set_phase(phases, notice_id, NoticePhase::Working);
        let resolve = move || set_phase(phases, notice_id, NoticePhase::Resolved);
        timeouts.schedule(resolve, WORKING_DURATION_MS);
    };
    let dismiss = move |notice_id: &'static str| {
        let mut ids = dismissed_ids.write();
        ids.push(notice_id);
    };
    let show_dismissed = move |_: MouseEvent| dismissed_ids.set(Vec::new());
    let shown_notices = shown_notices_of(&dismissed_ids.read());
    let swap = use_swap(&shown_notices, |notices: &Vec<NoticeData>| {
        !notices.is_empty()
    });
    let panes = swap.rows();
    let current_phases = phases.read().clone();
    rsx! {
        div { class: "bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-2xl",
                h1 { class: "text-2xl font-semibold text-balance", "Imports and sync" }
                p { class: "text-muted-foreground mt-1 text-[13px]",
                    "Where {TEAM_NAME} gets its members and its calendar"
                }
                AnimatedSize { class: "mt-6",
                    div { class: "relative",
                        for pane in panes {
                            NoticesPane {
                                key: "{pane.key}",
                                notices: pane.item,
                                presence: pane.presence,
                                phases: current_phases.clone(),
                                on_action: act,
                                on_dismiss: dismiss,
                                on_show_dismissed: show_dismissed,
                            }
                        }
                    }
                }
                section { id: SOURCES_ANCHOR, class: "mt-7 scroll-mt-6",
                    h2 { class: "text-sm font-medium", "Sources" }
                    ul { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border mt-3 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                        for source in SOURCES.iter() {
                            SourceRow {
                                key: "{source.name}",
                                source: *source,
                                is_resolved: is_source_resolved(&current_phases, source.id),
                            }
                        }
                    }
                }
            }
        }
    }
}
