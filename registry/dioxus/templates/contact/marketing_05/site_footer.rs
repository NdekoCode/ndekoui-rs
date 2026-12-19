use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::brand_mark::DriftdeskMark;
use super::data::{BRAND, FOOTER_LINKS, SOCIAL_LINKS};

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

/// The mark and the copyright, the site's links with the current page
/// marked, and the social links, centred and stacked on phones.
#[component]
pub fn SiteFooter() -> Element {
    rsx! {
        footer { class: "px-4 py-8 sm:px-6 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col items-center gap-6 md:flex-row md:justify-between md:gap-8",
                div { class: "flex items-center gap-3",
                    a {
                        href: "#",
                        class: "focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]",
                        DriftdeskMark {}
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
                                    "aria-current": current_attribute_of(link.is_current),
                                    class: "text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px] aria-[current=page]:font-medium",
                                    "{link.label}"
                                }
                            }
                        }
                    }
                }
                ul { class: "flex items-center gap-1",
                    for link in SOCIAL_LINKS.iter() {
                        li { key: "{link.label}",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Icon,
                                class: "text-muted-foreground",
                                aria_label: "{link.label}",
                                href: "{link.href}",
                                {(link.icon)(IconProps::default())}
                            }
                        }
                    }
                }
            }
        }
    }
}
