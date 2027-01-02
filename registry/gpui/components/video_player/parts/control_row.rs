use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{MediaClock, MediaPlayer, PlayButton, VolumeControl};
use crate::components::ui::button::ButtonVariant;
use crate::components::ui::media_scrubber::share_of;
use crate::components::ui::video_player::FullscreenButton;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const MARK_MARGIN: Pixels = px(12.0);

/// The rail around the marks is a `container()`.
pub fn mark_style_of(at: f64, duration: f64) -> Look {
    let percent = (share_of(at, duration) * 100.0) as f32;
    Look::new().using(move |look, vars| {
        let last = vars.cqw(100.0) - MARK_MARGIN;
        let place = vars.cqw(percent).min(last);
        look.left(place.max(MARK_MARGIN))
    })
}

pub struct ControlRow {
    key: Key,
    player: MediaPlayer,
    children: Vec<AnyElement>,
}

component!(ControlRow);

#[allow(dead_code)]
impl ControlRow {
    #[track_caller]
    pub fn new(player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            player,
            children: Vec::new(),
        }
    }
}

impl ParentElement for ControlRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ControlRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            player, children, ..
        } = self;

        div()
            .look(Look::new().flex().items_center().gap_1())
            .child(
                PlayButton::new()
                    .player(player)
                    .variant(ButtonVariant::Ghost),
            )
            .child(
                VolumeControl::new()
                    .slider_look(Look::new().below_container(px(448.0), |look| look.hidden()))
                    .player(player),
            )
            .child(
                MediaClock::new()
                    .look(Look::new().text_color(theme().foreground).ml_3())
                    .player(player),
            )
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                    .children(children)
                    .child(FullscreenButton::new().player(player)),
            )
    }
}
