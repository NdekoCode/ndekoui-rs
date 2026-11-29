pub mod data;

use dioxus::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{QUESTION_GROUPS, SECTION};

const FIRST_QUESTION_ID: &str = QUESTION_GROUPS[0].questions[0].id;

/// The title, topic links and a support action on the left, questions grouped
/// by topic on the right, each answer opening with the panel height transition.
#[component]
pub fn Faqs01() -> Element {
    rsx! {
        section { class: "px-4 py-16 sm:px-6 sm:py-24 lg:px-8",
            div { class: "mx-auto grid max-w-6xl gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-16",
                div { class: "flex flex-col items-start gap-6 lg:sticky lg:top-12 lg:self-start",
                    div { class: "flex flex-col gap-3",
                        h2 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground max-w-sm text-base text-pretty",
                            "{SECTION.description}"
                        }
                    }
                    nav {
                        aria_label: "Question topics",
                        class: "hidden lg:block",
                        ul { class: "flex flex-col gap-0.5",
                            for group in QUESTION_GROUPS.iter() {
                                li { key: "{group.id}",
                                    a {
                                        href: "#{group.id}",
                                        class: "text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 -mx-2 flex h-8 items-center rounded-md px-2 text-[13px] transition-colors outline-none focus-visible:ring-[3px]",
                                        "{group.title}"
                                    }
                                }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        href: SECTION.contact_href,
                        "{SECTION.contact_label}"
                    }
                }
                div { class: "flex flex-col gap-10",
                    for group in QUESTION_GROUPS.iter() {
                        section {
                            key: "{group.id}",
                            id: "{group.id}",
                            aria_labelledby: "{group.id}-title",
                            class: "flex scroll-mt-8 flex-col gap-1",
                            h3 {
                                id: "{group.id}-title",
                                class: "text-primary-ink text-xs font-medium",
                                "{group.title}"
                            }
                            Accordion { default_value: vec![FIRST_QUESTION_ID.to_string()],
                                for item in group.questions.iter() {
                                    AccordionItem { key: "{item.id}", value: "{item.id}",
                                        AccordionTrigger { class: "text-sm", "{item.question}" }
                                        AccordionContent { class: "text-sm leading-relaxed text-pretty",
                                            "{item.answer}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
