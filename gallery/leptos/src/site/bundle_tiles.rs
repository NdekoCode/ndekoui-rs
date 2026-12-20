//! The tiles of the blocks and templates pages, as
//! `app/_site/bundle-tiles.tsx` draws them: a group's first item, shrunk,
//! above the group's name and its count.

use leptos::prelude::*;

use super::scaled_frame::ScaledFrame;

const TILE: &str = "flex flex-col gap-3 rounded-xl bg-card p-2 pb-3 hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none transition-colors hover:bg-foreground/[0.015] focus-visible:ring-[3px] focus-visible:ring-ring/25";

/// One group on its tile.
pub struct BundleTile {
    /// Where the tile leads: the group's page.
    pub href: String,
    /// The page the tile shows.
    pub preview_src: String,
    /// The group's name.
    pub name: &'static str,
    /// How many items it holds, such as `4 blocks`.
    pub count: String,
}

fn tile_view_of(tile: BundleTile) -> impl IntoView {
    let preview_title = format!("{} preview", tile.name);
    view! {
        <li>
            <a href=tile.href class=TILE>
                <ScaledFrame src=tile.preview_src title=preview_title />
                <span class="flex items-baseline justify-between gap-2 px-1">
                    <span class="text-[13px] font-medium">{tile.name}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">{tile.count}</span>
                </span>
            </a>
        </li>
    }
}

#[component]
pub fn BundleTileGrid(tiles: Vec<BundleTile>) -> impl IntoView {
    let tiles = tiles.into_iter().map(tile_view_of);
    let tiles = tiles.collect_view();
    view! { <ul class="grid gap-x-4 gap-y-6 sm:grid-cols-2 lg:grid-cols-3">{tiles}</ul> }
}
