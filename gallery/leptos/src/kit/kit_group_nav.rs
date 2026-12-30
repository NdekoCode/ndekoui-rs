use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::site::offscreen_pause::ViewWatch;

// NOTE: the band of the screen, under the header, where a group counts as the one being read.
const READING_BAND: &str = "-20% 0px -75% 0px";

const PILL_MARGIN_PX: i32 = 24;

const PILL_TRAVEL: Transition = Transition::spring(0.3, 0.0);

const LINK: &str = "text-muted-foreground hover:text-foreground aria-[current=location]:text-foreground focus-visible:ring-ring/25 relative inline-flex h-9 shrink-0 items-center gap-2 rounded-full px-3.5 text-[13px] font-medium outline-none transition-colors focus-visible:ring-[3px]";

pub struct KitGroupLink {
    pub section_id: String,
    pub title: &'static str,
    pub count: usize,
}

pub fn kit_group_id_of(id: &str) -> String {
    format!("kit-group-{id}")
}

fn watch_section(section_id: &str, current_id: RwSignal<Option<String>>) -> Option<ViewWatch> {
    let section = document().get_element_by_id(section_id)?;
    let section_id = section_id.to_string();
    let follow = move |is_read: bool| {
        if is_read {
            current_id.set(Some(section_id.clone()));
        }
    };
    ViewWatch::new(&section, READING_BAND, follow)
}

fn bring_link_into_row(row: &Element, section_id: &str) {
    let selector = format!("[href='#{section_id}']");
    let Ok(Some(link)) = row.query_selector(&selector) else {
        return;
    };
    let Ok(link) = link.dyn_into::<HtmlElement>() else {
        return;
    };
    let left = link.offset_left() - PILL_MARGIN_PX;
    row.set_scroll_left(left);
}

#[component]
fn CurrentPill(travel: TravelGroup) -> impl IntoView {
    let pill = use_travel(travel, PILL_TRAVEL);
    view! {
        <span
            node_ref=pill.node()
            aria-hidden="true"
            class="bg-foreground/[0.06] absolute inset-0 rounded-full"
        ></span>
    }
}

fn link_view_of(
    link: KitGroupLink,
    current_id: RwSignal<Option<String>>,
    travel: TravelGroup,
) -> impl IntoView {
    let href = format!("#{}", link.section_id);
    let section_id = link.section_id;
    let is_current =
        Memo::new(move |_| current_id.with(|current| current.as_ref() == Some(&section_id)));
    let current_mark = move || is_current.get().then_some("location");
    let pill = move || is_current.get().then(|| view! { <CurrentPill travel /> });
    view! {
        <a href=href aria-current=current_mark class=LINK>
            {pill}
            <span class="relative">{link.title}</span>
            <span class="relative tabular-nums opacity-70">{link.count}</span>
        </a>
    }
}

#[component]
pub fn KitGroupNav(links: Vec<KitGroupLink>) -> impl IntoView {
    let row = NodeRef::<Div>::new();
    let current_id = RwSignal::new(None::<String>);
    let travel = use_travel_group();
    let section_ids = links.iter().map(|link| link.section_id.clone());
    let section_ids: Vec<String> = section_ids.collect();

    Effect::new(move |_| {
        let watches = section_ids.iter();
        let watches = watches.filter_map(|section_id| watch_section(section_id, current_id));
        let watches: Vec<ViewWatch> = watches.collect();
        let _ = StoredValue::new_local(watches);
    });
    Effect::new(move |_| {
        let Some(section_id) = current_id.get() else {
            return;
        };
        let Some(row) = row.get() else {
            return;
        };
        bring_link_into_row(&row, &section_id);
    });

    let links = links.into_iter();
    let links = links.map(|link| link_view_of(link, current_id, travel));
    view! {
        <nav
            aria-label="Primitive families"
            class="surface-raised sticky top-[4.5rem] z-30 mx-auto max-w-full overflow-hidden rounded-full"
        >
            <div node_ref=row class="relative flex [scrollbar-width:none] overflow-x-auto p-1 motion-safe:scroll-smooth">
                {links.collect_view()}
            </div>
        </nav>
    }
}
