use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::card::{Card, CardContent};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sweep::{SweepBlock, SweepScope};

const KIND_HOLD_MS: f64 = 2800.0;

const LOOP_AFTER_MS: f64 = 2400.0;

const BODY_WIDTHS: [&str; 4] = ["w-full", "w-11/12", "w-full", "w-10/12"];

const LAST_LINE_WIDTH: &str = "w-1/2";

const STAT_COUNT: usize = 3;

/// The kind of content a skeleton stands in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkeletonKind {
    Text,
    Profile,
    List,
    Media,
}

const KINDS: [SkeletonKind; 4] = [
    SkeletonKind::Text,
    SkeletonKind::Profile,
    SkeletonKind::List,
    SkeletonKind::Media,
];

const fn value_of(kind: SkeletonKind) -> &'static str {
    match kind {
        SkeletonKind::Text => "text",
        SkeletonKind::Profile => "profile",
        SkeletonKind::List => "list",
        SkeletonKind::Media => "media",
    }
}

const fn label_of(kind: SkeletonKind) -> &'static str {
    match kind {
        SkeletonKind::Text => "Text",
        SkeletonKind::Profile => "Profile",
        SkeletonKind::List => "List",
        SkeletonKind::Media => "Media",
    }
}

fn kind_of(value: &str) -> SkeletonKind {
    match value {
        "profile" => SkeletonKind::Profile,
        "list" => SkeletonKind::List,
        "media" => SkeletonKind::Media,
        _ => SkeletonKind::Text,
    }
}

const fn stands_in_for(kind: SkeletonKind) -> &'static str {
    match kind {
        SkeletonKind::Text => "An article or a description",
        SkeletonKind::Profile => "A person and what they do",
        SkeletonKind::List => "Rows of an inbox or a table",
        SkeletonKind::Media => "A grid of covers or photos",
    }
}

const fn announcement_of(kind: SkeletonKind) -> &'static str {
    match kind {
        SkeletonKind::Text => "Showing the text skeleton",
        SkeletonKind::Profile => "Showing the profile skeleton",
        SkeletonKind::List => "Showing the list skeleton",
        SkeletonKind::Media => "Showing the media skeleton",
    }
}

fn kind_segments() -> Vec<Segment> {
    let segments = KINDS.map(|kind| Segment::new(value_of(kind), label_of(kind)));
    segments.to_vec()
}

fn stands_in_for_labels() -> Vec<String> {
    let labels = KINDS.map(|kind| stands_in_for(kind).to_string());
    labels.to_vec()
}

fn line_widths_of(lines: usize) -> Vec<&'static str> {
    let body_count = lines.max(1) - 1;
    let mut widths = Vec::new();
    for index in 0..body_count {
        let width = BODY_WIDTHS[index % BODY_WIDTHS.len()];
        widths.push(width);
    }
    widths.push(LAST_LINE_WIDTH);
    widths
}

fn indexes_of(count: usize) -> std::ops::Range<usize> {
    let safe_count = count.max(1);
    0..safe_count
}

/// Skeleton presets for text, a profile, a list and media, under one light
/// that sweeps across them, with the content each one stands in for.
#[component]
pub fn Loading06() -> impl IntoView {
    let kind = RwSignal::new(SkeletonKind::Text);
    let announcement = RwSignal::new(String::new());
    let steps = vec![
        AutoplayStep::new(KIND_HOLD_MS, move || kind.set(SkeletonKind::Profile)),
        AutoplayStep::new(KIND_HOLD_MS, move || kind.set(SkeletonKind::List)),
        AutoplayStep::new(KIND_HOLD_MS, move || kind.set(SkeletonKind::Media)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || kind.set(SkeletonKind::Text));
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let choose_kind = Callback::new(move |value: String| {
        let next = kind_of(&value);
        kind.set(next);
        let spoken = announcement_of(next).to_string();
        announcement.set(spoken);
    });
    let kind_value = Signal::derive(move || value_of(kind.get()).to_string());
    let stands_in = Signal::derive(move || stands_in_for(kind.get()).to_string());
    let labels = Signal::derive(stands_in_for_labels);
    let message = Signal::derive(move || announcement.get());
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[28rem] w-full max-w-sm flex-col gap-3">
            <Segments
                label="Skeleton preset"
                value=kind_value
                segments=kind_segments()
                on_value_change=choose_kind
            />
            <Card class="py-4">
                <CardContent class="min-h-[20rem] px-4">
                    <SweepScope is_active=autoplay.is_in_view>
                        <SkeletonPreset kind=kind.into() />
                    </SweepScope>
                </CardContent>
            </Card>
            <p class="text-muted-foreground flex min-h-4 gap-1 px-1 text-xs">
                <span>"Stands in for"</span>
                <WordRoll text=stands_in labels=labels class="text-foreground" />
            </p>
            <LiveRegion message=message />
        </div>
    }
}

