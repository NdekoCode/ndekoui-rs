use dioxus::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

use super::data::CATEGORIES;

const LINK: &str = "text-foreground/80 hover:text-foreground focus-visible:ring-ring/25 rounded-sm text-[13px] transition-colors outline-none focus-visible:ring-[3px]";

#[component]
pub fn Sitemap() -> Element {
    rsx! {
        nav { aria_label: "Footer",
            Accordion { class: "sm:hidden",
                for category in CATEGORIES.iter() {
                    AccordionItem { key: "{category.title}", value: "{category.title}",
                        AccordionTrigger { "{category.title}" }
                        AccordionContent {
                            ul { class: "flex flex-col gap-2.5 pb-1",
                                for link in category.links.iter() {
                                    li { key: "{link.label}",
                                        a { href: "{link.href}", class: LINK, "{link.label}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "hidden gap-x-6 gap-y-10 sm:grid sm:grid-cols-3 lg:grid-cols-5",
                for category in CATEGORIES.iter() {
                    div { key: "{category.title}", class: "flex flex-col gap-3",
                        h2 { class: "text-muted-foreground text-xs font-medium", "{category.title}" }
                        ul { class: "flex flex-col gap-2",
                            for link in category.links.iter() {
                                li { key: "{link.label}",
                                    a { href: "{link.href}", class: LINK, "{link.label}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
