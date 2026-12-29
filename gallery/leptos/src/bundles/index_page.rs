use leptos::prelude::*;

use super::BundleKind;
use crate::bundle_pages::{BundleGroup, entries_of, groups_of, view_path_of};
use crate::kit::page::count_label_of;
use crate::site::bundle_tiles::{BundleTile, BundleTileGrid};
use crate::site::framework_switch::FrameworkSupport;
use crate::site::page_heading::PageHeading;

fn tile_of(kind: BundleKind, group: &'static BundleGroup) -> Option<BundleTile> {
    let copy = kind.copy();
    let entries = entries_of(group);
    let first_entry = entries.first()?;
    let count = count_label_of(entries.len(), copy.singular, copy.plural);
    Some(BundleTile {
        href: format!("/{}/{}", group.kind, group.slug),
        preview_src: view_path_of(first_entry),
        name: group.name,
        count,
    })
}

fn total_of(groups: &[&'static BundleGroup]) -> usize {
    let counts = groups.iter().map(|group| entries_of(group).len());
    counts.sum()
}

fn groups_view_of(kind: BundleKind, groups: &[&'static BundleGroup]) -> AnyView {
    if groups.is_empty() {
        let plural = kind.copy().plural;
        return view! {
            <p class="hairline-border border-foreground/20 text-muted-foreground rounded-xl border-dashed p-6 text-[13px]">
                {format!("The first {plural} are being built. They appear here as soon as their manifest is published.")}
            </p>
        }
        .into_any();
    }
    let tiles = groups.iter().filter_map(|group| tile_of(kind, group));
    let tiles = tiles.collect::<Vec<_>>();
    view! { <BundleTileGrid tiles /> }.into_any()
}

#[component]
pub fn BundleIndexPage(kind: BundleKind) -> impl IntoView {
    let copy = kind.copy();
    document().set_title(copy.page_title);
    let groups = groups_of(kind.slug());
    let count = count_label_of(total_of(&groups), copy.singular, copy.plural);
    let groups_view = groups_view_of(kind, &groups);
    let support = || view! { <FrameworkSupport /> };
    view! {
        <div class="flex flex-col gap-12">
            <PageHeading
                title=copy.title
                lead=format!("{count}.")
                description=copy.lead
                action=support
            />
            {groups_view}
        </div>
    }
}
