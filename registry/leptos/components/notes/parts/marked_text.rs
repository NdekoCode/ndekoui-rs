use leptos::prelude::*;

use super::library::{HIT, Piece, pieces_of};

fn piece_view(piece: Piece) -> AnyView {
    if piece.is_hit {
        return view! { <mark class=HIT>{piece.text}</mark> }.into_any();
    }
    view! { <span>{piece.text}</span> }.into_any()
}

#[component]
pub fn MarkedText(text: &'static str, #[prop(into)] query: Signal<String>) -> impl IntoView {
    move || {
        let pieces = query.with(|query| pieces_of(text, query));
        pieces.into_iter().map(piece_view).collect_view()
    }
}
