use leptos::prelude::*;

const CODE: &str = "bg-foreground/[0.06] rounded-[5px] px-1.5 py-0.5 font-mono text-[0.85em]";

fn piece_of(index: usize, piece: &'static str) -> AnyView {
    let is_code = index % 2 == 1;
    if is_code {
        return view! { <code class=CODE>{piece}</code> }.into_any();
    }
    view! { <span>{piece}</span> }.into_any()
}

/// Words between backticks are code.
#[component]
pub fn InlineText(text: &'static str) -> impl IntoView {
    let pieces = text.split('`').enumerate();
    let views = pieces.map(|(index, piece)| piece_of(index, piece));
    views.collect_view()
}
