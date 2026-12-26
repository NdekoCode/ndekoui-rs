use leptos::ev;
use leptos::prelude::*;

use crate::components::crypto::parts::activity::{
    ACTIVITY, Activity, Day, MoveKind, MoveSummary, days_of,
};
use crate::components::crypto::parts::panel::{DetailRow, Illustrative, LINK_ROW, Panel};
use crate::components::crypto::parts::wallet::{network_of, token_of, usd_of};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::segments::{Segment, Segments};

const FIRST_PAGE: usize = 6;

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("sent", "Sent"),
        Segment::new("received", "Received"),
        Segment::new("failed", "Failed"),
    ]
}

fn is_in_filter(kind: MoveKind, filter: &str) -> bool {
    match filter {
        "sent" => kind == MoveKind::Sent,
        "received" => kind == MoveKind::Received,
        "failed" => kind == MoveKind::Failed,
        _ => true,
    }
}

fn found_moves(filter: &str) -> Vec<&'static Activity> {
    ACTIVITY
        .iter()
        .filter(|activity| is_in_filter(activity.kind, filter))
        .collect()
}

fn shown_moves(filter: &str, shows_all: bool) -> Vec<&'static Activity> {
    let mut moves = found_moves(filter);
    if !shows_all {
        moves.truncate(FIRST_PAGE);
    }
    moves
}

fn hidden_count(filter: &str, shows_all: bool) -> usize {
    if shows_all {
        return 0;
    }
    found_moves(filter).len().saturating_sub(FIRST_PAGE)
}

fn older_label_of(count: usize) -> String {
    let moves = count_of(count, "older transaction", None);
    format!("Show {moves}")
}

fn toggled(open: Option<u32>, id: u32) -> Option<u32> {
    let is_open = open == Some(id);
    if is_open {
        return None;
    }
    Some(id)
}

fn note_of(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Failed => "Out of fee. Nothing left the wallet.",
        _ => "Final, 12 confirmations.",
    }
}

fn activity_row(activity: &'static Activity, opened: RwSignal<Option<u32>>) -> impl IntoView {
    let token = token_of(activity.symbol);
    let network = network_of(token.network);
    let worth = usd_of(activity.amount * token.price);
    let is_open = Signal::derive(move || opened.get() == Some(activity.id));
    let toggle = move |_| {
        let next = toggled(opened.get_untracked(), activity.id);
        opened.set(next);
    };
    view! {
        <li>
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                class=LINK_ROW
                on:click=toggle
            >
                <MoveSummary activity=activity />
            </button>
            <Fold open=is_open>
                <div class="bg-foreground/[0.03] mx-2.5 mb-2 flex flex-col gap-2 rounded-lg p-3">
                    <DetailRow label="Network">{network.name}</DetailRow>
                    <DetailRow label="Worth">{worth}</DetailRow>
                    <DetailRow label="State">{note_of(activity.kind)}</DetailRow>
                </div>
            </Fold>
        </li>
    }
}

fn day_view(day: Day, opened: RwSignal<Option<u32>>) -> impl IntoView {
    let rows = day
        .moves
        .into_iter()
        .map(move |activity| activity_row(activity, opened));
    view! {
        <section class="flex flex-col gap-1">
            <h4 class="text-muted-foreground text-xs">{day.name}</h4>
            <ul class="-mx-2.5 flex flex-col">{rows.collect_view()}</ul>
        </section>
    }
}

#[component]
pub fn Crypto09() -> impl IntoView {
    let filter = RwSignal::new("all".to_string());
    let shows_all = RwSignal::new(false);
    let opened = RwSignal::new(None::<u32>);
    let hidden = Memo::new(move |_| hidden_count(&filter.get(), shows_all.get()));
    let show_all = Callback::new(move |_: ev::MouseEvent| shows_all.set(true));
    let change_filter = move |next: String| {
        opened.set(None);
        filter.set(next);
    };
    let days = move || {
        let days = days_of(shown_moves(&filter.get(), shows_all.get()));
        let views = days.into_iter().map(move |day| day_view(day, opened));
        views.collect_view()
    };

    view! {
        <Panel title="Activity">
            <Segments
                value=filter
                segments=segments()
                label="Kind of transaction"
                on_value_change=change_filter
            />
            {days}
            <Show when=move || { hidden.get() > 0 }>
                <Button variant=ButtonVariant::Outline class="w-full" on_click=show_all>
                    {move || older_label_of(hidden.get())}
                </Button>
            </Show>
            <Illustrative text="Illustrative transactions and prices" />
        </Panel>
    }
}
