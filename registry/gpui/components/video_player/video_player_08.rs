use gpui::{KeyDownEvent, Rgba, Role};
use ndekoui_gpui::control::{prevent_default, stop_propagation};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowLeftRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{
    MediaClock, MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::media_scrubber::use_scrub;
use crate::components::ui::video_player::{VideoPlayer, VideoStage};

use super::parts::control_row::card_look;
use super::parts::scene::{Scene, SceneKind};

const DURATION: f64 = 52_000.0;

const STEP: f64 = 0.05;

fn root_look() -> Look {
    Look::new().w_full().max_w(rems(42.0)).p_3()
}

fn cut_look() -> Look {
    Look::new().absolute().inset_0()
}

/// The colours of the first cut, written for the footage.
const EARLY_FILTER: &str = "brightness(1.1) contrast(0.75) saturate(0.5)";

/// The first cut before its colours were worked on: brighter, with less contrast and half the
/// saturation.
fn early_color_of(color: Hsla) -> Hsla {
    let Rgba { r, g, b, a } = color.into();
    let [r, g, b] = [r, g, b].map(|channel| (channel * 1.1 - 0.5) * 0.75 + 0.5);
    let gray = r * 0.213 + g * 0.715 + b * 0.072;
    let [r, g, b] = [r, g, b].map(|channel| gray + (channel - gray) * 0.5);
    Rgba { r, g, b, a }.into()
}

fn divider_look() -> Look {
    Look::new()
        .group("divider")
        .absolute()
        .inset_0()
        .z(10)
        .cursor_ew_resize()
        .select_none()
}

fn line_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .w_0p5()
        .translate_x(relative(-0.5))
        .bg(white())
        .shadow_css(&[BoxShadow::new(px(0.0), px(0.0), black().opacity(0.4)).blur_radius(px(4.0))])
}

fn grip_look() -> Look {
    Look::new()
        .absolute()
        .top_1_2()
        .left_1_2()
        .flex()
        .size_8()
        .translate(relative(-0.5), relative(-0.5))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(white())
        .text_color(black())
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.3)).blur_radius(px(4.0))])
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .group_focus_visible("divider", |look| {
            look.ring(px(3.0), theme().ring.opacity(0.5))
        })
        .group_data("divider", "dragging", |look| look.scale(1.1))
        .motion_reduce(|look| look.no_transition())
        .svg_look(|look| look.size_4())
}

fn name_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_3()
        .rounded(theme().radius_md)
        .bg(black().opacity(0.6))
        .px_2()
        .py_0p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(white())
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn moved_share_of(key: &str, share: f64) -> Option<f64> {
    let target = match key {
        "ArrowLeft" | "ArrowDown" => share - STEP,
        "ArrowRight" | "ArrowUp" => share + STEP,
        "Home" => 0.0,
        "End" => 1.0,
        _ => return None,
    };
    let bounded = target.clamp(0.0, 1.0);
    Some(bounded)
}

fn percent_of(share: f64) -> f64 {
    let percent = share * 100.0;
    percent.round()
}

fn clip_style_of(share: f64) -> Look {
    let hidden = (1.0 - share) * 100.0;
    Look::new().clip(0.0, hidden as f32 / 100.0, 0.0, 0.0)
}

fn line_style_of(share: f64) -> Look {
    let left = share * 100.0;
    Look::new().left(relative(left as f32 / 100.0))
}

fn name_tone_of(is_visible: bool) -> Look {
    if is_visible {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn split_words_of(share: f64) -> String {
    let percent = percent_of(share);
    format!("{percent}% first cut")
}

pub struct VideoPlayer08 {
    key: Key,
}

component!(VideoPlayer08);
ndekoui_gpui::default_new!(VideoPlayer08);

#[allow(dead_code)]
impl VideoPlayer08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let share = use_signal(window, cx, || 0.5_f64);
        let set_share = use_callback(window, cx, {
            let share = share.clone();
            move |next: f64| share.set(next)
        });
        let scrub = use_scrub(window, cx, set_share);
        let press_key = {
            let share = share.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                let Some(next) = moved_share_of(&key, share()) else {
                    return;
                };
                prevent_default();
                stop_propagation();
                share.set(next);
            }
        };
        let has_first = share() > 0.2;
        let has_final = share() < 0.8;
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                VideoPlayer::new()
                    .look(Look::new().rounded(theme().radius_lg))
                    .player(player)
                    .label("Compare two cuts")
                    .child(
                        VideoStage::new()
                            .player(player)
                            .shows_play(false)
                            .child(
                                div()
                                    .look(cut_look())
                                    .child(Scene::new(SceneKind::Coast).time(player.position())),
                            )
                            .child(
                                div().look(cn([cut_look(), clip_style_of(share())])).child(
                                    Scene::new(SceneKind::Coast)
                                        .grade(early_color_of)
                                        .filter(EARLY_FILTER)
                                        .time(player.position()),
                                ),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(divider_look())
                            .role(Role::Slider)
                            .tabindex(0)
                            .aria_label("Divider between the two cuts")
                            .aria_min_numeric_value(0f64)
                            .aria_max_numeric_value(100f64)
                            .aria_numeric_value(percent_of(share()))
                            .aria_value(split_words_of(share()))
                            .data("dragging", scrub.is_dragging())
                            .on_key_down(press_key)
                            .child(scrub.layer())
                            .child(
                                div()
                                    .look(cn([
                                        name_look(),
                                        Look::new().left_3(),
                                        name_tone_of(has_first),
                                    ]))
                                    .child("First cut"),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        name_look(),
                                        Look::new().right_3(),
                                        name_tone_of(has_final),
                                    ]))
                                    .child("Final cut"),
                            )
                            .child(
                                div().look(cn([line_look(), line_style_of(share())])).child(
                                    div().look(grip_look()).child(ArrowLeftRightIcon::new()),
                                ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2().pt_2())
                    .child(
                        PlayButton::new()
                            .player(player)
                            .variant(ButtonVariant::Ghost),
                    )
                    .child(
                        MediaSeekBar::new()
                            .player(player)
                            .label("Seek in both cuts"),
                    )
                    .child(MediaClock::new().player(player)),
            )
    }
}
