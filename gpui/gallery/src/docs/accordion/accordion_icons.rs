use ndekoui_gpui::icons::ChevronUpIcon;
use ndekoui_gpui::motion::{CubicBezier, Transition};
use ndekoui_gpui::prelude::*;

use crate::components::core::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

const EASE_IN_OUT_STRONG: CubicBezier = CubicBezier::new(0.77, 0.0, 0.175, 1.0);

const TRANSITION: Transition = Transition::tween(0.2, EASE_IN_OUT_STRONG);

#[derive(Clone)]
struct Item {
    value: &'static str,
    title: &'static str,
    text: &'static str,
}

const ITEMS: [Item; 4] = [
    Item {
        value: "getting-started",
        title: "Getting started",
        text: "Create a workspace, invite two teammates and connect the calendar you already use. Tidewell copies your existing events in the background, so your first week is ready before you finish setting up your profile.",
    },
    Item {
        value: "sharing-a-workspace",
        title: "Sharing a workspace",
        text: "Every member sees the boards they belong to and nothing else. Guests can comment on a single board without joining the workspace, and you can remove their access at any time from the members page.",
    },
    Item {
        value: "billing-and-invoices",
        title: "Billing and invoices",
        text: "You are billed per active member at the start of each month. Invoices are emailed to the workspace owner and stay available in the billing settings, ready to download as PDF.",
    },
    Item {
        value: "exporting-your-data",
        title: "Exporting your data",
        text: "Export boards, comments and attachments as a single archive from the workspace settings. Large workspaces take a few minutes; we email you a link when the archive is ready.",
    },
];

pub struct AccordionIcons {
    key: Key,
}

component!(AccordionIcons);
ndekoui_gpui::default_new!(AccordionIcons);

#[allow(dead_code)]
impl AccordionIcons {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AccordionIcons {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Accordion::new()
            .look(
                Look::new()
                    .children_look(|look| {
                        look.not_last(|look| {
                            look.border_b(theme().hairline).border_color(theme().border)
                        })
                    })
                    .flex()
                    .w_full()
                    .flex_col(),
            )
            .transition(TRANSITION)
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
                                    .text_left()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().justify_between())
                                    .child(div().child(item.title))
                                    .child(
                                        ChevronUpIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .transition(Moves::MOVE, 200, Curve::Default)
                                                .group_data("group", "expanded", |look| {
                                                    look.rotate(-180.0)
                                                }),
                                        ),
                                    ),
                            ),
                    )
                    .child(
                        AccordionContent::new().child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pt_1()
                                        .text_size(px(13.0)),
                                )
                                .child(item.text),
                        ),
                    )
            }))
    }
}
