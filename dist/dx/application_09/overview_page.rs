use dioxus::prelude::*;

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
    state: DashboardState,
    pressed: Option<&'static str>,
    workspace_name: &'static str,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_review: EventHandler<()>,
    on_decide: EventHandler<(RequestId, Decision)>,
) -> Element {
    let running_now = running_count_of(&state.activity);
    let spend_usd = total_spend_of(&state.spend);
    let has_requests = !state.pending.is_empty();
    rsx! {
        PageHeader {
            workspace_name,
            has_requests,
            can_replay,
            on_replay,
            on_review,
        }
        FiguresBand {
            runs_today: state.runs_today,
            running_now,
            pending: state.pending.clone(),
            hours_saved: state.hours_saved,
            spend_usd,
        }
        div { class: "grid items-start gap-4 @4xl/page:grid-cols-[minmax(0,1fr)_19rem]",
            div { class: "flex min-w-0 flex-col gap-4",
                NeedsYou {
                    pending: state.pending.clone(),
                    pressed,
                    on_decide,
                }
                ActivityFeed { activity: state.activity.clone() }
            }
            UsageCard { spend: state.spend }
        }
    }
}
