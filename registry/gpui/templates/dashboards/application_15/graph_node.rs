use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{GraphNode, NodeKind, account_of, contact_of, spoken_node_of};
use super::graph_layouts::Place;

/// A node stands on the middle of its place, and stays hidden until it has one.
fn place_look_of(place: Option<Place>, kind: NodeKind) -> Look {
    let Some(place) = place else {
        return Look::new().left_0().top_0().invisible();
    };
    let half = match kind {
        NodeKind::Account => 18.0,
        NodeKind::Contact => 16.0,
    };
    let left = place.x - half;
    let top = place.y - half;
    Look::new().left(px(left as f32)).top(px(top as f32))
}

fn node_look() -> Look {
    Look::new()
        .absolute()
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .transition(
            Moves::OPACITY | Moves::SHADOW | Moves::MOVE | Moves::COLORS,
            150,
            Curve::OutStrong,
        )
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().card)
        })
        .active(|look| look.scale(0.94))
}

fn selected_ring_look() -> Look {
    Look::new()
        .ring(px(2.0), theme().primary)
        .ring_offset(px(2.0), theme().card)
}

fn shape_of(kind: NodeKind) -> Look {
    match kind {
        NodeKind::Account => Look::new().size_9().rounded(theme().radius_lg),
        NodeKind::Contact => Look::new().size_8().rounded_full(),
    }
}

fn selected_look_of(is_selected: bool) -> Look {
    if is_selected {
        return selected_ring_look();
    }
    Look::new()
}

fn dimmed_look_of(is_dimmed: bool) -> Look {
    if is_dimmed {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

struct Face {
    key: Key,
    node: GraphNode,
}

component!(Face);

impl Face {
    #[track_caller]
    pub fn new(node: GraphNode) -> Self {
        Self {
            key: Key::here(),
            node,
        }
    }
}

impl RenderOnce for Face {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { node, .. } = self;

        if node.kind == NodeKind::Account {
            let account = account_of(node.id);
            return CompanyMark::new()
                .seed(account.name)
                .size(CompanyMarkSize::Lg)
                .into_any_element();
        }
        let contact = contact_of(node.id);
        let name = contact.map_or(node.id, |contact| contact.name);
        Avatar::new()
            .look(Look::new().size_6())
            .seed(name)
            .into_any_element()
    }
}

pub struct GraphNodeButton {
    key: Key,
    node: GraphNode,
    place: Option<Place>,
    is_selected: bool,
    is_dimmed: bool,
    is_pressed: bool,
    tab_index: i32,
    on_select: EventHandler<&'static str>,
    on_preview: EventHandler<Option<&'static str>>,
    on_focus_node: EventHandler<&'static str>,
}

component!(GraphNodeButton);

#[allow(dead_code)]
impl GraphNodeButton {
    #[track_caller]
    pub fn new(node: GraphNode) -> Self {
        Self {
            key: Key::here(),
            node,
            place: None,
            is_selected: false,
            is_dimmed: false,
            is_pressed: false,
            tab_index: 0,
            on_select: Callback::new(|_| {}),
            on_preview: Callback::new(|_| {}),
            on_focus_node: Callback::new(|_| {}),
        }
    }

    pub fn place(mut self, place: Option<Place>) -> Self {
        self.place = place;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn is_dimmed(mut self, is_dimmed: bool) -> Self {
        self.is_dimmed = is_dimmed;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn tab_index(mut self, tab_index: i32) -> Self {
        self.tab_index = tab_index;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_preview(mut self, on_preview: impl Fn(Option<&'static str>) + 'static) -> Self {
        self.on_preview = Callback::new(on_preview);
        self
    }

    pub fn on_focus_node(mut self, on_focus_node: impl Fn(&'static str) + 'static) -> Self {
        self.on_focus_node = Callback::new(on_focus_node);
        self
    }
}

impl RenderOnce for GraphNodeButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            node,
            place,
            is_selected,
            is_dimmed,
            is_pressed,
            tab_index,
            on_select,
            on_preview,
            on_focus_node,
            ..
        } = self;

        let id = node.id;
        let label = spoken_node_of(id);
        let looks = cn([
            node_look(),
            shape_of(node.kind),
            selected_look_of(is_selected),
            dimmed_look_of(is_dimmed),
            pressed_quiet_of(is_pressed),
        ]);
        let focus_node = {
            let on_preview = on_preview.clone();
            move |_| {
                on_focus_node.call(id);
                on_preview.call(Some(id));
            }
        };
        html::button()
            .look(cn([looks, place_look_of(place, node.kind)]))
            .data(format!("node={id}"), true)
            .aria_label(label)
            .aria_pressed(is_selected)
            .tabindex(tab_index)
            .on_click(move |_| on_select.call(id))
            .on_pointer_enter({
                let on_preview = on_preview.clone();
                move |_| on_preview.call(Some(id))
            })
            .on_pointer_leave({
                let on_preview = on_preview.clone();
                move |_| on_preview.call(None)
            })
            .on_focus(focus_node)
            .on_blur(move |_| on_preview.call(None))
            .child(Face::new(node))
    }
}
