use gpui::{Bounds, KeyDownEvent, Pixels, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{ACCOUNTS, CONTACTS, GRAPH_NODES, contact_of, contacts_of, details_of};
use super::graph_engine::{GraphPlan, graph_lines, use_graph_motion};
use super::graph_layouts::{LAYOUT_OPTIONS, LayoutId, StageBox};
use super::graph_node::GraphNodeButton;
use super::roving::roving_target_of;

fn group_of(id: Option<&'static str>) -> Option<Vec<&'static str>> {
    let id = id?;
    let contact = contact_of(id);
    if let Some(contact) = contact {
        return Some(vec![contact.id, contact.account_id]);
    }
    let members = contacts_of(id);
    let member_ids = members.iter().map(|member| member.id);
    let mut group = vec![id];
    group.extend(member_ids);
    Some(group)
}

fn is_dimmed_in(group: &Option<Vec<&'static str>>, id: &str) -> bool {
    let Some(group) = group else {
        return false;
    };
    !group.contains(&id)
}

fn tab_index_of(id: &str, owner: &str) -> i32 {
    if id == owner {
        return 0;
    }
    -1
}

fn layout_segments() -> Vec<Segment> {
    let segments = LAYOUT_OPTIONS
        .iter()
        .map(|option| Segment::new(option.value.value(), option.label));
    segments.collect()
}

fn layout_of_value(value: &str) -> Option<LayoutId> {
    let option = LAYOUT_OPTIONS
        .iter()
        .find(|candidate| candidate.value.value() == value)?;
    Some(option.value)
}

fn is_node_pressed(pressed: Option<&str>, id: &str) -> bool {
    let press = format!("node-{id}");
    pressed == Some(press.as_str())
}

fn index_of_node(id: &str) -> Option<usize> {
    GRAPH_NODES.iter().position(|node| node.id == id)
}

fn stage_of(bounds: Bounds<Pixels>) -> Option<StageBox> {
    let stage = StageBox {
        width: f64::from(bounds.size.width),
        height: f64::from(bounds.size.height),
    };
    let has_room = stage.width > 0.0 && stage.height > 0.0;
    has_room.then_some(stage)
}

struct Caption {
    key: Key,
    shown_id: Option<&'static str>,
}

component!(Caption);

impl Caption {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            shown_id: None,
        }
    }

    pub fn shown_id(mut self, shown_id: Option<&'static str>) -> Self {
        self.shown_id = shown_id;
        self
    }
}

impl RenderOnce for Caption {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shown_id, .. } = self;

        let details = shown_id.and_then(details_of);
        div()
            .look(Look::new().flex().min_h_11().items_center().px_1())
            .map(|parent| {
                if let Some(details) = details {
                    return parent.child(
                        Swap::new()
                            .look(Look::new().min_w_0())
                            .swap_key(details.id)
                            .content(move || {
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .line_height(relative(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(details.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(details.meta.clone()),
                                    )
                            }),
                    );
                }
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child("Select an account or a person to see who they work with"),
                )
            })
    }
}

pub struct AccountGraph {
    key: Key,
    layout: LayoutId,
    selected_id: Option<&'static str>,
    pressed: Option<&'static str>,
    is_active: bool,
    on_layout_change: EventHandler<LayoutId>,
    on_select: EventHandler<&'static str>,
    on_clear: EventHandler<()>,
}

component!(AccountGraph);

#[allow(dead_code)]
impl AccountGraph {
    #[track_caller]
    pub fn new(layout: LayoutId) -> Self {
        Self {
            key: Key::here(),
            layout,
            selected_id: None,
            pressed: None,
            is_active: false,
            on_layout_change: Callback::new(|_| {}),
            on_select: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: Option<&'static str>) -> Self {
        self.selected_id = selected_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_layout_change(mut self, on_layout_change: impl Fn(LayoutId) + 'static) -> Self {
        self.on_layout_change = Callback::new(on_layout_change);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for AccountGraph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            layout,
            selected_id,
            pressed,
            is_active,
            on_layout_change,
            on_select,
            on_clear,
            ..
        } = self;

        let stage_box = use_box(window, cx);
        let preview_id = use_signal(window, cx, || None::<&'static str>);
        let focus_id = use_signal(window, cx, || None::<&'static str>);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_live = is_active && !should_reduce_motion();
        let group = group_of(selected_id);
        let first_id = GRAPH_NODES[0].id;
        let held = focus_id().or(selected_id);
        let owner = held.unwrap_or(first_id);
        let preview = preview_id();
        let shown_id = preview.or(selected_id);
        let stage = stage_box.get().and_then(stage_of);
        let plan = stage.map(|stage| GraphPlan {
            layout,
            stage,
            is_live,
        });
        let view = use_graph_motion(window, cx, layout, plan);
        let places = view.as_ref().map(|view| view.places.clone());
        let places = places.unwrap_or_default();
        let pick_layout = move |value: String| {
            let picked = layout_of_value(&value);
            if let Some(picked) = picked {
                on_layout_change.call(picked);
            }
        };
        let walk = {
            let selected_id = selected_id.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let has_selection = selected_id.is_some();
                let should_clear = is_escape && has_selection;
                if should_clear {
                    on_clear.call(());
                    return;
                }
                let current_id = *focus_id.peek();
                let Some(current_id) = current_id else {
                    return;
                };
                let Some(current) = index_of_node(current_id) else {
                    return;
                };
                let key = html::key_of(&event).to_string();
                let next = roving_target_of(&key, current, GRAPH_NODES.len());
                let Some(next) = next else {
                    return;
                };
                if next == current {
                    return;
                }
                prevent_default();
                let next_id = GRAPH_NODES[next].id;
                let selector = format!("[data-node=\"{next_id}\"]");
                page::focus_on(&selector);
            }
        };
        let accounts = count_of(ACCOUNTS.len(), "account", None);
        let contacts = count_of(CONTACTS.len(), "contact", None);
        html::tag()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .data("section=accounts", true)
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
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_40()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Accounts and contacts"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("{accounts} and {contacts}")),
                            ),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_full().at_container_named(
                                "page",
                                px(512.0),
                                |look| look.w_auto(),
                            ))
                            .value(layout.value())
                            .segments(layout_segments())
                            .on_value_change(pick_layout)
                            .label("Layout of the map")
                            .item_look(Look::new().px_2()),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .relative()
                            .h_72()
                            .overflow_hidden()
                            .rounded(theme().radius_lg)
                            .at_container_named("page", px(512.0), |look| look.h_80()),
                    )
                    .child(stage_box.probe())
                    .children(view.map(|view| graph_lines(view, selected_id, preview)))
                    .child(
                        html::tag()
                            .look(Look::new().absolute().inset_0())
                            .role(Role::Group)
                            .aria_label("Accounts and contacts. The arrow keys move between them")
                            .on_key_down(walk)
                            .children(GRAPH_NODES.iter().map(|node| {
                                GraphNodeButton::new(*node)
                                    .key(node.id)
                                    .place(places.get(node.id).copied())
                                    .is_selected(Some(node.id) == selected_id)
                                    .is_dimmed(is_dimmed_in(&group, node.id))
                                    .is_pressed(is_node_pressed(pressed, node.id))
                                    .tab_index(tab_index_of(node.id, owner))
                                    .on_select({
                                        let on_select = on_select.clone();
                                        move |event| on_select.call(event)
                                    })
                                    .on_preview(move |id: Option<&'static str>| preview_id.set(id))
                                    .on_focus_node(move |id: &'static str| focus_id.set(Some(id)))
                            })),
                    ),
            )
            .child(Caption::new().shown_id(shown_id))
    }
}
