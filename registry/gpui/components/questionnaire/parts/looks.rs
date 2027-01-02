use ndekoui_gpui::prelude::*;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn choice_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_h_11()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .when_data("aria-checked", |look| {
            look.bg(theme().primary.opacity(0.08))
                .ring_color(theme().primary.opacity(0.6))
        })
}

pub fn step_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_4()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_x(rems(1.0)).opacity(0.0))
}

pub fn bar_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.07))
        .block()
        .h_1()
        .w_full()
        .overflow_hidden()
        .rounded_full()
}

pub fn bar_fill_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

pub fn bar_style_of(done: usize, total: usize) -> Look {
    let share = done as f64 / total.max(1) as f64;
    Look::new().scale_x(share as f32)
}
