use crate::kit::PreviewWidth;

/// The animated components of one category, in the order of their tiles.
pub struct MotionCategory {
    pub slug: &'static str,
    pub name: &'static str,
    pub motions: &'static [&'static str],
}

const MOTION_ITEM_PREFIX: &str = "motion-";

// NOTE: a category without any other component comes from this table alone.
pub const MOTION_CATEGORIES: &[MotionCategory] = &[
    MotionCategory {
        slug: "accordion",
        name: "Accordion",
        motions: &["accordion", "disclosure"],
    },
    MotionCategory {
        slug: "carousel",
        name: "Carousel",
        motions: &["carousel"],
    },
    MotionCategory {
        slug: "dialog",
        name: "Dialog",
        motions: &["dialog", "morphing-dialog"],
    },
    MotionCategory {
        slug: "modal",
        name: "Modal",
        motions: &["linear-modal"],
    },
    MotionCategory {
        slug: "popover",
        name: "Popover",
        motions: &["morphing-popover"],
    },
    MotionCategory {
        slug: "drawer",
        name: "Drawer",
        motions: &["directional-drawer"],
    },
    MotionCategory {
        slug: "dock",
        name: "Dock",
        motions: &["dock", "magnified-doc"],
    },
    MotionCategory {
        slug: "card",
        name: "Card",
        motions: &[
            "hover-cards",
            "magic-card",
            "spotlight-cards",
            "post-card",
            "swap-grid",
        ],
    },
    MotionCategory {
        slug: "sortable",
        name: "Sortable",
        motions: &["reorder-list"],
    },
    MotionCategory {
        slug: "tree",
        name: "Tree",
        motions: &["code-tree-viewer"],
    },
    MotionCategory {
        slug: "illustration",
        name: "Illustration",
        motions: &["globe", "dotted-map", "orbiting-circles", "animated-beam"],
    },
    MotionCategory {
        slug: "text-effect",
        name: "Text effect",
        motions: &[
            "text-effect",
            "text-loop",
            "text-morph",
            "text-roll",
            "text-scramble",
            "text-shimmer",
            "text-shimmer-wave",
            "text-3d-flip",
            "spinning-text",
            "word-roll",
            "word-rotate",
            "scroll-text",
            "highlighter",
        ],
    },
    MotionCategory {
        slug: "effect",
        name: "Effect",
        motions: &["confetti", "progressive-blur"],
    },
    MotionCategory {
        slug: "border",
        name: "Border",
        motions: &["border-beam", "border-trail", "shine-border", "glow-effect"],
    },
    MotionCategory {
        slug: "number",
        name: "Number",
        motions: &["animated-number", "motion-number", "sliding-number"],
    },
    MotionCategory {
        slug: "scroll",
        name: "Scroll",
        motions: &[
            "horizontal-scroll",
            "scroll-animation",
            "scroll-progress",
            "smooth-scroll",
            "stacking-cards",
            "sticky-scroll",
            "in-view",
        ],
    },
    MotionCategory {
        slug: "marquee",
        name: "Marquee",
        motions: &[
            "marquee",
            "infinite-slider",
            "scroll-text-marquee",
            "scroll-velocity",
        ],
    },
    MotionCategory {
        slug: "image",
        name: "Image",
        motions: &[
            "image-accordion",
            "image-comparison",
            "image-reveal",
            "image-tabs",
            "image-trail",
            "lens",
            "masonry-grid",
        ],
    },
    MotionCategory {
        slug: "cursor",
        name: "Cursor",
        motions: &["cursor", "magnetic", "spotlight", "tilt"],
    },
    MotionCategory {
        slug: "device",
        name: "Device",
        motions: &["android", "iphone", "safari", "terminal"],
    },
    MotionCategory {
        slug: "transition",
        name: "Transition",
        motions: &[
            "transition-panel",
            "animated-group",
            "animated-background",
            "timeline-animation",
            "toolbar-dynamic",
            "toolbar-expandable",
        ],
    },
];

// NOTE: these examples need the whole row of the tray, the others share it.
const WIDE_MOTIONS: &[&str] = &[
    "animated-beam",
    "carousel",
    "code-tree-viewer",
    "directional-drawer",
    "dock",
    "dotted-map",
    "horizontal-scroll",
    "hover-cards",
    "image-accordion",
    "image-tabs",
    "infinite-slider",
    "magnified-doc",
    "marquee",
    "masonry-grid",
    "post-card",
    "safari",
    "scroll-animation",
    "scroll-text-marquee",
    "scroll-velocity",
    "smooth-scroll",
    "spotlight-cards",
    "stacking-cards",
    "sticky-scroll",
    "swap-grid",
    "timeline-animation",
];

pub fn motion_width_of(slug: &str) -> PreviewWidth {
    let is_wide = WIDE_MOTIONS.contains(&slug);
    if is_wide {
        return PreviewWidth::Full;
    }
    PreviewWidth::Compact
}

pub fn motions_in(category: &str) -> &'static [&'static str] {
    let mut categories = MOTION_CATEGORIES.iter();
    let found = categories.find(|motion| motion.slug == category);
    found.map_or(&[], |motion| motion.motions)
}

pub fn motion_category_of(slug: &str) -> Option<&'static MotionCategory> {
    let mut categories = MOTION_CATEGORIES.iter();
    categories.find(|category| category.motions.contains(&slug))
}

pub fn motion_count() -> usize {
    let categories = MOTION_CATEGORIES.iter();
    categories.map(|category| category.motions.len()).sum()
}

pub fn motion_item_name_of(slug: &str) -> String {
    let has_prefix = slug.starts_with(MOTION_ITEM_PREFIX);
    if has_prefix {
        return slug.to_string();
    }
    format!("{MOTION_ITEM_PREFIX}{slug}")
}

pub fn motion_slug_of(item_name: &str) -> Option<&'static str> {
    let categories = MOTION_CATEGORIES.iter();
    let mut slugs = categories.flat_map(|category| category.motions.iter().copied());
    slugs.find(|slug| motion_item_name_of(slug) == item_name)
}

pub fn motion_path_of(slug: &str) -> Option<String> {
    let category = motion_category_of(slug)?;
    let item_name = motion_item_name_of(slug);
    Some(format!("/components/{}/{item_name}", category.slug))
}

pub fn motion_example_path_of(slug: &str, example: &str) -> Option<String> {
    let page_path = motion_path_of(slug)?;
    Some(format!("/view{page_path}/{example}"))
}
