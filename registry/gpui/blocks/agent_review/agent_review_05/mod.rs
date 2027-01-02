pub mod data;
pub mod doc_parts;
pub mod session;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{
    AGENT_ORDER, AgentId, CHANGE_ORDER, COMMENT, ChangeId, DOC_TITLE, DocAgent, PARAGRAPHS,
    agent_of, change_of,
};
use self::doc_parts::{AgentPointer, AgentTile, ChangeHandlers, PAGE_PLACE, ParagraphRow};
use self::session::{
    ChangeStatus, CommentStatus, Decision, DocAction, DocState, DocView, LOOP_AFTER_MS,
    change_status_of, initial, pending_count_of, pointer_of, reducer, resting, script,
};

const EMPTY_TABLE: &str =
    "No change yet. Suggestions and comments are listed here as the agents make them.";

fn view_segments() -> Vec<Segment> {
    vec![Segment::new("doc", "Doc"), Segment::new("table", "Table")]
}

fn view_of(value: &str) -> DocView {
    if value == "table" {
        return DocView::Table;
    }
    DocView::Doc
}

fn change_word_of(status: ChangeStatus) -> &'static str {
    match status {
        ChangeStatus::Hidden => "Not started",
        ChangeStatus::Typing => "Being written",
        ChangeStatus::Pending => "Suggested",
        ChangeStatus::Accepted => "Accepted",
        ChangeStatus::Rejected => "Rejected",
    }
}

fn change_variant_of(status: ChangeStatus) -> BadgeVariant {
    match status {
        ChangeStatus::Pending => BadgeVariant::Warning,
        ChangeStatus::Accepted => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn comment_word_of(status: CommentStatus) -> &'static str {
    match status {
        CommentStatus::Hidden => "Not started",
        CommentStatus::Typing => "Being written",
        CommentStatus::Posted => "Open",
        CommentStatus::Resolved => "Resolved",
    }
}

fn comment_variant_of(status: CommentStatus) -> BadgeVariant {
    match status {
        CommentStatus::Posted => BadgeVariant::Warning,
        CommentStatus::Resolved => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn pending_phrase_of(count: usize) -> String {
    if count == 0 {
        return String::from("No suggestion to decide");
    }
    if count == 1 {
        return String::from("1 suggestion to decide");
    }
    format!("{count} suggestions to decide")
}

fn pointers_hidden_of(view: DocView) -> Look {
    if view == DocView::Table {
        return Look::new().hidden();
    }
    Look::new()
}

#[derive(Clone, Copy, PartialEq)]
struct TableRow {
    key: &'static str,
    summary: &'static str,
    author: AgentId,
    kind: &'static str,
    word: &'static str,
    variant: BadgeVariant,
}

fn rows_of(state: &DocState) -> Vec<TableRow> {
    let mut rows = Vec::new();
    for id in CHANGE_ORDER {
        let status = change_status_of(state, id);
        if status == ChangeStatus::Hidden {
            continue;
        }
        let change = change_of(id);
        rows.push(TableRow {
            key: id.key(),
            summary: change.summary,
            author: change.author,
            kind: "Edit",
            word: change_word_of(status),
            variant: change_variant_of(status),
        });
    }
    if state.comment != CommentStatus::Hidden {
        rows.push(TableRow {
            key: "comment",
            summary: COMMENT.summary,
            author: COMMENT.author,
            kind: "Comment",
            word: comment_word_of(state.comment),
            variant: comment_variant_of(state.comment),
        });
    }
    rows
}

struct ChangeRow {
    key: Key,
    row: TableRow,
}

component!(ChangeRow);

impl ChangeRow {
    #[track_caller]
    pub fn new(row: TableRow) -> Self {
        Self {
            key: Key::here(),
            row,
        }
    }
}

impl RenderOnce for ChangeRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, .. } = self;

        let agent = agent_of(row.author);

        html::table_row()
            .look(Look::new().hairline_t().border_color(theme().border))
            .child(
                html::table_cell().look(Look::new().py_2p5().pr_3()).child(
                    div()
                        .look(Look::new().flex().flex_col().line_height(relative(1.375)))
                        .child(row.summary)
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(row.kind),
                        ),
                ),
            )
            .child(
                html::table_cell().look(Look::new().py_2p5().pr_3()).child(
                    div()
                        .look(Look::new().flex().items_center().gap_2())
                        .child(AgentTile::new(agent))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .hidden()
                                        .at_container(px(448.0), |look| look.block()),
                                )
                                .child(agent.name),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .sr_only()
                                        .at_container(px(448.0), |look| look.hidden()),
                                )
                                .child(agent.name),
                        ),
                ),
            )
            .child(
                html::table_cell()
                    .look(Look::new().py_2p5().text_right())
                    .child(
                        Badge::new()
                            .variant(row.variant)
                            .child(Swap::new().swap_key(row.word).content(move || row.word)),
                    ),
            )
    }
}

struct ChangeTable {
    key: Key,
    rows: Vec<TableRow>,
}

component!(ChangeTable);

impl ChangeTable {
    #[track_caller]
    pub fn new(rows: Vec<TableRow>) -> Self {
        Self {
            key: Key::here(),
            rows,
        }
    }
}

