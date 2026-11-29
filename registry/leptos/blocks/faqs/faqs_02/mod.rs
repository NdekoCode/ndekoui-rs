pub mod data;

use leptos::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::avatar::Avatar;

use self::data::{CONTACT, QUESTIONS, Question, SECTION};

const FIRST_QUESTION_ID: &str = QUESTIONS[0].id;

fn item_of(item: &'static Question) -> impl IntoView + use<> {
    let value = item.id;
    let text = item.question;
    let text_2 = item.answer;
    view! {
        <AccordionItem value=value>
            <AccordionTrigger class="py-4 text-sm">{text}</AccordionTrigger>
            <AccordionContent class="pb-4 text-sm leading-relaxed text-pretty">
                {text_2}
            </AccordionContent>
        </AccordionItem>
    }
}

/// A centred heading, the questions on one card and a line that names who
/// answers the rest.
#[component]
pub fn Faqs02() -> impl IntoView {
    let questions = move || {
        let questions = QUESTIONS.iter().map(item_of);
        questions.collect_view()
    };
    let default_value = vec![FIRST_QUESTION_ID.to_string()];
    let seed = CONTACT.person.name;
    let aria_label = CONTACT.person.name;
    let href = CONTACT.href;
    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div class="mx-auto flex max-w-2xl flex-col items-center gap-10">
                <div class="flex flex-col items-center gap-3 text-center">
                    <h2 class="text-2xl font-semibold text-balance sm:text-3xl">{SECTION.title}</h2>
                    <p class="text-muted-foreground text-base text-pretty">{SECTION.description}</p>
                </div>
                <div
                    class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] w-full rounded-xl px-5 py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                >
                    <Accordion default_value=default_value>{questions}</Accordion>
                </div>
                <div class="flex flex-col items-center gap-3 text-center sm:flex-row sm:text-left">
                    <Avatar class="size-8" seed=seed attr:role="img" attr:aria-label=aria_label />
                    <p class="text-muted-foreground text-[13px] text-pretty">
                        {CONTACT.lead}
                        {" "}
                        <a
                            href=href
                            class="text-primary-ink focus-visible:ring-ring/25 rounded-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]"
                        >
                            {CONTACT.link_label}
                        </a>
                        {" "}
                        {CONTACT.tail}
                    </p>
                </div>
            </div>
        </section>
    }
}
