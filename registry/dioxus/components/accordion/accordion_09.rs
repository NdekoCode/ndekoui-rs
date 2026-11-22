use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BellIcon, Icon, IconProps, LifeBuoyIcon, Link2Icon, ShieldCheckIcon};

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

/// Settings sections led by an icon tile, a title and a description.
#[component]
pub fn Accordion09() -> Element {
    let default_value = vec!["two-step".to_string()];
    rsx! {
        Accordion { default_value,
            for section in SECTIONS.iter() {
                AccordionItem { key: "{section.value}", value: "{section.value}",
                    AccordionTrigger {
                        span { class: "flex items-center gap-3",
                            span { class: "keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg",
                                {
                                    (section
                                        .icon)(IconProps {
                                        class: Some("text-muted-foreground size-4".to_string()),
                                        ..Default::default()
                                    })
                                }
                            }
                            span { class: "flex flex-col gap-0.5",
                                span { "{section.title}" }
                                span { class: "text-muted-foreground text-xs font-normal",
                                    "{section.description}"
                                }
                            }
                        }
                    }
                    AccordionContent { class: "ps-12", "{section.content}" }
                }
            }
        }
    }
}
