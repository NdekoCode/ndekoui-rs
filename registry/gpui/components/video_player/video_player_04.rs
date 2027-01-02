use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LayoutIcon, PanelRightIcon, PictureInPictureIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, PlayButton, use_media_player,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};

use super::parts::control_row::{ControlRow, card_look};
use super::parts::scene::{Scene, SceneKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Layout {
    Beside,
    Theatre,
    Corner,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Clip {
    title: &'static str,
    maker: &'static str,
    duration: f64,
    scene: SceneKind,
}

const CLIPS: [Clip; 3] = [
    Clip {
        title: "Late drive through town",
        maker: "Field Notes",
        duration: 134_000.0,
        scene: SceneKind::City,
    },
    Clip {
        title: "A morning with the boats",
        maker: "Field Notes",
        duration: 98_000.0,
        scene: SceneKind::Coast,
    },
    Clip {
        title: "Above the orchards",
        maker: "Ines Okafor",
        duration: 76_000.0,
        scene: SceneKind::Balloon,
    },
];

fn root_look() -> Look {
    Look::new()
        .container()
        .relative()
        .w_full()
        .max_w(rems(56.0))
        .overflow_hidden()
        .p_3()
}

fn grid_look() -> Look {
    Look::new().grid().gap_3()
}

fn beside_grid_look() -> Look {
    Look::new().at_container(px(672.0), |look| {
        look.grid_columns(&[Track::Fr(1.0), Track::Rem(15.0)])
    })
}

fn seat_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .aspect_ratio(16.0 / 9.0)
        .rounded(theme().radius_lg)
}

fn corner_video_look() -> Look {
    Look::new()
        .absolute()
        .right_3()
        .bottom_3()
        .z(20)
        .w(rems(13.0))
        .rounded(theme().radius_lg)
        .shadow_css(
            &[BoxShadow::new(px(0.0), px(8.0), black().opacity(0.24)).blur_radius(px(24.0))],
        )
}

fn seated_video_look() -> Look {
    Look::new().rounded(theme().radius_lg)
}

fn away_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_full()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .text_size(px(13.0))
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_1p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn current_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
}

fn thumb_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .block()
        .aspect_ratio(16.0 / 9.0)
        .w_20()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(theme().radius_sm)
}

fn grid_look_of(layout: Layout) -> Look {
    match layout {
        Layout::Theatre => Look::new(),
        _ => beside_grid_look(),
    }
}

fn video_look_of(layout: Layout) -> Look {
    match layout {
        Layout::Corner => corner_video_look(),
        _ => seated_video_look(),
    }
}

fn row_look_of(is_current: bool) -> Look {
    if is_current {
        return current_row_look();
    }
    Look::new()
}

fn theatre_label_of(layout: Layout) -> &'static str {
    match layout {
        Layout::Theatre => "Leave theatre view",
        _ => "Theatre view",
    }
}

fn toggled_theatre_of(layout: Layout) -> Layout {
    match layout {
        Layout::Theatre => Layout::Beside,
        _ => Layout::Theatre,
    }
}

fn options_of(clip: Clip) -> MediaOptions {
    MediaOptions::simulated(clip.duration)
}

pub struct VideoPlayer04 {
    key: Key,
}

component!(VideoPlayer04);
ndekoui_gpui::default_new!(VideoPlayer04);

#[allow(dead_code)]
impl VideoPlayer04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(CLIPS[0]));
        let clip = use_signal(window, cx, || CLIPS[0]);
        let layout = use_signal(window, cx, || Layout::Beside);
        let is_corner = layout() == Layout::Corner;
        let pick = {
            let clip = clip.clone();
            let player = player.clone();
            move |next: Clip| {
                clip.set(next);
                player.load(options_of(next));
                player.play();
            }
        };
        div()
            .look(cn([card_look(), root_look()]))
            .child(
                div()
                    .look(cn([grid_look(), grid_look_of(layout())]))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(seat_look())
                                    .when(
                                        is_corner,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(away_look())
                                                        .child("Playing in the corner")
                                                        .child(
                                                            Button::new()
                                                                .r#type("button")
                                                                .variant(ButtonVariant::Outline)
                                                                .on_click({
                                                                    let layout = layout.clone();
                                                                    move |_| layout.set(Layout::Beside)
                                                                })
                                                                .child("Bring the video back"),
                                                        ),
                                                )
                                        },
                                    )
                                    .child(
                                        VideoPlayer::new()
                                            .look(video_look_of(layout()))
                                            .player(player)
                                            .label(clip().title)
                                            .child(
                                                VideoStage::new()
                                                    .player(player)
                                                    .shows_play(!is_corner)
                                                    .child(Scene::new(clip().scene).time(player.position())),
                                            )
                                            .child(
                                                VideoControls::new()
                                                    .player(player)
                                                    .child(
                                                        MediaSeekBar::new()
                                                            .player(player)
                                                            .label(format!("Seek in {}", clip().title)),
                                                    )
                                                    .map(|parent| {
                                                        if is_corner {
                                                            return parent
                                                                .child(
                                                                    PlayButton::new()
                                                                        .player(player)
                                                                        .variant(ButtonVariant::Ghost),
                                                                );
                                                        }
                                                        parent
                                                            .child(
                                                                ControlRow::new(player)
                                                                    .child(
                                                                        Button::new()
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Ghost)
                                                                            .size(ButtonSize::Icon)
                                                                            .aria_label("Play in the corner")
                                                                            .title("Play in the corner")
                                                                            .on_click({
                                                                                let layout = layout.clone();
                                                                                move |_| layout.set(Layout::Corner)
                                                                            })
                                                                            .child(PictureInPictureIcon::new()),
                                                                    )
                                                                    .child(
                                                                        Button::new()
                                                                            .look(
                                                                                Look::new().below_container(px(448.0), |look| look.hidden()),
                                                                            )
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Ghost)
                                                                            .size(ButtonSize::Icon)
                                                                            .aria_label(theatre_label_of(layout()))
                                                                            .title(theatre_label_of(layout()))
                                                                            .on_click({
                                                                                let layout = layout.clone();
                                                                                move |_| layout.set(toggled_theatre_of(layout()))
                                                                            })
                                                                            .map(|parent| {
                                                                                if layout() == Layout::Theatre {
                                                                                    return parent.child(PanelRightIcon::new());
                                                                                }
                                                                                parent.child(LayoutIcon::new())
                                                                            }),
                                                                    ),
                                                            )
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .mt_3()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(clip().title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(clip().maker),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .role(Role::List)
                            .aria_label("More videos")
                            .children(
                                CLIPS
                                    .into_iter()
                                    .map(|option| {
                                        div()
                                            .id(option.title)
                                            .child(
                                                html::button()
                                                    .look(cn([row_look(), row_look_of(option == clip())]))
                                                    .when(
                                                        option == clip(),
                                                        |parent| parent.aria_current("true"),
                                                    )
                                                    .on_click({
                                                        let option = option.clone();
                                                        let pick = pick.clone();
                                                        move |_| pick(option)
                                                    })
                                                    .child(
                                                        div()
                                                            .look(thumb_look())
                                                            .child(Scene::new(option.scene).time(0.0)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().min_w_0())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .line_clamp(2)
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM),
                                                                    )
                                                                    .child(option.title),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(format_clock(option.duration)),
                                                            ),
                                                    ),
                                            )
                                    }),
                            ),
                    ),
            )
    }
}
