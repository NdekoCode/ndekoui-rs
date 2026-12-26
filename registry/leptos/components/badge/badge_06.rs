use leptos::prelude::*;

use crate::components::ui::badge::Badge;

#[component]
pub fn Badge06() -> impl IntoView {
    view! {
        <Badge class="items-baseline gap-1.5 leading-5">
            "Issues"
            <span class="text-[10px] font-medium tabular-nums opacity-60">"73"</span>
        </Badge>
    }
}
