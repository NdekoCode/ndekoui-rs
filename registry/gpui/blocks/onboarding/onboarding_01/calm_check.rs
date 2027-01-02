use ndekoui_gpui::motion::use_entrance;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

const CHECK_PATH: &str = "M2.6 6.4 4.9 8.7 9.5 3.6";

fn hidden_share_of(is_drawn: bool) -> f32 {
    if is_drawn {
        return 0.0;
    }
    1.0
}

fn stroke_look_of(is_drawn: bool) -> Look {
    let hidden_share = hidden_share_of(is_drawn);
    Look::new()
        .stroke_dash(&[1.0, 2.0])
        .stroke_offset(hidden_share)
        .transition(Moves::SIZE, 320, Curve::OutStrong)
        .transition_delay(100)
}

pub struct CalmCheck {
    key: Key,
}

component!(CalmCheck);
ndekoui_gpui::default_new!(CalmCheck);

#[allow(dead_code)]
impl CalmCheck {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalmCheck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let has_entered = use_entrance(window, cx);
        let is_drawn = should_reduce_motion() || has_entered();
        div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .text_color(theme().success_foreground)
                    .flex()
                    .size_10()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded_full(),
            )
            .child(
                paint::vector(12.0, 12.0)
                    .look(Look::new().size_5())
                    .data("aria-hidden", true)
                    .shape(
                        paint::path(CHECK_PATH)
                            .look(cn([
                                Look::new().stroke_width(px(1.4)),
                                Look::new().using(|look, vars| look.stroke(vars.current())),
                                stroke_look_of(is_drawn),
                            ]))
                            .attribute("fill", "none")
                            .attribute("stroke-linecap", "round")
                            .attribute("stroke-linejoin", "round")
                            .attribute("pathLength", "1"),
                    ),
            )
    }
}
