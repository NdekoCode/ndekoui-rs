pub mod data;

use dioxus::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::avatar::Avatar;

use self::data::{CONTACT, QUESTIONS, SECTION};

const FIRST_QUESTION_ID: &str = QUESTIONS[0].id;

/// A centred heading, the questions on one card and a line that names who
/// answers the rest.
#[component]
pub fn Faqs02() -> Element {
    let default_value = vec![FIRST_QUESTION_ID.to_string()];
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto flex max-w-2xl flex-col items-center gap-10",
                div { class: "flex flex-col items-center gap-3 text-center",
                    h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{SECTION.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{SECTION.description}" }
                }
                div { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] w-full rounded-xl px-5 py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    Accordion { default_value,
                        for item in QUESTIONS.iter() {
                            AccordionItem { key: "{item.id}", value: "{item.id}",
                                AccordionTrigger { class: "py-4 text-sm", "{item.question}" }
                                AccordionContent { class: "pb-4 text-sm leading-relaxed text-pretty",
                                    "{item.answer}"
                                }
                            }
                        }
                    }
                }
                div { class: "flex flex-col items-center gap-3 text-center sm:flex-row sm:text-left",
                    Avatar {
                        class: "size-8",
                        seed: CONTACT.person.name,
                        role: "img",
                        aria_label: CONTACT.person.name,
                    }
                    p { class: "text-muted-foreground text-[13px] text-pretty",
                        "{CONTACT.lead}"
                        {" "}
                        a {
                            href: CONTACT.href,
                            class: "text-primary-ink focus-visible:ring-ring/25 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                            "{CONTACT.link_label}"
                        }
                        {" "}
                        "{CONTACT.tail}"
                    }
                }
            }
        }
    }
}
