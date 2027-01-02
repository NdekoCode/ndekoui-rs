use ndekoui_gpui::icons::ChevronRightIcon;
use ndekoui_gpui::motion::{SpringOptions, Target, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger, AccordionVariants,
};

const TRANSITION: Transition = Transition::Spring(SpringOptions::physical(120.0, 20.0, 1.0));

const VARIANTS: AccordionVariants = AccordionVariants {
    expanded: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    },
    collapsed: Target {
        opacity: Some(0.0),
        scale: Some(0.7),
        ..Target::NONE
    },
};

#[derive(Clone)]
struct Item {
    value: &'static str,
    title: &'static str,
    text: &'static str,
}

const ITEMS: [Item; 4] = [
    Item {
        value: "getting-started",
        title: "How do I move my team to Tidewell?",
        text: "Import your boards from a CSV file or connect your old tool from the import page. Members keep their assignments, and due dates land on the same days in every time zone.",
    },
    Item {
        value: "notifications",
        title: "Can I choose which notifications I get?",
        text: "Yes. Pick a channel for each kind of update: mentions by email, assignments in the app, a daily summary at 9 am. Quiet hours mute everything except direct mentions.",
    },
    Item {
        value: "offline",
        title: "Does it work offline?",
        text: "The desktop app keeps the last 30 days of boards on your device. Changes made offline sync as soon as you are back online, and conflicts are listed for you to review.",
    },
    Item {
        value: "cancel-plan",
        title: "What happens if I cancel my plan?",
        text: "Your workspace switches to the free plan at the end of the billing period. Nothing is deleted: boards over the free limit become read only until you upgrade again.",
    },
];

pub struct AccordionVariant {
    key: Key,
}

component!(AccordionVariant);
ndekoui_gpui::default_new!(AccordionVariant);

#[allow(dead_code)]
impl AccordionVariant {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AccordionVariant {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Accordion::new()
            .look(Look::new().flex().w_full().flex_col())
            .transition(TRANSITION)
            .variants(VARIANTS)
            .children(ITEMS.into_iter().map(|item| {
                AccordionItem::new()
                    .key(item.value)
                    .look(Look::new().py_2())
                    .value(item.value)
                    .child(
                        AccordionTrigger::new()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .w_full()
                                    .py_0p5()
                                    .text_left()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center())
                                    .child(
                                        ChevronRightIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .transition(Moves::MOVE, 200, Curve::Default)
                                                .group_data("group", "expanded", |look| {
                                                    look.rotate(90.0)
                                                }),
                                        ),
                                    )
                                    .child(div().look(Look::new().ml_2()).child(item.title)),
                            ),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().origin(0.0, 0.5))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .pt_1()
                                            .pr_2()
                                            .pl_6()
                                            .text_size(px(13.0)),
                                    )
                                    .child(item.text),
                            ),
                    )
            }))
    }
}
