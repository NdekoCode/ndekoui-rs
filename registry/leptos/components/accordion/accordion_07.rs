use leptos::prelude::*;

use crate::components::ui::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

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

fn section_of(section: &Section) -> impl IntoView + use<> {
    let value = section.value;
    let text = section.title;
    let text_2 = section.description;
    let text_3 = section.content;
    view! {
        <AccordionItem value=value>
            <AccordionTrigger>
                <span class="flex flex-col gap-0.5">
                    <span>{text}</span>
                    <span class="text-muted-foreground text-xs font-normal">{text_2}</span>
                </span>
            </AccordionTrigger>
            <AccordionContent>{text_3}</AccordionContent>
        </AccordionItem>
    }
}

/// Settings sections with a one-line description under each title.
#[component]
pub fn Accordion07() -> impl IntoView {
    let sections = move || {
        let sections = SECTIONS.iter().map(section_of);
        sections.collect_view()
    };
    let default_value = vec!["two-step".to_string()];
    view! { <Accordion default_value=default_value>{sections}</Accordion> }
}
