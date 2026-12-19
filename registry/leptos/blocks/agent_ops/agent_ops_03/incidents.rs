use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::chip::Chip;

use super::data::{
    Incident, IncidentUpdate, LIVE_INCIDENT, PAST_INCIDENTS, UpdateKind, date_label_of, service_of,
};

const fn kind_word_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating => "Investigating",
        UpdateKind::Identified => "Identified",
        UpdateKind::Monitoring => "Monitoring",
        UpdateKind::Resolved => "Resolved",
    }
}

const fn kind_color_of(kind: UpdateKind) -> &'static str {
    match kind {
        UpdateKind::Investigating | UpdateKind::Identified => "var(--warning)",
        UpdateKind::Monitoring => "var(--info)",
        UpdateKind::Resolved => "var(--success)",
    }
}

fn key_of_update(update: &&'static IncidentUpdate) -> UpdateKind {
    update.kind
}

/// The updates that are out, newest first.
fn newest_first_of(
    incident: &'static Incident,
    updates_out: usize,
) -> Vec<&'static IncidentUpdate> {
    let count = updates_out.min(incident.updates.len());
    let shown = &incident.updates[..count];
    let newest_first = shown.iter().rev();
    newest_first.collect()
}

/// One update of an incident on its timeline. The oldest one ends the line.
#[component]
fn UpdateItem(
    update: &'static IncidentUpdate,
    is_last: bool,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let time = format!("{} UTC", update.time);
    let has_line = !is_last;
    let line = has_line.then(|| {
        view! {
            <span
                aria-hidden="true"
                class="bg-border absolute top-4 bottom-0 left-1 w-px -translate-x-1/2"
            ></span>
        }
    });

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="relative flex gap-3 pb-3">
                {line}
                <span
                    aria-hidden="true"
                    class="bg-foreground/25 mt-1.5 size-2 shrink-0 rounded-full"
                ></span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <p class="flex flex-wrap items-center gap-x-2 gap-y-1">
                        <Chip color=kind_color_of(update.kind)>{kind_word_of(update.kind)}</Chip>
                        <span class="text-muted-foreground text-xs tabular-nums">{time}</span>
                    </p>
                    <p class="text-[13px] leading-relaxed">{update.text}</p>
                </div>
            </div>
        </li>
    }
}

/// An incident with the updates that are out, the newest on top.
#[component]
fn IncidentCard(
    incident: &'static Incident,
    #[prop(into)] updates_out: Signal<usize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let service = service_of(incident.service_id);
    let date = date_label_of(incident.day);
    let detail = format!("{} · {date}", service.name);
    let oldest_kind = incident.updates[0].kind;
    let shown = Signal::derive(move || newest_first_of(incident, updates_out.get()));
    let rows = use_presence_list(shown, key_of_update, PresenceMode::Sync);

    view! {
        <div class="flex flex-col gap-3 pb-5">
            <div class="flex flex-col gap-0.5">
                <h3 class="text-[13px] font-medium text-pretty">{incident.title}</h3>
                <p class="text-muted-foreground text-xs">{detail}</p>
            </div>
            <ol class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <UpdateItem
                        update=row.item
                        is_last={row.key == oldest_kind}
                        presence=row.presence
                        motion=row_motion
                    />
                </For>
            </ol>
        </div>
    }
}

/// The live incident, once it has started, above the past ones.
#[component]
pub fn Incidents(#[prop(into)] live_updates_out: Signal<usize>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let has_live = Signal::derive(move || live_updates_out.get() > 0);
    let live = use_presence(has_live, row_motion);
    // A leaving card keeps the updates it showed, as React keeps the last
    // render of a leaving element.
    let kept_out = Memo::new(move |previous: Option<&usize>| {
        let current = live_updates_out.get();
        let kept = previous.copied().unwrap_or(0);
        if current == 0 {
            return kept;
        }
        current
    });
    let past = move || {
        let cards = PAST_INCIDENTS.iter().map(|incident| {
            let updates_out = incident.updates.len();
            view! {
                <li>
                    <IncidentCard incident=incident updates_out=updates_out />
                </li>
            }
        });
        cards.collect_view()
    };

    view! {
        <section aria-label="Incidents" class="flex flex-col gap-3">
            <h2 class="text-sm font-medium">"Incidents"</h2>
            <ul class="flex flex-col">
                <Show when=move || live.is_mounted()>
                    <li class="overflow-hidden" style=move || live.style() node_ref=live.node()>
                        <IncidentCard incident=&LIVE_INCIDENT updates_out=kept_out />
                    </li>
                </Show>
                {past}
            </ul>
        </section>
    }
}
