use dioxus::prelude::*;
use ndekoui_dioxus::{Orientation, cn};

/// A panel of the accordion: its image and its caption.
#[derive(Clone, Debug, Default, PartialEq)]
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
    items: Vec<ImageAccordionItem>,
    /// The panel open at first, the first one by default.
    #[props(into)]
    default_value: Option<String>,
    /// The open panel, when the caller holds it.
    #[props(into)]
    value: Option<String>,
    /// Called with the id of each panel that opens.
    on_value_change: Option<EventHandler<String>>,
    /// `Horizontal` lays the panels side by side from the `sm` width up.
    #[props(default)]
    orientation: Orientation,
    /// Classes of the list.
    #[props(into)]
    class: Option<String>,
) -> Element {
    let mut internal_value = use_signal(|| default_value.unwrap_or_else(|| first_id_of(&items)));
    let own_id = internal_value();
    let active_id = value.unwrap_or(own_id);
    let opened_id = active_id.clone();
    let activate = use_callback(move |id: String| {
        if id == opened_id {
            return;
        }
        internal_value.set(id.clone());
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(id);
        }
    });
    let caller_class = class.unwrap_or_default();
    let list_class = cn(&["flex gap-2", list_flow_of(orientation), &caller_class]);

    rsx! {
        ul { class: list_class,
            for item in items {
                AccordionPanel {
                    key: "{item.id}",
                    is_active: item.id == active_id,
                    item,
                    activate,
                    orientation,
                }
            }
        }
    }
}

#[component]
fn AccordionPanel(
    item: ImageAccordionItem,
    is_active: bool,
    activate: Callback<String>,
    orientation: Orientation,
) -> Element {
    let href = item.href.clone();
    let id = use_memo(use_reactive((&item.id,), |(id,)| id));
    let is_link = href.is_some();
    let is_closed_link = is_link && !is_active;
    let open = move || activate.call(id.peek().clone());
    let open_on_press = move |event: MouseEvent| {
        if is_closed_link {
            event.prevent_default();
        }
        open();
    };
    let open_on_hover = move |event: PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            open();
        }
    };
    let content = rsx! {
        PanelContent { item, orientation }
    };

    rsx! {
        li { "data-active": "{is_active}", class: ITEM_CLASS,
            if let Some(href) = href {
                a {
                    href,
                    "data-active": "{is_active}",
                    class: PANEL_CLASS,
                    onfocus: move |_| open(),
                    onclick: open_on_press,
                    onpointerenter: open_on_hover,
                    {content}
                }
            } else {
                button {
                    r#type: "button",
                    aria_expanded: "{is_active}",
                    "data-active": "{is_active}",
                    class: PANEL_CLASS,
                    onfocus: move |_| open(),
                    onclick: open_on_press,
                    onpointerenter: open_on_hover,
                    {content}
                }
            }
        }
    }
}

#[component]
fn PanelContent(item: ImageAccordionItem, orientation: Orientation) -> Element {
    let image_class = cn(&[IMAGE_CLASS, image_place_of(orientation)]);

    rsx! {
        img {
            src: item.src,
            alt: item.alt,
            draggable: "false",
            decoding: "async",
            class: image_class,
        }
        span { class: CAPTION_CLASS,
            span { class: "truncate text-sm font-medium", "{item.title}" }
            if let Some(description) = item.description {
                span { class: "text-muted-foreground line-clamp-2 text-xs", "{description}" }
            }
        }
    }
}
