use leptos::prelude::*;
use ndekoui_leptos::cn;

const SHELL: &str = "flex w-full flex-col items-center justify-center gap-4 px-6 py-10 text-center";

const ICON_TILE: &str = "bg-foreground/[0.05] text-muted-foreground flex size-10 shrink-0 items-center justify-center rounded-xl [&_svg:not([class*='size-'])]:size-5";

const ACTIONS: &str = "flex flex-wrap items-center justify-center gap-2";

#[component]
pub fn EmptyState(
    #[prop(into)] title: Signal<String>,
    #[prop(into, optional)] description: MaybeProp<String>,
    #[prop(into, optional)] icon: Option<ViewFn>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&[SHELL, &caller_classes])
    };
    let icon_tile = icon.map(|icon| {
        view! {
            <span aria-hidden="true" class=ICON_TILE>
                {icon.run()}
            </span>
        }
    });
    let line = move || {
        let text = description.get()?;
        let paragraph =
            view! { <p class="text-muted-foreground text-[13px] text-pretty">{text}</p> };
        Some(paragraph)
    };
    let actions = children.map(|children| view! { <div class=ACTIONS>{children()}</div> });
    view! {
        <div data-slot="empty-state" class=classes>
            {icon_tile}
            <div class="flex max-w-xs flex-col gap-1">
                <p class="text-sm font-medium text-balance">{move || title.get()}</p>
                {line}
            </div>
            {actions}
        </div>
    }
}
