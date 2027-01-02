use gpui::Role;
use ndekoui_gpui::icons::{SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::data::{Invitation, Member, MemberTask, Presence, TEAM_NAME};
use super::invitation_row::InvitationRow;
use super::invite_popover::InvitePopover;
use super::member_card::{MemberActions, MemberCard};
use super::member_parts::member_grid_look;
use super::use_team::TeamState;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Entry {
    Member(Member),
    Invitation(Invitation),
}

#[derive(Clone)]
struct ColumnLabel {
    label: &'static str,
    is_figure: bool,
}

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ITEM_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ITEM_PRESENCE: PresenceMotion = PresenceMotion {
    initial: ITEM_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ITEM_HIDDEN,
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ITEM_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const COLUMN_LABELS: &[ColumnLabel] = &[
    ColumnLabel {
        label: "Member",
        is_figure: false,
    },
    ColumnLabel {
        label: "Current task",
        is_figure: false,
    },
    ColumnLabel {
        label: "Worked today",
        is_figure: true,
    },
    ColumnLabel {
        label: "Estimate",
        is_figure: true,
    },
    ColumnLabel {
        label: "Total today",
        is_figure: true,
    },
];

fn column_look() -> Look {
    Look::new()
        .border_color(theme().border)
        .flex()
        .items_center()
        .px_4()
}

fn empty_search_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_12()
        .text_center()
}

fn item_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ITEM_FADE;
    }
    ITEM_PRESENCE
}

fn count_label(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        return format!("1 {singular}");
    }
    format!("{count} {plural}")
}

fn matches_query(text: &str, query: &str) -> bool {
    let lowered = text.to_lowercase();
    lowered.contains(query)
}

fn normalize_query(query: &str) -> String {
    let trimmed = query.trim();
    trimmed.to_lowercase()
}

fn entry_key_of(entry: &Entry) -> String {
    match entry {
        Entry::Member(member) => member.id.to_string(),
        Entry::Invitation(invitation) => invitation.id.clone(),
    }
}

fn visible_entries_of(members: &[Member], invitations: &[Invitation], query: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    for member in members {
        if matches_query(member.name, query) {
            entries.push(Entry::Member(member.clone()));
        }
    }
    for invitation in invitations {
        if matches_query(&invitation.email, query) {
            entries.push(Entry::Invitation(invitation.clone()));
        }
    }
    entries
}

fn divider_of(index: usize) -> Look {
    let is_first = index == 0;
    if is_first {
        return Look::new();
    }
    Look::new().hairline_l()
}

fn alignment_of(is_figure: bool) -> Look {
    if is_figure {
        return Look::new().justify_center();
    }
    Look::new()
}

fn tracking_count_of(members: &[Member]) -> usize {
    let tracking = members
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
}

fn emails_of(invitations: &[Invitation]) -> Vec<String> {
    let emails = invitations
        .iter()
        .map(|invitation| invitation.email.clone());
    emails.collect()
}

fn column_look_of(index: usize, column: &ColumnLabel) -> Look {
    let divider = divider_of(index);
    let alignment = alignment_of(column.is_figure);
    cn([column_look(), divider, alignment])
}

struct ColumnLabels {
    key: Key,
}

component!(ColumnLabels);

impl ColumnLabels {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColumnLabels {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let looks = cn([
            member_grid_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .hidden()
                .h_9()
                .text_xs()
                .line_height(rems(1.0))
                .font_weight(FontWeight::MEDIUM)
                .xl(|look| look.grid()),
        ]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .children(COLUMN_LABELS.iter().enumerate().map(|(index, column)| {
                div()
                    .id(column.label)
                    .look(column_look_of(index, column))
                    .child(column.label)
            }))
            .child(div().look(Look::new().hairline_l().border_color(theme().border)))
    }
}

struct EntryRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    motion: PresenceMotion,
    open_tasks: Vec<MemberTask>,
    actions: MemberActions,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
}

component!(EntryRow);

impl EntryRow {
    #[track_caller]
    pub fn new(
        entry: Entry,
        presence: PresenceRow,
        motion: PresenceMotion,
        open_tasks: Vec<MemberTask>,
        actions: MemberActions,
    ) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            motion,
            open_tasks,
            actions,
            on_resend: Callback::new(|_| {}),
            on_revoke: Callback::new(|_| {}),
        }
    }

    pub fn on_resend(mut self, on_resend: impl Fn(String) + 'static) -> Self {
        self.on_resend = Callback::new(on_resend);
        self
    }

    pub fn on_revoke(mut self, on_revoke: impl Fn(String) + 'static) -> Self {
        self.on_revoke = Callback::new(on_revoke);
        self
    }
}

