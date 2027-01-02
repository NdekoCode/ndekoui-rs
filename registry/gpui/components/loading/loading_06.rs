use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::card::{Card, CardContent};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::sweep::{SweepBlock, SweepScope};

const KIND_HOLD_MS: f64 = 2800.0;

const LOOP_AFTER_MS: f64 = 2400.0;

const BODY_WIDTHS: [fn() -> Look; 4] = [
    || Look::new().w_full(),
    || Look::new().w(relative(0.9167)),
    || Look::new().w_full(),
    || Look::new().w_5_6(),
];

fn last_line_width_look() -> Look {
    Look::new().w_1_2()
}

const STAT_COUNT: usize = 3;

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

fn line_widths_of(lines: usize) -> Vec<Look> {
    let body_count = lines.max(1) - 1;
    let mut widths = Vec::new();
    for index in 0..body_count {
        let width = (BODY_WIDTHS[index % BODY_WIDTHS.len()])();
        widths.push(width);
    }
    widths.push(last_line_width_look());
    widths
}

fn indexes_of(count: usize) -> std::ops::Range<usize> {
    let safe_count = count.max(1);
    0..safe_count
}

pub struct Loading06 {
    key: Key,
}

component!(Loading06);
ndekoui_gpui::default_new!(Loading06);

#[allow(dead_code)]
impl Loading06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Loading06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = use_signal(window, cx, || SkeletonKind::Text);
        let announcement = use_signal(window, cx, String::new);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(KIND_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(SkeletonKind::Profile)
                }),
                AutoplayStep::new(KIND_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(SkeletonKind::List)
                }),
                AutoplayStep::new(KIND_HOLD_MS, {
                    let kind = kind.clone();
                    move || kind.set(SkeletonKind::Media)
                }),
            ],
            AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
                let kind = kind.clone();
                move || kind.set(SkeletonKind::Text)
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
                    .min_h(rems(28.0))
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                Segments::new()
                    .label("Skeleton preset")
                    .value(value_of(shown))
                    .segments(kind_segments())
                    .on_value_change(choose_kind),
            )
            .child(
                Card::new().look(Look::new().py_4()).child(
                    CardContent::new()
                        .look(Look::new().min_h_80().px_4())
                        .child(
                            SweepScope::new()
                                .is_active(autoplay.is_in_view())
                                .child(SkeletonPreset::new(shown)),
                        ),
                ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_h_4()
                            .gap_1()
                            .px_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(div().child("Stands in for"))
                    .child(
                        WordRoll::new()
                            .look(Look::new().text_color(theme().foreground))
                            .text(stands_in_for(shown))
                            .labels(stands_in_for_labels()),
                    ),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

struct TextSkeleton {
    key: Key,
    lines: usize,
}

component!(TextSkeleton);

impl TextSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            lines: 4,
        }
    }

    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines;
        self
    }
}

impl RenderOnce for TextSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lines, .. } = self;

        let widths = line_widths_of(lines);
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(SweepBlock::new().look(Look::new().h_4().w_1_2().rounded_full()))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .children(widths.into_iter().enumerate().map(|(index, width)| {
                        SweepBlock::new()
                            .key(index)
                            .look(cn([Look::new().h_3().rounded_full(), width]))
                    })),
            )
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
                    .look(Look::new().flex().flex_col())
                    .child(
                        SweepBlock::new()
                            .look(Look::new().h_20().w_full().rounded(theme().radius_lg)),
                    )
                    .child(
                        SweepBlock::new().look(
                            Look::new()
                                .ring(px(4.0), theme().card)
                                .ml_4()
                                .mt_neg_7()
                                .size(rems(3.5))
                                .rounded_full(),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(SweepBlock::new().look(Look::new().h_3p5().w_1_3().rounded_full()))
                    .child(SweepBlock::new().look(Look::new().h_3().w_1_2().rounded_full())),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_6())
                    .children(indexes_of(STAT_COUNT).map(|stat| {
                        div()
                            .id(stat)
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(SweepBlock::new().look(Look::new().h_3p5().w_8().rounded_full()))
                            .child(
                                SweepBlock::new().look(Look::new().h_2p5().w_12().rounded_full()),
                            )
                    })),
            )
            .child(SweepBlock::new().look(Look::new().h_8().w(rems(7.0)).rounded_full()))
    }
}

struct ListSkeleton {
    key: Key,
    rows: usize,
}

component!(ListSkeleton);

impl ListSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            rows: 4,
        }
    }

    pub fn rows(mut self, rows: usize) -> Self {
        self.rows = rows;
        self
    }
}

impl RenderOnce for ListSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { rows, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_4())
            .children(indexes_of(rows).map(|row| {
                div()
                    .id(row)
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        SweepBlock::new().look(Look::new().size_8().flex_shrink_0().rounded_full()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_2())
                            .child(SweepBlock::new().look(Look::new().h_3().w_2_5().rounded_full()))
                            .child(
                                SweepBlock::new().look(Look::new().h_2p5().w_3_4().rounded_full()),
                            ),
                    )
                    .child(
                        SweepBlock::new().look(
                            Look::new()
                                .h_5()
                                .w_10()
                                .flex_shrink_0()
                                .rounded(theme().radius_md),
                        ),
                    )
            }))
    }
}

struct MediaSkeleton {
    key: Key,
    tiles: usize,
}

component!(MediaSkeleton);

impl MediaSkeleton {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tiles: 4,
        }
    }

    pub fn tiles(mut self, tiles: usize) -> Self {
        self.tiles = tiles;
        self
    }
}

impl RenderOnce for MediaSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tiles, .. } = self;

        div()
            .look(Look::new().grid().grid_cols(2).gap_3())
            .children(indexes_of(tiles).map(|tile| {
                div()
                    .id(tile)
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        SweepBlock::new().look(
                            Look::new()
                                .aspect_ratio(3.0 / 2.0)
                                .w_full()
                                .rounded(theme().radius_lg),
                        ),
                    )
                    .child(SweepBlock::new().look(Look::new().h_3().w_3_4().rounded_full()))
            }))
    }
}

struct SkeletonPreset {
    key: Key,
    kind: SkeletonKind,
}

component!(SkeletonPreset);

impl SkeletonPreset {
    #[track_caller]
    pub fn new(kind: SkeletonKind) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for SkeletonPreset {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        match kind {
            SkeletonKind::Profile => ProfileSkeleton::new().into_any_element(),
            SkeletonKind::List => ListSkeleton::new().into_any_element(),
            SkeletonKind::Media => MediaSkeleton::new().into_any_element(),
            SkeletonKind::Text => TextSkeleton::new().into_any_element(),
        }
    }
}
