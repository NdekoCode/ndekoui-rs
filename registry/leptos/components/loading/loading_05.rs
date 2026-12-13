use leptos::html::Div;
use leptos::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::card::{Card, CardContent};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sweep::{SweepBlock, SweepScope};

const PAGE_HOLD_MS: f64 = 3200.0;

const LOOP_AFTER_MS: f64 = 2400.0;

const FEED_ROWS: [usize; 3] = [0, 1, 2];

const GALLERY_TILES: [usize; 4] = [0, 1, 2, 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageKind {
    Profile,
    Feed,
    Gallery,
}

const fn value_of(kind: PageKind) -> &'static str {
    match kind {
        PageKind::Profile => "profile",
        PageKind::Feed => "feed",
        PageKind::Gallery => "gallery",
    }
}

fn kind_of(value: &str) -> PageKind {
    match value {
        "feed" => PageKind::Feed,
        "gallery" => PageKind::Gallery,
        _ => PageKind::Profile,
    }
}

fn page_kinds() -> Vec<Segment> {
    vec![
        Segment::new(value_of(PageKind::Profile), "Profile"),
        Segment::new(value_of(PageKind::Feed), "Feed"),
        Segment::new(value_of(PageKind::Gallery), "Gallery"),
    ]
}

const fn announcement_of(kind: PageKind) -> &'static str {
    match kind {
        PageKind::Profile => "Showing the profile skeleton",
        PageKind::Feed => "Showing the feed skeleton",
        PageKind::Gallery => "Showing the gallery skeleton",
    }
}

#[component]
fn ProfileSkeleton() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-center gap-3">
                <SweepBlock class="size-10 shrink-0 rounded-full" />
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <SweepBlock class="h-3 w-2/5 rounded-full" />
                    <SweepBlock class="h-2.5 w-1/4 rounded-full" />
                </div>
            </div>
            <div class="flex flex-col gap-2">
                <SweepBlock class="h-3 w-full rounded-full" />
                <SweepBlock class="h-3 w-11/12 rounded-full" />
                <SweepBlock class="h-3 w-3/5 rounded-full" />
            </div>
            <SweepBlock class="h-24 w-full rounded-lg" />
            <div class="flex gap-2">
                <SweepBlock class="h-8 w-24 rounded-full" />
                <SweepBlock class="h-8 w-20 rounded-full" />
            </div>
        </div>
    }
}

#[component]
fn FeedSkeleton() -> impl IntoView {
    let rows = move || {
        FEED_ROWS
            .into_iter()
            .map(|_| {
                view! {
                    <div class="flex items-start gap-3">
                        <SweepBlock class="size-8 shrink-0 rounded-full" />
                        <div class="flex min-w-0 flex-1 flex-col gap-2">
                            <SweepBlock class="h-3 w-1/3 rounded-full" />
                            <SweepBlock class="h-3 w-full rounded-full" />
                            <SweepBlock class="h-3 w-4/5 rounded-full" />
                        </div>
                    </div>
                }
            })
            .collect_view()
    };
    view! { <div class="flex flex-col gap-5">{rows}</div> }
}

#[component]
fn GallerySkeleton() -> impl IntoView {
    let tiles = move || {
        GALLERY_TILES
            .into_iter()
            .map(|_| {
                view! {
                    <div class="flex flex-col gap-2">
                        <SweepBlock class="h-20 w-full rounded-lg" />
                        <SweepBlock class="h-3 w-3/4 rounded-full" />
                    </div>
                }
            })
            .collect_view()
    };
    view! { <div class="grid grid-cols-2 gap-3">{tiles}</div> }
}

#[component]
fn PageSkeleton(kind: Signal<PageKind>) -> impl IntoView {
    move || match kind.get() {
        PageKind::Feed => view! { <FeedSkeleton /> }.into_any(),
        PageKind::Gallery => view! { <GallerySkeleton /> }.into_any(),
        PageKind::Profile => view! { <ProfileSkeleton /> }.into_any(),
    }
}

/// A page skeleton whose blocks share one light that sweeps across them,
/// switching between a profile, a feed and a gallery.
#[component]
pub fn Loading05() -> impl IntoView {
    let kind = RwSignal::new(PageKind::Profile);
    let announcement = RwSignal::new(String::new());
    let steps = vec![
        AutoplayStep::new(PAGE_HOLD_MS, move || kind.set(PageKind::Feed)),
        AutoplayStep::new(PAGE_HOLD_MS, move || kind.set(PageKind::Gallery)),
        AutoplayStep::new(PAGE_HOLD_MS, move || kind.set(PageKind::Profile)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || kind.set(PageKind::Profile));
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let choose_kind = Callback::new(move |value: String| {
        let next = kind_of(&value);
        kind.set(next);
        let spoken = announcement_of(next).to_string();
        announcement.set(spoken);
    });
    let kind_value = Signal::derive(move || value_of(kind.get()).to_string());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[26rem] w-full max-w-sm flex-col gap-3">
            <Segments
                label="Page skeleton"
                value=kind_value
                segments=page_kinds()
                on_value_change=choose_kind
            />
            <Card class="py-4">
                <CardContent class="min-h-[20rem] px-4">
                    <SweepScope is_active=autoplay.is_in_view>
                        <PageSkeleton kind=kind.into() />
                    </SweepScope>
                </CardContent>
            </Card>
            <LiveRegion message=message />
        </div>
    }
}
