pub mod contact_form;
pub mod data;
pub mod validation;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::IconProps;

use self::contact_form::ContactForm;
use self::data::{CONTACT_DETAILS, SECTION};

const DETAIL_LINK: &str = "text-primary-ink focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

/// A contact section: a title, the ways to reach the team, and a form that
/// checks its fields, sends with a spinner and confirms who replies.
#[component]
pub fn Contact01() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto grid max-w-6xl gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-16",
                div { class: "flex flex-col gap-8",
                    div { class: "flex flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground max-w-md text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    dl { class: "flex flex-col gap-4",
                        for detail in CONTACT_DETAILS.iter() {
                            div {
                                key: "{detail.label}",
                                class: "flex items-center gap-3",
                                span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                                    {(detail.icon)(IconProps::default())}
                                }
                                div { class: "flex min-w-0 flex-col",
                                    dt { class: "text-muted-foreground text-xs", "{detail.label}" }
                                    dd { class: "text-[13px] font-medium",
                                        if let Some(href) = detail.href {
                                            a { href, class: DETAIL_LINK, "{detail.value}" }
                                        } else {
                                            "{detail.value}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                ContactForm {}
            }
        }
    }
}
