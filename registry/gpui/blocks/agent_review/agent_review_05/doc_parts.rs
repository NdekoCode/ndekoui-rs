use gpui::{Pixels, Point, Role, point};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, MousePointerIcon, XIcon};
use ndekoui_gpui::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{format_cost, series_color_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{
    AgentId, COMMENT, ChangeId, DocAgent, Paragraph, ParagraphId, Segment, agent_of, change_of,
};
use super::session::{
    ChangeStatus, CommentStatus, Decision, DocState, Pointer, TYPE_TICK_MS, change_status_of,
};

/// The page the pointers move over.
pub const PAGE_PLACE: &str = "shared-document";

const POINTER_DROP: Pixels = px(18.0);

fn paragraph_name_of(id: ParagraphId) -> String {
    format!("paragraph={}", id.key())
}

fn insert_look() -> Look {
    Look::new().rounded(px(3.0)).underline().text_decoration_2()
}

fn accepted_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.0))
        .rounded(px(3.0))
        .transition(Moves::COLORS, 1000, Curve::Out)
        .starting(|look| look.bg(theme().success.opacity(0.25)))
}

fn decision_tray_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .ml_1p5()
        .flex()
        .items_center()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .p_0p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::OPACITY, 300, Curve::Default)
        .dark(|look| look.bg(theme().foreground.opacity(0.08)))
        .starting(|look| look.opacity(0.0))
}

fn decision_button_look() -> Look {
    Look::new()
        .flex()
        .size_5()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .active(|look| look.scale(0.97))
}

fn pointer_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .left_0()
        .z(10)
        .flex()
        .items_start()
        .transition(Moves::MOVE | Moves::OPACITY, 700, Curve::InOutStrong)
        .motion_reduce(|look| look.no_transition())
}

const COMMENT_KEY: &str = "comment";

fn gem_style_of(agent: &DocAgent) -> Look {
    let color = series_color_of(agent.series);
    Look::new().var("gem", color)
}

fn insert_style_of(agent: &DocAgent) -> Look {
    let color = series_color_of(agent.series);
    Look::new()
        .text_decoration_color(color)
        .bg(color.opacity(0.14))
}

pub struct AgentTile {
    key: Key,
    agent: &'static DocAgent,
}

component!(AgentTile);

#[allow(dead_code)]
impl AgentTile {
    #[track_caller]
    pub fn new(agent: &'static DocAgent) -> Self {
        Self {
            key: Key::here(),
            agent,
        }
    }
}

impl RenderOnce for AgentTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent, .. } = self;

        let color = series_color_of(agent.series);

        MeshTile::new()
            .look(Look::new().size_6().rounded(theme().radius_md))
            .seed(agent.name)
            .color(color)
    }
}

fn typed_of(text: &str, count: usize) -> String {
    let typed = text.chars().take(count);
    typed.collect()
}

struct TypedInsert {
    key: Key,
    text: &'static str,
    agent: &'static DocAgent,
    is_active: bool,
}

roots!(TypedInsert);

impl TypedInsert {
    #[track_caller]
    pub fn new(agent: &'static DocAgent) -> Self {
        Self {
            key: Key::here(),
            text: "",
            agent,
            is_active: false,
        }
    }

    pub fn text(mut self, text: &'static str) -> Self {
        self.text = text;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderRoots for TypedInsert {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            text,
            agent,
            is_active,
            ..
        } = self;

        let count = use_revealed_count(window, cx, text.len(), is_active, TYPE_TICK_MS, 1);
        let typed = typed_of(text, count);

        Roots::new()
            .children(html::words(
                &typed,
                cn([insert_style_of(agent), insert_look()]),
            ))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.6))
                            .ml_px()
                            .using(|look, vars| look.h(vars.em(1.0)).w(px(2.0)))
                            .animate(Animation::Pulse)
                            .rounded_full(),
                    )
                    .data("aria-hidden", true),
            )
    }
}

fn pressed_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.9).bg(theme().success.opacity(0.25));
    }
    Look::new()
}

