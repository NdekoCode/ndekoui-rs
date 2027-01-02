use ndekoui_gpui::prelude::*;

pub fn task_grid_look() -> Look {
    Look::new()
        .grid()
        .items_center()
        .gap_x_2()
        .px_2()
        .grid_columns(&[
            Track::Rem(1.25),
            Track::Rem(1.75),
            Track::Fr(1.0),
            Track::Rem(3.75),
        ])
        .sm(|look| look.px_4())
        .at_container(px(672.0), |look| {
            look.grid_columns(&[
                Track::Rem(1.25),
                Track::Rem(1.75),
                Track::Rem(4.0),
                Track::Rem(1.75),
                Track::Fr(1.0),
                Track::Rem(4.25),
                Track::Rem(4.25),
            ])
        })
        .at_container(px(896.0), |look| {
            look.grid_columns(&[
                Track::Rem(1.25),
                Track::Rem(1.75),
                Track::Rem(4.0),
                Track::Rem(1.75),
                Track::Fr(1.0),
                Track::Rem(11.0),
                Track::Rem(4.25),
                Track::Rem(4.25),
            ])
        })
}

pub fn priority_cell_look() -> Look {
    Look::new()
        .hidden()
        .at_container(px(672.0), |look| look.flex())
}

pub fn id_cell_look() -> Look {
    Look::new()
        .hidden()
        .at_container(px(672.0), |look| look.flex())
}

pub fn labels_cell_look() -> Look {
    Look::new()
        .hidden()
        .min_w_0()
        .at_container(px(896.0), |look| look.flex())
}

pub fn due_cell_look() -> Look {
    Look::new()
        .hidden()
        .at_container(px(672.0), |look| look.flex())
}

pub fn gutter_cell_look() -> Look {
    Look::new().flex().items_center().justify_center()
}

pub fn draft_title_cell_look() -> Look {
    Look::new()
        .col_start(3)
        .col_end(-1)
        .at_container(px(672.0), |look| look.col_start(5).col_end(-1))
}

pub fn row_look() -> Look {
    Look::new()
        .group("row")
        .relative()
        .h_10()
        .overflow_hidden()
        .hairline_b()
        .border_color(theme().border)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
}

pub fn selected_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.06))
        .hover(|look| look.bg(theme().primary.opacity(0.08)))
}

pub fn tracked_row_look() -> Look {
    Look::new().before(|look| {
        look.absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w_0p5()
            .bg(theme().primary)
    })
}

pub fn band_fill_look() -> Look {
    Look::new().bg(mix(theme().foreground, theme().background, 0.03))
}

pub fn count_chip_look() -> Look {
    Look::new()
        .flex()
        .h_5()
        .min_w_5()
        .items_center()
        .justify_center()
        .rounded(theme().radius_sm)
        .bg(theme().foreground.opacity(0.06))
        .px_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().muted_foreground)
}

pub fn cell_trigger_look() -> Look {
    Look::new()
        .flex()
        .size_7()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("popup-open", |look| {
            look.bg(theme().foreground.opacity(0.05))
        })
}

pub fn hover_only_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::OPACITY, 150, Curve::Default)
        .group_hover("row", |look| look.opacity(1.0))
        .group_focus_within("row", |look| look.opacity(1.0))
        .in_data("popup-open", |look| look.opacity(1.0))
}