impl RenderOnce for EntryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            motion,
            open_tasks,
            actions,
            on_resend,
            on_revoke,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let body = match entry {
            Entry::Member(member) => {
                MemberCard::new(member, open_tasks, actions).into_any_element()
            }
            Entry::Invitation(invitation) => InvitationRow::new(invitation)
                .on_resend(move |event| on_resend.call(event))
                .on_revoke(move |event| on_revoke.call(event))
                .into_any_element(),
        };
        div()
            .look(presence.look())
            .child(div().look(Look::new().pb_2()).child(body))
            .carried(presence)
    }
}

pub struct TeamPage {
    key: Key,
    team: TeamState,
}

component!(TeamPage);

#[allow(dead_code)]
impl TeamPage {
    #[track_caller]
    pub fn new(team: TeamState) -> Self {
        Self {
            key: Key::here(),
            team,
        }
    }
}

impl RenderOnce for TeamPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { team, .. } = self;

        let query = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let item_variants = item_variants_of(should_reduce_motion());
        let normalized_query = normalize_query(&query());
        let all_members = (team.members)();
        let all_invitations = (team.invitations)();
        let visible_entries = visible_entries_of(&all_members, &all_invitations, &normalized_query);
        let has_query = !normalized_query.is_empty();
        let has_no_match = visible_entries.is_empty();
        let is_empty_search = has_query && has_no_match;
        let member_count = all_members.len();
        let tracking_count = tracking_count_of(&all_members);
        let member_text = count_label(member_count, "member", "members");
        let tracking_text = count_label(
            tracking_count,
            "person tracking time",
            "people tracking time",
        );
        let counts_text = format!("{member_text} · {tracking_text}");
        let taken_emails = emails_of(&all_invitations);
        let typed = query();
        let trimmed_query = typed.trim();
        let no_match_text = format!("No member or invitation matches “{trimmed_query}”");
        let current_open_tasks = (team.open_tasks)();
        let rows = use_presence_list(
            window,
            cx,
            &visible_entries,
            entry_key_of,
            PresenceMode::Sync,
        );
        let entry_rows = rows.rows();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .w_full()
                    .flex_1()
                    .flex_col()
                    .overflow_y_scroll(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .px_4()
                            .py_3()
                            .md(|look| look.px_6()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_lg()
                                            .line_height(rems(1.75))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .child(format!("{TEAM_NAME} team")),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(counts_text),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .gap_2()
                                    .sm(|look| look.ml_auto().w_auto()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .min_w_0()
                                            .flex_1()
                                            .sm(|look| look.w_56().flex_none()),
                                    )
                                    .child(
                                        SearchIcon::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .pointer_events_none()
                                                    .absolute()
                                                    .top_1_2()
                                                    .left_2p5()
                                                    .size_4()
                                                    .translate_y(relative(-0.5)),
                                            ),
                                    )
                                    .child(
                                        Input::new()
                                            .look(Look::new().pl_8())
                                            .r#type("search")
                                            .value(typed.clone())
                                            .placeholder("Search people")
                                            .aria_label("Search members and invitations")
                                            .on_value_change({
                                                let query = query.clone();
                                                move |text: String| query.set(text)
                                            }),
                                    ),
                            )
                            .child(
                                InvitePopover::new(taken_emails)
                                    .team_name(TEAM_NAME)
                                    .on_invite({
                                        let callback = team.invite.clone();
                                        move |event| callback.call(event)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_4()
                            .pt_3()
                            .pb_6()
                            .md(|look| look.px_6()),
                    )
                    .child(ColumnLabels::new())
                    .when(
                        is_empty_search,
                        |parent| {
                            parent
                                .child(
                                    div()
                                        .look(empty_search_look())
                                        .child(
                                            div()
                                                .look(Look::new().flex().flex_col().gap_1())
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(no_match_text),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child("Search by first name, last name or e-mail address"),
                                                ),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| query.set(String::new()))
                                                .child(XIcon::new())
                                                .child("Clear search"),
                                        ),
                                )
                        },
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .role(Role::List)
                            .children(
                                entry_rows
                                    .into_iter()
                                    .map(|row| {
                                        EntryRow::new(
                                                row.item,
                                                row.presence,
                                                item_variants,
                                                current_open_tasks.clone(),
                                                team.actions.clone(),
                                            )
                                            .key(row.key.clone())
                                            .on_resend({
                                                let callback = team.resend_invitation.clone();
                                                move |event| callback.call(event)
                                            })
                                            .on_revoke({
                                                let callback = team.revoke_invitation.clone();
                                                move |event| callback.call(event)
                                            })
                                    }),
                            ),
                    ),
            )
    }
}
