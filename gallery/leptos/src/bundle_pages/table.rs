//! The page of each block and template the translator ported, in the
//! order of ndekoui's `app/blocks/_generated/index.ts` and
//! `app/templates/_generated/index.ts`, with the title each has there.
//! The translator's `pages.mjs` writes this file: never edit it by hand.

use leptos::prelude::*;

use super::BundlePage;
use crate::components::blocks::features_02::Features02;
use crate::components::blocks::footers_02::Footers02;
use crate::components::blocks::footers_05::Footers05;
use crate::components::blocks::heroes_01::Heroes01;

/// Every ported block's and template's page, in the order of their
/// indexes. Each field keeps a line of its own.
#[rustfmt::skip]
pub const BUNDLE_PAGES: &[BundlePage] = &[
    BundlePage {
        kind: "blocks",
        group: "features",
        name: "features-02",
        title: "Six small features",
        demo: features_02,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-02",
        title: "Compact footer",
        demo: footers_02,
    },
    BundlePage {
        kind: "blocks",
        group: "footers",
        name: "footers-05",
        title: "Footer with a closing call to action",
        demo: footers_05,
    },
    BundlePage {
        kind: "blocks",
        group: "heroes",
        name: "heroes-01",
        title: "Split hero",
        demo: heroes_01,
    },
];

fn features_02() -> AnyView {
    view! { <Features02 /> }.into_any()
}

fn footers_02() -> AnyView {
    view! { <Footers02 /> }.into_any()
}

fn footers_05() -> AnyView {
    view! { <Footers05 /> }.into_any()
}

fn heroes_01() -> AnyView {
    view! { <Heroes01 /> }.into_any()
}
