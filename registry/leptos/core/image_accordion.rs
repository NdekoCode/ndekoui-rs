use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::{Orientation, cn};

/// A panel of the accordion: its image and its caption.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ImageAccordionItem {
    pub id: String,
    pub src: String,
    /// What the image shows, for screen readers.
    pub alt: String,
    pub title: String,
    pub description: Option<String>,
    /// Where the open panel leads: the panel is then a link.
    pub href: Option<String>,
}

const ITEM_CLASS: &str = "min-h-0 min-w-0 basis-0 grow transition-[flex-grow] duration-500 ease-(--ease-out-strong) data-[active=true]:grow-[4]";

const PANEL_CLASS: &str = "group/panel bg-foreground/[0.04] focus-visible:ring-ring focus-visible:ring-offset-background relative block size-full cursor-pointer overflow-hidden rounded-xl text-left outline-none focus-visible:ring-2 focus-visible:ring-offset-2";

const CAPTION_CLASS: &str = "pointer-events-none absolute bottom-3 left-3 flex w-56 flex-col gap-0.5 rounded-lg bg-card/90 px-3 py-2 text-card-foreground opacity-0 shadow-[0_1px_2px_rgb(0_0_0/0.08)] transition-[opacity,translate] duration-100 ease-(--ease-out-strong) translate-y-1 group-data-[active=true]/panel:translate-y-0 group-data-[active=true]/panel:opacity-100 group-data-[active=true]/panel:delay-150 group-data-[active=true]/panel:duration-200";

const IMAGE_CLASS: &str = "absolute max-w-none object-cover";

fn list_flow_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => "h-[28rem] flex-col sm:h-80 sm:flex-row",
        Orientation::Vertical => "h-[28rem] flex-col",
    }
}

fn image_place_of(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Horizontal => {
            "top-1/2 left-0 h-auto min-h-full w-full -translate-y-1/2 sm:top-0 sm:left-1/2 sm:h-full sm:min-h-0 sm:w-auto sm:min-w-full sm:-translate-x-1/2 sm:translate-y-0"
        }
        Orientation::Vertical => "top-1/2 left-0 h-auto min-h-full w-full -translate-y-1/2",
    }
}

fn first_id_of(items: &[ImageAccordionItem]) -> String {
    let first = items.first();
    first.map(|item| item.id.clone()).unwrap_or_default()
}

/// Images side by side, or one above the other, where the one under the
/// pointer, the focus or a press opens and shows its caption.
#[component]
pub fn ImageAccordion(
    /// The panels.
    #[prop(into)]
    items: Signal<Vec<ImageAccordionItem>>,
    /// The panel open at first, the first one by default.
    #[prop(into, optional)]
    default_value: Option<String>,
    /// The open panel, when the caller holds it.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    /// Called with the id of each panel that opens.
    #[prop(into, optional)]
    on_value_change: Option<Callback<String>>,
    /// `Horizontal` lays the panels side by side from the `sm` width up.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// Classes of the list.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let first_value =
        default_value.unwrap_or_else(|| items.with_untracked(|items| first_id_of(items)));
    let internal_value = RwSignal::new(first_value);
    let active_id = Memo::new(move |_| {
        let held = value.get();
        held.unwrap_or_else(|| internal_value.get())
    });
    let activate = Callback::new(move |id: String| {
        let is_open = active_id.with_untracked(|active| *active == id);
        if is_open {
            return;
        }
        internal_value.set(id.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(id);
        }
    });
    let list_class = move || {
        let flow = list_flow_of(orientation.get());
        let caller_class = class.get().unwrap_or_default();
        cn(&["flex gap-2", flow, &caller_class])
    };

    view! {
        <ul class=list_class>
            <For each=move || items.get() key=|item| item.clone() let:item>
                <AccordionPanel
                    item=item
                    active_id=active_id
                    activate=activate
                    orientation=orientation
                />
            </For>
        </ul>
    }
}

#[component]
fn AccordionPanel(
    item: ImageAccordionItem,
    active_id: Memo<String>,
    activate: Callback<String>,
    orientation: Signal<Orientation>,
) -> impl IntoView {
    let id = StoredValue::new(item.id.clone());
    let href = item.href.clone();
    let is_link = href.is_some();
    let is_active = Memo::new(move |_| {
        let active = active_id.get();
        id.with_value(|id| *id == active)
    });
    let active_text = move || is_active.get().to_string();
    let open = move || activate.run(id.get_value());
    let open_on_press = move |event: ev::MouseEvent| {
        let is_closed = !is_active.get_untracked();
        let is_closed_link = is_link && is_closed;
        if is_closed_link {
            event.prevent_default();
        }
        open();
    };
    let open_on_hover = move |event: ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            open();
        }
    };
    let content = view! { <PanelContent item=item orientation=orientation /> };
    let panel = match href {
        Some(href) => view! {
            <a
                href=href
                data-active=active_text
                class=PANEL_CLASS
                on:focus=move |_| open()
                on:click=open_on_press
                on:pointerenter=open_on_hover
            >
                {content}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                aria-expanded=active_text
                data-active=active_text
                class=PANEL_CLASS
                on:focus=move |_| open()
                on:click=open_on_press
                on:pointerenter=open_on_hover
            >
                {content}
            </button>
        }
        .into_any(),
    };

    view! {
        <li data-active=active_text class=ITEM_CLASS>
            {panel}
        </li>
    }
}

#[component]
fn PanelContent(item: ImageAccordionItem, orientation: Signal<Orientation>) -> impl IntoView {
    let image_class = move || {
        let place = image_place_of(orientation.get());
        cn(&[IMAGE_CLASS, place])
    };
    let description = item.description.map(|description| {
        view! {
            <span class="text-muted-foreground line-clamp-2 text-xs">{description}</span>
        }
    });

    view! {
        <img src=item.src alt=item.alt draggable="false" decoding="async" class=image_class />
        <span class=CAPTION_CLASS>
            <span class="truncate text-sm font-medium">{item.title}</span>
            {description}
        </span>
    }
}
