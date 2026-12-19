use leptos::prelude::*;
use ndekoui_leptos::cn;

const CARD: &str = "bg-card hairline-ring ring-border flex flex-col rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// A card of the dashboard: its title and a short line beside it, an
/// optional action at the end of the header, then its content.
#[component]
pub fn DashboardCard(
    title: &'static str,
    #[prop(into)] meta: ViewFn,
    #[prop(into, optional)] action: Option<ViewFn>,
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let classes = cn(&[CARD, class]);
    let action = action.map(|action| action.run());
    view! {
        <section aria-label=title class=classes>
            <div class="flex min-h-7 items-center justify-between gap-2">
                <div class="flex min-w-0 items-baseline gap-2">
                    <h2 class="truncate text-[13px] font-medium">{title}</h2>
                    <span class="text-muted-foreground shrink-0 text-xs">{move || meta.run()}</span>
                </div>
                {action}
            </div>
            <div class="mt-3">{children()}</div>
        </section>
    }
}
