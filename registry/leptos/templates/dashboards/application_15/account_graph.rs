use leptos::ev;
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{
    ACCOUNTS, CONTACTS, GRAPH_NODES, GraphNode, NodeDetails, contact_of, contacts_of, details_of,
};
use super::graph_engine::{GraphEngine, create_graph_engine};
use super::graph_layouts::{LAYOUT_OPTIONS, LayoutId};
use super::graph_node::GraphNodeButton;
use super::roving::roving_target_of;

/// The ids lit together with `id`: a person and their account, or an account and its people.
fn group_of(id: Option<&'static str>) -> Option<Vec<&'static str>> {
    let id = id?;
    let contact = contact_of(id);
    if let Some(contact) = contact {
        return Some(vec![contact.id, contact.account_id]);
    }
    let mut members = vec![id];
    let people = contacts_of(id);
    let people_ids = people.into_iter().map(|member| member.id);
    members.extend(people_ids);
    Some(members)
}

fn is_dimmed_in(group: Option<&[&'static str]>, id: &str) -> bool {
    let Some(group) = group else {
        return false;
    };
    let is_member = group.contains(&id);
    !is_member
}

fn tab_index_of(id: &str, owner: &str) -> i32 {
    if id == owner {
        return 0;
    }
    -1
}

/// The node that holds the one tab stop of the graph: the focused one, else the selected one,
/// else the first.
fn owner_of(focus_id: Option<&'static str>, selected_id: Option<&'static str>) -> &'static str {
    if let Some(id) = focus_id {
        return id;
    }
    if let Some(id) = selected_id {
        return id;
    }
    GRAPH_NODES[0].id
}

fn layout_segments() -> Vec<Segment> {
    let options = LAYOUT_OPTIONS.iter();
    let segments = options.map(|option| Segment::new(option.value.value(), option.label));
    segments.collect()
}

fn layout_of_value(value: &str) -> Option<LayoutId> {
    let mut options = LAYOUT_OPTIONS.iter();
    let option = options.find(|candidate| candidate.value.value() == value)?;
    Some(option.value)
}

fn focus_node(plane: NodeRef<Div>, id: &str) {
    let Some(plane) = plane.get_untracked() else {
        return;
    };
    let selector = format!("[data-node=\"{id}\"]");
    let Ok(Some(found)) = plane.query_selector(&selector) else {
        return;
    };
    let Ok(element) = found.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = element.focus();
}

/// The key of the caption's swap: the id of the node it describes.
fn key_of(details: &Option<NodeDetails>) -> String {
    let Some(details) = details else {
        return String::new();
    };
    details.id.to_string()
}

fn title_of(details: &Option<NodeDetails>) -> &'static str {
    let Some(details) = details else {
        return "";
    };
    details.title
}

fn meta_of(details: &Option<NodeDetails>) -> String {
    let Some(details) = details else {
        return String::new();
    };
    details.meta.clone()
}

fn details_of_shown(id: Option<&'static str>) -> Option<NodeDetails> {
    let id = id?;
    details_of(id)
}

fn with_engine(
    slot: StoredValue<Option<GraphEngine>, LocalStorage>,
    run: impl FnOnce(&GraphEngine),
) {
    slot.with_value(|running| {
        if let Some(running) = running {
            run(running);
        }
    });
}

/// What the graph says about the node read or selected, or how to start.
#[component]
fn Caption(#[prop(into)] shown_id: Signal<Option<&'static str>>) -> impl IntoView {
    let details = Memo::new(move |_| details_of_shown(shown_id.get()));
    let has_details = move || details.with(Option::is_some);
    let swap_key = Signal::derive(move || details.with(key_of));
    let title = move || details.with(title_of);
    let meta = move || details.with(meta_of);
    let hint = || {
        view! {
            <p class="text-muted-foreground text-xs">
                "Select an account or a person to see who they work with"
            </p>
        }
    };
    view! {
        <div class="flex min-h-11 items-center px-1">
            <Show when=has_details fallback=hint>
                <Swap swap_key=swap_key class="min-w-0">
                    <span class="flex min-w-0 flex-col leading-tight">
                        <span class="truncate text-[13px] font-medium">{title}</span>
                        <span class="text-muted-foreground truncate text-xs">{meta}</span>
                    </span>
                </Swap>
            </Show>
        </div>
    }
}

