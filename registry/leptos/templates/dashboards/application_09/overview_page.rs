use leptos::prelude::*;

use super::activity_feed::ActivityFeed;
use super::data::RequestId;
use super::figures_band::FiguresBand;
use super::needs_you::NeedsYou;
use super::page_header::PageHeader;
use super::session::{ActivityEntry, DashboardState, Decision, RunStatus, total_spend_of};
use super::usage_card::UsageCard;

fn is_running(entry: &ActivityEntry) -> bool {
    let ActivityEntry::Run(_, status) = entry else {
        return false;
    };
    *status == RunStatus::Running
}

fn running_count_of(activity: &[ActivityEntry]) -> usize {
    let running = activity.iter().filter(|entry| is_running(entry));
    running.count()
}

/// The overview: the title, the four figures, what needs the person, the
/// feed, and the month's usage.
#[component]
pub fn OverviewPage(
    #[prop(into)] state: Signal<DashboardState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] workspace_name: Signal<&'static str>,
    #[prop(into)] can_replay: Signal<bool>,
    on_replay: Callback<()>,
    on_review: Callback<()>,
    on_decide: Callback<(RequestId, Decision)>,
) -> impl IntoView {
    let pending = Memo::new(move |_| state.with(|current| current.pending.clone()));
    let activity = Memo::new(move |_| state.with(|current| current.activity.clone()));
    let spend = Memo::new(move |_| state.with(|current| current.spend));
    let running_now = Signal::derive(move || activity.with(|entries| running_count_of(entries)));
    let spend_usd = Signal::derive(move || spend.with(total_spend_of));
    let has_requests = Signal::derive(move || pending.with(|ids| !ids.is_empty()));
    let runs_today = Signal::derive(move || state.with(|current| current.runs_today));
    let hours_saved = Signal::derive(move || state.with(|current| current.hours_saved));
    view! {
        <PageHeader
            workspace_name=workspace_name
            has_requests=has_requests
            can_replay=can_replay
            on_replay=on_replay
            on_review=on_review
        />
        <FiguresBand
            runs_today=runs_today
            running_now=running_now
            pending=pending
            hours_saved=hours_saved
            spend_usd=spend_usd
        />
        <div class="grid items-start gap-4 @4xl/page:grid-cols-[minmax(0,1fr)_19rem]">
            <div class="flex min-w-0 flex-col gap-4">
                <NeedsYou pending=pending pressed=pressed on_decide=on_decide />
                <ActivityFeed activity=activity />
            </div>
            <UsageCard spend=spend />
        </div>
    }
}
