pub mod data;
pub mod motion_parts;
pub mod notice;

use std::collections::HashMap;

use leptos::prelude::*;
use ndekoui_leptos::icons::RotateCcwIcon;
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence, use_swap,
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

fn set_phase(phases: &mut Phases, notice_id: &'static str, phase: NoticePhase) {
    phases.insert(notice_id, phase);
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

/// The notices the list draws: the shown ones, or the last ones once the
/// list leaves empty, as React keeps a leaving child's last render.
fn kept_notices_of(
    current: Vec<NoticeData>,
    previous: Option<&Vec<NoticeData>>,
) -> Vec<NoticeData> {
    if !current.is_empty() {
        return current;
    }
    let Some(previous) = previous else {
        return current;
    };
    previous.clone()
}

/// The notices, each folding open or closed as it arrives or is
/// dismissed; or, once all are dismissed, a line that brings them back.
/// The two fade into each other in place.
#[component]
fn NoticesPane(
    has_notices: bool,
    presence: PresenceRow,
    dismissed_ids: RwSignal<Vec<&'static str>>,
    phases: RwSignal<Phases>,
    on_action: Callback<&'static str>,
    on_dismiss: Callback<&'static str>,
    on_show_dismissed: Callback<leptos::ev::MouseEvent>,
) -> impl IntoView {
    let presence = use_row_presence(presence, fade_presence());
    if !has_notices {
        return view! {
            <div
                class="flex flex-wrap items-center justify-between gap-2 pb-3"
                style=move || presence.style()
                node_ref=presence.node()
            >
                <p class="text-muted-foreground text-[13px]">
                    "No notices, a source that needs you will show one here"
                </p>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=on_show_dismissed
                    class="text-muted-foreground"
                >
                    <RotateCcwIcon />
                    "Show dismissed notices"
                </Button>
            </div>
        }
        .into_any();
    }
    let shown_notices = Memo::new(move |previous: Option<&Vec<NoticeData>>| {
        let current = dismissed_ids.with(|ids| shown_notices_of(ids));
        kept_notices_of(current, previous)
    });
    let list = use_presence_list(shown_notices, notice_key_of, PresenceMode::Sync);
    let recovery_href = format!("#{SOURCES_ANCHOR}");
    let row_of = move |row: PresenceItem<&'static str, NoticeData>| {
        let notice_id = row.key;
        let phase = Signal::derive(move || phases.with(|all| phase_of(all, notice_id)));
        view! {
            <Notice
                notice=row.item
                presence=row.presence
                phase=phase
                recovery_href=recovery_href.clone()
                on_action=on_action
                on_dismiss=on_dismiss
            />
        }
    };
    view! {
        <ul
            aria-label="Notices"
            aria-live="polite"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <For each=move || list.rows() key=|row| row.key children=row_of />
        </ul>
    }
    .into_any()
}

/// One source and its state, whose badge swaps once its notice is fixed.
#[component]
fn SourceRow(source: Source, phases: RwSignal<Phases>) -> impl IntoView {
    let state = Signal::derive(move || {
        let is_resolved = phases.with(|all| is_source_resolved(all, source.id));
        source_state_of(&source, is_resolved)
    });
    let label = Signal::derive(move || {
        let current = state.get();
        current.label.to_string()
    });
    let variant = Signal::derive(move || {
        let current = state.get();
        current.variant
    });
    view! {
        <li class="flex min-h-14 items-center justify-between gap-3 px-4 py-3">
            <div class="min-w-0">
                <p class="truncate text-[13px] font-medium">{source.name}</p>
                <p class="text-muted-foreground truncate text-xs">{source.detail}</p>
            </div>
            <Swap swap_key=label>
                <Badge variant=variant>{move || label.get()}</Badge>
            </Swap>
        </li>
    }
}

/// A settings page whose notices say what broke in an import or a sync
/// and why: each one's action fixes it, the notice turns to the outcome
/// and the source's badge follows; dismissed notices come back on demand.
#[component]
pub fn Notifications03() -> impl IntoView {
    let dismissed_ids = RwSignal::new(Vec::<&'static str>::new());
    let phases = RwSignal::new(Phases::new());
    let timeouts = use_timeouts();
    let has_notices = Signal::derive(move || {
        let shown = dismissed_ids.with(|ids| shown_notices_of(ids));
        !shown.is_empty()
    });
    let act = Callback::new(move |notice_id: &'static str| {
        phases.update(|all| set_phase(all, notice_id, NoticePhase::Working));
        let resolve = move || {
            phases.update(|all| set_phase(all, notice_id, NoticePhase::Resolved));
        };
        timeouts.schedule(resolve, WORKING_DURATION_MS);
    });
    let dismiss = Callback::new(move |notice_id: &'static str| {
        dismissed_ids.update(|ids| ids.push(notice_id));
    });
    let show_dismissed = Callback::new(move |_: leptos::ev::MouseEvent| {
        dismissed_ids.set(Vec::new());
    });
    let swap = use_swap(has_notices, |has_notices: &bool| *has_notices);
    let source_row_of = move |source: &Source| {
        view! { <SourceRow source=*source phases=phases /> }
    };
    let sources = move || {
        let rows = SOURCES.iter().map(source_row_of);
        rows.collect_view()
    };
    view! {
        <div class="bg-background text-foreground min-h-svh px-4 py-8 sm:px-8 sm:py-10">
            <div class="mx-auto max-w-2xl">
                <h1 class="text-2xl font-semibold text-balance">"Imports and sync"</h1>
                <p class="text-muted-foreground mt-1 text-[13px]">
                    "Where "
                    {TEAM_NAME}
                    " gets its members and its calendar"
                </p>
                <AnimatedSize class="mt-6">
                    <div class="relative">
                        <For each=move || swap.rows() key=|row| row.key let:row>
                            <NoticesPane
                                has_notices=row.item
                                presence=row.presence
                                dismissed_ids=dismissed_ids
                                phases=phases
                                on_action=act
                                on_dismiss=dismiss
                                on_show_dismissed=show_dismissed
                            />
                        </For>
                    </div>
                </AnimatedSize>
                <section id=SOURCES_ANCHOR class="mt-7 scroll-mt-6">
                    <h2 class="text-sm font-medium">"Sources"</h2>
                    <ul class="bg-card hairline-ring ring-border hairline-divide-y divide-border mt-3 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                        {sources}
                    </ul>
                </section>
            </div>
        </div>
    }
}
