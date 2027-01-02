use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::window_scroll::scroll_window_to;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn travel_look() -> Look {
    Look::new()
        .rotate(-90.0)
        .transition(Moves::MOVE, 150, Curve::OutStrong)
}

fn leaving_arrow_look() -> Look {
    Look::new()
        .transition_duration(200)
        .group_hover("button", |look| {
            look.translate_y(relative(-1.0)).transition_duration(150)
        })
}

fn arriving_arrow_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .translate_y(relative(1.0))
        .transition_duration(150)
        .group_hover("button", |look| {
            look.translate_y(px(0.0)).transition_duration(200)
        })
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

pub struct BackToTop {
    key: Key,
}

component!(BackToTop);
ndekoui_gpui::default_new!(BackToTop);

#[allow(dead_code)]
impl BackToTop {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BackToTop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_look = cn([travel_look(), leaving_arrow_look(), Look::new().size_3p5()]);
        let icon_look_2 = cn([travel_look(), arriving_arrow_look(), Look::new().size_3p5()]);
        let scroll_to_top = move |_| {
            let behavior = scroll_behavior_of(should_reduce_motion());
            scroll_window_to(0.0, behavior);
        };
        Button::new()
            .look(Look::new().text_color(theme().muted_foreground))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .on_click(scroll_to_top)
            .child("Back to top")
            .child(
                div()
                    .look(Look::new().relative().flex().size_3p5().overflow_hidden())
                    .data("aria-hidden", true)
                    .child(ArrowRightIcon::new().look(icon_look))
                    .child(ArrowRightIcon::new().look(icon_look_2)),
            )
    }
}
