use gpui::Role;
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;

use super::duration_figure::DurationFigure;
use super::weekly_figures::{OtherProjects, RankedProject};

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ROW_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const MOVE_MS: u64 = 300;

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

fn other_tone_look() -> Look {
    Look::new().bg(theme().foreground.opacity(0.15))
}

const NO_OTHER: OtherProjects = OtherProjects {
    count: 0,
    minutes: 0,
    share: 0.0,
};

#[derive(Clone, Copy, PartialEq)]
struct RankedEntry {
    rank: usize,
    project: RankedProject,
}

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_VARIANTS
}

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn meter_tone_of(rank: usize) -> Look {
    if rank == 0 {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.25))
}

fn other_label_of(count: usize) -> String {
    if count == 1 {
        return "1 other project".to_string();
    }
    format!("{count} other projects")
}

fn percent_amount_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn muted_look_of(is_muted: bool) -> Look {
    if is_muted {
        return Look::new()
            .text_color(theme().muted_foreground)
            .font_weight(FontWeight::NORMAL);
    }
    Look::new()
}

fn meter_style_of(share: f64) -> Look {
    let hidden_share = 1.0 - share;
    Look::new()
        .translate_x(relative(-hidden_share as f32))
        .transition(Moves::MOVE, MOVE_MS, Curve::InOutStrong)
}

fn entries_of(rows: &[RankedProject]) -> Vec<RankedEntry> {
    let mut entries = Vec::new();
    for (rank, project) in rows.iter().enumerate() {
        entries.push(RankedEntry {
            rank,
            project: *project,
        });
    }
    entries
}

fn layout_of(rows: &[RankedProject]) -> String {
    let ids: Vec<&str> = rows.iter().map(|row| row.id.value()).collect();
    ids.join(" ")
}

fn kept_other_of(current: Option<OtherProjects>, last: OtherProjects) -> OtherProjects {
    let Some(current) = current else {
        return last;
    };
    current
}

struct ShareMeter {
    key: Key,
    share: f64,
    tone: Look,
}

component!(ShareMeter);

impl ShareMeter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            tone: Look::new(),
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn tone(mut self, tone: Look) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for ShareMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { share, tone, .. } = self;

        let look = cn([Look::new().absolute().inset_0().rounded_full(), tone]);
        let style = meter_style_of(share);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.06))
                    .relative()
                    .block()
                    .h_1()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .child(div().look(cn([look, style])))
    }
}

struct RankRow {
    key: Key,
    label: String,
    minutes: u32,
    share: f64,
    tone: Look,
    is_muted: bool,
}

component!(RankRow);

impl RankRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            minutes: 0,
            share: 0.0,
            tone: Look::new(),
            is_muted: false,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn minutes(mut self, minutes: u32) -> Self {
        self.minutes = minutes;
        self
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn tone(mut self, tone: Look) -> Self {
        self.tone = tone;
        self
    }

    pub fn is_muted(mut self, is_muted: bool) -> Self {
        self.is_muted = is_muted;
        self
    }
}

impl RenderOnce for RankRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            minutes,
            share,
            tone,
            is_muted,
            ..
        } = self;

        let share_amount = percent_amount_of(share);
        let muted = muted_look_of(is_muted);
        let label_look = cn([
            Look::new()
                .truncate()
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM),
            muted,
        ]);
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::Rem(2.5), Track::Fr(1.0), Track::Auto])
                    .items_baseline()
                    .gap_x_2()
                    .gap_y_1p5()
                    .py_2(),
            )
            .child(
                MotionNumber::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .value(share_amount)
                    .suffix("%"),
            )
            .child(div().look(label_look).child(label))
            .child(
                DurationFigure::new()
                    .look(Look::new().text_size(px(13.0)))
                    .minutes(minutes),
            )
            .child(
                div()
                    .look(Look::new().col_start(2).col_end(4))
                    .child(ShareMeter::new().share(share).tone(tone)),
            )
    }
}

struct RankedItem {
    key: Key,
    entry: RankedEntry,
    presence: PresenceRow,
    row_variants: PresenceMotion,
}

component!(RankedItem);

impl RankedItem {
    #[track_caller]
    pub fn new(entry: RankedEntry, presence: PresenceRow, row_variants: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            row_variants,
        }
    }
}

impl RenderOnce for RankedItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            row_variants,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, row_variants);
        let project = entry.project;
        let tone = meter_tone_of(entry.rank);
        div()
            .look(presence.look())
            .child(
                RankRow::new()
                    .label(project.name)
                    .minutes(project.minutes)
                    .share(project.share)
                    .tone(tone),
            )
            .carried(presence)
    }
}

pub struct ProjectRanking {
    key: Key,
    rows: Vec<RankedProject>,
    other: Option<OtherProjects>,
    empty_line: String,
}

component!(ProjectRanking);

#[allow(dead_code)]
impl ProjectRanking {
    #[track_caller]
    pub fn new(rows: Vec<RankedProject>) -> Self {
        Self {
            key: Key::here(),
            rows,
            other: None,
            empty_line: String::new(),
        }
    }

    pub fn other(mut self, other: Option<OtherProjects>) -> Self {
        self.other = other;
        self
    }

    pub fn empty_line(mut self, empty_line: impl Into<String>) -> Self {
        self.empty_line = empty_line.into();
        self
    }
}

impl RenderOnce for ProjectRanking {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rows,
            other,
            empty_line,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduces_motion = should_reduce_motion();
        let row_variants = row_variants_of(reduces_motion);
        let move_transition = move_transition_of(reduces_motion);
        let is_empty = rows.is_empty();
        let layout = layout_of(&rows);
        let slide = use_layout_slide(window, cx);
        slide.follow(&layout, &move_transition, reduces_motion);
        let entries = entries_of(&rows);
        let list = use_presence_list(
            window,
            cx,
            &entries,
            |entry: &RankedEntry| entry.project.id.value(),
            PresenceMode::Sync,
        );
        let items = list.rows();
        let has_other = other.is_some();
        let other_presence = use_presence(window, cx, has_other, row_variants);
        let kept_other = use_hook(window, cx, || CopyValue::new(NO_OTHER));
        let last_other = kept_other.cloned();
        let shown_other = kept_other_of(other, last_other);
        kept_other.set(shown_other);
        let other_label = other_label_of(shown_other.count);
        div()
            .look(Look::new().flex().flex_col())
            .when(is_empty, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .py_6()
                                .text_center()
                                .text_size(px(13.0))
                                .balance(),
                        )
                        .child(empty_line),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(items.into_iter().map(|item| {
                        RankedItem::new(item.item, item.presence, row_variants).key(item.key)
                    })),
            )
            .when(other_presence.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(other_presence.look())
                        .child(
                            RankRow::new()
                                .label(other_label)
                                .minutes(shown_other.minutes)
                                .share(shown_other.share)
                                .tone(other_tone_look())
                                .is_muted(true),
                        )
                        .carried(other_presence),
                )
            })
    }
}
