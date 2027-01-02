use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{
    Activity, ActivityKind, Actor, CODER, DIFF_STATS, ISSUE, PLAN_STEPS, REVIEWER_NAME, activity_of,
};
use super::session::{PlanDecision, PlanStatus};

#[derive(Clone, PartialEq)]
struct Entry {
    id: &'static str,
    is_last: bool,
    plan: PlanStatus,
}

fn entries_of(events: &[&'static str], plan: PlanStatus) -> Vec<Entry> {
    let last_id = events.last().copied();
    events
        .iter()
        .map(|id| entry_of(id, last_id, plan))
        .collect()
}

fn entry_of(id: &'static str, last_id: Option<&'static str>, plan: PlanStatus) -> Entry {
    let is_last = last_id == Some(id);
    Entry { id, is_last, plan }
}

pub struct CoderTile {
    key: Key,
}

component!(CoderTile);
ndekoui_gpui::default_new!(CoderTile);

#[allow(dead_code)]
impl CoderTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CoderTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let color = series_color_of(CODER.series);

        MeshTile::new()
            .look(Look::new().size_6().rounded(theme().radius_md))
            .seed(CODER.name)
            .color(color)
    }
}

struct ActorMark {
    key: Key,
    actor: Actor,
}

component!(ActorMark);

impl ActorMark {
    #[track_caller]
    pub fn new(actor: Actor) -> Self {
        Self {
            key: Key::here(),
            actor,
        }
    }
}

impl RenderOnce for ActorMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { actor, .. } = self;

        if actor == Actor::Coder {
            return CoderTile::new().into_any_element();
        }
        Avatar::new()
            .look(Look::new().size_6())
            .seed(REVIEWER_NAME)
            .into_any_element()
    }
}

fn actor_name_of(actor: Actor) -> &'static str {
    if actor == Actor::Coder {
        return CODER.name;
    }
    REVIEWER_NAME
}

struct PlanBody {
    key: Key,
    plan: PlanStatus,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
}

component!(PlanBody);

impl PlanBody {
    #[track_caller]
    pub fn new(plan: PlanStatus) -> Self {
        Self {
            key: Key::here(),
            plan,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(PlanDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for PlanBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan,
            pressed,
            on_decide,
            ..
        } = self;

        let is_pending = plan == PlanStatus::Pending;
        let is_approve_pressed = pressed == Some("approve");
        let approve_look = pressed_solid_of(is_approve_pressed);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .mt_2()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5().text_size(px(13.0)))
                    .role(Role::List)
                    .children(PLAN_STEPS.iter().enumerate().map(|(index, step)| {
                        div()
                            .id(*step)
                            .look(Look::new().flex().gap_2p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_3()
                                            .flex_shrink_0()
                                            .tabular(),
                                    )
                                    .child((index + 1).to_string()),
                            )
                            .child(*step)
                    })),
            )
            .child(
                Fold::new().open(is_pending).child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2().pt_2())
                        .child(
                            Button::new()
                                .look(approve_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let on_decide = on_decide.clone();
                                    move |_| on_decide.call(PlanDecision::Approved)
                                })
                                .child("Approve the plan"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| on_decide.call(PlanDecision::Changes))
                                .child("Ask for changes"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Nothing is written before you approve"),
                        ),
                ),
            )
    }
}

fn added_style() -> Look {
    let total = DIFF_STATS.additions + DIFF_STATS.deletions;
    let added_share = f64::from(DIFF_STATS.additions) / f64::from(total);
    Look::new().scale_x(added_share as f32)
}

struct DiffBar {
    key: Key,
}

component!(DiffBar);

impl DiffBar {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DiffBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .bg(theme().destructive.opacity(0.5))
                    .relative()
                    .h_1p5()
                    .w_16()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .data("aria-hidden", true)
            .child(
                div().look(cn([
                    added_style(),
                    Look::new()
                        .bg(theme().success)
                        .absolute()
                        .inset_0()
                        .origin(0.0, 0.5),
                ])),
            )
    }
}

struct PullRequestBody {
    key: Key,
}

component!(PullRequestBody);

