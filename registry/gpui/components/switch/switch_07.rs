use ndekoui_gpui::prelude::*;
use ndekoui_gpui::switch::{Switch as SwitchRootPrimitive, SwitchThumb as SwitchThumbPrimitive};

use crate::components::ui::label::Label;

fn track_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_6()
        .w_10()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .rounded_full()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.3))
        .transition(Moves::COLORS | Moves::SHADOW, 200, Curve::Default)
        .focus_visible(|look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
                .when_data("checked", |look| {
                    look.ring_color(theme().ring.opacity(0.25))
                })
        })
        .when_data("checked", |look| {
            look.bg(theme().primary)
                .ring_color(mix(black(), theme().primary, 0.15))
        })
        .when_data("disabled", |look| look.cursor_not_allowed().opacity(0.5))
        .dark(|look| {
            look.when_data("checked", |look| {
                look.ring_color(mix(white(), theme().primary, 0.15))
            })
        })
}

fn thumb_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_1_2()
        .left_0()
        .block()
        .size_5()
        .translate(rems(0.125), relative(-0.5))
        .scale(0.6)
        .rounded_full()
        .bg(theme().foreground.opacity(0.45))
        .transition(Moves::MOVE | Moves::COLORS, 200, Curve::OutStrong)
        .when_data("checked", |look| {
            look.translate_x(rems(1.125)).scale(1.0).bg(white())
        })
}

pub struct Switch07 {
    key: Key,
}

component!(Switch07);
ndekoui_gpui::default_new!(Switch07);

#[allow(dead_code)]
impl Switch07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch07 {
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
                    .child("Show week numbers"),
            )
    }
}
