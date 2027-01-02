use ndekoui_gpui::icons::{BoxIcon, CreditCardIcon, DownloadIcon, EyeIcon, Icon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

struct Question {
    value: &'static str,
    icon: Icon,
    title: &'static str,
    content: &'static str,
}

const QUESTIONS: [Question; 4] = [
    Question {
        value: "free-plan",
        icon: BoxIcon,
        title: "What is included in the free plan?",
        content: "Three projects, unlimited tasks and 30 days of activity history. Invite as many teammates as you need; billing starts only when you create a fourth project.",
    },
    Question {
        value: "change-plan",
        icon: CreditCardIcon,
        title: "Can I change my plan later?",
        content: "Yes. An upgrade applies right away and the difference is prorated on the next invoice. A downgrade takes effect at the end of the current billing period.",
    },
    Question {
        value: "export",
        icon: DownloadIcon,
        title: "How do I export my data?",
        content: "Open Settings, then Export. You receive a ZIP archive with every project as a CSV file and every attachment in its original format, usually within a few minutes.",
    },
    Question {
        value: "access",
        icon: EyeIcon,
        title: "Who can see my projects?",
        content: "Only the members you invite. Each project keeps its own access list, and a guest sees only the projects they were added to.",
    },
];

pub struct Accordion05 {
    key: Key,
}

component!(Accordion05);
ndekoui_gpui::default_new!(Accordion05);

#[allow(dead_code)]
impl Accordion05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["export".to_string()];
        Accordion::new()
            .default_value(default_value)
            .children(QUESTIONS.iter().map(|question| {
                AccordionItem::new()
                    .key(question.value)
                    .value(question.value)
                    .child(
                        AccordionTrigger::new().child(
                            div()
                                .look(Look::new().flex().items_center().gap_3())
                                .child(
                                    (question.icon)
                                        .draw()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .flex_shrink_0(),
                                        )
                                        .into_any_element(),
                                )
                                .child(question.title),
                        ),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().pl_7())
                            .child(question.content),
                    )
            }))
    }
}
