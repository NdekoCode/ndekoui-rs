use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::orders::{Column, Order, Status, text_of};

pub fn grid_card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

pub fn head_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .bg(theme().card)
        .hairline_b()
        .border_color(theme().border)
        .h_9()
        .px_3()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
}

pub fn cell_look() -> Look {
    Look::new()
        .hairline_b()
        .border_color(theme().border)
        .h_10()
        .truncate()
        .px_3()
        .text_size(px(13.0))
}

pub fn row_look() -> Look {
    Look::new()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.025)))
        .when_data("state=selected", |look| {
            look.bg(theme().primary.opacity(0.06))
        })
}

pub fn hint_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

pub fn toolbar_look() -> Look {
    Look::new()
        .flex()
        .min_h_12()
        .flex_wrap()
        .items_center()
        .gap_2()
        .px_3()
        .py_2()
}

pub fn status_variant_of(status: Status) -> BadgeVariant {
    match status {
        Status::Draft => BadgeVariant::Secondary,
        Status::Packed => BadgeVariant::Info,
        Status::Shipped => BadgeVariant::Success,
        Status::Late => BadgeVariant::Warning,
    }
}

pub fn owner_view(owner: &'static str) -> AnyElement {
    div()
        .look(Look::new().flex().min_w_0().items_center().gap_2())
        .child(Avatar::new().look(Look::new().size_5()).seed(owner))
        .child(div().look(Look::new().truncate()).child(owner))
        .into_any_element()
}

pub fn cell_view(order: Order, column: Column) -> AnyElement {
    match column {
        Column::Status => Badge::new()
            .variant(status_variant_of(order.status))
            .child(order.status.label())
            .into_any_element(),
        Column::Owner => owner_view(order.owner),
        Column::Customer => div()
            .look(Look::new().font_weight(FontWeight::MEDIUM))
            .child(order.customer)
            .into_any_element(),
        _ => text_of(&order, column).into_any_element(),
    }
}
