use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    DescriptionElement, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter,
    DialogHeader, DialogTitle, DialogTrigger,
};

#[derive(Clone)]
struct FaqItem {
    question: &'static str,
    answer: &'static str,
}

const FAQ_ITEMS: [FaqItem; 9] = [
    FaqItem {
        question: "Creating an account",
        answer: "Sign up with your work email and open the link we send you. You can also join with Google if your company uses it.",
    },
    FaqItem {
        question: "Resetting your password",
        answer: "Choose Forgot password on the sign-in page and follow the link in the email. The link works for 30 minutes.",
    },
    FaqItem {
        question: "Plans and billing",
        answer: "The Free plan covers up to 3 projects. The Team plan adds unlimited projects, guests and version history, billed per member each month.",
    },
    FaqItem {
        question: "Getting help",
        answer: "Write to support from the help menu at any time. We answer within one business day.",
    },
    FaqItem {
        question: "Keeping your data safe",
        answer: "Data is encrypted in transit and at rest. Admins can require single sign-on and see a log of every sign-in.",
    },
    FaqItem {
        question: "Supported devices",
        answer: "The web app runs in any current browser. Desktop apps exist for macOS and Windows, mobile apps for iOS and Android.",
    },
    FaqItem {
        question: "Cancelling a subscription",
        answer: "Cancel from Settings, then Billing. Your workspace stays on the paid plan until the end of the period you paid for.",
    },
    FaqItem {
        question: "Payment methods",
        answer: "We accept major credit cards, and bank transfers for yearly plans. Invoices go to the billing email every month.",
    },
    FaqItem {
        question: "Exporting your work",
        answer: "Export any project as CSV or JSON from its settings. Exports include tasks, comments and links to attachments.",
    },
];

fn scroll_body_look() -> Look {
    Look::new()
        .flex()
        .min_h_0()
        .flex_1()
        .flex_col()
        .gap_4()
        .overflow_y_scroll()
        .px_6()
        .pt_6()
        .pb_5()
        .mask_fade(Edge::Top, px(0.0), rems(1.25))
        .mask_fade(Edge::Bottom, px(0.0), rems(1.25))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

pub struct Dialog06 {
    key: Key,
}

component!(Dialog06);
ndekoui_gpui::default_new!(Dialog06);

#[allow(dead_code)]
impl Dialog06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dialog06 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let look_2 = button_variants(ButtonVariant::Default, ButtonSize::Lg);
        Dialog::new()
            .child(DialogTrigger::new().look(look).child("Open FAQ"))
            .child(
                DialogContent::new()
                    .look(
                        Look::new()
                            .h(px(640.0).min(vh(80.0)))
                            .overflow_hidden()
                            .p_0(),
                    )
                    .show_close_button(false)
                    .animate_size(false)
                    .content_look(Look::new().h_full().gap_0())
                    .child(
                        html::tag()
                            .look(scroll_body_look())
                            .tabindex(0)
                            .child(
                                DialogHeader::new()
                                    .look(Look::new().pr_0())
                                    .child(DialogTitle::new().child("Frequently asked questions")),
                            )
                            .child(
                                DialogDescription::new()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .line_height(relative(1.625)),
                                    )
                                    .element(DescriptionElement::Div)
                                    .children(FAQ_ITEMS.iter().map(|item| {
                                        div()
                                            .id(item.question)
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().foreground)
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(item.question),
                                            )
                                            .child(div().child(item.answer))
                                    })),
                            ),
                    )
                    .child(
                        DialogFooter::new()
                            .look(Look::new().px_6().pt_4().pb_6())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .href("#")
                                    .child("Contact support"),
                            )
                            .child(DialogClose::new().look(look_2).child("Close")),
                    ),
            )
    }
}
