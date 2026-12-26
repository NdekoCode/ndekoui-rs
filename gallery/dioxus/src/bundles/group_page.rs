use dioxus::prelude::*;

use super::BundleKind;
use super::bundle_frame::BundleFrame;
use crate::bundle_pages::{
    BundleGroup, BundlePage, details_of, entries_of, present_path_of, view_path_of,
};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::use_scroll_to_named_target;

const DEFAULT_HEIGHT: u32 = 560;

fn card_of(entry: &'static BundlePage) -> Element {
    let details = details_of(entry);
    let description = details.map(|details| details.description);
    let height = details.and_then(|details| details.preview_height);
    rsx! {
        article { key: "{entry.name}", id: entry.name, class: "scroll-mt-20",
            BundleFrame {
                src: view_path_of(entry),
                full_page_href: present_path_of(entry),
                title: entry.title,
                description: description.unwrap_or_default(),
                item_name: entry.name,
                height: height.unwrap_or(DEFAULT_HEIGHT),
            }
        }
    }
}

#[component]
pub fn BundleGroupPage(kind: BundleKind, group: &'static BundleGroup) -> Element {
    use_scroll_to_named_target();
    let copy = kind.copy();
    let page_title = format!(
        "{} {} for Rust and Tailwind CSS - ndekoui",
        group.name, copy.plural
    );
    let entries = entries_of(group);
    let count = count_label_of(entries.len(), copy.singular, copy.plural);
    let cards = entries.into_iter().map(card_of);
    rsx! {
        document::Title { "{page_title}" }
        div { class: "flex flex-col gap-12",
            header { class: "flex flex-col gap-1",
                div { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                    a {
                        href: "/{group.kind}",
                        class: "text-primary-ink w-fit text-xs font-medium hover:underline",
                        "{count}"
                    }
                    FrameworkSupport {}
                }
                h1 { class: "text-2xl font-semibold text-balance sm:text-3xl", "{group.name}" }
            }
            {cards}
        }
    }
}
