use dioxus::prelude::*;

use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};

use super::data::{ARTICLE, SITE_NAME};

/// The page the banner sits on: a guide on the site of a fictional product, there to be read.
#[component]
pub fn SitePage(aside: Element) -> Element {
    rsx! {
        div { class: "flex flex-col",
            header { class: "hairline-b border-border flex h-14 shrink-0 items-center gap-2.5 px-4 @xl:px-8",
                CompanyMark { seed: SITE_NAME, size: CompanyMarkSize::Lg }
                span { class: "text-sm font-semibold", "{SITE_NAME}" }
                span { class: "text-muted-foreground ms-3 hidden text-[13px] @md:inline",
                    "{ARTICLE.section}"
                }
                span { class: "ms-auto flex items-center", {aside} }
            }
            article { class: "mx-auto flex w-full max-w-2xl flex-col gap-5 px-4 pt-10 pb-56 @xl:px-8 @xl:pt-14",
                div { class: "flex flex-col gap-2",
                    p { class: "text-primary-ink text-xs font-medium", "{ARTICLE.section}" }
                    h1 { class: "text-2xl font-semibold text-balance @xl:text-3xl",
                        "{ARTICLE.title}"
                    }
                    p { class: "text-muted-foreground text-xs", "{ARTICLE.meta}" }
                }
                for paragraph in ARTICLE.paragraphs.iter() {
                    p {
                        key: "{paragraph}",
                        class: "text-muted-foreground text-base leading-relaxed text-pretty",
                        "{paragraph}"
                    }
                }
            }
        }
    }
}