fn is_accept_of(pressed: Option<&'static str>, id: ChangeId) -> bool {
    let Some(control) = pressed else {
        return false;
    };
    control.strip_prefix("accept-") == Some(id.key())
}

#[derive(Clone, PartialEq)]
pub struct ChangeHandlers {
    pub state: DocState,
    pub pressed: Option<&'static str>,
    pub is_active: bool,
    pub on_decide: EventHandler<(ChangeId, Decision)>,
}

fn is_original_of(status: ChangeStatus) -> bool {
    let is_hidden = status == ChangeStatus::Hidden;
    let is_rejected = status == ChangeStatus::Rejected;
    is_hidden || is_rejected
}

struct TrackedChangeView {
    key: Key,
    id: ChangeId,
    handlers: ChangeHandlers,
}

roots!(TrackedChangeView);

impl TrackedChangeView {
    #[track_caller]
    pub fn new(id: ChangeId, handlers: ChangeHandlers) -> Self {
        Self {
            key: Key::here(),
            id,
            handlers,
        }
    }
}

impl RenderRoots for TrackedChangeView {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { id, handlers, .. } = self;

        let change = change_of(id);
        let agent = agent_of(change.author);
        let status = change_status_of(&handlers.state, id);
        if is_original_of(status) {
            return Roots::new().child(change.removed);
        }
        if status == ChangeStatus::Accepted {
            return Roots::new().children(html::words(change.inserted, accepted_look()));
        }
        let has_removal = !change.removed.is_empty();
        let is_typing = status == ChangeStatus::Typing;
        let is_pending = status == ChangeStatus::Pending;
        let is_pressed = is_accept_of(handlers.pressed, id);
        let accept_look = cn([
            decision_button_look(),
            Look::new()
                .text_color(theme().success_foreground)
                .hover(|look| look.bg(theme().success.opacity(0.15))),
            pressed_of(is_pressed),
        ]);
        let reject_look = cn([
            decision_button_look(),
            Look::new()
                .text_color(theme().destructive_ink)
                .hover(|look| look.bg(theme().destructive.opacity(0.1))),
        ]);
        let on_decide = handlers.on_decide.clone();

        Roots::new()
            .when(has_removal, |parent| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().line_through(),
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_decoration_color(theme().foreground.opacity(0.4)),
                        ]))
                        .child(change.removed),
                )
            })
            .when(has_removal, |parent| parent.child(" "))
            .when(is_typing, |parent| {
                parent.children(
                    TypedInsert::new(agent)
                        .text(change.inserted)
                        .is_active(handlers.is_active)
                        .roots(window, cx),
                )
            })
            .when(is_pending, |parent| {
                parent
                    .children(html::words(
                        change.inserted,
                        cn([insert_style_of(agent), insert_look()]),
                    ))
                    .child(
                        div()
                            .look(decision_tray_look())
                            .child(
                                html::button()
                                    .look(accept_look)
                                    .aria_label(format!(
                                        "Accept the suggestion by {}: {}",
                                        agent.name, change.summary
                                    ))
                                    .on_click({
                                        let id = id.clone();
                                        let on_decide = on_decide.clone();
                                        move |_| on_decide.call((id, Decision::Accepted))
                                    })
                                    .child(CheckIcon::new().look(Look::new().size_3p5())),
                            )
                            .child(
                                html::button()
                                    .look(reject_look)
                                    .aria_label(format!(
                                        "Reject the suggestion by {}: {}",
                                        agent.name, change.summary
                                    ))
                                    .on_click(move |_| on_decide.call((id, Decision::Rejected)))
                                    .child(XIcon::new().look(Look::new().size_3p5())),
                            ),
                    )
            })
    }
}

struct SegmentView {
    key: Key,
    segment: Segment,
    handlers: ChangeHandlers,
}

roots!(SegmentView);

impl SegmentView {
    #[track_caller]
    pub fn new(segment: Segment, handlers: ChangeHandlers) -> Self {
        Self {
            key: Key::here(),
            segment,
            handlers,
        }
    }
}

