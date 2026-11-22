use leptos::prelude::*;
use ndekoui_leptos::accordion::{
    AccordionHeader as AccordionHeaderPrimitive, AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::accordion::{Accordion, AccordionContent, AccordionItem};

struct Question {
    value: &'static str,
    title: &'static str,
    content: &'static str,
}

const QUESTIONS: [Question; 4] = [
    Question {
        value: "free-plan",
        title: "What is included in the free plan?",
        content: "Three projects, unlimited tasks and 30 days of activity history. Invite as many teammates as you need; billing starts only when you create a fourth project.",
    },
    Question {
        value: "change-plan",
        title: "Can I change my plan later?",
        content: "Yes. An upgrade applies right away and the difference is prorated on the next invoice. A downgrade takes effect at the end of the current billing period.",
    },
    Question {
        value: "export",
        title: "How do I export my data?",
        content: "Open Settings, then Export. You receive a ZIP archive with every project as a CSV file and every attachment in its original format, usually within a few minutes.",
    },
    Question {
        value: "access",
        title: "Who can see my projects?",
        content: "Only the members you invite. Each project keeps its own access list, and a guest sees only the projects they were added to.",
    },
];

const TRIGGER: &str = concat!(
    "group/accordion-trigger flex flex-1 cursor-pointer items-center justify-between gap-4 rounded-md py-3 text-left text-[13px] font-medium text-foreground transition-colors ",
    "data-disabled:pointer-events-none data-disabled:opacity-50 ",
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25",
);

const PLUS_MINUS: &str = concat!(
    "size-4 shrink-0 text-muted-foreground transition-[rotate] duration-200 ease-(--ease-out-strong) group-data-panel-open/accordion-trigger:rotate-180 ",
    "[&>path:first-child]:origin-center [&>path:first-child]:transition-[rotate,opacity] [&>path:first-child]:duration-200 [&>path:first-child]:ease-(--ease-out-strong) ",
    "group-data-panel-open/accordion-trigger:[&>path:first-child]:rotate-90 group-data-panel-open/accordion-trigger:[&>path:first-child]:opacity-0",
);

const ROWS: &str =
    "rounded-xl bg-card shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border";

const ROW_ITEM: &str = concat!(
    "relative px-4 outline-none first:rounded-t-xl last:rounded-b-xl ",
    "has-focus-visible:z-10 has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25",
);

fn question_of(question: &Question) -> impl IntoView + use<> {
    let value = question.value;
    let text = question.title;
    let text_2 = question.content;
    view! {
        <AccordionItem value=value class=ROW_ITEM>
            <PlusMinusTrigger class="justify-start gap-3 focus-visible:ring-0 [&>svg]:-order-1">
                {text}
            </PlusMinusTrigger>
            <AccordionContent class="ps-7">{text_2}</AccordionContent>
        </AccordionItem>
    }
}

#[component]
fn PlusMinusTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let caller_classes = move || {
        let caller_class = class.get();
        caller_class.unwrap_or_default()
    };
    let class = Signal::derive(move || cn(&[TRIGGER, &caller_classes()]));
    view! {
        <AccordionHeaderPrimitive class="flex">
            <AccordionTriggerPrimitive class=class>
                {children()}
                <PlusIcon class=PLUS_MINUS />
            </AccordionTriggerPrimitive>
        </AccordionHeaderPrimitive>
    }
}

/// Rows of a single card with the plus before each question.
#[component]
pub fn Accordion18() -> impl IntoView {
    let questions = move || {
        let questions = QUESTIONS.iter().map(question_of);
        questions.collect_view()
    };
    let default_value = vec!["export".to_string()];
    view! { <Accordion default_value=default_value class=ROWS>{questions}</Accordion> }
}
