use ndekoui_gpui::prelude::*;
use ndekoui_gpui::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

use crate::components::ui::label::Label;

fn track_look() -> Look {
    Look::new()
        .group("switch")
        .relative()
        .flex()
        .h_5()
        .w_9()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .before(|look| {
            look.absolute()
                .left_0()
                .right_0()
                .top_1_2()
                .h_3()
                .translate_y(relative(-0.5))
                .rounded_full()
                .bg(theme().foreground.opacity(0.2))
                .transition(Moves::COLORS, 200, Curve::Default)
        })
        .when_data("checked", |look| {
            look.before(|look| look.bg(theme().primary))
        })
        .when_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
}

fn thumb_look() -> Look {
    Look::new()
        .pointer_events_none()
        .relative()
        .block()
        .size_5()
        .rounded_full()
        .bg(white())
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0)),
            BoxShadow::new(px(0.0), px(1.0), black().opacity(0.12)).blur_radius(px(3.0)),
        ])
        .ring(theme().hairline, black().opacity(0.1))
        .transition(Moves::MOVE | Moves::SHADOW, 200, Curve::Standard)
        .group_focus_visible("switch", |look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
        })
        .when_data("checked", |look| look.translate_x(rems(1.0)))
}

pub struct Switch06 {
    key: Key,
}

component!(Switch06);
ndekoui_gpui::default_new!(Switch06);

#[allow(dead_code)]
impl Switch06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                SwitchRootPrimitive::new()
                    .look(track_look())
                    .id(id.clone())
                    .child(SwitchThumbPrimitive::new().look(thumb_look())),
            )
            .child(
                Label::new()
                    .look(Look::new().sr_only())
                    .r#for(id)
                    .child("Show weekends"),
            )
    }
}
