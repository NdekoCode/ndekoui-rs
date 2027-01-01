use std::f64::consts::PI;

use gpui::{Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, Icon, MessageCircleIcon, PlusIcon,
    SendIcon, StarIcon, UsersIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, paint};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::textarea::Textarea;

use super::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle, aside_surface_look};
use super::parts::copy_icon_button::{CopyGlyph, CopyIconButton};
use super::parts::motion::{LAYOUT_SLIDE, chip_variants_of, row_variants_of};
use super::parts::people::{PEOPLE, Person, first_name_of, people_by_ids, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;
use super::parts::task_meta::{
    IssueType, IssueTypeGem, MetaGlyph, PriorityId, STATUS_ORDER, StatusId, icon_view,
    priority_meta_of, status_id_of, status_meta_of,
};

#[derive(Clone, Copy, PartialEq, Eq)]
struct SubIssue {
    id: &'static str,
    number: &'static str,
    title: &'static str,
    is_done: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct Comment {
    id: String,
    author_id: &'static str,
    text: String,
    time: &'static str,
}

const TASK_NUMBER: &str = "LAT-142";

const TASK_LINK: &str = "https://lattice.example/tasks/LAT-142";

const AUTHOR_ID: &str = "amara";

const SUB_ISSUES: [SubIssue; 4] = [
    SubIssue {
        id: "sub-1",
        number: "LAT-143",
        title: "List the steps people skip today",
        is_done: true,
    },
    SubIssue {
        id: "sub-2",
        number: "LAT-144",
        title: "Draw the checklist at 375 px",
        is_done: true,
    },
    SubIssue {
        id: "sub-3",
        number: "LAT-145",
        title: "Write the empty state of each step",
        is_done: false,
    },
    SubIssue {
        id: "sub-4",
        number: "LAT-146",
        title: "Review the flow with support",
        is_done: false,
    },
];

const RING_RADIUS: f64 = 6.0;

const RING_LENGTH: f64 = 2.0 * PI * RING_RADIUS;

fn property_row_look() -> Look {
    Look::new()
        .grid()
        .min_h_8()
        .grid_columns(&[Track::Rem(6.5), Track::Fr(1.0)])
        .items_center()
        .gap_2()
}

fn property_label_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_2()
        .text_size(px(13.0))
}

fn property_value_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .flex_wrap()
        .items_center()
        .gap_1()
}

