use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::brand_mark::LoomboardMark;
use super::data::{BRAND, CATEGORIES, SOCIAL_LINKS};
use super::newsletter_form::NewsletterForm;

/// The site footer: the brand with its tagline and a newsletter form, four
/// columns of links marking the current page, then the copyright and the
/// social links.
fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

#[component]
pub fn SiteFooter() -> Element {
    rsx! {
        footer { class: "px-4 pt-16 pb-10 sm:px-6 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-14",
                div { class: "grid gap-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.4fr)] lg:gap-16",
                    div { class: "flex flex-col items-start gap-6",
                        div { class: "flex flex-col gap-3",
                            a {
                                href: "#",
                                class: "focus-visible:ring-ring/25 flex items-center gap-2 self-start rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]",
                                LoomboardMark {}
                                "{BRAND.name}"
                            }
                            p { class: "text-muted-foreground max-w-xs text-[13px] text-pretty",
                                "{BRAND.tagline}"
                            }
                        }
                        NewsletterForm {}
                    }
                    nav {
                        aria_label: "Footer",
                        class: "grid grid-cols-2 gap-x-6 gap-y-10 sm:grid-cols-4",
                        for category in CATEGORIES.iter() {
                            div {
                                key: "{category.title}",
                                class: "flex flex-col gap-3",
                                h2 { class: "text-muted-foreground text-xs font-medium",
                                    "{category.title}"
                                }
                                ul { class: "flex flex-col gap-2",
                                    for link in category.links.iter() {
                                        li { key: "{link.label}",
                                            a {
                                                href: "{link.href}",
                                                aria_current: current_attribute_of(link.is_current),
                                                class: "text-foreground/80 hover:text-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px] aria-[current=page]:font-medium",
                                                "{link.label}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "flex flex-col-reverse gap-4 sm:flex-row sm:items-center sm:justify-between",
                    p { class: "text-muted-foreground text-xs", "{BRAND.copyright}" }
                    ul { class: "-ms-2 flex items-center gap-1 sm:ms-0",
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
}
