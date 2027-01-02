use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::prelude::*;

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

pub struct OverviewPage {
    key: Key,
    state: DashboardState,
    pressed: Option<&'static str>,
    workspace_name: &'static str,
    can_replay: bool,
    on_replay: EventHandler<()>,
    on_review: EventHandler<()>,
    on_decide: EventHandler<(RequestId, Decision)>,
}

roots!(OverviewPage);

#[allow(dead_code)]
impl OverviewPage {
    #[track_caller]
    pub fn new(state: DashboardState) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            workspace_name: "",
            can_replay: false,
            on_replay: Callback::new(|_| {}),
            on_review: Callback::new(|_| {}),
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn workspace_name(mut self, workspace_name: &'static str) -> Self {
        self.workspace_name = workspace_name;
        self
    }

    pub fn can_replay(mut self, can_replay: bool) -> Self {
        self.can_replay = can_replay;
        self
    }

    pub fn on_replay(mut self, on_replay: impl Fn(()) + 'static) -> Self {
        self.on_replay = Callback::new(on_replay);
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn((RequestId, Decision)) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderRoots for OverviewPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            state,
            pressed,
            workspace_name,
            can_replay,
            on_replay,
            on_review,
            on_decide,
            ..
        } = self;

        let running_now = running_count_of(&state.activity);
        let spend_usd = total_spend_of(&state.spend);
        let has_requests = !state.pending.is_empty();
        Roots::new()
            .child(
                PageHeader::new()
                    .workspace_name(workspace_name)
                    .has_requests(has_requests)
                    .can_replay(can_replay)
                    .on_replay(move |event| on_replay.call(event))
                    .on_review(move |event| on_review.call(event)),
            )
            .child(
                FiguresBand::new(state.pending.clone())
                    .runs_today(state.runs_today)
                    .running_now(running_now)
                    .hours_saved(state.hours_saved)
                    .spend_usd(spend_usd),
            )
            .child(
                div()
                    .look(Look::new().grid().items_start().gap_4().at_container_named(
                        "page",
                        px(896.0),
                        |look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(19.0)]),
                    ))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_4())
                            .child(
                                NeedsYou::new(state.pending.clone())
                                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                                    .on_decide(move |event| on_decide.call(event)),
                            )
                            .child(ActivityFeed::new(state.activity.clone())),
                    )
                    .child(UsageCard::new(state.spend)),
            )
    }
}
