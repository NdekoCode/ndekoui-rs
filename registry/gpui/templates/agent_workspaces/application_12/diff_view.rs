use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::ui::streamed_text::{ink_class_of, shown_count_of, use_revealed_count};

use super::data::{DiffLine, HUNKS, Hunk, LineKind, changes_of, file_of, header_of};
use super::session::LINE_MS;

fn code_line_look() -> Look {
    Look::new()
        .flex()
        .min_h_5()
        .items_stretch()
        .pr_3()
        .font_family(MONO)
        .text_xs()
        .line_height(rems(1.25))
}

fn sign_box_look() -> Look {
    Look::new()
        .w_6()
        .flex_shrink_0()
        .text_center()
        .select_none()
}

fn hunk_card_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .flex_col()
        .rounded(theme().radius_lg)
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn arrival_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn hunk_scroller_look() -> Look {
    Look::new()
        .relative()
        .overflow_x_scroll()
        .rounded_b(theme().radius_lg)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn line_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new(),
        LineKind::Removed => Look::new().bg(theme().destructive.opacity(0.1)),
        LineKind::Added => Look::new().bg(theme().success.opacity(0.1)),
    }
}

fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Removed => "-",
        LineKind::Added => "+",
    }
}

fn sign_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Same => Look::new().text_color(theme().muted_foreground),
        LineKind::Removed => Look::new().text_color(theme().destructive_ink),
        LineKind::Added => Look::new().text_color(theme().success_foreground),
    }
}

fn spoken_kind_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Removed => "Removed: ",
        LineKind::Added => "Added: ",
    }
}

pub struct ChangeCounts {
    key: Key,
    hunks: Vec<Hunk>,
}

component!(ChangeCounts);

#[allow(dead_code)]
impl ChangeCounts {
    #[track_caller]
    pub fn new(hunks: Vec<Hunk>) -> Self {
        Self {
            key: Key::here(),
            hunks,
        }
    }
}

impl RenderOnce for ChangeCounts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { hunks, .. } = self;

        let changes = changes_of(&hunks);
        let additions = changes.additions;
        let deletions = changes.deletions;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .gap_1p5()
                    .font_family(MONO)
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().success_foreground))
                    .child(format!("+{additions}")),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().destructive_ink))
                    .child(format!("-{deletions}")),
            )
    }
}

pub struct ModifiedTile {
    key: Key,
}

component!(ModifiedTile);
ndekoui_gpui::default_new!(ModifiedTile);

#[allow(dead_code)]
impl ModifiedTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ModifiedTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .chip_3d(theme().info)
                    .flex()
                    .size_5()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0))
                    .font_family(MONO)
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .child(div().look(Look::new()).data("aria-hidden", true).child("M"))
            .child(div().look(Look::new().sr_only()).child("Modified"))
    }
}

struct CodeLine {
    key: Key,
    line: DiffLine,
    ink_look: Option<Look>,
}

component!(CodeLine);

impl CodeLine {
    #[track_caller]
    pub fn new(line: DiffLine) -> Self {
        Self {
            key: Key::here(),
            line,
            ink_look: None,
        }
    }

    pub fn ink_look(mut self, ink_look: Look) -> Self {
        self.ink_look = Some(ink_look);
        self
    }
}

impl RenderOnce for CodeLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, ink_look, .. } = self;

        let ink = ink_look.unwrap_or_default();
        let looks = cn([code_line_look(), line_tone_of(line.kind), ink]);
        let sign_looks = cn([sign_box_look(), sign_tone_of(line.kind)]);
        let sign = sign_of(line.kind);
        let spoken_kind = spoken_kind_of(line.kind);

        div()
            .look(looks)
            .child(div().look(sign_looks).data("aria-hidden", true).child(sign))
            .child(div().look(Look::new().sr_only()).child(spoken_kind))
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        Look::new().whitespace_nowrap(),
                    ]))
                    .child(line.text),
            )
    }
}