impl RenderOnce for ChangeTable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { rows, .. } = self;

        if rows.is_empty() {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .py_10()
                        .text_center()
                        .text_size(px(13.0)),
                )
                .child(EMPTY_TABLE)
                .into_any_element();
        }

        html::table()
            .look(Look::new().w_full().text_left().text_size(px(13.0)))
            .child(
                html::table_part().child(
                    html::table_row()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pb_2()
                                        .text_left()
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("Change"),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pb_2()
                                        .text_left()
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("Author"),
                        )
                        .child(
                            html::table_cell()
                                .look(
                                    Look::new()
                                        .pb_2()
                                        .text_right()
                                        .font_weight(FontWeight::NORMAL),
                                )
                                .child("State"),
                        ),
                ),
            )
            .child(
                html::table_part()
                    .children(rows.into_iter().map(|row| ChangeRow::new(row).key(row.key))),
            )
            .into_any_element()
    }
}

struct AgentLabel {
    key: Key,
    agent: &'static DocAgent,
    action: &'static str,
}

component!(AgentLabel);

impl AgentLabel {
    #[track_caller]
    pub fn new(agent: &'static DocAgent) -> Self {
        Self {
            key: Key::here(),
            agent,
            action: "",
        }
    }

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }
}

impl RenderOnce for AgentLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent, action, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .child(AgentTile::new(agent))
            .child(agent.name)
            .child(Swap::new().swap_key(action).content(move || action))
    }
}

pub struct AgentReview05 {
    key: Key,
}

component!(AgentReview05);
ndekoui_gpui::default_new!(AgentReview05);

#[allow(dead_code)]
impl AgentReview05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentReview05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
        let session = use_session(window, cx, config);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let pending_count = pending_count_of(&state);
        let pending_phrase = pending_phrase_of(pending_count);
        let pending_value = pending_count as f64;
        let has_no_pending = pending_count == 0;
        let message = spoken_unless(is_autoplaying, &pending_phrase).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_doc = state.view == DocView::Doc;
        let view_value = state.view.value().to_string();
        let decide = use_callback(window, cx, move |(id, decision): (ChangeId, Decision)| {
            session.act(DocAction::Decided(id, decision));
        });
        let resolve_comment = use_callback(window, cx, move |_: ()| {
            session.act(DocAction::Comment(CommentStatus::Resolved));
        });
        let change_view = move |value: String| {
            let next = view_of(&value);
            session.act(DocAction::View(next));
        };
        let is_accept_pressed = pressed == Some("accept-all");
        let accept_look = pressed_solid_of(is_accept_pressed);
        let pointers_look = pointers_hidden_of(state.view);
        let agents = AGENT_ORDER.map(agent_of);
        let handlers = ChangeHandlers {
            state: state.clone(),
            pressed,
            is_active: is_in_view,
            on_decide: decide,
        };

        ClockGate::new().is_active(is_in_view).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full()
                        .p_3()
                        .at_container(px(768.0), |look| look.p_8()),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(56.0))
                                .flex_col()
                                .gap_3(),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2(),
                                )
                                .child(
                                    Segments::new()
                                        .label("View")
                                        .value(view_value)
                                        .segments(view_segments())
                                        .on_value_change(change_view),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .min_w_40()
                                                .flex_1()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(
                                            WordRoll::new()
                                                .text(pending_phrase)
                                                .value(pending_value),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay(move |_| session.restart())
                                        .label("Replay the edits"),
                                )
                                .child(
                                    Button::new()
                                        .look(accept_look)
                                        .r#type("button")
                                        .size(ButtonSize::Sm)
                                        .disabled(has_no_pending)
                                        .on_click(move |_| session.act(DocAction::AcceptAll))
                                        .child("Accept all"),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().card)
                                        .ring(theme().hairline, theme().border)
                                        .relative()
                                        .flex()
                                        .min_h(rems(26.0))
                                        .flex_col()
                                        .gap_6()
                                        .rounded(theme().radius_xl)
                                        .p_5()
                                        .shadow_css(&[BoxShadow::new(
                                            px(0.0),
                                            px(1.0),
                                            black().opacity(0.04),
                                        )
                                        .blur_radius(px(2.0))])
                                        .at_container(px(768.0), |look| look.p_10())
                                        .dark(|look| look.bg(theme().foreground.opacity(0.03))),
                                )
                                .role(Role::Article)
                                .aria_label(DOC_TITLE)
                                .child(page::name_place(PAGE_PLACE))
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_2xl()
                                                        .line_height(rems(2.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child(DOC_TITLE),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_x_4()
                                                        .gap_y_1(),
                                                )
                                                .role(Role::List)
                                                .aria_label("Agents in this document")
                                                .children(agents.into_iter().map(|agent| {
                                                    AgentLabel::new(agent)
                                                        .key(agent.name)
                                                        .action(pointer_of(&state, agent.id).action)
                                                }))
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child("Illustrative spend"),
                                                ),
                                        ),
                                )
                                .when(is_doc, |parent| {
                                    parent.children(PARAGRAPHS.iter().map(|paragraph| {
                                        ParagraphRow::new(
                                            paragraph,
                                            state.comment,
                                            handlers.clone(),
                                        )
                                        .key(paragraph.heading)
                                        .on_resolve_comment({
                                            let resolve_comment = resolve_comment.clone();
                                            move |event| resolve_comment.call(event)
                                        })
                                    }))
                                })
                                .when(!is_doc, |parent| {
                                    parent.child(ChangeTable::new(rows_of(&state)))
                                })
                                .child(div().look(pointers_look).children(agents.into_iter().map(
                                    |agent| {
                                        AgentPointer::new(agent, pointer_of(&state, agent.id))
                                            .key(agent.name)
                                    },
                                ))),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
