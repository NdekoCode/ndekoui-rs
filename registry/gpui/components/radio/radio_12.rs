use ndekoui_gpui::icons::{AppleBrandIcon, CreditCardIcon, Icon, PaypalBrandIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::Label;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct PaymentMethod {
    value: &'static str,
    label: &'static str,
    icon: Icon,
}

const PAYMENT_METHODS: &[PaymentMethod] = &[
    PaymentMethod {
        value: "card",
        label: "Card",
        icon: CreditCardIcon,
    },
    PaymentMethod {
        value: "paypal",
        label: "PayPal",
        icon: PaypalBrandIcon,
    },
    PaymentMethod {
        value: "apple-pay",
        label: "Apple Pay",
        icon: AppleBrandIcon,
    },
];

fn method_tile_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .bg(theme().card)
        .px_2()
        .py_3()
        .text_center()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_data("checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

pub struct Radio12 {
    key: Key,
}

component!(Radio12);
ndekoui_gpui::default_new!(Radio12);

#[allow(dead_code)]
impl Radio12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        RadioGroup::new()
            .look(Look::new().grid_cols(3).gap_2())
            .default_value("card")
            .aria_label("Payment method")
            .children(PAYMENT_METHODS.iter().map(|method| {
                let item_id = format!("{id}-{}", method.value);
                div()
                    .id(method.value)
                    .look(method_tile_look())
                    .child(
                        RadioGroupItem::new()
                            .look(Look::new().sr_only())
                            .value(method.value)
                            .id(item_id.clone()),
                    )
                    .child(
                        (method.icon)
                            .draw()
                            .look(Look::new().text_color(theme().muted_foreground).size_5())
                            .into_any_element(),
                    )
                    .child(
                        Label::new()
                            .look(
                                Look::new()
                                    .cursor_pointer()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .after(|look| look.absolute().inset_0()),
                            )
                            .r#for(item_id)
                            .child(method.label),
                    )
                    .into_any_element()
            }))
    }
}
