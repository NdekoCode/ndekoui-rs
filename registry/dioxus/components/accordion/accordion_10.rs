use dioxus::prelude::*;
use ndekoui_dioxus::accordion::{
    AccordionHeader as AccordionHeaderPrimitive, AccordionTrigger as AccordionTriggerPrimitive,
};
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    BellIcon, Icon, IconProps, LifeBuoyIcon, Link2Icon, PlusIcon, ShieldCheckIcon,
};

use crate::components::ui::accordion::{Accordion, AccordionContent, AccordionItem};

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

#[component]
fn PlusMinusTrigger(#[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&[TRIGGER, &caller_classes]);
    rsx! {
        AccordionHeaderPrimitive { class: "flex",
            AccordionTriggerPrimitive { class,
                {children}
                PlusIcon { class: PLUS_MINUS }
            }
        }
    }
}

/// Settings sections led by an icon tile, closed with a plus that becomes a
/// minus.
#[component]
pub fn Accordion10() -> Element {
    let default_value = vec!["two-step".to_string()];
    rsx! {
        Accordion { default_value,
            for section in SECTIONS.iter() {
                AccordionItem { key: "{section.value}", value: "{section.value}",
                    PlusMinusTrigger {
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
