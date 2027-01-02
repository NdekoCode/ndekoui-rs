use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BrainIcon, ChevronDownIcon, CompassIcon, FileTextIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::lib::words::count_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{ActivityKind, ActivitySeed, seed_of};
use super::session::ActivityRun;

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .gap_2p5()
        .pb_3()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .last(|look| look.pb_0())
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn kind_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn toggle_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct OpenChoice {
    made_while_researching: bool,
    is_open: bool,
}

fn kind_word_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Think => "Think",
        ActivityKind::Search => "Search",
        ActivityKind::Read => "Read",
    }
}

fn kind_glyph_of(kind: ActivityKind) -> AnyElement {
    match kind {
        ActivityKind::Think => BrainIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        ActivityKind::Search => SearchIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
        ActivityKind::Read => FileTextIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element(),
    }
}

fn kind_tile_of(seed: &'static ActivitySeed) -> AnyElement {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return BrandTile::new()
            .brand(brand)
            .size(BrandTileSize::Lg)
            .title(title)
            .into_any_element();
    }
    div()
        .look(kind_tile_look())
        .data("aria-hidden", true)
        .child(kind_glyph_of(seed.kind))
        .into_any_element()
}

fn subline_of(seed: &ActivitySeed, status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return seed.done_summary;
    }
    seed.detail
}

fn status_key_of(status: CallStatus) -> &'static str {
    if status == CallStatus::Done {
        return "done";
    }
    "running"
}

fn timespan_of(run: &ActivityRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn headline_of(is_researching: bool, duration: &str) -> String {
    if is_researching {
        return "Researching".to_string();
    }
    format!("Researched in {duration}")
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

fn is_open_of(choice: Option<OpenChoice>, is_researching: bool) -> bool {
    let Some(choice) = choice else {
        return is_researching;
    };
    if choice.made_while_researching != is_researching {
        return is_researching;
    }
    choice.is_open
}

struct ActivityRow {
    key: Key,
    run: ActivityRun,
    is_last: bool,
}

component!(ActivityRow);

impl ActivityRow {
    #[track_caller]
    pub fn new(run: ActivityRun) -> Self {
        Self {
            key: Key::here(),
            run,
            is_last: false,
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }
}

impl RenderOnce for ActivityRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { run, is_last, .. } = self;

        let seed = seed_of(run.id);
        let is_running = run.status == CallStatus::Running;
        let subline = subline_of(seed, run.status);
        let status_key = status_key_of(run.status);

        div()
            .look(row_look())
            .when(!is_last, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().border)
                                .absolute()
                                .left_3p5()
                                .top_8()
                                .bottom_1()
                                .w_px(),
                        )
                        .data("aria-hidden", true),
                )
            })
            .child(kind_tile_of(seed))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_7()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .truncate()
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(seed.title),
                            )
                            .child(CallStatusMark::new().status(run.status))
                            .child(
                                LiveDuration::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_auto()
                                            .w_10()
                                            .flex_shrink_0()
                                            .text_right()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .item(timespan_of(&run))
                                    .is_running(is_running),
                            ),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_h_5()
                                    .text_xs()
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().foreground.opacity(0.7)))
                                    .child(kind_word_of(seed.kind)),
                            )
                            .child(
                                div()
                                    .look(Look::new())
                                    .data("aria-hidden", true)
                                    .child(" · "),
                            )
                            .children([status_key].into_iter().map(|shown_key| {
                                div()
                                    .id(shown_key)
                                    .look(
                                        Look::new()
                                            .transition(Moves::OPACITY, 300, Curve::Default)
                                            .starting(|look| look.opacity(0.0)),
                                    )
                                    .child(subline)
                            })),
                    ),
            )
    }
}

pub struct ActivityTimeline {
    key: Key,
    activity: Vec<ActivityRun>,
    is_researching: bool,
    started_at: Option<f64>,
    ended_at: Option<f64>,
}

component!(ActivityTimeline);

#[allow(dead_code)]
impl ActivityTimeline {
    #[track_caller]
    pub fn new(activity: Vec<ActivityRun>) -> Self {
        Self {
            key: Key::here(),
            activity,
            is_researching: false,
            started_at: None,
            ended_at: None,
        }
    }

    pub fn is_researching(mut self, is_researching: bool) -> Self {
        self.is_researching = is_researching;
        self
    }

    pub fn started_at(mut self, started_at: Option<f64>) -> Self {
        self.started_at = started_at;
        self
    }

    pub fn ended_at(mut self, ended_at: Option<f64>) -> Self {
        self.ended_at = ended_at;
        self
    }
}

impl RenderOnce for ActivityTimeline {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            activity,
            is_researching,
            started_at,
            ended_at,
            ..
        } = self;

        let choice = use_signal(window, cx, || None::<OpenChoice>);
        let panel_id = use_id(window, cx);
        let span = Timespan {
            started_at,
            ended_at,
        };
        let end = ended_at.unwrap_or_default();
        let elapsed = elapsed_of(span, end);
        let duration = format_duration(elapsed);
        let headline = headline_of(is_researching, &duration);
        let is_open = is_open_of(choice(), is_researching);
        let steps = count_of(activity.len(), "step", None);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open)]);
        let last_index = activity.len().checked_sub(1);
        let toggle = {
            let is_open = is_open.clone();
            let is_researching = is_researching.clone();
            move |_| {
                let next = OpenChoice {
                    made_while_researching: is_researching,
                    is_open: !is_open,
                };
                choice.set(Some(next));
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .rounded(theme().radius_xl)
                    .p_1p5()
                    .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            )
            .child(
                html::button()
                    .look(toggle_look())
                    .aria_expanded(is_open)
                    .on_click(toggle)
                    .child(
                        CompassIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .size_4()
                                .flex_shrink_0(),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WordRoll::new().text(headline)),
                    )
                    .when(is_researching, |parent| {
                        parent.child(
                            LiveDuration::new()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .w_10()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .item(span)
                                .is_running(true),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .ml_auto()
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(steps),
                    )
                    .child(ChevronDownIcon::new().look(own_chevron_look)),
            )
            .child(
                Fold::new().open(is_open).id(panel_id).child(
                    div()
                        .look(Look::new().flex().flex_col().px_2().pt_2().pb_1p5())
                        .role(Role::List)
                        .aria_label("Research steps")
                        .children(activity.into_iter().enumerate().map(|(index, run)| {
                            ActivityRow::new(run)
                                .key(format!("{:?}", run.id))
                                .is_last(last_index == Some(index))
                        })),
                ),
            )
    }
}
