use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::input::Input;

const ROW: &str = "flex flex-wrap items-center gap-x-4 gap-y-3 py-4 transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:translate-y-1.5 starting:opacity-0 motion-reduce:starting:translate-y-0";

#[component]
pub fn Panel(children: Children) -> impl IntoView {
    view! {
        <section class="bg-card hairline-ring ring-border rounded-xl p-5">{children()}</section>
    }
}

#[component]
pub fn RowPanel(label: &'static str, children: Children) -> impl IntoView {
    view! {
        <ul
            aria-label=label
            class="bg-card hairline-ring ring-border hairline-divide-y divide-border rounded-xl px-5"
        >
            {children()}
        </ul>
    }
}

#[component]
pub fn PanelRow(
    #[prop(into, optional)] lead: Option<ViewFn>,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] line: Signal<String>,
    #[prop(into, optional)] badge: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    view! {
        <li class=ROW>
            {lead.map(|lead| lead.run())}
            <div class="min-w-0 flex-1 basis-48">
                <div class="flex items-center gap-2">
                    <p class="truncate text-[13px] font-medium">{move || title.get()}</p>
                    {badge.map(|badge| badge.run())}
                </div>
                <p class="text-muted-foreground text-xs text-pretty break-words">
                    {move || line.get()}
                </p>
            </div>
            {children()}
        </li>
    }
}

#[component]
pub fn RowMark(children: Children) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg"
        >
            {children()}
        </span>
    }
}

#[component]
pub fn SearchBox(label: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="relative min-w-0 flex-1 basis-48">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-2.5 top-1/2 size-4 -translate-y-1/2" />
            <Input
                attr:r#type="search"
                attr:aria-label=label
                attr:placeholder=label
                value=value
                on_value_change=move |next: String| value.set(next)
                class="ps-8"
            />
        </div>
    }
}
