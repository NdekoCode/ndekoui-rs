use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{GraphNode, NodeKind, account_of, contact_of, spoken_node_of};

/// The engine reveals a node once it knows where the node stands, so none is ever seen at the
/// corner.
const HIDDEN: &str = "visibility:hidden";

const NODE: &str = "absolute top-0 left-0 grid cursor-pointer place-items-center outline-none transition-[opacity,box-shadow,scale,background-color] duration-150 ease-(--ease-out-strong) hover:bg-foreground/[0.05] focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-card active:scale-[0.94]";

const SELECTED_RING: &str = "ring-2 ring-primary ring-offset-2 ring-offset-card";

fn shape_of(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Account => "size-9 rounded-lg",
        NodeKind::Contact => "size-8 rounded-full",
    }
}

fn selected_class_of(is_selected: bool) -> &'static str {
    if is_selected {
        return SELECTED_RING;
    }
    ""
}

fn dimmed_class_of(is_dimmed: bool) -> &'static str {
    if is_dimmed {
        return "opacity-40";
    }
    ""
}

/// The face of a node: an account's mark or a person's avatar.
#[component]
fn Face(node: GraphNode) -> Element {
    if node.kind == NodeKind::Account {
        let account = account_of(node.id);
        return rsx! {
            CompanyMark { seed: account.name, size: CompanyMarkSize::Lg }
        };
    }
    let contact = contact_of(node.id);
    let name = contact.map_or(node.id, |contact| contact.name);
    rsx! {
        Avatar { class: "size-6", seed: name }
    }
}

/// One account or person of the graph, a real button that the engine moves into place.
#[component]
pub fn GraphNodeButton(
    node: GraphNode,
    is_selected: bool,
    is_dimmed: bool,
    is_pressed: bool,
    tab_index: i32,
    on_select: EventHandler<&'static str>,
    on_preview: EventHandler<Option<&'static str>>,
    on_focus_node: EventHandler<&'static str>,
) -> Element {
    let id = node.id;
    let label = spoken_node_of(id);
    let classes = cn(&[
        NODE,
        shape_of(node.kind),
        selected_class_of(is_selected),
        dimmed_class_of(is_dimmed),
        pressed_quiet_of(is_pressed),
    ]);
    let focus_node = move |_| {
        on_focus_node.call(id);
        on_preview.call(Some(id));
    };
    rsx! {
        button {
            r#type: "button",
            "data-node": id,
            aria_label: label,
            aria_pressed: "{is_selected}",
            tabindex: "{tab_index}",
            style: HIDDEN,
            onclick: move |_| on_select.call(id),
            onpointerenter: move |_| on_preview.call(Some(id)),
            onpointerleave: move |_| on_preview.call(None),
            onfocus: focus_node,
            onblur: move |_| on_preview.call(None),
            class: classes,
            Face { node }
        }
    }
}
