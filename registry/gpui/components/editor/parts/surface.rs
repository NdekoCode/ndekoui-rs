use ndekoui_gpui::prelude::*;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn enter_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.translate_y(px(0.0)))
        })
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

pub fn layer_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .z(20)
        .rounded(theme().radius_xl)
        .p_1()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .starting(|look| look.scale(1.0))
        })
        .starting(|look| look.scale(0.97).opacity(0.0))
}
