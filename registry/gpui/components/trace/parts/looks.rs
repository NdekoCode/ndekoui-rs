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

pub fn bar_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .flex()
        .min_h_12()
        .flex_wrap()
        .items_center()
        .gap_x_3()
        .gap_y_2()
        .px_4()
        .py_2()
}

pub fn fact_name_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

pub fn fact_value_look() -> Look {
    Look::new().text_size(px(13.0)).tabular()
}

pub fn ms_text_of(milliseconds: u32) -> String {
    if milliseconds < 1000 {
        return format!("{milliseconds} ms");
    }
    let seconds = f64::from(milliseconds) / 1000.0;
    format!("{seconds:.2} s")
}

pub fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}
