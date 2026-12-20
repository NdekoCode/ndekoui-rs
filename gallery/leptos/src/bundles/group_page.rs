//! The page of a group of blocks or templates, as `BundleGroupPage` in
//! `app/blocks/_shared/bundle-pages.tsx` lays it out: the count, which links
//! back to every group, the group's name, then each item in its frame.

use leptos::prelude::*;

use super::BundleKind;
use super::bundle_frame::BundleFrame;
use crate::bundle_pages::{
    BundleGroup, BundlePage, details_of, entries_of, present_path_of, view_path_of,
};
use crate::kit::page::count_label_of;
use crate::site::framework_switch::FrameworkSupport;
use crate::site::scroll::scroll_to_named_target;

/// The height of a frame whose item sets none.
const DEFAULT_HEIGHT: u32 = 560;

/// One item in its frame, as `app/blocks/_shared/bundle-card.tsx` draws it.
fn card_of(entry: &'static BundlePage) -> impl IntoView {
    let details = details_of(entry);
    let description = details.map(|details| details.description);
    let height = details.and_then(|details| details.preview_height);
    view! {
        <article id=entry.name class="scroll-mt-20">
            <BundleFrame
                src=view_path_of(entry)
                full_page_href=present_path_of(entry)
                title=entry.title
                description=description.unwrap_or_default()
                item_name=entry.name
                height=height.unwrap_or(DEFAULT_HEIGHT)
            />
        </article>
    }
}

#[component]
pub fn BundleGroupPage(kind: BundleKind, group: &'static BundleGroup) -> impl IntoView {
    let copy = kind.copy();
    let page_title = format!(
        "{} {} for Rust and Tailwind CSS - ndekoui",
        group.name, copy.plural
    );
    document().set_title(&page_title);
    let entries = entries_of(group);
    let count = count_label_of(entries.len(), copy.singular, copy.plural);
    let index_href = format!("/{}", group.kind);
    let cards = entries.into_iter().map(card_of);
    let cards = cards.collect_view();
    Effect::new(move |_| scroll_to_named_target());
    view! {
        <div class="flex flex-col gap-12">
            <header class="flex flex-col gap-1">
                <div class="flex flex-wrap items-center gap-x-4 gap-y-1">
                    <a
                        href=index_href
                        class="text-primary-ink w-fit text-xs font-medium hover:underline"
                    >
                        {count}
                    </a>
                    <FrameworkSupport />
                </div>
                <h1 class="text-2xl font-semibold text-balance sm:text-3xl">{group.name}</h1>
            </header>
            {cards}
        </div>
    }
}
