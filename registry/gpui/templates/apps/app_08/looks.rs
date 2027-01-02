use ndekoui_gpui::prelude::*;

use super::model::{Pane, Side};

pub fn panel_title_look() -> Look {
    Look::new()
        .flex()
        .h_9()
        .flex_shrink_0()
        .items_center()
        .justify_between()
        .gap_2()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

pub fn move_look_of(is_up: bool) -> Look {
    if is_up {
        return Look::new().text_color(theme().success_foreground).tabular();
    }
    Look::new().text_color(theme().destructive_ink).tabular()
}

pub fn side_look_of(side: Side) -> Look {
    match side {
        Side::Buy => Look::new()
            .text_color(theme().success_foreground)
            .w_8()
            .font_weight(FontWeight::MEDIUM),
        Side::Sell => Look::new()
            .text_color(theme().destructive_ink)
            .w_8()
            .font_weight(FontWeight::MEDIUM),
    }
}

pub fn pane_look_of(pane: Pane, shown: Pane) -> Look {
    if pane == shown {
        return Look::new().flex();
    }
    Look::new()
        .hidden()
        .at_container(px(1024.0), |look| look.flex())
}
