use ndekoui_gpui::icons::{
    BoxIcon, CalendarIcon, ChevronDownIcon, ClockIcon, CreditCardIcon, DownloadIcon, EyeIcon,
    FileSpreadsheetIcon, FolderPlusIcon, Icon, LockIcon, RefreshCwIcon, UserRoundPlusIcon,
    UsersIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

struct Answer {
    title: &'static str,
    content: &'static str,
    icon: Icon,
    is_open_by_default: Option<bool>,
}

impl PartialEq for Answer {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

struct Question {
    value: &'static str,
    title: &'static str,
    icon: Icon,
    answers: &'static [Answer],
}

const QUESTIONS: &[Question] = &[
    Question {
        value: "free-plan",
        title: "What is included in the free plan?",
        icon: BoxIcon,
        answers: &[
            Answer {
                title: "Is there a limit on teammates?",
                content: "No. Every plan lets you invite as many teammates as you need.",
                icon: UsersIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "What happens at the fourth project?",
                content: "You are asked to upgrade before creating it. Existing projects stay as they are.",
                icon: FolderPlusIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "change-plan",
        title: "Can I change my plan later?",
        icon: CreditCardIcon,
        answers: &[
            Answer {
                title: "Are upgrades prorated?",
                content: "Yes. You pay only for the days left in the current billing period.",
                icon: CalendarIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "Can I switch to yearly billing?",
                content: "Yes, at any time from the Billing page. The switch applies at the next renewal.",
                icon: RefreshCwIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "export",
        title: "How do I export my data?",
        icon: DownloadIcon,
        answers: &[
            Answer {
                title: "Which formats are available?",
                content: "CSV for projects and tasks, and the original files for attachments.",
                icon: FileSpreadsheetIcon,
                is_open_by_default: Some(true),
            },
            Answer {
                title: "Can exports run on a schedule?",
                content: "Yes. A weekly or monthly export can be sent to the workspace owner by email.",
                icon: ClockIcon,
                is_open_by_default: None,
            },
        ],
    },
    Question {
        value: "access",
        title: "Who can see my projects?",
        icon: EyeIcon,
        answers: &[
            Answer {
                title: "Can I share a project with a guest?",
                content: "Yes. A guest sees only the projects they are invited to.",
                icon: UserRoundPlusIcon,
                is_open_by_default: None,
            },
            Answer {
                title: "Can I make a project private?",
                content: "Yes. A private project is hidden from everyone who is not a member.",
                icon: LockIcon,
                is_open_by_default: None,
            },
        ],
    },
];

fn answer_trigger_look() -> Look {
    Look::new()
        .group("answer")
        .flex()
        .w_full()
        .cursor_pointer()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct AnswerRow {
    key: Key,
    answer: &'static Answer,
}

component!(AnswerRow);

impl AnswerRow {
    #[track_caller]
    pub fn new(answer: &'static Answer) -> Self {
        Self {
            key: Key::here(),
            answer,
        }
    }
}

impl RenderOnce for AnswerRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { answer, .. } = self;

        let default_open = answer.is_open_by_default.unwrap_or_default();
        Collapsible::new()
            .look(
                Look::new()
                    .hairline_t()
                    .border_color(theme().border)
                    .py_3()
                    .pl_6()
                    .pr_4(),
            )
            .default_open(default_open)
            .child(
                CollapsibleTrigger::new()
                    .look(answer_trigger_look())
                    .child(
                        ChevronDownIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .mt_0p5()
                                .size_4()
                                .flex_shrink_0()
                                .transition(Moves::MOVE, 200, Curve::OutStrong)
                                .group_data("answer", "panel-open", |look| look.rotate(180.0)),
                        ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_3())
                            .child(
                                (answer.icon)
                                    .draw()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .size_4()
                                            .flex_shrink_0(),
                                    )
                                    .into_any_element(),
                            )
                            .child(answer.title),
                    ),
            )
            .child(
                CollapsibleContent::new()
                    .child(div().look(Look::new().pl_6().pt_1()).child(answer.content)),
            )
    }
}

pub struct Accordion20 {
    key: Key,
}

component!(Accordion20);
ndekoui_gpui::default_new!(Accordion20);

#[allow(dead_code)]
impl Accordion20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion20 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["export".to_string()];
        Accordion::new()
            .default_value(default_value)
            .children(QUESTIONS.iter().map(|question| {
                AccordionItem::new()
                    .key(question.value)
                    .value(question.value)
                    .child(
                        AccordionTrigger::new()
                            .chevron_first(true)
                            .look(Look::new().justify_start().gap_3())
                            .child(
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
                        AccordionContent::new().look(Look::new().pb_0()).children(
                            question
                                .answers
                                .iter()
                                .map(|answer| AnswerRow::new(answer).key(answer.title)),
                        ),
                    )
            }))
    }
}
