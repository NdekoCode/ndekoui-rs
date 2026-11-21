//! The page of each block and template the translator ported, in the
//! order of ndekoui's `app/blocks/_generated/index.ts` and
//! `app/templates/_generated/index.ts`, with the title each has there.
//! The translator's `pages.mjs` writes this file: never edit it by hand.

use leptos::prelude::*;

use super::BundlePage;
use crate::components::blocks::features_02::Features02;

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
];

fn features_02() -> AnyView {
    view! { <Features02 /> }.into_any()
}