fn status_trigger_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn add_assignee_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.25))
        .text_color(theme().muted_foreground)
        .flex()
        .size_6()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded_full()
        .border_dashed()
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn sub_issue_title_look() -> Look {
    Look::new()
        .truncate()
        .text_decoration_color(transparent_black())
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn header_look() -> Look {
    Look::new()
        .sticky()
        .top_0()
        .z(10)
        .flex()
        .h_12()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .px_3()
}

fn composer_look() -> Look {
    Look::new()
        .sticky()
        .bottom_0()
        .flex()
        .items_end()
        .gap_2()
        .px_5()
        .pt_2()
        .pb_4()
}

fn first_comments() -> Vec<Comment> {
    vec![
        Comment {
            id: "comment-1".to_string(),
            author_id: "lucas",
            text: "The second step can merge with the first on small screens.".to_string(),
            time: "2 h ago",
        },
        Comment {
            id: "comment-2".to_string(),
            author_id: "priya",
            text: "I can take the empty states once the copy is in.".to_string(),
            time: "40 min ago",
        },
    ]
}

fn favourite_label_of(is_favourite: bool) -> &'static str {
    if is_favourite {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn star_look_of(is_favourite: bool) -> Look {
    if is_favourite {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn sub_issue_title_look_of(is_done: bool) -> Look {
    if is_done {
        return cn([
            sub_issue_title_look(),
            Look::new()
                .text_color(theme().muted_foreground)
                .text_decoration_color(theme().muted_foreground.opacity(0.6))
                .line_through(),
        ]);
    }
    sub_issue_title_look()
}

fn is_done_of(sub_issues: &[SubIssue], issue_id: &str) -> bool {
    sub_issues
        .iter()
        .any(|issue| issue.id == issue_id && issue.is_done)
}

fn done_count_of(sub_issues: &[SubIssue]) -> usize {
    sub_issues.iter().filter(|issue| issue.is_done).count()
}

fn with_toggled_issue(sub_issues: &[SubIssue], issue_id: &str) -> Vec<SubIssue> {
    let mut next = sub_issues.to_vec();
    let found = next.iter_mut().find(|issue| issue.id == issue_id);
    if let Some(issue) = found {
        issue.is_done = !issue.is_done;
    }
    next
}

fn with_toggled_assignee(
    assignee_ids: &[&'static str],
    person_id: &'static str,
) -> Vec<&'static str> {
    let is_assigned = assignee_ids.contains(&person_id);
    if is_assigned {
        let kept = assignee_ids.iter().filter(|id| **id != person_id);
        return kept.copied().collect();
    }
    let mut next = assignee_ids.to_vec();
    next.push(person_id);
    next
}

fn remaining_of(done: usize, total: usize) -> f64 {
    let share = done as f64 / total as f64;
    RING_LENGTH * (1.0 - share)
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

fn row_icon_of(icon: Icon) -> AnyElement {
    icon.draw()
        .look(Look::new().size_3p5().flex_shrink_0())
        .into_any_element()
}

fn layout_of(assignees: &[Person]) -> String {
    let ids: Vec<&str> = assignees.iter().map(|person| person.id).collect();
    ids.join(" ")
}

struct PropertyRow {
    key: Key,
    glyph: AnyElement,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(PropertyRow);

impl PropertyRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            glyph: Empty.into_any_element(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn glyph(mut self, glyph: impl IntoElement) -> Self {
        self.glyph = glyph.into_any_element();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for PropertyRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PropertyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            label,
            children,
            ..
        } = self;

        div()
            .look(property_row_look())
            .child(div().look(property_label_look()).child(glyph).child(label))
            .child(div().look(property_value_look()).children(children))
    }
}

struct StatusMenu {
    key: Key,
    status: Signal<StatusId>,
}

component!(StatusMenu);

impl StatusMenu {
    #[track_caller]
    pub fn new(status: Signal<StatusId>) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        let status = status;
        let current = status();
        let meta = status_meta_of(current);
        let label = format!("Status: {}. Change status", meta.label);
        let chip_style = Look::new().var("chip", css_color(meta.color));
        let change_status = move |value: String| {
            let picked = status_id_of(&value);
            if let Some(picked) = picked {
                status.set(picked);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(cn([status_trigger_look(), chip_style]))
                    .aria_label(label)
                    .child(
                        Swap::new()
                            .look(Look::new().gap_1())
                            .swap_key(current.value())
                            .content(move || {
                                Roots::new()
                                    .child(icon_view(meta.icon, Look::new().size_3(), 2.25))
                                    .child(meta.label)
                            }),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(11.0)))
                    .child(DropdownMenuLabel::new().child("Status"))
                    .child(
                        DropdownMenuRadioGroup::new()
                            .value(current.value())
                            .on_value_change(change_status)
                            .children(STATUS_ORDER.into_iter().map(|status_id| {
                                DropdownMenuRadioItem::new()
                                    .key(status_id.value())
                                    .value(status_id.value())
                                    .close_on_click(true)
                                    .child(
                                        MetaGlyph::new(status_meta_of(status_id))
                                            .look(Look::new().size_4()),
                                    )
                                    .child(status_meta_of(status_id).label)
                            })),
                    ),
            )
    }
}

struct AssigneeChip {
    key: Key,
    person: Person,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(AssigneeChip);

impl AssigneeChip {
    #[track_caller]
    pub fn new(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            person,
            presence,
            motion,
        }
    }
}

impl RenderOnce for AssigneeChip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            person,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(
                Badge::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .h_6()
                            .gap_1p5()
                            .pr_2()
                            .pl_0p5(),
                    )
                    .variant(BadgeVariant::Secondary)
                    .child(PersonAvatar::new(person).size(AvatarSize::Xs))
                    .child(first_name_of(&person)),
            )
            .carried(presence)
    }
}

struct AssigneesRow {
    key: Key,
    assignee_ids: Signal<Vec<&'static str>>,
}

component!(AssigneesRow);

impl AssigneesRow {
    #[track_caller]
    pub fn new(assignee_ids: Signal<Vec<&'static str>>) -> Self {
        Self {
            key: Key::here(),
            assignee_ids,
        }
    }
}

impl RenderOnce for AssigneesRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { assignee_ids, .. } = self;

        let assignee_ids = assignee_ids;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let variants = chip_variants_of(reduces_motion);
        let assignees = people_by_ids(&assignee_ids.read());
        let slide = use_layout_slide(window, cx);
        let layout = layout_of(&assignees);
        slide.follow(&layout, &LAYOUT_SLIDE, reduces_motion);
        let chips = use_presence_list(
            window,
            cx,
            &assignees,
            |person: &Person| person.id,
            PresenceMode::PopLayout,
        );
        let current_ids = assignee_ids.read().clone();
        div()
            .look(property_row_look())
            .child(
                div()
                    .look(property_label_look())
                    .child(row_icon_of(UsersIcon))
                    .child("Assignees"),
            )
            .child(
                div()
                    .look(property_value_look())
                    .children(chips.rows().into_iter().map(|row| {
                        AssigneeChip::new(row.item, row.presence, variants).key(row.key)
                    }))
                    .child(
                        div().look(Look::new().flex()).child(
                            DropdownMenu::new()
                                .child(
                                    DropdownMenuTrigger::new()
                                        .look(add_assignee_look())
                                        .aria_label("Add or remove assignees")
                                        .child(PlusIcon::new().look(Look::new().size_3p5())),
                                )
                                .child(
                                    DropdownMenuContent::new()
                                        .look(Look::new().w(rems(13.0)))
                                        .child(DropdownMenuLabel::new().child("Assignees"))
                                        .children(PEOPLE.into_iter().map(|person| {
                                            DropdownMenuCheckboxItem::new()
                                                .key(person.id)
                                                .checked(current_ids.contains(&person.id))
                                                .on_checked_change({
                                                    let assignee_ids = assignee_ids.clone();
                                                    let person = person.clone();
                                                    move |_: bool| {
                                                        let next = with_toggled_assignee(
                                                            &assignee_ids.read(),
                                                            person.id,
                                                        );
                                                        assignee_ids.set(next);
                                                    }
                                                })
                                                .child(
                                                    PersonAvatar::new(person).size(AvatarSize::Xs),
                                                )
                                                .child(person.name)
                                        })),
                                ),
                        ),
                    ),
            )
    }
}

