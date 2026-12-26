use leptos::prelude::*;

const NOTE: &str =
    "bg-foreground/[0.03] text-muted-foreground rounded-lg px-3 py-2 text-xs text-pretty";

#[component]
pub fn PreviewNote(
    #[prop(into)] text: Signal<String>,
    #[prop(into, optional)] secret: MaybeProp<String>,
) -> impl IntoView {
    let secret_view = move || {
        let secret = secret.get()?;
        let shown = view! {
            " "
            <span class="text-foreground font-medium whitespace-nowrap tabular-nums">{secret}</span>
        };
        Some(shown)
    };
    view! {
        <p class=NOTE>
            {move || text.get()}
            {secret_view}
        </p>
    }
}