impl PullRequestBody {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PullRequestBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let additions = DIFF_STATS.additions;
        let deletions = DIFF_STATS.deletions;
        let files = DIFF_STATS.files;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .mt_2()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .child(
                BrandTile::new()
                    .brand(BrandSlug::GitHub)
                    .size(BrandTileSize::Lg)
                    .title("GitHub"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_40()
                            .flex_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(ISSUE.pull_request),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().success_foreground))
                            .child(format!("+{additions}")),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().destructive_ink))
                            .child(format!("-{deletions}")),
                    )
                    .child(DiffBar::new())
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(format!("{files} files")),
                    ),
            )
    }
}

struct EntryText {
    key: Key,
    activity: &'static Activity,
}

component!(EntryText);

impl EntryText {
    #[track_caller]
    pub fn new(activity: &'static Activity) -> Self {
        Self {
            key: Key::here(),
            activity,
        }
    }
}

impl RenderOnce for EntryText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { activity, .. } = self;

        let name = actor_name_of(activity.actor);
        let text = activity.text;
        let Some(hash) = activity.hash else {
            return html::inline()
                .look(Look::new().text_size(px(13.0)).line_height(rems(1.5)))
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(name),
                )
                .child(" ")
                .child(
                    div()
                        .look(Look::new().text_color(theme().muted_foreground))
                        .child(text),
                )
                .into_any_element();
        };
        html::inline()
            .look(Look::new().text_size(px(13.0)).line_height(rems(1.5)))
            .child(
                div()
                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                    .child(name),
            )
            .child(" ")
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child("pushed"),
            )
            .child(" ")
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new()
                            .bg(theme().foreground.opacity(0.05))
                            .rounded(theme().radius_sm)
                            .px_1()
                            .py_0p5()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    ]))
                    .child(hash),
            )
            .child(format!(" {text}"))
            .into_any_element()
    }
}

struct TimelineRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
}

component!(TimelineRow);

impl TimelineRow {
    #[track_caller]
    pub fn new(entry: Entry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(PlanDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for TimelineRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            pressed,
            on_decide,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let activity = activity_of(entry.id);
        let is_plan = activity.kind == ActivityKind::Plan;
        let is_pull_request = activity.kind == ActivityKind::PullRequest;

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().relative().flex().gap_3().pb_4())
                    .when(!entry.is_last, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().border)
                                        .absolute()
                                        .top_7()
                                        .bottom_1()
                                        .left_3()
                                        .w_px(),
                                )
                                .data("aria-hidden", true),
                        )
                    })
                    .child(ActorMark::new(activity.actor))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(EntryText::new(activity))
                            .when(is_plan, |parent| {
                                parent.child(
                                    PlanBody::new(entry.plan)
                                        .when_some(pressed, |parent, pressed| {
                                            parent.pressed(pressed)
                                        })
                                        .on_decide(move |event| on_decide.call(event)),
                                )
                            })
                            .when(is_pull_request, |parent| {
                                parent.child(PullRequestBody::new())
                            }),
                    ),
            )
            .carried(presence)
    }
}

pub struct Timeline {
    key: Key,
    events: Vec<&'static str>,
    plan: PlanStatus,
    pressed: Option<&'static str>,
    on_decide: EventHandler<PlanDecision>,
}

component!(Timeline);

#[allow(dead_code)]
impl Timeline {
    #[track_caller]
    pub fn new(events: Vec<&'static str>, plan: PlanStatus) -> Self {
        Self {
            key: Key::here(),
            events,
            plan,
            pressed: None,
            on_decide: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_decide(mut self, on_decide: impl Fn(PlanDecision) + 'static) -> Self {
        self.on_decide = Callback::new(on_decide);
        self
    }
}

impl RenderOnce for Timeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            events,
            plan,
            pressed,
            on_decide,
            ..
        } = self;

        let entries = entries_of(&events, plan);
        let list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &Entry| entry.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();

        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Activity")
            .children(rows.into_iter().map(|row| {
                TimelineRow::new(row.item, row.presence)
                    .key(row.key)
                    .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                    .on_decide({
                        let on_decide = on_decide.clone();
                        move |event| on_decide.call(event)
                    })
            }))
    }
}
