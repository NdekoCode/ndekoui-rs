//! The blocks page and the templates page, as `BundleIndexPage` in
//! `app/blocks/_shared/bundle-pages.tsx` lays them out: the count, the title
//! and a line about them, then a tile per group.

use dioxus::prelude::*;

use super::BundleKind;
use crate::bundle_pages::{BundleGroup, entries_of, groups_of, view_path_of};
use crate::kit::page::count_label_of;
use crate::site::bundle_tiles::{BundleTile, BundleTileGrid};
use crate::site::framework_switch::FrameworkSupport;

/// The tile of `group`, previewed with its first item.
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

fn groups_view_of(kind: BundleKind, groups: &[&'static BundleGroup]) -> Element {
    if groups.is_empty() {
        let plural = kind.copy().plural;
        return rsx! {
            p { class: "hairline-border border-foreground/20 text-muted-foreground rounded-xl border-dashed p-6 text-[13px]",
                "The first {plural} are being built. They appear here as soon as their manifest is published."
            }
        };
    }
    let tiles = groups.iter().filter_map(|group| tile_of(kind, group));
    let tiles = tiles.collect::<Vec<_>>();
    rsx! {
        BundleTileGrid { tiles }
    }
}

#[component]
pub fn BundleIndexPage(kind: BundleKind) -> Element {
    let copy = kind.copy();
    let groups = groups_of(kind.slug());
    let count = count_label_of(total_of(&groups), copy.singular, copy.plural);
    rsx! {
        document::Title { "{copy.page_title}" }
        div { class: "flex flex-col gap-12",
            header { class: "grid gap-6 md:grid-cols-2 md:items-end",
                div { class: "flex flex-col gap-2",
                    div { class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                        p { class: "text-primary-ink text-xs font-medium", "{count}" }
                        FrameworkSupport {}
                    }
                    h1 { class: "text-3xl font-semibold text-balance sm:text-4xl",
                        "{copy.title}"
                    }
                }
                p { class: "text-muted-foreground max-w-md text-[13px] text-pretty md:justify-self-end",
                    "{copy.lead}"
                }
            }
            {groups_view_of(kind, &groups)}
        }
    }
}
