use leptos::prelude::*;

use crate::components::ui::avatar::Avatar;

const CHIP: &str = "bg-foreground/[0.03] flex items-center gap-3 rounded-lg py-2 pr-2 pl-3";

#[component]
pub fn AccountChip(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] email: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=CHIP>
            <Avatar seed=email />
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{move || name.get()}</span>
                <span class="text-muted-foreground truncate text-xs">{move || email.get()}</span>
            </span>
            {children.map(|children| children())}
        </div>
    }
}
