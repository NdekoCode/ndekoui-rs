use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_reactive_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ScanIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::scan_cells::ScanCells;
use super::parts::scan_pattern::{BADGE_GAP, CARD_PADDING, GRID, grains_of};
use super::parts::use_hover::use_hover;

const READY_HOLD_MS: f64 = 1500.0;

const SCANNED_HOLD_MS: f64 = 3700.0;

const REGROW_HOLD_MS: f64 = 1200.0;

const SAMPLE_CODE: &str = "ndekoui-entry-0042";

fn phases() -> Vec<Segment> {
    vec![
        Segment::new("ready", "Ready"),
        Segment::new("scanned", "Scanned"),
    ]
}

fn phase_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return "scanned";
    }
    "ready"
}

fn status_line_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return SCANNED_LABEL;
    }
    READY_LABEL
}

pub struct Badge14 {
    key: Key,
}

component!(Badge14);
ndekoui_gpui::default_new!(Badge14);

#[allow(dead_code)]
impl Badge14 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Badge14 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_scanned = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let hover = use_hover(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(READY_HOLD_MS, {
                    let is_scanned = is_scanned.clone();
                    move || is_scanned.set(true)
                }),
                AutoplayStep::new(SCANNED_HOLD_MS, {
                    let is_scanned = is_scanned.clone();
                    move || is_scanned.set(false)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(REGROW_HOLD_MS)
                .on_reset({
                    let is_scanned = is_scanned.clone();
                    move || is_scanned.set(false)
                })
                .enabled(!hover.is_hovered()),
        );
        let kept = use_kept_height(window, cx);
        let choose = {
            let announcement = announcement.clone();
            let is_scanned = is_scanned.clone();
            move |phase: String| {
                let is_scanned_now = phase == "scanned";
                is_scanned.set(is_scanned_now);
                let line = status_line_of(is_scanned_now);
                announcement.set(line.to_string());
            }
        };
        let scanned = is_scanned();
        html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_5(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(ScanBadge::new().value(SAMPLE_CODE).is_scanned(scanned))
            .child(
                Segments::new()
                    .value(phase_of(scanned))
                    .segments(phases())
                    .on_value_change(choose)
                    .label("Scan state"),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}

fn unit_style_look() -> Look {
    Look::new().using(|look, vars| look.var("u", px(9.0).min(vars.cqw(3.4))))
}

const LABEL_AT_MS: u64 = 1100;

const FILL_DELAY_MS: u64 = 400;

const FILL_MS: u64 = 900;

const DRAIN_MS: u64 = 200;

const STILL_FADE_MS: u64 = 200;

fn status_row_look() -> Look {
    Look::new().flex().items_center().gap_1p5()
}

const READY_LABEL: &str = "Ready to scan";

const SCANNED_LABEL: &str = "Scanned";

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn badge_look() -> Look {
    Look::new()
        .relative()
        .z(10)
        .h_6()
        .gap_0()
        .overflow_hidden()
        .rounded_full()
        .px_2p5()
        .transition(Moves::COLORS | Moves::SHADOW, 300, Curve::Default)
        .when_data("scanned=true", |look| {
            look.text_color(theme().success_foreground)
                .ring_color(theme().success.opacity(0.3))
        })
}

fn card_style() -> Look {
    Look::new().using(move |look, vars| look.p(vars.px("u") * CARD_PADDING as f32))
}

fn code_style() -> Look {
    Look::new().using(move |look, vars| look.w(vars.px("u") * GRID as f32))
}

fn badge_style() -> Look {
    Look::new().using(move |look, vars| look.mt(vars.px("u") * BADGE_GAP as f32))
}

fn landing_delay_of(is_still: bool) -> u64 {
    if is_still {
        return 0;
    }
    LABEL_AT_MS
}

fn status_key_of(is_scanned: bool) -> &'static str {
    if is_scanned {
        return "scanned";
    }
    "ready"
}

fn fill_opacity_of(is_filled: bool) -> f32 {
    if is_filled {
        return 1.0;
    }
    0.0
}

fn fill_style_of(is_filled: bool, is_still: bool) -> Look {
    if is_still {
        return Look::new().opacity(fill_opacity_of(is_filled)).transition(
            Moves::OPACITY,
            STILL_FADE_MS,
            Curve::Linear,
        );
    }
    if is_filled {
        return Look::new()
            .scale_y(1.0)
            .transition(Moves::MOVE, FILL_MS, Curve::InOutStrong)
            .transition_delay(FILL_DELAY_MS);
    }
    Look::new()
        .scale_y(0.0)
        .transition(Moves::MOVE, DRAIN_MS, Curve::OutStrong)
}

#[track_caller]
fn use_landed(window: &mut Window, cx: &mut App, is_scanned: bool, landing_ms: u64) -> bool {
    let has_landed = use_signal(window, cx, || is_scanned);
    use_reactive_cleanup_effect(window, cx, (is_scanned, landing_ms), {
        let has_landed = has_landed.clone();
        move |(is_scanned, landing_ms)| {
            let landed = has_landed();
            if !is_scanned {
                if landed {
                    has_landed.set(false);
                }
                return;
            }
            if landed {
                return;
            }
            let timer = start_timeout(
                {
                    let has_landed = has_landed.clone();
                    move || has_landed.set(true)
                },
                landing_ms,
            );
            on_cleanup(move || timer.clear());
        }
    });
    let landed = has_landed();
    is_scanned && landed
}

struct Status {
    key: Key,
    is_scanned: bool,
    ready_label: &'static str,
    scanned_label: &'static str,
}

component!(Status);

impl Status {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_scanned: false,
            ready_label: "",
            scanned_label: "",
        }
    }

    pub fn is_scanned(mut self, is_scanned: bool) -> Self {
        self.is_scanned = is_scanned;
        self
    }

    pub fn ready_label(mut self, ready_label: &'static str) -> Self {
        self.ready_label = ready_label;
        self
    }

    pub fn scanned_label(mut self, scanned_label: &'static str) -> Self {
        self.scanned_label = scanned_label;
        self
    }
}

