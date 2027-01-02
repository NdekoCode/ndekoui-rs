use ndekoui_gpui::prelude::*;

pub fn palette_look() -> Look {
    Look::new()
        .surface_raised()
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

pub fn inner_look() -> Look {
    Look::new()
        .bg(theme().popover)
        .text_color(theme().popover_foreground)
        .flex()
        .size_full()
        .flex_col()
        .overflow_hidden()
        .descendants("*", |look| {
            look.when_data("slot=command-input-wrapper", |look| look.h_11())
        })
}

pub fn foot_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .text_color(theme().muted_foreground)
        .flex()
        .min_h_10()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_1()
        .px_3()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

pub fn hint_look() -> Look {
    Look::new().flex().items_center().gap_1p5()
}
