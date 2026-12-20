use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::use_id;

pub const SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

/// A settings page that follows its own width: one column, the title above, the sections under
/// it. `aside` sits beside the title: the Replay of the demonstration.
#[component]
pub fn SettingsFrame(
    node_ref: NodeRef<Div>,
    title: &'static str,
    #[prop(into)] line: String,
    #[prop(into)] aside: ViewFn,
    children: Children,
) -> impl IntoView {
    view! {
        <div node_ref=node_ref class="bg-background text-foreground @container min-h-dvh w-full">
            <div class="mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-8 @2xl:px-6 @2xl:py-10">
                <header class="flex flex-wrap items-start gap-x-3 gap-y-2">
                    <div class="flex min-w-0 flex-1 basis-64 flex-col gap-1">
                        <h1 class="text-2xl font-semibold text-balance @xl:text-3xl">{title}</h1>
                        <p class="text-muted-foreground text-[13px] text-pretty">{line}</p>
                    </div>
                    {aside.run()}
                </header>
                {children()}
            </div>
        </div>
    }
}

/// One titled part of the page: its line under the title, then its content.
#[component]
pub fn SettingsSection(
    title: &'static str,
    #[prop(into)] line: ViewFn,
    children: Children,
) -> impl IntoView {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    view! {
        <section aria-labelledby=labelled_by class="flex flex-col gap-3">
            <div class="flex flex-wrap items-end justify-between gap-x-3 gap-y-2">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h2 id=heading_id class="text-sm font-medium">
                        {title}
                    </h2>
                    <p class="text-muted-foreground text-xs text-pretty">{line.run()}</p>
                </div>
            </div>
            {children()}
        </section>
    }
}
