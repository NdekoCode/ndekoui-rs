use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::slider::{Slider, SliderControl, SliderThumb};

use super::model::{VOICE_BARS, clock_of, voice_height_of};
use super::store::{Store, act};

fn play_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .text_color(theme().primary_foreground)
        .size_8()
        .flex_shrink_0()
        .cursor_pointer()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn wave_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap(px(2.0))
        .rounded(theme().radius_sm)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn bar_look() -> Look {
    Look::new()
        .h_full()
        .min_w_0()
        .flex_1()
        .origin(0.5, 0.5)
        .rounded_full()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn bar_tone_of(is_heard: bool) -> Look {
    if is_heard {
        return Look::new().bg(theme().primary);
    }
    Look::new().bg(theme().foreground.opacity(0.2))
}

fn play_label_of(is_sounding: bool) -> &'static str {
    if is_sounding {
        return "Pause the voice message";
    }
    "Play the voice message"
}

pub struct VoiceBubble {
    key: Key,
    store: Store,
    id: u32,
}

component!(VoiceBubble);

#[allow(dead_code)]
impl VoiceBubble {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            id: 0,
        }
    }

    pub fn id(mut self, id: u32) -> Self {
        self.id = id;
        self
    }
}

impl RenderOnce for VoiceBubble {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, id, .. } = self;

        let seconds = store.read().voice_seconds(id);
        let heard = store.read().heard(id);
        let is_sounding = store.read().is_sounding(id);
        let part = heard / seconds.max(1.0);
        let reached = part * VOICE_BARS as f64;
        let mut shown = seconds;
        if heard > 0.0 {
            shown = seconds - heard;
        }
        let position = (part * 100.0).round();
        let spoken_position = format!("{} of {}", clock_of(heard), clock_of(seconds));
        let seek = move |values: Vec<f64>| {
            let percent = values.first().copied().unwrap_or(0.0);
            act(store, |chat| chat.seek_voice(id, percent / 100.0));
        };
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .w_full()
                    .max_w_72()
                    .items_center()
                    .gap_2p5()
                    .rounded(theme().radius_2xl)
                    .p_2()
                    .pr_3p5(),
            )
            .child(
                html::button()
                    .look(play_look())
                    .aria_label(play_label_of(is_sounding))
                    .on_click({
                        let id = id.clone();
                        move |_| act(store, |chat| chat.toggle_voice(id))
                    })
                    .map(|parent| {
                        if is_sounding {
                            return parent.child(PauseIcon::new().look(Look::new().size_3p5()));
                        }
                        parent.child(PlayIcon::new().look(Look::new().size_3p5()))
                    }),
            )
            .child(
                Slider::new()
                    .look(Look::new().min_w_0().flex_1())
                    .value(vec![position])
                    .on_value_change(seek)
                    .child(
                        SliderControl::new()
                            .look(wave_look())
                            .children((0..VOICE_BARS).map(|bar| {
                                let is_heard = (bar as f64) < reached;
                                let height = voice_height_of(id, bar) as f32;
                                div()
                                    .id(bar)
                                    .look(cn([
                                        bar_look(),
                                        bar_tone_of(is_heard),
                                        Look::new().scale_y(height),
                                    ]))
                                    .data("aria-hidden", true)
                            }))
                            .child(
                                SliderThumb::new()
                                    .look(Look::new().size_0())
                                    .aria_label("Position in the voice message")
                                    .value_text(Callback::new(move |_| spoken_position.clone())),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_8()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(clock_of(shown)),
            )
    }
}
