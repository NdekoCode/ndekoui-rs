use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const BADGE_BASE: &str = "inline-flex h-5 w-fit shrink-0 items-center justify-center gap-1 whitespace-nowrap rounded-md px-1.5 text-xs font-medium [&_svg]:pointer-events-none [&_svg:not([class*='size-'])]:size-3";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
    Success,
    Warning,
    Info,
    Destructive,
}

impl BadgeVariant {
    pub fn class(self) -> &'static str {
        match self {
            Self::Default => "bg-primary/10 text-primary-ink",
            Self::Secondary => "bg-foreground/[0.06] text-foreground",
            Self::Outline => "bg-card text-foreground hairline-ring ring-border",
            Self::Success => "bg-success/10 text-success-foreground",
            Self::Warning => "bg-warning/10 text-warning-foreground",
            Self::Info => "bg-info/10 text-info-foreground",
            Self::Destructive => "bg-destructive/10 text-destructive-ink",
        }
    }
}

/// The classes of a badge, as `badgeVariants` gives them, also for a badge
/// drawn on another element, such as a link.
pub fn badge_variants(variant: BadgeVariant) -> String {
    let parts = [BADGE_BASE, variant.class()];
    parts.join(" ")
}

/// A soft status pair, readable in both themes. Its other attributes reach
/// the `<span>` through `attributes`.
#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant_classes = badge_variants(variant);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[&variant_classes, &caller_classes]);

    rsx! {
        span { "data-slot": "badge", class: classes, ..attributes, {children} }
    }
}
