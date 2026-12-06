use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::data::TileCopy;

#[component]
pub fn Tile(
    copy: &'static TileCopy,
    #[prop(optional)] stage_class_name: Option<&'static str>,
    children: Children,
) -> impl IntoView {
    let class = cn(&[
        "bg-foreground/[0.04] relative isolate flex min-h-52 flex-1 flex-col justify-center rounded-[calc(var(--radius-2xl)-0.5rem)] p-4",
        stage_class_name.unwrap_or_default(),
    ]);
    view! {
        <article
            class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex min-w-0 flex-1 flex-col gap-4 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class=class>{children()}</div>
            <div class="flex flex-col gap-1 px-2 pb-2">
                <h3 class="text-sm font-medium">{copy.title}</h3>
                <p class="text-muted-foreground text-[13px] text-pretty">{copy.text}</p>
            </div>
        </article>
    }
}
