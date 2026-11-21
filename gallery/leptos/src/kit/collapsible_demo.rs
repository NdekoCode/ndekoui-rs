//! The collapsible's demo, as `app/kit/_demos/layout-demos.tsx` draws it in
//! ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, FileTextIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};

const ATTACHMENTS: [&str; 3] = ["pricing-copy.docx", "hero-sketch.png", "launch-plan.pdf"];

fn attachment(file: &'static str) -> impl IntoView {
    view! {
        <li class="hairline-ring ring-border flex items-center gap-2 rounded-lg px-3 py-2">
            <FileTextIcon class="text-muted-foreground size-4" />
            {file}
        </li>
    }
}

/// A count of attached files whose list opens and closes.
#[component]
pub fn CollapsibleDemo() -> impl IntoView {
    let attachment_count = count_of(ATTACHMENTS.len(), "file attached", Some("files attached"));
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_classes = cn(&[&variant_classes]);

    view! {
        <Collapsible class="flex w-full max-w-xs flex-col gap-2">
            <div class="flex items-center justify-between gap-2">
                <p class="text-[13px] font-medium">{attachment_count}</p>
                <CollapsibleTrigger class=trigger_classes attr:aria-label="Show or hide the files">
                    <ChevronsUpDownIcon />
                </CollapsibleTrigger>
            </div>
            <CollapsibleContent>
                <ul class="flex flex-col gap-1.5 p-px text-[13px]">
                    {ATTACHMENTS.map(attachment)}
                </ul>
            </CollapsibleContent>
        </Collapsible>
    }
}

pub fn render() -> AnyView {
    view! { <CollapsibleDemo /> }.into_any()
}