struct ProgressRing {
    key: Key,
    done: usize,
    total: usize,
}

component!(ProgressRing);

impl ProgressRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
            total: 0,
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { done, total, .. } = self;

        let remaining = remaining_of(done, total);
        paint::vector(16.0, 16.0)
            .look(Look::new().size_4().rotate(-90.0))
            .data("aria-hidden", true)
            .shape(
                paint::circle(8.0, 8.0, RING_RADIUS as f32)
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(theme().foreground.opacity(0.1)),
                    ]))
                    .attribute("fill", "none"),
            )
            .shape(
                paint::circle(8.0, 8.0, RING_RADIUS as f32)
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(theme().success).transition(
                            Moves::SIZE,
                            300,
                            Curve::OutStrong,
                        ),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-dasharray", RING_LENGTH)
                    .attribute("stroke-dashoffset", remaining),
            )
    }
}

struct SubIssueRow {
    key: Key,
    issue: SubIssue,
    sub_issues: Signal<Vec<SubIssue>>,
}

component!(SubIssueRow);

impl SubIssueRow {
    #[track_caller]
    pub fn new(issue: SubIssue, sub_issues: Signal<Vec<SubIssue>>) -> Self {
        Self {
            key: Key::here(),
            issue,
            sub_issues,
        }
    }
}

impl RenderOnce for SubIssueRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            issue, sub_issues, ..
        } = self;

        let sub_issues = sub_issues;
        let checkbox_id = use_id(window, cx);
        let is_done = is_done_of(&sub_issues.read(), issue.id);
        let toggle = {
            let issue = issue.clone();
            move |_: bool| {
                let next = with_toggled_issue(&sub_issues.read(), issue.id);
                sub_issues.set(next);
            }
        };
        div()
            .look(Look::new().flex().min_h_8().items_center().gap_2p5())
            .child(
                Checkbox::new()
                    .id(checkbox_id.clone())
                    .checked(is_done)
                    .on_checked_change(toggle),
            )
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .cursor_pointer()
                            .items_baseline()
                            .gap_2()
                            .text_size(px(13.0)),
                    )
                    .r#for(checkbox_id)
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
                            .child(issue.number),
                    )
                    .child(
                        div()
                            .look(sub_issue_title_look_of(is_done))
                            .child(issue.title),
                    ),
            )
    }
}