struct HunkLines {
    key: Key,
    hunk: Hunk,
    is_streaming: bool,
    is_active: bool,
}

component!(HunkLines);

impl HunkLines {
    #[track_caller]
    pub fn new(hunk: Hunk) -> Self {
        Self {
            key: Key::here(),
            hunk,
            is_streaming: false,
            is_active: false,
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for HunkLines {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            hunk,
            is_streaming,
            is_active,
            ..
        } = self;

        let total = hunk.lines.len();
        let is_running = is_streaming && is_active;
        let count = use_revealed_count(window, cx, total, is_running, LINE_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        let lines = hunk.lines.iter().copied();
        let numbered = lines.enumerate();

        div()
            .look(Look::new().flex().w_fit().min_w_full().flex_col().py_1())
            .children(numbered.map(|(index, line)| {
                CodeLine::new(line)
                    .key(index)
                    .ink_look(ink_class_of(is_streaming, index < shown).unwrap_or_default())
            }))
    }
}

fn arrival_of(is_streaming: bool) -> Look {
    if is_streaming {
        return arrival_look();
    }
    Look::new()
}

struct HunkCard {
    key: Key,
    hunk: Hunk,
    is_streaming: bool,
    is_active: bool,
}

component!(HunkCard);

impl HunkCard {
    #[track_caller]
    pub fn new(hunk: Hunk) -> Self {
        Self {
            key: Key::here(),
            hunk,
            is_streaming: false,
            is_active: false,
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for HunkCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            hunk,
            is_streaming,
            is_active,
            ..
        } = self;

        let file = file_of(hunk.file_id);
        let card_look = cn([hunk_card_look(), arrival_of(is_streaming)]);
        let region_label = format!("Changes to {}", file.path);
        let header = header_of(&hunk);

        div()
            .look(card_look)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .gap_y_0p5()
                            .px_2p5()
                            .py_1p5(),
                    )
                    .child(ModifiedTile::new())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(file.path),
                    )
                    .child(ChangeCounts::new(vec![hunk]))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .w_full()
                                    .font_family(MONO)
                                    .text_size(px(11.0)),
                            )
                            .child(header),
                    ),
            )
            .child(
                html::tag()
                    .look(hunk_scroller_look())
                    .role(Role::Region)
                    .aria_label(region_label)
                    .tabindex(0)
                    .child(
                        HunkLines::new(hunk)
                            .is_streaming(is_streaming)
                            .is_active(is_active),
                    ),
            )
    }
}

pub struct DiffView {
    key: Key,
    hunks_started: usize,
    hunks_done: usize,
    is_active: bool,
}

component!(DiffView);
ndekoui_gpui::default_new!(DiffView);

#[allow(dead_code)]
impl DiffView {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            hunks_started: 0,
            hunks_done: 0,
            is_active: false,
        }
    }

    pub fn hunks_started(mut self, hunks_started: usize) -> Self {
        self.hunks_started = hunks_started;
        self
    }

    pub fn hunks_done(mut self, hunks_done: usize) -> Self {
        self.hunks_done = hunks_done;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for DiffView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            hunks_started,
            hunks_done,
            is_active,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let is_empty = hunks_started == 0;
        let started = HUNKS.iter().copied().take(hunks_started);
        let hunks = started.enumerate();

        div()
            .look(Look::new().min_h_0().flex_1().overflow_y_scroll())
            .track_scroll(&follow.handle())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .when(is_empty, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_size(px(13.0))
                                        .line_height(relative(1.625)),
                                )
                                .child(
                                    "No change yet. Each hunk shows here as the agent writes it.",
                                ),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .aria_label("Hunks")
                            .children(hunks.map(|(index, hunk)| {
                                HunkCard::new(hunk)
                                    .key(hunk.id)
                                    .is_streaming(index >= hunks_done)
                                    .is_active(is_active)
                            })),
                    ),
            )
            .child(follow.probe())
    }
}
