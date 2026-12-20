use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;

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

fn face_of(node: &GraphNode) -> AnyView {
    if node.kind == NodeKind::Account {
        let account = account_of(node.id);
        return view! { <CompanyMark seed=account.name size=CompanyMarkSize::Lg /> }.into_any();
    }
    let contact = contact_of(node.id);
    let name = contact.map_or(node.id, |contact| contact.name);
    view! { <Avatar class="size-6" seed=name /> }.into_any()
}

/// A node of the graph: an account's mark or a person's face, a real button the engine moves.
#[component]
pub fn GraphNodeButton(
    node: &'static GraphNode,
    #[prop(into)] is_selected: Signal<bool>,
    #[prop(into)] is_dimmed: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] tab_index: Signal<i32>,
    on_select: Callback<&'static str>,
    on_preview: Callback<Option<&'static str>>,
    on_focus_node: Callback<&'static str>,
) -> impl IntoView {
    let id = node.id;
    let select = move |_: ev::MouseEvent| on_select.run(id);
    let preview = move |_: ev::PointerEvent| on_preview.run(Some(id));
    let end_preview = move |_: ev::PointerEvent| on_preview.run(None);
    let end_preview_on_blur = move |_: ev::FocusEvent| on_preview.run(None);
    let focus_node = move |_: ev::FocusEvent| {
        on_focus_node.run(id);
        on_preview.run(Some(id));
    };
    let classes = move || {
        let selected = selected_class_of(is_selected.get());
        let dimmed = dimmed_class_of(is_dimmed.get());
        let pressed = pressed_quiet_of(is_pressed.get());
        cn(&[NODE, shape_of(node.kind), selected, dimmed, pressed])
    };
    view! {
        <button
            type="button"
            data-node=id
            aria-label=spoken_node_of(id)
            aria-pressed=move || is_selected.get().to_string()
            tabindex=move || tab_index.get()
            style=HIDDEN
            on:click=select
            on:pointerenter=preview
            on:pointerleave=end_preview
            on:focus=focus_node
            on:blur=end_preview_on_blur
            class=classes
        >
            {face_of(node)}
        </button>
    }
}