impl RenderRoots for SegmentView {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            segment, handlers, ..
        } = self;

        match segment {
            Segment::Text(text) => Roots::new().child(text),
            Segment::Change(id) => TrackedChangeView::new(id, handlers).roots(window, cx),
        }
    }
}

struct TypingDots {
    key: Key,
    name: &'static str,
}

component!(TypingDots);

impl TypingDots {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: "",
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }
}

impl RenderOnce for TypingDots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        div()
            .look(Look::new().flex().h_5().items_center().gap_1())
            .role(Role::Status)
            .child(
                div()
                    .look(Look::new().sr_only())
                    .child(format!("{name} is writing a comment")),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full()
                        .animation_delay(160),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_1p5()
                        .animate(Animation::Pulse)
                        .rounded_full()
                        .animation_delay(320),
                ),
            )
    }
}

struct CommentCard {
    key: Key,
    status: CommentStatus,
    presence: PresenceRow,
    on_resolve: EventHandler<()>,
}

component!(CommentCard);

impl CommentCard {
    #[track_caller]
    pub fn new(status: CommentStatus, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            on_resolve: Callback::new(|_| {}),
        }
    }

    pub fn on_resolve(mut self, on_resolve: impl Fn(()) + 'static) -> Self {
        self.on_resolve = Callback::new(on_resolve);
        self
    }
}

impl RenderOnce for CommentCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            on_resolve,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let agent = agent_of(COMMENT.author);
        let is_typing = status == CommentStatus::Typing;
        let is_posted = status == CommentStatus::Posted;

        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .role(Role::Complementary)
            .aria_label(format!("Comment by {}", agent.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .mt_2()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .rounded(theme().radius_lg)
                            .p_2p5()
                            .at_container(px(768.0), |look| look.mt_0()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(AgentTile::new(agent))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(agent.name),
                            ),
                    )
                    .when(is_typing, |parent| {
                        parent.child(TypingDots::new().name(agent.name))
                    })
                    .when(is_posted, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .line_height(relative(1.375))
                                        .transition(Moves::OPACITY, 300, Curve::Default)
                                        .starting(|look| look.opacity(0.0)),
                                )
                                .child(COMMENT.text),
                        )
                    })
                    .when(is_posted, |parent| {
                        parent.child(
                            Button::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .ml_neg_1p5()
                                        .w_fit(),
                                )
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_resolve.call(()))
                                .child("Resolve"),
                        )
                    }),
            )
            .carried(presence)
    }
}

fn comment_items_of(status: CommentStatus) -> Vec<CommentStatus> {
    let is_typing = status == CommentStatus::Typing;
    let is_posted = status == CommentStatus::Posted;
    let is_shown = is_typing || is_posted;
    if !is_shown {
        return Vec::new();
    }
    vec![status]
}

struct MarginComment {
    key: Key,
    status: CommentStatus,
    on_resolve: EventHandler<()>,
}

roots!(MarginComment);

impl MarginComment {
    #[track_caller]
    pub fn new(status: CommentStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            on_resolve: Callback::new(|_| {}),
        }
    }

    pub fn on_resolve(mut self, on_resolve: impl Fn(()) + 'static) -> Self {
        self.on_resolve = Callback::new(on_resolve);
        self
    }
}

impl RenderRoots for MarginComment {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            status, on_resolve, ..
        } = self;

        let items = comment_items_of(status);
        let list = use_presence_list(
            window,
            cx,
            &items,
            |_: &CommentStatus| COMMENT_KEY,
            PresenceMode::Sync,
        );
        let rows = list.rows();

        Roots::new().children(rows.into_iter().map(|row| {
            CommentCard::new(row.item, row.presence)
                .key(row.key)
                .on_resolve({
                    let on_resolve = on_resolve.clone();
                    move |event| on_resolve.call(event)
                })
        }))
    }
}

pub struct ParagraphRow {
    key: Key,
    paragraph: &'static Paragraph,
    comment: CommentStatus,
    on_resolve_comment: EventHandler<()>,
    handlers: ChangeHandlers,
}

component!(ParagraphRow);

