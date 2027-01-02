use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{FolderPlusIcon, PlusIcon, Trash2Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::controls::{RuleRow, card_look};
use super::parts::fields::{CUSTOMERS, Field, Rule};
use super::parts::query::{Query, ROOT};

fn group_look() -> Look {
    Look::new().flex().flex_col().gap_2()
}

fn nested_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.025))
        .ring(theme().hairline, theme().border)
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_lg)
        .p_2p5()
}

fn joiner_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_12()
        .w_11()
        .flex_shrink_0()
        .items_center()
        .text_xs()
        .line_height(rems(1.0))
        .max_sm(|look| look.h_8())
}

fn first_query() -> Query {
    let mut query = Query::new();
    query.add_rule(ROOT, Rule::with(Field::Orders, "is over", "20"));
    let group = query.add_group(ROOT, true);
    query.add_rule(group, Rule::with(Field::Town, "is", "Harbor Row"));
    query.add_rule(group, Rule::with(Field::Plan, "is", "Weekly"));
    query
}

fn join_segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All of these"),
        Segment::new("any", "Any of these"),
    ]
}

fn join_value_of(takes_any: bool) -> String {
    if takes_any {
        return "any".to_string();
    }
    "all".to_string()
}

fn result_text_of(count: usize) -> String {
    let total = CUSTOMERS.len();
    format!("{count} of {total} customers")
}

struct GroupHead {
    key: Key,
    id: usize,
    query: Signal<Query>,
}

component!(GroupHead);

impl GroupHead {
    #[track_caller]
    pub fn new(query: Signal<Query>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            query,
        }
    }

    pub fn id(mut self, id: usize) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for GroupHead {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, query, .. } = self;

        let set_join = {
            let id = id.clone();
            let query = query.clone();
            move |next: String| query.write().set_takes_any(id, next == "any")
        };
        div()
            .look(Look::new().flex().items_center().justify_between().gap_2())
            .child(
                Segments::new()
                    .label("How the rules join")
                    .value(join_value_of(query.read().takes_any(id)))
                    .segments(join_segments())
                    .on_value_change(set_join),
            )
            .when(id != ROOT, |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Icon)
                        .aria_label("Remove this group")
                        .on_click(move |_| query.write().remove(id))
                        .child(Trash2Icon::new()),
                )
            })
    }
}

struct GroupFoot {
    key: Key,
    id: usize,
    query: Signal<Query>,
}

component!(GroupFoot);

impl GroupFoot {
    #[track_caller]
    pub fn new(query: Signal<Query>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            query,
        }
    }

    pub fn id(mut self, id: usize) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for GroupFoot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, query, .. } = self;

        let add_group = {
            let id = id.clone();
            let query = query.clone();
            move |_: ClickEvent| {
                let mut query = query.write();
                let group = query.add_group(id, true);
                query.add_rule(group, Rule::new(Field::Town));
            }
        };
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_1())
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let id = id.clone();
                        let query = query.clone();
                        move |_| query.write().add_rule(id, Rule::new(Field::Town))
                    })
                    .child(PlusIcon::new())
                    .child("Rule"),
            )
            .when(query.read().can_nest(id), |parent| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .on_click(add_group)
                        .child(FolderPlusIcon::new())
                        .child("Group"),
                )
            })
    }
}

struct InnerGroup {
    key: Key,
    id: usize,
    query: Signal<Query>,
}

component!(InnerGroup);

impl InnerGroup {
    #[track_caller]
    pub fn new(query: Signal<Query>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            query,
        }
    }

    pub fn id(mut self, id: usize) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for InnerGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, query, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_start()
                    .gap_2()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .max_sm(|look| look.flex_col().items_stretch().gap_0())
                    .starting(|look| look.opacity(0.0)),
            )
            .child(div().look(joiner_look()).child(query.read().joiner_of(id)))
            .child(
                div()
                    .look(cn([group_look(), nested_look()]))
                    .role(Role::Group)
                    .aria_label("Group of rules")
                    .child(GroupHead::new(query).id(id))
                    .children(query.read().children_of(id).into_iter().map(|child| {
                        div().id(child).map(|parent| {
                            if query.read().is_group(child) {
                                return parent.child(LeafGroup::new(query).id(child));
                            }
                            parent.child(RuleRow::new(query).id(child))
                        })
                    }))
                    .child(GroupFoot::new(query).id(id)),
            )
    }
}

struct LeafGroup {
    key: Key,
    id: usize,
    query: Signal<Query>,
}

component!(LeafGroup);

impl LeafGroup {
    #[track_caller]
    pub fn new(query: Signal<Query>) -> Self {
        Self {
            key: Key::here(),
            id: 0,
            query,
        }
    }

    pub fn id(mut self, id: usize) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for LeafGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, query, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_start()
                    .gap_2()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .max_sm(|look| look.flex_col().items_stretch().gap_0())
                    .starting(|look| look.opacity(0.0)),
            )
            .child(div().look(joiner_look()).child(query.read().joiner_of(id)))
            .child(
                div()
                    .look(cn([group_look(), nested_look()]))
                    .role(Role::Group)
                    .aria_label("Inner group of rules")
                    .child(GroupHead::new(query).id(id))
                    .children(
                        query
                            .read()
                            .children_of(id)
                            .into_iter()
                            .map(|child| RuleRow::new(query).key(child).id(child)),
                    )
                    .child(GroupFoot::new(query).id(id)),
            )
    }
}

pub struct QueryBuilder01 {
    key: Key,
}

component!(QueryBuilder01);
ndekoui_gpui::default_new!(QueryBuilder01);

#[allow(dead_code)]
impl QueryBuilder01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for QueryBuilder01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = use_signal(window, cx, first_query);
        div()
            .look(cn([card_look(), Look::new().max_w(rems(42.0))]))
            .role(Role::Region)
            .aria_label("Find customers")
            .child(
                div()
                    .look(cn([group_look(), Look::new().p_4()]))
                    .child(GroupHead::new(query).id(ROOT))
                    .children(query.read().children_of(ROOT).into_iter().map(|child| {
                        div().id(child).map(|parent| {
                            if query.read().is_group(child) {
                                return parent.child(InnerGroup::new(query).id(child));
                            }
                            parent.child(RuleRow::new(query).id(child))
                        })
                    }))
                    .when(query.read().is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .py_4()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child("No rule yet, so every customer matches."),
                        )
                    })
                    .child(GroupFoot::new(query).id(ROOT)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .px_4()
                            .py_3(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .role(Role::Status)
                                    .child(result_text_of(query.read().matching().len())),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .disabled(query.read().is_empty())
                                            .on_click({
                                                let query = query.clone();
                                                move |_| query.write().clear()
                                            })
                                            .child("Clear"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Sm)
                                            .on_click({
                                                let query = query.clone();
                                                move |_| query.set(first_query())
                                            })
                                            .child("Start again"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(query.read().text()),
                    ),
            )
    }
}
