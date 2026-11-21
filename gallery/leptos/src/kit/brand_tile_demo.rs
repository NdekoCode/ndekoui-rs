//! The brand tile demo, as `app/kit/_demos/ai-live.tsx` draws it in ndekoui.

use leptos::prelude::*;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

/// A model of the demo, on the mark of its product.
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

/// A payment brand of the demo, named by its slug, as ndekoui names it.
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

/// One model and its name, its tile decorative beside the name.
fn model_row_of(model: ModelBrand) -> impl IntoView {
    view! {
        <li class="flex items-center gap-2">
            <BrandTile brand=model.brand />
            {model.name}
        </li>
    }
}

/// One payment brand's tile, named for screen readers.
fn payment_tile_of(payment: PaymentBrand) -> impl IntoView {
    view! { <BrandTile brand=payment.brand size=BrandTileSize::Lg title=payment.title /> }
}

/// Five models beside their names, then four payment brands on their own.
#[component]
pub fn BrandTileDemo() -> impl IntoView {
    let models = MODEL_BRANDS.into_iter().map(model_row_of);
    let models = models.collect_view();
    let payments = PAYMENT_BRANDS.into_iter().map(payment_tile_of);
    let payments = payments.collect_view();

    view! {
        <div class="flex flex-col gap-3 text-[13px]">
            <ul class="flex flex-col gap-2">{models}</ul>
            <div class="flex items-center gap-1.5">{payments}</div>
        </div>
    }
}

/// The demo, as the catalogue draws it.
pub fn render() -> AnyView {
    view! { <BrandTileDemo /> }.into_any()
}
