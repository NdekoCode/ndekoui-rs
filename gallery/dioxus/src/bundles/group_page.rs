use dioxus::prelude::*;

use super::BundleKind;
use super::bundle_frame::BundleFrame;
use crate::bundle_pages::{
    BundleGroup, BundlePage, details_of, entries_of, present_path_of, view_path_of,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::page_heading::PageHeading;
use crate::site::scroll::use_scroll_to_named_target;

const DEFAULT_HEIGHT: u32 = 560;

const GROUP_LEAD: &str = "Use each one here, then install it or copy its code.";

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
    let ways = rsx! {
        div { class: "flex flex-wrap items-center gap-x-5 gap-y-3",
            FrameworkSupport {}
            Button {
                variant: ButtonVariant::Outline,
                class: "rounded-full",
                href: "/{group.kind}",
                "All {copy.plural}"
            }
        }
    };
    rsx! {
        document::Title { "{page_title}" }
        div { class: "flex flex-col gap-12",
            PageHeading {
                title: group.name,
                lead: "{count}.",
                description: GROUP_LEAD,
                action: ways,
            }
            {cards}
        }
    }
}