struct CommentRow {
    key: Key,
    comment: Comment,
}

component!(CommentRow);

impl CommentRow {
    #[track_caller]
    pub fn new(comment: Comment) -> Self {
        Self {
            key: Key::here(),
            comment,
        }
    }
}

impl RenderOnce for CommentRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { comment, .. } = self;

        let author = person_by_id(comment.author_id);
        let Some(author) = author else {
            return Empty.into_any_element();
        };
        div()
            .look(Look::new().flex().gap_2p5().pb_3())
            .child(PersonAvatar::new(author).size(AvatarSize::Sm))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                    .child(
                        html::inline()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(author.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(" · {}", comment.time)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                            .child(comment.text.clone()),
                    ),
            )
            .into_any_element()
    }
}

struct CommentItem {
    key: Key,
    comment: Comment,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(CommentItem);

impl CommentItem {
    #[track_caller]
    pub fn new(comment: Comment, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            comment,
            presence,
            motion,
        }
    }
}

impl RenderOnce for CommentItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            comment,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(CommentRow::new(comment))
            .carried(presence)
    }
}

fn post(comments: Signal<Vec<Comment>>, draft: Signal<String>) {
    let text = draft.read().trim().to_string();
    if text.is_empty() {
        return;
    }
    let id = format!("comment-{}", comments.read().len() + 1);
    comments.write().push(Comment {
        id,
        author_id: AUTHOR_ID,
        text,
        time: "just now",
    });
    draft.set(String::new());
}

struct TaskDetails {
    key: Key,
}

component!(TaskDetails);

