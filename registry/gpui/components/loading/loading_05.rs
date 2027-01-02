use ndekoui_gpui::prelude::*;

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

struct ProfileSkeleton {
    key: Key,
}

component!(ProfileSkeleton);

impl ProfileSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProfileSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        SweepBlock::new()
                            .look(Look::new().size_10().flex_shrink_0().rounded_full()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(SweepBlock::new().look(Look::new().h_3().w_2_5().rounded_full()))
                            .child(
                                SweepBlock::new().look(Look::new().h_2p5().w_1_4().rounded_full()),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(SweepBlock::new().look(Look::new().h_3().w_full().rounded_full()))
                    .child(
                        SweepBlock::new()
                            .look(Look::new().h_3().w(relative(0.9167)).rounded_full()),
                    )
                    .child(SweepBlock::new().look(Look::new().h_3().w_3_5().rounded_full())),
            )
            .child(SweepBlock::new().look(Look::new().h_24().w_full().rounded(theme().radius_lg)))
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(SweepBlock::new().look(Look::new().h_8().w_24().rounded_full()))
                    .child(SweepBlock::new().look(Look::new().h_8().w_20().rounded_full())),
            )
    }
}

struct FeedSkeleton {
    key: Key,
}

component!(FeedSkeleton);

impl FeedSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FeedSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .children(FEED_ROWS.into_iter().map(|row| {
                div()
                    .id(row)
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        SweepBlock::new().look(Look::new().size_8().flex_shrink_0().rounded_full()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(SweepBlock::new().look(Look::new().h_3().w_1_3().rounded_full()))
                            .child(
                                SweepBlock::new().look(Look::new().h_3().w_full().rounded_full()),
                            )
                            .child(
                                SweepBlock::new().look(Look::new().h_3().w_4_5().rounded_full()),
                            ),
                    )
            }))
    }
}

struct GallerySkeleton {
    key: Key,
}

component!(GallerySkeleton);

impl GallerySkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for GallerySkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().grid().grid_cols(2).gap_3())
            .children(GALLERY_TILES.into_iter().map(|tile| {
                div()
                    .id(tile)
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        SweepBlock::new()
                            .look(Look::new().h_20().w_full().rounded(theme().radius_lg)),
                    )
                    .child(SweepBlock::new().look(Look::new().h_3().w_3_4().rounded_full()))
            }))
    }
}

struct PageSkeleton {
    key: Key,
    kind: PageKind,
}

component!(PageSkeleton);

impl PageSkeleton {
    #[track_caller]
    pub fn new(kind: PageKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for PageSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            PageKind::Feed => FeedSkeleton::new().into_any_element(),
            PageKind::Gallery => GallerySkeleton::new().into_any_element(),
            PageKind::Profile => ProfileSkeleton::new().into_any_element(),
        }
    }
}

pub struct Loading05 {
    key: Key,
}

component!(Loading05);
ndekoui_gpui::default_new!(Loading05);

#[allow(dead_code)]
impl Loading05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = use_signal(window, cx, || PageKind::Profile);
        let announcement = use_signal(window, cx, String::new);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(PAGE_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(PageKind::Feed)
                }),
                AutoplayStep::new(PAGE_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(PageKind::Gallery)
                }),
                AutoplayStep::new(PAGE_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(PageKind::Profile)
                }),
            ],
            AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
                let kind = kind.clone();
                move || kind.set(PageKind::Profile)
            }),
        );
        let kept = use_kept_height(window, cx);
        let choose_kind = {
            let announcement = announcement.clone();
            let kind = kind.clone();
            move |value: String| {
                let next = kind_of(&value);
                kind.set(next);
                let spoken = announcement_of(next).to_string();
                announcement.set(spoken);
            }
        };
        let shown = kind();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(26.0))
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                Segments::new()
                    .label("Page skeleton")
                    .value(value_of(shown))
                    .segments(page_kinds())
                    .on_value_change(choose_kind),
            )
            .child(
                Card::new().look(Look::new().py_4()).child(
                    CardContent::new()
                        .look(Look::new().min_h_80().px_4())
                        .child(
                            SweepScope::new()
                                .is_active(autoplay.is_in_view())
                                .child(PageSkeleton::new(shown)),
                        ),
                ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
