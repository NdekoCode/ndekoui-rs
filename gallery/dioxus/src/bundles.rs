//! The pages that list the blocks and the templates, as
//! `app/blocks/_shared` draws them for `/blocks` and `/templates`: every
//! group on a tile, each group's items in frames that resize, and each item
//! full page in a frame of its own.

mod bundle_frame;
pub mod group_page;
pub mod index_page;
pub mod present_page;
mod presentation_layout;
mod viewport_switch;

use crate::bundle_pages::{BundleGroup, group_of};

/// What a listing shows: blocks or templates.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BundleKind {
    Blocks,
    Templates,
}

const KINDS: [BundleKind; 2] = [BundleKind::Blocks, BundleKind::Templates];

/// The words of a kind's pages.
struct BundleCopy {
    title: &'static str,
    lead: &'static str,
    page_title: &'static str,
    singular: &'static str,
    plural: &'static str,
}

const BLOCKS_COPY: BundleCopy = BundleCopy {
    title: "Blocks for whole sections of a product",
    lead: "App shells, lists, boards, settings and marketing sections, built from the components with fictional data. Resize each one to check it on a phone.",
    page_title: "Blocks for Rust apps and marketing sites - ndekoui",
    singular: "block",
    plural: "blocks",
};

const TEMPLATES_COPY: BundleCopy = BundleCopy {
    title: "Templates to start a product from",
    lead: "Complete pages assembled from the blocks. Open one, install it and replace the fictional data with yours.",
    page_title: "Templates for Rust apps and marketing sites - ndekoui",
    singular: "template",
    plural: "templates",
};

impl BundleKind {
    /// The kind's place in an address, which its items carry too.
    fn slug(self) -> &'static str {
        match self {
            Self::Blocks => "blocks",
            Self::Templates => "templates",
        }
    }

    fn copy(self) -> &'static BundleCopy {
        match self {
            Self::Blocks => &BLOCKS_COPY,
            Self::Templates => &TEMPLATES_COPY,
        }
    }
}

fn kind_of(slug: &str) -> Option<BundleKind> {
    let mut kinds = KINDS.into_iter();
    kinds.find(|kind| kind.slug() == slug)
}

/// The kind whose groups `path` lists, as in `/blocks`.
pub fn bundle_kind_at(path: &str) -> Option<BundleKind> {
    let slug = path.strip_prefix('/')?;
    kind_of(slug)
}

/// The group whose items `path` lists, as in `/blocks/features`.
pub fn bundle_group_at(path: &str) -> Option<(BundleKind, &'static BundleGroup)> {
    let rest = path.strip_prefix('/')?;
    let (kind_slug, group_slug) = rest.split_once('/')?;
    let kind = kind_of(kind_slug)?;
    let group = group_of(kind_slug, group_slug)?;
    Some((kind, group))
}
