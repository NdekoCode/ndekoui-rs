use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

#[derive(Clone)]
struct ModelBrand {
    brand: BrandSlug,
    name: &'static str,
}

const MODEL_BRANDS: [ModelBrand; 5] = [
    ModelBrand {
        brand: BrandSlug::OpenAi,
        name: "ChatGPT",
    },
    ModelBrand {
        brand: BrandSlug::Claude,
        name: "Claude",
    },
    ModelBrand {
        brand: BrandSlug::Gemini,
        name: "Gemini",
    },
    ModelBrand {
        brand: BrandSlug::DeepSeek,
        name: "DeepSeek",
    },
    ModelBrand {
        brand: BrandSlug::Mistral,
        name: "Mistral",
    },
];

#[derive(Clone)]
struct PaymentBrand {
    brand: BrandSlug,
    title: &'static str,
}

const PAYMENT_BRANDS: [PaymentBrand; 4] = [
    PaymentBrand {
        brand: BrandSlug::Stripe,
        title: "stripe",
    },
    PaymentBrand {
        brand: BrandSlug::PayPal,
        title: "paypal",
    },
    PaymentBrand {
        brand: BrandSlug::Visa,
        title: "visa",
    },
    PaymentBrand {
        brand: BrandSlug::MasterCard,
        title: "mastercard",
    },
];

pub struct BrandTileDemo {
    key: Key,
}

component!(BrandTileDemo);
ndekoui_gpui::default_new!(BrandTileDemo);

#[allow(dead_code)]
impl BrandTileDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for BrandTileDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3().text_size(px(13.0)))
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::List)
                    .children(MODEL_BRANDS.iter().map(|model| {
                        div()
                            .id(model.name)
                            .look(Look::new().flex().items_center().gap_2())
                            .child(BrandTile::new().brand(model.brand))
                            .child(model.name)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .children(PAYMENT_BRANDS.iter().map(|payment| {
                        BrandTile::new()
                            .key(payment.title)
                            .brand(payment.brand)
                            .size(BrandTileSize::Lg)
                            .title(payment.title)
                    })),
            )
    }
}
