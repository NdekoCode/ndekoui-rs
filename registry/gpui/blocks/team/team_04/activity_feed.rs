use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Activity, ActivityKind, MEMBERS, Member};
use super::parts::{IssueTypeGem, MemberAvatar, row_collapse_of};

const COLLAPSED_LIMIT: usize = 4;

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn verb_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Closed => "closed",
        ActivityKind::Commented => "commented on",
        ActivityKind::Moved => "moved",
        ActivityKind::Created => "created",
    }
}

fn member_of(member_id: &str) -> Member {
    let found = MEMBERS.iter().find(|member| member.id == member_id);
    let Some(found) = found else {
        return MEMBERS[0];
    };
    *found
}

fn more_label_of(hidden_count: usize, is_expanded: bool) -> String {
    if is_expanded {
        return "Show less".to_string();
    }
    if hidden_count == 1 {
        return "Show 1 more".to_string();
    }
    format!("Show {hidden_count} more")
}

fn visible_activity_of(activity: &[Activity], is_expanded: bool) -> Vec<Activity> {
    if is_expanded {
        return activity.to_vec();
    }
    let shown = activity.len().min(COLLAPSED_LIMIT);
    activity[..shown].to_vec()
}

fn quote_of(activity: &Activity) -> Option<&'static str> {
    let is_comment = activity.kind == ActivityKind::Commented;
    if !is_comment {
        return None;
    }
    activity.detail
}

fn suffix_of(activity: &Activity) -> String {
    let is_move = activity.kind == ActivityKind::Moved;
    if !is_move {
        return String::new();
    }
    let Some(detail) = activity.detail else {
        return String::new();
    };
    format!(" {detail}")
}

fn chevron_look_of(is_expanded: bool) -> Look {
    if is_expanded {
        return cn([chevron_look(), Look::new().rotate(180.0)]);
    }
    chevron_look()
}

struct ActivityRow {
    key: Key,
    activity: Activity,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(activity: Activity, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            activity,
            presence,
            motion,
        }
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            activity,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let member = member_of(activity.member_id);
        let verb = verb_of(activity.kind);
        let title = activity.task.title;
        let suffix = suffix_of(&activity);
        let quote = quote_of(&activity);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().pb_4())
                    .child(MemberAvatar::new(member))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(member.name),
                                    )
                                    .child(format!(" {verb} "))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .flex()
                                                    .items_baseline()
                                                    .gap_1(),
                                            )
                                            .child(
                                                div().look(Look::new().self_center()).child(
                                                    IssueTypeGem::new(activity.task.issue_type),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().tabular())
                                                    .child(activity.task.key),
                                            ),
                                    )
                                    .child(format!(" {title}{suffix}")),
                            )
                            .when_some(quote, |parent, detail| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.025))
                                                .ring(theme().hairline, theme().border)
                                                .rounded(theme().radius_lg)
                                                .px_3()
                                                .py_2()
                                                .text_size(px(13.0))
                                                .line_height(rems(1.25)),
                                        )
                                        .child(detail),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(activity.age),
                    ),
            )
            .carried(presence)
    }
}

pub struct ActivityFeed {
    key: Key,
    activity: Vec<Activity>,
}

component!(ActivityFeed);

#[allow(dead_code)]
impl ActivityFeed {
    #[track_caller]
    pub fn new(activity: Vec<Activity>) -> Self {
        Self {
            key: Key::here(),
            activity,
        }
    }
}

impl RenderOnce for ActivityFeed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { activity, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_expanded = use_signal(window, cx, || false);
        let expanded = is_expanded();
        let visible = visible_activity_of(&activity, expanded);
        let total = activity.len();
        let hidden_count = total - visible.len();
        let has_more = total > COLLAPSED_LIMIT;
        let more_label = more_label_of(hidden_count, expanded);
        let own_chevron_look = chevron_look_of(expanded);
        let motion = row_collapse_of(should_reduce_motion());
        let rows = use_presence_list(
            window,
            cx,
            &visible,
            |item: &Activity| item.id,
            PresenceMode::Sync,
        );
        let activity_rows = rows.rows();
        div()
            .look(Look::new().flex().flex_col())
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Activity")
                    .children(
                        activity_rows.into_iter().map(|row| {
                            ActivityRow::new(row.item, row.presence, motion).key(row.key)
                        }),
                    ),
            )
            .when(has_more, |parent| {
                parent.child(
                    div().child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground).ml_neg_2())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(expanded)
                            .on_click(move |_| is_expanded.toggle())
                            .child(ChevronDownIcon::new().look(own_chevron_look))
                            .child(more_label),
                    ),
                )
            })
    }
}
