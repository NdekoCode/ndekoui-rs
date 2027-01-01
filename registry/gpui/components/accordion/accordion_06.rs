use ndekoui_gpui::accordion::{
    AccordionHeader as AccordionHeaderPrimitive, AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_gpui::icons::{BoxIcon, CreditCardIcon, DownloadIcon, EyeIcon, Icon};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{Accordion, AccordionContent, AccordionItem};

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

fn trigger_look() -> Look {
    Look::new()
        .group("accordion-trigger")
        .flex()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_4()
        .rounded(theme().radius_md)
        .py_3()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("disabled", |look| look.pointer_events_none().opacity(0.5))
}

fn plus_minus_look() -> Look {
    Look::new()
        .size_4()
        .flex_shrink_0()
        .using(|look, vars| look.stroke(vars.current()))
        .text_color(theme().muted_foreground)
        .stroke_width(px(1.75))
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data("accordion-trigger", "panel-open", |look| look.rotate(180.0))
}

/// A plus whose upright bar turns into the other one when the row opens.
fn plus_minus() -> impl IntoElement {
    let upright = Look::new()
        .origin(0.5, 0.5)
        .transition(Moves::MOVE | Moves::OPACITY, 200, Curve::OutStrong)
        .group_data("accordion-trigger", "panel-open", |look| {
            look.rotate(90.0).opacity(0.0)
        });
    paint::vector(24.0, 24.0)
        .look(plus_minus_look())
        .shape(
            paint::path("M12 4V20")
                .look(upright)
                .attribute("stroke-linecap", "round"),
        )
        .shape(paint::path("M20 12L4 12").attribute("stroke-linecap", "round"))
}

struct PlusMinusTrigger {
    key: Key,
    look: Option<Look>,
    children: Vec<AnyElement>,
}

component!(PlusMinusTrigger);

impl PlusMinusTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl ParentElement for PlusMinusTrigger {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PlusMinusTrigger {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([trigger_look(), caller_looks]);
        AccordionHeaderPrimitive::new()
            .look(Look::new().flex())
            .child(
                AccordionTriggerPrimitive::new()
                    .look(look)
                    .children(children)
                    .child(plus_minus()),
            )
    }
}

pub struct Accordion06 {
    key: Key,
}

component!(Accordion06);
ndekoui_gpui::default_new!(Accordion06);

#[allow(dead_code)]
impl Accordion06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["export".to_string()];
        Accordion::new()
            .default_value(default_value)
            .children(QUESTIONS.iter().map(|question| {
                AccordionItem::new()
                    .key(question.value)
                    .value(question.value)
                    .child(
                        PlusMinusTrigger::new().child(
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
