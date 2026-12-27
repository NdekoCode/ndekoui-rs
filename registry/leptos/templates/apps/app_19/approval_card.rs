use leptos::prelude::*;
use ndekoui_leptos::icons::HandIcon;

use crate::components::ui::button::{Button, ButtonVariant};

use super::model::{Approval, Desk};

#[component]
pub fn ApprovalCard(approval: Approval, desk: RwSignal<Desk>) -> impl IntoView {
    let details = approval
        .details
        .iter()
        .map(|detail| view! { <li class="truncate text-[13px]">{*detail}</li> })
        .collect_view();
    view! {
        <section
            aria-label="Your answer is needed"
            class="bg-warning/10 flex flex-col gap-3 rounded-xl p-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-2 starting:opacity-0 motion-reduce:transition-none"
        >
            <div class="flex items-center gap-2">
                <HandIcon class="text-warning-foreground size-4 shrink-0" />
                <h3 class="text-sm font-medium">{approval.title}</h3>
            </div>
            <ul class="flex flex-col gap-1">{details}</ul>
            <div class="flex flex-wrap gap-2">
                <Button
                    attr:aria-keyshortcuts="A"
                    on_click=move |_| desk.update(Desk::allow)
                >
                    {approval.yes}
                </Button>
                <Button
                    variant=ButtonVariant::Outline
                    attr:aria-keyshortcuts="S"
                    on_click=move |_| desk.update(Desk::refuse)
                >
                    "Skip this step"
                </Button>
            </div>
        </section>
    }
}
