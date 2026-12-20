//! Release notes that open under their title.

use leptos::prelude::*;

use crate::components::core::disclosure::{Disclosure, DisclosureContent, DisclosureTrigger};

const CHANGES: [&str; 3] = [
    "Recurring tasks on every board",
    "Calendar sync for shared boards",
    "Search inside attachments",
];

#[component]
pub fn DisclosureBasic() -> impl IntoView {
    view! {
        <Disclosure class="bg-card hairline-ring ring-border w-[330px] rounded-xl px-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <DisclosureTrigger class="text-foreground w-full py-2.5 text-left text-sm font-medium">
                "Release notes, version 2.4"
            </DisclosureTrigger>
            <DisclosureContent>
                <div class="overflow-hidden pb-3">
                    <div class="text-muted-foreground pt-1 text-[13px]">
                        <p>
                            "Version 2.4 shipped on 14 March for every workspace. "
                            <strong class="text-foreground font-medium">"Nothing to install"</strong>
                            ": the desktop app updates on its next launch."
                        </p>
                        <ul class="bg-foreground/[0.04] mt-2 list-inside list-disc space-y-1 rounded-lg p-2.5">
                            {CHANGES.map(|change| view! { <li>{change}</li> }).collect_view()}
                        </ul>
                    </div>
                </div>
            </DisclosureContent>
        </Disclosure>
    }
}
