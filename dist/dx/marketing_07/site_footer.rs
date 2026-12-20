use dioxus::prelude::*;

use super::brand_mark::TallypotMark;
use super::data::{BRAND, FOOTER_LINKS};

/// The mark and the copyright beside the site's links, centred and
/// stacked on phones.
#[component]
pub fn SiteFooter() -> Element {
    rsx! {
        footer { class: "px-4 py-8 @sm:px-6 @5xl:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col items-center gap-6 @3xl:flex-row @3xl:justify-between @3xl:gap-8",
                div { class: "flex items-center gap-3",
                    a {
                        href: "#",
                        class: "focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]",
                        TallypotMark {}
                        "{BRAND.name}"
                    }
                    p { class: "text-muted-foreground text-xs", "{BRAND.copyright}" }
                }
                nav { aria_label: "Footer",
                    ul { class: "flex flex-wrap justify-center gap-x-5 gap-y-2",
                        for link in FOOTER_LINKS.iter() {
                            li { key: "{link.label}",
                                a {
                                    href: "{link.href}",
                                    class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]",
                                    "{link.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