/// The accounts and the people who work there, drawn as a graph whose layout glides from one
/// arrangement to the next. Selecting a node lights its group; the arrow keys walk the nodes.
#[component]
pub fn AccountGraph(
    #[prop(into)] layout: Signal<LayoutId>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    #[prop(into)] is_active: Signal<bool>,
    on_layout_change: Callback<LayoutId>,
    on_select: Callback<&'static str>,
    on_clear: Callback<()>,
) -> impl IntoView {
    let title_id = use_id();
    let canvas_ref = NodeRef::<Canvas>::new();
    let plane_ref = NodeRef::<Div>::new();
    let engine = StoredValue::new_local(None::<GraphEngine>);
    let preview_id = RwSignal::new(None::<&'static str>);
    let focus_id = RwSignal::new(None::<&'static str>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_live = Signal::derive(move || {
        let active = is_active.get();
        let reduces = should_reduce_motion.get();
        active && !reduces
    });
    let group = Memo::new(move |_| group_of(selected_id.get()));
    let owner = Memo::new(move |_| owner_of(focus_id.get(), selected_id.get()));
    let shown_id = Signal::derive(move || {
        let previewed = preview_id.get();
        previewed.or_else(|| selected_id.get())
    });

    // Effects run after mount, and never on the server. The engine starts once the canvas and
    // the plane are drawn, with what the graph shows at that moment.
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let Some(plane) = plane_ref.get() else {
            return;
        };
        let first_layout = layout.get_untracked();
        let created = create_graph_engine(&canvas, &plane, first_layout);
        if let Some(created) = &created {
            created.set_live(is_live.get_untracked());
            created.set_highlight(selected_id.get_untracked(), preview_id.get_untracked());
        }
        // Setting the new engine drops the last one, which stops it.
        engine.set_value(created);
    });
    on_cleanup(move || {
        let stopped = engine.try_update_value(Option::take);
        drop(stopped);
    });
    Effect::watch(
        move || is_live.get(),
        move |live, _, _| with_engine(engine, |running| running.set_live(*live)),
        false,
    );
    Effect::watch(
        move || layout.get(),
        move |next, _, _| with_engine(engine, |running| running.set_layout(*next, true)),
        false,
    );
    Effect::watch(
        move || (selected_id.get(), preview_id.get()),
        move |(selected, previewed), _, _| {
            with_engine(engine, |running| {
                running.set_highlight(*selected, *previewed)
            });
        },
        false,
    );

    let walk = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_escape = key == "Escape";
        let has_selection = selected_id.get_untracked().is_some();
        if is_escape && has_selection {
            on_clear.run(());
            return;
        }
        let Some(target) = event.target() else {
            return;
        };
        let Ok(target) = target.dyn_into::<HtmlElement>() else {
            return;
        };
        let Some(current_id) = target.get_attribute("data-node") else {
            return;
        };
        let mut nodes = GRAPH_NODES.iter();
        let Some(current) = nodes.position(|node| node.id == current_id) else {
            return;
        };
        let Some(next) = roving_target_of(&key, current, GRAPH_NODES.len()) else {
            return;
        };
        if next == current {
            return;
        }
        event.prevent_default();
        focus_node(plane_ref, GRAPH_NODES[next].id);
    };
    let layout_value = Signal::derive(move || layout.get().value().to_string());
    let change_layout = Callback::new(move |value: String| {
        let Some(next) = layout_of_value(&value) else {
            return;
        };
        on_layout_change.run(next);
    });
    let preview = Callback::new(move |id: Option<&'static str>| preview_id.set(id));
    let focus = Callback::new(move |id: &'static str| focus_id.set(Some(id)));
    let node_button = move |node: &'static GraphNode| {
        let id = node.id;
        let press = format!("node-{id}");
        let is_selected = Signal::derive(move || selected_id.get() == Some(id));
        let is_dimmed =
            Signal::derive(move || group.with(|members| is_dimmed_in(members.as_deref(), id)));
        let is_pressed = Signal::derive(move || pressed.get() == Some(press.as_str()));
        let tab_index = Signal::derive(move || tab_index_of(id, owner.get()));
        view! {
            <GraphNodeButton
                node=node
                is_selected=is_selected
                is_dimmed=is_dimmed
                is_pressed=is_pressed
                tab_index=tab_index
                on_select=on_select
                on_preview=preview
                on_focus_node=focus
            />
        }
    };
    let nodes = move || GRAPH_NODES.iter().map(node_button).collect_view();
    let account_count = count_of(ACCOUNTS.len(), "account", None);
    let contact_count = count_of(CONTACTS.len(), "contact", None);
    let heading_id = title_id.clone();

    view! {
        <section
            data-section="accounts"
            aria-labelledby=title_id
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex scroll-mt-4 flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                <div class="flex min-w-40 flex-1 flex-col leading-tight">
                    <h2 id=heading_id class="text-sm font-medium">
                        "Accounts and contacts"
                    </h2>
                    <p class="text-muted-foreground text-xs">
                        {account_count}
                        " and "
                        {contact_count}
                    </p>
                </div>
                <Segments
                    value=layout_value
                    segments=layout_segments()
                    on_value_change=change_layout
                    label="Layout of the map"
                    class="w-full @lg/page:w-auto"
                    item_class="px-2"
                />
            </header>
            <div class="bg-foreground/[0.03] relative h-72 overflow-hidden rounded-lg @lg/page:h-80">
                <canvas
                    node_ref=canvas_ref
                    aria-hidden="true"
                    class="text-foreground pointer-events-none absolute inset-0 size-full"
                ></canvas>
                <div
                    node_ref=plane_ref
                    role="group"
                    aria-label="Accounts and contacts. The arrow keys move between them"
                    on:keydown=walk
                    class="absolute inset-0"
                >
                    {nodes}
                </div>
            </div>
            <Caption shown_id=shown_id />
        </section>
    }
}
