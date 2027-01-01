use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

#[derive(Clone)]
struct Section {
    value: &'static str,
    title: &'static str,
    description: &'static str,
    content: &'static str,
}

const SECTIONS: [Section; 4] = [
    Section {
        value: "accounts",
        title: "Connected accounts",
        description: "Manage your linked social and work accounts",
        content: "Connect a Google, GitHub or Microsoft account to sign in with one click and bring your preferences along. You can revoke access to any connected account at any time.",
    },
    Section {
        value: "notifications",
        title: "Notifications",
        description: "Choose which updates reach you",
        content: "Pick the updates you want: security alerts, billing updates, product announcements, usage reports and scheduled maintenance. Each one can arrive by email, SMS or push notification.",
    },
    Section {
        value: "two-step",
        title: "2-step verification",
        description: "Add an extra layer of security to your account",
        content: "Ask for a second step at sign-in: an authenticator app, a code sent by SMS or a security key. An authenticator app is the most secure choice.",
    },
    Section {
        value: "support",
        title: "Contact support",
        description: "Reach the team by chat or email",
        content: "For billing questions, technical issues or anything else, start a live chat, write to support@example.com or book a call with the technical team.",
    },
];

pub struct Accordion07 {
    key: Key,
}

component!(Accordion07);
ndekoui_gpui::default_new!(Accordion07);

#[allow(dead_code)]
impl Accordion07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion07 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let default_value = vec!["two-step".to_string()];
        Accordion::new()
            .default_value(default_value)
            .children(SECTIONS.iter().map(|section| {
                AccordionItem::new()
                    .key(section.value)
                    .value(section.value)
                    .child(
                        AccordionTrigger::new().child(
                            div()
                                .look(Look::new().flex().flex_col().gap_0p5())
                                .child(div().child(section.title))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::NORMAL),
                                        )
                                        .child(section.description),
                                ),
                        ),
                    )
                    .child(AccordionContent::new().child(section.content))
            }))
    }
}