impl RenderOnce for Status {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_scanned,
            ready_label,
            scanned_label,
            ..
        } = self;

        if is_scanned {
            return div()
                .look(status_row_look())
                .child(CheckIcon::new().stroke_width(2.25))
                .child(scanned_label)
                .into_any_element();
        }
        div()
            .look(status_row_look())
            .child(ScanIcon::new())
            .child(ready_label)
            .into_any_element()
    }
}

struct ScanBadge {
    key: Key,
    value: String,
    is_scanned: bool,
    ready_label: &'static str,
    scanned_label: &'static str,
    look: Option<Look>,
}

component!(ScanBadge);

#[allow(dead_code)]
impl ScanBadge {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            value: String::new(),
            is_scanned: false,
            ready_label: READY_LABEL,
            scanned_label: SCANNED_LABEL,
            look: None,
        }
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn is_scanned(mut self, is_scanned: bool) -> Self {
        self.is_scanned = is_scanned;
        self
    }

    pub fn ready_label(mut self, ready_label: &'static str) -> Self {
        self.ready_label = ready_label;
        self
    }

    pub fn scanned_label(mut self, scanned_label: &'static str) -> Self {
        self.scanned_label = scanned_label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ScanBadge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            is_scanned,
            ready_label,
            scanned_label,
            look,
            ..
        } = self;

        let reduced_motion = use_prefers_reduced_motion(window, cx);
        let is_still = reduced_motion();

        let is_label_scanned = use_landed(window, cx, is_scanned, landing_delay_of(is_still));
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().container().w_full(), caller_looks]);
        let fill_style = fill_style_of(is_scanned, is_still);
        div().look(looks).child(
            div()
                .look(cn([
                    unit_style_look(),
                    Look::new()
                        .mx_auto()
                        .flex()
                        .w_fit()
                        .flex_col()
                        .items_center(),
                ]))
                .child(
                    div().look(cn([card_style(), card_look()])).child(
                        div()
                            .look(cn([code_style(), Look::new().relative().aspect_square()]))
                            .child(
                                ScanCells::new(grains_of(&value))
                                    .is_fallen(is_scanned)
                                    .is_still(is_still),
                            ),
                    ),
                )
                .child(
                    Badge::new()
                        .look(cn([badge_style(), badge_look()]))
                        .variant(BadgeVariant::Outline)
                        .data("scanned=true", is_label_scanned)
                        .child(
                            div().look(cn([
                                fill_style,
                                Look::new()
                                    .bg(theme().success.opacity(0.1))
                                    .absolute()
                                    .inset_0()
                                    .origin(0.5, 1.0),
                            ])),
                        )
                        .child(
                            AnimatedSize::new()
                                .r#as(AnimatedSizeAs::Span)
                                .axis(SizeAxis::Width)
                                .content_look(Look::new().relative().flex())
                                .child(
                                    Swap::new()
                                        .swap_key(status_key_of(is_label_scanned))
                                        .content(move || {
                                            Status::new()
                                                .is_scanned(is_label_scanned)
                                                .ready_label(ready_label)
                                                .scanned_label(scanned_label)
                                        }),
                                ),
                        ),
                ),
        )
    }
}
