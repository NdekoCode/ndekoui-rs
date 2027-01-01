use ndekoui_gpui::prelude::*;

pub fn trigger_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_3()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("popup-open", |look| {
            look.ring_color(theme().ring.opacity(0.5))
        })
        .svg_look(|look| {
            look.text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0()
        })
}

pub fn popup_look() -> Look {
    Look::new()
        .w_auto()
        .max_w(vw(100.0) + px(-32.0))
        .overflow_hidden()
        .p_0()
}

pub fn column_look() -> Look {
    Look::new()
        .hairline_r()
        .border_color(theme().border)
        .flex()
        .w(rems(7.0))
        .flex_shrink_0()
        .flex_col()
        .gap_px()
        .overflow_y_scroll()
        .p_1()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .last(|look| look.border_r_0())
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .sm(|look| look.w_40())
        .starting(|look| look.translate_x(rems(-0.5)).opacity(0.0))
}

pub fn option_look() -> Look {
    Look::new()
        .flex()
        .h_8()
        .w_full()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .select_none()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .when_data("on", |look| look.bg(theme().foreground.opacity(0.07)))
        .when_data("lit", |look| {
            look.inset_ring(px(2.0), theme().ring.opacity(0.5))
        })
        .svg_look(|look| look.size_3p5().flex_shrink_0())
}

pub fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}
