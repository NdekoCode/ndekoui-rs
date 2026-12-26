use crate::bundle_pages::BundlePage;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PresentationLayout {
    Contained,
    Wide,
    Bleed,
}

const MARKETING_GROUPS: [&str; 14] = [
    "changelog",
    "contact",
    "ctas",
    "faqs",
    "features",
    "footers",
    "headers",
    "heroes",
    "legal",
    "logo-clouds",
    "pricing",
    "stats",
    "team-sections",
    "testimonials",
];

pub fn presentation_layout_of(page: &BundlePage) -> PresentationLayout {
    if page.kind == "templates" {
        return PresentationLayout::Bleed;
    }
    if MARKETING_GROUPS.contains(&page.group) {
        return PresentationLayout::Wide;
    }
    PresentationLayout::Contained
}
