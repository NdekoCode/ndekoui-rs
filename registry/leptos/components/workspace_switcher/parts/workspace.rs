use leptos::prelude::*;

use crate::components::ui::company_mark::CompanyMark;

pub const SWITCH_TRIGGER: &str = "bg-card hairline-ring ring-border hover:bg-foreground/[0.02] data-popup-open:bg-foreground/[0.03] focus-visible:ring-ring flex h-12 w-full min-w-0 items-center gap-2.5 rounded-lg px-2.5 text-left shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-2";

pub const SWITCH_CHEVRON: &str = "text-muted-foreground size-3.5 shrink-0";

pub fn count_text(count: u32, one: &str, many: &str) -> String {
    if count == 1 {
        return format!("1 {one}");
    }
    format!("{count} {many}")
}

#[component]
pub fn WorkspaceFace(
    #[prop(into)] name: Signal<String>,
    #[prop(into)] hint: Signal<String>,
) -> impl IntoView {
    view! {
        <CompanyMark seed=name class="size-7 rounded-md" />
        <span class="flex min-w-0 flex-1 flex-col">
            <span class="truncate text-[13px] font-medium">{move || name.get()}</span>
            <span class="text-muted-foreground truncate text-xs">{move || hint.get()}</span>
        </span>
    }
}