#[allow(dead_code)]
impl ParagraphRow {
    #[track_caller]
    pub fn new(
        paragraph: &'static Paragraph,
        comment: CommentStatus,
        handlers: ChangeHandlers,
    ) -> Self {
        Self {
            key: Key::here(),
            paragraph,
            comment,
            on_resolve_comment: Callback::new(|_| {}),
            handlers,
        }
    }

    pub fn on_resolve_comment(mut self, on_resolve_comment: impl Fn(()) + 'static) -> Self {
        self.on_resolve_comment = Callback::new(on_resolve_comment);
        self
    }
}

impl RenderOnce for ParagraphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            paragraph,
            comment,
            on_resolve_comment,
            handlers,
            ..
        } = self;

        let has_comment = COMMENT.paragraph == paragraph.id;
        let segments = paragraph.segments.iter().enumerate();

        div()
            .look(
                Look::new()
                    .grid()
                    .gap_x_6()
                    .at_container(px(768.0), |look| {
                        look.grid_columns(&[Track::Fr(1.0), Track::Rem(14.0)])
                    }),
            )
            .child(page::name_place(paragraph_name_of(paragraph.id)))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(paragraph.heading),
                    )
                    .child(
                        div()
                            .look(Look::new().text_sm().line_height(rems(1.75)))
                            .children(segments.flat_map(|(index, segment)| {
                                SegmentView::new(*segment, handlers.clone())
                                    .key(index)
                                    .roots(window, cx)
                            })),
                    ),
            )
            .child(div().when(has_comment, |parent| {
                parent.children(
                    MarginComment::new(comment)
                        .on_resolve(move |event| on_resolve_comment.call(event))
                        .roots(window, cx),
                )
            }))
    }
}

fn idle_tone_of(is_idle: bool) -> Look {
    if is_idle {
        return Look::new().opacity(0.0);
    }
    Look::new().opacity(1.0)
}

pub struct AgentPointer {
    key: Key,
    agent: &'static DocAgent,
    pointer: Pointer,
}

component!(AgentPointer);

#[allow(dead_code)]
impl AgentPointer {
    #[track_caller]
    pub fn new(agent: &'static DocAgent, pointer: Pointer) -> Self {
        Self {
            key: Key::here(),
            agent,
            pointer,
        }
    }
}

impl RenderOnce for AgentPointer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { agent, pointer, .. } = self;

        let is_idle = pointer.target.is_none();
        let color = series_color_of(agent.series);
        let name = pointer.target.map(paragraph_name_of).unwrap_or_default();
        let place = page::use_place_in(window, cx, &name, PAGE_PLACE);
        let last = use_hook(window, cx, || CopyValue::new(Point::<Pixels>::default()));
        if let Some(place) = place {
            let x = place.left() + place.size.width * reach_of(agent.id);
            let y = place.top() + POINTER_DROP;
            last.set(point(x, y));
        }
        let spot = *last.peek();
        let looks = cn([
            pointer_look(),
            idle_tone_of(is_idle),
            Look::new().translate(spot.x, spot.y),
        ]);
        let cost = format_cost(pointer.spend_usd);

        div()
            .look(looks)
            .data("aria-hidden", true)
            .child(
                MousePointerIcon::new().look(cn([
                    Look::new()
                        .size_4()
                        .using(|look, vars| look.fill(vars.current())),
                    Look::new().text_color(color),
                ])),
            )
            .child(
                div()
                    .look(cn([
                        gem_style_of(agent),
                        Look::new()
                            .using(|look, vars| {
                                look.gem_plate(vars.color_or("gem", vars.current()))
                            })
                            .mt_3()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .rounded_full()
                            .px_2()
                            .py_0p5()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::MEDIUM)
                            .whitespace_nowrap(),
                    ]))
                    .child(agent.name)
                    .child(div().look(Look::new().opacity(0.8)).child(pointer.action))
                    .child(div().look(Look::new().tabular()).child(cost)),
            )
    }
}

fn reach_of(agent: AgentId) -> f32 {
    match agent {
        AgentId::Writer => 0.42,
        AgentId::Reviewer => 0.12,
    }
}
