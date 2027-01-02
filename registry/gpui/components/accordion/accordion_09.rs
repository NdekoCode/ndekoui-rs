use ndekoui_gpui::icons::{BellIcon, Icon, LifeBuoyIcon, Link2Icon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

struct Section {
    value: &'static str,
    icon: Icon,
    title: &'static str,
    description: &'static str,
    content: &'static str,
}

const SECTIONS: [Section; 4] = [
    Section {
        value: "accounts",
        icon: Link2Icon,
        title: "Connected accounts",
        description: "Manage your linked social and work accounts",
        content: "Connect a Google, GitHub or Microsoft account to sign in with one click and bring your preferences along. You can revoke access to any connected account at any time.",
    },
    Section {
        value: "notifications",
        icon: BellIcon,
        title: "Notifications",
        description: "Choose which updates reach you",
        content: "Pick the updates you want: security alerts, billing updates, product announcements, usage reports and scheduled maintenance. Each one can arrive by email, SMS or push notification.",
    },
    Section {
        value: "two-step",
        icon: ShieldCheckIcon,
        title: "2-step verification",
        description: "Add an extra layer of security to your account",
        content: "Ask for a second step at sign-in: an authenticator app, a code sent by SMS or a security key. An authenticator app is the most secure choice.",
    },
    Section {
        value: "support",
        icon: LifeBuoyIcon,
        title: "Contact support",
        description: "Reach the team by chat or email",
        content: "For billing questions, technical issues or anything else, start a live chat, write to support@example.com or book a call with the technical team.",
    },
];

pub struct Accordion09 {
    key: Key,
}

component!(Accordion09);
ndekoui_gpui::default_new!(Accordion09);

#[allow(dead_code)]
impl Accordion09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Accordion09 {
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
                                .look(Look::new().flex().items_center().gap_3())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .keycap_3d()
                                                .flex()
                                                .size_9()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded(theme().radius_lg),
                                        )
                                        .child(
                                            (section.icon)
                                                .draw()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .size_4(),
                                                )
                                                .into_any_element(),
                                        ),
                                )
                                .child(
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
                        ),
                    )
                    .child(
                        AccordionContent::new()
                            .look(Look::new().pl_12())
                            .child(section.content),
                    )
            }))
    }
}
