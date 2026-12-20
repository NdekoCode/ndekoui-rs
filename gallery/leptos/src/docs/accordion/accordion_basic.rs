//! Four help topics in an accordion with a hairline between them.

use leptos::prelude::*;

use crate::components::core::accordion::{
    Accordion, AccordionContent, AccordionItem, AccordionTrigger,
};

/// One item: what names it, its trigger and its text.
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

#[component]
pub fn AccordionBasic() -> impl IntoView {
    let items = ITEMS.map(|item| {
        view! {
            <AccordionItem value=item.value class="py-2">
                <AccordionTrigger class="text-foreground w-full py-0.5 text-left text-sm font-medium">
                    {item.title}
                </AccordionTrigger>
                <AccordionContent>
                    <p class="text-muted-foreground pt-1 text-[13px]">{item.text}</p>
                </AccordionContent>
            </AccordionItem>
        }
    });

    view! {
        <Accordion class="hairline-divide-y divide-border flex w-full flex-col">
            {items.collect_view()}
        </Accordion>
    }
}