/// Lines of text: a title, then the body, its last line short.
#[component]
fn TextSkeleton(#[prop(default = 4)] lines: usize) -> impl IntoView {
    let widths = line_widths_of(lines);
    let lines = widths.into_iter().map(|width| {
        let classes = cn(&["h-3 rounded-full", width]);
        view! { <SweepBlock class=classes /> }
    });
    let lines = lines.collect_view();
    view! {
        <div class="flex flex-col gap-4">
            <SweepBlock class="h-4 w-1/2 rounded-full" />
            <div class="flex flex-col gap-2.5">{lines}</div>
        </div>
    }
}

/// A cover, the face over it, a name and a few counts.
#[component]
fn ProfileSkeleton() -> impl IntoView {
    let stats = indexes_of(STAT_COUNT).map(|_| {
        view! {
            <div class="flex flex-col gap-1.5">
                <SweepBlock class="h-3.5 w-8 rounded-full" />
                <SweepBlock class="h-2.5 w-12 rounded-full" />
            </div>
        }
    });
    let stats = stats.collect_view();
    view! {
        <div class="flex flex-col gap-4">
            <div class="flex flex-col">
                <SweepBlock class="h-20 w-full rounded-lg" />
                <SweepBlock class="ring-card ms-4 -mt-7 size-14 rounded-full ring-4" />
            </div>
            <div class="flex flex-col gap-2">
                <SweepBlock class="h-3.5 w-1/3 rounded-full" />
                <SweepBlock class="h-3 w-1/2 rounded-full" />
            </div>
            <div class="flex gap-6">{stats}</div>
            <SweepBlock class="h-8 w-28 rounded-full" />
        </div>
    }
}

/// Rows of an inbox or a table.
#[component]
fn ListSkeleton(#[prop(default = 4)] rows: usize) -> impl IntoView {
    let rows = indexes_of(rows).map(|_| {
        view! {
            <div class="flex items-center gap-3">
                <SweepBlock class="size-8 shrink-0 rounded-full" />
                <div class="flex min-w-0 flex-1 flex-col gap-2">
                    <SweepBlock class="h-3 w-2/5 rounded-full" />
                    <SweepBlock class="h-2.5 w-3/4 rounded-full" />
                </div>
                <SweepBlock class="h-5 w-10 shrink-0 rounded-md" />
            </div>
        }
    });
    let rows = rows.collect_view();
    view! { <div class="flex flex-col gap-4">{rows}</div> }
}

/// A grid of covers or photos.
#[component]
fn MediaSkeleton(#[prop(default = 4)] tiles: usize) -> impl IntoView {
    let tiles = indexes_of(tiles).map(|_| {
        view! {
            <div class="flex flex-col gap-2">
                <SweepBlock class="aspect-[3/2] w-full rounded-lg" />
                <SweepBlock class="h-3 w-3/4 rounded-full" />
            </div>
        }
    });
    let tiles = tiles.collect_view();
    view! { <div class="grid grid-cols-2 gap-3">{tiles}</div> }
}

/// The skeleton of one kind of content, with its defaults.
#[component]
fn SkeletonPreset(kind: Signal<SkeletonKind>) -> impl IntoView {
    move || match kind.get() {
        SkeletonKind::Profile => view! { <ProfileSkeleton /> }.into_any(),
        SkeletonKind::List => view! { <ListSkeleton /> }.into_any(),
        SkeletonKind::Media => view! { <MediaSkeleton /> }.into_any(),
        SkeletonKind::Text => view! { <TextSkeleton /> }.into_any(),
    }
}
