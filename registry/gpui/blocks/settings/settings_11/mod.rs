pub mod grid;
pub mod model;

use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::ToastOptions;
use ndekoui_gpui::{html, toast};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

use self::grid::MatrixGrid;
use self::model::{Matrix, PRESETS, Preset};

fn preset_segments() -> Vec<Segment> {
    let presets = PRESETS.into_iter();
    let segments = presets.map(|preset| Segment::new(preset.label(), preset.label()));
    segments.collect()
}

fn body_look_of(is_paused: bool) -> Look {
    if is_paused {
        return Look::new()
            .opacity(0.5)
            .transition(Moves::OPACITY, 200, Curve::Default);
    }
    Look::new().transition(Moves::OPACITY, 200, Curve::Default)
}

struct SaveBar {
    key: Key,
    matrix: Signal<Matrix>,
}

component!(SaveBar);

impl SaveBar {
    #[track_caller]
    pub fn new(matrix: Signal<Matrix>) -> Self {
        Self {
            key: Key::here(),
            matrix,
        }
    }
}

impl RenderOnce for SaveBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { matrix, .. } = self;

        let matrix = matrix;
        div()
            .look(
                Look::new()
                    .bg(theme().popover)
                    .ring(theme().hairline, theme().border)
                    .sticky()
                    .bottom_4()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .py_2()
                    .pr_2()
                    .pl_4()
                    .shadow_lg()
                    .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
                    .motion_reduce(|look| look.no_transition())
                    .starting(|look| look.translate_y(rems(0.5)).opacity(0.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Changes not saved"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .on_click({
                        let matrix = matrix.clone();
                        move |_| matrix.write().discard()
                    })
                    .child("Discard"),
            )
            .child(
                Button::new()
                    .on_click(move |_| {
                        matrix.write().save();
                        toast::success("Notifications saved", ToastOptions::new());
                    })
                    .child("Save"),
            )
    }
}

pub struct Settings11 {
    key: Key,
}

component!(Settings11);
ndekoui_gpui::default_new!(Settings11);

#[allow(dead_code)]
impl Settings11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let matrix = use_signal(window, cx, Matrix::new);
        let pause_id = use_id(window, cx);
        let is_paused = matrix.read().is_paused;
        let is_changed = matrix.read().is_changed();
        let preset = matrix.read().preset();
        let reach = matrix.read().reach_text();
        let message = matrix.read().spoken.clone();
        let apply = {
            let matrix = matrix.clone();
            move |label: String| {
                if let Some(preset) = Preset::named(&label) {
                    matrix.write().apply(preset);
                }
            }
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Notifications"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(reach),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .r#for(pause_id.clone())
                                            .child("Pause everything"),
                                    )
                                    .child(
                                        Switch::new()
                                            .id(pause_id)
                                            .checked(is_paused)
                                            .on_checked_change({
                                                let matrix = matrix.clone();
                                                move |next: bool| matrix.write().is_paused = next
                                            }),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .flex_col()
                                    .gap_6()
                                    .rounded(theme().radius_xl)
                                    .p_5()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))]),
                            )
                            .child(
                                Segments::new()
                                    .look(Look::new().max_w_full().self_start().overflow_x_scroll())
                                    .label("Ready made choices")
                                    .value(preset)
                                    .segments(preset_segments())
                                    .on_value_change(apply),
                            )
                            .child(
                                div()
                                    .look(body_look_of(is_paused))
                                    .child(MatrixGrid::new(matrix)),
                            ),
                    )
                    .when(is_changed, |parent| parent.child(SaveBar::new(matrix))),
            )
            .child(LiveRegion::new().message(message))
    }
}
