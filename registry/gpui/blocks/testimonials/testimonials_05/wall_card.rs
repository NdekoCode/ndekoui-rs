use ndekoui_gpui::html;
use ndekoui_gpui::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};

use super::data::{Customer, Result, Trend};

fn chip_text_of(result: &'static Result) -> String {
    format!("{}% {}", result.percent, result.label)
}

fn featured_tone_of(is_featured: bool) -> Look {
    if is_featured {
        return Look::new()
            .ring_color(theme().primary.opacity(0.5))
            .bg(theme().primary.opacity(0.04))
            .dark(|look| look.bg(theme().primary.opacity(0.08)));
    }
    Look::new()
        .ring_color(theme().border)
        .bg(theme().card)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        })
}

pub struct WallCard {
    key: Key,
    customer: &'static Customer,
    is_featured: bool,
    is_pressed: bool,
    on_feature: EventHandler<&'static str>,
}

component!(WallCard);

#[allow(dead_code)]
impl WallCard {
    #[track_caller]
    pub fn new(customer: &'static Customer) -> Self {
        Self {
            key: Key::here(),
            customer,
            is_featured: false,
            is_pressed: false,
            on_feature: Callback::new(|_| {}),
        }
    }

    pub fn is_featured(mut self, is_featured: bool) -> Self {
        self.is_featured = is_featured;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_feature(mut self, on_feature: impl Fn(&'static str) + 'static) -> Self {
        self.on_feature = Callback::new(on_feature);
        self
    }
}

impl RenderOnce for WallCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            customer,
            is_featured,
            is_pressed,
            on_feature,
            ..
        } = self;

        let is_up = customer.result.trend == Trend::Up;
        let look = cn([
            Look::new()
                .ring_width(theme().hairline)
                .flex()
                .h_full()
                .w_full()
                .cursor_pointer()
                .flex_col()
                .items_start()
                .gap_4()
                .rounded(theme().radius_xl)
                .p_4()
                .text_left()
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
                .transition(
                    Moves::COLORS | Moves::SHADOW | Moves::MOVE,
                    150,
                    Curve::OutStrong,
                )
                .focus_visible(|look| {
                    look.ring(px(2.0), theme().ring)
                        .ring_offset(px(2.0), theme().background)
                })
                .active(|look| look.scale(0.97)),
            featured_tone_of(is_featured),
            pressed_quiet_of(is_pressed),
        ]);
        let text = chip_text_of(&customer.result);
        html::button()
            .look(look)
            .aria_pressed(is_featured)
            .on_click({
                let customer = customer;
                move |_| on_feature.call(customer.id)
            })
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(rems(1.25)))
                    .child(customer.short),
            )
            .child(
                div()
                    .look(Look::new().flex().w_full().min_w_0().items_center().gap_2())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_6())
                            .seed(customer.person.name),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(customer.person.name),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(format!(", {}", customer.company)),
                            ),
                    ),
            )
            .child(
                Badge::new()
                    .variant(BadgeVariant::Success)
                    .when(is_up, |parent| parent.child(TrendingUpIcon::new()))
                    .when(!is_up, |parent| parent.child(TrendingDownIcon::new()))
                    .child(div().look(Look::new().tabular()).child(text)),
            )
    }
}
