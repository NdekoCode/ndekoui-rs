use dioxus::prelude::*;
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_travel, use_travel_group};

use crate::site::page_events::use_page_events;

// NOTE: the band is the part of the screen, under the header, where a group counts as the one being read.
const READING_WATCH: &str = r##"
const readingBand = "-20% 0px -75% 0px";
const pillMargin = 24;
const sectionIds = await dioxus.recv();
const bringLinkIntoRow = (sectionId) => {
  const link = document.querySelector(`nav [href="#${sectionId}"]`);
  const row = link.parentElement;
  row.scrollTo({ left: link.offsetLeft - pillMargin });
};
const follow = (entries) => {
  const read = entries.find((entry) => entry.isIntersecting);
  if (!read) {
    return;
  }
  dioxus.send(read.target.id);
  bringLinkIntoRow(read.target.id);
};
const observer = new IntersectionObserver(follow, { rootMargin: readingBand });
for (const sectionId of sectionIds) {
  const section = document.getElementById(sectionId);
  if (section) {
    observer.observe(section);
  }
}
await dioxus.recv();
observer.disconnect();
"##;

const PILL_TRAVEL: Transition = Transition::spring(0.3, 0.0);

const LINK: &str = "text-muted-foreground hover:text-foreground aria-[current=location]:text-foreground focus-visible:ring-ring/25 relative inline-flex h-9 shrink-0 items-center gap-2 rounded-full px-3.5 text-[13px] font-medium outline-none transition-colors focus-visible:ring-[3px]";

#[derive(Clone, PartialEq)]
pub struct KitGroupLink {
    pub section_id: String,
    pub title: &'static str,
    pub count: usize,
}

pub fn kit_group_id_of(id: &str) -> String {
    format!("kit-group-{id}")
}

#[component]
fn CurrentPill(travel: TravelGroup) -> Element {
    let pill = use_travel(travel, PILL_TRAVEL);
    rsx! {
        span {
            "data-ndekoui-travel": pill.mark(),
            onmounted: move |event| pill.on_mounted(event),
            "aria-hidden": "true",
            class: "bg-foreground/[0.06] absolute inset-0 rounded-full",
        }
    }
}

fn link_view_of(link: &KitGroupLink, current_id: Option<&String>, travel: TravelGroup) -> Element {
    let is_current = current_id == Some(&link.section_id);
    let current_mark = is_current.then_some("location");
    let title = link.title;
    let count = link.count;
    rsx! {
        a {
            key: "{link.section_id}",
            href: "#{link.section_id}",
            aria_current: current_mark,
            class: LINK,
            if is_current {
                CurrentPill { travel }
            }
            span { class: "relative", "{title}" }
            span { class: "relative tabular-nums opacity-70", "{count}" }
        }
    }
}

#[component]
pub fn KitGroupNav(links: Vec<KitGroupLink>) -> Element {
    let mut current_id = use_signal(|| None::<String>);
    let travel = use_travel_group();
    let follow = move |section_id: String| current_id.set(Some(section_id));
    let watch = use_page_events(READING_WATCH, follow);
    let section_ids = links.iter().map(|link| link.section_id.clone());
    let section_ids: Vec<String> = section_ids.collect();
    use_effect(move || {
        let _ = watch.send(section_ids.clone());
    });

    let current_id = current_id();
    let links = links.iter();
    let links = links.map(|link| link_view_of(link, current_id.as_ref(), travel));
    rsx! {
        nav {
            aria_label: "Primitive families",
            class: "surface-raised sticky top-[4.5rem] z-30 mx-auto max-w-full overflow-hidden rounded-full",
            div { class: "relative flex [scrollbar-width:none] overflow-x-auto p-1 motion-safe:scroll-smooth", {links} }
        }
    }
}