impl TaskDetails {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TaskDetails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let status = use_signal(window, cx, || StatusId::InProgress);
        let is_favourite = use_signal(window, cx, || false);
        let assignee_ids = use_signal(window, cx, || vec!["amara", "priya"]);
        let sub_issues = use_signal(window, cx, || SUB_ISSUES.to_vec());
        let comments = use_signal(window, cx, first_comments);
        let draft = use_signal(window, cx, String::new);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let comment_field_id = use_id(window, cx);
        let done_count = done_count_of(&sub_issues.read());
        let total = SUB_ISSUES.len();
        let can_post = !draft.read().trim().is_empty();
        let favourite = is_favourite();
        let priority = priority_meta_of(PriorityId::High);
        let shown_comments = comments.read().clone();
        let comment_rows = use_presence_list(
            window,
            cx,
            &shown_comments,
            |comment: &Comment| comment.id.clone(),
            PresenceMode::Sync,
        );
        let own_header_look = cn([header_look(), aside_surface_look()]);
        let own_composer_look = cn([composer_look(), aside_surface_look()]);
        let submit = {
            let comments = comments.clone();
            let draft = draft.clone();
            move |_: FormEvent| {
                prevent_default();
                post(comments, draft);
            }
        };
        let post_on_shortcut = {
            let draft = draft.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                let modifiers = event.keystroke.modifiers;
                let has_modifier = modifiers.platform || modifiers.control;
                let is_shortcut = is_enter && has_modifier;
                if is_shortcut {
                    prevent_default();
                    post(comments, draft);
                }
            }
        };
        div()
            .look(Look::new().flex().min_h_full().flex_col())
            .child(
                div()
                    .look(own_header_look)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .items_center()
                                    .gap_1p5()
                                    .px_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(div().look(Look::new().truncate()).child("Product"))
                            .child(
                                div().look(Look::new()).data("aria-hidden", true).child("/"),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().foreground).tabular())
                                    .child(TASK_NUMBER),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .on_click({
                                let favourite = favourite.clone();
                                move |_| is_favourite.set(!favourite)
                            })
                            .aria_label(favourite_label_of(favourite))
                            .aria_pressed(favourite)
                            .child(
                                Swap::new()
                                    .swap_key(favourite.to_string())
                                    .content(move || {
                                        StarIcon::new().look(star_look_of(favourite))
                                    }),
                            ),
                    )
                    .child(
                        CopyIconButton::new()
                            .text(TASK_LINK)
                            .glyph(CopyGlyph::Link)
                            .label(format!("Copy the link to {TASK_NUMBER}"))
                            .announcement("Link copied"),
                    )
                    .child(AsideCloseButton::new().label("Close task")),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_1()
                            .flex_col()
                            .gap_6()
                            .px_5()
                            .pt_1()
                            .pb_5(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(IssueTypeGem::new(IssueType::Story))
                                    .child(div().look(Look::new().tabular()).child(TASK_NUMBER))
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child("·"),
                                    )
                                    .child(div().child("Created Nov 3")),
                            )
                            .child(
                                AsideTitle::new()
                                    .look(Look::new().balance())
                                    .child("Redraw the onboarding checklist for small screens"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                PropertyRow::new()
                                    .glyph(row_icon_of(CircleDashedIcon))
                                    .label("Status")
                                    .child(StatusMenu::new(status)),
                            )
                            .child(
                                PropertyRow::new()
                                    .glyph(row_icon_of(priority.icon))
                                    .label("Priority")
                                    .child(
                                        Chip::new()
                                            .look(Look::new().h_6().px_1p5())
                                            .color(css_color(priority.color))
                                            .child(icon_view(priority.icon, Look::new().size_3(), 2.25))
                                            .child(priority.label),
                                    ),
                            )
                            .child(AssigneesRow::new(assignee_ids))
                            .child(
                                PropertyRow::new()
                                    .glyph(row_icon_of(HashIcon))
                                    .label("Labels")
                                    .child(
                                        Badge::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).h_6(),
                                            )
                                            .variant(BadgeVariant::Secondary)
                                            .child("Design"),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).h_6(),
                                            )
                                            .variant(BadgeVariant::Secondary)
                                            .child("Onboarding"),
                                    ),
                            )
                            .child(
                                PropertyRow::new()
                                    .glyph(row_icon_of(CalendarIcon))
                                    .label("Due date")
                                    .child(
                                        div().look(Look::new().text_size(px(13.0))).child("Nov 8"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("in 3 days"),
                                    ),
                            )
                            .child(
                                PropertyRow::new()
                                    .glyph(row_icon_of(ClockIcon))
                                    .label("Estimate")
                                    .child(
                                        div()
                                            .look(Look::new().text_size(px(13.0)).tabular())
                                            .child("4h"),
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
                                            .child("2h 15m logged"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .rounded(theme().radius_xl)
                                    .px_3p5()
                                    .py_3()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                "New people skip two of the five steps on a phone. Redraw the list so every step fits one screen and says what is left.",
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::Region)
                            .aria_label("Sub-issues")
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Sub-issues"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .ml_auto()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(ProgressRing::new().done(done_count).total(total))
                                            .child(
                                                div()
                                                    .look(Look::new().flex().tabular())
                                                    .child(
                                                        MotionNumber::new().value(count_value_of(done_count)),
                                                    )
                                                    .child(format!("/{total} done")),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(
                                        SUB_ISSUES
                                            .into_iter()
                                            .map(|issue| {
                                                SubIssueRow::new(issue, sub_issues).key(issue.id)
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::Region)
                            .aria_label("Comments")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        MessageCircleIcon::new()
                                            .look(
                                                Look::new().text_color(theme().muted_foreground).size_4(),
                                            ),
                                    )
                                    .child("Comments"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .role(Role::List)
                                    .children(
                                        comment_rows
                                            .rows()
                                            .into_iter()
                                            .map(|row| {
                                                CommentItem::new(row.item, row.presence, row_variants)
                                                    .key(row.key.clone())
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(
                control::form(
                    submit,
                    div()
                        .look(own_composer_look)
                        .child(
                            html::label()
                                .look(Look::new().sr_only())
                                .r#for(comment_field_id.clone())
                                .child("Comment"),
                        )
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h_9().py_1p5())
                                .id(comment_field_id)
                                .rows(1)
                                .placeholder("Leave a comment")
                                .value(draft())
                                .on_value_change(move |next: String| draft.set(next))
                                .on_key_down(post_on_shortcut),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().flex_shrink_0())
                                .r#type("submit")
                                .size(ButtonSize::Icon)
                                .disabled(!can_post)
                                .aria_label("Post comment")
                                .child(SendIcon::new()),
                        ),
                ),
            )
    }
}

fn task_details(_: ()) -> AnyElement {
    TaskDetails::new().into_any_element()
}

pub struct Aside01 {
    key: Key,
}

component!(Aside01);
ndekoui_gpui::default_new!(Aside01);

#[allow(dead_code)]
impl Aside01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside01 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(task_details).trigger_label("Open task details")
    }
}
