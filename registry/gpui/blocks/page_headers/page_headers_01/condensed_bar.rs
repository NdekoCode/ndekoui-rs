use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::PencilIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chip::Chip;

fn bar_look() -> Look {
    Look::new()
        .bg(theme().background)
        .hairline_b()
        .border_color(theme().border)
        .absolute()
        .left_0()
        .right_0()
        .top_0()
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
}

fn shown_look() -> Look {
    Look::new().translate_y(px(0.0)).opacity(1.0)
}

fn hidden_look() -> Look {
    Look::new().translate_y(relative(-1.0)).opacity(0.0)
}

fn place_of(is_shown: bool) -> Look {
    if is_shown {
        return shown_look();
    }
    hidden_look()
}

pub struct CondensedBar {
    key: Key,
    is_shown: bool,
    title: String,
    status_label: &'static str,
    status_color: &'static str,
    progress: f64,
    on_edit: EventHandler<()>,
}

component!(CondensedBar);
ndekoui_gpui::default_new!(CondensedBar);

#[allow(dead_code)]
impl CondensedBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_shown: false,
            title: String::new(),
            status_label: "",
            status_color: "",
            progress: 0.0,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn status_label(mut self, status_label: &'static str) -> Self {
        self.status_label = status_label;
        self
    }

    pub fn status_color(mut self, status_color: &'static str) -> Self {
        self.status_color = status_color;
        self
    }

    pub fn progress(mut self, progress: f64) -> Self {
        self.progress = progress;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for CondensedBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_shown,
            title,
            status_label,
            status_color,
            progress,
            on_edit,
            ..
        } = self;

        let progress_style = Look::new().scale_x(progress as f32);
        let place = place_of(is_shown);
        let own_bar_look = cn([bar_look(), place]);
        let is_away = !is_shown;
        html::tag()
            .look(own_bar_look)
            .inert(is_away)
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .h_12()
                            .max_w(rems(64.0))
                            .items_center()
                            .gap_3()
                            .px_4()
                            .at_container(px(672.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(title),
                    )
                    .child(
                        Chip::new()
                            .color(css_color(status_color))
                            .child(status_label),
                    )
                    .child(div().look(Look::new().flex_1()))
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_edit.call(()))
                            .child(PencilIcon::new())
                            .child("Edit"),
                    ),
            )
            .child(
                div().look(cn([
                    progress_style,
                    Look::new()
                        .bg(theme().primary)
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h_0p5()
                        .origin(0.0, 0.5),
                ])),
            )
    }
}
