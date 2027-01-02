use gpui::Role;
use ndekoui_gpui::control::stop_propagation;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MaximizeIcon, MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::use_pan_zoom::{CanvasView, MAX_ZOOM, MIN_ZOOM, percent_of};

const ZOOM_STEP: f64 = 1.25;

fn group_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .absolute()
        .bottom_3()
        .left_3()
        .flex()
        .items_center()
        .gap_0p5()
        .rounded_full()
        .p_0p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
}

pub struct ZoomControl {
    key: Key,
    view: CanvasView,
    subject: &'static str,
}

component!(ZoomControl);

#[allow(dead_code)]
impl ZoomControl {
    #[track_caller]
    pub fn new(view: CanvasView) -> Self {
        Self {
            key: Key::here(),
            view,
            subject: "",
        }
    }

    pub fn subject(mut self, subject: &'static str) -> Self {
        self.subject = subject;
        self
    }
}

impl RenderOnce for ZoomControl {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { view, subject, .. } = self;

        let percent = view.percent();
        let smallest = percent_of(MIN_ZOOM);
        let largest = percent_of(MAX_ZOOM);
        let is_smallest = percent <= smallest;
        let is_largest = percent >= largest;
        let reset_label = format!("Zoom {percent}%. Reset to 100%");
        let fit_label = format!("Fit {subject} in view");
        html::tag()
            .on_pointer_down(|_| stop_propagation())
            .look(group_look())
            .role(Role::Group)
            .aria_label("Zoom")
            .child(
                Button::new()
                    .look(Look::new().rounded_full())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Zoom out")
                    .disabled(is_smallest)
                    .focusable_when_disabled(true)
                    .on_click({
                        let view = view.clone();
                        move |_| view.zoom_step(1.0 / ZOOM_STEP)
                    })
                    .child(MinusIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().w_12().rounded_full().px_0().tabular())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .aria_label(reset_label)
                    .on_click({
                        let view = view.clone();
                        move |_| view.zoom_to(1.0)
                    })
                    .child(format!("{percent}%")),
            )
            .child(
                Button::new()
                    .look(Look::new().rounded_full())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Zoom in")
                    .disabled(is_largest)
                    .focusable_when_disabled(true)
                    .on_click({
                        let view = view.clone();
                        move |_| view.zoom_step(ZOOM_STEP)
                    })
                    .child(PlusIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().rounded_full())
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(fit_label)
                    .on_click(move |_| view.fit())
                    .child(MaximizeIcon::new()),
            )
    }
}
