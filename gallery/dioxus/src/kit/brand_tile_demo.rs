use dioxus::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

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

#[component]
pub fn BrandTileDemo() -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 text-[13px]",
            ul { class: "flex flex-col gap-2",
                for model in MODEL_BRANDS.iter() {
                    li { key: "{model.name}", class: "flex items-center gap-2",
                        BrandTile { brand: model.brand }
                        {model.name}
                    }
                }
            }
            div { class: "flex items-center gap-1.5",
                for payment in PAYMENT_BRANDS.iter() {
                    BrandTile {
                        key: "{payment.title}",
                        brand: payment.brand,
                        size: BrandTileSize::Lg,
                        title: payment.title,
                    }
                }
            }
        }
    }
}

pub fn render() -> Element {
    rsx! {
        BrandTileDemo {}
    }
}
