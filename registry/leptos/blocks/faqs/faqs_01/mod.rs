pub mod data;

use leptos::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::button::{Button, ButtonVariant};

use self::data::{QUESTION_GROUPS, Question, QuestionGroup, SECTION};

const FIRST_QUESTION_ID: &str = QUESTION_GROUPS[0].questions[0].id;

fn group_of(group: &'static QuestionGroup) -> impl IntoView + use<> {
    let href = format!("#{}", group.id);
    view! {
        <li>
            <a
                href=href
                class="text-muted-foreground hover:text-foreground hover:bg-foreground/5 focus-visible:ring-ring/25 -mx-2 flex h-8 items-center rounded-md px-2 text-[13px] transition-colors outline-none focus-visible:ring-[3px]"
            >
                {group.title}
            </a>
        </li>
    }
}

fn item_of(item: &'static Question) -> impl IntoView + use<> {
    let value = item.id;
    let text = item.question;
    let text_2 = item.answer;
    view! {
        <AccordionItem value=value>
            <AccordionTrigger class="text-sm">{text}</AccordionTrigger>
            <AccordionContent class="text-sm leading-relaxed text-pretty">
                {text_2}
            </AccordionContent>
        </AccordionItem>
    }
}

fn question_group_of(group: &'static QuestionGroup) -> impl IntoView + use<> {
    let questions = move || {
        let questions = group.questions.iter().map(item_of);
        questions.collect_view()
    };
    let id = group.id;
    let aria_labelledby = format!("{}-title", group.id);
    let id_2 = format!("{}-title", group.id);
    let default_value = vec![FIRST_QUESTION_ID.to_string()];
    view! {
        <section id=id aria-labelledby=aria_labelledby class="flex scroll-mt-8 flex-col gap-1">
            <h3 id=id_2 class="text-primary-ink text-xs font-medium">{group.title}</h3>
            <Accordion default_value=default_value>{questions}</Accordion>
        </section>
    }
}

/// The title, topic links and a support action on the left, questions grouped
/// by topic on the right, each answer opening with the panel height transition.
#[component]
pub fn Faqs01() -> impl IntoView {
    let question_groups = QUESTION_GROUPS.iter().map(group_of);
    let question_groups = question_groups.collect_view();
    let question_groups_2 = QUESTION_GROUPS.iter().map(question_group_of);
    let question_groups_2 = question_groups_2.collect_view();
    let href = SECTION.contact_href;
    view! {
        <section class="px-4 py-16 sm:px-6 sm:py-24 lg:px-8">
            <div
                class="mx-auto grid max-w-6xl gap-10 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-16"
            >
                <div class="flex flex-col items-start gap-6 lg:sticky lg:top-12 lg:self-start">
                    <div class="flex flex-col gap-3">
                        <h2 class="text-2xl font-semibold text-balance sm:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground max-w-sm text-base text-pretty">
                            {SECTION.description}
                        </p>
                    </div>
                    <nav aria-label="Question topics" class="hidden lg:block">
                        <ul class="flex flex-col gap-0.5">{question_groups}</ul>
                    </nav>
                    <Button variant=ButtonVariant::Outline href=href>
                        {SECTION.contact_label}
                    </Button>
                </div>
                <div class="flex flex-col gap-10">{question_groups_2}</div>
            </div>
        </section>
    }
}
