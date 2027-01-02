use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::slider::Slider;

const INITIAL_DIFFICULTIES: [f64; 2] = [2.0, 7.0];
const MAX_DIFFICULTY: f64 = 10.0;

fn value_bubble_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .left_full()
        .top_1_2()
        .ml_2p5()
        .translate_y(relative(-0.5))
        .origin(0.0, 0.5)
        .whitespace_nowrap()
        .rounded(theme().radius_lg)
        .px_2()
        .py_1()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().popover_foreground)
        .var("bubble-top", theme().popover)
        .var("bubble-bottom", mix(theme().popover, theme().primary, 0.91))
        .gradient(
            180.0,
            &[
                (theme().popover, 0.0),
                (mix(theme().popover, theme().primary, 0.91), 1.0),
            ],
        )
        .ring(theme().hairline, theme().border)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(6.0))
                .spread_radius(px(-1.0)),
            BoxShadow::new(px(0.0), px(2.0), black().opacity(0.06))
                .blur_radius(px(4.0))
                .spread_radius(px(-2.0)),
        ])
        .scale(0.95)
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .group_data("thumb", "dragging", |look| look.scale(1.0).opacity(1.0))
        .group_data("thumb", "has-focus-visible", |look| {
            look.scale(1.0).opacity(1.0)
        })
}

fn difficulty_text_at(difficulties: &[f64], index: usize) -> String {
    let found = difficulties.get(index);
    let difficulty = found.copied().unwrap_or_default();
    difficulty.to_string()
}

fn thumb_labels() -> Vec<String> {
    vec![
        "Lowest difficulty".to_string(),
        "Highest difficulty".to_string(),
    ]
}

pub struct Slider24 {
    key: Key,
}

component!(Slider24);
ndekoui_gpui::default_new!(Slider24);

#[allow(dead_code)]
impl Slider24 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Slider24 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let difficulties = use_signal(window, cx, || INITIAL_DIFFICULTIES.to_vec());
        let value = difficulties();
        let change_difficulties = {
            let difficulties = difficulties.clone();
            move |next_difficulties: Vec<f64>| difficulties.set(next_difficulties)
        };
        let render_difficulty = move |index: usize| {
            let difficulty = difficulty_text_at(&difficulties.read(), index);
            div()
                .look(value_bubble_look())
                .data("aria-hidden", true)
                .child(difficulty)
                .into_any_element()
        };
        div()
            .look(Look::new().flex().w_full().max_w_80().flex_col().gap_3())
            .child(Label::new().child("Difficulty range"))
            .child(
                div()
                    .look(Look::new().flex().h_40().justify_center())
                    .child(
                        Slider::new()
                            .value(value)
                            .on_value_change(change_difficulties)
                            .max(MAX_DIFFICULTY)
                            .orientation(Orientation::Vertical)
                            .thumb_labels(thumb_labels())
                            .thumb_content(Callback::new(render_difficulty)),
                    ),
            )
    }
}
