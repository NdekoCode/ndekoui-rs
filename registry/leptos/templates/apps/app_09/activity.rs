use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::segments::{Segment, Segments};

use super::model::{MOVE_FILTERS, Wallet};
use super::parts::{CARD, MoveItem};

const RECENT: usize = 5;

fn filter_segments() -> Vec<Segment> {
    let filters = MOVE_FILTERS.iter();
    let segments = filters.map(|filter| Segment::new(filter.0, filter.1));
    segments.collect()
}

#[component]
pub fn ActivityPage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let rows = Memo::new(move |_| wallet.with(Wallet::filtered_rows));
    let is_empty = Memo::new(move |_| rows.with(Vec::is_empty));
    let filter = Signal::derive(move || wallet.with(|wallet| wallet.move_filter.to_string()));
    let segments = Signal::derive(filter_segments);
    let change_filter = Callback::new(move |id: String| {
        wallet.update(|wallet| wallet.change_filter(&id));
    });
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <MoveItem row=row /> })
            .collect_view()
    };
    view! {
        <div class="flex flex-wrap items-center justify-between gap-3">
            <h1 class="text-base font-semibold">"Activity"</h1>
            <Segments
                label="Kind"
                value=filter
                segments=segments
                on_value_change=change_filter
            />
        </div>
        <section aria-label="Transfers" class=cn(&[CARD, "p-1"])>
            <Show when=move || is_empty.get()>
                <p class="text-muted-foreground px-4 py-12 text-center text-[13px]">
                    "Nothing of this kind yet."
                </p>
            </Show>
            <ul>{items}</ul>
        </section>
    }
}

#[component]
pub fn RecentAside(wallet: RwSignal<Wallet>) -> impl IntoView {
    let rows = Memo::new(move |_| wallet.with(|wallet| wallet.move_rows(RECENT)));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <MoveItem row=row /> })
            .collect_view()
    };
    view! {
        <aside
            aria-label="Recent activity"
            class="hidden w-88 shrink-0 overflow-y-auto py-6 pe-5 @5xl:block"
        >
            <h2 class="px-3 pb-2 text-sm font-medium">"Recent"</h2>
            <ul>{items}</ul>
        </aside>
    }
}
