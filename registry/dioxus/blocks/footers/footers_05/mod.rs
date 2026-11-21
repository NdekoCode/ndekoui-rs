pub mod brand_mark;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowUpRightIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use self::brand_mark::TidepostMark;
use self::data::{ACTIONS, BRAND, LINKS, STATUS};

const TRAVEL: &str = "transition-[translate] ease-(--ease-out-strong)";

const LEAVING_ARROW: &str = "duration-250 group-hover/button:translate-x-6 group-hover/button:-translate-y-6 group-hover/button:duration-200";

const ARRIVING_ARROW: &str = "absolute -translate-x-6 translate-y-6 duration-200 group-hover/button:translate-x-0 group-hover/button:translate-y-0 group-hover/button:duration-250";

const QUIET_LINK: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

/// A last headline with a primary action whose arrow travels on hover, then the
/// brand, one row of links and a link to the status page.
#[component]
pub fn Footers05() -> Element {
    let icon_class = cn(&[TRAVEL, LEAVING_ARROW]);
    let icon_class_2 = cn(&[TRAVEL, ARRIVING_ARROW]);
    let class = cn(&[
        QUIET_LINK,
        "flex items-center gap-2 self-start lg:self-auto",
    ]);
    rsx! {
        footer { class: "px-4 pt-16 pb-8 sm:px-6 lg:px-8",
            div { class: "mx-auto flex max-w-6xl flex-col gap-16",
                div { class: "flex flex-col gap-6 md:flex-row md:items-end md:justify-between md:gap-12",
                    div { class: "flex max-w-xl flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                            "{BRAND.headline}"
                        }
                        p { class: "text-muted-foreground text-sm text-pretty", "{BRAND.description}" }
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button {
                            size: ButtonSize::Lg,
                            class: "pe-1",
                            href: ACTIONS.primary.href,
                            "{ACTIONS.primary.label}"
                            span {
                                aria_hidden: "true",
                                class: "bg-primary-foreground/15 relative flex size-7 items-center justify-center overflow-hidden rounded-full",
                                ArrowUpRightIcon { class: icon_class }
                                ArrowUpRightIcon { class: icon_class_2 }
                            }
                        }
                        Button {
                            size: ButtonSize::Lg,
                            variant: ButtonVariant::Outline,
                            href: ACTIONS.secondary.href,
                            "{ACTIONS.secondary.label}"
                        }
                    }
                }
                div { class: "flex flex-col gap-6 lg:flex-row lg:items-center lg:justify-between",
                    div { class: "flex items-center gap-3",
                        a {
                            href: "#",
                            class: "focus-visible:ring-ring/25 flex items-center gap-2 rounded-md text-sm font-semibold outline-none focus-visible:ring-[3px]",
                            TidepostMark {
                            }
                            "{BRAND.name}"
                        }
                        p { class: "text-muted-foreground text-xs", "{BRAND.copyright}" }
                    }
                    nav { aria_label: "Footer",
                        ul { class: "flex flex-wrap gap-x-5 gap-y-2",
                            for link in LINKS.iter() {
                                li { key: "{link.label}",
                                    a {
                                        href: "{link.href}",
                                        class: QUIET_LINK,
                                        "{link.label}"
                                    }
                                }
                            }
                        }
                    }
                    a { href: STATUS.href, class,
                        span {
                            aria_hidden: "true",
                            class: "bg-success size-2 rounded-full",
                        }
                        "{STATUS.label}"
                    }
                }
            }
        }
    }
}
